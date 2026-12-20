# Записи 394001–395000

[По модулям](README.md) · [Предыдущий том](symbols-0394.md) · [Следующий том](symbols-0396.md)

<a id="sym-394001"></a>

## FNiagaraScriptZoomLevelsContainer::GetNearestZoomLevel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 88 · function

```
int32 FNiagaraScriptZoomLevelsContainer::GetNearestZoomLevel(float InZoomAmount) const
```

AST · строки 88–99

```
90 Цикл — for (int32 ZoomLevelIndex=0; ZoomLevelIndex < GetNumZoomLevels(); ++ZoomLevelIndex)
92   Если (InZoomAmount <= GetZoomAmount(ZoomLevelIndex))
94     Возвращает ZoomLevelIndex
98 Возвращает GetDefaultZoomLevel()
```

<a id="sym-394002"></a>

## FNiagaraScriptZoomLevelsContainer::GetZoomText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 101 · function

```
FText FNiagaraScriptZoomLevelsContainer::GetZoomText(int32 InZoomLevel) const
```

AST · строки 101–105

```
103 Вызывает checkSlow(ZoomLevels.IsValidIndex(InZoomLevel))
104 Возвращает ZoomLevels[InZoomLevel].DisplayText
```

<a id="sym-394003"></a>

## FNiagaraScriptZoomLevelsContainer::GetNumZoomLevels

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 107 · function

```
int32 FNiagaraScriptZoomLevelsContainer::GetNumZoomLevels() const
```

Возвращает результат ZoomLevels.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает ZoomLevels.Num()
```

<a id="sym-394004"></a>

## FNiagaraScriptZoomLevelsContainer::GetDefaultZoomLevel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 112 · function

```
int32 FNiagaraScriptZoomLevelsContainer::GetDefaultZoomLevel() const
```

AST · строки 112–115

```
114 Возвращает 12
```

<a id="sym-394005"></a>

## FNiagaraScriptZoomLevelsContainer::GetLOD

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 117 · function

```
EGraphRenderingLOD::Type FNiagaraScriptZoomLevelsContainer::GetLOD(int32 InZoomLevel) const
```

AST · строки 117–121

```
119 Вызывает checkSlow(ZoomLevels.IsValidIndex(InZoomLevel))
120 Возвращает ZoomLevels[InZoomLevel].LOD
```

<a id="sym-394006"></a>

## FNiagaraScriptZoomLevelsContainer::GetZoomLimitHandling

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 123 · function

```
EGraphZoomLimitHandling FNiagaraScriptZoomLevelsContainer::GetZoomLimitHandling() const
```

AST · строки 123–126

```
125 Возвращает GetDefault<UNiagaraEditorSettings>()->GetScriptEditorZoomLimitHandling()
```

<a id="sym-394007"></a>

## SNiagaraScriptGraph::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 131 · function

```
void SNiagaraScriptGraph::Construct(const FArguments & InArgs,TSharedRef<FNiagaraScriptGraphViewModel> InViewModel,const FAssetData & InEditedAsset)
```

AST · строки 131–158

```
133 Записывает в EditedAsset значение InEditedAsset
135 Вызывает UpdateViewModel(InViewModel)
136 Записывает в bUpdatingGraphSelectionFromViewModel значение false
138 Записывает в GraphTitle значение InArgs._GraphTitle
139 Вызывает SetForegroundColor(InArgs._ForegroundColor)
140 Записывает в bShowHeader значение InArgs._ShowHeader
141 Записывает в IsEditable значение InArgs._IsEditable
142 Записывает в DisplayAsReadOnly значение InArgs._DisplayAsReadOnly
144 Записывает в GraphEditor значение ConstructGraphEditor()
145 Если (InArgs._ZoomToFitOnLoad)
147   Вызывает GraphEditor->ZoomToFit(false)
150 Операция — ChildSlot [ GraphEditor.ToSharedRef() ]
155 Записывает в CurrentFocusedSearchMatchIndex значение 0
157 Вызывает AddAssetListeners()
```

<a id="sym-394008"></a>

## SNiagaraScriptGraph::~SNiagaraScriptGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 160 · function

```
SNiagaraScriptGraph::~SNiagaraScriptGraph()
```

Передаёт управление ClearListeners без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает ClearListeners()
```

<a id="sym-394009"></a>

## SNiagaraScriptGraph::UpdateViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 165 · function

```
void SNiagaraScriptGraph::UpdateViewModel(TSharedRef<FNiagaraScriptGraphViewModel> InNewModel)
```

AST · строки 165–199

```
167 Объявляет — bool bKeepOldGraphView = false;
168 Объявляет — FVector2f Location;
169 Объявляет — float ZoomAmount =1.0f;
170 Объявляет — FGuid BookmarkId = FGuid();
173 Если (ViewModel)
175   Вызывает ViewModel->GetNodeSelection()->OnSelectedObjectsChanged().RemoveAll(this)
176   Вызывает ViewModel->OnNodesPasted().RemoveAll(this)
177   Вызывает ViewModel->OnGraphChanged().RemoveAll(this)
179   Если (GraphEditor.IsValid())
181     Записывает в bKeepOldGraphView значение true
182     Вызывает GraphEditor->GetViewLocation(Location, ZoomAmount)
183     Вызывает GraphEditor->GetViewBookmark(BookmarkId)
188 Записывает в ViewModel значение InNewModel
189 Вызывает ViewModel->GetNodeSelection()->OnSelectedObjectsChanged().AddSP(this, &SNiagaraScriptGraph::ViewModelSelectedNodesChanged)
190 Вызывает ViewModel->OnNodesPasted().AddSP(this, &SNiagaraScriptGraph::NodesPasted)
191 Вызывает ViewModel->OnGraphChanged().AddSP(this, &SNiagaraScriptGraph::GraphChanged)
193 Вызывает RecreateGraphWidget()
195 Если (bKeepOldGraphView && GraphEditor.IsValid())
197   Вызывает GraphEditor->SetViewLocation(Location, ZoomAmount, BookmarkId)
```

<a id="sym-394010"></a>

## SNiagaraScriptGraph::RecreateGraphWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 201 · function

```
void SNiagaraScriptGraph::RecreateGraphWidget()
```

AST · строки 201–208

```
203 Записывает в GraphEditor значение ConstructGraphEditor()
204 Операция — ChildSlot [ GraphEditor.ToSharedRef() ]
```

<a id="sym-394011"></a>

## SNiagaraScriptGraph::ConstructGraphEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 210 · function

```
TSharedRef<SGraphEditor> SNiagaraScriptGraph::ConstructGraphEditor()
```

AST · строки 210–386

```
212 Объявляет — FGraphAppearanceInfo AppearanceInfo;
213 Записывает в AppearanceInfo.CornerText значение LOCTEXT("AppearanceCornerText", "NIAGARA")
215 Объявляет — TSharedRef<SWidget> TitleBarWidget = SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("Graph.TitleBackground"))) .HAlign(HAlign_Fill) [ // Error Indicator and Title SNew(SOverlay) +SOverlay::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 3.0f, 0.0f) [ SNew(SErrorText) .Visibility(ViewModel.ToSharedRef(), &FNiagaraScriptGraphViewModel::GetGraphErrorTextVisible) .BackgroundColor(ViewModel.ToSharedRef(), &FNiagaraScriptGraphViewModel::GetGraphErrorColor) .ToolTipText(ViewModel.ToSharedRef(), &FNiagaraScriptGraphViewModel::GetGraphErrorMsgToolTip) .ErrorText(ViewModel->GetGraphErrorText()) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(ViewModel.ToSharedRef(), &FNiagaraScriptGraphViewModel::GetDisplayName) .TextStyle(FAppStyle::Get(), TEXT("GraphBreadcrumbButtonText")) .Justification(ETextJustify::Center) .Visibility(bShowHeader ? EVisibility::Visible : EVisibility::Collapsed) ] ] // optional info for downstream assets + SVerticalBox::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("Graph.TitleBackground"))) .ColorAndOpacity(this, &SNiagaraScriptGraph::GetScriptSubheaderColor) .Visibility(this, &SNiagaraScriptGraph::GetScriptSubheaderVisibility) .HAlign(HAlign_Fill) [ SNew(STextBlock) .Text(this, &SNiagaraScriptGraph::GetScriptSubheaderText) .TextStyle(FAppStyle::Get(), TEXT("GraphBreadcrumbButtonText")) .Justification(ETextJustify::Center) ] ] ] // Search Box +SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Top) .Padding(3) [ SNew(SHorizontalBox) .Visibility(this, &SNiagaraScriptGraph::GetGraphSearchBoxVisibility) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .AutoWidth() [ SNew(SBox) .WidthOverride(250) [ SAssignNew(SearchBox, SSearchBox) .Style(FNiagaraEditorStyle::Get(), "NiagaraEditor.ScriptGraph.SearchBoxStyle") .HintText(LOCTEXT("GraphSearchBoxHint", "Search Nodes and Pins in Graph")) .SearchResultData(this, &SNiagaraScriptGraph::GetSearchResultData) .OnTextChanged(this, &SNiagaraScriptGraph::OnSearchTextChanged) .OnTextCommitted(this, &SNiagaraScriptGraph::OnSearchBoxTextCommitted) .DelayChangeNotificationsWhileTyping(true) .OnSearch(this, &SNiagaraScriptGraph::OnSearchBoxSearch) .OnKeyDownHandler(this, &SNiagaraScriptGraph::HandleGraphSearchBoxKeyDown) ] ] +SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() .Padding(2.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .IsFocusable(false) .ForegroundColor(FNiagaraEditorStyle::Get().GetColor("NiagaraEditor.Stack.FlatButtonColor")) .ToolTipText(LOCTEXT("CloseGraphSearchBox", "Close Graph search box")) .OnClicked(this, &SNiagaraScriptGraph::CloseGraphSearchBoxPressed) .ContentPadding(3) .Content() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) .Text(FEditorFontGlyphs::Times) ] ] ] ];
316 Объявляет — SGraphEditor::FGraphEditorEvents Events;
317 Записывает в Events.OnSelectionChanged значение SGraphEditor::FOnSelectionChanged::CreateSP(this, &SNiagaraScriptGraph::GraphEditorSelectedNodesChanged)
318 Записывает в Events.OnNodeDoubleClicked значение FSingleNodeEvent::CreateSP(this, &SNiagaraScriptGraph::OnNodeDoubleClicked)
319 Записывает в Events.OnTextCommitted значение FOnNodeTextCommitted::CreateSP(this, &SNiagaraScriptGraph::OnNodeTitleCommitted)
320 Записывает в Events.OnVerifyTextCommit значение FOnNodeVerifyTextCommit::CreateSP(this, &SNiagaraScriptGraph::OnVerifyNodeTextCommit)
321 Записывает в Events.OnSpawnNodeByShortcutAtLocation значение SGraphEditor::FOnSpawnNodeByShortcutAtLocation::CreateSP(this, &SNiagaraScriptGraph::OnSpawnGraphNodeByShortcut)
322 Записывает в Events.OnCreateActionMenuAtLocation значение SGraphEditor::FOnCreateActionMenuAtLocation::CreateSP(this, &SNiagaraScriptGraph::OnCreateActionMenu)
324 Записывает в Commands значение MakeShared<FUICommandList>()
325 Вызывает Commands->Append(ViewModel->GetCommands())
326 Вызывает Commands->MapAction( FNiagaraEditorCommands::Get().FindInCurrentView, FExecuteAction::CreateRaw(this, &SNiagaraScriptGraph::FocusGraphSearchBox))
329 Вызывает Commands->MapAction( FGraphEditorCommands::Get().CreateComment, FExecuteAction::CreateRaw(this, &SNiagaraScriptGraph::OnCreateComment))
333 Вызывает Commands->MapAction(FGraphEditorCommands::Get().AlignNodesTop, FExecuteAction::CreateSP(this, &SNiagaraScriptGraph::OnAlignTop) )
337 Вызывает Commands->MapAction(FGraphEditorCommands::Get().AlignNodesMiddle, FExecuteAction::CreateSP(this, &SNiagaraScriptGraph::OnAlignMiddle) )
341 Вызывает Commands->MapAction(FGraphEditorCommands::Get().AlignNodesBottom, FExecuteAction::CreateSP(this, &SNiagaraScriptGraph::OnAlignBottom) )
345 Вызывает Commands->MapAction(FGraphEditorCommands::Get().AlignNodesLeft, FExecuteAction::CreateSP(this, &SNiagaraScriptGraph::OnAlignLeft) )
349 Вызывает Commands->MapAction(FGraphEditorCommands::Get().AlignNodesCenter, FExecuteAction::CreateSP(this, &SNiagaraScriptGraph::OnAlignCenter) )
353 Вызывает Commands->MapAction(FGraphEditorCommands::Get().AlignNodesRight, FExecuteAction::CreateSP(this, &SNiagaraScriptGraph::OnAlignRight) )
357 Вызывает Commands->MapAction(FGraphEditorCommands::Get().StraightenConnections, FExecuteAction::CreateSP(this, &SNiagaraScriptGraph::OnStraightenConnections) )
362 Вызывает Commands->MapAction(FGraphEditorCommands::Get().DistributeNodesHorizontally, FExecuteAction::CreateSP(this, &SNiagaraScriptGraph::OnDistributeNodesH) )
366 Вызывает Commands->MapAction(FGraphEditorCommands::Get().DistributeNodesVertically, FExecuteAction::CreateSP(this, &SNiagaraScriptGraph::OnDistributeNodesV) )
370 Объявляет — TSharedRef<SGraphEditor> CreatedGraphEditor = SNew(SGraphEditor) .AdditionalCommands(Commands.ToSharedRef()) .Appearance(AppearanceInfo) .TitleBar(TitleBarWidget) .GraphToEdit(ViewModel->GetGraph()) .GraphEvents(Events) .ShowGraphStateOverlay(false) .IsEditable(IsEditable) .DisplayAsReadOnly(DisplayAsReadOnly);
381 Вызывает CreatedGraphEditor->SetNodeFactory(MakeShareable(new FNiagaraNodeFactory()))
382 Вызывает CreatedGraphEditor->GetGraphPanel()->SetZoomLevelsContainer<FNiagaraScriptZoomLevelsContainer>()
383 Вызывает CreatedGraphEditor->ZoomToFit(false)
385 Возвращает CreatedGraphEditor
```

<a id="sym-394012"></a>

## SNiagaraScriptGraph::ViewModelSelectedNodesChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 388 · function

```
void SNiagaraScriptGraph::ViewModelSelectedNodesChanged()
```

AST · строки 388–404

```
390 Если (FNiagaraEditorUtilities::SetsMatch(GraphEditor->GetSelectedNodes(), ViewModel->GetNodeSelection()->GetSelectedObjectsResolved()) == false)
392   Записывает в bUpdatingGraphSelectionFromViewModel значение true
393   Вызывает GraphEditor->ClearSelectionSet()
394   Перебор — for (UObject* SelectedNode : ViewModel->GetNodeSelection()->GetSelectedObjectsResolved())
396     Объявляет — UEdGraphNode* GraphNode = Cast<UEdGraphNode>(SelectedNode);
397     Если (GraphNode != nullptr)
399       Вызывает GraphEditor->SetNodeSelection(GraphNode, true)
402   Записывает в bUpdatingGraphSelectionFromViewModel значение false
```

<a id="sym-394013"></a>

## SNiagaraScriptGraph::GraphEditorSelectedNodesChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 406 · function

```
void SNiagaraScriptGraph::GraphEditorSelectedNodesChanged(const TSet<UObject * > & SelectedNodes)
```

AST · строки 406–419

```
408 Если (bUpdatingGraphSelectionFromViewModel == false)
410   Если (SelectedNodes.Num() == 0)
412     Вызывает ViewModel->GetNodeSelection()->ClearSelectedObjects()
414   Иначе
416     Вызывает ViewModel->GetNodeSelection()->SetSelectedObjects(SelectedNodes)
```

<a id="sym-394014"></a>

## SNiagaraScriptGraph::OnNodeDoubleClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 421 · function

```
void SNiagaraScriptGraph::OnNodeDoubleClicked(UEdGraphNode * ClickedNode)
```

AST · строки 421–428

```
423 Объявляет — UNiagaraNode* NiagaraNode = Cast<UNiagaraNode>(ClickedNode);
424 Если (NiagaraNode != nullptr)
426   Вызывает NiagaraNode->OpenReferencedAsset()
```

<a id="sym-394015"></a>

## SNiagaraScriptGraph::OnNodeTitleCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 430 · function

```
void SNiagaraScriptGraph::OnNodeTitleCommitted(const FText & NewText,ETextCommit::Type CommitInfo,UEdGraphNode * NodeBeingChanged)
```

AST · строки 430–458

```
432 Если (NodeBeingChanged)
435   Объявляет — bool bRename = true;
436   Если (NodeBeingChanged->IsA(UNiagaraNodeInput::StaticClass()))
438     Объявляет — FName CurrentName = Cast<UNiagaraNodeInput>(NodeBeingChanged)->Input.GetName();
439     Если (CurrentName.ToString().Equals(NewText.ToString(), ESearchCase::CaseSensitive))
441       Записывает в bRename значение false
445   Если (bRename)
447     Объявляет — const FScopedTransaction Transaction(LOCTEXT("RenameNode", "Rename Node"));
448     Вызывает NodeBeingChanged->Modify()
449     Вызывает NodeBeingChanged->OnRenameNode(NewText.ToString())
452     Если (!NodeBeingChanged->IsA(UNiagaraNode::StaticClass()))
454       Вызывает ViewModel->GetGraph()->NotifyGraphNeedsRecompile()
```

<a id="sym-394016"></a>

## SNiagaraScriptGraph::OnVerifyNodeTextCommit

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 460 · function

```
bool SNiagaraScriptGraph::OnVerifyNodeTextCommit(const FText & NewText,UEdGraphNode * NodeBeingChanged,FText & OutErrorMessage)
```

AST · строки 460–469

```
462 Объявляет — bool bValid = true;
463 Объявляет — UNiagaraNodeInput* InputNodeBeingChanged = Cast<UNiagaraNodeInput>(NodeBeingChanged);
464 Если (InputNodeBeingChanged != nullptr)
466   Возвращает FNiagaraEditorUtilities::VerifyNameChangeForInputOrOutputNode(*InputNodeBeingChanged, InputNodeBeingChanged->Input.GetName(), NewText.ToString(), OutErrorMessage)
468 Возвращает bValid
```

<a id="sym-394017"></a>

## SNiagaraScriptGraph::OnSpawnGraphNodeByShortcut

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 471 · function

```
FReply SNiagaraScriptGraph::OnSpawnGraphNodeByShortcut(FInputChord InChord,const FVector2f & InPosition)
```

AST · строки 471–572

```
473 Если (ViewModel.Get() == nullptr)
475   Возвращает FReply::Unhandled()
477 Объявляет — UNiagaraGraph* Graph = ViewModel->GetGraph();
478 Если (Graph == nullptr)
480   Возвращает FReply::Unhandled()
483 Объявляет — const UNiagaraEditorSettings* Settings = GetDefault<UNiagaraEditorSettings>();
484 Если (Settings == nullptr)
486   Возвращает FReply::Unhandled()
489 Цикл — for (int32 i = 0; i < Settings->GraphCreationShortcuts.Num(); i++)
491   Если (Settings->GraphCreationShortcuts[i].Input.GetRelationship(InChord) == FInputChord::ERelationshipType::Same)
493     Объявляет — const UEdGraphSchema_Niagara* Schema = GetDefault<UEdGraphSchema_Niagara>();
495     Объявляет — UEdGraph* OwnerOfTemporaries = NewObject<UEdGraph>((UObject*)GetTransientPackage());
496     Объявляет — TArray<UObject*> SelectedObjects;
497     Объявляет — TArray<TSharedPtr<FNiagaraAction_NewNode>> Actions = Schema->GetGraphActions(Graph, nullptr, OwnerOfTemporaries);
499     Цикл — for (int32 ActionIdx = 0; ActionIdx < Actions.Num(); ActionIdx++)
501       Объявляет — TSharedPtr<FNiagaraAction_NewNode>& NiagaraAction = Actions[ActionIdx];
503       Объявляет — bool bMatch = false;
504       Объявляет — bool bCanMatch = true;
505       Объявляет — TArray<FString> CategoryParsedTerms;
506       Вызывает Settings->GraphCreationShortcuts[i].Name.ParseIntoArray(CategoryParsedTerms, TEXT("::"), true)
507       Объявляет — FString ActionDisplayName = CategoryParsedTerms.Last();
510       Если (CategoryParsedTerms.Num() > 1 && CategoryParsedTerms.Num() - 1 == NiagaraAction->Categories.Num())
512         Цикл — for(int32 CategoryIndex = 0; CategoryIndex < CategoryParsedTerms.Num() - 1; CategoryIndex++)
514           Если (!CategoryParsedTerms[CategoryIndex].Equals(NiagaraAction->Categories[CategoryIndex], ESearchCase::IgnoreCase))
516             Записывает в bCanMatch значение false
517             Выходит из ближайшего цикла или switch — break;
523       Если (bCanMatch && NiagaraAction->DisplayName.ToString().Equals(ActionDisplayName, ESearchCase::IgnoreCase))
525         Записывает в bMatch значение true
528       Если (bMatch)
530         Объявляет — FScopedTransaction Transaction(LOCTEXT("AddNode", "Add Node"));
531         Объявляет — TArray<UEdGraphPin*> Pins;
532         Вызывает NiagaraAction->CreateNode(Graph, Pins, FDeprecateSlateVector2D(InPosition))
533         Возвращает FReply::Handled()
539 Возвращает FReply::Unhandled()
```

<a id="sym-394018"></a>

## SNiagaraScriptGraph::OnCreateActionMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 574 · function

```
FActionMenuContent SNiagaraScriptGraph::OnCreateActionMenu(UEdGraph * Graph,const FVector2f & Position,const TArray<UEdGraphPin * > & DraggedPins,bool bAutoExpandActionMenu,SGraphEditor::FActionMenuClosed OnClosed)
```

AST · строки 574–588

```
576 Объявляет — FActionMenuContent Content;
578 Объявляет — TSharedPtr<SNiagaraGraphActionMenu> ActionMenu = SNew(SNiagaraGraphActionMenu) .GraphObj(Graph) .NewNodePosition(Position) .DraggedFromPins(DraggedPins) .AutoExpandActionMenu(bAutoExpandActionMenu) .OnClosedCallback(OnClosed);
585 Записывает в Content.Content значение ActionMenu.ToSharedRef()
586 Записывает в Content.WidgetToFocus значение ActionMenu->GetFilterTextBox()
587 Возвращает Content
```

<a id="sym-394019"></a>

## SNiagaraScriptGraph::NodesPasted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 591 · function

```
void SNiagaraScriptGraph::NodesPasted(const TSet<UEdGraphNode * > & PastedNodes)
```

AST · строки 591–598

```
593 Если (PastedNodes.Num() != 0)
595   Вызывает PositionPastedNodes(PastedNodes)
596   Вызывает GraphEditor->NotifyGraphChanged()
```

<a id="sym-394020"></a>

## SNiagaraScriptGraph::PositionPastedNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 600 · function

```
void SNiagaraScriptGraph::PositionPastedNodes(const TSet<UEdGraphNode * > & PastedNodes)
```

AST · строки 600–622

```
602 Объявляет — FVector2f AvgNodePosition(0.0f, 0.0f);
604 Перебор — for (UEdGraphNode* PastedNode : PastedNodes)
606   Обновляет AvgNodePosition.X операцией += с PastedNode->NodePosX
607   Обновляет AvgNodePosition.Y операцией += с PastedNode->NodePosY
610 Объявляет — float InvNumNodes = 1.0f / float(PastedNodes.Num());
611 Обновляет AvgNodePosition.X операцией *= с InvNumNodes
612 Обновляет AvgNodePosition.Y операцией *= с InvNumNodes
614 Объявляет — FVector2f PasteLocation = GraphEditor->GetPasteLocation2f();
615 Перебор — for (UEdGraphNode* PastedNode : PastedNodes)
617   Записывает в PastedNode->NodePosX значение (PastedNode->NodePosX - AvgNodePosition.X) + PasteLocation.X
618   Записывает в PastedNode->NodePosY значение (PastedNode->NodePosY - AvgNodePosition.Y) + PasteLocation.Y
620   Вызывает PastedNode->SnapToGrid(16)
```

<a id="sym-394021"></a>

## SNiagaraScriptGraph::GraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 624 · function

```
void SNiagaraScriptGraph::GraphChanged()
```

AST · строки 624–645

```
626 Объявляет — TSharedPtr<SGraphEditor> NewGraphEditor;
627 Объявляет — TSharedPtr<SWidget> NewChildWidget;
629 Если (ViewModel->GetGraph() != nullptr)
631   Записывает в NewGraphEditor значение ConstructGraphEditor()
632   Записывает в NewChildWidget значение NewGraphEditor
634 Иначе
636   Записывает в NewGraphEditor значение nullptr
637   Записывает в NewChildWidget значение SNullWidget::NullWidget
640 Записывает в GraphEditor значение NewGraphEditor
641 Операция — ChildSlot [ NewChildWidget.ToSharedRef() ]
```

<a id="sym-394022"></a>

## SNiagaraScriptGraph::FocusGraphElement

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 647 · function

```
void SNiagaraScriptGraph::FocusGraphElement(const INiagaraScriptGraphFocusInfo * FocusInfo)
```

AST · строки 647–681

```
649 Вызывает checkf(FocusInfo->GetFocusType() != INiagaraScriptGraphFocusInfo::ENiagaraScriptGraphFocusInfoType::None, TEXT("Failed to assign focus type to FocusInfo parameter!"))
651 Если (FocusInfo->GetFocusType() == INiagaraScriptGraphFocusInfo::ENiagaraScriptGraphFocusInfoType::Node)
653   Объявляет — const FNiagaraScriptGraphNodeToFocusInfo* NodeFocusInfo = static_cast<const FNiagaraScriptGraphNodeToFocusInfo*>(FocusInfo);
654   Объявляет — const FGuid& NodeGuidToMatch = NodeFocusInfo->GetNodeGuidToFocus();
655   Объявляет — TObjectPtr<UEdGraphNode> const* NodeToFocus = ViewModel->GetGraph()->Nodes.FindByPredicate([&NodeGuidToMatch](const UEdGraphNode* Node) {return Node->NodeGuid == NodeGuidToMatch; });
656   Если (NodeToFocus != nullptr && *NodeToFocus != nullptr)
658     Вызывает GetGraphEditor()->JumpToNode(*NodeToFocus)
659     Завершает вызов без значения
661   Вызывает ensureMsgf(false, TEXT("Failed to find Node with matching GUID when focusing graph element. Was the graph edited out from underneath us?"))
662   Завершает вызов без значения
664 Иначе
664   Если (FocusInfo->GetFocusType() == INiagaraScriptGraphFocusInfo::ENiagaraScriptGraphFocusInfoType::Pin)
666     Объявляет — const FNiagaraScriptGraphPinToFocusInfo* PinFocusInfo = static_cast<const FNiagaraScriptGraphPinToFocusInfo*>(FocusInfo);
667     Объявляет — const FGuid& PinGuidToMatch = PinFocusInfo->GetPinGuidToFocus();
668     Перебор — for (const UEdGraphNode* Node : ViewModel->GetGraph()->Nodes)
670       Объявляет — const UEdGraphPin* const* PinToFocus = Node->Pins.FindByPredicate([&PinGuidToMatch](const UEdGraphPin* Pin) {return Pin->PersistentGuid == PinGuidToMatch; });
671       Если (PinToFocus != nullptr && *PinToFocus != nullptr)
673         Вызывает GetGraphEditor()->JumpToPin(*PinToFocus)
674         Завершает вызов без значения
677     Вызывает ensureMsgf(false, TEXT("Failed to find Pin with matching GUID when focusing graph element. Was the graph edited out from underneath us?"))
678     Завершает вызов без значения
680 Вызывает checkf(false, TEXT("Requested focus for a graph element without specifying a Node or Pin to focus!"))
```

<a id="sym-394023"></a>

## SNiagaraScriptGraph::FocusGraphElement::__anon047971fc0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 655 · function

```
SNiagaraScriptGraph::FocusGraphElement::__anon047971fc0102(const UEdGraphNode* Node)
```

Лямбда AST · строки 655–655

```
655 Захват лямбды — [&NodeGuidToMatch]
655 Возвращает Node->NodeGuid == NodeGuidToMatch
```

<a id="sym-394024"></a>

## SNiagaraScriptGraph::FocusGraphElement::__anon047971fc0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 670 · function

```
SNiagaraScriptGraph::FocusGraphElement::__anon047971fc0202(const UEdGraphPin* Pin)
```

Лямбда AST · строки 670–670

```
670 Захват лямбды — [&PinGuidToMatch]
670 Возвращает Pin->PersistentGuid == PinGuidToMatch
```

<a id="sym-394025"></a>

## NodeMatchesSearch

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 683 · function

```
bool NodeMatchesSearch(UNiagaraNode * Node,const FString & SearchTextString)
```

AST · строки 683–725

```
685 Если (Node->IsA<UNiagaraNodeReroute>())
688   Возвращает false
691 Если (Node->GetNodeTitle(ENodeTitleType::FullTitle).ToString().Contains(SearchTextString))
693   Возвращает true
696 Если (Node->IsA<UNiagaraNodeParameterMapBase>())
698   Объявляет — UNiagaraNodeParameterMapBase* ParameterMapNode = CastChecked<UNiagaraNodeParameterMapBase>(Node);
699   Перебор — for (UEdGraphPin* Pin : ParameterMapNode->Pins)
701     Если (ParameterMapNode->IsAddPin(Pin))
703       Если (Pin->GetDisplayName().ToString().Contains(SearchTextString))
705         Возвращает true
708     Иначе
710       Если (FNiagaraParameterUtilities::DoesParameterNameMatchSearchText(Pin->PinName, SearchTextString))
712         Возвращает true
717 Иначе
719   Если (Node->Pins.ContainsByPredicate([&SearchTextString](UEdGraphPin* Pin) { return Pin->GetDisplayName().ToString().Contains(SearchTextString); }))
721     Возвращает true
724 Возвращает false
```

<a id="sym-394026"></a>

## NodeMatchesSearch::__anon047971fc0302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 719 · function

```
NodeMatchesSearch::__anon047971fc0302(UEdGraphPin* Pin)
```

Лямбда AST · строки 719–719

```
719 Захват лямбды — [&SearchTextString]
719 Возвращает Pin->GetDisplayName().ToString().Contains(SearchTextString)
```

<a id="sym-394027"></a>

## SNiagaraScriptGraph::OnSearchTextChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 727 · function

```
void SNiagaraScriptGraph::OnSearchTextChanged(const FText & SearchText)
```

AST · строки 727–769

```
729 Если (!CurrentSearchText.EqualTo(SearchText))
731   Вызывает CurrentSearchResults.Empty()
732   Записывает в CurrentSearchText значение SearchText
734   Объявляет — TArray<UNiagaraNode*> AllNodes;
735   Вызывает ViewModel->GetGraph()->GetNodesOfClass<UNiagaraNode>(AllNodes)
737   Объявляет — TArray<UNiagaraNodeOutput*> OutputNodes;
738   Вызывает ViewModel->GetGraph()->GetNodesOfClass<UNiagaraNodeOutput>(OutputNodes)
740   Объявляет — TArray<UNiagaraNode*> TraversedNodes;
741   Перебор — for (UNiagaraNodeOutput* OutputNode : OutputNodes)
743     Объявляет — TArray<UNiagaraNode*> OutputNodeTraversal;
744     Вызывает UNiagaraGraph::BuildTraversal(OutputNodeTraversal, OutputNode, false)
745     Вызывает TraversedNodes.Append(OutputNodeTraversal)
748   Вызывает AllNodes.RemoveAll([&TraversedNodes](UNiagaraNode* Node) { return TraversedNodes.Contains(Node); })
750   Объявляет — TArray<UNiagaraNode*> OrderedSearchNodes;
751   Вызывает OrderedSearchNodes.Append(TraversedNodes)
752   Вызывает OrderedSearchNodes.Append(AllNodes)
754   Объявляет — FString SearchTextString = SearchText.ToString();
755   Перебор — for (UNiagaraNode* SearchNode : OrderedSearchNodes)
757     Если (NodeMatchesSearch(SearchNode, SearchTextString))
759       Вызывает CurrentSearchResults.Add(MakeShared<FNiagaraScriptGraphNodeToFocusInfo>(SearchNode->NodeGuid))
763   Записывает в CurrentFocusedSearchMatchIndex значение 0
764   Если (CurrentSearchResults.Num() > 0)
766     Вызывает FocusGraphElement(CurrentSearchResults[0].Get())
```

<a id="sym-394028"></a>

## SNiagaraScriptGraph::OnSearchTextChanged::__anon047971fc0402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 748 · function

```
SNiagaraScriptGraph::OnSearchTextChanged::__anon047971fc0402(UNiagaraNode* Node)
```

Лямбда AST · строки 748–748

```
748 Захват лямбды — [&TraversedNodes]
748 Возвращает TraversedNodes.Contains(Node)
```

<a id="sym-394029"></a>

## SNiagaraScriptGraph::OnSearchBoxTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 771 · function

```
void SNiagaraScriptGraph::OnSearchBoxTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 771–784

```
773 Если (CommitInfo == ETextCommit::OnEnter)
775   Если (CurrentSearchText.CompareTo(NewText) == 0)
777     Вызывает OnSearchBoxSearch(SSearchBox::Next)
779   Иначе
781     Вызывает OnSearchTextChanged(NewText)
```

<a id="sym-394030"></a>

## SNiagaraScriptGraph::GetSearchResultData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 786 · function

```
TOptional<SSearchBox::FSearchResultData> SNiagaraScriptGraph::GetSearchResultData() const
```

AST · строки 786–793

```
788 Если (CurrentSearchText.IsEmpty() || CurrentSearchResults.Num() == 0)
790   Возвращает TOptional<SSearchBox::FSearchResultData>()
792 Возвращает TOptional<SSearchBox::FSearchResultData>({ CurrentSearchResults.Num(), CurrentFocusedSearchMatchIndex + 1 })
```

<a id="sym-394031"></a>

## SNiagaraScriptGraph::GetScriptSubheaderText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 795 · function

```
FText SNiagaraScriptGraph::GetScriptSubheaderText() const
```

AST · строки 795–810

```
797 Объявляет — int32 SearchLimit = GetDefault<UNiagaraEditorSettings>()->GetAssetStatsSearchLimit();
798 Объявляет — int32 AffectedAssets = GetScriptAffectedAssets();
799 Объявляет — bool bVersioned = false;
800 Если (UNiagaraScriptSource* ScriptSource = ViewModel->GetScriptSource())
802   Если (UNiagaraScript* Script = ScriptSource->GetTypedOuter<UNiagaraScript>())
804     Записывает в bVersioned значение Script->IsVersioningEnabled()
807 Объявляет — FText VersionText = bVersioned ? LOCTEXT("ScriptSubheaderVersionInfoText", "(across all versions)") : FText();
808 Объявляет — FText LimitReachedText = AffectedAssets >= SearchLimit ? LOCTEXT("ScriptSubheaderLimitReachedText", "more than ") : FText();
809 Возвращает FText::Format(LOCTEXT("ScriptSubheaderText", "Note: editing this script will affect {0}{1} dependent {1}|plural(one=asset,other=assets)! {2}"), LimitReachedText, FText::AsNumber(AffectedAssets), VersionText)
```

<a id="sym-394032"></a>

## SNiagaraScriptGraph::GetScriptSubheaderVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 812 · function

```
EVisibility SNiagaraScriptGraph::GetScriptSubheaderVisibility() const
```

AST · строки 812–815

```
814 Возвращает bShowHeader && (GetScriptAffectedAssets() > 0) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-394033"></a>

## SNiagaraScriptGraph::GetScriptSubheaderColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 817 · function

```
FLinearColor SNiagaraScriptGraph::GetScriptSubheaderColor() const
```

AST · строки 817–820

```
819 Возвращает GetScriptAffectedAssets() >= 5 ? FNiagaraEditorStyle::Get().GetColor("NiagaraEditor.ScriptGraph.AffectedAssetsWarningColor") : FLinearColor::White
```

<a id="sym-394034"></a>

## SNiagaraScriptGraph::GetScriptAffectedAssets

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 822 · function

```
int32 SNiagaraScriptGraph::GetScriptAffectedAssets() const
```

AST · строки 822–858

```
824 Если (!EditedAsset.IsValid())
826   Возвращает 0
828 Объявляет — const UNiagaraEditorSettings* EditorSettings = GetDefault<UNiagaraEditorSettings>();
829 Если (EditorSettings->GetDisplayAffectedAssetStats() == false)
831   Возвращает 0
834 Если (!ScriptAffectedAssets.IsSet())
836   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
837   Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
838   Если (AssetRegistry.IsLoadingAssets())
841     Возвращает 0
844   Записывает в ScriptAffectedAssets значение FNiagaraEditorUtilities::GetReferencedAssetCount(EditedAsset, [](const FAssetData& AssetToCheck) { if (AssetToCheck.GetClass() == UNiagaraSystem::StaticClass()) { return FNiagaraEditorUtilities::ETrackAssetResult::Count; } if (AssetToCheck.GetClass() == UNiagaraEmitter::StaticClass() || AssetToCheck.GetClass() == UNiagaraScript::StaticClass()) { return FNiagaraEditorUtilities::ETrackAssetResult::CountRecursive; } return FNiagaraEditorUtilities::ETrackAssetResult::Ignore; })
857 Возвращает ScriptAffectedAssets.Get(0)
```

<a id="sym-394035"></a>

## SNiagaraScriptGraph::GetScriptAffectedAssets::__anon047971fc0502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 845 · function

```
SNiagaraScriptGraph::GetScriptAffectedAssets::__anon047971fc0502(const FAssetData& AssetToCheck)
```

Лямбда AST · строки 845–855

```
844 Захват лямбды — []
846 Если (AssetToCheck.GetClass() == UNiagaraSystem::StaticClass())
848   Возвращает FNiagaraEditorUtilities::ETrackAssetResult::Count
850 Если (AssetToCheck.GetClass() == UNiagaraEmitter::StaticClass() || AssetToCheck.GetClass() == UNiagaraScript::StaticClass())
852   Возвращает FNiagaraEditorUtilities::ETrackAssetResult::CountRecursive
854 Возвращает FNiagaraEditorUtilities::ETrackAssetResult::Ignore
```

<a id="sym-394036"></a>

## SNiagaraScriptGraph::ResetAssetCount

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 860 · function

```
void SNiagaraScriptGraph::ResetAssetCount(const FAssetData &)
```

Передаёт управление ScriptAffectedAssets.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 860–863

```
862 Вызывает ScriptAffectedAssets.Reset()
```

<a id="sym-394037"></a>

## SNiagaraScriptGraph::AddAssetListeners

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 865 · function

```
void SNiagaraScriptGraph::AddAssetListeners()
```

AST · строки 865–874

```
867 Если (EditedAsset.IsValid())
869   Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
870   Вызывает AssetRegistry.OnAssetUpdated().AddRaw(this, &SNiagaraScriptGraph::ResetAssetCount)
871   Вызывает AssetRegistry.OnAssetAdded().AddRaw(this, &SNiagaraScriptGraph::ResetAssetCount)
872   Вызывает AssetRegistry.OnAssetRemoved().AddRaw(this, &SNiagaraScriptGraph::ResetAssetCount)
```

<a id="sym-394038"></a>

## SNiagaraScriptGraph::ClearListeners

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 876 · function

```
void SNiagaraScriptGraph::ClearListeners()
```

AST · строки 876–885

```
878 Если (EditedAsset.IsValid())
880   Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
881   Вызывает AssetRegistry.OnAssetUpdated().RemoveAll(this)
882   Вызывает AssetRegistry.OnAssetAdded().RemoveAll(this)
883   Вызывает AssetRegistry.OnAssetRemoved().RemoveAll(this)
```

<a id="sym-394039"></a>

## SNiagaraScriptGraph::CloseGraphSearchBoxPressed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 887 · function

```
FReply SNiagaraScriptGraph::CloseGraphSearchBoxPressed()
```

AST · строки 887–891

```
889 Записывает в bGraphSearchBoxActive значение false
890 Возвращает FReply::Handled()
```

<a id="sym-394040"></a>

## SNiagaraScriptGraph::HandleGraphSearchBoxKeyDown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 893 · function

```
FReply SNiagaraScriptGraph::HandleGraphSearchBoxKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 893–901

```
895 Если (InKeyEvent.GetKey() == EKeys::Escape)
897   Вызывает CloseGraphSearchBoxPressed()
898   Возвращает FReply::Handled()
900 Возвращает FReply::Unhandled()
```

<a id="sym-394041"></a>

## SNiagaraScriptGraph::OnAlignTop

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 904 · function

```
void SNiagaraScriptGraph::OnAlignTop()
```

AST · строки 904–910

```
906 Если (GraphEditor.IsValid())
908   Вызывает GraphEditor->OnAlignTop()
```

<a id="sym-394042"></a>

## SNiagaraScriptGraph::OnAlignMiddle

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 912 · function

```
void SNiagaraScriptGraph::OnAlignMiddle()
```

AST · строки 912–918

```
914 Если (GraphEditor.IsValid())
916   Вызывает GraphEditor->OnAlignMiddle()
```

<a id="sym-394043"></a>

## SNiagaraScriptGraph::OnAlignBottom

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 920 · function

```
void SNiagaraScriptGraph::OnAlignBottom()
```

AST · строки 920–926

```
922 Если (GraphEditor.IsValid())
924   Вызывает GraphEditor->OnAlignBottom()
```

<a id="sym-394044"></a>

## SNiagaraScriptGraph::OnAlignLeft

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 928 · function

```
void SNiagaraScriptGraph::OnAlignLeft()
```

AST · строки 928–934

```
930 Если (GraphEditor.IsValid())
932   Вызывает GraphEditor->OnAlignLeft()
```

<a id="sym-394045"></a>

## SNiagaraScriptGraph::OnAlignCenter

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 936 · function

```
void SNiagaraScriptGraph::OnAlignCenter()
```

AST · строки 936–942

```
938 Если (GraphEditor.IsValid())
940   Вызывает GraphEditor->OnAlignCenter()
```

<a id="sym-394046"></a>

## SNiagaraScriptGraph::OnAlignRight

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 944 · function

```
void SNiagaraScriptGraph::OnAlignRight()
```

AST · строки 944–950

```
946 Если (GraphEditor.IsValid())
948   Вызывает GraphEditor->OnAlignRight()
```

<a id="sym-394047"></a>

## SNiagaraScriptGraph::OnStraightenConnections

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 952 · function

```
void SNiagaraScriptGraph::OnStraightenConnections()
```

AST · строки 952–958

```
954 Если (GraphEditor.IsValid())
956   Вызывает GraphEditor->OnStraightenConnections()
```

<a id="sym-394048"></a>

## SNiagaraScriptGraph::OnDistributeNodesH

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 960 · function

```
void SNiagaraScriptGraph::OnDistributeNodesH()
```

AST · строки 960–966

```
962 Если (GraphEditor.IsValid())
964   Вызывает GraphEditor->OnDistributeNodesH()
```

<a id="sym-394049"></a>

## SNiagaraScriptGraph::OnDistributeNodesV

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 968 · function

```
void SNiagaraScriptGraph::OnDistributeNodesV()
```

AST · строки 968–974

```
970 Если (GraphEditor.IsValid())
972   Вызывает GraphEditor->OnDistributeNodesV()
```

<a id="sym-394050"></a>

## SNiagaraScriptGraph::FocusGraphSearchBox

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 977 · function

```
void SNiagaraScriptGraph::FocusGraphSearchBox()
```

AST · строки 977–987

```
979 Записывает в bGraphSearchBoxActive значение true
981 Если (SearchBox.IsValid())
983   Объявляет — FWidgetPath WidgetToFocusPath;
984   Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked(SearchBox.ToSharedRef(), WidgetToFocusPath, EVisibility::All)
985   Вызывает FSlateApplication::Get().SetKeyboardFocus(WidgetToFocusPath, EFocusCause::SetDirectly)
```

<a id="sym-394051"></a>

## SNiagaraScriptGraph::OnCreateComment

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 989 · function

```
void SNiagaraScriptGraph::OnCreateComment()
```

AST · строки 989–996

```
991 Объявляет — FNiagaraSchemaAction_NewComment CommentAction = FNiagaraSchemaAction_NewComment(GraphEditor);
992 Если (CommentAction.PerformAction(ViewModel->GetGraph(), nullptr, GraphEditor->GetPasteLocation2f(), false))
994   Вызывает ViewModel->GetGraph()->NotifyGraphNeedsRecompile()
```

<a id="sym-394052"></a>

## SNiagaraScriptGraph::OnSearchBoxSearch

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptGraph.cpp, строка 998 · function

```
void SNiagaraScriptGraph::OnSearchBoxSearch(SSearchBox::SearchDirection Direction)
```

AST · строки 998–1013

```
1000 Если (CurrentSearchResults.Num() > 0)
1002   Если (Direction == SSearchBox::Next)
1004     Записывает в CurrentFocusedSearchMatchIndex значение CurrentFocusedSearchMatchIndex < CurrentSearchResults.Num() - 1 ? CurrentFocusedSearchMatchIndex + 1 : 0
1005     Вызывает FocusGraphElement(CurrentSearchResults[CurrentFocusedSearchMatchIndex].Get())
1007   Иначе
1007     Если (Direction == SSearchBox::Previous)
1009       Записывает в CurrentFocusedSearchMatchIndex значение CurrentFocusedSearchMatchIndex > 0 ? CurrentFocusedSearchMatchIndex - 1 : CurrentSearchResults.Num() - 1
1010       Вызывает FocusGraphElement(CurrentSearchResults[CurrentFocusedSearchMatchIndex].Get())
```

<a id="sym-394053"></a>

## SNiagaraScriptInputPreviewPanel::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptInputPreviewPanel.cpp, строка 25 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SNiagaraScriptInputPreviewPanel::Construct(const FArguments & InArgs,TSharedRef<FNiagaraScriptToolkit> InScriptToolkit,TSharedRef<FNiagaraObjectSelection> InVariableObjectSelection)
```

AST · строки 25–68

```
27 Записывает в ScriptToolkit значение InScriptToolkit
28 Записывает в VariableObjectSelection значение InVariableObjectSelection
30 Вызывает SetupDelegates()
34 Вызывает SAssignNew(SearchBox, SSearchBox) .OnTextChanged(this, &SNiagaraScriptInputPreviewPanel::OnSearchTextChanged) .OnTextCommitted(this, &SNiagaraScriptInputPreviewPanel::OnSearchTextCommitted) .OnSearch(SSearchBox::FOnSearch::CreateSP(this, &SNiagaraScriptInputPreviewPanel::OnSearchButtonClicked)) .DelayChangeNotificationsWhileTyping(true) .SearchResultData(this, &SNiagaraScriptInputPreviewPanel::GetSearchResultData)
41 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(4.f) [ SNew(SButton) .OnClicked(this, &SNiagaraScriptInputPreviewPanel::SummonHierarchyEditor) .ButtonStyle(FAppStyle::Get(), "RoundButton") [ SNew(STextBlock) .Text(LOCTEXT("EditHierarchy_ScriptInputs", "Edit Input Hierarchy")) ] ] + SVerticalBox::Slot() [ SAssignNew(TreeView, STreeView<UHierarchyElement*>) .TreeItemsSource(&RootArray) .OnGenerateRow(this, &SNiagaraScriptInputPreviewPanel::OnGenerateRow) .OnGetChildren(this, &SNiagaraScriptInputPreviewPanel::OnGetChildren) .SelectionMode(ESelectionMode::Type::None) ] ]
67 Вызывает Refresh()
```

<a id="sym-394054"></a>

## SNiagaraScriptInputPreviewPanel::~SNiagaraScriptInputPreviewPanel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptInputPreviewPanel.cpp, строка 70 · function

```
SNiagaraScriptInputPreviewPanel::~SNiagaraScriptInputPreviewPanel()
```

Передаёт управление RemoveDelegates без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает RemoveDelegates()
```

<a id="sym-394055"></a>

## SNiagaraScriptInputPreviewPanel::Refresh

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptInputPreviewPanel.cpp, строка 75 · function

```
void SNiagaraScriptInputPreviewPanel::Refresh()
```

AST · строки 75–127

```
77 Если (ScriptToolkit.IsValid() == false || ScriptToolkit.Pin()->GetHierarchyViewModel() == nullptr || ScriptToolkit.Pin()->GetHierarchyViewModel()->GetHierarchyRoot() == nullptr)
79   Завершает вызов без значения
82 Объявляет — TWeakObjectPtr<UHierarchyRoot> Root = ScriptToolkit.Pin()->GetHierarchyViewModel()->GetHierarchyRoot();
83 Если (Root.IsValid())
85   Вызывает TransientLeftoverParameters.Empty()
86   Вызывает RootArray.Empty()
88   Вызывает RootArray.Append(Root->GetChildren())
91   Объявляет — TArray<UNiagaraHierarchyScriptParameter*> HierarchyScriptParameters;
92   Вызывает Root->GetChildrenOfType(HierarchyScriptParameters, true)
94   Объявляет — TArray<UNiagaraScriptVariable*> ScriptVariablesInHierarchy;
95   Вызывает Algo::Transform(HierarchyScriptParameters, ScriptVariablesInHierarchy, [](UNiagaraHierarchyScriptParameter* HierarchyScriptParameter) { return HierarchyScriptParameter->GetScriptVariable(); })
100   Объявляет — TArray<UNiagaraScriptVariable*> AllInputScriptVariables;
101   Вызывает Cast<UNiagaraScriptSource>(ScriptToolkit.Pin()->EditedNiagaraScript.GetScriptData()->GetSource())->NodeGraph->GetAllInputScriptVariables(AllInputScriptVariables)
103   Вызывает AllInputScriptVariables.RemoveAll([&ScriptVariablesInHierarchy](UNiagaraScriptVariable* ScriptVariableCandidate) { return ScriptVariablesInHierarchy.Contains(ScriptVariableCandidate); })
109   Перебор — for(UNiagaraScriptVariable* LeftoverScriptVariable : AllInputScriptVariables)
112     Объявляет — UNiagaraHierarchyScriptParameter* LeftoverTransientScriptParameter = NewObject<UNiagaraHierarchyScriptParameter>(Root.Get(), NAME_None, RF_Transient);
113     Вызывает LeftoverTransientScriptParameter->Initialize(*LeftoverScriptVariable)
114     Вызывает TransientLeftoverParameters.Add(LeftoverTransientScriptParameter)
118   Вызывает Algo::Sort(TransientLeftoverParameters, [](TObjectPtr<UNiagaraHierarchyScriptParameter> HierarchyScriptParameterA, TObjectPtr<UNiagaraHierarchyScriptParameter> HierarchyScriptParameterB) { return HierarchyScriptParameterA->ToString() < HierarchyScriptParameterB->ToString(); })
123   Вызывает RootArray.Append(TransientLeftoverParameters)
125   Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-394056"></a>

## SNiagaraScriptInputPreviewPanel::Refresh::__anonf35ca2ec0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptInputPreviewPanel.cpp, строка 96 · function

```
SNiagaraScriptInputPreviewPanel::Refresh::__anonf35ca2ec0102(UNiagaraHierarchyScriptParameter* HierarchyScriptParameter)
```

Лямбда AST · строки 96–98

```
95 Захват лямбды — []
97 Возвращает HierarchyScriptParameter->GetScriptVariable()
```

<a id="sym-394057"></a>

## SNiagaraScriptInputPreviewPanel::Refresh::__anonf35ca2ec0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptInputPreviewPanel.cpp, строка 104 · function

```
SNiagaraScriptInputPreviewPanel::Refresh::__anonf35ca2ec0202(UNiagaraScriptVariable* ScriptVariableCandidate)
```

Лямбда AST · строки 104–106

```
103 Захват лямбды — [&ScriptVariablesInHierarchy]
105 Возвращает ScriptVariablesInHierarchy.Contains(ScriptVariableCandidate)
```

<a id="sym-394058"></a>

## SNiagaraScriptInputPreviewPanel::Refresh::__anonf35ca2ec0302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptInputPreviewPanel.cpp, строка 119 · function

```
SNiagaraScriptInputPreviewPanel::Refresh::__anonf35ca2ec0302(TObjectPtr<UNiagaraHierarchyScriptParameter> HierarchyScriptParameterA, TObjectPtr<UNiagaraHierarchyScriptParameter> HierarchyScriptParameterB)
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — []
120 Возвращает HierarchyScriptParameterA->ToString() < HierarchyScriptParameterB->ToString()
```

<a id="sym-394059"></a>

## SNiagaraScriptInputPreviewPanel::OnGenerateRow

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptInputPreviewPanel.cpp, строка 129 · function

```
TSharedRef<ITableRow> SNiagaraScriptInputPreviewPanel::OnGenerateRow(UHierarchyElement * Item,const TSharedRef<STableViewBase> & TableViewBase) const
```

AST · строки 129–155

```
131 Объявляет — TSharedPtr<STableRow<UHierarchyElement*>> TableRow;
132 Если (UHierarchyCategory* Category = Cast<UHierarchyCategory>(Item))
134   Записывает в TableRow значение SNew(STableRow<UHierarchyElement*>, TableViewBase) .ToolTipText_UObject(Category, &UHierarchyCategory::GetTooltip) .Style(FDataHierarchyEditorStyle::Get(), "HierarchyEditor.Row.Category") .Padding(FMargin(0.f, 6.f)) [ SNew(SRichTextBlock) .Text_UObject(Item, &UHierarchyElement::ToText) .TextStyle(&FNiagaraEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("NiagaraEditor.Parameters.HeaderText")) ]
144 Иначе
144   Если (UNiagaraHierarchyScriptParameter* HierarchyScriptParameter = Cast<UNiagaraHierarchyScriptParameter>(Item))
146     Записывает в TableRow значение SNew(STableRow<UHierarchyElement*>, TableViewBase) .ToolTipText_UObject(HierarchyScriptParameter, &UNiagaraHierarchyScriptParameter::GetTooltip) .Padding(FMargin(0.f, 2.f)) [ FNiagaraParameterUtilities::GetParameterWidget(HierarchyScriptParameter->GetVariable().Get(FNiagaraVariable()), true, false) ]
154 Возвращает TableRow.ToSharedRef()
```

<a id="sym-394060"></a>

## SNiagaraScriptInputPreviewPanel::OnGetChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptInputPreviewPanel.cpp, строка 157 · function

```
void SNiagaraScriptInputPreviewPanel::OnGetChildren(UHierarchyElement * Item,TArray<UHierarchyElement * > & OutChildren) const
```

AST · строки 157–160

```
159 Вызывает OutChildren.Append(Item->GetChildrenMutable())
```

<a id="sym-394061"></a>

## SNiagaraScriptInputPreviewPanel::SummonHierarchyEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptInputPreviewPanel.cpp, строка 162 · function

```
FReply SNiagaraScriptInputPreviewPanel::SummonHierarchyEditor() const
```

AST · строки 162–170

```
164 Если (ScriptToolkit.IsValid())
166   Вызывает ScriptToolkit.Pin()->GetTabManager()->TryInvokeTab(FNiagaraScriptToolkit::HierarchyEditor_ParametersTabId)
169 Возвращает FReply::Handled()
```

<a id="sym-394062"></a>

## SNiagaraScriptInputPreviewPanel::OnSearchTextChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptInputPreviewPanel.cpp, строка 172 · function

```
void SNiagaraScriptInputPreviewPanel::OnSearchTextChanged(const FText & Text)
```

AST · строки 172–204

```
174 Вызывает SearchResults.Empty()
175 Вызывает FocusedSearchResult.Reset()
176 Вызывает TreeView->ClearSelection()
178 Если (!Text.IsEmpty())
180   Объявляет — FString TextAsString = Text.ToString();
180   Операция — ;
182   Объявляет — TArray<FSearchItem> SearchItems;
183   Перебор — for(UHierarchyElement* RootItem : RootArray)
185     Вызывает GenerateSearchItems(RootItem, {}, SearchItems)
189   Перебор — for(const FSearchItem& SearchItem : SearchItems)
191     Если (SearchItem.GetEntry()->ToString().Contains(TextAsString))
193       Вызывает SearchResults.Add(SearchItem)
197   Вызывает ExpandSourceSearchResults()
198   Вызывает SelectNextSourceSearchResult()
200 Иначе
202   Вызывает TreeView->ClearExpandedItems()
```

<a id="sym-394063"></a>

## SNiagaraScriptInputPreviewPanel::OnSearchTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptInputPreviewPanel.cpp, строка 206 · function

```
void SNiagaraScriptInputPreviewPanel::OnSearchTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

AST · строки 206–220

```
208 Объявляет — bool bIsShiftDown = FSlateApplication::Get().GetModifierKeys().IsShiftDown();
209 Если (CommitType == ETextCommit::OnEnter)
211   Если (bIsShiftDown == false)
213     Вызывает SelectNextSourceSearchResult()
215   Иначе
217     Вызывает SelectPreviousSourceSearchResult()
```

<a id="sym-394064"></a>

## SNiagaraScriptInputPreviewPanel::OnSearchButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptInputPreviewPanel.cpp, строка 222 · function

```
void SNiagaraScriptInputPreviewPanel::OnSearchButtonClicked(SSearchBox::SearchDirection SearchDirection)
```

AST · строки 222–232

```
224 Если (SearchDirection == SSearchBox::Next)
226   Вызывает SelectNextSourceSearchResult()
228 Иначе
230   Вызывает SelectPreviousSourceSearchResult()
```

<a id="sym-394065"></a>

## SNiagaraScriptInputPreviewPanel::GenerateSearchItems

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptInputPreviewPanel.cpp, строка 234 · function

```
void SNiagaraScriptInputPreviewPanel::GenerateSearchItems(UHierarchyElement * InRoot,TArray<UHierarchyElement * > ParentChain,TArray<FSearchItem> & OutSearchItems)
```

AST · строки 234–243

```
236 Объявляет — TConstArrayView<const TObjectPtr<UHierarchyElement>> Children = InRoot->GetChildren();
237 Вызывает ParentChain.Add(InRoot)
238 Вызывает OutSearchItems.Add(FSearchItem{ParentChain})
239 Перебор — for(UHierarchyElement* Child : Children)
241   Вызывает GenerateSearchItems(Child, ParentChain, OutSearchItems)
```

<a id="sym-394066"></a>

## SNiagaraScriptInputPreviewPanel::ExpandSourceSearchResults

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptInputPreviewPanel.cpp, строка 245 · function

```
void SNiagaraScriptInputPreviewPanel::ExpandSourceSearchResults()
```

AST · строки 245–256

```
247 Вызывает TreeView->ClearExpandedItems()
249 Перебор — for(FSearchItem& SearchResult : SearchResults)
251   Перебор — for(UHierarchyElement* EntryInPath : SearchResult.Path)
253     Вызывает TreeView->SetItemExpansion(EntryInPath, true)
```

<a id="sym-394067"></a>

## SNiagaraScriptInputPreviewPanel::SelectNextSourceSearchResult

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptInputPreviewPanel.cpp, строка 258 · function

```
void SNiagaraScriptInputPreviewPanel::SelectNextSourceSearchResult()
```

AST · строки 258–285

```
260 Если (SearchResults.IsEmpty())
262   Завершает вызов без значения
265 Если (!FocusedSearchResult.IsSet())
267   Записывает в FocusedSearchResult значение SearchResults[0]
269 Иначе
271   Объявляет — int32 CurrentSearchResultIndex = SearchResults.Find(FocusedSearchResult.GetValue());
272   Если (SearchResults.IsValidIndex(CurrentSearchResultIndex+1))
274     Записывает в FocusedSearchResult значение SearchResults[CurrentSearchResultIndex+1]
276   Иначе
278     Записывает в FocusedSearchResult значение SearchResults[0]
282 Вызывает TreeView->ClearSelection()
283 Вызывает TreeView->RequestScrollIntoView(FocusedSearchResult.GetValue().GetEntry())
284 Вызывает TreeView->SetItemSelection(FocusedSearchResult.GetValue().GetEntry(), true)
```

<a id="sym-394068"></a>

## SNiagaraScriptInputPreviewPanel::SelectPreviousSourceSearchResult

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptInputPreviewPanel.cpp, строка 287 · function

```
void SNiagaraScriptInputPreviewPanel::SelectPreviousSourceSearchResult()
```

AST · строки 287–314

```
289 Если (SearchResults.IsEmpty())
291   Завершает вызов без значения
294 Если (!FocusedSearchResult.IsSet())
296   Записывает в FocusedSearchResult значение SearchResults[0]
298 Иначе
300   Объявляет — int32 CurrentSearchResultIndex = SearchResults.Find(FocusedSearchResult.GetValue());
301   Если (SearchResults.IsValidIndex(CurrentSearchResultIndex-1))
303     Записывает в FocusedSearchResult значение SearchResults[CurrentSearchResultIndex-1]
305   Иначе
307     Записывает в FocusedSearchResult значение SearchResults[SearchResults.Num()-1]
311 Вызывает TreeView->ClearSelection()
312 Вызывает TreeView->RequestScrollIntoView(FocusedSearchResult.GetValue().GetEntry())
313 Вызывает TreeView->SetItemSelection(FocusedSearchResult.GetValue().GetEntry(), true)
```

<a id="sym-394069"></a>

## SNiagaraScriptInputPreviewPanel::GetSearchResultData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptInputPreviewPanel.cpp, строка 316 · function

```
TOptional<SSearchBox::FSearchResultData> SNiagaraScriptInputPreviewPanel::GetSearchResultData() const
```

AST · строки 316–337

```
318 Если (SearchResults.Num() > 0)
320   Объявляет — SSearchBox::FSearchResultData SearchResultData;
321   Записывает в SearchResultData.NumSearchResults значение SearchResults.Num()
323   Если (FocusedSearchResult.IsSet())
326     Записывает в SearchResultData.CurrentSearchResultIndex значение SearchResults.Find(FocusedSearchResult.GetValue()) + 1
328   Иначе
330     Записывает в SearchResultData.CurrentSearchResultIndex значение INDEX_NONE
333   Возвращает SearchResultData
336 Возвращает TOptional<SSearchBox::FSearchResultData>()
```

<a id="sym-394070"></a>

## SNiagaraScriptInputPreviewPanel::SetupDelegates

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptInputPreviewPanel.cpp, строка 339 · function

```
void SNiagaraScriptInputPreviewPanel::SetupDelegates()
```

AST · строки 339–344

```
341 Вызывает Cast<UNiagaraScriptSource>(ScriptToolkit.Pin()->EditedNiagaraScript.GetScriptData()->GetSource())->NodeGraph->OnParametersChanged().AddSP(this, &SNiagaraScriptInputPreviewPanel::OnParametersChanged)
343 Вызывает ScriptToolkit.Pin()->GetHierarchyViewModel()->GetOnHierarchyChangedDelegate().AddSP(this, &SNiagaraScriptInputPreviewPanel::RefreshOnHierarchyChanged)
```

<a id="sym-394071"></a>

## SNiagaraScriptInputPreviewPanel::RemoveDelegates

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptInputPreviewPanel.cpp, строка 346 · function

```
void SNiagaraScriptInputPreviewPanel::RemoveDelegates()
```

AST · строки 346–357

```
348 Если (ScriptToolkit.IsValid())
350   Вызывает Cast<UNiagaraScriptSource>(ScriptToolkit.Pin()->EditedNiagaraScript.GetScriptData()->GetSource())->NodeGraph->OnParametersChanged().RemoveAll(this)
352   Если (UNiagaraScriptParametersHierarchyViewModel* HierarchyViewModel = ScriptToolkit.Pin()->GetHierarchyViewModel())
354     Вызывает HierarchyViewModel->GetOnHierarchyChangedDelegate().RemoveAll(this)
```

<a id="sym-394072"></a>

## SNiagaraScriptInputPreviewPanel::OnParametersChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptInputPreviewPanel.cpp, строка 359 · function

```
void SNiagaraScriptInputPreviewPanel::OnParametersChanged(TOptional<TInstancedStruct<FNiagaraParametersChangedData>> ParametersChangedData)
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 359–362

```
361 Вызывает Refresh()
```

<a id="sym-394073"></a>

## SNiagaraScriptInputPreviewPanel::GetReferencerName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptInputPreviewPanel.cpp, строка 364 · function

```
FString SNiagaraScriptInputPreviewPanel::GetReferencerName() const
```

AST · строки 364–367

```
366 Возвращает "NiagaraScriptInputParametersPanel"
```

<a id="sym-394074"></a>

## SNiagaraScriptInputPreviewPanel::AddReferencedObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptInputPreviewPanel.cpp, строка 369 · function

```
void SNiagaraScriptInputPreviewPanel::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами TransientLeftoverParameters. Сам вызов записан как отдельная инструкция.

AST · строки 369–372

```
371 Вызывает Collector.AddReferencedObjects(TransientLeftoverParameters)
```

<a id="sym-394075"></a>

## SNiagaraScriptInputPreviewPanel::PostUndo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptInputPreviewPanel.cpp, строка 374 · function

```
void SNiagaraScriptInputPreviewPanel::PostUndo(bool bSuccess)
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 374–377

```
376 Вызывает Refresh()
```

<a id="sym-394076"></a>

## SNiagaraScriptInputPreviewPanel::PostRedo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptInputPreviewPanel.cpp, строка 379 · function

```
void SNiagaraScriptInputPreviewPanel::PostRedo(bool bSuccess)
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 379–382

```
381 Вызывает Refresh()
```

<a id="sym-394077"></a>

## SNiagaraScriptVersionWidget::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptVersionWidget.cpp, строка 15 · function

```
void SNiagaraScriptVersionWidget::Construct(const FArguments & InArgs,UNiagaraScript * InScript,UNiagaraVersionMetaData * InMetadata,const FString & InBasePackageName)
```

AST · строки 15–20

```
17 Записывает в Script значение InScript
18 Записывает в BasePackageName значение InBasePackageName
19 Вызывает SNiagaraVersionWidget::Construct(InArgs, InScript, InMetadata)
```

<a id="sym-394078"></a>

## SNiagaraScriptVersionWidget::GetInfoHeaderText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptVersionWidget.cpp, строка 22 · function

```
FText SNiagaraScriptVersionWidget::GetInfoHeaderText() const
```

AST · строки 22–29

```
24 Если (Script->IsVersioningEnabled())
26   Возвращает LOCTEXT("NiagaraManageVersionInfoHeader", "Here you can see and manage available script versions. Adding versions allows you to make changes without breaking existing assets.\nThe exposed version is the one that users will see when adding the module, function or dynamic input to the stack. If the exposed version has a higher major version than the one used in an asset, the user will see a prompt to upgrade to the new version.")
28 Возвращает LOCTEXT("NiagaraManageVersionInfoHeaderDisabled", "Versioning is not yet enabled for this script. Enabling versioning allows you to make changes to the module without breaking exising usages. But it also forces users to manually upgrade to new versions, as changes are no longer pushed out automatically.\n\nDo you want to enable versioning for this script? This will convert the current script to version 1.0 and automatically exposes it.")
```

<a id="sym-394079"></a>

## SNiagaraScriptVersionWidget::ExecuteSaveAsAssetAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptVersionWidget.cpp, строка 31 · function

```
void SNiagaraScriptVersionWidget::ExecuteSaveAsAssetAction(FNiagaraAssetVersion AssetVersion)
```

AST · строки 31–45

```
33 Объявляет — FString Name;
34 Объявляет — FString PackageName;
35 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
36 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(BasePackageName, TEXT(""), PackageName, Name)
38 Объявляет — UNiagaraScript* NewAssetScript = Cast<UNiagaraScript>(AssetToolsModule.Get().DuplicateAssetWithDialogAndTitle(Name, FPackageName::GetLongPackagePath(PackageName), Script, LOCTEXT("SaveVersionAsAssetTitle", "Create Script As")));
40 Если (NewAssetScript != nullptr)
42   Вызывает NewAssetScript->DisableVersioning(AssetVersion.VersionGuid)
43   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(NewAssetScript)
```

<a id="sym-394080"></a>

## SNiagaraScriptVersionWidget::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptVersionWidget.h, строка 13 · prototype

```
void SNiagaraScriptVersionWidget::Construct(const FArguments & InArgs,UNiagaraScript * InScript,UNiagaraVersionMetaData * InMetadata,const FString & BasePackageName)
```

[Разбор связанной реализации](symbols-0395.md#sym-394077)

<a id="sym-394081"></a>

## SNiagaraScriptVersionWidget::GetInfoHeaderText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptVersionWidget.h, строка 16 · prototype

```
FText SNiagaraScriptVersionWidget::GetInfoHeaderText() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394078)

<a id="sym-394082"></a>

## SNiagaraScriptVersionWidget::ExecuteSaveAsAssetAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraScriptVersionWidget.h, строка 17 · prototype

```
void SNiagaraScriptVersionWidget::ExecuteSaveAsAssetAction(FNiagaraAssetVersion AssetVersion)
```

[Разбор связанной реализации](symbols-0395.md#sym-394079)

<a id="sym-394083"></a>

## SNiagaraSelectedObjectsDetails::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSelectedObjectsDetails.cpp, строка 18 · function

```
void SNiagaraSelectedObjectsDetails::Construct(const FArguments & InArgs,TSharedRef<FNiagaraObjectSelection> InSelectedObjects)
```

AST · строки 18–42

```
20 Записывает в bAllowEditingLibraryOwnedScriptVars значение InArgs._AllowEditingLibraryScriptVariables
21 Записывает в bViewingLibrarySubscribedScriptVar значение false
22 Записывает в LastSetSelectedObjectsArrayIdx значение 0
23 Вызывает SelectedObjectsArray.Push(InSelectedObjects)
24 Вызывает SelectedObjectsArray[0]->OnSelectedObjectsChanged().AddSP(this, &SNiagaraSelectedObjectsDetails::SelectedObjectsChangedFirst)
26 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
27 Объявляет — FDetailsViewArgs DetailsViewArgs;
28 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
29 Записывает в DetailsViewArgs.bHideSelectionTip значение true
30 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
31 Вызывает DetailsView->SetObjects(SelectedObjectsArray[0]->GetSelectedObjectsResolved().Array())
32 Вызывает DetailsView->SetIsPropertyReadOnlyDelegate(FIsPropertyReadOnly::CreateSP(this, &SNiagaraSelectedObjectsDetails::PropertyIsReadOnly))
33 Вызывает DetailsView->SetEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &SNiagaraSelectedObjectsDetails::DetailsPanelIsEnabled)))
36 Вызывает DetailsView->OnFinishedChangingProperties().AddRaw(this, &SNiagaraSelectedObjectsDetails::OnDetailsPanelFinishedChangingProperties)
38 Операция — ChildSlot [ DetailsView.ToSharedRef() ]
```

<a id="sym-394084"></a>

## SNiagaraSelectedObjectsDetails::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSelectedObjectsDetails.cpp, строка 44 · function

```
void SNiagaraSelectedObjectsDetails::Construct(const FArguments & InArgs,TSharedRef<FNiagaraObjectSelection> InSelectedObjects,TSharedRef<FNiagaraObjectSelection> InSelectedObjects2)
```

AST · строки 44–70

```
46 Записывает в bAllowEditingLibraryOwnedScriptVars значение InArgs._AllowEditingLibraryScriptVariables
47 Записывает в bViewingLibrarySubscribedScriptVar значение false
48 Записывает в LastSetSelectedObjectsArrayIdx значение 0
49 Вызывает SelectedObjectsArray.Push(InSelectedObjects)
50 Вызывает SelectedObjectsArray.Push(InSelectedObjects2)
51 Вызывает SelectedObjectsArray[0]->OnSelectedObjectsChanged().AddSP(this, &SNiagaraSelectedObjectsDetails::SelectedObjectsChangedFirst)
52 Вызывает SelectedObjectsArray[1]->OnSelectedObjectsChanged().AddSP(this, &SNiagaraSelectedObjectsDetails::SelectedObjectsChangedSecond)
54 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
55 Объявляет — FDetailsViewArgs DetailsViewArgs;
56 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
57 Записывает в DetailsViewArgs.bHideSelectionTip значение true
58 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
59 Вызывает DetailsView->SetObjects(SelectedObjectsArray[0]->GetSelectedObjectsResolved().Array())
60 Вызывает DetailsView->SetIsPropertyReadOnlyDelegate(FIsPropertyReadOnly::CreateSP(this, &SNiagaraSelectedObjectsDetails::PropertyIsReadOnly))
61 Вызывает DetailsView->SetEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &SNiagaraSelectedObjectsDetails::DetailsPanelIsEnabled)))
64 Вызывает DetailsView->OnFinishedChangingProperties().AddRaw(this, &SNiagaraSelectedObjectsDetails::OnDetailsPanelFinishedChangingProperties)
66 Операция — ChildSlot [ DetailsView.ToSharedRef() ]
```

<a id="sym-394085"></a>

## SNiagaraSelectedObjectsDetails::PostUndo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSelectedObjectsDetails.cpp, строка 72 · function

```
void SNiagaraSelectedObjectsDetails::PostUndo(bool bSuccess)
```

Передаёт управление RefreshDetails без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает RefreshDetails()
```

<a id="sym-394086"></a>

## SNiagaraSelectedObjectsDetails::SelectedObjectsChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSelectedObjectsDetails.cpp, строка 77 · function

```
void SNiagaraSelectedObjectsDetails::SelectedObjectsChanged()
```

AST · строки 77–85

```
80 Если (bAllowEditingLibraryOwnedScriptVars == false)
82   Вызывает UpdateSelectedObjectInfoFlags(SelectedObjectsArray[LastSetSelectedObjectsArrayIdx])
84 Вызывает DetailsView->SetObjects(SelectedObjectsArray[LastSetSelectedObjectsArrayIdx]->GetSelectedObjectsResolved().Array())
```

<a id="sym-394087"></a>

## SNiagaraSelectedObjectsDetails::SelectedObjectsChangedFirst

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSelectedObjectsDetails.cpp, строка 87 · function

```
void SNiagaraSelectedObjectsDetails::SelectedObjectsChangedFirst()
```

AST · строки 87–96

```
90 Если (bAllowEditingLibraryOwnedScriptVars == false)
92   Вызывает UpdateSelectedObjectInfoFlags(SelectedObjectsArray[0])
94 Вызывает DetailsView->SetObjects(SelectedObjectsArray[0]->GetSelectedObjectsResolved().Array())
95 Записывает в LastSetSelectedObjectsArrayIdx значение 0
```

<a id="sym-394088"></a>

## SNiagaraSelectedObjectsDetails::RefreshDetails

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSelectedObjectsDetails.cpp, строка 98 · function

```
void SNiagaraSelectedObjectsDetails::RefreshDetails()
```

Передаёт управление DetailsView->ForceRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает DetailsView->ForceRefresh()
```

<a id="sym-394089"></a>

## SNiagaraSelectedObjectsDetails::SelectedObjectsChangedSecond

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSelectedObjectsDetails.cpp, строка 104 · function

```
void SNiagaraSelectedObjectsDetails::SelectedObjectsChangedSecond()
```

AST · строки 104–113

```
107 Если (bAllowEditingLibraryOwnedScriptVars == false)
109   Вызывает UpdateSelectedObjectInfoFlags(SelectedObjectsArray[1])
111 Вызывает DetailsView->SetObjects(SelectedObjectsArray[1]->GetSelectedObjectsResolved().Array())
112 Записывает в LastSetSelectedObjectsArrayIdx значение 1
```

<a id="sym-394090"></a>

## SNiagaraSelectedObjectsDetails::OnDetailsPanelFinishedChangingProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSelectedObjectsDetails.cpp, строка 115 · function

```
void SNiagaraSelectedObjectsDetails::OnDetailsPanelFinishedChangingProperties(const FPropertyChangedEvent & InEvent)
```

AST · строки 115–121

```
117 Если (OnFinishedChangingPropertiesDelegate.IsBound())
119   Вызывает OnFinishedChangingPropertiesDelegate.Broadcast(InEvent)
```

<a id="sym-394091"></a>

## SNiagaraSelectedObjectsDetails::DetailsPanelIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSelectedObjectsDetails.cpp, строка 123 · function

```
bool SNiagaraSelectedObjectsDetails::DetailsPanelIsEnabled() const
```

AST · строки 123–140

```
125 Объявляет — const UNiagaraScriptVariable* ScriptVar = GetSelectedScriptVar();
126 Если (ScriptVar == nullptr)
128   Возвращает true
130 Иначе
130   Если (ScriptVar->GetOuter()->IsA<UNiagaraParameterDefinitions>())
132     Если (bAllowEditingLibraryOwnedScriptVars)
134       Возвращает true
136     Возвращает false
139 Возвращает true
```

<a id="sym-394092"></a>

## SNiagaraSelectedObjectsDetails::PropertyIsReadOnly

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSelectedObjectsDetails.cpp, строка 142 · function

```
bool SNiagaraSelectedObjectsDetails::PropertyIsReadOnly(const FPropertyAndParent & PropertyAndParent) const
```

AST · строки 142–186

```
144 Если (bAllowEditingLibraryOwnedScriptVars)
147   Возвращает false
149 Иначе
149   Если (bViewingLibraryOwnedScriptVar)
152     Возвращает true
154   Иначе
154     Если (bViewingLibrarySubscribedScriptVar == false)
157       Возвращает false
160 Объявляет — const FProperty& Property = PropertyAndParent.Property;
161 Объявляет — const FName& PropertyName = Property.GetFName();
162 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, DefaultMode))
165   Возвращает false
167 Иначе
167   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, Metadata))
170     Возвращает false
172   Иначе
172     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraScriptVariable, DefaultBinding))
174       Если (const UNiagaraScriptVariable* ScriptVar = GetSelectedScriptVar())
176         Если (ScriptVar->GetIsOverridingParameterDefinitionsDefaultValue())
179           Возвращает false
185 Возвращает true
```

<a id="sym-394093"></a>

## SNiagaraSelectedObjectsDetails::CustomRowIsReadOnly

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSelectedObjectsDetails.cpp, строка 188 · function

```
bool SNiagaraSelectedObjectsDetails::CustomRowIsReadOnly(const FName InRowName,const FName InParentName) const
```

AST · строки 188–226

```
190 Если (bAllowEditingLibraryOwnedScriptVars)
193   Возвращает false
195 Иначе
195   Если (bViewingLibraryOwnedScriptVar)
198     Возвращает true
200   Иначе
200     Если (bViewingLibrarySubscribedScriptVar == false)
203       Возвращает false
206 Если (InRowName == FNiagaraEditorStrings::DefaultModeCustomRowName)
209   Возвращает false
211 Иначе
211   Если (InRowName == FNiagaraEditorStrings::DefaultValueCustomRowName)
213     Если (const UNiagaraScriptVariable* ScriptVar = GetSelectedScriptVar())
215       Если (ScriptVar->GetIsOverridingParameterDefinitionsDefaultValue())
218         Возвращает false
221     Возвращает true
224 Вызывает checkf(false, TEXT("Encountered unknown custom row name when setting custom row read only! Update this method!"))
225 Возвращает true
```

<a id="sym-394094"></a>

## SNiagaraSelectedObjectsDetails::UpdateSelectedObjectInfoFlags

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSelectedObjectsDetails.cpp, строка 228 · function

```
void SNiagaraSelectedObjectsDetails::UpdateSelectedObjectInfoFlags(const TSharedPtr<FNiagaraObjectSelection> & SelectedObjects)
```

AST · строки 228–243

```
230 Перебор — for (const UObject* Obj : SelectedObjects->GetSelectedObjectsResolved())
232   Если (const UNiagaraScriptVariable* ScriptVar = Cast<const UNiagaraScriptVariable>(Obj))
234     Записывает в bViewingLibrarySubscribedScriptVar значение ScriptVar->GetIsSubscribedToParameterDefinitions()
235     Записывает в bViewingLibraryOwnedScriptVar значение ScriptVar->GetOuter()->IsA<UNiagaraParameterDefinitions>()
237   Иначе
239     Записывает в bViewingLibrarySubscribedScriptVar значение false
240     Записывает в bViewingLibraryOwnedScriptVar значение false
```

<a id="sym-394095"></a>

## SNiagaraSelectedObjectsDetails::GetSelectedScriptVar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSelectedObjectsDetails.cpp, строка 245 · function

```
const UNiagaraScriptVariable * SNiagaraSelectedObjectsDetails::GetSelectedScriptVar() const
```

AST · строки 245–259

```
248 Перебор — for(const TSharedPtr<FNiagaraObjectSelection>& ObjectSelection : SelectedObjectsArray)
250   Перебор — for (const UObject* Obj : ObjectSelection->GetSelectedObjectsResolved())
252     Если (const UNiagaraScriptVariable* ScriptVar = Cast<const UNiagaraScriptVariable>(Obj))
254       Возвращает ScriptVar
258 Возвращает nullptr
```

<a id="sym-394096"></a>

## UE::Niagara::SimCache::DebugDataUI::SParameterStoreItemWidget::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheDebugDataView.cpp, строка 28 · function

```
UE::Niagara::SimCache::DebugDataUI::SParameterStoreItemWidget::SLATE_BEGIN_ARGS(SParameterStoreItemWidget)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-394097"></a>

## UE::Niagara::SimCache::DebugDataUI::SParameterStoreItemWidget::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheDebugDataView.cpp, строка 29 · function

```
UE::Niagara::SimCache::DebugDataUI::SParameterStoreItemWidget::SLATE_ARGUMENT(TSharedPtr<FNiagaraParameterStore>,ParameterStore)
```

Границы Ctags · строки 29–39

```
35 Записывает в ParameterStore значение InArgs._ParameterStore
36 Записывает в ParameterVariable значение InArgs._ParameterVariable
38 Вызывает SMultiColumnTableRow<TSharedPtr<FNiagaraVariableBase>>::Construct( FSuperRowType::FArguments(), InOwnerTable)
```

<a id="sym-394098"></a>

## UE::Niagara::SimCache::DebugDataUI::SParameterStoreItemWidget::GenerateWidgetForColumn

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheDebugDataView.cpp, строка 41 · function

```
TSharedRef<SWidget> UE::Niagara::SimCache::DebugDataUI::SParameterStoreItemWidget::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 41–80

```
43 Объявляет — TSharedPtr<SWidget> ContentWidget;
45 Если (ParameterStore && ParameterVariable)
47   Если ( ColumnName == NAME_ParameterName )
49     Записывает в ContentWidget значение SNew(SNiagaraParameterName) .ParameterName(ParameterVariable->GetName()) .IsReadOnly(true)
54   Иначе
54     Если ( ColumnName == NAME_ParameterValue)
56       Если (const uint8* ParameterData = ParameterStore->GetParameterData(*ParameterVariable))
58         Объявляет — const FString ValueString = ParameterVariable->GetType().ToString(ParameterData);
59         Записывает в ContentWidget значение SNew(STextBlock) .Text(FText::FromString(ValueString))
66 Если (ContentWidget == nullptr)
68   Записывает в ContentWidget значение SNew(STextBlock) .Text(LOCTEXT("UnknownColumn", "Unknown Column"))
73 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 5.0f, 0.0f) [ ContentWidget.ToSharedRef() ]
```

<a id="sym-394099"></a>

## UE::Niagara::SimCache::DebugDataUI::SParameterStoreListView::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheDebugDataView.cpp, строка 88 · function

```
UE::Niagara::SimCache::DebugDataUI::SParameterStoreListView::SLATE_BEGIN_ARGS(SParameterStoreListView)
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-394100"></a>

## UE::Niagara::SimCache::DebugDataUI::SParameterStoreListView::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheDebugDataView.cpp, строка 89 · function

```
UE::Niagara::SimCache::DebugDataUI::SParameterStoreListView::SLATE_END_ARGS()
```

Границы Ctags · строки 89–108

```
93 Вызывает SListView::Construct(SListView::FArguments() //.Clipping(EWidgetClipping::OnDemand) .ListItemsSource(&ParameterVariables) .OnGenerateRow(this, &SParameterStoreListView::OnGenerateRowForEntry) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(NAME_ParameterName) .DefaultLabel(LOCTEXT("ParameterName", "Parameter Name")) .ManualWidth(200) + SHeaderRow::Column(NAME_ParameterValue) .DefaultLabel(LOCTEXT("ParameterValue", "Parameter Value")) .ManualWidth(200) ) )
```

<a id="sym-394101"></a>

## UE::Niagara::SimCache::DebugDataUI::SParameterStoreListView::SetParameterStore

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheDebugDataView.cpp, строка 110 · function

```
void UE::Niagara::SimCache::DebugDataUI::SParameterStoreListView::SetParameterStore(const FNiagaraParameterStore & InParameterStore)
```

AST · строки 110–124

```
112 Вызывает ParameterVariables.Empty()
113 Записывает в ParameterStore значение MakeShared<FNiagaraParameterStore>(InParameterStore)
115 Перебор — for (const FNiagaraVariableBase& Variable : ParameterStore->ReadParameterVariables())
117   Если (Variable.IsDataInterface() || Variable.IsUObject())
119     Переходит к следующей итерации — continue;
121   Вызывает ParameterVariables.Emplace(MakeShared<FNiagaraVariableBase>(Variable))
123 Вызывает RequestListRefresh()
```

<a id="sym-394102"></a>

## UE::Niagara::SimCache::DebugDataUI::SParameterStoreListView::OnGenerateRowForEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheDebugDataView.cpp, строка 126 · function

```
TSharedRef<ITableRow> UE::Niagara::SimCache::DebugDataUI::SParameterStoreListView::OnGenerateRowForEntry(TSharedPtr<FNiagaraVariableBase> ParameterVariable,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 126–132

```
128 Возвращает SNew(SParameterStoreItemWidget, OwnerTable) .ParameterVariable(ParameterVariable) .ParameterStore(ParameterStore)
```

<a id="sym-394103"></a>

## SNiagaraSimCacheDebugDataView::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheDebugDataView.cpp, строка 142 · function

```
void SNiagaraSimCacheDebugDataView::Construct(const FArguments & InArgs)
```

AST · строки 142–224

```
144 Записывает в SimCacheViewModel значение InArgs._SimCacheViewModel
147 Вызывает SimCacheViewModel->OnViewDataChanged().AddSP(this, &SNiagaraSimCacheDebugDataView::RefreshContents)
148 Вызывает SimCacheViewModel->OnSimCacheChanged().AddSP(this, &SNiagaraSimCacheDebugDataView::RefreshContents)
149 Вызывает SimCacheViewModel->OnBufferChanged().AddSP(this, &SNiagaraSimCacheDebugDataView::RefreshContents)
151 Если (const FNiagaraSimCacheDebugDataFrame* FrameData = GetCurrentFrameData())
153   Если (FrameData->DebugParameterStores.Num() > 0)
155     Записывает в SelectedParameterStoreName значение FrameData->DebugParameterStores.CreateConstIterator().Key()
161 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
163 Объявляет — FDetailsViewArgs DetailsViewArgs;
164 Записывает в DetailsViewArgs.bAllowSearch значение false
165 Записывает в DetailsViewArgs.bShowOptions значение false
166 Записывает в DetailsViewArgs.bShowObjectLabel значение false
167 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
169 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
170 Вызывает DetailsView->SetObject(const_cast<UNiagaraSimCacheDebugData*>(SimCacheViewModel->GetCacheDebugData()))
173 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.GridLine")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("ParameterStoreSelection", "Parameter Store Selection:")) .Margin(FMargin(0.0, 0.0, 5.0, 0.0)) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SComboButton) .OnGetMenuContent(this, &SNiagaraSimCacheDebugDataView::GetParameterStoreSelectionMenu) .ButtonContent() [ SNew(STextBlock) .Text( TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateLambda([this]() { return FText::FromString(SelectedParameterStoreName); })) ) ] ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(OverrideParametersWidget, UE::Niagara::SimCache::DebugDataUI::SParameterStoreListView) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 6.0f, 0.0, 0.0f) [ DetailsView.ToSharedRef() ] ]
223 Вызывает RefreshContents()
```

<a id="sym-394104"></a>

## SNiagaraSimCacheDebugDataView::Construct::__anon86b56e2e0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheDebugDataView.cpp, строка 199 · function

```
SNiagaraSimCacheDebugDataView::Construct::__anon86b56e2e0102()
```

Лямбда AST · строки 199–199

```
199 Захват лямбды — [this]
199 Возвращает FText::FromString(SelectedParameterStoreName)
```

<a id="sym-394105"></a>

## SNiagaraSimCacheDebugDataView::GetCurrentFrameData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheDebugDataView.cpp, строка 226 · function

```
const FNiagaraSimCacheDebugDataFrame * SNiagaraSimCacheDebugDataView::GetCurrentFrameData() const
```

AST · строки 226–238

```
228 Объявляет — const UNiagaraSimCacheDebugData* DebugData = SimCacheViewModel ? SimCacheViewModel->GetCacheDebugData() : nullptr;
229 Если (DebugData)
231   Объявляет — const int32 FrameIndex = SimCacheViewModel->GetFrameIndex();
232   Если (DebugData->Frames.IsValidIndex(FrameIndex))
234     Возвращает &DebugData->Frames[FrameIndex]
237 Возвращает nullptr
```

<a id="sym-394106"></a>

## SNiagaraSimCacheDebugDataView::GetParameterStoreSelectionMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheDebugDataView.cpp, строка 240 · function

```
TSharedRef<SWidget> SNiagaraSimCacheDebugDataView::GetParameterStoreSelectionMenu()
```

AST · строки 240–265

```
242 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
243 Если (const FNiagaraSimCacheDebugDataFrame* FrameData = GetCurrentFrameData())
245   Цикл — for ( auto It=FrameData->DebugParameterStores.CreateConstIterator(); It; ++It)
247     Вызывает MenuBuilder.AddMenuEntry( FText::FromString(It->Key), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this, SelectedValue=It->Key]() { SelectedParameterStoreName = SelectedValue; RefreshContents(); } ) ) )
264 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-394107"></a>

## SNiagaraSimCacheDebugDataView::GetParameterStoreSelectionMenu::__anon86b56e2e0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheDebugDataView.cpp, строка 254 · function

```
SNiagaraSimCacheDebugDataView::GetParameterStoreSelectionMenu::__anon86b56e2e0202()
```

Лямбда AST · строки 254–257

```
253 Захват лямбды — [this, SelectedValue=It->Key]
255 Записывает в SelectedParameterStoreName значение SelectedValue
256 Вызывает RefreshContents()
```

<a id="sym-394108"></a>

## SNiagaraSimCacheDebugDataView::RefreshContents

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheDebugDataView.cpp, строка 267 · function

```
void SNiagaraSimCacheDebugDataView::RefreshContents()
```

AST · строки 267–278

```
269 Объявляет — const FNiagaraParameterStore* ParameterStore = nullptr;
270 Если (const FNiagaraSimCacheDebugDataFrame* FrameData = GetCurrentFrameData())
272   Записывает в ParameterStore значение FrameData->DebugParameterStores.Find(SelectedParameterStoreName)
275 Вызывает OverrideParametersWidget->SetParameterStore(ParameterStore ? *ParameterStore : FNiagaraParameterStore())
277 Вызывает DetailsView->SetObject(const_cast<UNiagaraSimCacheDebugData*>(SimCacheViewModel->GetCacheDebugData()))
```

<a id="sym-394109"></a>

## SNiagaraSimCacheDebugDataView::RefreshContents

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheDebugDataView.cpp, строка 280 · function

```
void SNiagaraSimCacheDebugDataView::RefreshContents(bool)
```

Передаёт управление RefreshContents без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 280–283

```
282 Вызывает RefreshContents()
```

<a id="sym-394110"></a>

## SNiagaraSimCacheDebugDataView::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheDebugDataView.h, строка 19 · function

```
SNiagaraSimCacheDebugDataView::SLATE_BEGIN_ARGS(SNiagaraSimCacheDebugDataView)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-394111"></a>

## SNiagaraSimCacheDebugDataView::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheDebugDataView.h, строка 20 · prototype

```
SNiagaraSimCacheDebugDataView::SLATE_ARGUMENT(TSharedPtr<FNiagaraSimCacheViewModel>,SimCacheViewModel)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-394112"></a>

## SNiagaraSimCacheDebugDataView::GetCurrentFrameData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheDebugDataView.h, строка 26 · prototype

```
const FNiagaraSimCacheDebugDataFrame * SNiagaraSimCacheDebugDataView::GetCurrentFrameData() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394105)

<a id="sym-394113"></a>

## SNiagaraSimCacheDebugDataView::GetParameterStoreSelectionMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheDebugDataView.h, строка 27 · prototype

```
TSharedRef<SWidget> SNiagaraSimCacheDebugDataView::GetParameterStoreSelectionMenu()
```

[Разбор связанной реализации](symbols-0395.md#sym-394106)

<a id="sym-394114"></a>

## SNiagaraSimCacheDebugDataView::RefreshContents

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheDebugDataView.h, строка 29 · prototype

```
void SNiagaraSimCacheDebugDataView::RefreshContents()
```

[Разбор связанной реализации](symbols-0395.md#sym-394108)

<a id="sym-394115"></a>

## SNiagaraSimCacheDebugDataView::RefreshContents

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheDebugDataView.h, строка 30 · prototype

```
void SNiagaraSimCacheDebugDataView::RefreshContents(bool)
```

[Разбор связанной реализации](symbols-0395.md#sym-394109)

<a id="sym-394116"></a>

## SNiagaraSimCacheBufferItem::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheOverview.cpp, строка 12 · function

```
SNiagaraSimCacheBufferItem::SLATE_BEGIN_ARGS(SNiagaraSimCacheBufferItem)
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-394117"></a>

## SNiagaraSimCacheBufferItem::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheOverview.cpp, строка 13 · function

```
SNiagaraSimCacheBufferItem::SLATE_ARGUMENT(TSharedPtr<FNiagaraSimCacheOverviewItem>,Item)
```

Границы Ctags · строки 13–21

```
18 Записывает в Item значение InArgs._Item
20 Вызывает RefreshContent()
```

<a id="sym-394118"></a>

## SNiagaraSimCacheBufferItem::RefreshContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheOverview.cpp, строка 23 · function

```
void SNiagaraSimCacheBufferItem::RefreshContent()
```

AST · строки 23–30

```
25 Операция — ChildSlot .Padding(2.0f) [ Item->GetRowWidget() ]
```

<a id="sym-394119"></a>

## SNiagaraSimCacheOverview::OnSimCacheChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheOverview.cpp, строка 36 · function

```
void SNiagaraSimCacheOverview::OnSimCacheChanged()
```

AST · строки 36–43

```
38 Если (BufferListView.IsValid())
40   Вызывает BufferListView->RebuildList()
42 Вызывает RebuildMainWidget()
```

<a id="sym-394120"></a>

## SNiagaraSimCacheOverview::OnViewDataChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheOverview.cpp, строка 45 · function

```
void SNiagaraSimCacheOverview::OnViewDataChanged(bool)
```

Передаёт управление RebuildMainWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает RebuildMainWidget()
```

<a id="sym-394121"></a>

## SNiagaraSimCacheOverview::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheOverview.cpp, строка 50 · function

```
void SNiagaraSimCacheOverview::Construct(const FArguments & InArgs)
```

AST · строки 50–73

```
52 Записывает в ViewModel значение InArgs._SimCacheViewModel
54 Вызывает SAssignNew(TreeViewWidget, SNiagaraSimCacheTreeView) .SimCacheViewModel(ViewModel)
57 Вызывает SAssignNew(BufferListView, SListView<TSharedRef<FNiagaraSimCacheOverviewItem>>) .ListItemsSource(ViewModel->GetBufferEntries()) .OnGenerateRow(this, &SNiagaraSimCacheOverview::OnGenerateRowForItem) .OnSelectionChanged(this, &SNiagaraSimCacheOverview::OnListSelectionChanged) .SelectionMode(ESelectionMode::Single)
63 Вызывает ViewModel.Get()->OnSimCacheChanged().AddSP(this, &SNiagaraSimCacheOverview::OnSimCacheChanged)
64 Вызывает ViewModel.Get()->OnViewDataChanged().AddSP(this, &SNiagaraSimCacheOverview::OnViewDataChanged)
66 Операция — ChildSlot [ SAssignNew(MainWidget, SSplitter) .Orientation(Orient_Vertical) ]
72 Вызывает RebuildMainWidget()
```

<a id="sym-394122"></a>

## SNiagaraSimCacheOverview::RebuildMainWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheOverview.cpp, строка 75 · function

```
void SNiagaraSimCacheOverview::RebuildMainWidget()
```

AST · строки 75–153

```
78 Объявляет — const bool bNeedsComponentFilter = ViewModel->IsComponentFilterActive() && ViewModel->IsCacheValid();
79 Объявляет — const int32 CurrentNumChildren = MainWidget->GetChildren()->Num();
80 Объявляет — const int32 RequiredNumChildren = bNeedsComponentFilter ? 2 : 1;
81 Если (CurrentNumChildren == RequiredNumChildren)
83   Завершает вызов без значения
87 Цикл с условием — while (MainWidget->GetChildren()->Num() > 0)
89   Вызывает MainWidget->RemoveAt(0)
92 Объявляет — const float MinSplitterSlotSize = 30.0f;
94 Операция — MainWidget->AddSlot() .Value(0.2f) .MinSize(MinSplitterSlotSize) [ // Cache Buffers SNew(SSplitter) .Orientation(Orient_Vertical) +SSplitter::Slot() .Resizable(false) .SizeRule(SSplitter::SizeToContent) [ // Header SNew(SBorder) .BorderImage(FAppStyle::GetNoBrush()) .Padding(5.0f) [ SNew(STextBlock) .Text(LOCTEXT("CacheBufferSelection", "Cache Buffer Selection")) ] ] +SSplitter::Slot() .Resizable(false) [ // List View BufferListView.ToSharedRef() ] ]
123 Если (bNeedsComponentFilter)
125   Операция — MainWidget->AddSlot() .Value(0.8f) .MinSize(MinSplitterSlotSize) [ // Component Details SNew(SSplitter) .Orientation(Orient_Vertical) +SSplitter::Slot() .Resizable(false) .SizeRule(SSplitter::SizeToContent) [ // Header SNew(SBorder) .BorderImage(FAppStyle::GetNoBrush()) .Padding(5.0f) [ SNew(STextBlock) .Text(LOCTEXT("ComponentTreeView", "Component Details")) ] ] +SSplitter::Slot() .Resizable(false) [ // Tree View TreeViewWidget.ToSharedRef() ] ]
```

<a id="sym-394123"></a>

## SNiagaraSimCacheOverview::OnGenerateRowForItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheOverview.cpp, строка 155 · function

```
TSharedRef<ITableRow> SNiagaraSimCacheOverview::OnGenerateRowForItem(TSharedRef<FNiagaraSimCacheOverviewItem> Item,const TSharedRef<STableViewBase> & Owner)
```

AST · строки 155–164

```
157 Возвращает SNew(STableRow<TSharedRef<FNiagaraSimCacheOverviewItem>>, Owner) .Style(FNiagaraEditorStyle::Get(), "NiagaraEditor.SimCache.ComponentItem") .Padding(1.0f) [ SNew(SNiagaraSimCacheBufferItem) .Item(Item) ]
```

<a id="sym-394124"></a>

## SNiagaraSimCacheOverview::OnListSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheOverview.cpp, строка 166 · function

```
void SNiagaraSimCacheOverview::OnListSelectionChanged(TSharedPtr<FNiagaraSimCacheOverviewItem> Item,ESelectInfo::Type)
```

AST · строки 166–189

```
168 Если (Item.IsValid())
170   Выбор ветви — switch (Item->GetType())
172     Ветка ENiagaraSimCacheOverviewItemType::System
173       Вызывает ViewModel->SetSelectedSystemInstance()
174       Выходит из ближайшего цикла или switch — break;
176     Ветка ENiagaraSimCacheOverviewItemType::Emitter
177       Вызывает ViewModel->SetSelectedEmitter(Item->GetEmitterName())
178       Выходит из ближайшего цикла или switch — break;
180     Ветка ENiagaraSimCacheOverviewItemType::DataInterface
181       Вызывает ViewModel->SetSelectedDataInterface(Item->GetDataInterface())
182       Выходит из ближайшего цикла или switch — break;
184     Ветка ENiagaraSimCacheOverviewItemType::DebugData
185       Вызывает ViewModel->SetSelectedDebugData()
186       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-394125"></a>

## FNiagaraSimCacheOverviewItem::FNiagaraSimCacheOverviewItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheOverview.h, строка 29 · prototype

```
FNiagaraSimCacheOverviewItem::FNiagaraSimCacheOverviewItem()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-394126"></a>

## FNiagaraSimCacheOverviewItem::~FNiagaraSimCacheOverviewItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheOverview.h, строка 30 · prototype

```
FNiagaraSimCacheOverviewItem::~FNiagaraSimCacheOverviewItem()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-394127"></a>

## FNiagaraSimCacheOverviewItem::GetDisplayNameText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheOverview.h, строка 32 · function

```
FText FNiagaraSimCacheOverviewItem::GetDisplayNameText()
```

AST · строки 32–32

```
32 Возвращает DisplayName
```

<a id="sym-394128"></a>

## FNiagaraSimCacheOverviewItem::SetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheOverview.h, строка 33 · function

```
void FNiagaraSimCacheOverviewItem::SetDisplayName(const FText & NewName)
```

Выполняет присваивание DisplayName из NewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–33

```
33 Записывает в DisplayName значение NewName
```

<a id="sym-394129"></a>

## FNiagaraSimCacheOverviewItem::GetEmitterName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheOverview.h, строка 35 · function

```
FName FNiagaraSimCacheOverviewItem::GetEmitterName()
```

AST · строки 35–35

```
35 Возвращает EmitterName
```

<a id="sym-394130"></a>

## FNiagaraSimCacheOverviewItem::SetEmitterName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheOverview.h, строка 36 · function

```
void FNiagaraSimCacheOverviewItem::SetEmitterName(FName InEmitterName)
```

Выполняет присваивание EmitterName из InEmitterName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–36

```
36 Записывает в EmitterName значение InEmitterName
```

<a id="sym-394131"></a>

## FNiagaraSimCacheOverviewItem::GetDataInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheOverview.h, строка 38 · function

```
FNiagaraVariableBase FNiagaraSimCacheOverviewItem::GetDataInterface()
```

Возвращает результат FNiagaraVariableBase без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает FNiagaraVariableBase()
```

<a id="sym-394132"></a>

## FNiagaraSimCacheOverviewItem::GetType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheOverview.h, строка 40 · function

```
ENiagaraSimCacheOverviewItemType FNiagaraSimCacheOverviewItem::GetType()
```

AST · строки 40–40

```
40 Вызывает checkNoEntry()
40 Возвращает ENiagaraSimCacheOverviewItemType::MAX
```

<a id="sym-394133"></a>

## FNiagaraSimCacheOverviewItem::GetRowWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheOverview.h, строка 42 · function

```
TSharedRef<SWidget> FNiagaraSimCacheOverviewItem::GetRowWidget()
```

AST · строки 42–42

```
42 Возвращает SNew(STextBlock).Text(GetDisplayNameText())
```

<a id="sym-394134"></a>

## FNiagaraSimCacheOverviewSystemItem::GetType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheOverview.h, строка 50 · function

```
ENiagaraSimCacheOverviewItemType FNiagaraSimCacheOverviewSystemItem::GetType()
```

AST · строки 50–50

```
50 Возвращает ENiagaraSimCacheOverviewItemType::System
```

<a id="sym-394135"></a>

## FNiagaraSimCacheOverviewEmitterItem::GetType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheOverview.h, строка 55 · function

```
ENiagaraSimCacheOverviewItemType FNiagaraSimCacheOverviewEmitterItem::GetType()
```

AST · строки 55–55

```
55 Возвращает ENiagaraSimCacheOverviewItemType::Emitter
```

<a id="sym-394136"></a>

## FNiagaraSimCacheOverviewDataInterfaceItem::GetType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheOverview.h, строка 60 · function

```
ENiagaraSimCacheOverviewItemType FNiagaraSimCacheOverviewDataInterfaceItem::GetType()
```

AST · строки 60–60

```
60 Возвращает ENiagaraSimCacheOverviewItemType::DataInterface
```

<a id="sym-394137"></a>

## FNiagaraSimCacheOverviewDataInterfaceItem::GetDataInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheOverview.h, строка 61 · function

```
FNiagaraVariableBase FNiagaraSimCacheOverviewDataInterfaceItem::GetDataInterface()
```

AST · строки 61–61

```
61 Возвращает DataInterfaceReference
```

<a id="sym-394138"></a>

## FNiagaraSimCacheOverviewDebugDataItem::GetType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheOverview.h, строка 68 · function

```
ENiagaraSimCacheOverviewItemType FNiagaraSimCacheOverviewDebugDataItem::GetType()
```

AST · строки 68–68

```
68 Возвращает ENiagaraSimCacheOverviewItemType::DebugData
```

<a id="sym-394139"></a>

## SNiagaraSimCacheOverview::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheOverview.h, строка 74 · function

```
SNiagaraSimCacheOverview::SLATE_BEGIN_ARGS(SNiagaraSimCacheOverview)
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-394140"></a>

## SNiagaraSimCacheOverview::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheOverview.h, строка 75 · prototype

```
SNiagaraSimCacheOverview::SLATE_ARGUMENT(TSharedPtr<FNiagaraSimCacheViewModel>,SimCacheViewModel)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-394141"></a>

## SNiagaraSimCacheOverview::OnViewDataChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheOverview.h, строка 79 · prototype

```
void SNiagaraSimCacheOverview::OnViewDataChanged(bool)
```

[Разбор связанной реализации](symbols-0395.md#sym-394120)

<a id="sym-394142"></a>

## SNiagaraSimCacheOverview::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheOverview.h, строка 80 · prototype

```
void SNiagaraSimCacheOverview::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0395.md#sym-394121)

<a id="sym-394143"></a>

## SNiagaraSimCacheOverview::RebuildMainWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheOverview.h, строка 82 · prototype

```
void SNiagaraSimCacheOverview::RebuildMainWidget()
```

[Разбор связанной реализации](symbols-0395.md#sym-394122)

<a id="sym-394144"></a>

## SNiagaraSimCacheOverview::OnGenerateRowForItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheOverview.h, строка 83 · prototype

```
TSharedRef<ITableRow> SNiagaraSimCacheOverview::OnGenerateRowForItem(TSharedRef<FNiagaraSimCacheOverviewItem> Item,const TSharedRef<STableViewBase> & Owner)
```

[Разбор связанной реализации](symbols-0395.md#sym-394123)

<a id="sym-394145"></a>

## SNiagaraSimCacheOverview::OnListSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheOverview.h, строка 84 · prototype

```
void SNiagaraSimCacheOverview::OnListSelectionChanged(TSharedPtr<FNiagaraSimCacheOverviewItem> Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0395.md#sym-394124)

<a id="sym-394146"></a>

## SNiagaraSimCacheTreeItem::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.cpp, строка 15 · function

```
SNiagaraSimCacheTreeItem::SLATE_BEGIN_ARGS(SNiagaraSimCacheTreeItem)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-394147"></a>

## SNiagaraSimCacheTreeItem::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.cpp, строка 16 · function

```
SNiagaraSimCacheTreeItem::SLATE_ARGUMENT(TSharedPtr<FNiagaraSimCacheTreeItem>,Item)
```

Границы Ctags · строки 16–26

```
22 Записывает в Item значение InArgs._Item
23 Записывает в Owner значение InArgs._Owner
25 Вызывает RefreshContent()
```

<a id="sym-394148"></a>

## SNiagaraSimCacheTreeItem::RefreshContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.cpp, строка 28 · function

```
void SNiagaraSimCacheTreeItem::RefreshContent()
```

AST · строки 28–35

```
30 Операция — ChildSlot .Padding(2.0f) [ Item->GetRowWidget() ]
```

<a id="sym-394149"></a>

## SNiagaraSimCacheTreeViewFilterWidget::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.cpp, строка 44 · function

```
void SNiagaraSimCacheTreeViewFilterWidget::Construct(const FArguments & InArgs,TWeakPtr<FNiagaraSimCacheTreeItem> InTreeItem,TWeakPtr<SNiagaraSimCacheTreeView> InTreeView)
```

AST · строки 44–75

```
47 Записывает в WeakTreeItem значение InTreeItem
48 Записывает в WeakTreeView значение InTreeView
50 Операция — ChildSlot .HAlign(HAlign_Center) .Padding(3.0f) [ // Filter controls SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f) [ // Clear All SNew(SButton) .Text(LOCTEXT("ClearAll", "Clear All")) .OnClicked(this, &SNiagaraSimCacheTreeViewFilterWidget::OnClearAllReleased) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f) [ // Select All SNew(SButton) .Text(LOCTEXT("SelectAll", "Select All")) .OnClicked(this, &SNiagaraSimCacheTreeViewFilterWidget::OnSelectAllReleased) ] ]
```

<a id="sym-394150"></a>

## SNiagaraSimCacheTreeViewFilterWidget::OnClearAllReleased

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.cpp, строка 77 · function

```
FReply SNiagaraSimCacheTreeViewFilterWidget::OnClearAllReleased()
```

AST · строки 77–88

```
79 Объявляет — TSharedPtr<SNiagaraSimCacheTreeView> TreeView = WeakTreeView.Pin();
81 Если (TreeView.IsValid())
83   Вызывает TreeView->ClearFilterSelection()
84   Возвращает FReply::Handled()
87 Возвращает FReply::Unhandled()
```

<a id="sym-394151"></a>

## SNiagaraSimCacheTreeViewFilterWidget::OnSelectAllReleased

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.cpp, строка 90 · function

```
FReply SNiagaraSimCacheTreeViewFilterWidget::OnSelectAllReleased()
```

AST · строки 90–101

```
92 Объявляет — TSharedPtr<SNiagaraSimCacheTreeView> TreeView = WeakTreeView.Pin();
94 Если (TreeView.IsValid())
96   Вызывает TreeView->SelectAll()
97   Возвращает FReply::Handled()
100 Возвращает FReply::Unhandled()
```

<a id="sym-394152"></a>

## SSimCacheTreeViewVisibilityWidget::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.cpp, строка 105 · function

```
void SSimCacheTreeViewVisibilityWidget::Construct(const FArguments & InArgs,TWeakPtr<FNiagaraSimCacheTreeItem> InTreeItem,TWeakPtr<SNiagaraSimCacheTreeView> InWeakTreeView)
```

AST · строки 105–119

```
107 Записывает в WeakTreeItem значение InTreeItem
108 Записывает в WeakTreeView значение InWeakTreeView
110 Операция — ChildSlot .HAlign(HAlign_Center) .Padding(1.0f) [ SNew(SCheckBox) .OnCheckStateChanged(this, &SSimCacheTreeViewVisibilityWidget::OnCheckStateChanged) .IsChecked(this, &SSimCacheTreeViewVisibilityWidget::GetCheckedState) ]
```

<a id="sym-394153"></a>

## SSimCacheTreeViewVisibilityWidget::OnCheckStateChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.cpp, строка 121 · function

```
void SSimCacheTreeViewVisibilityWidget::OnCheckStateChanged(ECheckBoxState NewState)
```

AST · строки 121–130

```
123 Объявляет — TSharedPtr<SNiagaraSimCacheTreeView> TreeView = WeakTreeView.Pin();
124 Объявляет — TSharedPtr<FNiagaraSimCacheTreeItem> TreeItem = WeakTreeItem.Pin();
126 Если (TreeView.IsValid() && TreeItem.IsValid())
128   Вызывает TreeView->VisibilityButtonClicked(TreeItem.ToSharedRef())
```

<a id="sym-394154"></a>

## SSimCacheTreeViewVisibilityWidget::GetCheckedState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.cpp, строка 132 · function

```
ECheckBoxState SSimCacheTreeViewVisibilityWidget::GetCheckedState() const
```

AST · строки 132–143

```
134 Объявляет — TSharedPtr<SNiagaraSimCacheTreeView> TreeView = WeakTreeView.Pin();
135 Объявляет — TSharedPtr<FNiagaraSimCacheTreeItem> TreeItem = WeakTreeItem.Pin();
137 Если (TreeView.IsValid() && TreeItem.IsValid())
139   Возвращает TreeView->GetFilterCheckedState(TreeItem)
142 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-394155"></a>

## SNiagaraSimCacheTreeView::SetupRootEntries

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.cpp, строка 148 · function

```
void SNiagaraSimCacheTreeView::SetupRootEntries()
```

AST · строки 148–156

```
150 Объявляет — TArray<TSharedRef<FNiagaraSimCacheTreeItem>>* RootEntries = ViewModel->GetSelectedRootEntries();
152 Если (RootEntries && !RootEntries->IsEmpty())
154   Вызывает TreeView->SetItemExpansion((*RootEntries)[0], true)
```

<a id="sym-394156"></a>

## SNiagaraSimCacheTreeView::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.cpp, строка 158 · function

```
void SNiagaraSimCacheTreeView::Construct(const FArguments & InArgs)
```

AST · строки 158–181

```
160 Записывает в ViewModel значение InArgs._SimCacheViewModel
162 Вызывает ViewModel->OnBufferChanged().AddSP(this, &SNiagaraSimCacheTreeView::OnBufferChanged)
163 Вызывает ViewModel->OnSimCacheChanged().AddSP(this, &SNiagaraSimCacheTreeView::OnSimCacheChanged)
165 Вызывает ViewModel->BuildEntries(SharedThis(this))
167 Записывает в TreeView значение SNew(STreeView<TSharedRef<FNiagaraSimCacheTreeItem>>) .SelectionMode(ESelectionMode::Single) .TreeItemsSource(ViewModel->GetSelectedRootEntries()) .OnGenerateRow(this, &SNiagaraSimCacheTreeView::OnGenerateRow) .OnGeneratePinnedRow(this, &SNiagaraSimCacheTreeView::OnGenerateRow) .ShouldStackHierarchyHeaders(true) .OnGetChildren(this, &SNiagaraSimCacheTreeView::OnGetChildren)
175 Вызывает SetupRootEntries()
177 Операция — ChildSlot [ TreeView.ToSharedRef() ]
```

<a id="sym-394157"></a>

## SNiagaraSimCacheTreeView::OnGenerateRow

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.cpp, строка 184 · function

```
TSharedRef<ITableRow> SNiagaraSimCacheTreeView::OnGenerateRow(TSharedRef<FNiagaraSimCacheTreeItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 184–205

```
186 Объявляет — static const char* ItemStyles[] = { "NiagaraEditor.SimCache.SystemItem", "NiagaraEditor.SimCache.EmitterItem", "NiagaraEditor.SimCache.ComponentItem", "NiagaraEditor.SimCache.DataInterfaceItem", "NiagaraEditor.SimCache.DebugData" };
194 Операция — static_assert(UE_ARRAY_COUNT(ItemStyles) == int(ENiagaraSimCacheOverviewItemType::MAX), "Mismatch on style count");
196 Объявляет — ENiagaraSimCacheOverviewItemType StyleType = Item->GetType();
198 Возвращает SNew(STableRow<TSharedRef<FNiagaraSimCacheTreeItem>>, OwnerTable) .Style(FNiagaraEditorStyle::Get(), ItemStyles[static_cast<int32>(StyleType)]) [ SNew(SNiagaraSimCacheTreeItem) .Item(Item) .Owner(SharedThis(this)) ]
```

<a id="sym-394158"></a>

## SNiagaraSimCacheTreeView::OnGetChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.cpp, строка 207 · function

```
void SNiagaraSimCacheTreeView::OnGetChildren(TSharedRef<FNiagaraSimCacheTreeItem> InItem,TArray<TSharedRef<FNiagaraSimCacheTreeItem>> & OutChildren)
```

AST · строки 207–211

```
210 Записывает в OutChildren значение InItem.Get().Children
```

<a id="sym-394159"></a>

## SNiagaraSimCacheTreeView::OnBufferChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.cpp, строка 213 · function

```
void SNiagaraSimCacheTreeView::OnBufferChanged()
```

AST · строки 213–222

```
215 Вызывает TreeView->RequestTreeRefresh()
217 Объявляет — TArray<TSharedRef<FNiagaraSimCacheTreeItem>>* RootEntries = ViewModel->GetSelectedRootEntries();
218 Если (RootEntries->Num() > 0)
220   Вызывает TreeView->SetItemExpansion((*RootEntries)[0], true)
```

<a id="sym-394160"></a>

## SNiagaraSimCacheTreeView::OnSimCacheChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.cpp, строка 224 · function

```
void SNiagaraSimCacheTreeView::OnSimCacheChanged()
```

AST · строки 224–228

```
226 Вызывает ViewModel->BuildEntries(SharedThis(this))
227 Вызывает SetupRootEntries()
```

<a id="sym-394161"></a>

## SNiagaraSimCacheTreeView::GetFilterCheckedState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.cpp, строка 230 · function

```
ECheckBoxState SNiagaraSimCacheTreeView::GetFilterCheckedState(TSharedPtr<FNiagaraSimCacheTreeItem> InItem) const
```

AST · строки 230–253

```
233 Если (InItem->Children.Num() == 0)
235   Возвращает ViewModel->IsComponentFiltered(InItem->GetFilterName()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
239 Объявляет — TOptional<ECheckBoxState> IsChecked;
240 Перебор — for (const TSharedRef<FNiagaraSimCacheTreeItem>& ChildItem : InItem->Children)
242   Объявляет — const ECheckBoxState ChildCheckState = GetFilterCheckedState(ChildItem);
243   Если (!IsChecked.IsSet())
245     Записывает в IsChecked значение ChildCheckState
247   Иначе
247     Если (ChildCheckState != IsChecked.GetValue())
249       Возвращает ECheckBoxState::Undetermined
252 Возвращает IsChecked.Get(ECheckBoxState::Unchecked)
```

<a id="sym-394162"></a>

## SNiagaraSimCacheTreeView::VisibilityButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.cpp, строка 255 · function

```
void SNiagaraSimCacheTreeView::VisibilityButtonClicked(TSharedRef<FNiagaraSimCacheTreeItem> InItem)
```

AST · строки 255–269

```
258 Если (InItem->Children.Num() == 0)
260   Вызывает ViewModel->ToggleComponentFiltered(InItem->GetFilterName())
261   Завершает вызов без значения
265 Перебор — for (const TSharedRef<FNiagaraSimCacheTreeItem>& ChildItem : InItem->Children)
267   Вызывает VisibilityButtonClicked(ChildItem)
```

<a id="sym-394163"></a>

## SNiagaraSimCacheTreeView::IsItemSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.cpp, строка 271 · function

```
bool SNiagaraSimCacheTreeView::IsItemSelected(TSharedRef<FNiagaraSimCacheTreeItem> InItem)
```

AST · строки 271–274

```
273 Возвращает TreeView->GetSelectedItems().Contains(InItem)
```

<a id="sym-394164"></a>

## SNiagaraSimCacheTreeView::ClearFilterSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.cpp, строка 276 · function

```
void SNiagaraSimCacheTreeView::ClearFilterSelection()
```

Передаёт управление ViewModel->SetAllComponentFiltered с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 276–279

```
278 Вызывает ViewModel->SetAllComponentFiltered(false)
```

<a id="sym-394165"></a>

## SNiagaraSimCacheTreeView::SelectAll

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.cpp, строка 281 · function

```
void SNiagaraSimCacheTreeView::SelectAll()
```

AST · строки 281–289

```
283 Если (!ViewModel->IsCacheValid())
285   Завершает вызов без значения
288 Вызывает ViewModel->SetAllComponentFiltered(true)
```

<a id="sym-394166"></a>

## SNiagaraSimCacheTreeView::ShouldShowComponentView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.cpp, строка 291 · function

```
bool SNiagaraSimCacheTreeView::ShouldShowComponentView() const
```

AST · строки 291–303

```
293 Если (ViewModel)
295   Выбор ветви — switch (ViewModel->GetSelectionMode())
297     Ветка FNiagaraSimCacheViewModel::ESelectionMode::SystemInstance
298     Ветка FNiagaraSimCacheViewModel::ESelectionMode::Emitter
299       Возвращает true
302 Возвращает false
```

<a id="sym-394167"></a>

## SNiagaraSimCacheTreeViewFilterWidget::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 22 · function

```
SNiagaraSimCacheTreeViewFilterWidget::SLATE_BEGIN_ARGS(SNiagaraSimCacheTreeViewFilterWidget)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-394168"></a>

## SNiagaraSimCacheTreeViewFilterWidget::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 23 · prototype

```
SNiagaraSimCacheTreeViewFilterWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-394169"></a>

## SNiagaraSimCacheTreeViewFilterWidget::OnClearAllReleased

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 30 · prototype

```
FReply SNiagaraSimCacheTreeViewFilterWidget::OnClearAllReleased()
```

[Разбор связанной реализации](symbols-0395.md#sym-394150)

<a id="sym-394170"></a>

## SNiagaraSimCacheTreeViewFilterWidget::OnSelectAllReleased

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 31 · prototype

```
FReply SNiagaraSimCacheTreeViewFilterWidget::OnSelectAllReleased()
```

[Разбор связанной реализации](symbols-0395.md#sym-394151)

<a id="sym-394171"></a>

## SSimCacheTreeViewVisibilityWidget::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 43 · function

```
SSimCacheTreeViewVisibilityWidget::SLATE_BEGIN_ARGS(SSimCacheTreeViewVisibilityWidget)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-394172"></a>

## SSimCacheTreeViewVisibilityWidget::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 44 · prototype

```
SSimCacheTreeViewVisibilityWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-394173"></a>

## SSimCacheTreeViewVisibilityWidget::OnCheckStateChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 49 · prototype

```
void SSimCacheTreeViewVisibilityWidget::OnCheckStateChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0395.md#sym-394153)

<a id="sym-394174"></a>

## SSimCacheTreeViewVisibilityWidget::GetCheckedState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 50 · prototype

```
ECheckBoxState SSimCacheTreeViewVisibilityWidget::GetCheckedState() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394154)

<a id="sym-394175"></a>

## SNiagaraSimCacheTreeView::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 60 · function

```
SNiagaraSimCacheTreeView::SLATE_BEGIN_ARGS(SNiagaraSimCacheTreeView)
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-394176"></a>

## SNiagaraSimCacheTreeView::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 61 · prototype

```
SNiagaraSimCacheTreeView::SLATE_ARGUMENT(TSharedPtr<FNiagaraSimCacheViewModel>,SimCacheViewModel)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-394177"></a>

## SNiagaraSimCacheTreeView::SetupRootEntries

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 65 · prototype

```
void SNiagaraSimCacheTreeView::SetupRootEntries()
```

[Разбор связанной реализации](symbols-0395.md#sym-394155)

<a id="sym-394178"></a>

## SNiagaraSimCacheTreeView::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 66 · prototype

```
void SNiagaraSimCacheTreeView::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0395.md#sym-394156)

<a id="sym-394179"></a>

## SNiagaraSimCacheTreeView::GetFilterCheckedState

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 67 · prototype

```
ECheckBoxState SNiagaraSimCacheTreeView::GetFilterCheckedState(TSharedPtr<FNiagaraSimCacheTreeItem> InItem) const
```

[Разбор связанной реализации](symbols-0395.md#sym-394161)

<a id="sym-394180"></a>

## SNiagaraSimCacheTreeView::VisibilityButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 68 · prototype

```
void SNiagaraSimCacheTreeView::VisibilityButtonClicked(TSharedRef<FNiagaraSimCacheTreeItem> InItem)
```

[Разбор связанной реализации](symbols-0395.md#sym-394162)

<a id="sym-394181"></a>

## SNiagaraSimCacheTreeView::IsItemSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 69 · prototype

```
bool SNiagaraSimCacheTreeView::IsItemSelected(TSharedRef<FNiagaraSimCacheTreeItem> InItem)
```

[Разбор связанной реализации](symbols-0395.md#sym-394163)

<a id="sym-394182"></a>

## SNiagaraSimCacheTreeView::ClearFilterSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 70 · prototype

```
void SNiagaraSimCacheTreeView::ClearFilterSelection()
```

[Разбор связанной реализации](symbols-0395.md#sym-394164)

<a id="sym-394183"></a>

## SNiagaraSimCacheTreeView::SelectAll

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 71 · prototype

```
void SNiagaraSimCacheTreeView::SelectAll()
```

[Разбор связанной реализации](symbols-0395.md#sym-394165)

<a id="sym-394184"></a>

## SNiagaraSimCacheTreeView::ShouldShowComponentView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 72 · prototype

```
bool SNiagaraSimCacheTreeView::ShouldShowComponentView() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394166)

<a id="sym-394185"></a>

## SNiagaraSimCacheTreeView::OnGenerateRow

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 75 · prototype

```
TSharedRef<ITableRow> SNiagaraSimCacheTreeView::OnGenerateRow(TSharedRef<FNiagaraSimCacheTreeItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0395.md#sym-394157)

<a id="sym-394186"></a>

## SNiagaraSimCacheTreeView::OnGetChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 77 · prototype

```
void SNiagaraSimCacheTreeView::OnGetChildren(TSharedRef<FNiagaraSimCacheTreeItem> InItem,TArray<TSharedRef<FNiagaraSimCacheTreeItem>> & OutChildren)
```

[Разбор связанной реализации](symbols-0395.md#sym-394158)

<a id="sym-394187"></a>

## SNiagaraSimCacheTreeView::OnBufferChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 79 · prototype

```
void SNiagaraSimCacheTreeView::OnBufferChanged()
```

[Разбор связанной реализации](symbols-0395.md#sym-394159)

<a id="sym-394188"></a>

## FNiagaraSimCacheTreeItem::FNiagaraSimCacheTreeItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 90 · function

```
FNiagaraSimCacheTreeItem::FNiagaraSimCacheTreeItem(TWeakPtr<SNiagaraSimCacheTreeView> InOwner)
```

Выполняет присваивание Owner из InOwner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–93

```
92 Записывает в Owner значение InOwner
```

<a id="sym-394189"></a>

## FNiagaraSimCacheTreeItem::~FNiagaraSimCacheTreeItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 95 · function

```
FNiagaraSimCacheTreeItem::~FNiagaraSimCacheTreeItem()
```

Передаёт управление Children.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает Children.Empty()
```

<a id="sym-394190"></a>

## FNiagaraSimCacheTreeItem::GetFilterName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 100 · function

```
FString FNiagaraSimCacheTreeItem::GetFilterName()
```

AST · строки 100–103

```
102 Возвращает FilterName
```

<a id="sym-394191"></a>

## FNiagaraSimCacheTreeItem::SetFilterName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 105 · function

```
void FNiagaraSimCacheTreeItem::SetFilterName(FString NewName)
```

Выполняет присваивание FilterName из NewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–108

```
107 Записывает в FilterName значение NewName
```

<a id="sym-394192"></a>

## FNiagaraSimCacheTreeItem::GetRootItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 110 · function

```
FNiagaraSimCacheTreeItem * FNiagaraSimCacheTreeItem::GetRootItem()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 110–113

```
112 Возвращает this
```

<a id="sym-394193"></a>

## FNiagaraSimCacheTreeItem::AddChild

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 115 · function

```
void FNiagaraSimCacheTreeItem::AddChild(TSharedRef<FNiagaraSimCacheTreeItem> NewChild)
```

Передаёт управление Children.AddUnique с аргументами NewChild. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает Children.AddUnique(NewChild)
```

<a id="sym-394194"></a>

## FNiagaraSimCacheTreeItem::GetType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 120 · function

```
ENiagaraSimCacheOverviewItemType FNiagaraSimCacheTreeItem::GetType()
```

AST · строки 120–120

```
120 Возвращает ENiagaraSimCacheOverviewItemType::System
```

<a id="sym-394195"></a>

## FNiagaraSimCacheTreeItem::GetRowWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 122 · function

```
TSharedRef<SWidget> FNiagaraSimCacheTreeItem::GetRowWidget()
```

AST · строки 122–146

```
124 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(GetDisplayNameText()) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SNiagaraSimCacheTreeViewFilterWidget, SharedThis(this), Owner) .Visibility_Lambda([this]() { if (TSharedPtr<SNiagaraSimCacheTreeView> TreeView = Owner.Pin()) { return TreeView->ShouldShowComponentView() ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; }) ]
```

<a id="sym-394196"></a>

## FNiagaraSimCacheTreeItem::GetRowWidget::__anon39ff66820102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 138 · function

```
FNiagaraSimCacheTreeItem::GetRowWidget::__anon39ff66820102()
```

Лямбда AST · строки 138–144

```
137 Захват лямбды — [this]
139 Если (TSharedPtr<SNiagaraSimCacheTreeView> TreeView = Owner.Pin())
141   Возвращает TreeView->ShouldShowComponentView() ? EVisibility::Visible : EVisibility::Collapsed
143 Возвращает EVisibility::Collapsed
```

<a id="sym-394197"></a>

## FNiagaraSimCacheEmitterTreeItem::FNiagaraSimCacheEmitterTreeItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 158 · function

```
FNiagaraSimCacheEmitterTreeItem::FNiagaraSimCacheEmitterTreeItem(TWeakPtr<SNiagaraSimCacheTreeView> InOwner)
```

AST · строки 158–160

```
158 Инициализирует — : FNiagaraSimCacheTreeItem(InOwner)
159 Пустое тело функции.
```

<a id="sym-394198"></a>

## FNiagaraSimCacheEmitterTreeItem::~FNiagaraSimCacheEmitterTreeItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 162 · prototype

```
FNiagaraSimCacheEmitterTreeItem::~FNiagaraSimCacheEmitterTreeItem()
```

Явное объявление · строки 162–162

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-394199"></a>

## FNiagaraSimCacheEmitterTreeItem::GetType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 164 · function

```
ENiagaraSimCacheOverviewItemType FNiagaraSimCacheEmitterTreeItem::GetType()
```

AST · строки 164–164

```
164 Возвращает ENiagaraSimCacheOverviewItemType::Emitter
```

<a id="sym-394200"></a>

## FNiagaraSimCacheDataInterfaceTreeItem::FNiagaraSimCacheDataInterfaceTreeItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 169 · function

```
FNiagaraSimCacheDataInterfaceTreeItem::FNiagaraSimCacheDataInterfaceTreeItem(TWeakPtr<SNiagaraSimCacheTreeView> InOwner)
```

AST · строки 169–171

```
169 Инициализирует — : FNiagaraSimCacheTreeItem(InOwner)
170 Пустое тело функции.
```

<a id="sym-394201"></a>

## FNiagaraSimCacheDataInterfaceTreeItem::~FNiagaraSimCacheDataInterfaceTreeItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 173 · prototype

```
FNiagaraSimCacheDataInterfaceTreeItem::~FNiagaraSimCacheDataInterfaceTreeItem()
```

Явное объявление · строки 173–173

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-394202"></a>

## FNiagaraSimCacheDataInterfaceTreeItem::GetType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 175 · function

```
ENiagaraSimCacheOverviewItemType FNiagaraSimCacheDataInterfaceTreeItem::GetType()
```

AST · строки 175–175

```
175 Возвращает ENiagaraSimCacheOverviewItemType::DataInterface
```

<a id="sym-394203"></a>

## FNiagaraSimCacheDebugDataTreeItem::FNiagaraSimCacheDebugDataTreeItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 182 · function

```
FNiagaraSimCacheDebugDataTreeItem::FNiagaraSimCacheDebugDataTreeItem(TWeakPtr<SNiagaraSimCacheTreeView> InOwner)
```

AST · строки 182–184

```
182 Инициализирует — : FNiagaraSimCacheTreeItem(InOwner)
183 Пустое тело функции.
```

<a id="sym-394204"></a>

## FNiagaraSimCacheDebugDataTreeItem::~FNiagaraSimCacheDebugDataTreeItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 186 · prototype

```
FNiagaraSimCacheDebugDataTreeItem::~FNiagaraSimCacheDebugDataTreeItem()
```

Явное объявление · строки 186–186

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-394205"></a>

## FNiagaraSimCacheDebugDataTreeItem::GetType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 188 · function

```
ENiagaraSimCacheOverviewItemType FNiagaraSimCacheDebugDataTreeItem::GetType()
```

AST · строки 188–188

```
188 Возвращает ENiagaraSimCacheOverviewItemType::DebugData
```

<a id="sym-394206"></a>

## FNiagaraSimCacheComponentTreeItem::FNiagaraSimCacheComponentTreeItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 193 · function

```
FNiagaraSimCacheComponentTreeItem::FNiagaraSimCacheComponentTreeItem(TWeakPtr<SNiagaraSimCacheTreeView> InOwner)
```

AST · строки 193–195

```
193 Инициализирует — : FNiagaraSimCacheTreeItem(InOwner)
194 Пустое тело функции.
```

<a id="sym-394207"></a>

## FNiagaraSimCacheComponentTreeItem::~FNiagaraSimCacheComponentTreeItem

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 197 · prototype

```
FNiagaraSimCacheComponentTreeItem::~FNiagaraSimCacheComponentTreeItem()
```

Явное объявление · строки 197–197

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-394208"></a>

## FNiagaraSimCacheComponentTreeItem::GetType

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 199 · function

```
ENiagaraSimCacheOverviewItemType FNiagaraSimCacheComponentTreeItem::GetType()
```

AST · строки 199–199

```
199 Возвращает ENiagaraSimCacheOverviewItemType::Component
```

<a id="sym-394209"></a>

## FNiagaraSimCacheComponentTreeItem::GetRowWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 201 · function

```
TSharedRef<SWidget> FNiagaraSimCacheComponentTreeItem::GetRowWidget()
```

AST · строки 201–254

```
203 Объявляет — TSharedRef<SHorizontalBox> Contents = SNew(SHorizontalBox);
206 Объявляет — FSlateBrush const* IconBrush = TypeDef.IsSet() && TypeDef.GetValue().IsStatic() ? FNiagaraEditorStyle::Get().GetBrush(TEXT("NiagaraEditor.StaticIcon")) : FAppStyle::GetBrush(TEXT("Kismet.AllClasses.VariableIcon"));
207 Объявляет — const FLinearColor TypeColor = TypeDef.IsSet() ? UEdGraphSchema_Niagara::GetTypeColor(TypeDef.GetValue()) : FLinearColor::Black;
208 Объявляет — const FText ToolTipText = TypeDef.IsSet() ? TypeDef.GetValue().GetNameText() : FText();
210 Операция — Contents->AddSlot() .HAlign(HAlign_Left) .AutoWidth() [ SNew(SScaleBox) [ SNew(SNiagaraIconWidget) .IconToolTip(ToolTipText) .IconBrush(IconBrush) .IconColor(TypeColor) .SecondaryIconBrush(FAppStyle::GetBrush(TEXT("NoBrush"))) .SecondaryIconColor(TypeColor) ] ]
227 Операция — Contents->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .FillWidth(1.0f) .Padding(5, 0) [ SNew(STextBlock) .Text(GetDisplayNameText()) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText")) ]
238 Операция — Contents->AddSlot() .HAlign(HAlign_Right) .AutoWidth() [ SAssignNew(VisibilityWidget, SSimCacheTreeViewVisibilityWidget, SharedThis(this), Owner) .Visibility_Lambda([this]() { if (TSharedPtr<SNiagaraSimCacheTreeView> TreeView = Owner.Pin()) { return TreeView->ShouldShowComponentView() ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; }) ]
253 Возвращает Contents
```

<a id="sym-394210"></a>

## FNiagaraSimCacheComponentTreeItem::GetRowWidget::__anon39ff66820202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheTreeView.h, строка 244 · function

```
FNiagaraSimCacheComponentTreeItem::GetRowWidget::__anon39ff66820202()
```

Лямбда AST · строки 244–250

```
243 Захват лямбды — [this]
245 Если (TSharedPtr<SNiagaraSimCacheTreeView> TreeView = Owner.Pin())
247   Возвращает TreeView->ShouldShowComponentView() ? EVisibility::Visible : EVisibility::Collapsed
249 Возвращает EVisibility::Collapsed
```

<a id="sym-394211"></a>

## SSimCacheDataBufferRowWidget::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.cpp, строка 23 · function

```
SSimCacheDataBufferRowWidget::SLATE_BEGIN_ARGS(SSimCacheDataBufferRowWidget)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-394212"></a>

## SSimCacheDataBufferRowWidget::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.cpp, строка 24 · function

```
SSimCacheDataBufferRowWidget::SLATE_ARGUMENT(TSharedPtr<int32>,RowIndexPtr)
```

Границы Ctags · строки 24–41

```
33 Записывает в RowIndexPtr значение InArgs._RowIndexPtr
34 Записывает в SimCacheViewModel значение InArgs._SimCacheViewModel
36 Вызывает SMultiColumnTableRow<TSharedPtr<int32>>::Construct( FSuperRowType::FArguments() .Style(FAppStyle::Get(), "DataTableEditor.CellListViewRow"), InOwnerTableView )
```

<a id="sym-394213"></a>

## SSimCacheDataBufferRowWidget::GenerateWidgetForColumn

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.cpp, строка 43 · function

```
TSharedRef<SWidget> SSimCacheDataBufferRowWidget::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 43–62

```
46 Если (!SimCacheViewModel.Get()->IsCacheValid())
48   Возвращает SNullWidget::NullWidget
51 Объявляет — const int32 InstanceIndex = *RowIndexPtr;
53 Если (InColumnName == NAME_Instance)
55   Возвращает SNew(STextBlock) .Text(FText::AsNumber(InstanceIndex))
59 Возвращает SNew(STextBlock) .Text(SimCacheViewModel->GetComponentText(InColumnName, InstanceIndex))
```

<a id="sym-394214"></a>

## SNiagaraSimCacheView::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.cpp, строка 68 · function

```
void SNiagaraSimCacheView::Construct(const FArguments & InArgs)
```

AST · строки 68–185

```
70 Записывает в SimCacheViewModel значение InArgs._SimCacheViewModel
72 Вызывает SimCacheViewModel->OnViewDataChanged().AddSP(this, &SNiagaraSimCacheView::OnViewDataChanged)
73 Вызывает SimCacheViewModel->OnSimCacheChanged().AddSP(this, &SNiagaraSimCacheView::OnSimCacheChanged)
74 Вызывает SimCacheViewModel->OnBufferChanged().AddSP(this, &SNiagaraSimCacheView::OnBufferChanged)
76 Записывает в HeaderRowWidget значение SNew(SHeaderRow)
78 Вызывает UpdateListView()
80 Объявляет — TSharedRef<SScrollBar> HorizontalScrollBar = SNew(SScrollBar) .AlwaysShowScrollbar(true) .Thickness(12.0f) .Orientation(Orient_Horizontal);
85 Объявляет — TSharedRef<SScrollBar> VerticalScrollBar = SNew(SScrollBar) .AlwaysShowScrollbar(true) .Thickness(12.0f) .Orientation(Orient_Vertical);
90 Записывает в CustomDisplayScrollBar значение SNew(SScrollBar) .AlwaysShowScrollbar(false) .Thickness(12.0f) .Orientation(Orient_Vertical)
97 Вызывает SAssignNew(ListViewWidget, SListView<TSharedPtr<int32>>) .ListItemsSource(&RowItems) .OnGenerateRow(this, &SNiagaraSimCacheView::MakeRowWidget) .Visibility(EVisibility::Visible) .SelectionMode(ESelectionMode::Single) .ExternalScrollbar(VerticalScrollBar) .ConsumeMouseWheel(EConsumeMouseWheel::Always) .AllowOverscroll(EAllowOverscroll::No) .HeaderRow(HeaderRowWidget)
108 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SScrollBox) .Orientation(Orient_Horizontal) .ExternalScrollbar(HorizontalScrollBar) + SScrollBox::Slot() [ // switcher for spreadsheet / data interfaces SAssignNew(SwitchWidget, SWidgetSwitcher) .WidgetIndex_Lambda( [this] { switch (SimCacheViewModel->GetSelectionMode()) { case FNiagaraSimCacheViewModel::ESelectionMode::SystemInstance: case FNiagaraSimCacheViewModel::ESelectionMode::Emitter: return 0; default: return 1; } } ) +SWidgetSwitcher::Slot() [ ListViewWidget.ToSharedRef() ] +SWidgetSwitcher::Slot() [ SNullWidget::NullWidget ] ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda( [this] { switch (SimCacheViewModel->GetSelectionMode()) { case FNiagaraSimCacheViewModel::ESelectionMode::SystemInstance: case FNiagaraSimCacheViewModel::ESelectionMode::Emitter: return 0; case FNiagaraSimCacheViewModel::ESelectionMode::DataInterface: return 1; case FNiagaraSimCacheViewModel::ESelectionMode::DebugData: return 2; default: checkNoEntry(); return 0; } } ) +SWidgetSwitcher::Slot() [ VerticalScrollBar ] +SWidgetSwitcher::Slot() [ CustomDisplayScrollBar.ToSharedRef() ] +SWidgetSwitcher::Slot() [ SNullWidget::NullWidget ] ] ] + SVerticalBox::Slot() .AutoHeight() [ HorizontalScrollBar ] ]
```

<a id="sym-394215"></a>

## SNiagaraSimCacheView::Construct::__anon14f89ded0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.cpp, строка 127 · function

```
SNiagaraSimCacheView::Construct::__anon14f89ded0102
```

Лямбда AST · строки 127–134

```
126 Захват лямбды — [this]
128 Выбор ветви — switch (SimCacheViewModel->GetSelectionMode())
130   Ветка FNiagaraSimCacheViewModel::ESelectionMode::SystemInstance
131   Ветка FNiagaraSimCacheViewModel::ESelectionMode::Emitter
131     Возвращает 0
132   Ветка default
132     Возвращает 1
```

<a id="sym-394216"></a>

## SNiagaraSimCacheView::Construct::__anon14f89ded0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.cpp, строка 152 · function

```
SNiagaraSimCacheView::Construct::__anon14f89ded0202
```

Лямбда AST · строки 152–163

```
151 Захват лямбды — [this]
153 Выбор ветви — switch (SimCacheViewModel->GetSelectionMode())
155   Ветка FNiagaraSimCacheViewModel::ESelectionMode::SystemInstance
156   Ветка FNiagaraSimCacheViewModel::ESelectionMode::Emitter
156     Возвращает 0
157   Ветка FNiagaraSimCacheViewModel::ESelectionMode::DataInterface
157     Возвращает 1
158   Ветка FNiagaraSimCacheViewModel::ESelectionMode::DebugData
158     Возвращает 2
159   Ветка default
160     Вызывает checkNoEntry()
161     Возвращает 0
```

<a id="sym-394217"></a>

## SNiagaraSimCacheView::MakeRowWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.cpp, строка 187 · function

```
TSharedRef<ITableRow> SNiagaraSimCacheView::MakeRowWidget(const TSharedPtr<int32> RowIndexPtr,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 187–193

```
189 Возвращает SNew(SSimCacheDataBufferRowWidget, OwnerTable) .RowIndexPtr(RowIndexPtr) .SimCacheViewModel(SimCacheViewModel)
```

<a id="sym-394218"></a>

## SNiagaraSimCacheView::UpdateCustomDisplayWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.cpp, строка 195 · function

```
void SNiagaraSimCacheView::UpdateCustomDisplayWidget()
```

AST · строки 195–277

```
197 Перебор — for (TSharedPtr<SWidget> Widget : CustomDisplayWidgets)
199   Вызывает SwitchWidget->RemoveSlot(Widget.ToSharedRef())
201 Вызывает CustomDisplayWidgets.Empty()
203 Объявляет — TSharedRef<SVerticalBox> WidgetBox = SNew(SVerticalBox);
205 Объявляет — TOptional<FText> MissingCustomDisplayText;
206 Выбор ветви — switch (SimCacheViewModel->GetSelectionMode())
208   Ветка FNiagaraSimCacheViewModel::ESelectionMode::DataInterface
210     Объявляет — const FNiagaraVariableBase DIVariable = SimCacheViewModel->GetSelectedDataInterface();
212     Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FModuleManager::GetModuleChecked<FNiagaraEditorModule>("NiagaraEditor");
213     Перебор — for (TSharedRef<INiagaraDataInterfaceSimCacheVisualizer> Visualizer : NiagaraEditorModule.FindDataInterfaceCacheVisualizer(DIVariable.GetType().GetClass()))
215       Если (const UObject* DataObject = SimCacheViewModel->GetSelectedDataInterfaceStorage())
217         Объявляет — TSharedPtr<SWidget> VisualizerWidget = Visualizer->CreateWidgetFor(DataObject, SimCacheViewModel);
218         Вызывает CustomDisplayWidgets.Add(VisualizerWidget)
219         Вызывает WidgetBox->AddSlot() .AutoHeight() .AttachWidget(VisualizerWidget.ToSharedRef())
225     Если (CustomDisplayWidgets.Num() == 0)
227       Записывает в MissingCustomDisplayText значение FText::Format(LOCTEXT("NoDataInterfaceVisualizer", "No valid visualizer found for data interface '{0}'"), DIVariable.GetType().GetNameText())
229     Выходит из ближайшего цикла или switch — break;
232   Ветка FNiagaraSimCacheViewModel::ESelectionMode::DebugData
234     Если (SimCacheViewModel->GetCacheDebugData())
236       Объявляет — TSharedPtr<SWidget> DebugDataWidget = SNew(SNiagaraSimCacheDebugDataView) .SimCacheViewModel(SimCacheViewModel);
240       Вызывает CustomDisplayWidgets.Add(DebugDataWidget)
242       Вызывает WidgetBox->AddSlot() .AutoHeight() .AttachWidget(DebugDataWidget.ToSharedRef())
246     Иначе
248       Записывает в MissingCustomDisplayText значение LOCTEXT("NoDebugData", "Data Data not found inside cache")
250     Выходит из ближайшего цикла или switch — break;
254 Если (MissingCustomDisplayText.IsSet())
256   Объявляет — TSharedPtr<SWidget> VisualizerWidget = SNew(SBox) .Padding(10) [ SNew(STextBlock) .Text(MissingCustomDisplayText.GetValue()) ];
262   Вызывает CustomDisplayWidgets.Add(VisualizerWidget)
263   Вызывает WidgetBox->AddSlot() .AutoHeight() .AttachWidget(VisualizerWidget.ToSharedRef())
268 Вызывает SwitchWidget->AddSlot(1).AttachWidget( SNew(SScrollBox) .Orientation(Orient_Vertical) .ExternalScrollbar(CustomDisplayScrollBar) + SScrollBox::Slot() [ WidgetBox ] )
```

<a id="sym-394219"></a>

## SNiagaraSimCacheView::UpdateListView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.cpp, строка 279 · function

```
void SNiagaraSimCacheView::UpdateListView()
```

AST · строки 279–289

```
281 Вызывает GenerateColumns()
282 Вызывает GenerateRows()
283 Вызывает SortRows()
285 Если (ListViewWidget)
287   Вызывает ListViewWidget->RequestListRefresh()
```

<a id="sym-394220"></a>

## SNiagaraSimCacheView::GenerateColumns

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.cpp, строка 291 · function

```
void SNiagaraSimCacheView::GenerateColumns()
```

AST · строки 291–360

```
294 Если (SimCacheViewModel->IsCacheValid() == false)
296   Вызывает HeaderRowWidget->ClearColumns()
297   Вызывает HeaderRowWidget->RefreshColumns()
298   Завершает вызов без значения
302 Объявляет — bool bRebuildColumns = true;
304 Объявляет — TConstArrayView<FNiagaraSimCacheViewModel::FComponentInfo> SelectedComponents = SimCacheViewModel->GetSelectedComponentInfos();
305 Если (HeaderRowWidget->GetColumns().Num() == SelectedComponents.Num() + 1)
307   Записывает в bRebuildColumns значение false
308   Цикл — for (int32 i = 0; i < SelectedComponents.Num(); ++i)
310     Если (HeaderRowWidget->GetColumns()[i + 1].ColumnId != SelectedComponents[i].Name)
312       Записывает в bRebuildColumns значение true
313       Выходит из ближайшего цикла или switch — break;
319 Если (bRebuildColumns)
321   Объявляет — constexpr float ManualWidth = 125.0f;
322   Вызывает HeaderRowWidget->ClearColumns()
324   Если (SimCacheViewModel->IsCacheValid())
327     Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(NAME_Instance) .DefaultLabel(FText::FromName(NAME_Instance)) .HAlignHeader(EHorizontalAlignment::HAlign_Center) .VAlignHeader(EVerticalAlignment::VAlign_Fill) .HAlignCell(EHorizontalAlignment::HAlign_Center) .VAlignCell(EVerticalAlignment::VAlign_Fill) .ManualWidth(ManualWidth) .SortMode(this, &SNiagaraSimCacheView::GetColumnSortMode, NAME_Instance) .OnSort(this, &SNiagaraSimCacheView::OnColumnNameSortModeChanged) )
340     Перебор — for (const FNiagaraSimCacheViewModel::FComponentInfo& ComponentInfo : SelectedComponents)
342       Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(ComponentInfo.Name) .DefaultLabel(FText::FromName(ComponentInfo.Name)) .HAlignHeader(EHorizontalAlignment::HAlign_Center) .VAlignHeader(EVerticalAlignment::VAlign_Fill) .HAlignCell(EHorizontalAlignment::HAlign_Center) .VAlignCell(EVerticalAlignment::VAlign_Fill) .FillWidth(1.0f) .ManualWidth(ManualWidth) .ShouldGenerateWidget(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &SNiagaraSimCacheView::GetShouldGenerateWidget, ComponentInfo.Name))) .SortMode(this, &SNiagaraSimCacheView::GetColumnSortMode, ComponentInfo.Name) .OnSort(this, &SNiagaraSimCacheView::OnColumnNameSortModeChanged) )
359 Вызывает HeaderRowWidget->RefreshColumns()
```

<a id="sym-394221"></a>

## SNiagaraSimCacheView::GenerateRows

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.cpp, строка 362 · function

```
void SNiagaraSimCacheView::GenerateRows()
```

AST · строки 362–375

```
364 Если (SimCacheViewModel->IsCacheValid() == false )
366   Вызывает RowItems.Empty()
367   Завершает вызов без значения
370 Вызывает RowItems.Reset(SimCacheViewModel->GetNumInstances())
371 Цикл — for (int32 i = 0; i < SimCacheViewModel->GetNumInstances(); ++i)
373   Вызывает RowItems.Emplace(MakeShared<int32>(i))
```

<a id="sym-394222"></a>

## SNiagaraSimCacheView::SortRows

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.cpp, строка 377 · function

```
void SNiagaraSimCacheView::SortRows()
```

AST · строки 377–414

```
379 Если (RowItems.Num() == 0)
381   Завершает вызов без значения
385 Объявляет — const int32 ColumnIndex = SimCacheViewModel->GetSelectedComponentInfos().IndexOfByPredicate([ColumnName=SortColumnName](const FNiagaraSimCacheViewModel::FComponentInfo& ComponentInfo) { return ComponentInfo.Name == ColumnName; });
386 Если (ColumnIndex == INDEX_NONE)
388   Записывает в SortColumnName значение NAME_Instance
392 Если (SortColumnName == NAME_Instance)
394   Если ( SortMode == EColumnSortMode::Ascending )
396     Вызывает RowItems.Sort([](const TSharedPtr<int32>& Lhs, const TSharedPtr<int32>& Rhs) { return *Lhs <= *Rhs; })
398   Иначе
400     Вызывает RowItems.Sort([](const TSharedPtr<int32>& Lhs, const TSharedPtr<int32>& Rhs) { return *Lhs > *Rhs; })
404 Иначе
406   Объявляет — const bool bAscending = SortMode == EColumnSortMode::Ascending;
407   Вызывает RowItems.Sort( [ViewModel=SimCacheViewModel.Get(), bAscending, ColumnIndex](const TSharedPtr<int32>& Lhs, const TSharedPtr<int32>& Rhs) { return ViewModel->CompareComponent(ColumnIndex, *Lhs, *Rhs, bAscending); } )
```

<a id="sym-394223"></a>

## SNiagaraSimCacheView::SortRows::__anon14f89ded0302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.cpp, строка 385 · function

```
SNiagaraSimCacheView::SortRows::__anon14f89ded0302(const FNiagaraSimCacheViewModel::FComponentInfo& ComponentInfo)
```

Лямбда AST · строки 385–385

```
385 Захват лямбды — [ColumnName=SortColumnName]
385 Возвращает ComponentInfo.Name == ColumnName
```

<a id="sym-394224"></a>

## SNiagaraSimCacheView::SortRows::__anon14f89ded0402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.cpp, строка 396 · function

```
SNiagaraSimCacheView::SortRows::__anon14f89ded0402(const TSharedPtr<int32>& Lhs, const TSharedPtr<int32>& Rhs)
```

Лямбда AST · строки 396–396

```
396 Захват лямбды — []
396 Возвращает *Lhs <= *Rhs
```

<a id="sym-394225"></a>

## SNiagaraSimCacheView::SortRows::__anon14f89ded0502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.cpp, строка 400 · function

```
SNiagaraSimCacheView::SortRows::__anon14f89ded0502(const TSharedPtr<int32>& Lhs, const TSharedPtr<int32>& Rhs)
```

Лямбда AST · строки 400–400

```
400 Захват лямбды — []
400 Возвращает *Lhs > *Rhs
```

<a id="sym-394226"></a>

## SNiagaraSimCacheView::SortRows::__anon14f89ded0602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.cpp, строка 409 · function

```
SNiagaraSimCacheView::SortRows::__anon14f89ded0602(const TSharedPtr<int32>& Lhs, const TSharedPtr<int32>& Rhs)
```

Лямбда AST · строки 409–411

```
408 Захват лямбды — [ViewModel=SimCacheViewModel.Get(), bAscending, ColumnIndex]
410 Возвращает ViewModel->CompareComponent(ColumnIndex, *Lhs, *Rhs, bAscending)
```

<a id="sym-394227"></a>

## SNiagaraSimCacheView::OnSimCacheChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.cpp, строка 416 · function

```
void SNiagaraSimCacheView::OnSimCacheChanged()
```

AST · строки 416–420

```
418 Вызывает UpdateListView()
419 Вызывает UpdateCustomDisplayWidget()
```

<a id="sym-394228"></a>

## SNiagaraSimCacheView::OnViewDataChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.cpp, строка 422 · function

```
void SNiagaraSimCacheView::OnViewDataChanged(const bool bFullRefresh)
```

Передаёт управление UpdateListView без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 422–425

```
424 Вызывает UpdateListView()
```

<a id="sym-394229"></a>

## SNiagaraSimCacheView::OnBufferChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.cpp, строка 427 · function

```
void SNiagaraSimCacheView::OnBufferChanged()
```

AST · строки 427–431

```
429 Вызывает UpdateListView()
430 Вызывает UpdateCustomDisplayWidget()
```

<a id="sym-394230"></a>

## SNiagaraSimCacheView::GetShouldGenerateWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.cpp, строка 433 · function

```
bool SNiagaraSimCacheView::GetShouldGenerateWidget(FName Name)
```

AST · строки 433–441

```
435 Если (!SimCacheViewModel->IsComponentFilterActive())
437   Возвращает true
440 Возвращает SimCacheViewModel->IsComponentFiltered(Name)
```

<a id="sym-394231"></a>

## SNiagaraSimCacheView::GetColumnSortMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.cpp, строка 443 · function

```
EColumnSortMode::Type SNiagaraSimCacheView::GetColumnSortMode(FName ColumnName) const
```

AST · строки 443–446

```
445 Возвращает ColumnName == SortColumnName ? SortMode : EColumnSortMode::None
```

<a id="sym-394232"></a>

## SNiagaraSimCacheView::OnColumnNameSortModeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.cpp, строка 448 · function

```
void SNiagaraSimCacheView::OnColumnNameSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 448–458

```
450 Записывает в SortMode значение InSortMode
451 Записывает в SortColumnName значение ColumnId
453 Вызывает SortRows()
454 Если (ListViewWidget)
456   Вызывает ListViewWidget->RequestListRefresh()
```

<a id="sym-394233"></a>

## SNiagaraSimCacheView::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.h, строка 18 · function

```
SNiagaraSimCacheView::SLATE_BEGIN_ARGS(SNiagaraSimCacheView)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-394234"></a>

## SNiagaraSimCacheView::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.h, строка 24 · prototype

```
void SNiagaraSimCacheView::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0395.md#sym-394214)

<a id="sym-394235"></a>

## SNiagaraSimCacheView::MakeRowWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.h, строка 26 · prototype

```
TSharedRef<ITableRow> SNiagaraSimCacheView::MakeRowWidget(const TSharedPtr<int32> RowIndexPtr,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0395.md#sym-394217)

<a id="sym-394236"></a>

## SNiagaraSimCacheView::UpdateListView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.h, строка 29 · prototype

```
void SNiagaraSimCacheView::UpdateListView()
```

[Разбор связанной реализации](symbols-0395.md#sym-394219)

<a id="sym-394237"></a>

## SNiagaraSimCacheView::GenerateColumns

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.h, строка 30 · prototype

```
void SNiagaraSimCacheView::GenerateColumns()
```

[Разбор связанной реализации](symbols-0395.md#sym-394220)

<a id="sym-394238"></a>

## SNiagaraSimCacheView::GenerateRows

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.h, строка 31 · prototype

```
void SNiagaraSimCacheView::GenerateRows()
```

[Разбор связанной реализации](symbols-0395.md#sym-394221)

<a id="sym-394239"></a>

## SNiagaraSimCacheView::SortRows

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.h, строка 32 · prototype

```
void SNiagaraSimCacheView::SortRows()
```

[Разбор связанной реализации](symbols-0395.md#sym-394222)

<a id="sym-394240"></a>

## SNiagaraSimCacheView::OnSimCacheChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.h, строка 34 · prototype

```
void SNiagaraSimCacheView::OnSimCacheChanged()
```

[Разбор связанной реализации](symbols-0395.md#sym-394227)

<a id="sym-394241"></a>

## SNiagaraSimCacheView::OnViewDataChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.h, строка 36 · prototype

```
void SNiagaraSimCacheView::OnViewDataChanged(const bool bFullRefresh)
```

[Разбор связанной реализации](symbols-0395.md#sym-394228)

<a id="sym-394242"></a>

## SNiagaraSimCacheView::OnBufferChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.h, строка 37 · prototype

```
void SNiagaraSimCacheView::OnBufferChanged()
```

[Разбор связанной реализации](symbols-0395.md#sym-394229)

<a id="sym-394243"></a>

## SNiagaraSimCacheView::GetShouldGenerateWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.h, строка 39 · prototype

```
bool SNiagaraSimCacheView::GetShouldGenerateWidget(FName Name)
```

[Разбор связанной реализации](symbols-0395.md#sym-394230)

<a id="sym-394244"></a>

## SNiagaraSimCacheView::UpdateCustomDisplayWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.h, строка 40 · prototype

```
void SNiagaraSimCacheView::UpdateCustomDisplayWidget()
```

[Разбор связанной реализации](symbols-0395.md#sym-394218)

<a id="sym-394245"></a>

## SNiagaraSimCacheView::GetColumnSortMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.h, строка 42 · prototype

```
EColumnSortMode::Type SNiagaraSimCacheView::GetColumnSortMode(FName ColumnName) const
```

[Разбор связанной реализации](symbols-0395.md#sym-394231)

<a id="sym-394246"></a>

## SNiagaraSimCacheView::OnColumnNameSortModeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheView.h, строка 43 · prototype

```
void SNiagaraSimCacheView::OnColumnNameSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0395.md#sym-394232)

<a id="sym-394247"></a>

## SNiagaraSimCacheViewTimeline::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewTimeline.cpp, строка 12 · function

```
void SNiagaraSimCacheViewTimeline::Construct(const FArguments & InArgs)
```

Выполняет присваивание WeakViewModel из InArgs._WeakViewModel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 12–15

```
14 Записывает в WeakViewModel значение InArgs._WeakViewModel
```

<a id="sym-394248"></a>

## SNiagaraSimCacheViewTimeline::OnPaint

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewTimeline.cpp, строка 17 · function

```
int32 SNiagaraSimCacheViewTimeline::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 17–77

```
21 Объявляет — FNiagaraSimCacheViewModel* ViewModel = WeakViewModel.Pin().Get();
23 Если ( !ViewModel )
25   Возвращает LayerId
28 Объявляет — const int NumFrames = ViewModel->GetNumFrames();
29 Объявляет — const int CurrentFrame = ViewModel->GetFrameIndex();
30 Объявляет — const float NormalizedTime = NumFrames > 0 ? float(CurrentFrame) / float(NumFrames) : 0;
35 Объявляет — const FSlateBrush* BoxBrush = FAppStyle::GetBrush("Sequencer.Section.BackgroundTint");
36 Объявляет — const FLinearColor BoxTints[2] = { FLinearColor(0.5f, 0.5f, 0.5f, 1.0f), FLinearColor(0.3f, 0.3f, 0.3f, 1.0f) };
37 Объявляет — const FLinearColor CurrentTint(0.2f, 0.2f, 1.0f, 1.0f);
38 Если (NumFrames > 0)
40   Объявляет — const float UStep = AllottedGeometry.Size.X / float(NumFrames);
42   Цикл — for (int32 i = 0; i < NumFrames; ++i)
44     Объявляет — const FVector2D BoxLocation(UStep * float(i), 0.0f);
45     Объявляет — const FVector2D BoxSize(UStep, AllottedGeometry.Size.Y);
46     Объявляет — const FLinearColor& Tint = (i == CurrentFrame) ? CurrentTint : BoxTints[i & 1];
47     Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(BoxSize, FSlateLayoutTransform(BoxLocation)), BoxBrush, ESlateDrawEffect::None, Tint)
50 Иначе
52   Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(), BoxBrush, ESlateDrawEffect::None, BoxTints[0])
59 Объявляет — TArray<FVector2D> LinePoints;
60 Вызывает LinePoints.AddUninitialized(2)
62 Объявляет — const float LineXPos = AllottedGeometry.Size.X * NormalizedTime;
63 Записывает в LinePoints[0] значение FVector2D(LineXPos, 0.0f)
64 Записывает в LinePoints[1] значение FVector2D(LineXPos, AllottedGeometry.Size.Y)
66 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, FLinearColor::White )
76 Возвращает LayerId
```

<a id="sym-394249"></a>

## SNiagaraSimCacheViewTimeline::OnMouseButtonDown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewTimeline.cpp, строка 79 · function

```
FReply SNiagaraSimCacheViewTimeline::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат OnTimelineScrubbed с аргументами MyGeometry, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает OnTimelineScrubbed(MyGeometry, MouseEvent)
```

<a id="sym-394250"></a>

## SNiagaraSimCacheViewTimeline::OnMouseButtonUp

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewTimeline.cpp, строка 84 · function

```
FReply SNiagaraSimCacheViewTimeline::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат OnTimelineScrubbed с аргументами MyGeometry, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает OnTimelineScrubbed(MyGeometry, MouseEvent)
```

<a id="sym-394251"></a>

## SNiagaraSimCacheViewTimeline::OnMouseMove

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewTimeline.cpp, строка 89 · function

```
FReply SNiagaraSimCacheViewTimeline::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–93

```
92 Возвращает FReply::Unhandled()
```

<a id="sym-394252"></a>

## SNiagaraSimCacheViewTimeline::OnTimelineScrubbed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewTimeline.cpp, строка 95 · function

```
FReply SNiagaraSimCacheViewTimeline::OnTimelineScrubbed(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 95–110

```
97 Если ( FNiagaraSimCacheViewModel* ViewModel = WeakViewModel.Pin().Get() )
99   Объявляет — const FVector2D LocalLocation = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
100   Объявляет — const float NormalizedTime = FMath::Clamp( LocalLocation.X / MyGeometry.Size.X, 0.0f, 1.0f);
102   Объявляет — const int32 NewFrameIndex = FMath::Floor(NormalizedTime * float(ViewModel->GetNumFrames()));
104   Вызывает ViewModel->SetFrameIndex(NewFrameIndex)
106   Возвращает FReply::Handled()
109 Возвращает FReply::Unhandled()
```

<a id="sym-394253"></a>

## SNiagaraSimCacheViewTimeline::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewTimeline.h, строка 11 · function

```
SNiagaraSimCacheViewTimeline::SLATE_BEGIN_ARGS(SNiagaraSimCacheViewTimeline)
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-394254"></a>

## SNiagaraSimCacheViewTimeline::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewTimeline.h, строка 12 · prototype

```
SNiagaraSimCacheViewTimeline::SLATE_ARGUMENT(TWeakPtr<class FNiagaraSimCacheViewModel>,WeakViewModel)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-394255"></a>

## SNiagaraSimCacheViewTimeline::OnPaint

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewTimeline.h, строка 18 · prototype

```
int32 SNiagaraSimCacheViewTimeline::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0395.md#sym-394248)

Комментарий исходника

```
SWidget interface
```

<a id="sym-394256"></a>

## SNiagaraSimCacheViewTimeline::OnMouseButtonDown

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewTimeline.h, строка 19 · prototype

```
FReply SNiagaraSimCacheViewTimeline::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0395.md#sym-394249)

<a id="sym-394257"></a>

## SNiagaraSimCacheViewTimeline::OnMouseButtonUp

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewTimeline.h, строка 20 · prototype

```
FReply SNiagaraSimCacheViewTimeline::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0395.md#sym-394250)

<a id="sym-394258"></a>

## SNiagaraSimCacheViewTimeline::OnMouseMove

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewTimeline.h, строка 21 · prototype

```
FReply SNiagaraSimCacheViewTimeline::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0395.md#sym-394251)

<a id="sym-394259"></a>

## SNiagaraSimCacheViewTimeline::OnTimelineScrubbed

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewTimeline.h, строка 24 · prototype

```
FReply SNiagaraSimCacheViewTimeline::OnTimelineScrubbed(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0395.md#sym-394252)

<a id="sym-394260"></a>

## SNiagaraSimCacheViewTransportControls::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewTransportControls.cpp, строка 13 · function

```
void SNiagaraSimCacheViewTransportControls::Construct(const FArguments & InArgs)
```

AST · строки 13–24

```
15 Записывает в WeakViewModel значение InArgs._WeakViewModel
16 Объявляет — FEditorWidgetsModule& EditorWidgetsModule = FModuleManager::Get().LoadModuleChecked<FEditorWidgetsModule>("EditorWidgets");
18 Записывает в TransportControls значение MakeTransportControlsWidget(EditorWidgetsModule)
20 Операция — ChildSlot [ TransportControls.ToSharedRef() ]
```

<a id="sym-394261"></a>

## SNiagaraSimCacheViewTransportControls::MakeTransportControlsWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewTransportControls.cpp, строка 26 · function

```
TSharedRef<SWidget> SNiagaraSimCacheViewTransportControls::MakeTransportControlsWidget(FEditorWidgetsModule & EditorWidgetsModule)
```

AST · строки 26–45

```
29 Объявляет — FTransportControlArgs TransportControlArgs;
30 Вызывает TransportControlArgs.OnBackwardEnd.BindSP(this, &SNiagaraSimCacheViewTransportControls::OnTransportBackwardEnd)
31 Вызывает TransportControlArgs.OnBackwardStep.BindSP(this, &SNiagaraSimCacheViewTransportControls::OnTransportBackwardStep)
32 Вызывает TransportControlArgs.OnForwardStep.BindSP(this, &SNiagaraSimCacheViewTransportControls::OnTransportForwardStep)
33 Вызывает TransportControlArgs.OnForwardEnd.BindSP(this, &SNiagaraSimCacheViewTransportControls::OnTransportForwardEnd)
36 Вызывает TransportControlArgs.WidgetsToCreate.Add(FTransportControlWidget(ETransportControlWidgetType::BackwardEnd))
37 Вызывает TransportControlArgs.WidgetsToCreate.Add(FTransportControlWidget(ETransportControlWidgetType::BackwardStep))
38 Вызывает TransportControlArgs.WidgetsToCreate.Add(FTransportControlWidget(FOnMakeTransportWidget::CreateSP(this, &SNiagaraSimCacheViewTransportControls::CreateFrameWidget)))
39 Вызывает TransportControlArgs.WidgetsToCreate.Add(FTransportControlWidget(ETransportControlWidgetType::ForwardStep))
40 Вызывает TransportControlArgs.WidgetsToCreate.Add(FTransportControlWidget(ETransportControlWidgetType::ForwardEnd))
42 Записывает в TransportControlArgs.bAreButtonsFocusable значение false
44 Возвращает EditorWidgetsModule.CreateTransportControl(TransportControlArgs)
```

<a id="sym-394262"></a>

## SNiagaraSimCacheViewTransportControls::GetCurrentFrame

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewTransportControls.cpp, строка 47 · function

```
TOptional<int32> SNiagaraSimCacheViewTransportControls::GetCurrentFrame() const
```

AST · строки 47–55

```
49 Если ( FNiagaraSimCacheViewModel* ViewModel = WeakViewModel.Pin().Get() )
51   Возвращает ViewModel->GetFrameIndex()
54 Возвращает 0
```

<a id="sym-394263"></a>

## SNiagaraSimCacheViewTransportControls::OnFrameIndexChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewTransportControls.cpp, строка 57 · function

```
void SNiagaraSimCacheViewTransportControls::OnFrameIndexChanged(const int32 InFrameIndex,ETextCommit::Type Arg)
```

AST · строки 57–65

```
59 Если (FNiagaraSimCacheViewModel* ViewModel = WeakViewModel.Pin().Get())
61   Объявляет — int32 NewFrameIndex = FMath::Max(0, InFrameIndex);
62   Записывает в NewFrameIndex значение FMath::Min(NewFrameIndex, ViewModel->GetNumFrames() - 1)
63   Вызывает ViewModel->SetFrameIndex(NewFrameIndex)
```

<a id="sym-394264"></a>

## SNiagaraSimCacheViewTransportControls::GetMaxFrameIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewTransportControls.cpp, строка 67 · function

```
TOptional<int32> SNiagaraSimCacheViewTransportControls::GetMaxFrameIndex() const
```

AST · строки 67–75

```
69 Если (FNiagaraSimCacheViewModel* ViewModel = WeakViewModel.Pin().Get())
71   Возвращает ViewModel->GetNumFrames() - 1
74 Возвращает 0
```

<a id="sym-394265"></a>

## SNiagaraSimCacheViewTransportControls::CreateFrameWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewTransportControls.cpp, строка 77 · function

```
TSharedRef<SWidget> SNiagaraSimCacheViewTransportControls::CreateFrameWidget()
```

AST · строки 77–92

```
79 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(0.5f) [ SNew(SNumericEntryBox<int32>) .MinDesiredValueWidth(25) .AllowSpin(false) .MinValue(0) .MaxValue(this, &SNiagaraSimCacheViewTransportControls::GetMaxFrameIndex) .Value(this, &SNiagaraSimCacheViewTransportControls::GetCurrentFrame) .OnValueCommitted(this, &SNiagaraSimCacheViewTransportControls::OnFrameIndexChanged) ]
```

<a id="sym-394266"></a>

## SNiagaraSimCacheViewTransportControls::OnTransportBackwardEnd

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewTransportControls.cpp, строка 94 · function

```
FReply SNiagaraSimCacheViewTransportControls::OnTransportBackwardEnd()
```

AST · строки 94–103

```
96 Если ( FNiagaraSimCacheViewModel* ViewModel = WeakViewModel.Pin().Get() )
98   Вызывает ViewModel->SetFrameIndex(0)
100   Возвращает FReply::Handled()
102 Возвращает FReply::Unhandled()
```

<a id="sym-394267"></a>

## SNiagaraSimCacheViewTransportControls::OnTransportBackwardStep

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewTransportControls.cpp, строка 105 · function

```
FReply SNiagaraSimCacheViewTransportControls::OnTransportBackwardStep()
```

AST · строки 105–113

```
107 Если ( FNiagaraSimCacheViewModel* ViewModel = WeakViewModel.Pin().Get() )
109   Вызывает ViewModel->SetFrameIndex(FMath::Max(ViewModel->GetFrameIndex() -1, 0))
110   Возвращает FReply::Handled()
112 Возвращает FReply::Unhandled()
```

<a id="sym-394268"></a>

## SNiagaraSimCacheViewTransportControls::OnTransportForwardStep

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewTransportControls.cpp, строка 115 · function

```
FReply SNiagaraSimCacheViewTransportControls::OnTransportForwardStep()
```

AST · строки 115–123

```
117 Если ( FNiagaraSimCacheViewModel* ViewModel = WeakViewModel.Pin().Get() )
119   Вызывает ViewModel->SetFrameIndex(FMath::Min(ViewModel->GetFrameIndex() + 1, ViewModel->GetNumFrames() - 1))
120   Возвращает FReply::Handled()
122 Возвращает FReply::Unhandled()
```

<a id="sym-394269"></a>

## SNiagaraSimCacheViewTransportControls::OnTransportForwardEnd

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewTransportControls.cpp, строка 125 · function

```
FReply SNiagaraSimCacheViewTransportControls::OnTransportForwardEnd()
```

AST · строки 125–133

```
127 Если ( FNiagaraSimCacheViewModel* ViewModel = WeakViewModel.Pin().Get() )
129   Вызывает ViewModel->SetFrameIndex(ViewModel->GetNumFrames() - 1)
130   Возвращает FReply::Handled()
132 Возвращает FReply::Unhandled()
```

<a id="sym-394270"></a>

## SNiagaraSimCacheViewTransportControls::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewTransportControls.h, строка 11 · function

```
SNiagaraSimCacheViewTransportControls::SLATE_BEGIN_ARGS(SNiagaraSimCacheViewTransportControls)
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-394271"></a>

## SNiagaraSimCacheViewTransportControls::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewTransportControls.h, строка 12 · prototype

```
SNiagaraSimCacheViewTransportControls::SLATE_ARGUMENT(TWeakPtr<class FNiagaraSimCacheViewModel>,WeakViewModel)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-394272"></a>

## SNiagaraSimCacheViewTransportControls::MakeTransportControlsWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewTransportControls.h, строка 20 · prototype

```
TSharedRef<SWidget> SNiagaraSimCacheViewTransportControls::MakeTransportControlsWidget(class FEditorWidgetsModule & EditorWidgetsModule)
```

[Разбор связанной реализации](symbols-0395.md#sym-394261)

Комментарий исходника

```
Transport Controls
```

<a id="sym-394273"></a>

## SNiagaraSimCacheViewTransportControls::GetCurrentFrame

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewTransportControls.h, строка 21 · prototype

```
TOptional<int32> SNiagaraSimCacheViewTransportControls::GetCurrentFrame() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394262)

<a id="sym-394274"></a>

## SNiagaraSimCacheViewTransportControls::OnFrameIndexChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewTransportControls.h, строка 22 · prototype

```
void SNiagaraSimCacheViewTransportControls::OnFrameIndexChanged(const int32 InFrameIndex,ETextCommit::Type Arg)
```

[Разбор связанной реализации](symbols-0395.md#sym-394263)

<a id="sym-394275"></a>

## SNiagaraSimCacheViewTransportControls::GetMaxFrameIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewTransportControls.h, строка 23 · prototype

```
TOptional<int32> SNiagaraSimCacheViewTransportControls::GetMaxFrameIndex() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394264)

<a id="sym-394276"></a>

## SNiagaraSimCacheViewTransportControls::CreateFrameWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewTransportControls.h, строка 25 · prototype

```
TSharedRef<SWidget> SNiagaraSimCacheViewTransportControls::CreateFrameWidget()
```

[Разбор связанной реализации](symbols-0395.md#sym-394265)

Комментарий исходника

```
Custom transport widget for frame selection
```

<a id="sym-394277"></a>

## SNiagaraSimCacheViewTransportControls::OnTransportBackwardEnd

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewTransportControls.h, строка 27 · prototype

```
FReply SNiagaraSimCacheViewTransportControls::OnTransportBackwardEnd()
```

[Разбор связанной реализации](symbols-0395.md#sym-394266)

<a id="sym-394278"></a>

## SNiagaraSimCacheViewTransportControls::OnTransportBackwardStep

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewTransportControls.h, строка 28 · prototype

```
FReply SNiagaraSimCacheViewTransportControls::OnTransportBackwardStep()
```

[Разбор связанной реализации](symbols-0395.md#sym-394267)

<a id="sym-394279"></a>

## SNiagaraSimCacheViewTransportControls::OnTransportForwardStep

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewTransportControls.h, строка 29 · prototype

```
FReply SNiagaraSimCacheViewTransportControls::OnTransportForwardStep()
```

[Разбор связанной реализации](symbols-0395.md#sym-394268)

<a id="sym-394280"></a>

## SNiagaraSimCacheViewTransportControls::OnTransportForwardEnd

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewTransportControls.h, строка 30 · prototype

```
FReply SNiagaraSimCacheViewTransportControls::OnTransportForwardEnd()
```

[Разбор связанной реализации](symbols-0395.md#sym-394269)

<a id="sym-394281"></a>

## FNiagaraSimCacheViewportClient::FNiagaraSimCacheViewportClient

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.cpp, строка 21 · prototype

```
FNiagaraSimCacheViewportClient::FNiagaraSimCacheViewportClient(FAdvancedPreviewScene & InPreviewScene,const TSharedRef<SNiagaraSimCacheViewport> & InNiagaraEditorViewport)
```

[Разбор связанной реализации](symbols-0395.md#sym-394289)

<a id="sym-394282"></a>

## FNiagaraSimCacheViewportClient::GetBackgroundColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.cpp, строка 24 · prototype

```
FLinearColor FNiagaraSimCacheViewportClient::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394290)

Комментарий исходника

```
FEditorViewportClient interface
```

<a id="sym-394283"></a>

## FNiagaraSimCacheViewportClient::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.cpp, строка 25 · prototype

```
void FNiagaraSimCacheViewportClient::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0395.md#sym-394291)

<a id="sym-394284"></a>

## FNiagaraSimCacheViewportClient::Draw

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.cpp, строка 26 · prototype

```
void FNiagaraSimCacheViewportClient::Draw(FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0395.md#sym-394292)

<a id="sym-394285"></a>

## FNiagaraSimCacheViewportClient::ShouldOrbitCamera

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.cpp, строка 27 · prototype

```
bool FNiagaraSimCacheViewportClient::ShouldOrbitCamera() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394293)

<a id="sym-394286"></a>

## FNiagaraSimCacheViewportClient::CalcSceneView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.cpp, строка 28 · prototype

```
FSceneView * FNiagaraSimCacheViewportClient::CalcSceneView(FSceneViewFamily * ViewFamily,const int32 ViewIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0395.md#sym-394294)

<a id="sym-394287"></a>

## FNiagaraSimCacheViewportClient::CanSetWidgetMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.cpp, строка 29 · function

```
bool FNiagaraSimCacheViewportClient::CanSetWidgetMode(UE::Widget::EWidgetMode NewMode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-394288"></a>

## FNiagaraSimCacheViewportClient::CanCycleWidgetMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.cpp, строка 30 · function

```
bool FNiagaraSimCacheViewportClient::CanCycleWidgetMode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-394289"></a>

## FNiagaraSimCacheViewportClient::FNiagaraSimCacheViewportClient

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.cpp, строка 37 · function

```
FNiagaraSimCacheViewportClient::FNiagaraSimCacheViewportClient(FAdvancedPreviewScene & InPreviewScene,const TSharedRef<SNiagaraSimCacheViewport> & InNiagaraEditorViewport)
```

AST · строки 37–60

```
37 Инициализирует — : FEditorViewportClient(nullptr, &InPreviewScene, StaticCastSharedRef<SEditorViewport>(InNiagaraEditorViewport))
40 Записывает в SimCacheViewportPrt значение InNiagaraEditorViewport
43 Записывает в DrawHelper.bDrawPivot значение false
44 Записывает в DrawHelper.bDrawWorldBox значение false
45 Записывает в DrawHelper.bDrawKillZ значение false
46 Записывает в DrawHelper.bDrawGrid значение true
47 Записывает в DrawHelper.GridColorAxis значение FColor(80,80,80)
48 Записывает в DrawHelper.GridColorMajor значение FColor(72,72,72)
49 Записывает в DrawHelper.GridColorMinor значение FColor(64,64,64)
50 Записывает в DrawHelper.PerspectiveGridSize значение UE_OLD_HALF_WORLD_MAX1
51 Вызывает ShowWidget(false)
53 Вызывает FEditorViewportClient::SetViewMode(VMI_Lit)
55 Вызывает EngineShowFlags.SetSnap(0)
57 Вызывает OverrideNearClipPlane(1.0f)
59 Вызывает FNiagaraSimCacheViewportClient::SetIsSimulateInEditorViewport(true)
```

<a id="sym-394290"></a>

## FNiagaraSimCacheViewportClient::GetBackgroundColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.cpp, строка 62 · function

```
FLinearColor FNiagaraSimCacheViewportClient::GetBackgroundColor() const
```

Возвращает результат FEditorViewportClient::GetBackgroundColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает FEditorViewportClient::GetBackgroundColor()
```

<a id="sym-394291"></a>

## FNiagaraSimCacheViewportClient::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.cpp, строка 67 · function

```
void FNiagaraSimCacheViewportClient::Tick(float DeltaSeconds)
```

AST · строки 67–73

```
69 Вызывает FEditorViewportClient::Tick(DeltaSeconds)
72 Вызывает PreviewScene->GetWorld()->Tick(LEVELTICK_All, DeltaSeconds)
```

<a id="sym-394292"></a>

## FNiagaraSimCacheViewportClient::Draw

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.cpp, строка 75 · function

```
void FNiagaraSimCacheViewportClient::Draw(FViewport * InViewport,FCanvas * Canvas)
```

Передаёт управление FEditorViewportClient::Draw с аргументами InViewport, Canvas. Сам вызов записан как отдельная инструкция.

AST · строки 75–79

```
78 Вызывает FEditorViewportClient::Draw(InViewport, Canvas)
```

<a id="sym-394293"></a>

## FNiagaraSimCacheViewportClient::ShouldOrbitCamera

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.cpp, строка 81 · function

```
bool FNiagaraSimCacheViewportClient::ShouldOrbitCamera() const
```

AST · строки 81–84

```
83 Возвращает bUsingOrbitCamera
```

<a id="sym-394294"></a>

## FNiagaraSimCacheViewportClient::CalcSceneView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.cpp, строка 86 · function

```
FSceneView * FNiagaraSimCacheViewportClient::CalcSceneView(FSceneViewFamily * ViewFamily,const int32 StereoViewIndex)
```

Возвращает результат FEditorViewportClient::CalcSceneView с аргументами ViewFamily, StereoViewIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает FEditorViewportClient::CalcSceneView(ViewFamily, StereoViewIndex)
```

<a id="sym-394295"></a>

## SNiagaraSimCacheViewport::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.cpp, строка 95 · function

```
void SNiagaraSimCacheViewport::Construct(FArguments InArgs)
```

AST · строки 95–104

```
97 Записывает в AdvancedPreviewScene значение MakeShareable(new FAdvancedPreviewScene(FPreviewScene::ConstructionValues()))
98 Вызывает AdvancedPreviewScene->SetFloorVisibility(false, true)
99 Вызывает AdvancedPreviewScene->SetEnvironmentVisibility(false, true)
101 Вызывает SEditorViewport::Construct(SEditorViewport::FArguments())
103 Вызывает Client->EngineShowFlags.SetGrid(false)
```

<a id="sym-394296"></a>

## SNiagaraSimCacheViewport::AddReferencedObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.cpp, строка 106 · function

```
void SNiagaraSimCacheViewport::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 106–112

```
108 Если (PreviewComponent)
110   Вызывает Collector.AddReferencedObject(PreviewComponent)
```

<a id="sym-394297"></a>

## SNiagaraSimCacheViewport::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.cpp, строка 114 · function

```
void SNiagaraSimCacheViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление SEditorViewport::Tick с аргументами AllottedGeometry, InCurrentTime, InDeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 114–118

```
117 Вызывает SEditorViewport::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-394298"></a>

## SNiagaraSimCacheViewport::SetPreviewComponent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.cpp, строка 120 · function

```
void SNiagaraSimCacheViewport::SetPreviewComponent(UNiagaraComponent * NewPreviewComponent)
```

AST · строки 120–133

```
122 Если (PreviewComponent != nullptr)
124   Вызывает AdvancedPreviewScene->RemoveComponent(PreviewComponent)
127 Записывает в PreviewComponent значение NewPreviewComponent
129 Если (PreviewComponent != nullptr)
131   Вызывает AdvancedPreviewScene->AddComponent(PreviewComponent, PreviewComponent->GetRelativeTransform())
```

<a id="sym-394299"></a>

## SNiagaraSimCacheViewport::GetViewportWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.cpp, строка 135 · function

```
TSharedRef<SEditorViewport> SNiagaraSimCacheViewport::GetViewportWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает SharedThis(this)
```

<a id="sym-394300"></a>

## SNiagaraSimCacheViewport::GetExtenders

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.cpp, строка 140 · function

```
TSharedPtr<FExtender> SNiagaraSimCacheViewport::GetExtenders() const
```

AST · строки 140–144

```
142 Объявляет — TSharedPtr<FExtender> Result(MakeShareable(new FExtender));
143 Возвращает Result
```

<a id="sym-394301"></a>

## SNiagaraSimCacheViewport::OnFloatingButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.cpp, строка 146 · function

```
void SNiagaraSimCacheViewport::OnFloatingButtonClicked()
```

AST · строки 146–148

```
147 Пустое тело функции.
```

<a id="sym-394302"></a>

## SNiagaraSimCacheViewport::MakeEditorViewportClient

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.cpp, строка 150 · function

```
TSharedRef<FEditorViewportClient> SNiagaraSimCacheViewport::MakeEditorViewportClient()
```

AST · строки 150–165

```
152 Записывает в SimCacheViewportClient значение MakeShareable( new FNiagaraSimCacheViewportClient(*AdvancedPreviewScene.Get(), SharedThis(this)))
154 Вызывает SimCacheViewportClient->SetViewLocation(FVector::ZeroVector)
155 Вызывает SimCacheViewportClient->SetViewRotation(FRotator::ZeroRotator)
156 Вызывает SimCacheViewportClient->SetViewLocationForOrbiting(FVector::ZeroVector)
157 Записывает в SimCacheViewportClient->bSetListenerPosition значение false
159 Вызывает SimCacheViewportClient->SetRealtime(true)
160 Вызывает SimCacheViewportClient->VisibilityDelegate.BindSP(this, &SNiagaraSimCacheViewport::IsVisible)
162 Записывает в SimCacheViewportClient->bUsingOrbitCamera значение true
164 Возвращает SimCacheViewportClient.ToSharedRef()
```

<a id="sym-394303"></a>

## SNiagaraSimCacheViewport::BuildViewportToolbar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.cpp, строка 167 · function

```
TSharedPtr<SWidget> SNiagaraSimCacheViewport::BuildViewportToolbar()
```

AST · строки 167–170

```
169 Возвращает SNew(SNiagaraSimCacheViewportToolbar, SharedThis(this))
```

<a id="sym-394304"></a>

## SNiagaraSimCacheViewport::OnGetViewportContentVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.cpp, строка 172 · function

```
EVisibility SNiagaraSimCacheViewport::OnGetViewportContentVisibility() const
```

Возвращает результат SEditorViewport::OnGetViewportContentVisibility без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает SEditorViewport::OnGetViewportContentVisibility()
```

<a id="sym-394305"></a>

## SNiagaraSimCacheViewport::ToggleOrbit

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.cpp, строка 177 · function

```
void SNiagaraSimCacheViewport::ToggleOrbit()
```

Передаёт управление SimCacheViewportClient->ToggleOrbitCamera с аргументами !SimCacheViewportClient->bUsingOrbitCamera. Сам вызов записан как отдельная инструкция.

AST · строки 177–180

```
179 Вызывает SimCacheViewportClient->ToggleOrbitCamera(!SimCacheViewportClient->bUsingOrbitCamera)
```

<a id="sym-394306"></a>

## SNiagaraSimCacheViewport::IsToggleOrbitChecked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.cpp, строка 182 · function

```
bool SNiagaraSimCacheViewport::IsToggleOrbitChecked()
```

AST · строки 182–185

```
184 Возвращает SimCacheViewportClient->bUsingOrbitCamera
```

<a id="sym-394307"></a>

## SNiagaraSimCacheViewport::BindCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.cpp, строка 187 · function

```
void SNiagaraSimCacheViewport::BindCommands()
```

AST · строки 187–198

```
189 Вызывает SEditorViewport::BindCommands()
191 Объявляет — const FNiagaraEditorCommands& Commands = FNiagaraEditorCommands::Get();
193 Вызывает CommandList->MapAction( Commands.ToggleOrbit, FExecuteAction::CreateSP(this, &SNiagaraSimCacheViewport::ToggleOrbit), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SNiagaraSimCacheViewport::IsToggleOrbitChecked))
```

<a id="sym-394308"></a>

## SNiagaraSimCacheViewport::OnFocusViewportToSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.cpp, строка 200 · function

```
void SNiagaraSimCacheViewport::OnFocusViewportToSelection()
```

Передаёт управление SEditorViewport::OnFocusViewportToSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 200–203

```
202 Вызывает SEditorViewport::OnFocusViewportToSelection()
```

<a id="sym-394309"></a>

## SNiagaraSimCacheViewport::IsVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.cpp, строка 205 · function

```
bool SNiagaraSimCacheViewport::IsVisible() const
```

Возвращает результат SEditorViewport::IsVisible без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает SEditorViewport::IsVisible()
```

<a id="sym-394310"></a>

## SNiagaraSimCacheViewport::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.h, строка 13 · function

```
SNiagaraSimCacheViewport::SLATE_BEGIN_ARGS(SNiagaraSimCacheViewport)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-394311"></a>

## SNiagaraSimCacheViewport::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.h, строка 17 · prototype

```
void SNiagaraSimCacheViewport::Construct(FArguments InArgs)
```

[Разбор связанной реализации](symbols-0395.md#sym-394295)

<a id="sym-394312"></a>

## SNiagaraSimCacheViewport::AddReferencedObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.h, строка 20 · prototype

```
void SNiagaraSimCacheViewport::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0395.md#sym-394296)

Комментарий исходника

```
FGCObject interface *
```

<a id="sym-394313"></a>

## SNiagaraSimCacheViewport::GetReferencerName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.h, строка 22 · function

```
FString SNiagaraSimCacheViewport::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SNiagaraSimCacheViewport". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает TEXT("SNiagaraSimCacheViewport")
```

<a id="sym-394314"></a>

## SNiagaraSimCacheViewport::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.h, строка 27 · prototype

```
void SNiagaraSimCacheViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0395.md#sym-394297)

<a id="sym-394315"></a>

## SNiagaraSimCacheViewport::SetPreviewComponent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.h, строка 29 · prototype

```
void SNiagaraSimCacheViewport::SetPreviewComponent(UNiagaraComponent * NewPreviewComponent)
```

[Разбор связанной реализации](symbols-0395.md#sym-394298)

<a id="sym-394316"></a>

## SNiagaraSimCacheViewport::GetPreviewComponent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.h, строка 30 · function

```
UNiagaraComponent * SNiagaraSimCacheViewport::GetPreviewComponent() const
```

AST · строки 30–30

```
30 Возвращает PreviewComponent
```

<a id="sym-394317"></a>

## SNiagaraSimCacheViewport::GetViewportWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.h, строка 33 · prototype

```
TSharedRef<class SEditorViewport> SNiagaraSimCacheViewport::GetViewportWidget()
```

[Разбор связанной реализации](symbols-0395.md#sym-394299)

Комментарий исходника

```
ICommonEditorViewportToolbarInfoProvider interface
```

<a id="sym-394318"></a>

## SNiagaraSimCacheViewport::GetExtenders

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.h, строка 34 · prototype

```
TSharedPtr<FExtender> SNiagaraSimCacheViewport::GetExtenders() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394300)

<a id="sym-394319"></a>

## SNiagaraSimCacheViewport::OnFloatingButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.h, строка 35 · prototype

```
void SNiagaraSimCacheViewport::OnFloatingButtonClicked()
```

[Разбор связанной реализации](symbols-0395.md#sym-394301)

<a id="sym-394320"></a>

## SNiagaraSimCacheViewport::GetPreviewScene

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.h, строка 38 · function

```
TSharedRef<FAdvancedPreviewScene> SNiagaraSimCacheViewport::GetPreviewScene() const
```

Возвращает результат AdvancedPreviewScene.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает AdvancedPreviewScene.ToSharedRef()
```

<a id="sym-394321"></a>

## SNiagaraSimCacheViewport::MakeEditorViewportClient

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.h, строка 42 · prototype

```
TSharedRef<FEditorViewportClient> SNiagaraSimCacheViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0395.md#sym-394302)

Комментарий исходника

```
SEditorViewport interface
```

<a id="sym-394322"></a>

## SNiagaraSimCacheViewport::BuildViewportToolbar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.h, строка 43 · prototype

```
TSharedPtr<SWidget> SNiagaraSimCacheViewport::BuildViewportToolbar()
```

[Разбор связанной реализации](symbols-0395.md#sym-394303)

<a id="sym-394323"></a>

## SNiagaraSimCacheViewport::OnGetViewportContentVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.h, строка 44 · prototype

```
EVisibility SNiagaraSimCacheViewport::OnGetViewportContentVisibility() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394304)

<a id="sym-394324"></a>

## SNiagaraSimCacheViewport::ToggleOrbit

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.h, строка 45 · prototype

```
void SNiagaraSimCacheViewport::ToggleOrbit()
```

[Разбор связанной реализации](symbols-0395.md#sym-394305)

<a id="sym-394325"></a>

## SNiagaraSimCacheViewport::IsToggleOrbitChecked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.h, строка 46 · prototype

```
bool SNiagaraSimCacheViewport::IsToggleOrbitChecked()
```

[Разбор связанной реализации](symbols-0395.md#sym-394306)

<a id="sym-394326"></a>

## SNiagaraSimCacheViewport::BindCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.h, строка 47 · prototype

```
void SNiagaraSimCacheViewport::BindCommands()
```

[Разбор связанной реализации](symbols-0395.md#sym-394307)

<a id="sym-394327"></a>

## SNiagaraSimCacheViewport::OnFocusViewportToSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.h, строка 48 · prototype

```
void SNiagaraSimCacheViewport::OnFocusViewportToSelection()
```

[Разбор связанной реализации](symbols-0395.md#sym-394308)

<a id="sym-394328"></a>

## SNiagaraSimCacheViewport::IsVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewport.h, строка 51 · prototype

```
bool SNiagaraSimCacheViewport::IsVisible() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394309)

<a id="sym-394329"></a>

## SNiagaraSimCacheViewportToolbar::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewportToolbar.cpp, строка 7 · function

```
void SNiagaraSimCacheViewportToolbar::Construct(const FArguments & InArgs,TSharedPtr<SNiagaraSimCacheViewport> InViewport)
```

AST · строки 7–10

```
9 Вызывает SCommonEditorViewportToolbarBase::Construct(SCommonEditorViewportToolbarBase::FArguments(), InViewport)
```

<a id="sym-394330"></a>

## SNiagaraSimCacheViewportToolbar::ExtendOptionsMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewportToolbar.cpp, строка 12 · function

```
void SNiagaraSimCacheViewportToolbar::ExtendOptionsMenu(FMenuBuilder & OptionsMenuBuilder) const
```

AST · строки 12–17

```
14 Вызывает SCommonEditorViewportToolbarBase::ExtendOptionsMenu(OptionsMenuBuilder)
16 Вызывает OptionsMenuBuilder.AddMenuEntry(FNiagaraEditorCommands::Get().ToggleOrbit)
```

<a id="sym-394331"></a>

## SNiagaraSimCacheViewportToolbar::ExtendLeftAlignedToolbarSlots

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewportToolbar.cpp, строка 19 · function

```
void SNiagaraSimCacheViewportToolbar::ExtendLeftAlignedToolbarSlots(TSharedPtr<SHorizontalBox> MainBoxPtr,TSharedPtr<SViewportToolBar> ParentToolBarPtr) const
```

Передаёт управление SCommonEditorViewportToolbarBase::ExtendLeftAlignedToolbarSlots с аргументами MainBoxPtr, ParentToolBarPtr. Сам вызов записан как отдельная инструкция.

AST · строки 19–23

```
22 Вызывает SCommonEditorViewportToolbarBase::ExtendLeftAlignedToolbarSlots(MainBoxPtr, ParentToolBarPtr)
```

<a id="sym-394332"></a>

## SNiagaraSimCacheViewportToolbar::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewportToolbar.h, строка 10 · function

```
SNiagaraSimCacheViewportToolbar::SLATE_BEGIN_ARGS(SNiagaraSimCacheViewportToolbar)
```

AST · строки 10–10

```
10 Пустое тело функции.
```

<a id="sym-394333"></a>

## SNiagaraSimCacheViewportToolbar::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewportToolbar.h, строка 11 · prototype

```
SNiagaraSimCacheViewportToolbar::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-394334"></a>

## SNiagaraSimCacheViewportToolbar::ExtendOptionsMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewportToolbar.h, строка 16 · prototype

```
void SNiagaraSimCacheViewportToolbar::ExtendOptionsMenu(FMenuBuilder & OptionsMenuBuilder) const
```

[Разбор связанной реализации](symbols-0395.md#sym-394330)

Комментарий исходника

```
SCommonEditorViewportToolbarBase interface
```

<a id="sym-394335"></a>

## SNiagaraSimCacheViewportToolbar::ExtendLeftAlignedToolbarSlots

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewportToolbar.h, строка 18 · prototype

```
void SNiagaraSimCacheViewportToolbar::ExtendLeftAlignedToolbarSlots(TSharedPtr<SHorizontalBox> MainBoxPtr,TSharedPtr<SViewportToolBar> ParentToolBarPtr) const
```

[Разбор связанной реализации](symbols-0395.md#sym-394331)

Комментарий исходника

```
Used for a custom realtime button as the default realtime button is for viewport realtime, not simulation realtime and overrides only allow for direct setting
```

<a id="sym-394336"></a>

## SNiagaraSimCacheViewportToolbar::GetShowScalabilityMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSimCacheViewportToolbar.h, строка 19 · function

```
bool SNiagaraSimCacheViewportToolbar::GetShowScalabilityMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–22

```
21 Возвращает true
```

<a id="sym-394337"></a>

## SNiagaraStatelessEmitterTemplateModules::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraStatelessEmitterTemplateWidgets.cpp, строка 24 · function

```
void SNiagaraStatelessEmitterTemplateModules::Construct(const FArguments & InArgs)
```

AST · строки 24–48

```
26 Записывает в ViewModel значение InArgs._ViewModel
28 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
29 Объявляет — FDetailsViewArgs DetailsViewArgs;
30 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
31 Записывает в DetailsViewArgs.bHideSelectionTip значение true
32 Записывает в DetailsViewArgs.NotifyHook значение ViewModel.Get()
33 Записывает в DetailsViewArgs.bAllowSearch значение false
35 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
36 Вызывает DetailsView->SetObject(ViewModel->GetTemplateForEdit())
38 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 2.0f)) [ DetailsView ] ]
```

<a id="sym-394338"></a>

## SNiagaraStatelessEmitterTemplateFeatures::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraStatelessEmitterTemplateWidgets.cpp, строка 52 · function

```
void SNiagaraStatelessEmitterTemplateFeatures::Construct(const FArguments & InArgs)
```

AST · строки 52–63

```
54 Записывает в ViewModel значение InArgs._ViewModel
55 Вызывает ViewModel->OnTemplateChanged().AddSP(this, &SNiagaraStatelessEmitterTemplateFeatures::OnRebuildWidget)
57 Операция — ChildSlot [ SAssignNew(GridPanel, SGridPanel) ]
62 Вызывает OnRebuildWidget()
```

<a id="sym-394339"></a>

## SNiagaraStatelessEmitterTemplateFeatures::OnRebuildWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraStatelessEmitterTemplateWidgets.cpp, строка 65 · function

```
void SNiagaraStatelessEmitterTemplateFeatures::OnRebuildWidget()
```

AST · строки 65–135

```
67 Вызывает GridPanel->ClearChildren()
69 Объявляет — const TPair<ENiagaraStatelessFeatureMask, ENiagaraStatelessFeatureMask> FeatureMasks = ViewModel->GetFeatureMaskRange();
70 Объявляет — const auto GetEnabledText = [](bool bEnabled) { return bEnabled ? LOCTEXT("Enabled", "Enabled") : LOCTEXT("Disabled", "Disabled"); };
72 Объявляет — UEnum* Enum = StaticEnum<ENiagaraStatelessFeatureMask>();
73 Объявляет — int32 iRow = 0;
77 Объявляет — int32 iColumn = 0;
78 Операция — GridPanel->AddSlot(iColumn++, iRow) .Padding(5) [ SNew(STextBlock) .Text(LOCTEXT("Feature", "Feature")) ]
84 Операция — GridPanel->AddSlot(iColumn++, iRow) .Padding(5) [ SNew(STextBlock) .Text(LOCTEXT("AllModulesEnabled", "All Modules Enabled")) ]
90 Операция — GridPanel->AddSlot(iColumn++, iRow) .Padding(5) [ SNew(STextBlock) .Text(LOCTEXT("RequriedModulesEnabled", "Required Modules Enabled")) ]
96 Операция — ++iRow
100 Цикл — for (int32 i = 0; i < Enum->NumEnums() - 1; ++i) // Note: -1 to skip the implicit MAX field
102   Если (Enum->HasMetaData(TEXT("Hidden"), i))
104     Переходит к следующей итерации — continue;
107   Объявляет — int32 iColumn = 0;
109   Операция — GridPanel->AddSlot(iColumn++, iRow) .Padding(5) [ SNew(STextBlock) .Text(Enum->GetDisplayNameTextByIndex(i)) ]
116   Объявляет — const bool bMinEnabled = (int32(FeatureMasks.Key) & int32(Enum->GetValueByIndex(i))) != 0;
117   Объявляет — const bool bMaxEnabled = (int32(FeatureMasks.Value) & int32(Enum->GetValueByIndex(i))) != 0;
119   Операция — GridPanel->AddSlot(iColumn++, iRow) .Padding(5) [ SNew(STextBlock) .Text(GetEnabledText(bMinEnabled)) ]
126   Операция — GridPanel->AddSlot(iColumn++, iRow) .Padding(5) [ SNew(STextBlock) .Text(GetEnabledText(bMaxEnabled)) ]
133   Операция — ++iRow
```

<a id="sym-394340"></a>

## SNiagaraStatelessEmitterTemplateFeatures::OnRebuildWidget::__anon5516ee3a0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraStatelessEmitterTemplateWidgets.cpp, строка 70 · function

```
SNiagaraStatelessEmitterTemplateFeatures::OnRebuildWidget::__anon5516ee3a0102(bool bEnabled)
```

Лямбда AST · строки 70–70

```
70 Захват лямбды — []
70 Возвращает bEnabled ? LOCTEXT("Enabled", "Enabled") : LOCTEXT("Disabled", "Disabled")
```

<a id="sym-394341"></a>

## SNiagaraStatelessEmitterTemplateOutputVariables::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraStatelessEmitterTemplateWidgets.cpp, строка 139 · function

```
void SNiagaraStatelessEmitterTemplateOutputVariables::Construct(const FArguments & InArgs)
```

AST · строки 139–154

```
141 Записывает в ViewModel значение InArgs._ViewModel
142 Вызывает ViewModel->OnTemplateChanged().AddSP(this, &SNiagaraStatelessEmitterTemplateOutputVariables::OnRebuildWidget)
144 Операция — ChildSlot [ SNew(SScrollBox) +SScrollBox::Slot().Padding(5) [ SAssignNew(GridPanel, SGridPanel) ] ]
153 Вызывает OnRebuildWidget()
```

<a id="sym-394342"></a>

## SNiagaraStatelessEmitterTemplateOutputVariables::OnRebuildWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraStatelessEmitterTemplateWidgets.cpp, строка 156 · function

```
void SNiagaraStatelessEmitterTemplateOutputVariables::OnRebuildWidget()
```

AST · строки 156–215

```
158 Вызывает GridPanel->ClearChildren()
160 Объявляет — int32 iRow = 0;
162 Объявляет — int32 iColumn = 0;
163 Операция — GridPanel->AddSlot(iColumn++, iRow) .Padding(5) [ SNew(STextBlock) .Text(LOCTEXT("Variable", "Variable")) ]
169 Операция — GridPanel->AddSlot(iColumn++, iRow) .Padding(5) [ SNew(STextBlock) .Text(LOCTEXT("Implicit", "Implicit")) ]
175 Операция — GridPanel->AddSlot(iColumn++, iRow) .Padding(5) [ SNew(STextBlock) .Text(LOCTEXT("Module", "Module")) ]
181 Операция — GridPanel->AddSlot(iColumn++, iRow) .Padding(5) [ SNew(STextBlock) .Text(LOCTEXT("GPU", "GPU")) ]
188 Операция — ++iRow
190 Объявляет — const FText TextTrue = LOCTEXT("True", "True");
191 Объявляет — const FText TextFalse = LOCTEXT("False", "False");
193 Перебор — for (const FNiagaraStatelessEmitterTemplateViewModel::FOutputVariable& OutputVariable : ViewModel->GetOututputVariables())
195   Объявляет — int32 iColumn = 0;
197   Операция — GridPanel->AddSlot(iColumn++, iRow) [ FNiagaraParameterUtilities::GetParameterWidget(FNiagaraVariable(OutputVariable.Variable), true, false) ]
201   Операция — GridPanel->AddSlot(iColumn++, iRow) [ SNew(STextBlock).Text(OutputVariable.bIsImplicit ? TextTrue : TextFalse) ]
205   Операция — GridPanel->AddSlot(iColumn++, iRow) [ SNew(STextBlock).Text(OutputVariable.bIsModule ? TextTrue : TextFalse) ]
209   Операция — GridPanel->AddSlot(iColumn++, iRow) [ SNew(STextBlock).Text(OutputVariable.bIsShader ? TextTrue : TextFalse) ]
213   Операция — ++iRow
```

<a id="sym-394343"></a>

## SNiagaraStatelessEmitterTemplateCodeView::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraStatelessEmitterTemplateWidgets.cpp, строка 219 · function

```
void SNiagaraStatelessEmitterTemplateCodeView::Construct(const FArguments & InArgs)
```

AST · строки 219–257

```
221 Записывает в ViewModel значение InArgs._ViewModel
222 Вызывает ViewModel->OnTemplateChanged().AddSP(this, &SNiagaraStatelessEmitterTemplateCodeView::OnRebuildWidget)
224 Записывает в SyntaxHighlighter значение FNiagaraHLSLSyntaxHighlighter::Create()
226 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("CopyToClipboard", "Copy To Clipboard")) .OnPressed(this, &SNiagaraStatelessEmitterTemplateCodeView::OnCopyToClipboard) ] ] + SVerticalBox::Slot() .FillHeight(1) [ SNew(SScrollBox) +SScrollBox::Slot().Padding(5) [ SNew(SMultiLineEditableText) .Text(this, &SNiagaraStatelessEmitterTemplateCodeView::GetHlslText) .TextStyle(FAppStyle::Get(), "MessageLog") .IsReadOnly(true) .Marshaller(SyntaxHighlighter) ] ] ]
256 Вызывает OnRebuildWidget()
```

<a id="sym-394344"></a>

## SNiagaraStatelessEmitterTemplateCodeView::OnRebuildWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraStatelessEmitterTemplateWidgets.cpp, строка 259 · function

```
void SNiagaraStatelessEmitterTemplateCodeView::OnRebuildWidget()
```

AST · строки 259–263

```
261 Записывает в HlslAsString значение ViewModel->GenerateComputeTemplateHLSL()
262 Записывает в HlslAsText значение FText::FromString(HlslAsString)
```

<a id="sym-394345"></a>

## SNiagaraStatelessEmitterTemplateCodeView::GetHlslText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraStatelessEmitterTemplateWidgets.cpp, строка 265 · function

```
FText SNiagaraStatelessEmitterTemplateCodeView::GetHlslText() const
```

AST · строки 265–268

```
267 Возвращает HlslAsText
```

<a id="sym-394346"></a>

## SNiagaraStatelessEmitterTemplateCodeView::OnCopyToClipboard

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraStatelessEmitterTemplateWidgets.cpp, строка 270 · function

```
void SNiagaraStatelessEmitterTemplateCodeView::OnCopyToClipboard()
```

Передаёт управление FPlatformApplicationMisc::ClipboardCopy с аргументами *HlslAsString. Сам вызов записан как отдельная инструкция.

AST · строки 270–273

```
272 Вызывает FPlatformApplicationMisc::ClipboardCopy(*HlslAsString)
```

<a id="sym-394347"></a>

## SNiagaraStatelessEmitterTemplateModules::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraStatelessEmitterTemplateWidgets.h, строка 17 · function

```
SNiagaraStatelessEmitterTemplateModules::SLATE_BEGIN_ARGS(SNiagaraStatelessEmitterTemplateModules)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-394348"></a>

## SNiagaraStatelessEmitterTemplateModules::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraStatelessEmitterTemplateWidgets.h, строка 18 · prototype

```
SNiagaraStatelessEmitterTemplateModules::SLATE_ARGUMENT(TSharedPtr<FNiagaraStatelessEmitterTemplateViewModel>,ViewModel)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-394349"></a>

## SNiagaraStatelessEmitterTemplateFeatures::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraStatelessEmitterTemplateWidgets.h, строка 32 · function

```
SNiagaraStatelessEmitterTemplateFeatures::SLATE_BEGIN_ARGS(SNiagaraStatelessEmitterTemplateFeatures)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-394350"></a>

## SNiagaraStatelessEmitterTemplateFeatures::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraStatelessEmitterTemplateWidgets.h, строка 33 · prototype

```
SNiagaraStatelessEmitterTemplateFeatures::SLATE_ARGUMENT(TSharedPtr<FNiagaraStatelessEmitterTemplateViewModel>,ViewModel)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-394351"></a>

## SNiagaraStatelessEmitterTemplateFeatures::OnRebuildWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraStatelessEmitterTemplateWidgets.h, строка 38 · prototype

```
void SNiagaraStatelessEmitterTemplateFeatures::OnRebuildWidget()
```

[Разбор связанной реализации](symbols-0395.md#sym-394339)

<a id="sym-394352"></a>

## SNiagaraStatelessEmitterTemplateOutputVariables::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraStatelessEmitterTemplateWidgets.h, строка 50 · function

```
SNiagaraStatelessEmitterTemplateOutputVariables::SLATE_BEGIN_ARGS(SNiagaraStatelessEmitterTemplateOutputVariables)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-394353"></a>

## SNiagaraStatelessEmitterTemplateOutputVariables::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraStatelessEmitterTemplateWidgets.h, строка 51 · prototype

```
SNiagaraStatelessEmitterTemplateOutputVariables::SLATE_ARGUMENT(TSharedPtr<FNiagaraStatelessEmitterTemplateViewModel>,ViewModel)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-394354"></a>

## SNiagaraStatelessEmitterTemplateOutputVariables::OnRebuildWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraStatelessEmitterTemplateWidgets.h, строка 56 · prototype

```
void SNiagaraStatelessEmitterTemplateOutputVariables::OnRebuildWidget()
```

[Разбор связанной реализации](symbols-0395.md#sym-394342)

<a id="sym-394355"></a>

## SNiagaraStatelessEmitterTemplateCodeView::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraStatelessEmitterTemplateWidgets.h, строка 68 · function

```
SNiagaraStatelessEmitterTemplateCodeView::SLATE_BEGIN_ARGS(SNiagaraStatelessEmitterTemplateCodeView)
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-394356"></a>

## SNiagaraStatelessEmitterTemplateCodeView::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraStatelessEmitterTemplateWidgets.h, строка 69 · prototype

```
SNiagaraStatelessEmitterTemplateCodeView::SLATE_ARGUMENT(TSharedPtr<FNiagaraStatelessEmitterTemplateViewModel>,ViewModel)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-394357"></a>

## SNiagaraStatelessEmitterTemplateCodeView::OnRebuildWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraStatelessEmitterTemplateWidgets.h, строка 74 · prototype

```
void SNiagaraStatelessEmitterTemplateCodeView::OnRebuildWidget()
```

[Разбор связанной реализации](symbols-0395.md#sym-394344)

<a id="sym-394358"></a>

## SNiagaraStatelessEmitterTemplateCodeView::GetHlslText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraStatelessEmitterTemplateWidgets.h, строка 76 · prototype

```
FText SNiagaraStatelessEmitterTemplateCodeView::GetHlslText() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394345)

<a id="sym-394359"></a>

## SNiagaraStatelessEmitterTemplateCodeView::OnCopyToClipboard

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraStatelessEmitterTemplateWidgets.h, строка 78 · prototype

```
void SNiagaraStatelessEmitterTemplateCodeView::OnCopyToClipboard()
```

[Разбор связанной реализации](symbols-0395.md#sym-394346)

<a id="sym-394360"></a>

## SNiagaraSystemScript::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemScript.cpp, строка 13 · function

```
void SNiagaraSystemScript::Construct(const FArguments & InArgs,TSharedRef<FNiagaraSystemViewModel> InSystemViewModel)
```

AST · строки 13–20

```
15 Записывает в SystemViewModel значение InSystemViewModel
16 Операция — ChildSlot [ SNew(SNiagaraScriptGraph, SystemViewModel->GetSystemScriptViewModel()->GetGraphViewModel()) ]
```

<a id="sym-394361"></a>

## SNiagaraSystemScript::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemScript.h, строка 13 · function

```
SNiagaraSystemScript::SLATE_BEGIN_ARGS(SNiagaraSystemScript)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-394362"></a>

## SNiagaraSystemScript::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemScript.h, строка 14 · prototype

```
SNiagaraSystemScript::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-394363"></a>

## SNiagaraSystemScript::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemScript.h, строка 16 · prototype

```
void SNiagaraSystemScript::Construct(const FArguments & InArgs,TSharedRef<FNiagaraSystemViewModel> InSystemViewModel)
```

[Разбор связанной реализации](symbols-0395.md#sym-394360)

<a id="sym-394364"></a>

## SNiagaraSystemUserParameters::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemUserParameters.cpp, строка 21 · function

```
void SNiagaraSystemUserParameters::Construct(const FArguments & InArgs,TSharedPtr<FNiagaraSystemViewModel> InSystemViewModel)
```

AST · строки 21–43

```
23 Записывает в SystemViewModel значение InSystemViewModel
25 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
27 Объявляет — FDetailsViewArgs DetailsViewArgs;
28 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::ENameAreaSettings::HideNameArea
29 Записывает в DetailsViewArgs.bShowOptions значение false
30 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
31 Объявляет — TSharedRef<IDetailsView> ObjectDetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
32 Вызывает ObjectDetailsView->RegisterInstancedCustomPropertyLayout(UNiagaraSystem::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FNiagaraSystemUserParameterDetails::MakeInstance))
33 Вызывает ObjectDetailsView->SetObject(&InSystemViewModel->GetSystem())
35 Операция — ChildSlot [ SNew(SBox) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("UserParameters"))) [ ObjectDetailsView ] ]
```

<a id="sym-394365"></a>

## SNiagaraSystemUserParameters::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemUserParameters.h, строка 16 · function

```
SNiagaraSystemUserParameters::SLATE_BEGIN_ARGS(SNiagaraSystemUserParameters)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-394366"></a>

## SNiagaraSystemUserParameters::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemUserParameters.h, строка 17 · prototype

```
SNiagaraSystemUserParameters::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-394367"></a>

## SNiagaraSystemUserParameters::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemUserParameters.h, строка 21 · function

```
void SNiagaraSystemUserParameters::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-394368"></a>

## UE::NiagaraSystemEditor::Private::ExtendCameraSubmenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 55 · function

```
void UE::NiagaraSystemEditor::Private::ExtendCameraSubmenu(FName InCameraOptionsSubmenuName)
```

AST · строки 55–72

```
57 Объявляет — UToolMenu* const Submenu = UToolMenus::Get()->ExtendMenu(InCameraOptionsSubmenuName);
59 Вызывает Submenu->AddDynamicSection( "EditorCameraExtensionDynamicSection", FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InDynamicMenu) { FToolMenuSection& PositioningSection = InDynamicMenu->FindOrAddSection( "NavigationOptions", LOCTEXT("NavigationOptionsLabel", "Navigation Options") ); PositioningSection.AddMenuEntry(FNiagaraEditorCommands::Get().ToggleOrbit); } ) )
```

<a id="sym-394369"></a>

## UE::NiagaraSystemEditor::Private::ExtendCameraSubmenu::__anon924b5cba0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 63 · function

```
UE::NiagaraSystemEditor::Private::ExtendCameraSubmenu::__anon924b5cba0102(UToolMenu* InDynamicMenu)
```

Лямбда AST · строки 63–69

```
62 Захват лямбды — []
64 Объявляет — FToolMenuSection& PositioningSection = InDynamicMenu->FindOrAddSection( "NavigationOptions", LOCTEXT("NavigationOptionsLabel", "Navigation Options") );
68 Вызывает PositioningSection.AddMenuEntry(FNiagaraEditorCommands::Get().ToggleOrbit)
```

<a id="sym-394370"></a>

## FNiagaraSystemViewportClient::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 81 · prototype

```
FNiagaraSystemViewportClient::DECLARE_DELEGATE_OneParam(FOnScreenShotCaptured,UTexture2D *)
```

Явное объявление · строки 81–81

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnScreenShotCaptured,UTexture2D *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-394371"></a>

## FNiagaraSystemViewportClient::FNiagaraSystemViewportClient

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 84 · prototype

```
FNiagaraSystemViewportClient::FNiagaraSystemViewportClient(FAdvancedPreviewScene & InPreviewScene,const TSharedRef<SNiagaraSystemViewport> & InNiagaraEditorViewport,FOnScreenShotCaptured InOnScreenShotCaptured)
```

[Разбор связанной реализации](symbols-0395.md#sym-394395)

<a id="sym-394372"></a>

## FNiagaraSystemViewportClient::InitDelegates

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 87 · prototype

```
void FNiagaraSystemViewportClient::InitDelegates()
```

[Разбор связанной реализации](symbols-0395.md#sym-394397)

<a id="sym-394373"></a>

## FNiagaraSystemViewportClient::GetBackgroundColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 90 · prototype

```
FLinearColor FNiagaraSystemViewportClient::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394408)

Комментарий исходника

```
FEditorViewportClient interface
```

<a id="sym-394374"></a>

## FNiagaraSystemViewportClient::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 91 · prototype

```
void FNiagaraSystemViewportClient::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0395.md#sym-394398)

<a id="sym-394375"></a>

## FNiagaraSystemViewportClient::Draw

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 92 · prototype

```
void FNiagaraSystemViewportClient::Draw(FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0395.md#sym-394399)

<a id="sym-394376"></a>

## FNiagaraSystemViewportClient::ShouldOrbitCamera

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 93 · prototype

```
bool FNiagaraSystemViewportClient::ShouldOrbitCamera() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394407)

<a id="sym-394377"></a>

## FNiagaraSystemViewportClient::CalcSceneView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 94 · prototype

```
FSceneView * FNiagaraSystemViewportClient::CalcSceneView(FSceneViewFamily * ViewFamily,const int32 ViewIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0395.md#sym-394410)

<a id="sym-394378"></a>

## FNiagaraSystemViewportClient::CanSetWidgetMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 95 · function

```
bool FNiagaraSystemViewportClient::CanSetWidgetMode(UE::Widget::EWidgetMode NewMode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 95–95

```
95 Возвращает false
```

<a id="sym-394379"></a>

## FNiagaraSystemViewportClient::CanCycleWidgetMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 96 · function

```
bool FNiagaraSystemViewportClient::CanCycleWidgetMode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 96–96

```
96 Возвращает false
```

<a id="sym-394380"></a>

## FNiagaraSystemViewportClient::FocusViewport

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 98 · prototype

```
void FNiagaraSystemViewportClient::FocusViewport(FBox FocusBounds,bool bInstant)
```

[Разбор связанной реализации](symbols-0395.md#sym-394409)

<a id="sym-394381"></a>

## FNiagaraSystemViewportClient::SetOrbitModeFromSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 100 · prototype

```
void FNiagaraSystemViewportClient::SetOrbitModeFromSettings()
```

[Разбор связанной реализации](symbols-0395.md#sym-394406)

<a id="sym-394382"></a>

## FNiagaraSystemViewportClient::SetIsSimulateInEditorViewport

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 101 · prototype

```
void FNiagaraSystemViewportClient::SetIsSimulateInEditorViewport(bool bInIsSimulateInEditorViewport)
```

[Разбор связанной реализации](symbols-0395.md#sym-394411)

<a id="sym-394383"></a>

## FNiagaraSystemViewportClient::GetSystemEditorData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 102 · prototype

```
UNiagaraSystemEditorData * FNiagaraSystemViewportClient::GetSystemEditorData() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394412)

<a id="sym-394384"></a>

## FNiagaraSystemViewportClient::DrawInstructionCounts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 104 · prototype

```
void FNiagaraSystemViewportClient::DrawInstructionCounts(UNiagaraSystem * ParticleSystem,FCanvas * Canvas,float & CurrentX,float & CurrentY,UFont * Font,const float FontHeight)
```

[Разбор связанной реализации](symbols-0395.md#sym-394400)

<a id="sym-394385"></a>

## FNiagaraSystemViewportClient::DrawParticleCounts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 105 · prototype

```
void FNiagaraSystemViewportClient::DrawParticleCounts(UNiagaraComponent * Component,FCanvas * Canvas,float & CurrentX,float & CurrentY,UFont * Font,const float FontHeight)
```

[Разбор связанной реализации](symbols-0395.md#sym-394401)

<a id="sym-394386"></a>

## FNiagaraSystemViewportClient::DrawEmitterExecutionOrder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 106 · prototype

```
void FNiagaraSystemViewportClient::DrawEmitterExecutionOrder(UNiagaraComponent * Component,FCanvas * Canvas,float & CurrentX,float & CurrentY,UFont * Font,const float FontHeight)
```

[Разбор связанной реализации](symbols-0395.md#sym-394402)

<a id="sym-394387"></a>

## FNiagaraSystemViewportClient::DrawGpuTickInformation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 107 · prototype

```
void FNiagaraSystemViewportClient::DrawGpuTickInformation(UNiagaraComponent * Component,FCanvas * Canvas,float & CurrentX,float & CurrentY,UFont * Font,const float FontHeight)
```

[Разбор связанной реализации](symbols-0395.md#sym-394403)

<a id="sym-394388"></a>

## FNiagaraSystemViewportClient::DrawMemoryInfo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 108 · prototype

```
void FNiagaraSystemViewportClient::DrawMemoryInfo(UNiagaraComponent * Component,FCanvas * Canvas,float & CurrentX,float & CurrentY,UFont * Font,const float FontHeight)
```

[Разбор связанной реализации](symbols-0395.md#sym-394404)

<a id="sym-394389"></a>

## FNiagaraSystemViewportClient::DrawStatelessInfo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 109 · prototype

```
void FNiagaraSystemViewportClient::DrawStatelessInfo(UNiagaraComponent * Component,FViewport * InViewport,FCanvas * Canvas,UFont * Font,const float FontHeight)
```

[Разбор связанной реализации](symbols-0395.md#sym-394405)

<a id="sym-394390"></a>

## FNiagaraSystemViewportClient::SetUpdateViewportFocus

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 110 · function

```
void FNiagaraSystemViewportClient::SetUpdateViewportFocus(bool bUpdate)
```

Выполняет присваивание bUpdateViewportFocus из bUpdate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–110

```
110 Записывает в bUpdateViewportFocus значение bUpdate
```

<a id="sym-394391"></a>

## FNiagaraSystemViewportClient::SaveSharedViewportSettingsToConfig

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 121 · prototype

```
void FNiagaraSystemViewportClient::SaveSharedViewportSettingsToConfig() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394413)

<a id="sym-394392"></a>

## FNiagaraSystemViewportClient::LoadSharedSettingsFromConfig

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 122 · prototype

```
void FNiagaraSystemViewportClient::LoadSharedSettingsFromConfig()
```

[Разбор связанной реализации](symbols-0395.md#sym-394414)

<a id="sym-394393"></a>

## FNiagaraSystemViewportClient::SavePerAssetViewportSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 123 · prototype

```
void FNiagaraSystemViewportClient::SavePerAssetViewportSettings() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394415)

<a id="sym-394394"></a>

## FNiagaraSystemViewportClient::LoadPerAssetViewportSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 124 · prototype

```
void FNiagaraSystemViewportClient::LoadPerAssetViewportSettings()
```

[Разбор связанной реализации](symbols-0395.md#sym-394416)

<a id="sym-394395"></a>

## FNiagaraSystemViewportClient::FNiagaraSystemViewportClient

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 133 · function

```
FNiagaraSystemViewportClient::FNiagaraSystemViewportClient(FAdvancedPreviewScene & InPreviewScene,const TSharedRef<SNiagaraSystemViewport> & InNiagaraEditorViewport,FOnScreenShotCaptured InOnScreenShotCaptured)
```

AST · строки 133–166

```
134 Инициализирует — : FEditorViewportClient(nullptr, &InPreviewScene, StaticCastSharedRef<SEditorViewport>(InNiagaraEditorViewport)) , AdvancedPreviewScene(&InPreviewScene) , OnScreenShotCaptured(InOnScreenShotCaptured)
138 Записывает в NiagaraViewportPtr значение InNiagaraEditorViewport
141 Записывает в DrawHelper.bDrawPivot значение false
142 Записывает в DrawHelper.bDrawWorldBox значение false
143 Записывает в DrawHelper.bDrawKillZ значение false
144 Записывает в DrawHelper.bDrawGrid значение true
145 Записывает в DrawHelper.GridColorAxis значение FColor(80,80,80)
146 Записывает в DrawHelper.GridColorMajor значение FColor(72,72,72)
147 Записывает в DrawHelper.GridColorMinor значение FColor(64,64,64)
148 Записывает в DrawHelper.PerspectiveGridSize значение UE_OLD_HALF_WORLD_MAX1
149 Вызывает ShowWidget(false)
151 Вызывает FEditorViewportClient::SetViewMode(VMI_Lit)
153 Вызывает EngineShowFlags.SetSnap(0)
155 Вызывает OverrideNearClipPlane(1.0f)
157 Записывает в bCaptureScreenShot значение false
159 Записывает в bDrawAxesGame значение true
162 Вызывает FNiagaraSystemViewportClient::SetIsSimulateInEditorViewport(true)
164 Вызывает LoadSharedSettingsFromConfig()
165 Вызывает LoadPerAssetViewportSettings()
```

<a id="sym-394396"></a>

## FNiagaraSystemViewportClient::~FNiagaraSystemViewportClient

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 168 · function

```
FNiagaraSystemViewportClient::~FNiagaraSystemViewportClient()
```

AST · строки 168–176

```
170 Вызывает SaveSharedViewportSettingsToConfig()
172 Если (NiagaraViewportPtr.IsValid() && NiagaraViewportPtr.Pin()->GetSystemViewModel().IsValid())
174   Вызывает NiagaraViewportPtr.Pin()->GetSystemViewModel().Pin()->OnPreSave().RemoveAll(this)
```

<a id="sym-394397"></a>

## FNiagaraSystemViewportClient::InitDelegates

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 178 · function

```
void FNiagaraSystemViewportClient::InitDelegates()
```

AST · строки 178–184

```
180 Если (NiagaraViewportPtr.IsValid() && NiagaraViewportPtr.Pin()->GetSystemViewModel().IsValid())
182   Вызывает NiagaraViewportPtr.Pin()->GetSystemViewModel().Pin()->OnPreSave().AddSP(this, &FNiagaraSystemViewportClient::SavePerAssetViewportSettings)
```

<a id="sym-394398"></a>

## FNiagaraSystemViewportClient::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 186 · function

```
void FNiagaraSystemViewportClient::Tick(float DeltaSeconds)
```

AST · строки 186–192

```
188 Вызывает FEditorViewportClient::Tick(DeltaSeconds)
191 Вызывает PreviewScene->GetWorld()->Tick(LEVELTICK_All, DeltaSeconds)
```

<a id="sym-394399"></a>

## FNiagaraSystemViewportClient::Draw

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 194 · function

```
void FNiagaraSystemViewportClient::Draw(FViewport * InViewport,FCanvas * Canvas)
```

AST · строки 194–368

```
196 Объявляет — TSharedPtr<SNiagaraSystemViewport> NiagaraViewport = NiagaraViewportPtr.Pin();
197 Объявляет — UNiagaraSystem* ParticleSystem = NiagaraViewport.IsValid() ? NiagaraViewport->GetPreviewComponent()->GetAsset() : nullptr;
198 Объявляет — UNiagaraComponent* Component = NiagaraViewport.IsValid() ? NiagaraViewport->GetPreviewComponent() : nullptr;
200 Объявляет — FNiagaraSystemInstanceControllerConstPtr SystemInstanceController = NiagaraViewport.IsValid() ? NiagaraViewport->GetPreviewComponent()->GetSystemInstanceController() : nullptr;
201 Если (Component && SystemInstanceController.IsValid() && SystemInstanceController->GetAge() > 0.0)
203   Объявляет — FBox Bounds = Component->Bounds.GetBox();
204   Если (bUpdateViewportFocus && Bounds.IsValid)
207     Обновляет Bounds операцией += с Bounds.GetCenter() - FVector(100.0)
208     Обновляет Bounds операцией += с Bounds.GetCenter() + FVector(100.0)
210     Объявляет — const bool bCachedShouldOrbitCamera = ShouldOrbitCamera();
211     Вызывает FocusViewport(Bounds, true)
212     Вызывает ToggleOrbitCamera(bCachedShouldOrbitCamera)
213     Вызывает SetUpdateViewportFocus(false)
216   Объявляет — UWorld* World = Component->GetWorld();
217   Если (World && ParticleSystem && !ParticleSystem->bFixedBounds)
219     Объявляет — FNiagaraSystemInstance* SystemInstance = SystemInstanceController->GetSystemInstance_Unsafe();
220     Объявляет — const TArray<FNiagaraEmitterHandle>& EmitterHandles = ParticleSystem->GetEmitterHandles();
221     Цикл — for (int32 i=0; i < EmitterHandles.Num(); ++i)
223       Если (!EmitterHandles[i].GetIsEnabled() || !EmitterHandles[i].GetDebugShowBounds())
225         Переходит к следующей итерации — continue;
227       Объявляет — const FNiagaraEmitterInstance& EmitterInstance = SystemInstance->GetEmitters()[i].Get();
228       Объявляет — const FTransform& Transform = Component->GetComponentTransform();
229       Объявляет — const FBox EmitterBounds = EmitterInstance.GetBounds();
230       Вызывает DrawDebugBox(World, EmitterBounds.GetCenter() + Transform.GetLocation(), EmitterBounds.GetExtent(), Transform.GetRotation(), FColor::Green)
235 Объявляет — const bool bDrawBounds = NiagaraViewport.IsValid() && NiagaraViewport->GetDrawElement(SNiagaraSystemViewport::EDrawElements::Bounds);
236 Если (bDrawBounds)
238   Вызывает EngineShowFlags.SetBounds(true)
239   Записывает в EngineShowFlags.Game значение 1
241 Иначе
243   Вызывает EngineShowFlags.SetBounds(false)
244   Записывает в EngineShowFlags.Game значение 0
247 Если (ParticleSystem && Component)
249   Объявляет — UWorld* World = Component->GetWorld();
252   Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : ParticleSystem->GetEmitterHandles())
254     Объявляет — UNiagaraStatelessEmitter* StatelessEmitter = EmitterHandle.GetStatelessEmitter();
255     Если (!StatelessEmitter || EmitterHandle.GetEmitterMode() != ENiagaraEmitterMode::Stateless)
257       Переходит к следующей итерации — continue;
260     Вызывает StatelessEmitter->DrawModuleDebug(World, Component->GetComponentTransform())
264   Если (bDrawBounds)
266     Объявляет — const FBox StreamingBounds = ParticleSystem->GetInitialStreamingBounds();
267     Если (StreamingBounds.IsValid)
269       Вызывает DrawDebugBox( World, StreamingBounds.GetCenter(), StreamingBounds.GetExtent(), FQuat::Identity, FColor::Green )
280 Вызывает FEditorViewportClient::Draw(InViewport, Canvas)
282 Если (NiagaraViewport.IsValid() )
284   Объявляет — float CurrentX = 10.0f;
285   Объявляет — float CurrentY = 50.0f;
286   Объявляет — UFont* Font = GEngine->GetSmallFont();
287   Объявляет — const float FontHeight = Font->GetMaxCharHeight() * 1.1f;
289   Если (NiagaraViewport->GetDrawElement(SNiagaraSystemViewport::EDrawElements::EmitterExecutionOrder) && Component)
291     Вызывает DrawEmitterExecutionOrder(Component, Canvas, CurrentX, CurrentY, Font, FontHeight)
292     Обновляет CurrentY операцией += с FontHeight
294   Если (NiagaraViewport->GetDrawElement(SNiagaraSystemViewport::EDrawElements::GpuTickInformation) && Component)
296     Вызывает DrawGpuTickInformation(Component, Canvas, CurrentX, CurrentY, Font, FontHeight)
297     Обновляет CurrentY операцией += с FontHeight
299   Если (NiagaraViewport->GetDrawElement(SNiagaraSystemViewport::EDrawElements::InstructionCounts) && ParticleSystem)
301     Вызывает DrawInstructionCounts(ParticleSystem, Canvas, CurrentX, CurrentY, Font, FontHeight)
302     Обновляет CurrentY операцией += с FontHeight
304   Если (NiagaraViewport->GetDrawElement(SNiagaraSystemViewport::EDrawElements::MemoryInfo) && Component)
306     Вызывает DrawMemoryInfo(Component, Canvas, CurrentX, CurrentY, Font, FontHeight)
307     Обновляет CurrentY операцией += с FontHeight
309   Если (NiagaraViewport->GetDrawElement(SNiagaraSystemViewport::EDrawElements::ParticleCounts) && Component)
311     Вызывает DrawParticleCounts(Component, Canvas, CurrentX, CurrentY, Font, FontHeight)
312     Обновляет CurrentY операцией += с FontHeight
314   Если (NiagaraViewport->GetDrawElement(SNiagaraSystemViewport::EDrawElements::StatelessInfo) && Component)
316     Объявляет — UFont* TinyFont = GEngine->GetTinyFont();
317     Вызывает DrawStatelessInfo(Component, InViewport, Canvas, TinyFont, TinyFont->GetMaxCharHeight() * 1.1f)
319   Если (NiagaraViewport->GetDrawElement(SNiagaraSystemViewport::EDrawElements::OriginAxis) && Component)
321     Объявляет — UWorld* World = Component->GetWorld();
322     Объявляет — ULineBatchComponent* LineBatcher = World->GetLineBatcher(UWorld::ELineBatcherType::World);
324     Объявляет — const FVector XAxis(1, 0, 0);
325     Объявляет — const FVector YAxis(0, 1, 0);
326     Объявляет — const FVector ZAxis(0, 0, 1);
328     Объявляет — FMatrix ArrowMatrix = FMatrix(XAxis, YAxis, ZAxis, FVector::ZeroVector);
329     Вызывает LineBatcher->DrawDirectionalArrow(ArrowMatrix, FColorList::Red, 50.f, 4.0f, SDPG_World)
331     Записывает в ArrowMatrix значение FMatrix(YAxis, ZAxis, XAxis, FVector::ZeroVector)
332     Вызывает LineBatcher->DrawDirectionalArrow(ArrowMatrix, FColorList::Green, 50.f, 4.0f, SDPG_World)
334     Записывает в ArrowMatrix значение FMatrix(ZAxis, XAxis, YAxis, FVector::ZeroVector)
335     Вызывает LineBatcher->DrawDirectionalArrow(ArrowMatrix, FColorList::Blue, 50.f, 4.0f, SDPG_World)
339 Если (bCaptureScreenShot && ScreenShotOwner.IsValid() && OnScreenShotCaptured.IsBound())
341   Объявляет — int32 SrcWidth = InViewport->GetSizeXY().X;
342   Объявляет — int32 SrcHeight = InViewport->GetSizeXY().Y;
344   Объявляет — TArray<FColor> OrigBitmap;
345   Если (InViewport->ReadPixels(OrigBitmap))
347     Вызывает check(OrigBitmap.Num() == SrcWidth * SrcHeight)
350     Объявляет — TArray<FColor> ScaledBitmap;
351     Объявляет — int32 ScaledWidth = 512;
352     Объявляет — int32 ScaledHeight = 512;
353     Вызывает FImageUtils::CropAndScaleImage(SrcWidth, SrcHeight, ScaledWidth, ScaledHeight, OrigBitmap, ScaledBitmap)
356     Объявляет — FCreateTexture2DParameters Params;
357     Записывает в Params.bDeferCompression значение true
359     Объявляет — UTexture2D* ThumbnailImage = FImageUtils::CreateTexture2D(ScaledWidth, ScaledHeight, ScaledBitmap, ScreenShotOwner.Get(), TEXT("ThumbnailTexture"), RF_NoFlags, Params);
361     Вызывает OnScreenShotCaptured.Execute(ThumbnailImage)
362     Вызывает NiagaraViewport->GetPreviewComponent()->MarkRenderStateDirty()
365   Записывает в bCaptureScreenShot значение false
366   Вызывает ScreenShotOwner.Reset()
```

<a id="sym-394400"></a>

## FNiagaraSystemViewportClient::DrawInstructionCounts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 370 · function

```
void FNiagaraSystemViewportClient::DrawInstructionCounts(UNiagaraSystem * ParticleSystem,FCanvas * Canvas,float & CurrentX,float & CurrentY,UFont * Font,const float FontHeight)
```

AST · строки 370–421

```
372 Вызывает Canvas->DrawShadowedString(CurrentX, CurrentY, TEXT("Instruction Counts"), Font, FLinearColor::White)
373 Обновляет CurrentY операцией += с FontHeight
375 Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : ParticleSystem->GetEmitterHandles())
377   Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterHandle.GetEmitterData();
378   Если (EmitterData == nullptr)
380     Переходит к следующей итерации — continue;
383   Вызывает Canvas->DrawShadowedString(CurrentX + 10.0f, CurrentY, *FString::Printf(TEXT("Emitter %s"), *EmitterHandle.GetName().ToString()), Font, FLinearColor::White)
384   Обновляет CurrentY операцией += с FontHeight
386   Объявляет — TArray<UNiagaraScript*> EmitterScripts;
387   Вызывает EmitterData->GetScripts(EmitterScripts)
389   Перебор — for (UNiagaraScript* Script : EmitterScripts)
391     Если (Script->GetUsage() == ENiagaraScriptUsage::ParticleGPUComputeScript)
393       Объявляет — FNiagaraShaderScript* ShaderScript = Script->GetRenderThreadScript();
394       Если (ShaderScript != nullptr && ShaderScript->GetBaseVMScript() != nullptr)
396         Объявляет — TConstArrayView<FSimulationStageMetaData> SimulationStageMetaData = ShaderScript->GetBaseVMScript()->GetSimulationStageMetaData();
397         Цикл — for (int32 iSimStageIndex = 0; iSimStageIndex < SimulationStageMetaData.Num(); ++iSimStageIndex)
399           Объявляет — FNiagaraShaderRef Shader = ShaderScript->GetShaderGameThread(iSimStageIndex);
400           Если (Shader.IsValid())
402             Объявляет — FColor DisplayColor = FColor(196, 196, 196);
403             Объявляет — FString StageName = SimulationStageMetaData[iSimStageIndex].SimulationStageName.ToString();
404             Вызывает Canvas->DrawShadowedString(CurrentX + 20.0f, CurrentY, *FString::Printf(TEXT("GPU StageName(%s) Stage(%d) = %u"), *StageName, iSimStageIndex, Shader->GetNumInstructions()), Font, DisplayColor)
405             Обновляет CurrentY операцией += с FontHeight
410     Иначе
412       Объявляет — const uint32 NumInstructions = Script->GetVMExecutableData().LastOpCount;
413       Если (NumInstructions > 0)
415         Вызывает Canvas->DrawShadowedString(CurrentX + 20.0f, CurrentY, *FString::Printf(TEXT("%s = %u"), *Script->GetName(), NumInstructions), Font, FLinearColor::White)
416         Обновляет CurrentY операцией += с FontHeight
```

<a id="sym-394401"></a>

## FNiagaraSystemViewportClient::DrawParticleCounts

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 423 · function

```
void FNiagaraSystemViewportClient::DrawParticleCounts(UNiagaraComponent * Component,FCanvas * Canvas,float & CurrentX,float & CurrentY,UFont * Font,const float FontHeight)
```

AST · строки 423–484

```
426 Объявляет — FNiagaraSystemInstanceControllerPtr SystemInstanceController = Component->GetSystemInstanceController();
427 Объявляет — FNiagaraSystemInstance* SystemInstance = SystemInstanceController.IsValid() ? SystemInstanceController->GetSoloSystemInstance() : nullptr;
428 Если (SystemInstance)
430   Объявляет — FCanvasTextItem TextItem(FVector2D(CurrentX, CurrentY), FText::FromString(TEXT("Particle Counts")), Font, FLinearColor::White);
431   Вызывает TextItem.EnableShadow(FLinearColor::Black)
432   Вызывает TextItem.Draw(Canvas)
433   Обновляет CurrentY операцией += с FontHeight
435   Перебор — for (const FNiagaraEmitterInstanceRef& EmitterInstance : SystemInstance->GetEmitters())
437     Объявляет — const FNiagaraEmitterHandle& EmitterHandle = EmitterInstance->GetEmitterHandle();
438     Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterHandle.GetEmitterData();
440     Объявляет — const FName EmitterName = EmitterHandle.GetName();
441     Объявляет — const int32 CurrentCount = EmitterInstance->GetNumParticles();
442     Объявляет — const int32 MaxCount = EmitterData ? EmitterData->GetMaxParticleCountEstimate() : 0;
443     Объявляет — const bool IsIsolated = EmitterHandle.IsIsolated();
444     Объявляет — const bool IsEnabled = EmitterHandle.GetIsEnabled();
445     Объявляет — const ENiagaraExecutionState ExecutionState = EmitterInstance->GetExecutionState();
446     Объявляет — const FString EmitterExecutionString = UEnum::GetValueAsString(ExecutionState);
447     Объявляет — const int32 EmitterExecutionStringValueIndex = EmitterExecutionString.Find(TEXT("::"));
448     Объявляет — const TCHAR* EmitterExecutionText = EmitterExecutionStringValueIndex == INDEX_NONE ? *EmitterExecutionString : *EmitterExecutionString + EmitterExecutionStringValueIndex + 2;
449     Объявляет — const TCHAR* EmitterMode = EmitterHandle.GetEmitterMode() == ENiagaraEmitterMode::Stateless ? TEXT("[Lightweight]") : TEXT("");
451     Записывает в TextItem.Text значение FText::FromString(FString::Printf(TEXT("%i Current, %i Max (est.) - [%s] [%s] %s"), CurrentCount, MaxCount, *EmitterName.ToString(), EmitterExecutionText, EmitterMode))
452     Записывает в TextItem.Position значение FVector2D(CurrentX, CurrentY)
453     Записывает в TextItem.bOutlined значение IsIsolated
454     Записывает в TextItem.OutlineColor значение FLinearColor(0.7f, 0.0f, 0.0f)
455     Вызывает TextItem.SetColor(IsEnabled ? FLinearColor::White : FLinearColor::Gray)
456     Вызывает TextItem.Draw(Canvas)
457     Обновляет CurrentY операцией += с FontHeight
460 Иначе
460   Если ( UNiagaraSystem* NiagaraSystem = Component->GetAsset() )
462     Объявляет — const bool bHasOutstandingCompilation = NiagaraSystem->HasOutstandingCompilationRequests();
464     Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : NiagaraSystem->GetEmitterHandles())
466       Объявляет — FVersionedNiagaraEmitterData* EmitterData = EmitterHandle.GetEmitterData();
467       Если (EmitterData == nullptr)
469         Переходит к следующей итерации — continue;
473       Объявляет — const bool bEmitterCompiling = bHasOutstandingCompilation && !EmitterData->IsReadyToRun();
474       Если (!bEmitterCompiling)
476         Переходит к следующей итерации — continue;
479       Объявляет — FString CompilingText = FString::Printf(TEXT("%s - %s"), *FText::FromString("Compiling Emitter").ToString(), *EmitterHandle.GetUniqueInstanceName());
480       Вызывает Canvas->DrawShadowedString(CurrentX, CurrentY, *CompilingText, Font, FLinearColor::Yellow)
481       Обновляет CurrentY операцией += с FontHeight
```

<a id="sym-394402"></a>

## FNiagaraSystemViewportClient::DrawEmitterExecutionOrder

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 486 · function

```
void FNiagaraSystemViewportClient::DrawEmitterExecutionOrder(UNiagaraComponent * Component,FCanvas * Canvas,float & CurrentX,float & CurrentY,UFont * Font,const float FontHeight)
```

AST · строки 486–514

```
488 Объявляет — UNiagaraSystem* NiagaraSystem = Component->GetAsset();
489 Если (NiagaraSystem == nullptr)
490   Завершает вызов без значения
492 Вызывает Canvas->DrawShadowedString(CurrentX, CurrentY, TEXT("Emitter Execution Order"), Font, FLinearColor::White)
493 Обновляет CurrentY операцией += с FontHeight
495 Если ( NiagaraSystem->IsReadyToRun() )
497   Объявляет — TConstArrayView<FNiagaraEmitterExecutionIndex> ExecutionOrder = NiagaraSystem->GetEmitterExecutionOrder();
498   Объявляет — int32 DisplayIndex = 0;
499   Перебор — for (const FNiagaraEmitterExecutionIndex& EmitterExecIndex : ExecutionOrder)
501     Объявляет — const FNiagaraEmitterHandle& EmitterHandle = NiagaraSystem->GetEmitterHandle(EmitterExecIndex.EmitterIndex);
502     Если (FVersionedNiagaraEmitterData* NiagaraEmitter = EmitterHandle.GetEmitterData())
504       Если (EmitterExecIndex.bStartNewOverlapGroup)
506         Вызывает Canvas->DrawShadowedString(CurrentX, CurrentY, TEXT("<Overlap Barrier>"), Font, FLinearColor::White)
507         Обновляет CurrentY операцией += с FontHeight
509       Вызывает Canvas->DrawShadowedString(CurrentX, CurrentY, *FString::Printf(TEXT("%d - %s"), ++DisplayIndex, NiagaraEmitter->GetDebugSimName()), Font, FLinearColor::White)
510       Обновляет CurrentY операцией += с FontHeight
```

<a id="sym-394403"></a>

## FNiagaraSystemViewportClient::DrawGpuTickInformation

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 516 · function

```
void FNiagaraSystemViewportClient::DrawGpuTickInformation(UNiagaraComponent * Component,FCanvas * Canvas,float & CurrentX,float & CurrentY,UFont * Font,const float FontHeight)
```

AST · строки 516–579

```
518 Объявляет — FNiagaraSystemInstanceControllerConstPtr SystemInstanceController = Component->GetSystemInstanceController();
519 Если (SystemInstanceController.IsValid() == false)
521   Завершает вызов без значения
524 Объявляет — FNiagaraSystemInstance* SystemInstance = SystemInstanceController->GetSystemInstance_Unsafe();
525 Если (SystemInstance == nullptr)
527   Завершает вызов без значения
530 Вызывает Canvas->DrawShadowedString(CurrentX, CurrentY, TEXT("Gpu Tick Information"), Font, FLinearColor::White)
531 Обновляет CurrentY операцией += с FontHeight
533 Если (SystemInstance->IsReadyToRun())
535   Если (const FNiagaraSystemGpuComputeProxy* ComputeProxy = SystemInstance->GetSystemGpuComputeProxy())
537     Объявляет — static UEnum* GpuComputeTickStageEnum = StaticEnum<ENiagaraGpuComputeTickStage::Type>();
538     Объявляет — const ENiagaraGpuComputeTickStage::Type GpuTickStage = ComputeProxy->GetComputeTickStage();
539     Объявляет — const FLinearColor TextColor = GpuTickStage == ENiagaraGpuComputeTickStage::First ? FLinearColor::White : FLinearColor::Yellow;
540     Вызывает Canvas->DrawShadowedString(CurrentX + 5.0f, CurrentY, *FString::Printf(TEXT("GpuTickStage = %s"), *GpuComputeTickStageEnum->GetNameStringByValue(GpuTickStage)), Font, TextColor)
541     Обновляет CurrentY операцией += с FontHeight
543   Иначе
545     Вызывает Canvas->DrawShadowedString(CurrentX + 5.0f, CurrentY, TEXT("No GPU Emitters"), Font, FLinearColor::White)
546     Обновляет CurrentY операцией += с FontHeight
548   Если (SystemInstance->RequiresGlobalDistanceField())
550     Вызывает Canvas->DrawShadowedString(CurrentX + 5.0f, CurrentY, TEXT("RequiresGlobalDistanceField"), Font, FLinearColor::White)
551     Обновляет CurrentY операцией += с FontHeight
553   Если (SystemInstance->RequiresDepthBuffer())
555     Вызывает Canvas->DrawShadowedString(CurrentX + 5.0f, CurrentY, TEXT("RequiresDepthBuffer"), Font, FLinearColor::White)
556     Обновляет CurrentY операцией += с FontHeight
558   Если (SystemInstance->RequiresEarlyViewData())
560     Вызывает Canvas->DrawShadowedString(CurrentX + 5.0f, CurrentY, TEXT("RequiresEarlyViewData"), Font, FLinearColor::White)
561     Обновляет CurrentY операцией += с FontHeight
563   Если (SystemInstance->RequiresViewUniformBuffer())
565     Вызывает Canvas->DrawShadowedString(CurrentX + 5.0f, CurrentY, TEXT("RequiresViewUniformBuffer"), Font, FLinearColor::White)
566     Обновляет CurrentY операцией += с FontHeight
568   Если (SystemInstance->RequiresRayTracingScene())
570     Вызывает Canvas->DrawShadowedString(CurrentX + 5.0f, CurrentY, TEXT("RequiresRayTracingScene"), Font, FLinearColor::White)
571     Обновляет CurrentY операцией += с FontHeight
573   Если (SystemInstance->RequiresCurrentFrameNDC())
575     Вызывает Canvas->DrawShadowedString(CurrentX + 5.0f, CurrentY, TEXT("RequiresCurrentFrameNDC"), Font, FLinearColor::White)
576     Обновляет CurrentY операцией += с FontHeight
```

<a id="sym-394404"></a>

## FNiagaraSystemViewportClient::DrawMemoryInfo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 581 · function

```
void FNiagaraSystemViewportClient::DrawMemoryInfo(UNiagaraComponent * Component,FCanvas * Canvas,float & CurrentX,float & CurrentY,UFont * Font,const float FontHeight)
```

AST · строки 581–628

```
584 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
585 Объявляет — const double RefreshTime = 2.0;
586 Если ((CurrentTime - MemReportLastCheckedTime) > RefreshTime)
588   Записывает в MemReportLastCheckedTime значение CurrentTime
589   Вызывает MemReport.GenerateReport(FNiagaraSystemMemReport::EReportType::Basic, Component->GetAsset())
592 Объявляет — FResourceSizeEx ComponentResSize = FResourceSizeEx(EResourceSizeMode::EstimatedTotal);
593 Вызывает Component->GetResourceSizeEx(ComponentResSize)
594 Объявляет — const uint64 MemComponentCost = ComponentResSize.GetTotalMemoryBytes();
597 Вызывает Canvas->DrawShadowedString(CurrentX, CurrentY, TEXT("Memory Info (Approximate)"), Font, FLinearColor::White)
598 Обновляет CurrentY операцией += с FontHeight
599 Обновляет CurrentX операцией += с 8.0f
602 Перебор — for (const FNiagaraSystemMemReport::FNode& Node : MemReport.GetNodes())
604   Вызывает Canvas->DrawShadowedString( CurrentX + (Node.Depth * 8.0f), CurrentY, *FString::Printf(TEXT("- %s %s = %skb (%s bytes)"), *Node.ObjectClass.ToString(), *Node.ObjectName.ToString(), *FString::FormatAsNumber(FMath::DivideAndRoundUp(uint32(Node.InclusiveSizeBytes), 1024u)), *FString::FormatAsNumber(Node.InclusiveSizeBytes)), Font, FLinearColor::White )
609   Обновляет CurrentY операцией += с FontHeight
613 Объявляет — const uint32 DIMemory = uint32(MemReport.GetDataInterfaceSizeBytes());
614 Вызывает Canvas->DrawShadowedString( CurrentX, CurrentY, *FString::Printf(TEXT("- DataInterface = %skb (%s bytes) - Included In NiagaraSystem Mem"), *FString::FormatAsNumber(FMath::DivideAndRoundUp(DIMemory, 1024u)), *FString::FormatAsNumber(DIMemory)), Font, FLinearColor::White )
619 Обновляет CurrentY операцией += с FontHeight
622 Вызывает Canvas->DrawShadowedString( CurrentX, CurrentY, *FString::Printf(TEXT("- Component = %skb (%s bytes)"), *FString::FormatAsNumber(FMath::DivideAndRoundUp(uint32(MemComponentCost), 1024u)), *FString::FormatAsNumber(uint32(MemComponentCost))), Font, FLinearColor::White )
627 Обновляет CurrentY операцией += с FontHeight
```

<a id="sym-394405"></a>

## FNiagaraSystemViewportClient::DrawStatelessInfo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 630 · function

```
void FNiagaraSystemViewportClient::DrawStatelessInfo(UNiagaraComponent * Component,FViewport * InViewport,FCanvas * Canvas,UFont * Font,const float FontHeight)
```

AST · строки 630–674

```
632 Объявляет — UNiagaraSystem* NiagaraSystem = Component->GetAsset();
633 Если (!NiagaraSystem)
635   Завершает вызов без значения
638 Объявляет — int32 NumStatelessEmitters = 0;
639 Объявляет — int32 NumEmitters = 0;
641 Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : NiagaraSystem->GetEmitterHandles())
643   Если (EmitterHandle.GetIsEnabled())
645     Операция — ++NumEmitters
646     Объявляет — UNiagaraStatelessEmitter* StatelessEmitter = EmitterHandle.GetEmitterMode() == ENiagaraEmitterMode::Stateless ? EmitterHandle.GetStatelessEmitter() : nullptr;
647     Если (StatelessEmitter)
649       Операция — ++NumStatelessEmitters
654 Если (NumStatelessEmitters > 0)
656   Объявляет — const FVector2D ScaledViewportSize = FVector2D(InViewport->GetSizeXY()) / Canvas->GetDPIScale();
657   Объявляет — FCanvasTextItem TextItem(FVector2D::ZeroVector, FText::GetEmpty(), Font, FLinearColor::White);
659   Объявляет — FString StatelessInfo = FString::Printf(TEXT("Stateless: %d / %d Emitters "), NumStatelessEmitters, NumEmitters);
661   Если (const TCHAR* SystemStateModeString = NiagaraSystem->GetSystemStateModeString())
663     Вызывает StatelessInfo.Append(SystemStateModeString)
666   Объявляет — int32 Width = 0;
667   Объявляет — int32 Height = 0;
668   Вызывает UCanvas::ClippedStrLen(Font, 1.0f, 1.0f, Width, Height, *StatelessInfo)
670   Записывает в TextItem.Text значение FText::FromString(StatelessInfo)
671   Вызывает TextItem.EnableShadow(FLinearColor::Black)
672   Вызывает TextItem.Draw(Canvas, ScaledViewportSize.X - 5 - float(Width), ScaledViewportSize.Y - 5 - float(Height))
```

<a id="sym-394406"></a>

## FNiagaraSystemViewportClient::SetOrbitModeFromSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 676 · function

```
void FNiagaraSystemViewportClient::SetOrbitModeFromSettings()
```

AST · строки 676–690

```
678 Объявляет — const UNiagaraSettings* Settings = GetDefault<UNiagaraSettings>();
679 Вызывает check(Settings)
681 Объявляет — UNiagaraSystemEditorData* EditorData = GetSystemEditorData();
682 Если (EditorData)
684   Записывает в bUsingOrbitCamera значение EditorData->GetAssetViewportSettings().bUseOrbitMode
686 Иначе
688   Записывает в bUsingOrbitCamera значение Settings->bSystemViewportInOrbitMode
```

<a id="sym-394407"></a>

## FNiagaraSystemViewportClient::ShouldOrbitCamera

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 692 · function

```
bool FNiagaraSystemViewportClient::ShouldOrbitCamera() const
```

AST · строки 692–695

```
694 Возвращает bUsingOrbitCamera
```

<a id="sym-394408"></a>

## FNiagaraSystemViewportClient::GetBackgroundColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 698 · function

```
FLinearColor FNiagaraSystemViewportClient::GetBackgroundColor() const
```

AST · строки 698–707

```
700 Если (AdvancedPreviewScene != nullptr)
702   Возвращает AdvancedPreviewScene->GetBackgroundColor()
705 Объявляет — FLinearColor BackgroundColor = FLinearColor::Black;
706 Возвращает BackgroundColor
```

<a id="sym-394409"></a>

## FNiagaraSystemViewportClient::FocusViewport

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 709 · function

```
void FNiagaraSystemViewportClient::FocusViewport(FBox FocusBounds,bool bInstant)
```

AST · строки 709–724

```
711 Если (FocusBounds.IsValid == false)
713   Завершает вызов без значения
716 Объявляет — UNiagaraSystemEditorData* SystemEditorData = GetSystemEditorData();
717 Если (SystemEditorData && SystemEditorData->GetViewportManualFocusDistanceEnabled())
719   Объявляет — const float Distance = SystemEditorData->GetViewportManualFocusDistance();
720   Объявляет — const FVector HDistance = FVector(Distance * 0.5f);
721   Записывает в FocusBounds значение FBox(FocusBounds.GetCenter() - HDistance, FocusBounds.GetCenter() + HDistance)
723 Вызывает FocusViewportOnBox(FocusBounds, bInstant)
```

<a id="sym-394410"></a>

## FNiagaraSystemViewportClient::CalcSceneView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 726 · function

```
FSceneView * FNiagaraSystemViewportClient::CalcSceneView(FSceneViewFamily * ViewFamily,const int32 StereoViewIndex)
```

AST · строки 726–733

```
728 Объявляет — FSceneView* SceneView = FEditorViewportClient::CalcSceneView(ViewFamily);
729 Объявляет — FFinalPostProcessSettings::FCubemapEntry& CubemapEntry = *new(SceneView->FinalPostProcessSettings.ContributingCubemaps) FFinalPostProcessSettings::FCubemapEntry;
730 Записывает в CubemapEntry.AmbientCubemap значение GUnrealEd->GetThumbnailManager()->AmbientCubemap
731 Записывает в CubemapEntry.AmbientCubemapTintMulScaleValue значение FLinearColor::White
732 Возвращает SceneView
```

<a id="sym-394411"></a>

## FNiagaraSystemViewportClient::SetIsSimulateInEditorViewport

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 735 · function

```
void FNiagaraSystemViewportClient::SetIsSimulateInEditorViewport(bool bInIsSimulateInEditorViewport)
```

Выполняет присваивание bIsSimulateInEditorViewport из bInIsSimulateInEditorViewport. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 735–748

```
737 Записывает в bIsSimulateInEditorViewport значение bInIsSimulateInEditorViewport
```

<a id="sym-394412"></a>

## FNiagaraSystemViewportClient::GetSystemEditorData

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 750 · function

```
UNiagaraSystemEditorData * FNiagaraSystemViewportClient::GetSystemEditorData() const
```

AST · строки 750–758

```
752 Объявляет — TSharedPtr<SNiagaraSystemViewport> NiagaraViewport = NiagaraViewportPtr.Pin();
753 Если (NiagaraViewport.IsValid() && NiagaraViewport->GetPreviewComponent() && NiagaraViewport->GetPreviewComponent()->GetAsset())
755   Возвращает Cast<UNiagaraSystemEditorData>(NiagaraViewport->GetPreviewComponent()->GetAsset()->GetEditorData())
757 Возвращает nullptr
```

<a id="sym-394413"></a>

## FNiagaraSystemViewportClient::SaveSharedViewportSettingsToConfig

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 760 · function

```
void FNiagaraSystemViewportClient::SaveSharedViewportSettingsToConfig() const
```

AST · строки 760–780

```
762 Если (GUnrealEd && GetDefault<UNiagaraEditorSettings>())
764   Объявляет — const FEngineShowFlags& EditorShowFlagsToSave = IsInGameView() ? LastEngineShowFlags : EngineShowFlags;
765   Объявляет — const FEngineShowFlags& GameShowFlagsToSave = IsInGameView() ? EngineShowFlags : LastEngineShowFlags;
767   Объявляет — FNiagaraViewportSharedSettings ViewportSharedSettings = GetDefault<UNiagaraEditorSettings>()->GetViewportSharedSettings();
768   Записывает в ViewportSharedSettings.ViewportType значение ViewportType
769   Записывает в ViewportSharedSettings.PerspViewModeIndex значение GetPerspViewMode()
770   Записывает в ViewportSharedSettings.OrthoViewModeIndex значение GetOrthoViewMode()
771   Записывает в ViewportSharedSettings.EditorShowFlagsString значение EditorShowFlagsToSave.ToString()
772   Записывает в ViewportSharedSettings.GameShowFlagsString значение GameShowFlagsToSave.ToString()
773   Записывает в ViewportSharedSettings.ExposureSettings значение ExposureSettings
774   Записывает в ViewportSharedSettings.FOVAngle значение FOVAngle
775   Записывает в ViewportSharedSettings.bShowOnScreenStats значение ShouldShowStats()
776   Вызывает SaveRealtimeStateToConfig(ViewportSharedSettings.bIsRealtime)
778   Вызывает GetMutableDefault<UNiagaraEditorSettings>()->SetViewportSharedSettings(ViewportSharedSettings)
```

<a id="sym-394414"></a>

## FNiagaraSystemViewportClient::LoadSharedSettingsFromConfig

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 782 · function

```
void FNiagaraSystemViewportClient::LoadSharedSettingsFromConfig()
```

AST · строки 782–831

```
784 Объявляет — const FNiagaraViewportSharedSettings& ViewportSharedSettings = GetDefault<UNiagaraEditorSettings>()->GetViewportSharedSettings();
786 Объявляет — FEngineShowFlags EditorShowFlags(ESFIM_Editor);
787 Объявляет — FEngineShowFlags GameShowFlags(ESFIM_Game);
789 Вызывает EditorShowFlags.DisableAdvancedFeatures()
791 Если (!ViewportSharedSettings.EditorShowFlagsString.IsEmpty())
793   Вызывает EditorShowFlags.SetFromString(*ViewportSharedSettings.EditorShowFlagsString)
796 Если (!ViewportSharedSettings.GameShowFlagsString.IsEmpty())
798   Вызывает GameShowFlags.SetFromString(*ViewportSharedSettings.GameShowFlagsString)
801 Если (ViewportSharedSettings.ViewportType == LVT_Perspective)
803   Вызывает ApplyViewMode(ViewportSharedSettings.PerspViewModeIndex, true, EditorShowFlags)
804   Вызывает ApplyViewMode(ViewportSharedSettings.PerspViewModeIndex, true, GameShowFlags)
806 Иначе
808   Вызывает ApplyViewMode(ViewportSharedSettings.OrthoViewModeIndex, false, EditorShowFlags)
809   Вызывает ApplyViewMode(ViewportSharedSettings.OrthoViewModeIndex, false, GameShowFlags)
813 Если (ViewportSharedSettings.ViewportType != LVT_Perspective)
815   Записывает в EditorShowFlags.MotionBlur значение 0
816   Записывает в EditorShowFlags.Fog значение 0
817   Вызывает EditorShowFlags.SetDepthOfField(false)
818   Записывает в GameShowFlags.MotionBlur значение 0
819   Записывает в GameShowFlags.Fog значение 0
820   Вызывает GameShowFlags.SetDepthOfField(false)
823 Записывает в ViewportType значение ViewportSharedSettings.ViewportType
824 Записывает в EngineShowFlags значение EditorShowFlags
825 Записывает в LastEngineShowFlags значение GameShowFlags
826 Записывает в ExposureSettings значение ViewportSharedSettings.ExposureSettings
827 Вызывает SetRealtime(ViewportSharedSettings.bIsRealtime)
828 Вызывает SetShowStats(ViewportSharedSettings.bShowOnScreenStats)
829 Записывает в ViewFOV значение FOVAngle = ViewportSharedSettings.FOVAngle
830 Вызывает SetViewModes(ViewportSharedSettings.PerspViewModeIndex, ViewportSharedSettings.OrthoViewModeIndex )
```

<a id="sym-394415"></a>

## FNiagaraSystemViewportClient::SavePerAssetViewportSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 833 · function

```
void FNiagaraSystemViewportClient::SavePerAssetViewportSettings() const
```

AST · строки 833–842

```
835 Если (UNiagaraSystemEditorData* SystemEditorData = GetSystemEditorData())
837   Объявляет — FNiagaraPerAssetViewportSettings CurrentAssetSettings = SystemEditorData->GetAssetViewportSettings();
838   Записывает в CurrentAssetSettings.ViewLocation значение GetViewLocation()
839   Записывает в CurrentAssetSettings.ViewRotation значение GetViewRotation()
840   Вызывает SystemEditorData->SetAssetViewportSettings(CurrentAssetSettings)
```

<a id="sym-394416"></a>

## FNiagaraSystemViewportClient::LoadPerAssetViewportSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 844 · function

```
void FNiagaraSystemViewportClient::LoadPerAssetViewportSettings()
```

AST · строки 844–851

```
846 Вызывает SetOrbitModeFromSettings()
848 Объявляет — const FNiagaraPerAssetViewportSettings& AssetViewportSettings = NiagaraViewportPtr.Pin()->GetSystemViewModel().Pin()->GetEditorData().GetAssetViewportSettings();
849 Вызывает SetViewLocation(AssetViewportSettings.ViewLocation)
850 Вызывает SetViewRotation(AssetViewportSettings.ViewRotation)
```

<a id="sym-394417"></a>

## SNiagaraSystemViewport::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 855 · function

```
void SNiagaraSystemViewport::Construct(const FArguments & InArgs,TSharedRef<FNiagaraSystemViewModel> InSystemViewModel)
```

AST · строки 855–902

```
857 Записывает в SystemViewModel значение InSystemViewModel
859 Объявляет — const UNiagaraEditorSettings* Settings = GetDefault<UNiagaraEditorSettings>();
861 Записывает в DrawFlags значение 0
862 Обновляет DrawFlags операцией |= с Settings->IsShowParticleCountsInViewport() ? EDrawElements::ParticleCounts : 0
863 Обновляет DrawFlags операцией |= с Settings->IsShowInstructionsCount() ? EDrawElements::InstructionCounts : 0
864 Обновляет DrawFlags операцией |= с Settings->IsShowEmitterExecutionOrder() ? EDrawElements::EmitterExecutionOrder : 0
865 Обновляет DrawFlags операцией |= с Settings->IsShowGpuTickInformation() ? EDrawElements::GpuTickInformation : 0
866 Обновляет DrawFlags операцией |= с Settings->IsShowMemoryInfo() ? EDrawElements::MemoryInfo : 0
867 Обновляет DrawFlags операцией |= с Settings->IsShowStatelessInfo() ? EDrawElements::StatelessInfo : 0
869 Записывает в bShowBackground значение false
870 Записывает в PreviewComponent значение nullptr
871 Записывает в AdvancedPreviewScene значение MakeShareable(new FAdvancedPreviewScene(FPreviewScene::ConstructionValues()))
872 Вызывает AdvancedPreviewScene->SetFloorVisibility(false)
874 Объявляет — float Pitch = -40.0;
875 Объявляет — float Yaw = 128.0;
876 Объявляет — float Roll = 0.0;
877 Вызывает AdvancedPreviewScene->SetLightDirection(FRotator(Pitch, Yaw, Roll))
879 Записывает в OnThumbnailCapturedDelegate значение InArgs._OnThumbnailCaptured
880 Записывает в Sequencer значение InArgs._Sequencer
881 Записывает в AssetEditorToolkit значение InArgs._AssetEditorToolkit
883 Вызывает SEditorViewport::Construct( SEditorViewport::FArguments() )
885 Вызывает Client->EngineShowFlags.SetGrid(Settings->IsShowGridInViewport())
888 Если (UEditorEngine* EditorEngine = Cast<UEditorEngine>(GEngine))
890   Записывает в OnPreviewFeatureLevelChangedHandle значение EditorEngine->OnPreviewShaderPlatformChanged().AddLambda( [WeakWorld=TWeakObjectPtr<UWorld>(Client->GetWorld())](EShaderPlatform NewShaderPlatform) { if (UWorld* World = WeakWorld.Get()) { World->ShaderPlatformChanged(NewShaderPlatform); } } )
901 Вызывает UE::AdvancedPreviewScene::BindDefaultOnSettingsChangedHandler(AdvancedPreviewScene, Client)
```

<a id="sym-394418"></a>

## SNiagaraSystemViewport::Construct::__anon924b5cba0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 892 · function

```
SNiagaraSystemViewport::Construct::__anon924b5cba0202(EShaderPlatform NewShaderPlatform)
```

Лямбда AST · строки 892–897

```
891 Захват лямбды — [WeakWorld=TWeakObjectPtr<UWorld>(Client->GetWorld())]
893 Если (UWorld* World = WeakWorld.Get())
895   Вызывает World->ShaderPlatformChanged(NewShaderPlatform)
```

<a id="sym-394419"></a>

## SNiagaraSystemViewport::~SNiagaraSystemViewport

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 904 · function

```
SNiagaraSystemViewport::~SNiagaraSystemViewport()
```

AST · строки 904–913

```
906 Если (OnPreviewFeatureLevelChangedHandle.IsValid())
908   Если (UEditorEngine* EditorEngine = Cast<UEditorEngine>(GEngine))
910     Вызывает EditorEngine->OnPreviewShaderPlatformChanged().Remove(OnPreviewFeatureLevelChangedHandle)
```

<a id="sym-394420"></a>

## SNiagaraSystemViewport::CreateThumbnail

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 915 · function

```
void SNiagaraSystemViewport::CreateThumbnail(UObject * InScreenShotOwner,TOptional<FGuid> InEmitterToCaptureThumbnailFor)
```

AST · строки 915–935

```
917 Если (SystemViewportClient.IsValid() && PreviewComponent != nullptr)
919   Вызывает PreviewComponent->MarkRenderStateDirty()
922   Если (InEmitterToCaptureThumbnailFor.IsSet() && SystemViewModel.IsValid() && SystemViewModel.Pin()->GetEditMode() == ENiagaraSystemViewModelEditMode::SystemAsset)
924     Если (TSharedPtr<FNiagaraEmitterHandleViewModel> EditableEmitterHandleViewModel = SystemViewModel.Pin()->GetEmitterHandleViewModelById(InEmitterToCaptureThumbnailFor.GetValue()))
926       Вызывает SystemViewModel.Pin()->CacheIsolatedEmitterState()
927       Вызывает EditableEmitterHandleViewModel->SetIsIsolated(true)
931   Записывает в EmitterToCaptureThumbnailFor значение InEmitterToCaptureThumbnailFor
932   Записывает в SystemViewportClient->bCaptureScreenShot значение true
933   Записывает в SystemViewportClient->ScreenShotOwner значение InScreenShotOwner
```

<a id="sym-394421"></a>

## SNiagaraSystemViewport::AddReferencedObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 938 · function

```
void SNiagaraSystemViewport::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 938–944

```
940 Если (PreviewComponent != nullptr)
942   Вызывает Collector.AddReferencedObject(PreviewComponent)
```

<a id="sym-394422"></a>

## SNiagaraSystemViewport::GetDrawElement

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 947 · function

```
bool SNiagaraSystemViewport::GetDrawElement(EDrawElements Element) const
```

AST · строки 947–950

```
949 Возвращает (DrawFlags & Element) != 0
```

<a id="sym-394423"></a>

## SNiagaraSystemViewport::ToggleDrawElement

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 952 · function

```
void SNiagaraSystemViewport::ToggleDrawElement(EDrawElements Element)
```

AST · строки 952–955

```
954 Записывает в DrawFlags значение DrawFlags ^ Element
```

<a id="sym-394424"></a>

## SNiagaraSystemViewport::IsToggleOrbitChecked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 957 · function

```
bool SNiagaraSystemViewport::IsToggleOrbitChecked() const
```

AST · строки 957–960

```
959 Возвращает SystemViewportClient->bUsingOrbitCamera
```

<a id="sym-394425"></a>

## SNiagaraSystemViewport::ToggleOrbit

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 962 · function

```
void SNiagaraSystemViewport::ToggleOrbit()
```

AST · строки 962–975

```
964 Объявляет — bool bNewOrbitSetting = !SystemViewportClient->bUsingOrbitCamera;
965 Вызывает SystemViewportClient->ToggleOrbitCamera(bNewOrbitSetting)
967 Если (PreviewComponent && PreviewComponent->GetAsset())
969   Объявляет — UNiagaraSystemEditorData* EditorData = Cast<UNiagaraSystemEditorData>(PreviewComponent->GetAsset()->GetEditorData());
970   Если (EditorData)
972     Вызывает EditorData->SetUseOrbitMode(bNewOrbitSetting)
```

<a id="sym-394426"></a>

## SNiagaraSystemViewport::ToggleMotion

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 977 · function

```
void SNiagaraSystemViewport::ToggleMotion()
```

AST · строки 977–984

```
979 Записывает в bMotionEnabled значение !bMotionEnabled
980 Если (PreviewComponent && bMotionEnabled == false)
982   Вызывает PreviewComponent->SetComponentToWorld(FTransform::Identity)
```

<a id="sym-394427"></a>

## SNiagaraSystemViewport::IsMotionEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 986 · function

```
bool SNiagaraSystemViewport::IsMotionEnabled() const
```

AST · строки 986–989

```
988 Возвращает bMotionEnabled
```

<a id="sym-394428"></a>

## SNiagaraSystemViewport::IsFloorEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 991 · function

```
bool SNiagaraSystemViewport::IsFloorEnabled() const
```

AST · строки 991–994

```
993 Возвращает AdvancedPreviewScene ? AdvancedPreviewScene->IsFloorEnabled() : false
```

<a id="sym-394429"></a>

## SNiagaraSystemViewport::ToggleFloorEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 996 · function

```
void SNiagaraSystemViewport::ToggleFloorEnabled()
```

AST · строки 996–1002

```
998 Если ( AdvancedPreviewScene )
1000   Вызывает AdvancedPreviewScene->SetFloorVisibility(!AdvancedPreviewScene->IsFloorEnabled())
```

<a id="sym-394430"></a>

## SNiagaraSystemViewport::GetFloorOffset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1004 · function

```
float SNiagaraSystemViewport::GetFloorOffset() const
```

AST · строки 1004–1007

```
1006 Возвращает AdvancedPreviewScene ? AdvancedPreviewScene->GetFloorOffset() : 0.0f
```

<a id="sym-394431"></a>

## SNiagaraSystemViewport::SetFloorOffset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1009 · function

```
void SNiagaraSystemViewport::SetFloorOffset(float Offset)
```

AST · строки 1009–1016

```
1011 Если (AdvancedPreviewScene)
1013   Вызывает AdvancedPreviewScene->SetFloorOffset(Offset)
1014   Вызывает RefreshViewport()
```

<a id="sym-394432"></a>

## SNiagaraSystemViewport::IsManualFocusDistanceEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1018 · function

```
bool SNiagaraSystemViewport::IsManualFocusDistanceEnabled() const
```

AST · строки 1018–1022

```
1020 Объявляет — UNiagaraSystemEditorData* SystemEditorData = SystemViewportClient->GetSystemEditorData();
1021 Возвращает SystemEditorData ? SystemEditorData->GetViewportManualFocusDistanceEnabled() : false
```

<a id="sym-394433"></a>

## SNiagaraSystemViewport::ToggleManualFocusDistance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1024 · function

```
void SNiagaraSystemViewport::ToggleManualFocusDistance()
```

AST · строки 1024–1030

```
1026 Если ( UNiagaraSystemEditorData* SystemEditorData = SystemViewportClient->GetSystemEditorData() )
1028   Вызывает SystemEditorData->SetViewportManualFocusDistanceEnabled(!SystemEditorData->GetViewportManualFocusDistanceEnabled())
```

<a id="sym-394434"></a>

## SNiagaraSystemViewport::SetManualFocusDistance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1032 · function

```
void SNiagaraSystemViewport::SetManualFocusDistance(float Distance)
```

AST · строки 1032–1038

```
1034 Если (UNiagaraSystemEditorData* SystemEditorData = SystemViewportClient->GetSystemEditorData())
1036   Вызывает SystemEditorData->SetViewportManualFocusDistance(Distance)
```

<a id="sym-394435"></a>

## SNiagaraSystemViewport::GetManualFocusDistance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1040 · function

```
float SNiagaraSystemViewport::GetManualFocusDistance() const
```

AST · строки 1040–1044

```
1042 Объявляет — UNiagaraSystemEditorData* SystemEditorData = SystemViewportClient->GetSystemEditorData();
1043 Возвращает SystemEditorData ? SystemEditorData->GetViewportManualFocusDistance() : 0.0f
```

<a id="sym-394436"></a>

## SNiagaraSystemViewport::RefreshViewport

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1046 · function

```
void SNiagaraSystemViewport::RefreshViewport()
```

AST · строки 1046–1051

```
1049 Вызывает PreviewComponent->MarkRenderStateDirty()
1050 Вызывает SceneViewport->InvalidateDisplay()
```

<a id="sym-394437"></a>

## SNiagaraSystemViewport::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1053 · function

```
void SNiagaraSystemViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 1053–1079

```
1055 Вызывает SEditorViewport::Tick( AllottedGeometry, InCurrentTime, InDeltaTime )
1058 Если (bIsViewTransitioning && !SystemViewportClient->GetViewTransform().IsPlaying())
1060   Если (bShouldActivateOrbitAfterTransitioning)
1062     Вызывает SystemViewportClient->ToggleOrbitCamera(true)
1065   Записывает в bShouldActivateOrbitAfterTransitioning значение false
1066   Записывает в bIsViewTransitioning значение false
1069 Если (PreviewComponent && bMotionEnabled)
1071   Объявляет — const float MotionTime = PreviewComponent->GetDesiredAge();
1073   Объявляет — FVector Location;
1074   Записывает в Location.X значение MotionRadius * FMath::Sin(FMath::DegreesToRadians(MotionRate) * MotionTime)
1075   Записывает в Location.Y значение 0.0f
1076   Записывает в Location.Z значение MotionRadius * FMath::Cos(FMath::DegreesToRadians(MotionRate) * MotionTime)
1077   Вызывает PreviewComponent->SetComponentToWorld(FTransform(Location))
```

<a id="sym-394438"></a>

## SNiagaraSystemViewport::SetPreviewComponent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1081 · function

```
void SNiagaraSystemViewport::SetPreviewComponent(UNiagaraComponent * NiagaraComponent)
```

AST · строки 1081–1099

```
1083 Если (PreviewComponent != nullptr)
1085   Вызывает AdvancedPreviewScene->RemoveComponent(PreviewComponent)
1086   Вызывает PreviewComponent->SetGpuComputeDebug(false)
1088 Записывает в PreviewComponent значение NiagaraComponent
1090 Если (PreviewComponent != nullptr)
1092   Вызывает PreviewComponent->SetGpuComputeDebug(true)
1093   Вызывает AdvancedPreviewScene->AddComponent(PreviewComponent, PreviewComponent->GetRelativeTransform())
1095   Вызывает SystemViewportClient->SetUpdateViewportFocus(true)
1098 Вызывает SystemViewportClient->SetOrbitModeFromSettings()
```

<a id="sym-394439"></a>

## SNiagaraSystemViewport::ToggleRealtime

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1102 · function

```
void SNiagaraSystemViewport::ToggleRealtime()
```

Передаёт управление SystemViewportClient->ToggleRealtime без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1102–1105

```
1104 Вызывает SystemViewportClient->ToggleRealtime()
```

<a id="sym-394440"></a>

## SNiagaraSystemViewport::OnAddedToTab

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1115 · function

```
void SNiagaraSystemViewport::OnAddedToTab(const TSharedRef<SDockTab> & OwnerTab)
```

Выполняет присваивание ParentTab из OwnerTab. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1115–1118

```
1117 Записывает в ParentTab значение OwnerTab
```

<a id="sym-394441"></a>

## SNiagaraSystemViewport::IsVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1120 · function

```
bool SNiagaraSystemViewport::IsVisible() const
```

AST · строки 1120–1123

```
1122 Возвращает ViewportWidget.IsValid() && (!ParentTab.IsValid() || ParentTab.Pin()->IsForeground()) && SEditorViewport::IsVisible()
```

<a id="sym-394442"></a>

## SNiagaraSystemViewport::OnScreenShotCaptured

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1125 · function

```
void SNiagaraSystemViewport::OnScreenShotCaptured(UTexture2D * ScreenShot)
```

AST · строки 1125–1129

```
1127 Вызывает OnThumbnailCapturedDelegate.ExecuteIfBound(ScreenShot, EmitterToCaptureThumbnailFor)
1128 Вызывает EmitterToCaptureThumbnailFor.Reset()
```

<a id="sym-394443"></a>

## SNiagaraSystemViewport::BindCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1131 · function

```
void SNiagaraSystemViewport::BindCommands()
```

AST · строки 1131–1251

```
1133 Вызывает SEditorViewport::BindCommands()
1137 Вызывает CommandList->UnmapAction(FEditorViewportCommands::Get().CycleTransformGizmos)
1139 Объявляет — const FNiagaraEditorCommands& Commands = FNiagaraEditorCommands::Get();
1143 Вызывает CommandList->MapAction( Commands.TogglePreviewGrid, FExecuteAction::CreateSP( this, &SNiagaraSystemViewport::TogglePreviewGrid ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SNiagaraSystemViewport::IsTogglePreviewGridChecked ) )
1150 Вызывает CommandList->MapAction( Commands.ToggleOriginAxis, FExecuteAction::CreateLambda([Viewport = this]() { Viewport->ToggleDrawElement(EDrawElements::OriginAxis); Viewport->RefreshViewport(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([Viewport = this]() -> bool { return Viewport->GetDrawElement(EDrawElements::OriginAxis); }) )
1161 Вызывает CommandList->MapAction( Commands.ToggleInstructionCounts, FExecuteAction::CreateLambda([Viewport=this]() { Viewport->ToggleDrawElement(EDrawElements::InstructionCounts); GetMutableDefault<UNiagaraEditorSettings>()->SetShowInstructionsCount(Viewport->GetDrawElement(EDrawElements::InstructionCounts)); Viewport->RefreshViewport(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([Viewport=this]() -> bool { return Viewport->GetDrawElement(EDrawElements::InstructionCounts); }) )
1173 Вызывает CommandList->MapAction( Commands.ToggleParticleCounts, FExecuteAction::CreateLambda([Viewport = this]() { Viewport->ToggleDrawElement(EDrawElements::ParticleCounts); GetMutableDefault<UNiagaraEditorSettings>()->SetShowParticleCountsInViewport(Viewport->GetDrawElement(EDrawElements::ParticleCounts)); Viewport->RefreshViewport(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([Viewport = this]() -> bool { return Viewport->GetDrawElement(EDrawElements::ParticleCounts); }) )
1185 Вызывает CommandList->MapAction( Commands.ToggleEmitterExecutionOrder, FExecuteAction::CreateLambda([Viewport = this]() { Viewport->ToggleDrawElement(EDrawElements::EmitterExecutionOrder); GetMutableDefault<UNiagaraEditorSettings>()->SetShowEmitterExecutionOrder(Viewport->GetDrawElement(EDrawElements::EmitterExecutionOrder)); Viewport->RefreshViewport(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([Viewport = this]() -> bool { return Viewport->GetDrawElement(EDrawElements::EmitterExecutionOrder); }) )
1197 Вызывает CommandList->MapAction( Commands.ToggleGpuTickInformation, FExecuteAction::CreateLambda([Viewport = this]() { Viewport->ToggleDrawElement(EDrawElements::GpuTickInformation); GetMutableDefault<UNiagaraEditorSettings>()->SetShowGpuTickInformation(Viewport->GetDrawElement(EDrawElements::GpuTickInformation)); Viewport->RefreshViewport(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([Viewport = this]() -> bool { return Viewport->GetDrawElement(EDrawElements::GpuTickInformation); }) )
1209 Вызывает CommandList->MapAction( Commands.ToggleMemoryInfo, FExecuteAction::CreateLambda([Viewport = this]() { Viewport->ToggleDrawElement(EDrawElements::MemoryInfo); GetMutableDefault<UNiagaraEditorSettings>()->SetShowMemoryInfo(Viewport->GetDrawElement(EDrawElements::MemoryInfo)); Viewport->RefreshViewport(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([Viewport = this]() -> bool { return Viewport->GetDrawElement(EDrawElements::MemoryInfo); }) )
1221 Вызывает CommandList->MapAction( Commands.ToggleStatelessInfo, FExecuteAction::CreateLambda([Viewport = this]() { Viewport->ToggleDrawElement(EDrawElements::StatelessInfo); GetMutableDefault<UNiagaraEditorSettings>()->SetShowStatelessInfo(Viewport->GetDrawElement(EDrawElements::StatelessInfo)); Viewport->RefreshViewport(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([Viewport = this]() -> bool { return Viewport->GetDrawElement(EDrawElements::StatelessInfo); }) )
1233 Вызывает CommandList->MapAction( Commands.TogglePreviewBackground, FExecuteAction::CreateSP( this, &SNiagaraSystemViewport::TogglePreviewBackground ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SNiagaraSystemViewport::IsTogglePreviewBackgroundChecked ) )
1240 Вызывает CommandList->MapAction( Commands.ToggleOrbit, FExecuteAction::CreateSP(this, &SNiagaraSystemViewport::ToggleOrbit), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SNiagaraSystemViewport::IsToggleOrbitChecked))
1246 Вызывает CommandList->MapAction( Commands.ToggleMotion, FExecuteAction::CreateSP(this, &SNiagaraSystemViewport::ToggleMotion), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SNiagaraSystemViewport::IsMotionEnabled))
```

<a id="sym-394444"></a>

## SNiagaraSystemViewport::BindCommands::__anon924b5cba0302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1153 · function

```
SNiagaraSystemViewport::BindCommands::__anon924b5cba0302()
```

Лямбда AST · строки 1153–1156

```
1152 Захват лямбды — [Viewport = this]
1154 Вызывает Viewport->ToggleDrawElement(EDrawElements::OriginAxis)
1155 Вызывает Viewport->RefreshViewport()
```

<a id="sym-394445"></a>

## SNiagaraSystemViewport::BindCommands::__anon924b5cba0402

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1158 · function

```
bool SNiagaraSystemViewport::BindCommands::__anon924b5cba0402()
```

Лямбда AST · строки 1158–1158

```
1158 Захват лямбды — [Viewport = this]
1158 Возвращает Viewport->GetDrawElement(EDrawElements::OriginAxis)
```

<a id="sym-394446"></a>

## SNiagaraSystemViewport::BindCommands::__anon924b5cba0502

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1164 · function

```
SNiagaraSystemViewport::BindCommands::__anon924b5cba0502()
```

Лямбда AST · строки 1164–1168

```
1163 Захват лямбды — [Viewport=this]
1165 Вызывает Viewport->ToggleDrawElement(EDrawElements::InstructionCounts)
1166 Вызывает GetMutableDefault<UNiagaraEditorSettings>()->SetShowInstructionsCount(Viewport->GetDrawElement(EDrawElements::InstructionCounts))
1167 Вызывает Viewport->RefreshViewport()
```

<a id="sym-394447"></a>

## SNiagaraSystemViewport::BindCommands::__anon924b5cba0602

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1170 · function

```
bool SNiagaraSystemViewport::BindCommands::__anon924b5cba0602()
```

Лямбда AST · строки 1170–1170

```
1170 Захват лямбды — [Viewport=this]
1170 Возвращает Viewport->GetDrawElement(EDrawElements::InstructionCounts)
```

<a id="sym-394448"></a>

## SNiagaraSystemViewport::BindCommands::__anon924b5cba0702

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1176 · function

```
SNiagaraSystemViewport::BindCommands::__anon924b5cba0702()
```

Лямбда AST · строки 1176–1180

```
1175 Захват лямбды — [Viewport = this]
1177 Вызывает Viewport->ToggleDrawElement(EDrawElements::ParticleCounts)
1178 Вызывает GetMutableDefault<UNiagaraEditorSettings>()->SetShowParticleCountsInViewport(Viewport->GetDrawElement(EDrawElements::ParticleCounts))
1179 Вызывает Viewport->RefreshViewport()
```

<a id="sym-394449"></a>

## SNiagaraSystemViewport::BindCommands::__anon924b5cba0802

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1182 · function

```
bool SNiagaraSystemViewport::BindCommands::__anon924b5cba0802()
```

Лямбда AST · строки 1182–1182

```
1182 Захват лямбды — [Viewport = this]
1182 Возвращает Viewport->GetDrawElement(EDrawElements::ParticleCounts)
```

<a id="sym-394450"></a>

## SNiagaraSystemViewport::BindCommands::__anon924b5cba0902

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1188 · function

```
SNiagaraSystemViewport::BindCommands::__anon924b5cba0902()
```

Лямбда AST · строки 1188–1192

```
1187 Захват лямбды — [Viewport = this]
1189 Вызывает Viewport->ToggleDrawElement(EDrawElements::EmitterExecutionOrder)
1190 Вызывает GetMutableDefault<UNiagaraEditorSettings>()->SetShowEmitterExecutionOrder(Viewport->GetDrawElement(EDrawElements::EmitterExecutionOrder))
1191 Вызывает Viewport->RefreshViewport()
```

<a id="sym-394451"></a>

## SNiagaraSystemViewport::BindCommands::__anon924b5cba0a02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1194 · function

```
bool SNiagaraSystemViewport::BindCommands::__anon924b5cba0a02()
```

Лямбда AST · строки 1194–1194

```
1194 Захват лямбды — [Viewport = this]
1194 Возвращает Viewport->GetDrawElement(EDrawElements::EmitterExecutionOrder)
```

<a id="sym-394452"></a>

## SNiagaraSystemViewport::BindCommands::__anon924b5cba0b02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1200 · function

```
SNiagaraSystemViewport::BindCommands::__anon924b5cba0b02()
```

Лямбда AST · строки 1200–1204

```
1199 Захват лямбды — [Viewport = this]
1201 Вызывает Viewport->ToggleDrawElement(EDrawElements::GpuTickInformation)
1202 Вызывает GetMutableDefault<UNiagaraEditorSettings>()->SetShowGpuTickInformation(Viewport->GetDrawElement(EDrawElements::GpuTickInformation))
1203 Вызывает Viewport->RefreshViewport()
```

<a id="sym-394453"></a>

## SNiagaraSystemViewport::BindCommands::__anon924b5cba0c02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1206 · function

```
bool SNiagaraSystemViewport::BindCommands::__anon924b5cba0c02()
```

Лямбда AST · строки 1206–1206

```
1206 Захват лямбды — [Viewport = this]
1206 Возвращает Viewport->GetDrawElement(EDrawElements::GpuTickInformation)
```

<a id="sym-394454"></a>

## SNiagaraSystemViewport::BindCommands::__anon924b5cba0d02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1212 · function

```
SNiagaraSystemViewport::BindCommands::__anon924b5cba0d02()
```

Лямбда AST · строки 1212–1216

```
1211 Захват лямбды — [Viewport = this]
1213 Вызывает Viewport->ToggleDrawElement(EDrawElements::MemoryInfo)
1214 Вызывает GetMutableDefault<UNiagaraEditorSettings>()->SetShowMemoryInfo(Viewport->GetDrawElement(EDrawElements::MemoryInfo))
1215 Вызывает Viewport->RefreshViewport()
```

<a id="sym-394455"></a>

## SNiagaraSystemViewport::BindCommands::__anon924b5cba0e02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1218 · function

```
bool SNiagaraSystemViewport::BindCommands::__anon924b5cba0e02()
```

Лямбда AST · строки 1218–1218

```
1218 Захват лямбды — [Viewport = this]
1218 Возвращает Viewport->GetDrawElement(EDrawElements::MemoryInfo)
```

<a id="sym-394456"></a>

## SNiagaraSystemViewport::BindCommands::__anon924b5cba0f02

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1224 · function

```
SNiagaraSystemViewport::BindCommands::__anon924b5cba0f02()
```

Лямбда AST · строки 1224–1228

```
1223 Захват лямбды — [Viewport = this]
1225 Вызывает Viewport->ToggleDrawElement(EDrawElements::StatelessInfo)
1226 Вызывает GetMutableDefault<UNiagaraEditorSettings>()->SetShowStatelessInfo(Viewport->GetDrawElement(EDrawElements::StatelessInfo))
1227 Вызывает Viewport->RefreshViewport()
```

<a id="sym-394457"></a>

## SNiagaraSystemViewport::BindCommands::__anon924b5cba1002

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1230 · function

```
bool SNiagaraSystemViewport::BindCommands::__anon924b5cba1002()
```

Лямбда AST · строки 1230–1230

```
1230 Захват лямбды — [Viewport = this]
1230 Возвращает Viewport->GetDrawElement(EDrawElements::StatelessInfo)
```

<a id="sym-394458"></a>

## SNiagaraSystemViewport::OnFocusViewportToSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1253 · function

```
void SNiagaraSystemViewport::OnFocusViewportToSelection()
```

AST · строки 1253–1266

```
1255 Если ( PreviewComponent )
1258   Объявляет — const bool bIsOrbit = SystemViewportClient->ShouldOrbitCamera();
1260   Вызывает SystemViewportClient->FocusViewport(PreviewComponent->Bounds.GetBox(), false)
1263   Записывает в bIsViewTransitioning значение true
1264   Записывает в bShouldActivateOrbitAfterTransitioning значение bIsOrbit
```

<a id="sym-394459"></a>

## SNiagaraSystemViewport::TogglePreviewGrid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1268 · function

```
void SNiagaraSystemViewport::TogglePreviewGrid()
```

AST · строки 1268–1273

```
1270 Вызывает SystemViewportClient->SetShowGrid()
1271 Вызывает GetMutableDefault<UNiagaraEditorSettings>()->SetShowGridInViewport(SystemViewportClient->EngineShowFlags.Grid)
1272 Вызывает RefreshViewport()
```

<a id="sym-394460"></a>

## SNiagaraSystemViewport::IsTogglePreviewGridChecked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1275 · function

```
bool SNiagaraSystemViewport::IsTogglePreviewGridChecked() const
```

Возвращает результат SystemViewportClient->IsSetShowGridChecked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1275–1278

```
1277 Возвращает SystemViewportClient->IsSetShowGridChecked()
```

<a id="sym-394461"></a>

## SNiagaraSystemViewport::TogglePreviewBackground

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1280 · function

```
void SNiagaraSystemViewport::TogglePreviewBackground()
```

AST · строки 1280–1285

```
1282 Записывает в bShowBackground значение !bShowBackground
1284 Вызывает RefreshViewport()
```

<a id="sym-394462"></a>

## SNiagaraSystemViewport::IsTogglePreviewBackgroundChecked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1287 · function

```
bool SNiagaraSystemViewport::IsTogglePreviewBackgroundChecked() const
```

AST · строки 1287–1290

```
1289 Возвращает bShowBackground
```

<a id="sym-394463"></a>

## SNiagaraSystemViewport::MakeEditorViewportClient

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1292 · function

```
TSharedRef<FEditorViewportClient> SNiagaraSystemViewport::MakeEditorViewportClient()
```

AST · строки 1292–1308

```
1294 Записывает в SystemViewportClient значение MakeShareable( new FNiagaraSystemViewportClient(*AdvancedPreviewScene.Get(), SharedThis(this), FNiagaraSystemViewportClient::FOnScreenShotCaptured::CreateSP(this, &SNiagaraSystemViewport::OnScreenShotCaptured) ) )
1297 Вызывает SystemViewportClient->InitDelegates()
1300 Вызывает SystemViewportClient->SetAllowCinematicControl(true)
1303 Вызывает SystemViewportClient->SetViewLocationForOrbiting( FVector::ZeroVector )
1304 Вызывает SystemViewportClient->VisibilityDelegate.BindSP( this, &SNiagaraSystemViewport::IsVisible )
1305 Записывает в SystemViewportClient->bSetListenerPosition значение false
1307 Возвращает SystemViewportClient.ToSharedRef()
```

<a id="sym-394464"></a>

## SNiagaraSystemViewport::BuildViewportToolbar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1310 · function

```
TSharedPtr<SWidget> SNiagaraSystemViewport::BuildViewportToolbar()
```

AST с фрагментами · строки 1310–1412

```
1313 Объявляет — const FName ViewportToolbarName = "NiagaraSystemEditor.ViewportToolbar";
1315 Если (!UToolMenus::Get()->IsMenuRegistered(ViewportToolbarName))
1317   Объявляет — UToolMenu* const ViewportToolbarMenu = UToolMenus::Get()->RegisterMenu( ViewportToolbarName, NAME_None /* parent */, EMultiBoxType::SlimHorizontalToolBar );
1321   Записывает в ViewportToolbarMenu->StyleName значение "ViewportToolbar"
1325   Объявляет — FToolMenuSection& LeftSection = ViewportToolbarMenu->AddSection("Left");
1330   Объявляет — FToolMenuSection& RightSection = ViewportToolbarMenu->AddSection("Right");
1331   Записывает в RightSection.Alignment значение EToolMenuSectionAlign::Last
1335   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateCameraSubmenu(UE::UnrealEd::FViewportCameraMenuOptions().ShowLensControls()))
1336   Объявляет — const FName SubmenuName = UToolMenus::JoinMenuPaths(ViewportToolbarName, "Camera");
1337   Вызывает UE::NiagaraSystemEditor::Private::ExtendCameraSubmenu(SubmenuName)
1344   Объявляет — const FName ParentSubmenuName = "UnrealEd.ViewportToolbar.View";
1346   Если (!UToolMenus::Get()->IsMenuRegistered(ParentSubmenuName))
1348     Вызывает UToolMenus::Get()->RegisterMenu(ParentSubmenuName)
1352   Вызывает UToolMenus::Get()->RegisterMenu("NiagaraSystemEditor.ViewportToolbar.ViewModes", ParentSubmenuName)
1355   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateViewModesSubmenu())
1358   Вызывает RightSection.AddEntry(UE::NiagaraSystemEditor::CreateShowSubmenu())
1359   Вызывает RightSection.AddEntry(UE::UnrealEd::CreatePerformanceAndScalabilitySubmenu())
1363   Объявляет — const FName AssetViewerProfileMenuName = "NiagaraSystemEditor.ViewportToolbar.AssetViewerProfile";
1364   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateAssetViewerProfileSubmenu())
1365   Вызывает UE::AdvancedPreviewScene::Menus::ExtendAdvancedPreviewSceneSettings(AssetViewerProfileMenuName)
1366   Вызывает UE::NiagaraSystemEditor::ExtendPreviewSceneSettingsSubmenu(AssetViewerProfileMenuName)
1367   Вызывает UE::UnrealEd::ExtendPreviewSceneSettingsWithTabEntry(AssetViewerProfileMenuName)
1372 Объявляет — FToolMenuContext ViewportToolbarContext;
1374 Вызывает ViewportToolbarContext.AppendCommandList(AdvancedPreviewScene->GetCommandList())
1375 Вызывает ViewportToolbarContext.AppendCommandList(GetCommandList())
1379 Объявляет — UUnrealEdViewportToolbarContext* const ContextObject = NewObject<UUnrealEdViewportToolbarContext>();
1380 Записывает в ContextObject->Viewport значение SharedThis(this)
1381 Записывает в ContextObject->AssetEditorToolkit значение AssetEditorToolkit
1382 Записывает в ContextObject->PreviewSettingsTabId значение FNiagaraSystemToolkitModeBase::PreviewSettingsTabId
1385 Записывает в ContextObject->IsViewModeSupported значение UE::UnrealEd::IsViewModeSupportedDelegate::CreateLambda( [](EViewModeIndex ViewModeIndex) -> bool { // This code is taken from SViewportToolBar::IsViewModeSupported // SSCSEditorViewportToolBar does not override it, so we just take it as-is // TODO: maybe create a private function for it, or move IsViewModeSupported to SEditorViewport switch (ViewModeIndex) { case VMI_PrimitiveDistanceAccuracy: case VMI_MaterialTextureScaleAccuracy: case VMI_RequiredTextureResolution: PRAGMA_DISABLE_DEPRECATION_WARNINGS case VMI_Lit_Wireframe: PRAGMA_ENABLE_DEPRECATION_WARNINGS return false; default: return true; } } )
1407 Вызывает ViewportToolbarContext.AddObject(ContextObject)
1411 Возвращает UToolMenus::Get()->GenerateWidget(ViewportToolbarName, ViewportToolbarContext)
```

<a id="sym-394465"></a>

## SNiagaraSystemViewport::BuildViewportToolbar::__anon924b5cba1102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1387 · function

```
bool SNiagaraSystemViewport::BuildViewportToolbar::__anon924b5cba1102(EViewModeIndex ViewModeIndex)
```

Лямбда AST с фрагментами · строки 1387–1404

```
1386 Захват лямбды — []
1392 Выбор ветви — switch (ViewModeIndex)
1394   Ветка VMI_PrimitiveDistanceAccuracy
1395   Ветка VMI_MaterialTextureScaleAccuracy
1396   Ветка VMI_RequiredTextureResolution
1397     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS case VMI_Lit_Wireframe: PRAGMA_ENABLE_DEPRECATION_WARNINGS return false;
1401   Ветка default
1402     Возвращает true
```

<a id="sym-394466"></a>

## SNiagaraSystemViewport::CreatePreviewProfileController

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1414 · function

```
TSharedPtr<IPreviewProfileController> SNiagaraSystemViewport::CreatePreviewProfileController()
```

AST · строки 1414–1417

```
1416 Возвращает MakeShared<FPreviewProfileController>()
```

<a id="sym-394467"></a>

## SNiagaraSystemViewport::OnGetViewportContentVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1419 · function

```
EVisibility SNiagaraSystemViewport::OnGetViewportContentVisibility() const
```

AST · строки 1419–1427

```
1421 Объявляет — EVisibility BaseVisibility = SEditorViewport::OnGetViewportContentVisibility();
1422 Если (BaseVisibility != EVisibility::Visible)
1424   Возвращает BaseVisibility
1426 Возвращает IsVisible() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-394468"></a>

## SNiagaraSystemViewport::GetViewportCompileStatusText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1429 · function

```
FText SNiagaraSystemViewport::GetViewportCompileStatusText() const
```

AST · строки 1429–1451

```
1431 Если (PreviewComponent && PreviewComponent->GetAsset())
1433   Если (PreviewComponent->GetAsset()->HasOutstandingCompilationRequests())
1435     Возвращает LOCTEXT("Compiling", "Compiling...")
1437   Объявляет — bool bCompilationFailed = false;
1438   Вызывает PreviewComponent->GetAsset()->ForEachScript([&bCompilationFailed](UNiagaraScript* Script) { if (Script && Script->GetLastCompileStatus() == ENiagaraScriptCompileStatus::NCS_Error) { bCompilationFailed = true; } })
1445   Если (bCompilationFailed)
1447     Возвращает LOCTEXT("CompilingFailed", "Compilation Failed!")
1450 Возвращает FText()
```

<a id="sym-394469"></a>

## SNiagaraSystemViewport::GetViewportCompileStatusText::__anon924b5cba1202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1439 · function

```
SNiagaraSystemViewport::GetViewportCompileStatusText::__anon924b5cba1202(UNiagaraScript* Script)
```

Лямбда AST · строки 1439–1444

```
1438 Захват лямбды — [&bCompilationFailed]
1440 Если (Script && Script->GetLastCompileStatus() == ENiagaraScriptCompileStatus::NCS_Error)
1442   Записывает в bCompilationFailed значение true
```

<a id="sym-394470"></a>

## SNiagaraSystemViewport::PopulateViewportOverlays

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1453 · function

```
void SNiagaraSystemViewport::PopulateViewportOverlays(TSharedRef<class SOverlay> Overlay)
```

AST · строки 1453–1466

```
1455 Операция — Overlay->AddSlot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SAssignNew(CompileText, STextBlock) .Text_Raw(this, &SNiagaraSystemViewport::GetViewportCompileStatusText) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.Viewport.CompileOverlay") .ColorAndOpacity(FLinearColor::White) .ShadowOffset(FVector2D(1.5, 1.5)) .ShadowColorAndOpacity(FLinearColor(0, 0, 0, 0.9f)) ]
```

<a id="sym-394471"></a>

## SNiagaraSystemViewport::GetViewportWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1469 · function

```
TSharedRef<class SEditorViewport> SNiagaraSystemViewport::GetViewportWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1469–1472

```
1471 Возвращает SharedThis(this)
```

<a id="sym-394472"></a>

## SNiagaraSystemViewport::GetExtenders

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1474 · function

```
TSharedPtr<FExtender> SNiagaraSystemViewport::GetExtenders() const
```

AST · строки 1474–1478

```
1476 Объявляет — TSharedPtr<FExtender> Result(MakeShareable(new FExtender));
1477 Возвращает Result
```

<a id="sym-394473"></a>

## SNiagaraSystemViewport::OnFloatingButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1480 · function

```
void SNiagaraSystemViewport::OnFloatingButtonClicked()
```

AST · строки 1480–1482

```
1481 Пустое тело функции.
```

<a id="sym-394474"></a>

## FNiagaraBaselineViewportClient::FNiagaraBaselineViewportClient

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1491 · prototype

```
FNiagaraBaselineViewportClient::FNiagaraBaselineViewportClient(FAdvancedPreviewScene & InPreviewScene,const TSharedRef<SNiagaraBaselineViewport> & InNiagaraEditorViewport)
```

[Разбор связанной реализации](symbols-0395.md#sym-394483)

<a id="sym-394475"></a>

## FNiagaraBaselineViewportClient::GetBackgroundColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1494 · prototype

```
FLinearColor FNiagaraBaselineViewportClient::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394487)

Комментарий исходника

```
FEditorViewportClient interface
```

<a id="sym-394476"></a>

## FNiagaraBaselineViewportClient::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1495 · prototype

```
void FNiagaraBaselineViewportClient::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0395.md#sym-394484)

<a id="sym-394477"></a>

## FNiagaraBaselineViewportClient::Draw

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1496 · prototype

```
void FNiagaraBaselineViewportClient::Draw(FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0395.md#sym-394485)

<a id="sym-394478"></a>

## FNiagaraBaselineViewportClient::ShouldOrbitCamera

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1497 · prototype

```
bool FNiagaraBaselineViewportClient::ShouldOrbitCamera() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394486)

<a id="sym-394479"></a>

## FNiagaraBaselineViewportClient::CalcSceneView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1498 · prototype

```
FSceneView * FNiagaraBaselineViewportClient::CalcSceneView(FSceneViewFamily * ViewFamily,const int32 StereoViewIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0395.md#sym-394488)

<a id="sym-394480"></a>

## FNiagaraBaselineViewportClient::CanSetWidgetMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1499 · function

```
bool FNiagaraBaselineViewportClient::CanSetWidgetMode(UE::Widget::EWidgetMode NewMode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1499–1499

```
1499 Возвращает false
```

<a id="sym-394481"></a>

## FNiagaraBaselineViewportClient::CanCycleWidgetMode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1500 · function

```
bool FNiagaraBaselineViewportClient::CanCycleWidgetMode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1500–1500

```
1500 Возвращает false
```

<a id="sym-394482"></a>

## FNiagaraBaselineViewportClient::SetIsSimulateInEditorViewport

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1502 · prototype

```
void FNiagaraBaselineViewportClient::SetIsSimulateInEditorViewport(bool bInIsSimulateInEditorViewport)
```

[Разбор связанной реализации](symbols-0395.md#sym-394489)

<a id="sym-394483"></a>

## FNiagaraBaselineViewportClient::FNiagaraBaselineViewportClient

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1508 · function

```
FNiagaraBaselineViewportClient::FNiagaraBaselineViewportClient(FAdvancedPreviewScene & InPreviewScene,const TSharedRef<SNiagaraBaselineViewport> & InNiagaraEditorViewport)
```

AST · строки 1508–1541

```
1509 Инициализирует — : FEditorViewportClient(nullptr, &InPreviewScene, StaticCastSharedRef<SEditorViewport>(InNiagaraEditorViewport)) , AdvancedPreviewScene(&InPreviewScene)
1512 Записывает в NiagaraViewportPtr значение InNiagaraEditorViewport
1515 Записывает в DrawHelper.bDrawPivot значение false
1516 Записывает в DrawHelper.bDrawWorldBox значение false
1517 Записывает в DrawHelper.bDrawKillZ значение false
1518 Записывает в DrawHelper.bDrawGrid значение false
1519 Записывает в DrawHelper.GridColorAxis значение FColor(80,80,80)
1520 Записывает в DrawHelper.GridColorMajor значение FColor(72,72,72)
1521 Записывает в DrawHelper.GridColorMinor значение FColor(64,64,64)
1522 Записывает в DrawHelper.PerspectiveGridSize значение UE_OLD_HALF_WORLD_MAX1
1523 Вызывает ShowWidget(false)
1525 Вызывает SetViewMode(VMI_Lit)
1527 Вызывает EngineShowFlags.SetSnap(0)
1529 Вызывает OverrideNearClipPlane(1.0f)
1530 Записывает в bUsingOrbitCamera значение false
1540 Вызывает FNiagaraBaselineViewportClient::SetIsSimulateInEditorViewport(true)
```

<a id="sym-394484"></a>

## FNiagaraBaselineViewportClient::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1544 · function

```
void FNiagaraBaselineViewportClient::Tick(float DeltaSeconds)
```

AST · строки 1544–1569

```
1546 Вызывает FEditorViewportClient::Tick(DeltaSeconds)
1548 Если (UWorld* World = PreviewScene->GetWorld())
1550   Если (!World->GetBegunPlay())
1552     Цикл — for (TActorIterator<ANiagaraPerfBaselineActor> It(World); It; ++It)
1554       Если (ANiagaraPerfBaselineActor* BaselineActor = *It)
1556         Вызывает It->DispatchBeginPlay()
1559     Вызывает World->SetBegunPlay(true)
1562     Записывает в World->bWorldWasLoadedThisTick значение false
1563     Записывает в World->bTriggerPostLoadMap значение true
1567   Вызывает World->Tick(LEVELTICK_All, DeltaSeconds)
```

<a id="sym-394485"></a>

## FNiagaraBaselineViewportClient::Draw

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1571 · function

```
void FNiagaraBaselineViewportClient::Draw(FViewport * InViewport,FCanvas * Canvas)
```

Передаёт управление FEditorViewportClient::Draw с аргументами InViewport, Canvas. Сам вызов записан как отдельная инструкция.

AST · строки 1571–1574

```
1573 Вызывает FEditorViewportClient::Draw(InViewport, Canvas)
```

<a id="sym-394486"></a>

## FNiagaraBaselineViewportClient::ShouldOrbitCamera

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1576 · function

```
bool FNiagaraBaselineViewportClient::ShouldOrbitCamera() const
```

AST · строки 1576–1579

```
1578 Возвращает bUsingOrbitCamera
```

<a id="sym-394487"></a>

## FNiagaraBaselineViewportClient::GetBackgroundColor

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1581 · function

```
FLinearColor FNiagaraBaselineViewportClient::GetBackgroundColor() const
```

AST · строки 1581–1590

```
1583 Если (AdvancedPreviewScene != nullptr)
1585   Возвращает AdvancedPreviewScene->GetBackgroundColor()
1588 Объявляет — FLinearColor BackgroundColor = FLinearColor::Black;
1589 Возвращает BackgroundColor
```

<a id="sym-394488"></a>

## FNiagaraBaselineViewportClient::CalcSceneView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1592 · function

```
FSceneView * FNiagaraBaselineViewportClient::CalcSceneView(FSceneViewFamily * ViewFamily,const int32 StereoViewIndex)
```

AST · строки 1592–1599

```
1594 Объявляет — FSceneView* SceneView = FEditorViewportClient::CalcSceneView(ViewFamily);
1595 Объявляет — FFinalPostProcessSettings::FCubemapEntry& CubemapEntry = *new(SceneView->FinalPostProcessSettings.ContributingCubemaps) FFinalPostProcessSettings::FCubemapEntry;
1596 Записывает в CubemapEntry.AmbientCubemap значение GUnrealEd->GetThumbnailManager()->AmbientCubemap
1597 Записывает в CubemapEntry.AmbientCubemapTintMulScaleValue значение FLinearColor::White
1598 Возвращает SceneView
```

<a id="sym-394489"></a>

## FNiagaraBaselineViewportClient::SetIsSimulateInEditorViewport

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1601 · function

```
void FNiagaraBaselineViewportClient::SetIsSimulateInEditorViewport(bool bInIsSimulateInEditorViewport)
```

Выполняет присваивание bIsSimulateInEditorViewport из bInIsSimulateInEditorViewport. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1601–1604

```
1603 Записывает в bIsSimulateInEditorViewport значение bInIsSimulateInEditorViewport
```

<a id="sym-394490"></a>

## SNiagaraBaselineViewport::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1608 · function

```
void SNiagaraBaselineViewport::Construct(const FArguments & InArgs)
```

AST · строки 1608–1615

```
1610 Записывает в AdvancedPreviewScene значение MakeShareable(new FAdvancedPreviewScene(FPreviewScene::ConstructionValues()))
1611 Вызывает AdvancedPreviewScene->SetFloorVisibility(false)
1612 Вызывает AdvancedPreviewScene->SetEnvironmentVisibility(true)
1614 Вызывает SEditorViewport::Construct( SEditorViewport::FArguments() )
```

<a id="sym-394491"></a>

## SNiagaraBaselineViewport::RefreshViewport

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1617 · function

```
void SNiagaraBaselineViewport::RefreshViewport()
```

Передаёт управление SceneViewport->InvalidateDisplay без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1617–1620

```
1619 Вызывает SceneViewport->InvalidateDisplay()
```

<a id="sym-394492"></a>

## SNiagaraBaselineViewport::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1622 · function

```
void SNiagaraBaselineViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 1622–1640

```
1624 Вызывает SEditorViewport::Tick( AllottedGeometry, InCurrentTime, InDeltaTime )
1626 Объявляет — int32 NumBaselines = 0;
1627 Цикл — for (auto It = TActorIterator<ANiagaraPerfBaselineActor>(AdvancedPreviewScene->GetWorld()); It; ++It)
1629   Если (ANiagaraPerfBaselineActor* Actor = *It)
1631     Операция — ++NumBaselines
1636 Если (NumBaselines == 0)
1638   Вызывает OwnerWindow->RequestDestroyWindow()
```

<a id="sym-394493"></a>

## SNiagaraBaselineViewport::IsVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1642 · function

```
bool SNiagaraBaselineViewport::IsVisible() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1642–1645

```
1644 Возвращает true
```

<a id="sym-394494"></a>

## SNiagaraBaselineViewport::BindCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1647 · function

```
void SNiagaraBaselineViewport::BindCommands()
```

AST · строки 1647–1654

```
1649 Вызывает SEditorViewport::BindCommands()
1653 Вызывает CommandList->UnmapAction(FEditorViewportCommands::Get().CycleTransformGizmos)
```

<a id="sym-394495"></a>

## SNiagaraBaselineViewport::OnFocusViewportToSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1656 · function

```
void SNiagaraBaselineViewport::OnFocusViewportToSelection()
```

AST · строки 1656–1659

```
1657 Пустое тело функции.
```

<a id="sym-394496"></a>

## SNiagaraBaselineViewport::MakeEditorViewportClient

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1661 · function

```
TSharedRef<FEditorViewportClient> SNiagaraBaselineViewport::MakeEditorViewportClient()
```

AST · строки 1661–1675

```
1663 Записывает в SystemViewportClient значение MakeShareable( new FNiagaraBaselineViewportClient(*AdvancedPreviewScene.Get(), SharedThis(this)) )
1665 Вызывает SystemViewportClient->SetViewLocation( FVector::ZeroVector )
1666 Вызывает SystemViewportClient->SetViewRotation( FRotator(0.0f, 0.0f, 0.0f) )
1667 Вызывает SystemViewportClient->SetViewLocationForOrbiting( FVector::ZeroVector, 750.0f )
1668 Записывает в SystemViewportClient->bSetListenerPosition значение false
1670 Вызывает SystemViewportClient->SetRealtime( true )
1671 Вызывает SystemViewportClient->SetGameView(false)
1672 Вызывает SystemViewportClient->VisibilityDelegate.BindSP( this, &SNiagaraBaselineViewport::IsVisible )
1674 Возвращает SystemViewportClient.ToSharedRef()
```

<a id="sym-394497"></a>

## SNiagaraBaselineViewport::OnGetViewportContentVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1677 · function

```
EVisibility SNiagaraBaselineViewport::OnGetViewportContentVisibility() const
```

AST · строки 1677–1685

```
1679 Объявляет — EVisibility BaseVisibility = SEditorViewport::OnGetViewportContentVisibility();
1680 Если (BaseVisibility != EVisibility::Visible)
1682   Возвращает BaseVisibility
1684 Возвращает IsVisible() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-394498"></a>

## SNiagaraBaselineViewport::Init

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1687 · function

```
void SNiagaraBaselineViewport::Init(TSharedPtr<SWindow> & InOwnerWindow)
```

Выполняет присваивание OwnerWindow из InOwnerWindow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1687–1690

```
1689 Записывает в OwnerWindow значение InOwnerWindow
```

<a id="sym-394499"></a>

## SNiagaraBaselineViewport::AddBaseline

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.cpp, строка 1692 · function

```
bool SNiagaraBaselineViewport::AddBaseline(UNiagaraEffectType * EffectType)
```

AST · строки 1692–1721

```
1694 Вызывает check(EffectType && EffectType->IsPerfBaselineValid() == false)
1696 Если (UNiagaraBaselineController* Controller = EffectType->GetPerfBaselineController())
1698   Если (UNiagaraSystem* System = Controller->GetSystem())
1700     Если (System->bFixedBounds == false)
1702       Вызывает UE_LOGF(LogNiagaraEditor, Warning, "Niagara System shouldn't be used as a perf baseline as it does not have fixed bounds. %ls", *System->GetName())
1706     Если (UWorld* BaselineWorld = AdvancedPreviewScene->GetWorld())
1708       Вызывает BaselineWorld->GetWorldSettings()->SetIsTemporarilyHiddenInEditor(false)
1709       Вызывает EffectType->SpawnBaselineActor(BaselineWorld)
1710       Возвращает true
1713   Иначе
1715     Вызывает UE_LOGF(LogNiagaraEditor, Warning, "Baseline Niagara System missing!. Effect Type: %ls", *EffectType->GetName())
1716     Возвращает false
1719 Возвращает false
```

<a id="sym-394500"></a>

## SNiagaraSystemViewport::DECLARE_DELEGATE_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 31 · prototype

```
SNiagaraSystemViewport::DECLARE_DELEGATE_TwoParams(FOnThumbnailCaptured,UTexture2D *,TOptional<FGuid>)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnThumbnailCaptured,UTexture2D *,TOptional<FGuid>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-394501"></a>

## SNiagaraSystemViewport::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 34 · function

```
SNiagaraSystemViewport::SLATE_BEGIN_ARGS(SNiagaraSystemViewport)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-394502"></a>

## SNiagaraSystemViewport::SLATE_EVENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 35 · prototype

```
SNiagaraSystemViewport::SLATE_EVENT(FOnThumbnailCaptured,OnThumbnailCaptured)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-394503"></a>

## SNiagaraSystemViewport::AddReferencedObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 44 · prototype

```
void SNiagaraSystemViewport::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0395.md#sym-394421)

<a id="sym-394504"></a>

## SNiagaraSystemViewport::GetReferencerName

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 45 · function

```
FString SNiagaraSystemViewport::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SNiagaraSystemViewport". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает TEXT("SNiagaraSystemViewport")
```

<a id="sym-394505"></a>

## SNiagaraSystemViewport::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 50 · prototype

```
void SNiagaraSystemViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0395.md#sym-394437)

<a id="sym-394506"></a>

## SNiagaraSystemViewport::RefreshViewport

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 52 · prototype

```
void SNiagaraSystemViewport::RefreshViewport()
```

[Разбор связанной реализации](symbols-0395.md#sym-394436)

<a id="sym-394507"></a>

## SNiagaraSystemViewport::SetPreviewComponent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 54 · prototype

```
void SNiagaraSystemViewport::SetPreviewComponent(UNiagaraComponent * NiagaraComponent)
```

[Разбор связанной реализации](symbols-0395.md#sym-394438)

<a id="sym-394508"></a>

## SNiagaraSystemViewport::ToggleRealtime

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 56 · prototype

```
void SNiagaraSystemViewport::ToggleRealtime()
```

[Разбор связанной реализации](symbols-0395.md#sym-394439)

<a id="sym-394509"></a>

## SNiagaraSystemViewport::GetPreviewScene

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 61 · function

```
TSharedRef<class FAdvancedPreviewScene> SNiagaraSystemViewport::GetPreviewScene() const
```

Возвращает результат AdvancedPreviewScene.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает AdvancedPreviewScene.ToSharedRef()
```

<a id="sym-394510"></a>

## SNiagaraSystemViewport::GetSystemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 62 · function

```
TWeakPtr<FNiagaraSystemViewModel> SNiagaraSystemViewport::GetSystemViewModel()
```

AST · строки 62–62

```
62 Возвращает SystemViewModel
```

<a id="sym-394511"></a>

## SNiagaraSystemViewport::OnAddedToTab

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 65 · prototype

```
void SNiagaraSystemViewport::OnAddedToTab(const TSharedRef<SDockTab> & OwnerTab)
```

[Разбор связанной реализации](symbols-0395.md#sym-394440)

Комментарий исходника

```
The material editor has been added to a tab
```

<a id="sym-394512"></a>

## SNiagaraSystemViewport::TogglePreviewGrid

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 68 · prototype

```
void SNiagaraSystemViewport::TogglePreviewGrid()
```

[Разбор связанной реализации](symbols-0395.md#sym-394459)

Комментарий исходника

```
Event handlers
```

<a id="sym-394513"></a>

## SNiagaraSystemViewport::IsTogglePreviewGridChecked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 69 · prototype

```
bool SNiagaraSystemViewport::IsTogglePreviewGridChecked() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394460)

<a id="sym-394514"></a>

## SNiagaraSystemViewport::TogglePreviewBackground

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 70 · prototype

```
void SNiagaraSystemViewport::TogglePreviewBackground()
```

[Разбор связанной реализации](symbols-0395.md#sym-394461)

<a id="sym-394515"></a>

## SNiagaraSystemViewport::IsTogglePreviewBackgroundChecked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 71 · prototype

```
bool SNiagaraSystemViewport::IsTogglePreviewBackgroundChecked() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394462)

<a id="sym-394516"></a>

## SNiagaraSystemViewport::GetPreviewComponent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 72 · function

```
class:UNiagaraComponent * SNiagaraSystemViewport::GetPreviewComponent()
```

AST · строки 72–72

```
72 Возвращает PreviewComponent
```

<a id="sym-394517"></a>

## SNiagaraSystemViewport::GetViewportWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 75 · prototype

```
TSharedRef<class SEditorViewport> SNiagaraSystemViewport::GetViewportWidget()
```

[Разбор связанной реализации](symbols-0395.md#sym-394471)

Комментарий исходника

```
ICommonEditorViewportToolbarInfoProvider interface
```

<a id="sym-394518"></a>

## SNiagaraSystemViewport::GetExtenders

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 76 · prototype

```
TSharedPtr<FExtender> SNiagaraSystemViewport::GetExtenders() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394472)

<a id="sym-394519"></a>

## SNiagaraSystemViewport::OnFloatingButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 77 · prototype

```
void SNiagaraSystemViewport::OnFloatingButtonClicked()
```

[Разбор связанной реализации](symbols-0395.md#sym-394473)

<a id="sym-394520"></a>

## SNiagaraSystemViewport::GetDrawElement

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 93 · prototype

```
bool SNiagaraSystemViewport::GetDrawElement(EDrawElements Element) const
```

[Разбор связанной реализации](symbols-0395.md#sym-394422)

<a id="sym-394521"></a>

## SNiagaraSystemViewport::ToggleDrawElement

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 94 · prototype

```
void SNiagaraSystemViewport::ToggleDrawElement(EDrawElements Element)
```

[Разбор связанной реализации](symbols-0395.md#sym-394423)

<a id="sym-394522"></a>

## SNiagaraSystemViewport::CreateThumbnail

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 96 · prototype

```
void SNiagaraSystemViewport::CreateThumbnail(UObject * InScreenShotOwner,TOptional<FGuid> EmitterToCaptureThumbnailFor)
```

[Разбор связанной реализации](symbols-0395.md#sym-394420)

Комментарий исходника

```
By specifying an emitter guid, we can record thumbnails for individual emitters within a system.
```

<a id="sym-394523"></a>

## SNiagaraSystemViewport::IsToggleOrbitChecked

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 98 · prototype

```
bool SNiagaraSystemViewport::IsToggleOrbitChecked() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394424)

<a id="sym-394524"></a>

## SNiagaraSystemViewport::ToggleOrbit

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 99 · prototype

```
void SNiagaraSystemViewport::ToggleOrbit()
```

[Разбор связанной реализации](symbols-0395.md#sym-394425)

<a id="sym-394525"></a>

## SNiagaraSystemViewport::IsMotionEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 101 · prototype

```
bool SNiagaraSystemViewport::IsMotionEnabled() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394427)

<a id="sym-394526"></a>

## SNiagaraSystemViewport::ToggleMotion

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 102 · prototype

```
void SNiagaraSystemViewport::ToggleMotion()
```

[Разбор связанной реализации](symbols-0395.md#sym-394426)

<a id="sym-394527"></a>

## SNiagaraSystemViewport::GetMotionRate

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 104 · function

```
float SNiagaraSystemViewport::GetMotionRate() const
```

AST · строки 104–104

```
104 Возвращает MotionRate
```

<a id="sym-394528"></a>

## SNiagaraSystemViewport::SetMotionRate

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 105 · function

```
void SNiagaraSystemViewport::SetMotionRate(float Rate)
```

Выполняет присваивание MotionRate из Rate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–105

```
105 Записывает в MotionRate значение Rate
```

<a id="sym-394529"></a>

## SNiagaraSystemViewport::GetMotionRadius

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 107 · function

```
float SNiagaraSystemViewport::GetMotionRadius() const
```

AST · строки 107–107

```
107 Возвращает MotionRadius
```

<a id="sym-394530"></a>

## SNiagaraSystemViewport::SetMotionRadius

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 108 · function

```
void SNiagaraSystemViewport::SetMotionRadius(float Radius)
```

Выполняет присваивание MotionRadius из Radius. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–108

```
108 Записывает в MotionRadius значение Radius
```

<a id="sym-394531"></a>

## SNiagaraSystemViewport::IsFloorEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 110 · prototype

```
bool SNiagaraSystemViewport::IsFloorEnabled() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394428)

<a id="sym-394532"></a>

## SNiagaraSystemViewport::ToggleFloorEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 111 · prototype

```
void SNiagaraSystemViewport::ToggleFloorEnabled()
```

[Разбор связанной реализации](symbols-0395.md#sym-394429)

<a id="sym-394533"></a>

## SNiagaraSystemViewport::GetFloorOffset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 112 · prototype

```
float SNiagaraSystemViewport::GetFloorOffset() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394430)

<a id="sym-394534"></a>

## SNiagaraSystemViewport::SetFloorOffset

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 113 · prototype

```
void SNiagaraSystemViewport::SetFloorOffset(float Offset)
```

[Разбор связанной реализации](symbols-0395.md#sym-394431)

<a id="sym-394535"></a>

## SNiagaraSystemViewport::IsManualFocusDistanceEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 115 · prototype

```
bool SNiagaraSystemViewport::IsManualFocusDistanceEnabled() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394432)

<a id="sym-394536"></a>

## SNiagaraSystemViewport::ToggleManualFocusDistance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 116 · prototype

```
void SNiagaraSystemViewport::ToggleManualFocusDistance()
```

[Разбор связанной реализации](symbols-0395.md#sym-394433)

<a id="sym-394537"></a>

## SNiagaraSystemViewport::SetManualFocusDistance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 117 · prototype

```
void SNiagaraSystemViewport::SetManualFocusDistance(float Distance)
```

[Разбор связанной реализации](symbols-0395.md#sym-394434)

<a id="sym-394538"></a>

## SNiagaraSystemViewport::GetManualFocusDistance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 118 · prototype

```
float SNiagaraSystemViewport::GetManualFocusDistance() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394435)

<a id="sym-394539"></a>

## SNiagaraSystemViewport::MakeEditorViewportClient

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 122 · prototype

```
TSharedRef<FEditorViewportClient> SNiagaraSystemViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0395.md#sym-394463)

Комментарий исходника

```
SEditorViewport interface
```

<a id="sym-394540"></a>

## SNiagaraSystemViewport::BuildViewportToolbar

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 123 · prototype

```
TSharedPtr<SWidget> SNiagaraSystemViewport::BuildViewportToolbar()
```

[Разбор связанной реализации](symbols-0395.md#sym-394464)

<a id="sym-394541"></a>

## SNiagaraSystemViewport::CreatePreviewProfileController

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 124 · prototype

```
TSharedPtr<IPreviewProfileController> SNiagaraSystemViewport::CreatePreviewProfileController()
```

[Разбор связанной реализации](symbols-0395.md#sym-394466)

<a id="sym-394542"></a>

## SNiagaraSystemViewport::OnGetViewportContentVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 125 · prototype

```
EVisibility SNiagaraSystemViewport::OnGetViewportContentVisibility() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394467)

<a id="sym-394543"></a>

## SNiagaraSystemViewport::BindCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 126 · prototype

```
void SNiagaraSystemViewport::BindCommands()
```

[Разбор связанной реализации](symbols-0395.md#sym-394443)

<a id="sym-394544"></a>

## SNiagaraSystemViewport::OnFocusViewportToSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 127 · prototype

```
void SNiagaraSystemViewport::OnFocusViewportToSelection()
```

[Разбор связанной реализации](symbols-0395.md#sym-394458)

<a id="sym-394545"></a>

## SNiagaraSystemViewport::PopulateViewportOverlays

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 128 · prototype

```
void SNiagaraSystemViewport::PopulateViewportOverlays(TSharedRef<class SOverlay> Overlay)
```

[Разбор связанной реализации](symbols-0395.md#sym-394470)

<a id="sym-394546"></a>

## SNiagaraSystemViewport::GetViewportCompileStatusText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 129 · prototype

```
FText SNiagaraSystemViewport::GetViewportCompileStatusText() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394468)

<a id="sym-394547"></a>

## SNiagaraSystemViewport::IsVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 132 · prototype

```
bool SNiagaraSystemViewport::IsVisible() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394441)

<a id="sym-394548"></a>

## SNiagaraSystemViewport::OnScreenShotCaptured

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 133 · prototype

```
void SNiagaraSystemViewport::OnScreenShotCaptured(UTexture2D * ScreenShot)
```

[Разбор связанной реализации](symbols-0395.md#sym-394442)

<a id="sym-394549"></a>

## SNiagaraBaselineViewport::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 183 · function

```
SNiagaraBaselineViewport::SLATE_BEGIN_ARGS(SNiagaraBaselineViewport)
```

AST · строки 183–183

```
183 Пустое тело функции.
```

<a id="sym-394550"></a>

## SNiagaraBaselineViewport::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 184 · prototype

```
SNiagaraBaselineViewport::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-394551"></a>

## SNiagaraBaselineViewport::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 188 · prototype

```
void SNiagaraBaselineViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0395.md#sym-394492)

<a id="sym-394552"></a>

## SNiagaraBaselineViewport::RefreshViewport

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 190 · prototype

```
void SNiagaraBaselineViewport::RefreshViewport()
```

[Разбор связанной реализации](symbols-0395.md#sym-394491)

<a id="sym-394553"></a>

## SNiagaraBaselineViewport::Init

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 192 · prototype

```
void SNiagaraBaselineViewport::Init(TSharedPtr<SWindow> & InOwnerWindow)
```

[Разбор связанной реализации](symbols-0395.md#sym-394498)

<a id="sym-394554"></a>

## SNiagaraBaselineViewport::AddBaseline

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 194 · prototype

```
bool SNiagaraBaselineViewport::AddBaseline(UNiagaraEffectType * EffectType)
```

[Разбор связанной реализации](symbols-0395.md#sym-394499)

<a id="sym-394555"></a>

## SNiagaraBaselineViewport::MakeEditorViewportClient

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 198 · prototype

```
TSharedRef<FEditorViewportClient> SNiagaraBaselineViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0395.md#sym-394496)

Комментарий исходника

```
SEditorViewport interface
```

<a id="sym-394556"></a>

## SNiagaraBaselineViewport::OnGetViewportContentVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 199 · prototype

```
EVisibility SNiagaraBaselineViewport::OnGetViewportContentVisibility() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394497)

<a id="sym-394557"></a>

## SNiagaraBaselineViewport::BindCommands

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 200 · prototype

```
void SNiagaraBaselineViewport::BindCommands()
```

[Разбор связанной реализации](symbols-0395.md#sym-394494)

<a id="sym-394558"></a>

## SNiagaraBaselineViewport::OnFocusViewportToSelection

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 201 · prototype

```
void SNiagaraBaselineViewport::OnFocusViewportToSelection()
```

[Разбор связанной реализации](symbols-0395.md#sym-394495)

<a id="sym-394559"></a>

## SNiagaraBaselineViewport::IsVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraSystemViewport.h, строка 204 · prototype

```
bool SNiagaraBaselineViewport::IsVisible() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394493)

<a id="sym-394560"></a>

## FNiagaraVersionMenuAction::FNiagaraVersionMenuAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.cpp, строка 30 · function

```
FNiagaraVersionMenuAction::FNiagaraVersionMenuAction(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping,FText InKeywords,FOnExecuteStackAction InAction,int32 InSectionID,FNiagaraAssetVersion InVersion)
```

AST · строки 30–33

```
31 Инициализирует — : FNiagaraMenuAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping, MoveTemp(InKeywords), MoveTemp(InAction), InSectionID) , AssetVersion(InVersion)
33 Пустое тело функции.
```

<a id="sym-394561"></a>

## SNiagaraVersionWidget::FormatVersionLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.cpp, строка 37 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION FText SNiagaraVersionWidget::FormatVersionLabel(const FNiagaraAssetVersion & Version) const
```

AST · строки 37–41

```
39 Объявляет — FText Format = Version == VersionedObject->GetExposedVersion() ? FText::FromString("{0}.{1} (exposed)") : FText::FromString("{0}.{1}");
40 Возвращает FText::Format(Format, Version.MajorVersion, Version.MinorVersion)
```

<a id="sym-394562"></a>

## SNiagaraVersionWidget::GetInfoHeaderText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.cpp, строка 43 · function

```
FText SNiagaraVersionWidget::GetInfoHeaderText() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает FText()
```

<a id="sym-394563"></a>

## SNiagaraVersionWidget::ExecuteSaveAsAssetAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.cpp, строка 48 · function

```
void SNiagaraVersionWidget::ExecuteSaveAsAssetAction(FNiagaraAssetVersion AssetVersion)
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-394564"></a>

## SNiagaraVersionWidget::~SNiagaraVersionWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.cpp, строка 52 · function

```
SNiagaraVersionWidget::~SNiagaraVersionWidget()
```

Передаёт управление GEditor->UnregisterForUndo с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-394565"></a>

## SNiagaraVersionWidget::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.cpp, строка 57 · function

```
void SNiagaraVersionWidget::Construct(const FArguments & InArgs,FNiagaraVersionedObject * InVersionedObject,UNiagaraVersionMetaData * InMetadata)
```

AST · строки 57–205

```
59 Записывает в OnVersionDataChanged значение InArgs._OnVersionDataChanged
60 Записывает в OnChangeToVersion значение InArgs._OnChangeToVersion
62 Объявляет — FDetailsViewArgs DetailsArgs;
63 Записывает в DetailsArgs.bHideSelectionTip значение true
64 Записывает в DetailsArgs.bAllowSearch значение false
65 Записывает в DetailsArgs.NotifyHook значение this
67 Если (InVersionedObject == nullptr)
69   Операция — ChildSlot [ SNew(SBox) .MinDesiredWidth(400) .Padding(10) [ SNew(SVerticalBox) // the top description text + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .AutoWrapText(true) .Text(this, &SNiagaraVersionWidget::GetInfoHeaderText) ] ] ]
87   Завершает вызов без значения
90 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
91 Записывает в VersionSettingsDetails значение PropertyModule.CreateDetailView(DetailsArgs)
93 Вызывает UpdateEditedObject(InVersionedObject, InMetadata)
96 Вызывает SAssignNew(VersionListWidget, SGraphActionMenu) .OnActionSelected(this, &SNiagaraVersionWidget::OnActionSelected) .OnCollectAllActions(this, &SNiagaraVersionWidget::CollectAllVersionActions) .OnCollectStaticSections_Lambda([](TArray<int32>& StaticSectionIDs) {StaticSectionIDs.Add(1);}) .OnGetSectionTitle_Lambda([](int32) {return LOCTEXT("NiagaraVersionManagementTitle", "Versions");}) .AutoExpandActionMenu(true) .ShowFilterTextBox(false) .OnCreateCustomRowExpander_Static(&SNiagaraVersionWidget::CreateCustomActionExpander) .UseSectionStyling(true) .AlphaSortItems(false) .OnGetSectionWidget(this, &SNiagaraVersionWidget::GetVersionSelectionHeaderWidget) .OnContextMenuOpening(this, &SNiagaraVersionWidget::OnVersionContextMenuOpening) .OnCreateWidgetForAction_Lambda([](const FCreateWidgetForActionData* InData) { TSharedPtr<FNiagaraMenuAction> NiagaraAction = StaticCastSharedPtr<FNiagaraMenuAction>(InData->Action); return SNew(STextBlock).Text(NiagaraAction->GetMenuDescription()); })
114 Операция — ChildSlot [ SNew(SBox) .MinDesiredWidth(400) .Padding(10) [ SNew(SVerticalBox) // the top description text + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .AutoWrapText(true) .Text(this, &SNiagaraVersionWidget::GetInfoHeaderText) ] // the main part of the widget + SVerticalBox::Slot() .FillHeight(1) .Padding(FMargin(5, 15)) .VAlign(VAlign_Fill) [ // display button to enable versioning or versioning details SNew(SWidgetSwitcher) .WidgetIndex(this, &SNiagaraVersionWidget::GetDetailWidgetIndex) + SWidgetSwitcher::Slot() [ SNew(SOverlay) + SOverlay::Slot() .VAlign(VAlign_Top) .HAlign(HAlign_Center) [ // enable versioning button SNew(SButton) .ForegroundColor(FAppStyle::GetSlateColor("DefaultForeground")) .ButtonStyle(FAppStyle::Get(), "FlatButton.Dark") .ContentPadding(FMargin(6, 2)) .TextStyle(FAppStyle::Get(), "ContentBrowser.TopBar.Font") .Text(LOCTEXT("NiagaraAEnableVersioning", "Enable versioning")) .OnClicked(this, &SNiagaraVersionWidget::EnableVersioning) ] ] + SWidgetSwitcher::Slot() [ SNew(SHorizontalBox) // version selector + SHorizontalBox::Slot() .AutoWidth() [ SNew(SVerticalBox) // version list + SVerticalBox::Slot() .FillHeight(1) [ SNew(SBox) .MaxDesiredWidth(200) .MinDesiredWidth(200) [ VersionListWidget.ToSharedRef() ] ] ] // separator + SHorizontalBox::Slot() .AutoWidth() .Padding(5) [ SNew(SSeparator) .Orientation(Orient_Vertical) ] // version details + SHorizontalBox::Slot() [ VersionSettingsDetails.ToSharedRef() ] ] ] ] ]
201 Объявляет — FText ItemName = FormatVersionLabel(VersionedObject->GetExposedVersion());
202 Вызывает VersionListWidget->SelectItemByName(FName(ItemName.ToString()))
204 Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-394566"></a>

## SNiagaraVersionWidget::Construct::__anonb2ee9e7f0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.cpp, строка 99 · function

```
SNiagaraVersionWidget::Construct::__anonb2ee9e7f0102(TArray<int32>& StaticSectionIDs)
```

Лямбда AST · строки 99–99

```
99 Захват лямбды — []
99 Вызывает StaticSectionIDs.Add(1)
```

<a id="sym-394567"></a>

## SNiagaraVersionWidget::Construct::__anonb2ee9e7f0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.cpp, строка 100 · function

```
SNiagaraVersionWidget::Construct::__anonb2ee9e7f0202(int32)
```

Лямбда AST · строки 100–100

```
100 Захват лямбды — []
100 Возвращает LOCTEXT("NiagaraVersionManagementTitle", "Versions")
```

<a id="sym-394568"></a>

## SNiagaraVersionWidget::Construct::__anonb2ee9e7f0302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.cpp, строка 109 · function

```
SNiagaraVersionWidget::Construct::__anonb2ee9e7f0302(const FCreateWidgetForActionData* InData)
```

Лямбда AST · строки 109–112

```
108 Захват лямбды — []
110 Объявляет — TSharedPtr<FNiagaraMenuAction> NiagaraAction = StaticCastSharedPtr<FNiagaraMenuAction>(InData->Action);
111 Возвращает SNew(STextBlock).Text(NiagaraAction->GetMenuDescription())
```

<a id="sym-394569"></a>

## SNiagaraVersionWidget::UpdateEditedObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.cpp, строка 207 · function

```
void SNiagaraVersionWidget::UpdateEditedObject(FNiagaraVersionedObject * InVersionedObject,UNiagaraVersionMetaData * InMetadata)
```

AST · строки 207–212

```
209 Записывает в VersionedObject значение InVersionedObject
210 Записывает в VersionMetadata значение InMetadata
211 Вызывает VersionSettingsDetails->SetObject(VersionMetadata)
```

<a id="sym-394570"></a>

## SNiagaraVersionWidget::NotifyPostChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.cpp, строка 214 · function

```
void SNiagaraVersionWidget::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 214–241

```
217 Объявляет — TSharedPtr<FNiagaraVersionDataAccessor> ObjectData = VersionedObject->GetVersionDataAccessor(SelectedVersion);
218 Вызывает check(ObjectData)
220 Записывает в ObjectData->GetVersionChangeDescription() значение VersionMetadata->ChangeDescription
221 Записывает в ObjectData->IsDeprecated() значение VersionMetadata->bDeprecated
222 Записывает в ObjectData->GetDeprecationMessage() значение VersionMetadata->DeprecationMessage
223 Записывает в ObjectData->GetUpdateScriptExecutionType() значение VersionMetadata->UpdateScriptExecution
224 Записывает в ObjectData->GetScriptAsset() значение VersionMetadata->ScriptAsset
225 Записывает в ObjectData->GetPythonUpdateScript() значение VersionMetadata->PythonUpdateScript
226 Записывает в ObjectData->GetUpdateUtilityClass() значение VersionMetadata->UpdateUtilityClass
228 Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UNiagaraVersionMetaData, bIsExposedVersion) && VersionMetadata->bIsExposedVersion)
230   Вызывает ExecuteExposeAction(ObjectData->GetObjectVersion())
233 Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UNiagaraVersionMetaData, bIsVisibleInVersionSelector))
235   Записывает в ObjectData->GetObjectVersion().bIsVisibleInVersionSelector значение VersionMetadata->bIsVisibleInVersionSelector
236   Вызывает VersionListWidget->RefreshAllActions(true)
237   Вызывает VersionInListSelected(ObjectData->GetObjectVersion())
240 Вызывает OnVersionDataChanged.ExecuteIfBound(&PropertyChangedEvent, SelectedVersion)
```

<a id="sym-394571"></a>

## SNiagaraVersionWidget::PostUndo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.cpp, строка 243 · function

```
void SNiagaraVersionWidget::PostUndo(bool bSuccess)
```

AST · строки 243–249

```
245 Если (VersionListWidget)
247   Вызывает VersionListWidget->RefreshAllActions(true)
```

<a id="sym-394572"></a>

## SNiagaraVersionWidget::PostRedo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.cpp, строка 251 · function

```
void SNiagaraVersionWidget::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 251–254

```
253 Вызывает PostUndo(bSuccess)
```

<a id="sym-394573"></a>

## SNiagaraVersionWidget::SetOnVersionDataChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.cpp, строка 256 · function

```
void SNiagaraVersionWidget::SetOnVersionDataChanged(FOnVersionPropertyChangedDelegate InOnVersionDataChanged)
```

Выполняет присваивание OnVersionDataChanged из InOnVersionDataChanged. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 256–259

```
258 Записывает в OnVersionDataChanged значение InOnVersionDataChanged
```

<a id="sym-394574"></a>

## SNiagaraVersionWidget::CreateCustomActionExpander

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.cpp, строка 261 · function

```
TSharedRef<SExpanderArrow> SNiagaraVersionWidget::CreateCustomActionExpander(const FCustomExpanderData & ActionMenuData)
```

AST · строки 261–265

```
263 Возвращает SNew(SExpanderArrow, ActionMenuData.TableRow) .Visibility(EVisibility::Hidden)
```

<a id="sym-394575"></a>

## SNiagaraVersionWidget::OnGetAddVersionMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.cpp, строка 267 · function

```
TSharedRef<SWidget> SNiagaraVersionWidget::OnGetAddVersionMenu()
```

AST · строки 267–283

```
269 Объявляет — FNiagaraAssetVersion LatestVersion = VersionedObject->GetAllAvailableVersions().Last();
270 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
272 Объявляет — FText Label = FText::Format(LOCTEXT("NiagaraAddMajorVersion", "New major version ({0}.0)"), LatestVersion.MajorVersion + 1);
273 Объявляет — FText Tooltip = LOCTEXT("NiagaraAddMajorVersion_Tooltip", "Adds a new major version. This should be used for breaking changes (e.g. adding a new parameter).");
274 Объявляет — FUIAction UIAction(FExecuteAction::CreateSP(this, &SNiagaraVersionWidget::AddNewMajorVersion), FCanExecuteAction());
275 Вызывает MenuBuilder.AddMenuEntry(Label, Tooltip, FSlateIcon(), UIAction)
277 Записывает в Label значение FText::Format(LOCTEXT("NiagaraAddMinorVersion", "New minor version ({0}.{1})"), LatestVersion.MajorVersion, LatestVersion.MinorVersion + 1)
278 Записывает в Tooltip значение LOCTEXT("NiagaraAddMinorVersion_Tooltip", "Adds a new minor version. This should be used for non-breaking changes (e.g. adding a comment).")
279 Записывает в UIAction значение FUIAction(FExecuteAction::CreateSP(this, &SNiagaraVersionWidget::AddNewMinorVersion), FCanExecuteAction())
280 Вызывает MenuBuilder.AddMenuEntry(Label, Tooltip, FSlateIcon(), UIAction)
282 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-394576"></a>

## SNiagaraVersionWidget::OnVersionContextMenuOpening

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.cpp, строка 285 · function

```
TSharedPtr<SWidget> SNiagaraVersionWidget::OnVersionContextMenuOpening()
```

AST · строки 285–318

```
287 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction>> SelectedActions;
288 Вызывает VersionListWidget->GetSelectedActions(SelectedActions)
289 Если (SelectedActions.Num() != 1)
291   Возвращает SNullWidget::NullWidget
293 Объявляет — FNiagaraVersionMenuAction* SelectedAction = static_cast<FNiagaraVersionMenuAction*>(SelectedActions[0].Get());
295 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
296 Вызывает MenuBuilder.BeginSection("Edit", LOCTEXT("EditMenuHeader", "Edit"))
298 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("ExposeVersion", "Expose version"), LOCTEXT("ExposeVersion_Tooltip", "Exposing this version will make it the default version for any new assets."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SNiagaraVersionWidget::ExecuteExposeAction, SelectedAction->AssetVersion), FCanExecuteAction::CreateSP(this, &SNiagaraVersionWidget::CanExecuteExposeAction, SelectedAction->AssetVersion) ))
304 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("SaveAsAsset", "Save as new asset..."), LOCTEXT("SaveAsAssetVersion_Tooltip", "Creates a new asset with this version as starting point."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SNiagaraVersionWidget::ExecuteSaveAsAssetAction, SelectedAction->AssetVersion)))
307 Вызывает MenuBuilder.AddSeparator()
309 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("DeleteVersion", "Delete version"), LOCTEXT("DeleteVersion_Tooltip", "Deletes this version and all associated data. This will break existing usages of that version!"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SNiagaraVersionWidget::ExecuteDeleteAction, SelectedAction->AssetVersion), FCanExecuteAction::CreateSP(this, &SNiagaraVersionWidget::CanExecuteDeleteAction, SelectedAction->AssetVersion) ))
315 Вызывает MenuBuilder.EndSection()
317 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-394577"></a>

## SNiagaraVersionWidget::GetDetailWidgetIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.cpp, строка 320 · function

```
int32 SNiagaraVersionWidget::GetDetailWidgetIndex() const
```

AST · строки 320–323

```
322 Возвращает VersionedObject->IsVersioningEnabled() ? 1 : 0
```

<a id="sym-394578"></a>

## SNiagaraVersionWidget::EnableVersioning

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.cpp, строка 325 · function

```
FReply SNiagaraVersionWidget::EnableVersioning()
```

AST · строки 325–332

```
327 Объявляет — FScopedTransaction Transaction(LOCTEXT("EnableVersioning", "Enable versioning"));
328 Вызывает VersionedObject->EnableVersioning()
329 Вызывает OnVersionDataChanged.ExecuteIfBound(nullptr, SelectedVersion)
331 Возвращает FReply::Handled()
```

<a id="sym-394579"></a>

## SNiagaraVersionWidget::CanExecuteDeleteAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.cpp, строка 334 · function

```
bool SNiagaraVersionWidget::CanExecuteDeleteAction(FNiagaraAssetVersion AssetVersion)
```

AST · строки 334–337

```
336 Возвращает AssetVersion != VersionedObject->GetExposedVersion() && (AssetVersion.MajorVersion != 1 || AssetVersion.MinorVersion != 0)
```

<a id="sym-394580"></a>

## SNiagaraVersionWidget::CanExecuteExposeAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.cpp, строка 339 · function

```
bool SNiagaraVersionWidget::CanExecuteExposeAction(FNiagaraAssetVersion AssetVersion)
```

AST · строки 339–342

```
341 Возвращает AssetVersion != VersionedObject->GetExposedVersion()
```

<a id="sym-394581"></a>

## SNiagaraVersionWidget::ExecuteDeleteAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.cpp, строка 344 · function

```
void SNiagaraVersionWidget::ExecuteDeleteAction(FNiagaraAssetVersion AssetVersion)
```

AST · строки 344–353

```
346 Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteVersion", "Delete version"));
347 Вызывает OnChangeToVersion.ExecuteIfBound(VersionedObject->GetExposedVersion().VersionGuid)
348 Вызывает VersionedObject->DeleteVersion(AssetVersion.VersionGuid)
350 Вызывает VersionListWidget->RefreshAllActions(true)
351 Вызывает VersionInListSelected(VersionedObject->GetExposedVersion())
352 Вызывает OnVersionDataChanged.ExecuteIfBound(nullptr, SelectedVersion)
```

<a id="sym-394582"></a>

## SNiagaraVersionWidget::ExecuteExposeAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.cpp, строка 355 · function

```
void SNiagaraVersionWidget::ExecuteExposeAction(FNiagaraAssetVersion AssetVersion)
```

AST · строки 355–363

```
357 Объявляет — FScopedTransaction Transaction(LOCTEXT("ExposeVersion", "Expose version"));
358 Вызывает VersionedObject->ExposeVersion(AssetVersion.VersionGuid)
360 Вызывает VersionListWidget->RefreshAllActions(true)
361 Вызывает VersionInListSelected(AssetVersion)
362 Вызывает OnVersionDataChanged.ExecuteIfBound(nullptr, SelectedVersion)
```

<a id="sym-394583"></a>

## SNiagaraVersionWidget::HandleVersionViewGenerateRow

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.cpp, строка 365 · function

```
TSharedRef<ITableRow> SNiagaraVersionWidget::HandleVersionViewGenerateRow(TSharedRef<FNiagaraAssetVersion> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 365–373

```
367 Возвращает SNew(STableRow<TSharedRef<FText>>, OwnerTable) [ SNew(STextBlock) .Text(FormatVersionLabel(Item.Get())) ]
```

<a id="sym-394584"></a>

## SNiagaraVersionWidget::OnActionSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.cpp, строка 375 · function

```
void SNiagaraVersionWidget::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedActions,ESelectInfo::Type)
```

AST · строки 375–385

```
377 Перебор — for (TSharedPtr<FEdGraphSchemaAction> Action : SelectedActions)
379   Объявляет — FNiagaraMenuAction* SelectedAction = (FNiagaraMenuAction*) Action.Get();
380   Если (SelectedAction)
382     Вызывает SelectedAction->ExecuteAction()
```

<a id="sym-394585"></a>

## SNiagaraVersionWidget::GetVersionSelectionHeaderWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.cpp, строка 387 · function

```
TSharedRef<SWidget> SNiagaraVersionWidget::GetVersionSelectionHeaderWidget(TSharedRef<SWidget>,int32)
```

AST · строки 387–421

```
390 Возвращает SNew(SComboButton) .ButtonStyle(FAppStyle::Get(), "RoundButton") .ForegroundColor(FAppStyle::GetSlateColor("DefaultForeground")) .ContentPadding(FMargin(2, 0)) .OnGetMenuContent(this, &SNiagaraVersionWidget::OnGetAddVersionMenu) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .HasDownArrow(false) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0, 1)) [ SNew(SImage) .Image(FAppStyle::GetBrush("Plus")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(2,0,0,0)) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFontBold()) .Text(LOCTEXT("NiagaraVersionManagementAdd", "Add version")) .ShadowOffset(FVector2D(1,1)) ] ]
```

<a id="sym-394586"></a>

## SNiagaraVersionWidget::CollectAllVersionActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.cpp, строка 423 · function

```
void SNiagaraVersionWidget::CollectAllVersionActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 423–434

```
425 Объявляет — TArray<FNiagaraAssetVersion> AssetVersions = VersionedObject->GetAllAvailableVersions();
426 Перебор — for (FNiagaraAssetVersion& Version : AssetVersions)
428   Объявляет — FText MenuDesc = FormatVersionLabel(Version);
429   Объявляет — FText Tooltip;
430   Объявляет — auto ExecAction = FNiagaraMenuAction::FOnExecuteStackAction::CreateSP(this, &SNiagaraVersionWidget::VersionInListSelected, Version);
431   Объявляет — TSharedPtr<FNiagaraMenuAction> Action = MakeShared<FNiagaraVersionMenuAction>(FText(), MenuDesc, Tooltip, 0, FText(), ExecAction, 1, Version);
432   Вызывает OutAllActions.AddAction(Action)
```

<a id="sym-394587"></a>

## SNiagaraVersionWidget::VersionInListSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.cpp, строка 436 · function

```
void SNiagaraVersionWidget::VersionInListSelected(FNiagaraAssetVersion InSelectedVersion)
```

AST · строки 436–455

```
438 Записывает в SelectedVersion значение InSelectedVersion.VersionGuid
439 Объявляет — TSharedPtr<FNiagaraVersionDataAccessor> ObjectData = VersionedObject->GetVersionDataAccessor(SelectedVersion);
440 Вызывает check(ObjectData)
442 Записывает в VersionMetadata->VersionGuid значение InSelectedVersion.VersionGuid
443 Записывает в VersionMetadata->ChangeDescription значение ObjectData->GetVersionChangeDescription()
444 Записывает в VersionMetadata->bDeprecated значение ObjectData->IsDeprecated()
445 Записывает в VersionMetadata->DeprecationMessage значение ObjectData->GetDeprecationMessage()
446 Записывает в VersionMetadata->bIsExposedVersion значение InSelectedVersion == VersionedObject->GetExposedVersion()
447 Записывает в VersionMetadata->bIsVisibleInVersionSelector значение InSelectedVersion.bIsVisibleInVersionSelector
449 Записывает в VersionMetadata->UpdateScriptExecution значение ObjectData->GetUpdateScriptExecutionType()
450 Записывает в VersionMetadata->ScriptAsset значение ObjectData->GetScriptAsset()
451 Записывает в VersionMetadata->PythonUpdateScript значение ObjectData->GetPythonUpdateScript()
452 Записывает в VersionMetadata->UpdateUtilityClass значение ObjectData->GetUpdateUtilityClass()
454 Вызывает VersionSettingsDetails->SetObject(VersionMetadata, true)
```

<a id="sym-394588"></a>

## SNiagaraVersionWidget::AddNewMajorVersion

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.cpp, строка 457 · function

```
void SNiagaraVersionWidget::AddNewMajorVersion()
```

AST · строки 457–471

```
459 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddMajorVersion", "Add major version"));
460 Объявляет — FNiagaraAssetVersion LatestVersion = VersionedObject->GetAllAvailableVersions().Last();
461 Объявляет — FGuid NewVersion = VersionedObject->AddNewVersion(LatestVersion.MajorVersion + 1, 0);
463 Вызывает VersionListWidget->RefreshAllActions(true)
466 Объявляет — FText ItemName = FormatVersionLabel(VersionedObject->GetVersionDataAccessor(NewVersion)->GetObjectVersion());
467 Вызывает VersionListWidget->SelectItemByName(FName(ItemName.ToString()))
469 Вызывает OnChangeToVersion.ExecuteIfBound(NewVersion)
470 Вызывает OnVersionDataChanged.ExecuteIfBound(nullptr, SelectedVersion)
```

<a id="sym-394589"></a>

## SNiagaraVersionWidget::AddNewMinorVersion

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.cpp, строка 473 · function

```
void SNiagaraVersionWidget::AddNewMinorVersion()
```

AST · строки 473–487

```
475 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddMinorVersion", "Add minor version"));
476 Объявляет — FNiagaraAssetVersion LatestVersion = VersionedObject->GetAllAvailableVersions().Last();
477 Объявляет — FGuid NewVersion = VersionedObject->AddNewVersion(LatestVersion.MajorVersion, LatestVersion.MinorVersion + 1);
479 Вызывает VersionListWidget->RefreshAllActions(true)
482 Объявляет — FText ItemName = FormatVersionLabel(VersionedObject->GetVersionDataAccessor(NewVersion)->GetObjectVersion());
483 Вызывает VersionListWidget->SelectItemByName(FName(ItemName.ToString()))
485 Вызывает OnChangeToVersion.ExecuteIfBound(NewVersion)
486 Вызывает OnVersionDataChanged.ExecuteIfBound(nullptr, SelectedVersion)
```

<a id="sym-394590"></a>

## DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.h, строка 25 · prototype

```
DECLARE_DELEGATE_OneParam(FOnSwitchToVersionDelegate,FGuid)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSwitchToVersionDelegate,FGuid). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-394591"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.h, строка 26 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnVersionPropertyChangedDelegate,const FPropertyChangedEvent *,FGuid)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnVersionPropertyChangedDelegate,const FPropertyChangedEvent *,FGuid). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-394592"></a>

## FNiagaraVersionMenuAction::FNiagaraVersionMenuAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.h, строка 30 · function

```
FNiagaraVersionMenuAction::FNiagaraVersionMenuAction()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-394593"></a>

## FNiagaraVersionMenuAction::FNiagaraVersionMenuAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.h, строка 31 · prototype

```
FNiagaraVersionMenuAction::FNiagaraVersionMenuAction(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping,FText InKeywords,FOnExecuteStackAction InAction,int32 InSectionID,FNiagaraAssetVersion InVersion)
```

[Разбор связанной реализации](symbols-0395.md#sym-394560)

<a id="sym-394594"></a>

## SNiagaraVersionWidget::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.h, строка 39 · function

```
SNiagaraVersionWidget::SLATE_BEGIN_ARGS(SNiagaraVersionWidget)
```

AST · строки 39–40

```
40 Пустое тело функции.
```

<a id="sym-394595"></a>

## SNiagaraVersionWidget::SLATE_EVENT

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.h, строка 43 · prototype

```
SNiagaraVersionWidget::SLATE_EVENT(FOnVersionPropertyChangedDelegate,OnVersionDataChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called when the version data of the script was edited by the user
```

<a id="sym-394596"></a>

## SNiagaraVersionWidget::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.h, строка 52 · prototype

```
void SNiagaraVersionWidget::Construct(const FArguments & InArgs,FNiagaraVersionedObject * InVersionedObject,UNiagaraVersionMetaData * InMetadata)
```

[Разбор связанной реализации](symbols-0395.md#sym-394565)

<a id="sym-394597"></a>

## SNiagaraVersionWidget::UpdateEditedObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.h, строка 54 · prototype

```
void SNiagaraVersionWidget::UpdateEditedObject(FNiagaraVersionedObject * InVersionedObject,UNiagaraVersionMetaData * InMetadata)
```

[Разбор связанной реализации](symbols-0395.md#sym-394569)

<a id="sym-394598"></a>

## SNiagaraVersionWidget::NotifyPostChange

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.h, строка 57 · prototype

```
void SNiagaraVersionWidget::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0395.md#sym-394570)

Комментарий исходника

```
~ Begin FNotifyHook Interface
```

<a id="sym-394599"></a>

## SNiagaraVersionWidget::PostUndo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.h, строка 61 · prototype

```
void SNiagaraVersionWidget::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0395.md#sym-394571)

Комментарий исходника

```
~ Begin FEditorUndoClient interface
```

<a id="sym-394600"></a>

## SNiagaraVersionWidget::PostRedo

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.h, строка 62 · prototype

```
void SNiagaraVersionWidget::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0395.md#sym-394572)

<a id="sym-394601"></a>

## SNiagaraVersionWidget::SetOnVersionDataChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.h, строка 66 · prototype

```
void SNiagaraVersionWidget::SetOnVersionDataChanged(FOnVersionPropertyChangedDelegate InOnVersionDataChanged)
```

[Разбор связанной реализации](symbols-0395.md#sym-394573)

Комментарий исходника

```
See OnVersionDataChanged event
```

<a id="sym-394602"></a>

## SNiagaraVersionWidget::GetInfoHeaderText

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.h, строка 69 · prototype

```
FText SNiagaraVersionWidget::GetInfoHeaderText() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394562)

<a id="sym-394603"></a>

## SNiagaraVersionWidget::ExecuteSaveAsAssetAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.h, строка 70 · prototype

```
void SNiagaraVersionWidget::ExecuteSaveAsAssetAction(FNiagaraAssetVersion AssetVersion)
```

[Разбор связанной реализации](symbols-0395.md#sym-394563)

<a id="sym-394604"></a>

## SNiagaraVersionWidget::AddNewMajorVersion

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.h, строка 83 · prototype

```
void SNiagaraVersionWidget::AddNewMajorVersion()
```

[Разбор связанной реализации](symbols-0395.md#sym-394588)

<a id="sym-394605"></a>

## SNiagaraVersionWidget::AddNewMinorVersion

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.h, строка 84 · prototype

```
void SNiagaraVersionWidget::AddNewMinorVersion()
```

[Разбор связанной реализации](symbols-0395.md#sym-394589)

<a id="sym-394606"></a>

## SNiagaraVersionWidget::FormatVersionLabel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.h, строка 86 · prototype

```
FText SNiagaraVersionWidget::FormatVersionLabel(const FNiagaraAssetVersion & Version) const
```

Реализация для этой записи пока не установлена.

<a id="sym-394607"></a>

## SNiagaraVersionWidget::HandleVersionViewGenerateRow

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.h, строка 87 · prototype

```
TSharedRef<ITableRow> SNiagaraVersionWidget::HandleVersionViewGenerateRow(TSharedRef<FNiagaraAssetVersion> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0395.md#sym-394583)

<a id="sym-394608"></a>

## SNiagaraVersionWidget::OnActionSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.h, строка 88 · prototype

```
void SNiagaraVersionWidget::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedActions,ESelectInfo::Type InSelectionType)
```

[Разбор связанной реализации](symbols-0395.md#sym-394584)

<a id="sym-394609"></a>

## SNiagaraVersionWidget::GetVersionSelectionHeaderWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.h, строка 89 · prototype

```
TSharedRef<SWidget> SNiagaraVersionWidget::GetVersionSelectionHeaderWidget(TSharedRef<SWidget> RowWidget,int32 SectionID)
```

[Разбор связанной реализации](symbols-0395.md#sym-394585)

<a id="sym-394610"></a>

## SNiagaraVersionWidget::CollectAllVersionActions

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.h, строка 90 · prototype

```
void SNiagaraVersionWidget::CollectAllVersionActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-0395.md#sym-394586)

<a id="sym-394611"></a>

## SNiagaraVersionWidget::VersionInListSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.h, строка 91 · prototype

```
void SNiagaraVersionWidget::VersionInListSelected(FNiagaraAssetVersion SelectedVersion)
```

[Разбор связанной реализации](symbols-0395.md#sym-394587)

<a id="sym-394612"></a>

## SNiagaraVersionWidget::CreateCustomActionExpander

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.h, строка 92 · prototype

```
TSharedRef<SExpanderArrow> SNiagaraVersionWidget::CreateCustomActionExpander(const FCustomExpanderData & ActionMenuData)
```

[Разбор связанной реализации](symbols-0395.md#sym-394574)

<a id="sym-394613"></a>

## SNiagaraVersionWidget::OnGetAddVersionMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.h, строка 93 · prototype

```
TSharedRef<SWidget> SNiagaraVersionWidget::OnGetAddVersionMenu()
```

[Разбор связанной реализации](symbols-0395.md#sym-394575)

<a id="sym-394614"></a>

## SNiagaraVersionWidget::OnVersionContextMenuOpening

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.h, строка 94 · prototype

```
TSharedPtr<SWidget> SNiagaraVersionWidget::OnVersionContextMenuOpening()
```

[Разбор связанной реализации](symbols-0395.md#sym-394576)

<a id="sym-394615"></a>

## SNiagaraVersionWidget::GetDetailWidgetIndex

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.h, строка 95 · prototype

```
int32 SNiagaraVersionWidget::GetDetailWidgetIndex() const
```

[Разбор связанной реализации](symbols-0395.md#sym-394577)

<a id="sym-394616"></a>

## SNiagaraVersionWidget::EnableVersioning

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.h, строка 96 · prototype

```
FReply SNiagaraVersionWidget::EnableVersioning()
```

[Разбор связанной реализации](symbols-0395.md#sym-394578)

<a id="sym-394617"></a>

## SNiagaraVersionWidget::CanExecuteDeleteAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.h, строка 99 · prototype

```
bool SNiagaraVersionWidget::CanExecuteDeleteAction(FNiagaraAssetVersion AssetVersion)
```

[Разбор связанной реализации](symbols-0395.md#sym-394579)

Комментарий исходника

```
context menu actions
```

<a id="sym-394618"></a>

## SNiagaraVersionWidget::CanExecuteExposeAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.h, строка 100 · prototype

```
bool SNiagaraVersionWidget::CanExecuteExposeAction(FNiagaraAssetVersion AssetVersion)
```

[Разбор связанной реализации](symbols-0395.md#sym-394580)

<a id="sym-394619"></a>

## SNiagaraVersionWidget::ExecuteDeleteAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.h, строка 101 · prototype

```
void SNiagaraVersionWidget::ExecuteDeleteAction(FNiagaraAssetVersion AssetVersion)
```

[Разбор связанной реализации](symbols-0395.md#sym-394581)

<a id="sym-394620"></a>

## SNiagaraVersionWidget::ExecuteExposeAction

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/SNiagaraVersionWidget.h, строка 102 · prototype

```
void SNiagaraVersionWidget::ExecuteExposeAction(FNiagaraAssetVersion AssetVersion)
```

[Разбор связанной реализации](symbols-0395.md#sym-394582)

<a id="sym-394621"></a>

## SNiagaraScalabilityContext::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraScalabilityContext.cpp, строка 26 · function

```
void SNiagaraScalabilityContext::Construct(const FArguments & InArgs,UNiagaraSystemScalabilityViewModel & InScalabilityViewModel)
```

AST · строки 26–72

```
28 Записывает в ScalabilityViewModel значение &InScalabilityViewModel
30 Вызывает ScalabilityViewModel->GetSystemViewModel().Pin()->GetSelectionViewModel()->OnEntrySelectionChanged().AddSP(this, &SNiagaraScalabilityContext::UpdateScalabilityContent)
31 Вызывает ScalabilityViewModel->GetSystemViewModel().Pin()->GetOverviewGraphViewModel()->GetNodeSelection()->OnSelectedObjectsChanged().AddSP(this, &SNiagaraScalabilityContext::UpdateScalabilityContent)
33 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
35 Объявляет — FDetailsViewArgs DetailsViewArgs;
36 Записывает в DetailsViewArgs.ViewIdentifier значение "ScalabilityContextDetailsView"
37 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::ObjectsUseNameArea
38 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
43 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UNiagaraMeshRendererProperties::StaticClass(), DetailsView->GetGenericLayoutDetailsDelegate())
44 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UNiagaraEmitter::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FNiagaraEmitterScalabilityDetails::MakeInstance))
46 Вызывает DetailsView->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateSP(this, &SNiagaraScalabilityContext::FilterScalabilityProperties))
48 Вызывает UpdateScalabilityContent()
50 Операция — ChildSlot [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda([this] { return DetailsView->GetSelectedObjects().Num() == 1 ? 0 : 1; }) + SWidgetSwitcher::Slot() [ DetailsView.ToSharedRef() ] + SWidgetSwitcher::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(10.f) [ SNew(STextBlock) .Text(LOCTEXT("EmptyScalabilityContextDescription", "This tab displays scalability settings of the selected emitters, system, or renderers.\nPlease select emitter or system properties or a renderer.")) .ColorAndOpacity(FLinearColor(0.8f, 0.8f, 0.8f, 0.5f)) .AutoWrapText(true) ] ]
```

<a id="sym-394622"></a>

## SNiagaraScalabilityContext::Construct::__anon8b2d67ab0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraScalabilityContext.cpp, строка 54 · function

```
SNiagaraScalabilityContext::Construct::__anon8b2d67ab0102
```

Лямбда AST · строки 54–56

```
53 Захват лямбды — [this]
55 Возвращает DetailsView->GetSelectedObjects().Num() == 1 ? 0 : 1
```

<a id="sym-394623"></a>

## SNiagaraScalabilityContext::~SNiagaraScalabilityContext

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraScalabilityContext.cpp, строка 74 · function

```
SNiagaraScalabilityContext::~SNiagaraScalabilityContext()
```

AST · строки 74–88

```
76 Если (ScalabilityViewModel.IsValid() && ScalabilityViewModel->GetSystemViewModel().IsValid())
78   Если (ScalabilityViewModel->GetSystemViewModel().Pin()->GetSelectionViewModel())
80     Вызывает ScalabilityViewModel->GetSystemViewModel().Pin()->GetSelectionViewModel()->OnEntrySelectionChanged().RemoveAll(this)
83   Если (ScalabilityViewModel->GetSystemViewModel().Pin()->GetOverviewGraphViewModel())
85     Вызывает ScalabilityViewModel->GetSystemViewModel().Pin()->GetOverviewGraphViewModel()->GetNodeSelection()->OnSelectedObjectsChanged().RemoveAll(this)
```

<a id="sym-394624"></a>

## SNiagaraScalabilityContext::SetObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraScalabilityContext.cpp, строка 90 · function

```
void SNiagaraScalabilityContext::SetObject(UObject * Object)
```

AST · строки 90–112

```
92 Если (Object == nullptr)
94   Вызывает DetailsView->SetObject(nullptr)
96 Иначе
96   Если (UNiagaraEmitter* Emitter = Cast<UNiagaraEmitter>(Object))
98     Вызывает DetailsView->SetObject(Emitter)
100   Иначе
100     Если (UNiagaraStatelessEmitter* StatelessEmitter = Cast<UNiagaraStatelessEmitter>(Object))
102       Вызывает DetailsView->SetObject(StatelessEmitter)
104     Иначе
104       Если (UNiagaraSystem* System = Cast<UNiagaraSystem>(Object))
106         Вызывает DetailsView->SetObject(System)
108       Иначе
108         Если (UNiagaraStackRendererItem* RendererItem = Cast<UNiagaraStackRendererItem>(Object))
110           Вызывает DetailsView->SetObject(RendererItem->GetRendererProperties())
```

<a id="sym-394625"></a>

## SNiagaraScalabilityContext::UpdateScalabilityContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraScalabilityContext.cpp, строка 114 · function

```
void SNiagaraScalabilityContext::UpdateScalabilityContent()
```

AST · строки 114–173

```
116 Объявляет — UObject* NewSelection = nullptr;
118 Объявляет — TArray<UNiagaraStackEntry*> StackEntries;
119 Вызывает ScalabilityViewModel->GetSystemViewModel().Pin()->GetSelectionViewModel()->GetSelectedEntries(StackEntries)
121 Объявляет — TSet<UObject*> SelectedNodes = ScalabilityViewModel->GetSystemViewModel().Pin()->GetOverviewGraphViewModel()->GetNodeSelection()->GetSelectedObjectsResolved();
124 Если (StackEntries.Num() == 1 && !StackEntries[0]->IsA<UNiagaraStackRoot>())
126   Объявляет — UNiagaraStackEntry* StackEntry = StackEntries[0];
128   Если (StackEntry->IsA(UNiagaraStackRendererItem::StaticClass()))
130     Записывает в NewSelection значение StackEntry
132   Иначе
132     Если (StackEntry->IsA(UNiagaraStackEmitterPropertiesGroup::StaticClass()))
134       Объявляет — UNiagaraEmitter* Emitter = Cast<UNiagaraStackEmitterPropertiesGroup>(StackEntry)->GetEmitterViewModel()->GetEmitter().Emitter;
135       Записывает в NewSelection значение Emitter
137     Иначе
137       Если (StackEntry->IsA(UNiagaraStackStatelessEmitterGroup::StaticClass()))
139         Объявляет — UNiagaraStatelessEmitter* Emitter = Cast<UNiagaraStackStatelessEmitterGroup>(StackEntry)->GetStatelessEmitter();
140         Записывает в NewSelection значение Emitter
142       Иначе
142         Если (StackEntry->IsA(UNiagaraStackSystemPropertiesGroup::StaticClass()))
144           Объявляет — UNiagaraSystem& System = Cast<UNiagaraStackSystemPropertiesGroup>(StackEntry)->GetSystemViewModel()->GetSystem();
145           Записывает в NewSelection значение &System
148 Иначе
148   Если (SelectedNodes.Num() == 1)
150     Объявляет — UObject* SelectedNode = SelectedNodes.Array()[0];
152     Если (UNiagaraOverviewNode* OverviewNode = Cast<UNiagaraOverviewNode>(SelectedNode))
154       Если (FNiagaraEmitterHandle* EmitterHandle = OverviewNode->TryGetEmitterHandle())
156         Если (EmitterHandle->GetEmitterMode() == ENiagaraEmitterMode::Standard)
158           Записывает в NewSelection значение EmitterHandle->GetInstance().Emitter
160         Иначе
162           Записывает в NewSelection значение EmitterHandle->GetStatelessEmitter()
165       Иначе
165         Если (UNiagaraSystem* System = OverviewNode->GetOwningSystem())
167           Записывает в NewSelection значение System
172 Вызывает SetObject(NewSelection)
```

<a id="sym-394626"></a>

## SNiagaraScalabilityContext::FilterScalabilityProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraScalabilityContext.cpp, строка 175 · function

```
bool SNiagaraScalabilityContext::FilterScalabilityProperties(const FPropertyAndParent & InPropertyAndParent) const
```

AST · строки 175–210

```
177 Объявляет — auto ShouldPropertyBeVisible = [](const FProperty& InProperty) { return InProperty.HasMetaData("DisplayInScalabilityContext"); };
182 Объявляет — auto IsParentPropertyVisible = [&](const TArray<const FProperty*> ParentProperties) { for(const FProperty* Property : ParentProperties) { if(ShouldPropertyBeVisible(*Property)) { return true; } } return false; };
195 Если (InPropertyAndParent.Property.IsA<FStructProperty>())
197   Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(&InPropertyAndParent.Property);
198   Цикл — for (TFieldIterator<FProperty> PropertyIt(StructProperty->Struct); PropertyIt; ++PropertyIt)
200     Если (ShouldPropertyBeVisible(**PropertyIt))
202       Возвращает true
207 Объявляет — bool bShowProperty = ShouldPropertyBeVisible(InPropertyAndParent.Property);
208 Записывает в bShowProperty значение bShowProperty || IsParentPropertyVisible(InPropertyAndParent.ParentProperties)
209 Возвращает bShowProperty
```

<a id="sym-394627"></a>

## SNiagaraScalabilityContext::FilterScalabilityProperties::__anon8b2d67ab0202

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraScalabilityContext.cpp, строка 178 · function

```
SNiagaraScalabilityContext::FilterScalabilityProperties::__anon8b2d67ab0202(const FProperty& InProperty)
```

Лямбда AST · строки 178–180

```
177 Захват лямбды — []
179 Возвращает InProperty.HasMetaData("DisplayInScalabilityContext")
```

<a id="sym-394628"></a>

## SNiagaraScalabilityContext::FilterScalabilityProperties::__anon8b2d67ab0302

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraScalabilityContext.cpp, строка 183 · function

```
SNiagaraScalabilityContext::FilterScalabilityProperties::__anon8b2d67ab0302(const TArray<const FProperty*> ParentProperties)
```

Лямбда AST · строки 183–193

```
182 Захват лямбды — [&]
184 Перебор — for(const FProperty* Property : ParentProperties)
186   Если (ShouldPropertyBeVisible(*Property))
188     Возвращает true
192 Возвращает false
```

<a id="sym-394629"></a>

## SNiagaraScalabilityContext::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraScalabilityContext.h, строка 18 · function

```
SNiagaraScalabilityContext::SLATE_BEGIN_ARGS(SNiagaraScalabilityContext)
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-394630"></a>

## SNiagaraScalabilityContext::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraScalabilityContext.h, строка 20 · prototype

```
SNiagaraScalabilityContext::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-394631"></a>

## SNiagaraScalabilityContext::SetObject

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraScalabilityContext.h, строка 25 · prototype

```
void SNiagaraScalabilityContext::SetObject(UObject * Object)
```

[Разбор связанной реализации](symbols-0395.md#sym-394624)

<a id="sym-394632"></a>

## SNiagaraScalabilityContext::UpdateScalabilityContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraScalabilityContext.h, строка 27 · prototype

```
void SNiagaraScalabilityContext::UpdateScalabilityContent()
```

[Разбор связанной реализации](symbols-0395.md#sym-394625)

<a id="sym-394633"></a>

## SNiagaraScalabilityContext::FilterScalabilityProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraScalabilityContext.h, строка 29 · prototype

```
bool SNiagaraScalabilityContext::FilterScalabilityProperties(const FPropertyAndParent & InPropertyAndParent) const
```

[Разбор связанной реализации](symbols-0395.md#sym-394626)

<a id="sym-394634"></a>

## FNiagaraEmptyPlatformCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraSystemResolvedScalabilitySettings.cpp, строка 40 · prototype

```
TSharedRef<IPropertyTypeCustomization> FNiagaraEmptyPlatformCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0395.md#sym-394637)

<a id="sym-394635"></a>

## FNiagaraEmptyPlatformCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraSystemResolvedScalabilitySettings.cpp, строка 42 · prototype

```
void FNiagaraEmptyPlatformCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0395.md#sym-394638)

<a id="sym-394636"></a>

## FNiagaraEmptyPlatformCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraSystemResolvedScalabilitySettings.cpp, строка 44 · prototype

```
void FNiagaraEmptyPlatformCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0395.md#sym-394639)

<a id="sym-394637"></a>

## FNiagaraEmptyPlatformCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraSystemResolvedScalabilitySettings.cpp, строка 48 · function

```
TSharedRef<IPropertyTypeCustomization> FNiagaraEmptyPlatformCustomization::MakeInstance()
```

AST · строки 48–51

```
50 Возвращает MakeShared<FNiagaraEmptyPlatformCustomization>()
```

<a id="sym-394638"></a>

## FNiagaraEmptyPlatformCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraSystemResolvedScalabilitySettings.cpp, строка 53 · function

```
void FNiagaraEmptyPlatformCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 53–56

```
55 Пустое тело функции.
```

<a id="sym-394639"></a>

## FNiagaraEmptyPlatformCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraSystemResolvedScalabilitySettings.cpp, строка 58 · function

```
void FNiagaraEmptyPlatformCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 58–61

```
60 Пустое тело функции.
```

<a id="sym-394640"></a>

## IsEmitterScalabilityValueOverridden

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraSystemResolvedScalabilitySettings.cpp, строка 63 · function

```
bool IsEmitterScalabilityValueOverridden(FName PropertyName,const FNiagaraEmitterScalabilityOverride & ActiveOverrides)
```

AST · строки 63–73

```
65 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FNiagaraEmitterScalabilityOverride, SpawnCountScale))
67   Возвращает ActiveOverrides.bOverrideSpawnCountScale
71 Вызывает check(false)
72 Возвращает false
```

<a id="sym-394641"></a>

## IsSystemScalabilityValueOverridden

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraSystemResolvedScalabilitySettings.cpp, строка 75 · function

```
bool IsSystemScalabilityValueOverridden(FName PropertyName,const FNiagaraSystemScalabilityOverride & ActiveOverrides)
```

AST · строки 75–110

```
77 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FNiagaraSystemScalabilitySettings, MaxDistance))
79   Возвращает ActiveOverrides.bOverrideDistanceSettings
81 Иначе
81   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FNiagaraSystemScalabilitySettings, MaxInstances))
83     Возвращает ActiveOverrides.bOverrideInstanceCountSettings
85   Иначе
85     Если (PropertyName == GET_MEMBER_NAME_CHECKED(FNiagaraSystemScalabilitySettings, MaxSystemInstances))
87       Возвращает ActiveOverrides.bOverridePerSystemInstanceCountSettings
89     Иначе
89       Если (PropertyName == GET_MEMBER_NAME_CHECKED(FNiagaraSystemScalabilitySettings, VisibilityCulling))
91         Возвращает ActiveOverrides.bOverrideVisibilitySettings
94       Иначе
94         Если (PropertyName == GET_MEMBER_NAME_CHECKED(FNiagaraSystemScalabilitySettings, CullProxyMode))
96           Возвращает ActiveOverrides.bOverrideCullProxySettings
98         Иначе
98           Если (PropertyName == GET_MEMBER_NAME_CHECKED(FNiagaraSystemScalabilitySettings, MaxSystemProxies))
100             Возвращает ActiveOverrides.bOverrideCullProxySettings
102           Иначе
102             Если (PropertyName == GET_MEMBER_NAME_CHECKED(FNiagaraSystemScalabilitySettings, BudgetScaling))
104               Возвращает ActiveOverrides.bOverrideGlobalBudgetScalingSettings
108 Вызывает check(false)
109 Возвращает false
```

<a id="sym-394642"></a>

## SScalabilityResolvedRow::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraSystemResolvedScalabilitySettings.cpp, строка 112 · function

```
void SScalabilityResolvedRow::Construct(const FArguments & InArgs,TSharedRef<FScalabilityRowData> InScalabilityRowData,const TSharedRef<STableViewBase> & OwnerTableView,const TSharedRef<SNiagaraSystemResolvedScalabilitySettings> & InParentWidget)
```

AST · строки 112–120

```
114 Записывает в ScalabilityRowData значение InScalabilityRowData
115 Записывает в ParentWidget значение InParentWidget
117 Объявляет — auto Args = FSuperRowType::FArguments() .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("SceneOutliner.TableViewRow"));
119 Вызывает SMultiColumnTableRow<TSharedPtr<FScalabilityRowData>>::Construct(Args, OwnerTableView)
```

<a id="sym-394643"></a>

## SScalabilityResolvedRow::GenerateWidgetForColumn

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraSystemResolvedScalabilitySettings.cpp, строка 122 · function

```
TSharedRef<SWidget> SScalabilityResolvedRow::GenerateWidgetForColumn(const FName & ColumnId)
```

AST · строки 122–252

```
124 Объявляет — auto IconColorActive = [&](bool bActive) -> FLinearColor { return bActive ? FNiagaraEditorStyle::Get().GetColor("NiagaraEditor.Scalability.System.Feature.Active") : FNiagaraEditorStyle::Get().GetColor("NiagaraEditor.Scalability.System.Feature.Inactive"); };
129 Объявляет — static FNiagaraSystemScalabilityOverride EmptySystemOverride;
130 Объявляет — static FNiagaraEmitterScalabilityOverride EmptyEmitterOverride;
132 Объявляет — const FNiagaraSystemScalabilityOverride* CurrentSystemOverride = &EmptySystemOverride;
133 Объявляет — const FNiagaraEmitterScalabilityOverride* CurrentEmitterOverride = &EmptyEmitterOverride;
135 Объявляет — bool bIsResolvedNodeEditable = ScalabilityRowData->ResolvedTreeNode->CreatePropertyHandle()->IsEditable();
136 Объявляет — bool bIsDefaultNodeEditable = false;
138 Если (ScalabilityRowData->DefaultTreeNode.IsValid())
140   Записывает в bIsDefaultNodeEditable значение ScalabilityRowData->DefaultTreeNode->CreatePropertyHandle()->IsEditable()
143 Если (UNiagaraSystem* System = Cast<UNiagaraSystem>(ScalabilityRowData->OwningObject))
145   Перебор — for(FNiagaraSystemScalabilityOverride& SystemScalabilityOverride : System->GetScalabilityOverrides().Overrides)
147     Если (ParentWidget.Pin()->GetSystemViewModel()->GetScalabilityViewModel()->IsPlatformActive(SystemScalabilityOverride.Platforms))
149       Записывает в CurrentSystemOverride значение &SystemScalabilityOverride
154 Если (UNiagaraEmitter* Emitter = Cast<UNiagaraEmitter>(ScalabilityRowData->OwningObject))
156   Перебор — for(FNiagaraEmitterScalabilityOverride& EmitterScalabilityOverride : Emitter->GetEmitterData(ScalabilityRowData->OwningObjectVersion)->ScalabilityOverrides.Overrides)
158     Если (ParentWidget.Pin()->GetSystemViewModel()->GetScalabilityViewModel()->IsPlatformActive(EmitterScalabilityOverride.Platforms))
160       Записывает в CurrentEmitterOverride значение &EmitterScalabilityOverride
164 Иначе
164   Если (UNiagaraStatelessEmitter* StatelessEmitter = Cast<UNiagaraStatelessEmitter>(ScalabilityRowData->OwningObject))
166     Перебор — for (FNiagaraEmitterScalabilityOverride& EmitterScalabilityOverride : StatelessEmitter->GetScalabilityOverrides().Overrides)
168       Если (ParentWidget.Pin()->GetSystemViewModel()->GetScalabilityViewModel()->IsPlatformActive(EmitterScalabilityOverride.Platforms))
170         Записывает в CurrentEmitterOverride значение &EmitterScalabilityOverride
177 Объявляет — bool bIsPropertyOverridden = false;
178 Если (ScalabilityRowData->OwningObject->IsA<UNiagaraEmitter>())
180   Записывает в bIsPropertyOverridden значение IsEmitterScalabilityValueOverridden(ScalabilityRowData->ResolvedTreeNode->GetNodeName(), *CurrentEmitterOverride)
182 Иначе
182   Если (ScalabilityRowData->OwningObject->IsA<UNiagaraSystem>())
184     Записывает в bIsPropertyOverridden значение IsSystemScalabilityValueOverridden(ScalabilityRowData->ResolvedTreeNode->GetNodeName(), *CurrentSystemOverride)
187 Объявляет — TSharedPtr<SWidget> RowContent;
188 Если (ColumnId == ColumnPropertyName)
190   Записывает в RowContent значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock).Text(FText::FromName(ScalabilityRowData->ScalabilityAttribute)).ColorAndOpacity(IconColorActive(bIsPropertyOverridden ? bIsResolvedNodeEditable : bIsDefaultNodeEditable)) ]
197 Иначе
197   Если (ColumnId == ColumnDefaultValue)
199     Если (ScalabilityRowData->DefaultPropertyHandle.IsValid())
201       Объявляет — FText DefaultValueText;
202       Вызывает ScalabilityRowData->DefaultPropertyHandle->GetValueAsDisplayText(DefaultValueText)
203       Записывает в RowContent значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock).Text(DefaultValueText).ColorAndOpacity(IconColorActive(bIsDefaultNodeEditable)) ]
210     Иначе
212       Записывает в RowContent значение SNullWidget::NullWidget
216   Иначе
216     Если (ColumnId == ColumnResolvedValue)
218       Если (bIsPropertyOverridden)
220         Объявляет — FText ResolvedValueText;
221         Вызывает ScalabilityRowData->ResolvedPropertyHandle->GetValueAsDisplayText(ResolvedValueText)
223         Записывает в RowContent значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) .VAlign(VAlign_Center) [ SNew(SImage).Image(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Scalability.System.Feature.Override")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock).Text(ResolvedValueText).ColorAndOpacity(IconColorActive(bIsResolvedNodeEditable)) ]
237       Иначе
239         Записывает в RowContent значение SNullWidget::NullWidget
243     Иначе
243       Если (ColumnId == ColumnLocate)
245         Записывает в RowContent значение SNew(SButton).OnClicked(this, &SScalabilityResolvedRow::NavigateToValue, ScalabilityRowData)
248 Возвращает SNew(SBox).MinDesiredHeight(24.f) [ RowContent.ToSharedRef() ]
```

<a id="sym-394644"></a>

## SScalabilityResolvedRow::GenerateWidgetForColumn::__anon809ccb400102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraSystemResolvedScalabilitySettings.cpp, строка 125 · function

```
FLinearColor SScalabilityResolvedRow::GenerateWidgetForColumn::__anon809ccb400102(bool bActive)
```

Лямбда AST · строки 125–127

```
124 Захват лямбды — [&]
126 Возвращает bActive ? FNiagaraEditorStyle::Get().GetColor("NiagaraEditor.Scalability.System.Feature.Active") : FNiagaraEditorStyle::Get().GetColor("NiagaraEditor.Scalability.System.Feature.Inactive")
```

<a id="sym-394645"></a>

## SScalabilityResolvedRow::NavigateToValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraSystemResolvedScalabilitySettings.cpp, строка 254 · function

```
FReply SScalabilityResolvedRow::NavigateToValue(TSharedPtr<FScalabilityRowData> RowData)
```

AST · строки 254–263

```
256 Если (!RowData.IsValid())
258   Возвращает FReply::Handled()
262 Возвращает FReply::Unhandled()
```

<a id="sym-394646"></a>

## SNiagaraSystemResolvedScalabilitySettings::RebuildWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraSystemResolvedScalabilitySettings.cpp, строка 265 · function

```
void SNiagaraSystemResolvedScalabilitySettings::RebuildWidget()
```

AST · строки 265–380

```
267 Вызывает ResolvedScalabilityContainer->ClearChildren()
269 Объявляет — TArray<UNiagaraStackEntry*> StackEntries;
270 Вызывает SystemViewModel->GetSelectionViewModel()->GetSelectedEntries(StackEntries)
272 Объявляет — UObject* NewSelection = nullptr;
273 Объявляет — FGuid ObjectVersion;
274 Если (StackEntries.Num() == 1)
276   Объявляет — UNiagaraStackEntry* StackEntry = StackEntries[0];
278   Если (StackEntry->IsA(UNiagaraStackEmitterPropertiesGroup::StaticClass()))
280     Объявляет — UNiagaraEmitter* Emitter = Cast<UNiagaraStackEmitterPropertiesGroup>(StackEntry)->GetEmitterViewModel()->GetEmitter().Emitter;
281     Записывает в ObjectVersion значение Cast<UNiagaraStackEmitterPropertiesGroup>(StackEntry)->GetEmitterViewModel()->GetEmitter().Version
282     Записывает в NewSelection значение Emitter
284   Иначе
284     Если (StackEntry->IsA(UNiagaraStackSystemPropertiesGroup::StaticClass()))
286       Записывает в NewSelection значение System.Get()
290 Объявляет — TSet<UNiagaraOverviewNode*> SelectedOverviewNodes;
292 Перебор — for(UObject* SelectedNode : SystemViewModel->GetOverviewGraphViewModel()->GetNodeSelection()->GetSelectedObjectsResolved())
294   Если (UNiagaraOverviewNode* OverviewNode = Cast<UNiagaraOverviewNode>(SelectedNode))
296     Вызывает SelectedOverviewNodes.Add(OverviewNode)
301 Если (NewSelection != nullptr)
303   Если (UNiagaraEmitter* Emitter = Cast<UNiagaraEmitter>(NewSelection))
305     Вызывает Emitter->OnPropertiesChanged().RemoveAll(this)
306     Вызывает Emitter->OnPropertiesChanged().AddSP(this, &SNiagaraSystemResolvedScalabilitySettings::RebuildWidget)
308     Операция — ResolvedScalabilityContainer->AddSlot() .AutoHeight() [ GenerateResolvedScalabilityTable(Emitter, ObjectVersion) ]
314   Если (UNiagaraSystem* NiagaraSystem = Cast<UNiagaraSystem>(NewSelection))
316     Операция — ResolvedScalabilityContainer->AddSlot() .AutoHeight() [ GenerateResolvedScalabilityTable(NiagaraSystem, FGuid()) ]
324 Иначе
324   Если (SelectedOverviewNodes.Num() > 0)
326     Перебор — for(UObject* SelectedNode : SelectedOverviewNodes)
328       Если (UNiagaraOverviewNode* OverviewNode = Cast<UNiagaraOverviewNode>(SelectedNode))
330         Если (FNiagaraEmitterHandle* Handle = OverviewNode->TryGetEmitterHandle())
332           Объявляет — FVersionedNiagaraEmitter VersionedEmitter = Handle->GetInstance();
333           Вызывает VersionedEmitter.Emitter->OnPropertiesChanged().RemoveAll(this)
334           Вызывает VersionedEmitter.Emitter->OnPropertiesChanged().AddSP(this, &SNiagaraSystemResolvedScalabilitySettings::RebuildWidget)
335           Операция — ResolvedScalabilityContainer->AddSlot() .AutoHeight() [ GenerateResolvedScalabilityTable(VersionedEmitter.Emitter, VersionedEmitter.Version) ]
341         Иначе
343           Операция — ResolvedScalabilityContainer->AddSlot() .AutoHeight() [ GenerateResolvedScalabilityTable(OverviewNode->GetOwningSystem(), FGuid()) ]
352   Иначе
354     Операция — ResolvedScalabilityContainer->AddSlot() [ GenerateResolvedScalabilityTable(&SystemViewModel->GetSystem(), FGuid()) ]
359     Перебор — for(const TSharedRef<FNiagaraEmitterHandleViewModel>& EmitterHandleViewModel : SystemViewModel->GetEmitterHandleViewModels())
361       Если (EmitterHandleViewModel->IsValid() == false)
363         Переходит к следующей итерации — continue;
366       Объявляет — FVersionedNiagaraEmitter VersionedEmitter = EmitterHandleViewModel->GetEmitterHandle()->GetInstance();
367       Вызывает VersionedEmitter.Emitter->OnPropertiesChanged().RemoveAll(this)
368       Вызывает VersionedEmitter.Emitter->OnPropertiesChanged().AddSP(this, &SNiagaraSystemResolvedScalabilitySettings::RebuildWidget)
369       Операция — ResolvedScalabilityContainer->AddSlot() [ GenerateResolvedScalabilityTable(VersionedEmitter.Emitter, VersionedEmitter.Version) ]
376 Операция — ChildSlot [ ResolvedScalabilityContainer.ToSharedRef() ]
```

<a id="sym-394647"></a>

## SNiagaraSystemResolvedScalabilitySettings::GenerateScalabilityValueRow

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraSystemResolvedScalabilitySettings.cpp, строка 382 · function

```
TSharedRef<ITableRow> SNiagaraSystemResolvedScalabilitySettings::GenerateScalabilityValueRow(TSharedRef<FScalabilityRowData> ScalabilityRowData,const TSharedRef<STableViewBase> & TableViewBase)
```

AST · строки 382–385

```
384 Возвращает SNew(SScalabilityResolvedRow, ScalabilityRowData, TableViewBase, SharedThis(this))
```

<a id="sym-394648"></a>

## SNiagaraSystemResolvedScalabilitySettings::GenerateResolvedScalabilityTable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraSystemResolvedScalabilitySettings.cpp, строка 387 · function

```
TSharedRef<SWidget> SNiagaraSystemResolvedScalabilitySettings::GenerateResolvedScalabilityTable(UObject * Object,const FGuid & Version)
```

AST · строки 387–582

```
389 Объявляет — FString DisplayName = Object->GetName();
391 Объявляет — FPropertyEditorModule& EditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
392 Объявляет — FPropertyRowGeneratorArgs Args;
393 Объявляет — TSharedRef<IPropertyRowGenerator> ResolvedPropertyGenerator = EditorModule.CreatePropertyRowGenerator(Args);
394 Вызывает ResolvedPropertyGenerator->RegisterInstancedCustomPropertyTypeLayout(FName(FNiagaraPlatformSet::StaticStruct()->GetName()), FOnGetPropertyTypeCustomizationInstance::CreateStatic(FNiagaraEmptyPlatformCustomization::MakeInstance))
396 Объявляет — TSharedRef<IPropertyRowGenerator> DefaultPropertyGenerator = EditorModule.CreatePropertyRowGenerator(Args);
397 Вызывает DefaultPropertyGenerator->RegisterInstancedCustomPropertyTypeLayout(FName(FNiagaraPlatformSet::StaticStruct()->GetName()), FOnGetPropertyTypeCustomizationInstance::CreateStatic(FNiagaraEmptyPlatformCustomization::MakeInstance))
399 Объявляет — TSharedPtr<FStructOnScope> DefaultValueStruct = nullptr;
400 Объявляет — TSharedPtr<FStructOnScope> ResolvedValueStruct = nullptr;
402 Если (UNiagaraEmitter* Emitter = Cast<UNiagaraEmitter>(Object))
404   Если (UNiagaraEffectType* EffectType = System->GetEffectType())
406     Объявляет — const FNiagaraEmitterScalabilitySettings* DefaultEmitterScalabilitySettings = nullptr;
408     Перебор — for(const FNiagaraEmitterScalabilitySettings& EmitterScalabilitySettings : EffectType->GetEmitterScalabilitySettings().Settings)
411       Если (GetSystemViewModel()->GetScalabilityViewModel()->IsPlatformActive(EmitterScalabilitySettings.Platforms))
413         Записывает в DefaultEmitterScalabilitySettings значение &EmitterScalabilitySettings
417     Если (DefaultEmitterScalabilitySettings != nullptr)
419       Записывает в DefaultValueStruct значение MakeShared<FStructOnScope>(FNiagaraEmitterScalabilitySettings::StaticStruct(), (uint8*) DefaultEmitterScalabilitySettings)
422   Объявляет — const FNiagaraEmitterScalabilitySettings& EmitterScalabilitySettings = Emitter->GetEmitterData(Version)->GetScalabilitySettings();
423   Записывает в ResolvedValueStruct значение MakeShared<FStructOnScope>(FNiagaraEmitterScalabilitySettings::StaticStruct(), (uint8*) &EmitterScalabilitySettings)
425 Иначе
425   Если (UNiagaraSystem* NiagaraSystem = Cast<UNiagaraSystem>(Object))
427     Если (UNiagaraEffectType* EffectType = NiagaraSystem->GetEffectType())
429       Объявляет — const FNiagaraSystemScalabilitySettings* DefaultSystemScalabilitySettings = nullptr;
430       Перебор — for(const FNiagaraSystemScalabilitySettings& SystemScalabilitySettings : EffectType->GetSystemScalabilitySettings().Settings)
433         Если (GetSystemViewModel()->GetScalabilityViewModel()->IsPlatformActive(SystemScalabilitySettings.Platforms))
435           Записывает в DefaultSystemScalabilitySettings значение &SystemScalabilitySettings
439       Если (DefaultSystemScalabilitySettings != nullptr)
441         Записывает в DefaultValueStruct значение MakeShared<FStructOnScope>(FNiagaraSystemScalabilitySettings::StaticStruct(), (uint8*) DefaultSystemScalabilitySettings)
444     Объявляет — const FNiagaraSystemScalabilitySettings& SystemScalabilitySettings = NiagaraSystem->GetScalabilitySettings();
445     Записывает в ResolvedValueStruct значение MakeShared<FStructOnScope>(FNiagaraSystemScalabilitySettings::StaticStruct(), (uint8*) &SystemScalabilitySettings)
448 Вызывает ensure(ResolvedValueStruct.IsValid())
450 Вызывает ResolvedPropertyGenerator->SetStructure(ResolvedValueStruct)
453 Объявляет — TMap<FString, TSharedRef<IDetailTreeNode>> DefaultHandles;
454 Если (DefaultValueStruct.IsValid())
456   Вызывает DefaultPropertyGenerator->SetStructure(DefaultValueStruct)
457   Объявляет — TArray<TSharedRef<IDetailTreeNode>> DefaultTreeNodes = DefaultPropertyGenerator->GetRootTreeNodes();
459   Перебор — for(TSharedRef<IDetailTreeNode> RootNode : DefaultTreeNodes)
461     Если (RootNode->GetNodeName().IsEqual("Scalability"))
463       Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
464       Вызывает RootNode->GetChildren(Children)
466       Перебор — for(const TSharedRef<IDetailTreeNode>& Child : Children)
468         Объявляет — TSharedPtr<IPropertyHandle> ChildPropertyHandle = Child->CreatePropertyHandle();
470         Если (ChildPropertyHandle->HasMetaData("DisplayInScalabilityValuesBar"))
472           Вызывает DefaultHandles.Add(ChildPropertyHandle->GetProperty()->GetName(), Child)
480 Объявляет — TArray<TSharedRef<FScalabilityRowData>> ScalabilityValues;
481 Объявляет — const TArray<TSharedRef<IDetailTreeNode>> RootTreeNodes = ResolvedPropertyGenerator->GetRootTreeNodes();
482 Перебор — for(TSharedRef<IDetailTreeNode> RootNode : RootTreeNodes)
484   Если (RootNode->GetNodeName().IsEqual("Scalability"))
486     Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
487     Вызывает RootNode->GetChildren(Children)
489     Перебор — for(const TSharedRef<IDetailTreeNode>& Child : Children)
491       Объявляет — TSharedPtr<IPropertyHandle> ChildPropertyHandle = Child->CreatePropertyHandle();
493       Если (ChildPropertyHandle->HasMetaData("DisplayInScalabilityValuesBar"))
495         Объявляет — TSharedRef<FScalabilityRowData> ScalabilityValue = MakeShared<FScalabilityRowData>();
496         Записывает в ScalabilityValue->ScalabilityAttribute значение FName(ChildPropertyHandle->GetPropertyDisplayName().ToString())
497         Записывает в ScalabilityValue->ResolvedPropertyHandle значение ChildPropertyHandle.ToSharedRef()
498         Записывает в ScalabilityValue->ResolvedTreeNode значение Child
499         Записывает в ScalabilityValue->OwningObject значение Object
500         Записывает в ScalabilityValue->OwningObjectVersion значение Version
504         Если (DefaultHandles.Contains(ChildPropertyHandle->GetProperty()->GetName()))
506           Записывает в ScalabilityValue->DefaultTreeNode значение DefaultHandles[ChildPropertyHandle->GetProperty()->GetName()]
507           Записывает в ScalabilityValue->DefaultPropertyHandle значение DefaultHandles[ChildPropertyHandle->GetProperty()->GetName()]->CreatePropertyHandle()
512         Вызывает ScalabilityValues.Add(ScalabilityValue)
519 Объявляет — FRequiredInstanceInformation InstanceInfo;
520 Записывает в InstanceInfo.DefaultPropertyRowGenerator значение DefaultPropertyGenerator
521 Записывает в InstanceInfo.ResolvedPropertyRowGenerator значение ResolvedPropertyGenerator
522 Перебор — for (const TSharedRef<FScalabilityRowData>& Value : ScalabilityValues)
524   Вызывает InstanceInfo.ScalabilityValues->Add(Value)
526 Вызывает InstanceInformation.Add(Object, InstanceInfo)
527 Объявляет — const FSlateBrush* AssetIcon = FSlateIconFinder::FindIconBrushForClass(Object->GetClass());
529 Объявляет — TSharedRef<SWidget> Widget = SNew(SExpandableArea) .HeaderContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(3.f) [ SNew(SImage) .Image(AssetIcon) ] + SHorizontalBox::Slot() [ SNew(SInlineEditableTextBlock) .Text(FText::FromString(DisplayName)) .Style(FAppStyle::Get(), "DetailsView.NameTextBlockStyle") .IsReadOnly(true) ] ] .BodyContent() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("Graph.TitleBackground"))) [ SNew(SListView<TSharedRef<FScalabilityRowData>>) .ListItemsSource(InstanceInformation[Object].ScalabilityValues) .OnGenerateRow(this, &SNiagaraSystemResolvedScalabilitySettings::GenerateScalabilityValueRow) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(ColumnPropertyName) .DefaultLabel(LOCTEXT("ScalabilitySettingLabel", "Scalability Setting")) .DefaultTooltip(LOCTEXT("ScalabilitySettingLabelTooltip", "Scalability Settings can be turned on or off and generally can be overridden.")) .FillWidth(0.5f) + SHeaderRow::Column(ColumnDefaultValue) .DefaultLabel(LOCTEXT("ScalabilityDefaultValueLabel", "Default")) .DefaultTooltip(LOCTEXT("ScalabilityDefaultValueLabelTooltip", "Default values come from the effect type assigned to a system.")) .FillWidth(0.2f) + SHeaderRow::Column(ColumnResolvedValue) .DefaultLabel(LOCTEXT("ScalabilityOverrideValueLabel", "Override")) .DefaultTooltip(LOCTEXT("ScalabilityOverrideValueLabelTooltip", "Overrides can be specified in a system or emitter to override an effect type's default scalability settings.")) .FillWidth(0.25f) // @Todo: Add locate functionality. This is involved as the active scalability tab has no functionality yet to select certain rows //+ SHeaderRow::Column(ColumnLocate) // .DefaultLabel(LOCTEXT("ScalabilityLocateValueLabel", "")) // .DefaultTooltip(LOCTEXT("BlueprintWarningBehaviorHeaderTooltip", "Determines what happens when the warning is raised - warnings can be treated more strictly or suppressed entirely")) // .FixedWidth(20.f) ) ] ];
581 Возвращает Widget
```

<a id="sym-394649"></a>

## SNiagaraSystemResolvedScalabilitySettings::~SNiagaraSystemResolvedScalabilitySettings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraSystemResolvedScalabilitySettings.cpp, строка 584 · function

```
SNiagaraSystemResolvedScalabilitySettings::~SNiagaraSystemResolvedScalabilitySettings()
```

AST · строки 584–587

```
586 Вызывает System->OnScalabilityChanged().RemoveAll(this)
```

<a id="sym-394650"></a>

## SNiagaraSystemResolvedScalabilitySettings::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraSystemResolvedScalabilitySettings.cpp, строка 589 · function

```
void SNiagaraSystemResolvedScalabilitySettings::Construct(const FArguments & InArgs,UNiagaraSystem & InSystem,TSharedPtr<FNiagaraSystemViewModel> InSystemViewModel)
```

AST · строки 589–601

```
591 Записывает в System значение &InSystem
592 Записывает в SystemViewModel значение InSystemViewModel
594 Записывает в ResolvedScalabilityContainer значение SNew(SVerticalBox)
596 Вызывает SystemViewModel->GetOverviewGraphViewModel()->GetNodeSelection()->OnSelectedObjectsChanged().AddSP(this, &SNiagaraSystemResolvedScalabilitySettings::RebuildWidget)
597 Вызывает SystemViewModel->GetSelectionViewModel()->OnEntrySelectionChanged().AddSP(this, &SNiagaraSystemResolvedScalabilitySettings::RebuildWidget)
598 Вызывает System->OnScalabilityChanged().AddSP(this, &SNiagaraSystemResolvedScalabilitySettings::RebuildWidget)
600 Вызывает RebuildWidget()
```

<a id="sym-394651"></a>

## SScalabilityResolvedRow::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraSystemResolvedScalabilitySettings.h, строка 30 · function

```
SScalabilityResolvedRow::SLATE_BEGIN_ARGS(SScalabilityResolvedRow)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-394652"></a>

## SScalabilityResolvedRow::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraSystemResolvedScalabilitySettings.h, строка 31 · prototype

```
SScalabilityResolvedRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-394653"></a>

## SScalabilityResolvedRow::GenerateWidgetForColumn

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraSystemResolvedScalabilitySettings.h, строка 36 · prototype

```
TSharedRef<SWidget> SScalabilityResolvedRow::GenerateWidgetForColumn(const FName & ColumnId)
```

[Разбор связанной реализации](symbols-0395.md#sym-394643)

Комментарий исходника

```
SMultiColumnTableRow interface
```

<a id="sym-394654"></a>

## SScalabilityResolvedRow::NavigateToValue

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraSystemResolvedScalabilitySettings.h, строка 38 · prototype

```
FReply SScalabilityResolvedRow::NavigateToValue(TSharedPtr<FScalabilityRowData> RowData)
```

[Разбор связанной реализации](symbols-0395.md#sym-394645)

<a id="sym-394655"></a>

## SNiagaraSystemResolvedScalabilitySettings::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraSystemResolvedScalabilitySettings.h, строка 54 · function

```
SNiagaraSystemResolvedScalabilitySettings::SLATE_BEGIN_ARGS(SNiagaraSystemResolvedScalabilitySettings)
```

AST · строки 54–55

```
55 Пустое тело функции.
```

<a id="sym-394656"></a>

## SNiagaraSystemResolvedScalabilitySettings::~SNiagaraSystemResolvedScalabilitySettings

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraSystemResolvedScalabilitySettings.h, строка 58 · prototype

```
SLATE_END_ARGS () SNiagaraSystemResolvedScalabilitySettings::~SNiagaraSystemResolvedScalabilitySettings()
```

Реализация для этой записи пока не установлена.

<a id="sym-394657"></a>

## SNiagaraSystemResolvedScalabilitySettings::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraSystemResolvedScalabilitySettings.h, строка 60 · prototype

```
void SNiagaraSystemResolvedScalabilitySettings::Construct(const FArguments & InArgs,UNiagaraSystem & InSystem,TSharedPtr<FNiagaraSystemViewModel> SystemViewModel)
```

[Разбор связанной реализации](symbols-0395.md#sym-394650)

<a id="sym-394658"></a>

## SNiagaraSystemResolvedScalabilitySettings::RebuildWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraSystemResolvedScalabilitySettings.h, строка 61 · prototype

```
void SNiagaraSystemResolvedScalabilitySettings::RebuildWidget()
```

[Разбор связанной реализации](symbols-0395.md#sym-394646)

<a id="sym-394659"></a>

## SNiagaraSystemResolvedScalabilitySettings::GetSystemViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraSystemResolvedScalabilitySettings.h, строка 62 · function

```
TSharedPtr<FNiagaraSystemViewModel> SNiagaraSystemResolvedScalabilitySettings::GetSystemViewModel()
```

AST · строки 62–62

```
62 Возвращает SystemViewModel
```

<a id="sym-394660"></a>

## SNiagaraSystemResolvedScalabilitySettings::GenerateResolvedScalabilityTable

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraSystemResolvedScalabilitySettings.h, строка 71 · prototype

```
TSharedRef<SWidget> SNiagaraSystemResolvedScalabilitySettings::GenerateResolvedScalabilityTable(UObject * Object,const FGuid & Version)
```

[Разбор связанной реализации](symbols-0395.md#sym-394648)

Комментарий исходника

```
Generates an expandable widget for an emitter or system
```

<a id="sym-394661"></a>

## SNiagaraSystemResolvedScalabilitySettings::GenerateScalabilityValueRow

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Scalability/SNiagaraSystemResolvedScalabilitySettings.h, строка 73 · prototype

```
TSharedRef<ITableRow> SNiagaraSystemResolvedScalabilitySettings::GenerateScalabilityValueRow(TSharedRef<FScalabilityRowData> ScalabilityRowData,const TSharedRef<class STableViewBase> & TableViewBase)
```

[Разбор связанной реализации](symbols-0395.md#sym-394647)

<a id="sym-394662"></a>

## FModuleWizardPage::GetContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Wizard/SNiagaraModuleWizard.cpp, строка 21 · function

```
TSharedRef<SWidget> FModuleWizardPage::GetContent()
```

AST · строки 21–24

```
23 Возвращает SNullWidget::NullWidget
```

<a id="sym-394663"></a>

## FModuleWizardPage::RefreshContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Wizard/SNiagaraModuleWizard.cpp, строка 26 · function

```
void FModuleWizardPage::RefreshContent()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-394664"></a>

## FModuleWizardModel::GetModulesToCreate

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Wizard/SNiagaraModuleWizard.cpp, строка 30 · function

```
TArray<FModuleWizardModel::FModuleCreationEntry> FModuleWizardModel::GetModulesToCreate(UNiagaraNodeOutput * ProvidedOutputNode,int32 ProvidedTargetIndex,TSharedPtr<FNiagaraSystemViewModel> SystemModel,TSharedPtr<FNiagaraEmitterViewModel> EmitterViewModel)
```

AST · строки 30–35

```
32 Объявляет — TArray<FModuleCreationEntry> Result;
33 Вызывает Result.Add({ProvidedOutputNode, ProvidedTargetIndex})
34 Возвращает Result
```

<a id="sym-394665"></a>

## FModuleWizardModel::GenerateNewModuleContent

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Wizard/SNiagaraModuleWizard.cpp, строка 37 · function

```
void FModuleWizardModel::GenerateNewModuleContent(TSharedPtr<FNiagaraScratchPadScriptViewModel> ScratchPadScriptViewModel,const TArray<const UNiagaraNodeFunctionCall * > & PreviouslyCreatedModules)
```

AST · строки 37–40

```
39 Вызывает ScratchPadScriptViewModel->SetScriptName(FText::FromString(TEXT("Read")))
```

<a id="sym-394666"></a>

## FModuleWizardModel::UpdateModuleInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Wizard/SNiagaraModuleWizard.cpp, строка 42 · function

```
bool FModuleWizardModel::UpdateModuleInputs(UNiagaraClipboardContent * NewModule,const TArray<const UNiagaraNodeFunctionCall * > & PreviouslyCreatedModules)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–45

```
44 Возвращает false
```

<a id="sym-394667"></a>

## SNiagaraModuleWizard::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Wizard/SNiagaraModuleWizard.cpp, строка 47 · function

```
void SNiagaraModuleWizard::Construct(const FArguments & InArgs,TSharedRef<FModuleWizardModel> InModel)
```

AST · строки 47–79

```
49 Записывает в Model значение InModel
50 Записывает в OnCreateModule значение InArgs._OnCreateModule
52 Объявляет — SWizard::FArguments SuperArgs;
53 Вызывает SuperArgs .ShowPageList(false) .ShowBreadcrumbs(true) .ShowPageTitle(false) .FinishButtonText(LOCTEXT("FinishButtonLabel", "Create Module")) .FinishButtonToolTip(LOCTEXT("FinishButtonTooltip", "Create the module and close the wizard")) .OnFinished(this, &SNiagaraModuleWizard::OnFinished) .OnCanceled(this, &SNiagaraModuleWizard::CloseContainingWindow) .CanFinish(this, &SNiagaraModuleWizard::CanFinish)
63 Цикл — for (int i = 0; i < Model->Pages.Num(); i++)
65   Объявляет — TSharedRef<FModuleWizardPage> Page = Model->Pages[i];
66   Объявляет — FWizardPage::FArguments PageArgs = SWizard::Page() .CanShow_Lambda([this, Index = i]() { return Index == 0 ? true : Model->Pages[Index - 1]->CanGoToNextPage(); }) .OnEnter(Page, &FModuleWizardPage::RefreshContent) .Name(Page->Name) [ Page->GetContent() ];
76   Вызывает SuperArgs.Slots.Add(new FWizardPage(PageArgs))
78 Вызывает SWizard::Construct(SuperArgs)
```

<a id="sym-394668"></a>

## SNiagaraModuleWizard::Construct::__anonb9f7968c0102

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Wizard/SNiagaraModuleWizard.cpp, строка 68 · function

```
SNiagaraModuleWizard::Construct::__anonb9f7968c0102()
```

Лямбда AST · строки 68–70

```
67 Захват лямбды — [this, Index = i]
69 Возвращает Index == 0 ? true : Model->Pages[Index - 1]->CanGoToNextPage()
```

<a id="sym-394669"></a>

## SNiagaraModuleWizard::AddModulesToStack

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Wizard/SNiagaraModuleWizard.cpp, строка 81 · function

```
TArray<const UNiagaraNodeFunctionCall * > SNiagaraModuleWizard::AddModulesToStack(TSharedPtr<FNiagaraSystemViewModel> SystemViewModel,UNiagaraNodeOutput * OutputNode,int32 TargetIndex,TSharedPtr<FNiagaraEmitterViewModel> EmitterViewModel,UNiagaraStackEditorData * StackEditorData)
```

AST · строки 81–131

```
84 Объявляет — TArray<const UNiagaraNodeFunctionCall*> CreatedModules;
85 Объявляет — TArray<FModuleWizardModel::FModuleCreationEntry> TargetModules = Model->GetModulesToCreate(OutputNode, TargetIndex, SystemViewModel, EmitterViewModel);
86 Перебор — for (const FModuleWizardModel::FModuleCreationEntry& Module : TargetModules)
88   Вызывает check(Module.OutputNode)
89   Объявляет — TSharedPtr<FNiagaraScratchPadScriptViewModel> ScratchPadScriptViewModel = SystemViewModel->GetScriptScratchPadViewModel()->CreateNewScript(ENiagaraScriptUsage::Module, Module.OutputNode->GetUsage(), FNiagaraTypeDefinition());
90   Если (!ScratchPadScriptViewModel.IsValid())
92     Возвращает CreatedModules
94   Вызывает Model->GenerateNewModuleContent(ScratchPadScriptViewModel, CreatedModules)
95   Объявляет — UNiagaraNodeFunctionCall* NewModule = FNiagaraStackGraphUtilities::AddScriptModuleToStack(ScratchPadScriptViewModel->GetOriginalScript(), *Module.OutputNode, Module.TargetIndex);
100   Объявляет — UNiagaraStackScriptHierarchyRoot* FunctionHierarchyRoot = NewObject<UNiagaraStackScriptHierarchyRoot>(GetTransientPackage());
101   Объявляет — UNiagaraStackEntry::FRequiredEntryData RequiredEntryData(SystemViewModel.ToSharedRef(), EmitterViewModel, NAME_None, NAME_None, *StackEditorData);
102   Вызывает FunctionHierarchyRoot->Initialize(RequiredEntryData, *NewModule, *NewModule, FString())
103   Вызывает FunctionHierarchyRoot->RefreshChildren()
106   Объявляет — TArray<UNiagaraStackFunctionInput*> StackFunctionInputs;
107   Вызывает FunctionHierarchyRoot->GetUnfilteredChildrenOfType(StackFunctionInputs, true)
108   Перебор — for (UNiagaraStackFunctionInput* StackFunctionInput : StackFunctionInputs)
110     Если (StackFunctionInput != nullptr && StackFunctionInput->CanReset())
112       Вызывает StackFunctionInput->Reset()
117   Объявляет — UNiagaraClipboardContent* ModuleInputs = UNiagaraClipboardContent::Create();
118   Вызывает FunctionHierarchyRoot->ToClipboardFunctionInputs(ModuleInputs, MutableView(ModuleInputs->FunctionInputs))
119   Если (Model->UpdateModuleInputs(ModuleInputs, CreatedModules))
121     Вызывает FunctionHierarchyRoot->SetValuesFromClipboardFunctionInputs(ModuleInputs->FunctionInputs)
123   Вызывает FunctionHierarchyRoot->Finalize()
124   Вызывает FunctionHierarchyRoot->ConditionalBeginDestroy()
125   Вызывает SystemViewModel->NotifyDataObjectChanged(TArray<UObject*>(), ENiagaraDataObjectChange::Unknown)
127   Вызывает FNiagaraStackGraphUtilities::RelayoutGraph(*OutputNode->GetGraph())
128   Вызывает CreatedModules.Add(NewModule)
130 Возвращает CreatedModules
```

<a id="sym-394670"></a>

## SNiagaraModuleWizard::CanFinish

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Wizard/SNiagaraModuleWizard.cpp, строка 133 · function

```
bool SNiagaraModuleWizard::CanFinish() const
```

AST · строки 133–143

```
135 Перебор — for (TSharedRef<FModuleWizardPage> Page : Model->Pages)
137   Если (!Page->CanCompleteWizard())
139     Возвращает false
142 Возвращает true
```

<a id="sym-394671"></a>

## SNiagaraModuleWizard::OnFinished

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Wizard/SNiagaraModuleWizard.cpp, строка 145 · function

```
void SNiagaraModuleWizard::OnFinished()
```

AST · строки 145–157

```
147 Если (Model.IsValid())
149   Перебор — for (TSharedRef<FModuleWizardPage> Page : Model->Pages)
151     Вызывает Page->RefreshContent()
154 Вызывает OnCreateModule.ExecuteIfBound()
156 Вызывает CloseContainingWindow()
```

<a id="sym-394672"></a>

## SNiagaraModuleWizard::CloseContainingWindow

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Wizard/SNiagaraModuleWizard.cpp, строка 159 · function

```
void SNiagaraModuleWizard::CloseContainingWindow()
```

AST · строки 159–166

```
161 Объявляет — TSharedPtr<SWindow> ContainingWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
162 Если (ContainingWindow.IsValid())
164   Вызывает ContainingWindow->RequestDestroyWindow()
```

<a id="sym-394673"></a>

## Utilities::AddReadParameterPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Wizard/SNiagaraModuleWizard.cpp, строка 169 · function

```
UEdGraphPin * Utilities::AddReadParameterPin(const FNiagaraTypeDefinition & Type,const FName & Name,UNiagaraNodeParameterMapGet * MapGetNode)
```

AST · строки 169–174

```
171 Объявляет — UEdGraphPin* Pin = MapGetNode->AddParameterPin(FNiagaraVariable(Type, Name), EGPD_Output);
172 Вызывает MapGetNode->CancelEditablePinName(FText::GetEmpty(), Pin)
173 Возвращает Pin
```

<a id="sym-394674"></a>

## Utilities::AddWriteParameterPin

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Wizard/SNiagaraModuleWizard.cpp, строка 176 · function

```
UEdGraphPin * Utilities::AddWriteParameterPin(const FNiagaraTypeDefinition & Type,const FName & Name,UNiagaraNodeParameterMapSet * MapSetNode)
```

AST · строки 176–181

```
178 Объявляет — UEdGraphPin* Pin = MapSetNode->AddParameterPin(FNiagaraVariable(Type, Name), EGPD_Input);
179 Вызывает MapSetNode->CancelEditablePinName(FText::GetEmpty(), Pin)
180 Возвращает Pin
```

<a id="sym-394675"></a>

## Utilities::CreateDetailsView

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Wizard/SNiagaraModuleWizard.cpp, строка 183 · function

```
TSharedRef<IDetailsView> Utilities::CreateDetailsView()
```

AST · строки 183–193

```
185 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
186 Объявляет — FDetailsViewArgs DetailsViewArgs;
187 Записывает в DetailsViewArgs.bAllowSearch значение false
188 Записывает в DetailsViewArgs.bHideSelectionTip значение true
189 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
190 Записывает в DetailsViewArgs.bShowObjectLabel значение false
192 Возвращает PropertyModule.CreateDetailView(DetailsViewArgs)
```

<a id="sym-394676"></a>

## Utilities::CreateDataInterfaceFunctionNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Wizard/SNiagaraModuleWizard.cpp, строка 195 · function

```
UNiagaraNodeFunctionCall * Utilities::CreateDataInterfaceFunctionNode(const TSubclassOf<UNiagaraDataInterface> & DataInterfaceClass,const FName & FunctionName,UNiagaraGraph * Graph)
```

AST · строки 195–216

```
197 Объявляет — UNiagaraDataInterface* DataInterfaceCDO = DataInterfaceClass.GetDefaultObject();
198 Объявляет — TArray<FNiagaraFunctionSignature> Functions;
199 Вызывает DataInterfaceCDO->GetFunctionSignatures(Functions)
200 Перебор — for (FNiagaraFunctionSignature& Sig : Functions)
202   Если (Sig.Name == FunctionName)
204     Объявляет — UNiagaraNodeFunctionCall* FuncNode = NewObject<UNiagaraNodeFunctionCall>(Graph);
205     Записывает в FuncNode->Signature значение Sig
206     Вызывает FuncNode->SetFlags(RF_Transactional)
207     Вызывает Graph->AddNode(FuncNode, false, false)
209     Вызывает FuncNode->CreateNewGuid()
210     Вызывает FuncNode->PostPlacedNewNode()
211     Вызывает FuncNode->AllocateDefaultPins()
212     Возвращает FuncNode
215 Возвращает nullptr
```

<a id="sym-394677"></a>

## Utilities::CreateFunctionCallNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Wizard/SNiagaraModuleWizard.cpp, строка 218 · function

```
UNiagaraNodeFunctionCall * Utilities::CreateFunctionCallNode(UNiagaraScript * FunctionScript,UNiagaraGraph * Graph)
```

AST · строки 218–234

```
220 Если (FunctionScript)
222   Объявляет — UNiagaraNodeFunctionCall* FuncNode = NewObject<UNiagaraNodeFunctionCall>(Graph);
223   Записывает в FuncNode->FunctionScript значение FunctionScript
224   Записывает в FuncNode->SelectedScriptVersion значение FunctionScript->GetExposedVersion().VersionGuid
225   Вызывает FuncNode->SetFlags(RF_Transactional)
226   Вызывает Graph->AddNode(FuncNode, false, false)
228   Вызывает FuncNode->CreateNewGuid()
229   Вызывает FuncNode->PostPlacedNewNode()
230   Вызывает FuncNode->AllocateDefaultPins()
231   Возвращает FuncNode
233 Возвращает nullptr
```

<a id="sym-394678"></a>

## Utilities::CreateOpNode

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Wizard/SNiagaraModuleWizard.cpp, строка 236 · function

```
UNiagaraNodeOp * Utilities::CreateOpNode(const FName & OpName,UNiagaraGraph * Graph)
```

AST · строки 236–246

```
238 Объявляет — UNiagaraNodeOp* NewOpNode = NewObject<UNiagaraNodeOp>(Graph);
239 Записывает в NewOpNode->OpName значение OpName
240 Вызывает NewOpNode->SetFlags(RF_Transactional)
241 Вызывает Graph->AddNode(NewOpNode, false, false)
242 Вызывает NewOpNode->CreateNewGuid()
243 Вызывает NewOpNode->PostPlacedNewNode()
244 Вызывает NewOpNode->AllocateDefaultPins()
245 Возвращает NewOpNode
```

<a id="sym-394679"></a>

## Utilities::SetDefaultBinding

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Wizard/SNiagaraModuleWizard.cpp, строка 248 · function

```
void Utilities::SetDefaultBinding(UNiagaraGraph * Graph,const FName & VarName,const FName & DefaultBinding)
```

AST · строки 248–256

```
250 Если (UNiagaraScriptVariable* ScriptVariable = Graph->GetScriptVariable(VarName))
252   Записывает в ScriptVariable->DefaultMode значение ENiagaraDefaultMode::Binding
253   Вызывает ScriptVariable->DefaultBinding.SetName(DefaultBinding)
254   Вызывает Graph->ScriptVariableChanged(ScriptVariable->Variable)
```

<a id="sym-394680"></a>

## Utilities::SetTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Private/Widgets/Wizard/SNiagaraModuleWizard.cpp, строка 258 · function

```
void Utilities::SetTooltip(UNiagaraGraph * Graph,const FName & VarName,const FText & Tooltip)
```

AST · строки 258–268

```
260 Если (Graph)
262   Если (UNiagaraScriptVariable* ScriptVariable = Graph->GetScriptVariable(VarName))
264     Записывает в ScriptVariable->Metadata.Description значение Tooltip
265     Вызывает Graph->ScriptVariableChanged(ScriptVariable->Variable)
```

<a id="sym-394681"></a>

## UActorFactoryNiagara::PostSpawnActor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ActorFactoryNiagara.h, строка 20 · prototype

```
void UActorFactoryNiagara::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0384.md#sym-383193)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-394682"></a>

## UActorFactoryNiagara::CanCreateActorFrom

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ActorFactoryNiagara.h, строка 21 · prototype

```
bool UActorFactoryNiagara::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0384.md#sym-383192)

<a id="sym-394683"></a>

## UActorFactoryNiagara::GetAssetFromActorInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Public/ActorFactoryNiagara.h, строка 22 · prototype

```
UObject * UActorFactoryNiagara::GetAssetFromActorInstance(AActor * ActorInstance)
```

[Разбор связанной реализации](symbols-0384.md#sym-383194)

<a id="sym-394684"></a>

## UNiagaraDumpByteCodeCommandlet::Main

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Commandlets/NiagaraDumpBytecodeCommandlet.h, строка 18 · prototype

```
int32 UNiagaraDumpByteCodeCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-0381.md#sym-380634)

<a id="sym-394685"></a>

## UNiagaraDumpByteCodeCommandlet::ProcessNiagaraScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Commandlets/NiagaraDumpBytecodeCommandlet.h, строка 45 · prototype

```
void UNiagaraDumpByteCodeCommandlet::ProcessNiagaraScripts()
```

[Разбор связанной реализации](symbols-0381.md#sym-380640)

<a id="sym-394686"></a>

## UNiagaraDumpByteCodeCommandlet::ProcessBatch

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Commandlets/NiagaraDumpBytecodeCommandlet.h, строка 46 · prototype

```
void UNiagaraDumpByteCodeCommandlet::ProcessBatch(TArray<FAssetData> & BatchAssets)
```

[Разбор связанной реализации](symbols-0381.md#sym-380635)

<a id="sym-394687"></a>

## UNiagaraDumpByteCodeCommandlet::DumpByteCode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Commandlets/NiagaraDumpBytecodeCommandlet.h, строка 47 · prototype

```
void UNiagaraDumpByteCodeCommandlet::DumpByteCode(const UNiagaraScript * Script,const FString & PathName,const FString & HashName,const FString & FilePath)
```

[Разбор связанной реализации](symbols-0381.md#sym-380643)

<a id="sym-394688"></a>

## UNiagaraDumpByteCodeCommandlet::DumpShaderScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Commandlets/NiagaraDumpBytecodeCommandlet.h, строка 48 · prototype

```
void UNiagaraDumpByteCodeCommandlet::DumpShaderScript(const UNiagaraScript * GPUComputeScript,const FString & PathName,const FString & HashName,const FString & FilePath)
```

[Разбор связанной реализации](symbols-0381.md#sym-380644)

<a id="sym-394689"></a>

## UNiagaraDumpModuleInfoCommandlet::Main

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Commandlets/NiagaraDumpModuleInfoCommandlet.h, строка 17 · prototype

```
int32 UNiagaraDumpModuleInfoCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-0381.md#sym-380648)

<a id="sym-394690"></a>

## UNiagaraDumpModuleInfoCommandlet::ProcessNiagaraScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Commandlets/NiagaraDumpModuleInfoCommandlet.h, строка 29 · prototype

```
void UNiagaraDumpModuleInfoCommandlet::ProcessNiagaraScripts()
```

[Разбор связанной реализации](symbols-0381.md#sym-380651)

<a id="sym-394691"></a>

## UNiagaraDumpModuleInfoCommandlet::ProcessNiagaraParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Commandlets/NiagaraDumpModuleInfoCommandlet.h, строка 30 · prototype

```
void UNiagaraDumpModuleInfoCommandlet::ProcessNiagaraParameterDefinitions()
```

[Разбор связанной реализации](symbols-0381.md#sym-380649)

<a id="sym-394692"></a>

## UNiagaraScriptValidationCommandlet::Main

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Commandlets/NiagaraScriptValidationCommandlet.h, строка 17 · prototype

```
int32 UNiagaraScriptValidationCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-0381.md#sym-380655)

<a id="sym-394693"></a>

## UNiagaraScriptValidationCommandlet::ProcessNiagaraScripts

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Commandlets/NiagaraScriptValidationCommandlet.h, строка 29 · prototype

```
void UNiagaraScriptValidationCommandlet::ProcessNiagaraScripts()
```

[Разбор связанной реализации](symbols-0381.md#sym-380656)

<a id="sym-394694"></a>

## UNiagaraStatelessAuditCommandlet::Main

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Commandlets/NiagaraStatelessAuditCommandlet.h, строка 30 · prototype

```
int32 UNiagaraStatelessAuditCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-0381.md#sym-380661)

<a id="sym-394695"></a>

## UNiagaraStatelessAuditCommandlet::ParseParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Commandlets/NiagaraStatelessAuditCommandlet.h, строка 33 · prototype

```
void UNiagaraStatelessAuditCommandlet::ParseParameters(const FString & Params)
```

[Разбор связанной реализации](symbols-0381.md#sym-380662)

<a id="sym-394696"></a>

## UNiagaraStatelessAuditCommandlet::ProcessSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Commandlets/NiagaraStatelessAuditCommandlet.h, строка 34 · prototype

```
void UNiagaraStatelessAuditCommandlet::ProcessSystem(UNiagaraSystem * NiagaraSystem)
```

[Разбор связанной реализации](symbols-0381.md#sym-380663)

<a id="sym-394697"></a>

## UNiagaraStatelessAuditCommandlet::WriteResults

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Commandlets/NiagaraStatelessAuditCommandlet.h, строка 35 · prototype

```
void UNiagaraStatelessAuditCommandlet::WriteResults() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380664)

<a id="sym-394698"></a>

## UNiagaraStatelessAuditCommandlet::GetOutputFile

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Commandlets/NiagaraStatelessAuditCommandlet.h, строка 37 · prototype

```
TUniquePtr<FArchive> UNiagaraStatelessAuditCommandlet::GetOutputFile(const TCHAR * Filename) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380665)

<a id="sym-394699"></a>

## UNiagaraSystemAuditCommandlet::Main

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Commandlets/NiagaraSystemAuditCommandlet.h, строка 75 · prototype

```
int32 UNiagaraSystemAuditCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-0381.md#sym-380670)

Комментарий исходника

```
Entry point
```

<a id="sym-394700"></a>

## UNiagaraSystemAuditCommandlet::ProcessNiagaraSystems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Commandlets/NiagaraSystemAuditCommandlet.h, строка 78 · prototype

```
bool UNiagaraSystemAuditCommandlet::ProcessNiagaraSystems()
```

[Разбор связанной реализации](symbols-0381.md#sym-380672)

Комментарий исходника

```
Process all referenced Niagara systems
```

<a id="sym-394701"></a>

## UNiagaraSystemAuditCommandlet::DumpResults

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Commandlets/NiagaraSystemAuditCommandlet.h, строка 81 · prototype

```
void UNiagaraSystemAuditCommandlet::DumpResults()
```

[Разбор связанной реализации](symbols-0381.md#sym-380673)

Комментарий исходника

```
Dump the results of the audit
```

<a id="sym-394702"></a>

## UNiagaraSystemAuditCommandlet::DumpSimpleSet

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Commandlets/NiagaraSystemAuditCommandlet.h, строка 84 · prototype

```
bool UNiagaraSystemAuditCommandlet::DumpSimpleSet(TSet<FString> & InSet,const TCHAR * InShortFilename,const TCHAR * OptionalHeader=nullptr)
```

[Разбор связанной реализации](symbols-0381.md#sym-380674)

Комментарий исходника

```
Generic function to handle dumping values to a CSV file
```

<a id="sym-394703"></a>

## UNiagaraSystemAuditCommandlet::GetOutputFile

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Commandlets/NiagaraSystemAuditCommandlet.h, строка 87 · prototype

```
FArchive * UNiagaraSystemAuditCommandlet::GetOutputFile(const TCHAR * InShortFilename)
```

[Разбор связанной реализации](symbols-0381.md#sym-380675)

Комментарий исходника

```
Gets an archive to write to an output file
```

<a id="sym-394704"></a>

## UNiagaraSystemAuditCommandlet::GetDataInterfaces

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Commandlets/NiagaraSystemAuditCommandlet.h, строка 90 · prototype

```
TArray<class UNiagaraDataInterface * > UNiagaraSystemAuditCommandlet::GetDataInterfaces(class UNiagaraSystem * System)
```

[Разбор связанной реализации](symbols-0381.md#sym-380676)

<a id="sym-394705"></a>

## UNiagaraTraversalCacheAuditCommandlet::Main

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Commandlets/NiagaraTraversalCacheAuditCommandlet.h, строка 22 · prototype

```
int32 UNiagaraTraversalCacheAuditCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-0381.md#sym-380687)

<a id="sym-394706"></a>

## UNiagaraTraversalCacheAuditCommandlet::FAuditResultFunctionData::CountDifferences

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Commandlets/NiagaraTraversalCacheAuditCommandlet.h, строка 64 · prototype

```
int32 UNiagaraTraversalCacheAuditCommandlet::FAuditResultFunctionData::CountDifferences() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380683)

<a id="sym-394707"></a>

## UNiagaraTraversalCacheAuditCommandlet::FAuditResultScriptData::CountDifferences

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Commandlets/NiagaraTraversalCacheAuditCommandlet.h, строка 72 · prototype

```
int32 UNiagaraTraversalCacheAuditCommandlet::FAuditResultScriptData::CountDifferences() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380684)

<a id="sym-394708"></a>

## UNiagaraTraversalCacheAuditCommandlet::FAuditResultSystemData::CountDifferences

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Commandlets/NiagaraTraversalCacheAuditCommandlet.h, строка 79 · prototype

```
int32 UNiagaraTraversalCacheAuditCommandlet::FAuditResultSystemData::CountDifferences() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380685)

<a id="sym-394709"></a>

## UNiagaraTraversalCacheAuditCommandlet::GatherAllSystemPaths

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Commandlets/NiagaraTraversalCacheAuditCommandlet.h, строка 88 · prototype

```
void UNiagaraTraversalCacheAuditCommandlet::GatherAllSystemPaths(TArray<FString> & OutSystemPaths) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380688)

<a id="sym-394710"></a>

## UNiagaraTraversalCacheAuditCommandlet::CollectFunctionData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Commandlets/NiagaraTraversalCacheAuditCommandlet.h, строка 89 · prototype

```
void UNiagaraTraversalCacheAuditCommandlet::CollectFunctionData(UNiagaraSystem & System,const FNiagaraEmitterHandle * EmitterHandle,UNiagaraScript * Script,TArray<FFunctionData> & OutFunctionDatas) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380689)

<a id="sym-394711"></a>

## UNiagaraTraversalCacheAuditCommandlet::CollectScriptData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Commandlets/NiagaraTraversalCacheAuditCommandlet.h, строка 90 · prototype

```
void UNiagaraTraversalCacheAuditCommandlet::CollectScriptData(UNiagaraSystem * System,const FNiagaraEmitterHandle * EmitterHandle,UNiagaraScript * Script,TArray<FScriptData> & OutScriptDatas) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380690)

<a id="sym-394712"></a>

## UNiagaraTraversalCacheAuditCommandlet::CollectScriptDataForSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Commandlets/NiagaraTraversalCacheAuditCommandlet.h, строка 91 · prototype

```
void UNiagaraTraversalCacheAuditCommandlet::CollectScriptDataForSystem(FSystemData & SystemData) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380691)

<a id="sym-394713"></a>

## UNiagaraTraversalCacheAuditCommandlet::AuditScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Commandlets/NiagaraTraversalCacheAuditCommandlet.h, строка 92 · prototype

```
void UNiagaraTraversalCacheAuditCommandlet::AuditScript(UNiagaraSystem & AuditSystem,FScriptData & AuditScriptData,TArray<FAuditResultScriptData> & OutScriptResults) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380692)

<a id="sym-394714"></a>

## UNiagaraTraversalCacheAuditCommandlet::LogSystemResult

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Commandlets/NiagaraTraversalCacheAuditCommandlet.h, строка 93 · prototype

```
void UNiagaraTraversalCacheAuditCommandlet::LogSystemResult(const FAuditResultSystemData & SystemResult,int32 SystemResultIndex) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380698)

<a id="sym-394715"></a>

## UNiagaraTraversalCacheAuditCommandlet::AuditSystems

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Commandlets/NiagaraTraversalCacheAuditCommandlet.h, строка 94 · prototype

```
void UNiagaraTraversalCacheAuditCommandlet::AuditSystems(const TArray<FString> & SystemPaths,FAuditResults & Results) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380699)

<a id="sym-394716"></a>

## UNiagaraTraversalCacheAuditCommandlet::WriteCSVFile

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Commandlets/NiagaraTraversalCacheAuditCommandlet.h, строка 95 · prototype

```
void UNiagaraTraversalCacheAuditCommandlet::WriteCSVFile(const FAuditResults & Results) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380701)

<a id="sym-394717"></a>

## FNiagaraActionIdentifier::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Config/NiagaraFavoriteActionsConfig.h, строка 22 · function

```
bool FNiagaraActionIdentifier::IsValid() const
```

AST · строки 22–25

```
24 Возвращает Guids.Num() > 0 || Names.Num() > 0
```

<a id="sym-394718"></a>

## FNiagaraActionIdentifier::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Config/NiagaraFavoriteActionsConfig.h, строка 27 · function

```
bool FNiagaraActionIdentifier::operator ==(const FNiagaraActionIdentifier & OtherIdentity) const
```

AST · строки 27–51

```
29 Если (Guids.Num() != OtherIdentity.Guids.Num() || Names.Num() != OtherIdentity.Names.Num())
31   Возвращает false
34 Цикл — for(int32 GuidIndex = 0; GuidIndex < Guids.Num(); GuidIndex++)
36   Если (Guids[GuidIndex] != OtherIdentity.Guids[GuidIndex])
38     Возвращает false
42 Цикл — for(int32 NameIndex = 0; NameIndex < Names.Num(); NameIndex++)
44   Если (!Names[NameIndex].IsEqual(OtherIdentity.Names[NameIndex]))
46     Возвращает false
50 Возвращает true
```

<a id="sym-394719"></a>

## FNiagaraActionIdentifier::operator !=

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Config/NiagaraFavoriteActionsConfig.h, строка 53 · function

```
bool FNiagaraActionIdentifier::operator !=(const FNiagaraActionIdentifier & OtherIdentity) const
```

AST · строки 53–56

```
55 Возвращает !(*this == OtherIdentity)
```

<a id="sym-394720"></a>

## GetTypeHash

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Config/NiagaraFavoriteActionsConfig.h, строка 59 · function

```
uint32 GetTypeHash(const FNiagaraActionIdentifier & Identity)
```

AST · строки 59–74

```
61 Объявляет — uint32 Hash = 0;
63 Перебор — for(const FGuid& Guid : Identity.Guids)
65   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Guid))
68 Перебор — for(const FName& Name : Identity.Names)
70   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Name))
73 Возвращает Hash
```

<a id="sym-394721"></a>

## FNiagaraFavoriteActionsProfile::IsFavorite

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Config/NiagaraFavoriteActionsConfig.h, строка 88 · prototype

```
UE_API bool FNiagaraFavoriteActionsProfile::IsFavorite(FNiagaraFavoritesActionData InAction)
```

[Разбор связанной реализации](symbols-0381.md#sym-380703)

<a id="sym-394722"></a>

## FNiagaraFavoriteActionsProfile::ToggleFavoriteAction

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Config/NiagaraFavoriteActionsConfig.h, строка 89 · prototype

```
UE_API void FNiagaraFavoriteActionsProfile::ToggleFavoriteAction(FNiagaraFavoritesActionData InAction)
```

[Разбор связанной реализации](symbols-0381.md#sym-380704)

<a id="sym-394723"></a>

## UNiagaraFavoriteActionsConfig::HasActionsProfile

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Config/NiagaraFavoriteActionsConfig.h, строка 109 · function

```
bool UNiagaraFavoriteActionsConfig::HasActionsProfile(FName ProfileName) const
```

Возвращает результат Profiles.Contains с аргументами ProfileName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает Profiles.Contains(ProfileName)
```

<a id="sym-394724"></a>

## UNiagaraFavoriteActionsConfig::GetActionsProfile

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Config/NiagaraFavoriteActionsConfig.h, строка 110 · prototype

```
UE_API FNiagaraFavoriteActionsProfile & UNiagaraFavoriteActionsConfig::GetActionsProfile(FName ProfileName)
```

[Разбор связанной реализации](symbols-0381.md#sym-380705)

<a id="sym-394725"></a>

## UNiagaraFavoriteActionsConfig::Get

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Config/NiagaraFavoriteActionsConfig.h, строка 112 · prototype

```
UE_API UNiagaraFavoriteActionsConfig * UNiagaraFavoriteActionsConfig::Get()
```

[Разбор связанной реализации](symbols-0381.md#sym-380706)

<a id="sym-394726"></a>

## UNiagaraFavoriteActionsConfig::Shutdown

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Config/NiagaraFavoriteActionsConfig.h, строка 113 · prototype

```
UE_API void UNiagaraFavoriteActionsConfig::Shutdown()
```

[Разбор связанной реализации](symbols-0381.md#sym-380707)

<a id="sym-394727"></a>

## INiagaraDataInterfaceSimCacheVisualizer::~INiagaraDataInterfaceSimCacheVisualizer

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Customizations/NiagaraDataInterfaceSimCacheVisualizer.h, строка 21 · prototype

```
INiagaraDataInterfaceSimCacheVisualizer::~INiagaraDataInterfaceSimCacheVisualizer()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-394728"></a>

## INiagaraDataInterfaceSimCacheVisualizer::CreateWidgetFor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Customizations/NiagaraDataInterfaceSimCacheVisualizer.h, строка 23 · prototype

```
UE_API TSharedPtr<SWidget> INiagaraDataInterfaceSimCacheVisualizer::CreateWidgetFor(const UObject * CachedData,TSharedPtr<FNiagaraSimCacheViewModel> ViewModel)
```

[Разбор связанной реализации](symbols-0381.md#sym-380863)

<a id="sym-394729"></a>

## FNiagaraStackAssetAction_EventSource::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Customizations/NiagaraEventScriptPropertiesCustomization.h, строка 17 · prototype

```
FNiagaraStackAssetAction_EventSource::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-394730"></a>

## FNiagaraStackAssetAction_EventSource::StaticGetTypeId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Customizations/NiagaraEventScriptPropertiesCustomization.h, строка 25 · function

```
FName FNiagaraStackAssetAction_EventSource::StaticGetTypeId()
```

AST · строки 25–25

```
25 Объявляет — static FName Type("FNiagaraStackAssetAction_EventSource");
25 Возвращает Type
```

<a id="sym-394731"></a>

## FNiagaraStackAssetAction_EventSource::GetTypeId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Customizations/NiagaraEventScriptPropertiesCustomization.h, строка 26 · function

```
FName FNiagaraStackAssetAction_EventSource::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает StaticGetTypeId()
```

<a id="sym-394732"></a>

## FNiagaraStackAssetAction_EventSource::FNiagaraStackAssetAction_EventSource

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Customizations/NiagaraEventScriptPropertiesCustomization.h, строка 28 · function

```
FNiagaraStackAssetAction_EventSource::FNiagaraStackAssetAction_EventSource()
```

AST · строки 28–30

```
29 Инициализирует — : FEdGraphSchemaAction()
30 Пустое тело функции.
```

<a id="sym-394733"></a>

## FNiagaraStackAssetAction_EventSource::FNiagaraStackAssetAction_EventSource

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Customizations/NiagaraEventScriptPropertiesCustomization.h, строка 32 · function

```
FNiagaraStackAssetAction_EventSource::FNiagaraStackAssetAction_EventSource(FName InEmitterName,FName InEventName,FName InEventTypeName,FGuid InEmitterGuid,FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping,FText InKeywords)
```

AST · строки 32–36

```
34 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping, MoveTemp(InKeywords)), EmitterName(InEmitterName), EventName(InEventName), EventTypeName(InEventTypeName), EmitterGuid(InEmitterGuid)
36 Пустое тело функции.
```

<a id="sym-394734"></a>

## FNiagaraStackAssetAction_EventSource::PerformAction

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Customizations/NiagaraEventScriptPropertiesCustomization.h, строка 39 · function

```
UEdGraphNode * FNiagaraStackAssetAction_EventSource::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 39–42

```
41 Возвращает nullptr
```

<a id="sym-394735"></a>

## FNiagaraEventScriptPropertiesCustomization::MakeInstance

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Customizations/NiagaraEventScriptPropertiesCustomization.h, строка 51 · prototype

```
TSharedRef<class IPropertyTypeCustomization> FNiagaraEventScriptPropertiesCustomization::MakeInstance(TWeakObjectPtr<UNiagaraSystem> InSystem,FVersionedNiagaraEmitterWeakPtr InEmitter)
```

[Разбор связанной реализации](symbols-0381.md#sym-380914)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-394736"></a>

## FNiagaraEventScriptPropertiesCustomization::FNiagaraEventScriptPropertiesCustomization

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Customizations/NiagaraEventScriptPropertiesCustomization.h, строка 53 · prototype

```
FNiagaraEventScriptPropertiesCustomization::FNiagaraEventScriptPropertiesCustomization(TWeakObjectPtr<UNiagaraSystem> InSystem,FVersionedNiagaraEmitterWeakPtr InEmitter)
```

[Разбор связанной реализации](symbols-0381.md#sym-380915)

<a id="sym-394737"></a>

## FNiagaraEventScriptPropertiesCustomization::CustomizeHeader

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Customizations/NiagaraEventScriptPropertiesCustomization.h, строка 58 · prototype

```
void FNiagaraEventScriptPropertiesCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0381.md#sym-380917)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-394738"></a>

## FNiagaraEventScriptPropertiesCustomization::CustomizeChildren

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Customizations/NiagaraEventScriptPropertiesCustomization.h, строка 59 · prototype

```
void FNiagaraEventScriptPropertiesCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0381.md#sym-380918)

<a id="sym-394739"></a>

## FNiagaraEventScriptPropertiesCustomization::PostUndo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Customizations/NiagaraEventScriptPropertiesCustomization.h, строка 62 · prototype

```
void FNiagaraEventScriptPropertiesCustomization::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0381.md#sym-380919)

Комментарий исходника

```
~ FEditorUndoClient interface
```

<a id="sym-394740"></a>

## FNiagaraEventScriptPropertiesCustomization::PostRedo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Customizations/NiagaraEventScriptPropertiesCustomization.h, строка 63 · function

```
void FNiagaraEventScriptPropertiesCustomization::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 63–63

```
63 Вызывает PostUndo(bSuccess)
```

<a id="sym-394741"></a>

## FNiagaraEventScriptPropertiesCustomization::OnGetMenuContent

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Customizations/NiagaraEventScriptPropertiesCustomization.h, строка 65 · prototype

```
TSharedRef<SWidget> FNiagaraEventScriptPropertiesCustomization::OnGetMenuContent() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380930)

<a id="sym-394742"></a>

## FNiagaraEventScriptPropertiesCustomization::OnGetButtonText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Customizations/NiagaraEventScriptPropertiesCustomization.h, строка 66 · prototype

```
FText FNiagaraEventScriptPropertiesCustomization::OnGetButtonText() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380935)

<a id="sym-394743"></a>

## FNiagaraEventScriptPropertiesCustomization::GetProviderText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Customizations/NiagaraEventScriptPropertiesCustomization.h, строка 67 · prototype

```
FText FNiagaraEventScriptPropertiesCustomization::GetProviderText(const FName & InEmitterName,const FName & InEventName) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380937)

<a id="sym-394744"></a>

## FNiagaraEventScriptPropertiesCustomization::ChangeEventSource

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Customizations/NiagaraEventScriptPropertiesCustomization.h, строка 68 · prototype

```
void FNiagaraEventScriptPropertiesCustomization::ChangeEventSource(FGuid InEmitterId,FName InEmitterName,FName InEventName)
```

[Разбор связанной реализации](symbols-0381.md#sym-380936)

<a id="sym-394745"></a>

## FNiagaraEventScriptPropertiesCustomization::CollectAllActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Customizations/NiagaraEventScriptPropertiesCustomization.h, строка 69 · prototype

```
void FNiagaraEventScriptPropertiesCustomization::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-0381.md#sym-380932)

<a id="sym-394746"></a>

## FNiagaraEventScriptPropertiesCustomization::OnCreateWidgetForAction

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Customizations/NiagaraEventScriptPropertiesCustomization.h, строка 70 · prototype

```
TSharedRef<SWidget> FNiagaraEventScriptPropertiesCustomization::OnCreateWidgetForAction(struct FCreateWidgetForActionData * const InCreateData)
```

[Разбор связанной реализации](symbols-0381.md#sym-380933)

<a id="sym-394747"></a>

## FNiagaraEventScriptPropertiesCustomization::OnActionSelected

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Customizations/NiagaraEventScriptPropertiesCustomization.h, строка 71 · prototype

```
void FNiagaraEventScriptPropertiesCustomization::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedActions,ESelectInfo::Type InSelectionType)
```

[Разбор связанной реализации](symbols-0381.md#sym-380934)

<a id="sym-394748"></a>

## FNiagaraEventScriptPropertiesCustomization::GetSpawnNumberEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Customizations/NiagaraEventScriptPropertiesCustomization.h, строка 72 · prototype

```
bool FNiagaraEventScriptPropertiesCustomization::GetSpawnNumberEnabled() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380924)

<a id="sym-394749"></a>

## FNiagaraEventScriptPropertiesCustomization::GetUseRandomSpawnNumber

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Customizations/NiagaraEventScriptPropertiesCustomization.h, строка 73 · prototype

```
bool FNiagaraEventScriptPropertiesCustomization::GetUseRandomSpawnNumber() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380925)

<a id="sym-394750"></a>

## FNiagaraEventScriptPropertiesCustomization::GetMinSpawnNumberVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Customizations/NiagaraEventScriptPropertiesCustomization.h, строка 74 · prototype

```
EVisibility FNiagaraEventScriptPropertiesCustomization::GetMinSpawnNumberVisible() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380926)

<a id="sym-394751"></a>

## FNiagaraEventScriptPropertiesCustomization::GetUpdateInitialValuesEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Customizations/NiagaraEventScriptPropertiesCustomization.h, строка 75 · prototype

```
bool FNiagaraEventScriptPropertiesCustomization::GetUpdateInitialValuesEnabled() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380927)

<a id="sym-394752"></a>

## FNiagaraEventScriptPropertiesCustomization::ResolveEmitterName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Customizations/NiagaraEventScriptPropertiesCustomization.h, строка 76 · prototype

```
void FNiagaraEventScriptPropertiesCustomization::ResolveEmitterName()
```

[Разбор связанной реализации](symbols-0381.md#sym-380929)

<a id="sym-394753"></a>

## FNiagaraEventScriptPropertiesCustomization::ComputeErrorVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Customizations/NiagaraEventScriptPropertiesCustomization.h, строка 77 · prototype

```
void FNiagaraEventScriptPropertiesCustomization::ComputeErrorVisibility()
```

[Разбор связанной реализации](symbols-0381.md#sym-380921)

<a id="sym-394754"></a>

## FNiagaraEventScriptPropertiesCustomization::GetErrorVisibility

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Customizations/NiagaraEventScriptPropertiesCustomization.h, строка 78 · prototype

```
EVisibility FNiagaraEventScriptPropertiesCustomization::GetErrorVisibility() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380920)

<a id="sym-394755"></a>

## FNiagaraEventScriptPropertiesCustomization::GetErrorText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Customizations/NiagaraEventScriptPropertiesCustomization.h, строка 79 · prototype

```
FText FNiagaraEventScriptPropertiesCustomization::GetErrorText() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380922)

<a id="sym-394756"></a>

## FNiagaraEventScriptPropertiesCustomization::GetErrorTextTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Customizations/NiagaraEventScriptPropertiesCustomization.h, строка 80 · prototype

```
FText FNiagaraEventScriptPropertiesCustomization::GetErrorTextTooltip() const
```

[Разбор связанной реализации](symbols-0381.md#sym-380923)

<a id="sym-394757"></a>

## FNiagaraEventScriptPropertiesCustomization::GetEventNames

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Customizations/NiagaraEventScriptPropertiesCustomization.h, строка 82 · prototype

```
TArray<FName> FNiagaraEventScriptPropertiesCustomization::GetEventNames(const FVersionedNiagaraEmitter & Emitter) const
```

[Разбор связанной реализации](symbols-0381.md#sym-380931)

<a id="sym-394758"></a>

## FNiagaraEventScriptPropertiesCustomization::OnUpdateInitialValuesChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Customizations/NiagaraEventScriptPropertiesCustomization.h, строка 84 · prototype

```
void FNiagaraEventScriptPropertiesCustomization::OnUpdateInitialValuesChanged()
```

[Разбор связанной реализации](symbols-0381.md#sym-380928)

<a id="sym-394759"></a>

## FNiagaraStackObjectPropertyCustomization::~FNiagaraStackObjectPropertyCustomization

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Customizations/NiagaraStackObjectPropertyCustomization.h, строка 19 · prototype

```
FNiagaraStackObjectPropertyCustomization::~FNiagaraStackObjectPropertyCustomization()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-394760"></a>

## FNiagaraStackObjectPropertyCustomization::GenerateNameWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Customizations/NiagaraStackObjectPropertyCustomization.h, строка 22 · function

```
TOptional<TSharedPtr<SWidget>> FNiagaraStackObjectPropertyCustomization::GenerateNameWidget(UNiagaraStackPropertyRow * PropertyRow) const
```

AST · строки 22–22

```
22 Возвращает TOptional<TSharedPtr<SWidget>>()
```

<a id="sym-394761"></a>

## FNiagaraStackObjectPropertyCustomization::GenerateContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/Customizations/NiagaraStackObjectPropertyCustomization.h, строка 25 · function

```
void FNiagaraStackObjectPropertyCustomization::GenerateContextMenuActions(UNiagaraStackPropertyRow * PropertyRow,FMenuBuilder & MenuBuilder) const
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-394762"></a>

## FNiagaraSchemaAction_NewNode::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 25 · prototype

```
FNiagaraSchemaAction_NewNode::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-394763"></a>

## FNiagaraSchemaAction_NewNode::FNiagaraSchemaAction_NewNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 34 · function

```
FNiagaraSchemaAction_NewNode::FNiagaraSchemaAction_NewNode()
```

AST · строки 34–37

```
35 Инициализирует — : FEdGraphSchemaAction() , NodeTemplate(nullptr)
37 Пустое тело функции.
```

<a id="sym-394764"></a>

## FNiagaraSchemaAction_NewNode::FNiagaraSchemaAction_NewNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 39 · function

```
FNiagaraSchemaAction_NewNode::FNiagaraSchemaAction_NewNode(FText InNodeCategory,FText InMenuDesc,FName InInternalName,FText InToolTip,const int32 InGrouping,FText InKeywords=FText (),int32 InSectionID=0)
```

AST · строки 39–42

```
40 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping, InKeywords, InSectionID) , NodeTemplate(nullptr), InternalName(InInternalName)
42 Пустое тело функции.
```

<a id="sym-394765"></a>

## FNiagaraSchemaAction_NewNode::PerformAction

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 46 · prototype

```
UEdGraphNode * FNiagaraSchemaAction_NewNode::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0383.md#sym-382091)

<a id="sym-394766"></a>

## FNiagaraSchemaAction_NewNode::PerformAction

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 47 · prototype

```
UEdGraphNode * FNiagaraSchemaAction_NewNode::PerformAction(class UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0383.md#sym-382092)

<a id="sym-394767"></a>

## FNiagaraSchemaAction_NewNode::AddReferencedObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 48 · prototype

```
void FNiagaraSchemaAction_NewNode::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0383.md#sym-382093)

<a id="sym-394768"></a>

## FNiagaraSchemaAction_NewNode::SpawnNodeFromTemplate

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 52 · function

```
NodeType * FNiagaraSchemaAction_NewNode::SpawnNodeFromTemplate(class UEdGraph * ParentGraph,NodeType * InTemplateNode,const UE::Slate::FDeprecateVector2DParameter & Location,bool bSelectNewNode=true)
```

AST · строки 52–58

```
54 Объявляет — FNiagaraSchemaAction_NewNode Action;
55 Записывает в Action.NodeTemplate значение InTemplateNode
57 Возвращает Cast<NodeType>(Action.PerformAction(ParentGraph, NULL, Location, bSelectNewNode))
```

<a id="sym-394769"></a>

## FNiagaraSchemaAction_NewComment::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 65 · prototype

```
FNiagaraSchemaAction_NewComment::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-394770"></a>

## FNiagaraSchemaAction_NewComment::FNiagaraSchemaAction_NewComment

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 67 · function

```
FNiagaraSchemaAction_NewComment::FNiagaraSchemaAction_NewComment()
```

AST · строки 67–70

```
68 Инициализирует — : FEdGraphSchemaAction() , GraphEditor(nullptr)
70 Пустое тело функции.
```

<a id="sym-394771"></a>

## FNiagaraSchemaAction_NewComment::FNiagaraSchemaAction_NewComment

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 72 · function

```
FNiagaraSchemaAction_NewComment::FNiagaraSchemaAction_NewComment(const TSharedPtr<SGraphEditor> & InGraphEditor)
```

AST · строки 72–75

```
73 Инициализирует — : FEdGraphSchemaAction() , GraphEditor(InGraphEditor)
75 Пустое тело функции.
```

<a id="sym-394772"></a>

## FNiagaraSchemaAction_NewComment::PerformAction

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 79 · prototype

```
UEdGraphNode * FNiagaraSchemaAction_NewComment::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0383.md#sym-382094)

<a id="sym-394773"></a>

## UEdGraphSchema_Niagara::IsStaticPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 101 · prototype

```
bool UEdGraphSchema_Niagara::IsStaticPin(const UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0383.md#sym-382146)

<a id="sym-394774"></a>

## UEdGraphSchema_Niagara::GetContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 104 · prototype

```
void UEdGraphSchema_Niagara::GetContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382161)

Комментарий исходника

```
~ Begin EdGraphSchema Interface
```

<a id="sym-394775"></a>

## UEdGraphSchema_Niagara::CanCreateConnection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 105 · prototype

```
const FPinConnectionResponse UEdGraphSchema_Niagara::CanCreateConnection(const UEdGraphPin * A,const UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382111)

<a id="sym-394776"></a>

## UEdGraphSchema_Niagara::GetPinTypeColor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 106 · prototype

```
FLinearColor UEdGraphSchema_Niagara::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382124)

<a id="sym-394777"></a>

## UEdGraphSchema_Niagara::ShouldHidePinDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 107 · prototype

```
bool UEdGraphSchema_Niagara::ShouldHidePinDefaultValue(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382126)

<a id="sym-394778"></a>

## UEdGraphSchema_Niagara::TryCreateConnection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 108 · prototype

```
bool UEdGraphSchema_Niagara::TryCreateConnection(UEdGraphPin * A,UEdGraphPin * B) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382123)

<a id="sym-394779"></a>

## UEdGraphSchema_Niagara::BreakSinglePinLink

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 109 · prototype

```
void UEdGraphSchema_Niagara::BreakSinglePinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382114)

<a id="sym-394780"></a>

## UEdGraphSchema_Niagara::BreakPinLinks

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 110 · prototype

```
void UEdGraphSchema_Niagara::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotification) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382115)

<a id="sym-394781"></a>

## UEdGraphSchema_Niagara::CreateConnectionDrawingPolicy

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 111 · prototype

```
FConnectionDrawingPolicy * UEdGraphSchema_Niagara::CreateConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,class FSlateWindowElementList & InDrawElements,class UEdGraph * InGraphObj) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382116)

<a id="sym-394782"></a>

## UEdGraphSchema_Niagara::ResetPinToAutogeneratedDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 112 · prototype

```
void UEdGraphSchema_Niagara::ResetPinToAutogeneratedDefaultValue(UEdGraphPin * Pin,bool bCallModifyCallbacks=true) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382117)

<a id="sym-394783"></a>

## UEdGraphSchema_Niagara::OnPinConnectionDoubleCicked

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 113 · prototype

```
void UEdGraphSchema_Niagara::OnPinConnectionDoubleCicked(UEdGraphPin * PinA,UEdGraphPin * PinB,const FVector2f & GraphPosition) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382118)

<a id="sym-394784"></a>

## UEdGraphSchema_Niagara::ShouldAlwaysPurgeOnModification

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 114 · function

```
bool UEdGraphSchema_Niagara::ShouldAlwaysPurgeOnModification() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 114–114

```
114 Возвращает false
```

<a id="sym-394785"></a>

## UEdGraphSchema_Niagara::DroppedAssetsOnGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 115 · prototype

```
void UEdGraphSchema_Niagara::DroppedAssetsOnGraph(const TArray<FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382119)

<a id="sym-394786"></a>

## UEdGraphSchema_Niagara::GetAssetsGraphHoverMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 116 · prototype

```
void UEdGraphSchema_Niagara::GetAssetsGraphHoverMessage(const TArray<FAssetData> & Assets,const UEdGraph * HoverGraph,FString & OutTooltipText,bool & OutOkIcon) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382120)

<a id="sym-394787"></a>

## UEdGraphSchema_Niagara::TrySetDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 125 · prototype

```
void UEdGraphSchema_Niagara::TrySetDefaultValue(UEdGraphPin & Pin,const FString & NewDefaultValue,bool bMarkAsModified=true) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382121)

Комментарий исходника

```
Sets the string to the specified pin; even if it is invalid it is still set.

@param	Pin			   	The pin on which to set the default value.
@param	NewDefaultValue	The new default value.
@param   bMarkAsModified Marks the container of the value as modified. For Niagara Schema, whether or not to notify the Node owning the Pin that the Pin has changed.
```

<a id="sym-394788"></a>

## UEdGraphSchema_Niagara::GetTypeColor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 129 · prototype

```
FLinearColor UEdGraphSchema_Niagara::GetTypeColor(const FNiagaraTypeDefinition & Type)
```

[Разбор связанной реализации](symbols-0383.md#sym-382125)

<a id="sym-394789"></a>

## UEdGraphSchema_Niagara::GetGraphActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 131 · prototype

```
TArray<TSharedPtr<FNiagaraAction_NewNode>> UEdGraphSchema_Niagara::GetGraphActions(const UEdGraph * CurrentGraph,const UEdGraphPin * FromPin,UEdGraph * OwnerOfTemporaries) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382107)

<a id="sym-394790"></a>

## UEdGraphSchema_Niagara::PromoteSinglePinToParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 132 · prototype

```
void UEdGraphSchema_Niagara::PromoteSinglePinToParameter(UEdGraphPin * SourcePin)
```

[Разбор связанной реализации](symbols-0383.md#sym-382159)

<a id="sym-394791"></a>

## UEdGraphSchema_Niagara::CanPromoteSinglePinToParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 133 · prototype

```
bool UEdGraphSchema_Niagara::CanPromoteSinglePinToParameter(const UEdGraphPin * SourcePin)
```

[Разбор связанной реализации](symbols-0383.md#sym-382158)

<a id="sym-394792"></a>

## UEdGraphSchema_Niagara::ToggleNodeEnabledState

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 134 · prototype

```
void UEdGraphSchema_Niagara::ToggleNodeEnabledState(class UNiagaraNode * InNode) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382156)

<a id="sym-394793"></a>

## UEdGraphSchema_Niagara::RefreshNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 135 · prototype

```
void UEdGraphSchema_Niagara::RefreshNode(UNiagaraNode * InNode) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382157)

<a id="sym-394794"></a>

## UEdGraphSchema_Niagara::PinToNiagaraVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 143 · prototype

```
FNiagaraVariable UEdGraphSchema_Niagara::PinToNiagaraVariable(const UEdGraphPin * Pin,bool bNeedsValue=false,ENiagaraStructConversion StructConversion=ENiagaraStructConversion::UserFacing)
```

[Разбор связанной реализации](symbols-0383.md#sym-382127)

Комментарий исходника

```
Creates a niagara variable using the name, type, and default value stored on an ed graph pin.
Pin The pin to create a variable from.
bNeedsValue Whether or not the returned variable must be allocated to a valid value. When true if the pin doesn't have a valid default value itself the variable will be reset to default before return.
returns The newly created variable.
```

<a id="sym-394795"></a>

## UEdGraphSchema_Niagara::TryGetPinDefaultValueFromNiagaraVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 151 · prototype

```
bool UEdGraphSchema_Niagara::TryGetPinDefaultValueFromNiagaraVariable(const FNiagaraVariable & Variable,FString & OutPinDefaultValue) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382128)

Комментарий исходника

```
Tries to get a default value string for a graph pin from a Niagara variable.
@param Variable The variable to get a default pin value for.
@param OutPinDefaultValue The pin default value string if this call was successful, otherwise empty.
@returns Whether or not we could get a default value form the supplied variable.
```

<a id="sym-394796"></a>

## UEdGraphSchema_Niagara::TryGetPinDefaultValueFromNiagaraVariant

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 160 · prototype

```
bool UEdGraphSchema_Niagara::TryGetPinDefaultValueFromNiagaraVariant(const FNiagaraVariableBase & Variable,const FNiagaraVariant & Value,FString & OutPinDefaultValue) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382129)

Комментарий исходника

```
Tries to get a default value string for a graph pin from a Niagara variant.
@param Variable The variable.
@param Value The variant containing the data for the variable.
@param OutPinDefaultValue The pin default value string if this call was successful, otherwise empty.
@returns Whether or not we could get a default value form the supplied variable.
```

<a id="sym-394797"></a>

## UEdGraphSchema_Niagara::ConvertIllegalPinsInPlace

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 162 · prototype

```
void UEdGraphSchema_Niagara::ConvertIllegalPinsInPlace(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0383.md#sym-382130)

<a id="sym-394798"></a>

## UEdGraphSchema_Niagara::PinToTypeDefinition

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 163 · prototype

```
FNiagaraTypeDefinition UEdGraphSchema_Niagara::PinToTypeDefinition(const UEdGraphPin * Pin,ENiagaraStructConversion StructConversion=ENiagaraStructConversion::UserFacing)
```

[Разбор связанной реализации](symbols-0383.md#sym-382131)

<a id="sym-394799"></a>

## UEdGraphSchema_Niagara::PinTypeToTypeDefinition

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 164 · prototype

```
FNiagaraTypeDefinition UEdGraphSchema_Niagara::PinTypeToTypeDefinition(const FEdGraphPinType & PinType)
```

[Разбор связанной реализации](symbols-0383.md#sym-382132)

<a id="sym-394800"></a>

## UEdGraphSchema_Niagara::TypeDefinitionToPinType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 165 · prototype

```
FEdGraphPinType UEdGraphSchema_Niagara::TypeDefinitionToPinType(FNiagaraTypeDefinition TypeDef)
```

[Разбор связанной реализации](symbols-0383.md#sym-382133)

<a id="sym-394801"></a>

## UEdGraphSchema_Niagara::IsPinWildcard

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 167 · prototype

```
bool UEdGraphSchema_Niagara::IsPinWildcard(const UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0383.md#sym-382135)

<a id="sym-394802"></a>

## UEdGraphSchema_Niagara::IsPinStatic

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 170 · prototype

```
bool UEdGraphSchema_Niagara::IsPinStatic(const UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0383.md#sym-382134)

Комментарий исходника

```
Fast path helper to skip doing full type conversion
```

<a id="sym-394803"></a>

## UEdGraphSchema_Niagara::GetWildcardConnectionResponse

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 171 · prototype

```
FPinConnectionResponse UEdGraphSchema_Niagara::GetWildcardConnectionResponse(const UEdGraphPin * PinA,const UEdGraphPin * PinB)
```

[Разбор связанной реализации](symbols-0383.md#sym-382136)

<a id="sym-394804"></a>

## UEdGraphSchema_Niagara::IsSystemConstant

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 173 · prototype

```
bool UEdGraphSchema_Niagara::IsSystemConstant(const FNiagaraVariable & Variable) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382137)

<a id="sym-394805"></a>

## UEdGraphSchema_Niagara::VariableIsFromParameterCollection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 175 · prototype

```
class:UNiagaraParameterCollection * UEdGraphSchema_Niagara::VariableIsFromParameterCollection(const FNiagaraVariable & Var) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382138)

<a id="sym-394806"></a>

## UEdGraphSchema_Niagara::VariableIsFromParameterCollection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 176 · prototype

```
class:UNiagaraParameterCollection * UEdGraphSchema_Niagara::VariableIsFromParameterCollection(const FString & VarName,bool bAllowPartialMatch,FNiagaraVariable & OutVar) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382139)

<a id="sym-394807"></a>

## UEdGraphSchema_Niagara::IsValidNiagaraPropertyType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 178 · prototype

```
bool UEdGraphSchema_Niagara::IsValidNiagaraPropertyType(const FProperty * Property) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382140)

<a id="sym-394808"></a>

## UEdGraphSchema_Niagara::GetTypeDefForProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 179 · prototype

```
FNiagaraTypeDefinition UEdGraphSchema_Niagara::GetTypeDefForProperty(const FProperty * Property) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382141)

<a id="sym-394809"></a>

## UEdGraphSchema_Niagara::PinTypesValidForNumericConversion

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 200 · prototype

```
bool UEdGraphSchema_Niagara::PinTypesValidForNumericConversion(FEdGraphPinType AType,FEdGraphPinType BType) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382145)

<a id="sym-394810"></a>

## UEdGraphSchema_Niagara::GetDataInterfaceFunctionPrototypes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 203 · prototype

```
TArray<TTuple<FString,FString,FText>> UEdGraphSchema_Niagara::GetDataInterfaceFunctionPrototypes(const UEdGraphPin * GraphPin)
```

[Разбор связанной реализации](symbols-0383.md#sym-382150)

Комментарий исходника

```
Return type is Name, Prototype, Description
```

<a id="sym-394811"></a>

## UEdGraphSchema_Niagara::GetNumericConversionToSubMenuActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 206 · prototype

```
void UEdGraphSchema_Niagara::GetNumericConversionToSubMenuActions(class UToolMenu * Menu,const FName SectionName,UEdGraphPin * InGraphPin)
```

[Разбор связанной реализации](symbols-0383.md#sym-382148)

<a id="sym-394812"></a>

## UEdGraphSchema_Niagara::GetNumericConversionToSubMenuActionsAll

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 207 · prototype

```
void UEdGraphSchema_Niagara::GetNumericConversionToSubMenuActionsAll(class UToolMenu * Menu,const FName SectionName,UNiagaraNode * InGraphPin)
```

[Разбор связанной реализации](symbols-0383.md#sym-382149)

<a id="sym-394813"></a>

## UEdGraphSchema_Niagara::ConvertNumericPinToType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 208 · prototype

```
void UEdGraphSchema_Niagara::ConvertNumericPinToType(UEdGraphPin * InPin,FNiagaraTypeDefinition TypeDef)
```

[Разбор связанной реализации](symbols-0383.md#sym-382144)

<a id="sym-394814"></a>

## UEdGraphSchema_Niagara::ConvertNumericPinToTypeAll

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 209 · prototype

```
void UEdGraphSchema_Niagara::ConvertNumericPinToTypeAll(UNiagaraNode * InPin,FNiagaraTypeDefinition TypeDef)
```

[Разбор связанной реализации](symbols-0383.md#sym-382142)

<a id="sym-394815"></a>

## UEdGraphSchema_Niagara::ConvertPinToType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 210 · prototype

```
void UEdGraphSchema_Niagara::ConvertPinToType(UEdGraphPin * InPin,FNiagaraTypeDefinition TypeDef) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382143)

<a id="sym-394816"></a>

## UEdGraphSchema_Niagara::GenerateDataInterfacePinMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 212 · prototype

```
void UEdGraphSchema_Niagara::GenerateDataInterfacePinMenu(UToolMenu * ToolMenu,const FName SectionName,const UEdGraphPin * GraphPin,FNiagaraTypeDefinition TypeDef) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382151)

<a id="sym-394817"></a>

## UEdGraphSchema_Niagara::CheckCircularConnection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 214 · prototype

```
bool UEdGraphSchema_Niagara::CheckCircularConnection(TSet<const UEdGraphNode * > & VisitedNodes,const UEdGraphNode * InNode,const UEdGraphNode * InTestNode)
```

[Разбор связанной реализации](symbols-0383.md#sym-382147)

<a id="sym-394818"></a>

## UEdGraphSchema_Niagara::MakeAssetReferenceFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 216 · prototype

```
TSharedPtr<IAssetReferenceFilter> UEdGraphSchema_Niagara::MakeAssetReferenceFilter(const UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-0383.md#sym-382162)

<a id="sym-394819"></a>

## FNiagaraConnectionDrawingPolicy::FNiagaraConnectionDrawingPolicy

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 222 · prototype

```
FNiagaraConnectionDrawingPolicy::FNiagaraConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-0383.md#sym-382163)

<a id="sym-394820"></a>

## FNiagaraConnectionDrawingPolicy::DetermineWiringStyle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 223 · prototype

```
void FNiagaraConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-0383.md#sym-382164)

<a id="sym-394821"></a>

## FNiagaraConnectionDrawingPolicy::ShouldChangeTangentForReroute

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 226 · prototype

```
bool FNiagaraConnectionDrawingPolicy::ShouldChangeTangentForReroute(class UNiagaraNodeReroute * Node)
```

[Разбор связанной реализации](symbols-0383.md#sym-382165)

<a id="sym-394822"></a>

## FNiagaraConnectionDrawingPolicy::GetAverageConnectedPosition

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 227 · prototype

```
bool FNiagaraConnectionDrawingPolicy::GetAverageConnectedPosition(class UNiagaraNodeReroute * Reroute,EEdGraphPinDirection Direction,FVector2D & OutPos) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382166)

<a id="sym-394823"></a>

## FNiagaraConnectionDrawingPolicy::FindPinCenter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_Niagara.h, строка 228 · prototype

```
bool FNiagaraConnectionDrawingPolicy::FindPinCenter(UEdGraphPin * Pin,FVector2D & OutCenter) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382167)

<a id="sym-394824"></a>

## UEdGraphSchema_NiagaraSystemOverview::GetContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_NiagaraSystemOverview.h, строка 18 · prototype

```
void UEdGraphSchema_NiagaraSystemOverview::GetContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382169)

Комментарий исходника

```
~ Begin EdGraphSchema Interface
```

<a id="sym-394825"></a>

## UEdGraphSchema_NiagaraSystemOverview::CanCreateConnection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_NiagaraSystemOverview.h, строка 19 · function

```
const FPinConnectionResponse UEdGraphSchema_NiagaraSystemOverview::CanCreateConnection(const UEdGraphPin * A,const UEdGraphPin * B) const
```

AST · строки 19–19

```
19 Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, FText())
```

<a id="sym-394826"></a>

## UEdGraphSchema_NiagaraSystemOverview::TryCreateConnection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_NiagaraSystemOverview.h, строка 20 · function

```
bool UEdGraphSchema_NiagaraSystemOverview::TryCreateConnection(UEdGraphPin * A,UEdGraphPin * B) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–20

```
20 Возвращает false
```

<a id="sym-394827"></a>

## UEdGraphSchema_NiagaraSystemOverview::ShouldAlwaysPurgeOnModification

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_NiagaraSystemOverview.h, строка 21 · function

```
bool UEdGraphSchema_NiagaraSystemOverview::ShouldAlwaysPurgeOnModification() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–21

```
21 Возвращает false
```

<a id="sym-394828"></a>

## UEdGraphSchema_NiagaraSystemOverview::IsCacheVisualizationOutOfDate

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_NiagaraSystemOverview.h, строка 22 · prototype

```
bool UEdGraphSchema_NiagaraSystemOverview::IsCacheVisualizationOutOfDate(int32 InVisualizationCacheID) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382170)

<a id="sym-394829"></a>

## UEdGraphSchema_NiagaraSystemOverview::GetCurrentVisualizationCacheID

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_NiagaraSystemOverview.h, строка 23 · prototype

```
int32 UEdGraphSchema_NiagaraSystemOverview::GetCurrentVisualizationCacheID() const
```

[Разбор связанной реализации](symbols-0383.md#sym-382171)

<a id="sym-394830"></a>

## UEdGraphSchema_NiagaraSystemOverview::ForceVisualizationCacheClear

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_NiagaraSystemOverview.h, строка 24 · prototype

```
void UEdGraphSchema_NiagaraSystemOverview::ForceVisualizationCacheClear() const
```

[Разбор связанной реализации](symbols-0383.md#sym-382172)

<a id="sym-394831"></a>

## UEdGraphSchema_NiagaraSystemOverview::DroppedAssetsOnGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_NiagaraSystemOverview.h, строка 25 · prototype

```
void UEdGraphSchema_NiagaraSystemOverview::DroppedAssetsOnGraph(const TArray<FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382173)

<a id="sym-394832"></a>

## UEdGraphSchema_NiagaraSystemOverview::GetAssetsGraphHoverMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_NiagaraSystemOverview.h, строка 26 · prototype

```
void UEdGraphSchema_NiagaraSystemOverview::GetAssetsGraphHoverMessage(const TArray<FAssetData> & Assets,const UEdGraph * HoverGraph,FString & OutTooltipText,bool & OutOkIcon) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382174)

<a id="sym-394833"></a>

## UEdGraphSchema_NiagaraSystemOverview::MakeAssetReferenceFilter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/EdGraphSchema_NiagaraSystemOverview.h, строка 29 · prototype

```
TSharedPtr<IAssetReferenceFilter> UEdGraphSchema_NiagaraSystemOverview::MakeAssetReferenceFilter(const UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-0383.md#sym-382175)

<a id="sym-394834"></a>

## FNiagaraCompileResults::CompileResultsToSummary

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraCompiler.h, строка 48 · prototype

```
ENiagaraScriptCompileStatus FNiagaraCompileResults::CompileResultsToSummary(const FNiagaraCompileResults * CompileResults)
```

[Разбор связанной реализации](symbols-0383.md#sym-382985)

<a id="sym-394835"></a>

## FNiagaraCompileResults::AppendCompileEvents

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraCompiler.h, строка 49 · function

```
void FNiagaraCompileResults::AppendCompileEvents(TArrayView<const FNiagaraCompileEvent> InCompileEvents)
```

AST · строки 49–58

```
51 Вызывает CompileEvents.Reserve(CompileEvents.Num() + InCompileEvents.Num())
52 Перебор — for (const auto& CompileEvent : InCompileEvents)
54   Вызывает CompileEvents.Add(CompileEvent)
55   Обновляет NumErrors операцией += с (CompileEvent.Severity == FNiagaraCompileEventSeverity::Error) ? 1 : 0
56   Обновляет NumWarnings операцией += с (CompileEvent.Severity == FNiagaraCompileEventSeverity::Warning) ? 1 : 0
```

<a id="sym-394836"></a>

## INiagaraCompiler::CompileScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraCompiler.h, строка 68 · function

```
int32 INiagaraCompiler::CompileScript(const class FNiagaraCompileRequestData * InCompileRequest,const FNiagaraCompileOptions & InOptions,const FNiagaraTranslateResults & InTranslateResults,FNiagaraTranslatorOutput * TranslatorOutput,FString & TranslatedHLSL)
```

AST · строки 68–68

```
68 Возвращает INDEX_NONE
```

<a id="sym-394837"></a>

## INiagaraCompiler::CompileScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraCompiler.h, строка 71 · prototype

```
int32 INiagaraCompiler::CompileScript(const FStringView GroupName,const FNiagaraCompileOptions & InOptions,const FNiagaraTranslateResults & InTranslateResults,const FNiagaraTranslatorOutput & TranslatorOutput,const FString & TranslatedHLSL)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-394838"></a>

## INiagaraCompiler::GetCompileResult

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraCompiler.h, строка 74 · prototype

```
TOptional<FNiagaraCompileResults> INiagaraCompiler::GetCompileResult(int32 JobID,bool bWait=false)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-394839"></a>

## INiagaraCompiler::Error

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraCompiler.h, строка 77 · prototype

```
void INiagaraCompiler::Error(FText ErrorText)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-394840"></a>

## INiagaraCompiler::Warning

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraCompiler.h, строка 80 · prototype

```
void INiagaraCompiler::Warning(FText WarningText)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-394841"></a>

## FNiagaraTranslateResults::TranslateResultsToSummary

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraCompiler.h, строка 103 · prototype

```
ENiagaraScriptCompileStatus FNiagaraTranslateResults::TranslateResultsToSummary(const FNiagaraTranslateResults * CompileResults)
```

[Разбор связанной реализации](symbols-0385.md#sym-384505)

<a id="sym-394842"></a>

## INiagaraHlslTranslator::~INiagaraHlslTranslator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraCompiler.h, строка 127 · prototype

```
INiagaraHlslTranslator::~INiagaraHlslTranslator()
```

Явное объявление · строки 127–127

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-394843"></a>

## INiagaraHlslTranslator::Translate

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraCompiler.h, строка 129 · prototype

```
FNiagaraTranslateResults INiagaraHlslTranslator::Translate(const FNiagaraCompileOptions & InCompileOptions,const FHlslNiagaraTranslatorOptions & Options)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-394844"></a>

## INiagaraHlslTranslator::GetTranslateOutput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraCompiler.h, строка 130 · prototype

```
const FNiagaraTranslatorOutput & INiagaraHlslTranslator::GetTranslateOutput() const
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-394845"></a>

## INiagaraHlslTranslator::GetTranslatedHLSL

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraCompiler.h, строка 131 · prototype

```
const FString & INiagaraHlslTranslator::GetTranslatedHLSL() const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-394846"></a>

## INiagaraHlslTranslator::CreateTranslator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraCompiler.h, строка 133 · prototype

```
TUniquePtr<INiagaraHlslTranslator> INiagaraHlslTranslator::CreateTranslator(const FNiagaraCompileRequestDataBase * InCompileData,const FNiagaraCompileRequestDuplicateDataBase * InDuplicateData)
```

[Разбор связанной реализации](symbols-0385.md#sym-384724)

<a id="sym-394847"></a>

## INiagaraHlslTranslator::CreateTranslator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraCompiler.h, строка 134 · prototype

```
TUniquePtr<INiagaraHlslTranslator> INiagaraHlslTranslator::CreateTranslator(const FNiagaraPrecompileData * InCompileData,const FNiagaraCompilationCopyData * InDuplicateData)
```

[Разбор связанной реализации](symbols-0385.md#sym-384725)

<a id="sym-394848"></a>

## INiagaraHlslTranslator::BuildHLSLStructDecl

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraCompiler.h, строка 136 · prototype

```
FString INiagaraHlslTranslator::BuildHLSLStructDecl(const FNiagaraTypeDefinition & Type,FText & OutErrorMessage,bool bGpuScript)
```

[Разбор связанной реализации](symbols-0385.md#sym-384734)

<a id="sym-394849"></a>

## INiagaraHlslTranslator::IsBuiltInHlslType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraCompiler.h, строка 137 · prototype

```
bool INiagaraHlslTranslator::IsBuiltInHlslType(const FNiagaraTypeDefinition & Type)
```

[Разбор связанной реализации](symbols-0385.md#sym-384731)

<a id="sym-394850"></a>

## INiagaraHlslTranslator::GetStructHlslTypeName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraCompiler.h, строка 138 · prototype

```
FString INiagaraHlslTranslator::GetStructHlslTypeName(const FNiagaraTypeDefinition & Type)
```

[Разбор связанной реализации](symbols-0385.md#sym-384732)

<a id="sym-394851"></a>

## INiagaraHlslTranslator::GetPropertyHlslTypeName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraCompiler.h, строка 139 · prototype

```
FString INiagaraHlslTranslator::GetPropertyHlslTypeName(const FProperty * Property)
```

[Разбор связанной реализации](symbols-0385.md#sym-384733)

<a id="sym-394852"></a>

## INiagaraHlslTranslator::IsHlslBuiltinVector

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraCompiler.h, строка 140 · prototype

```
bool INiagaraHlslTranslator::IsHlslBuiltinVector(const FNiagaraTypeDefinition & Type)
```

[Разбор связанной реализации](symbols-0385.md#sym-384735)

<a id="sym-394853"></a>

## INiagaraHlslTranslator::ConditionPropertyPath

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraCompiler.h, строка 141 · prototype

```
TArray<FName> INiagaraHlslTranslator::ConditionPropertyPath(const FNiagaraTypeDefinition & Type,const TArray<FName> & InPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-394854"></a>

## INiagaraHlslTranslator::GetHlslDefaultForType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraCompiler.h, строка 142 · prototype

```
FString INiagaraHlslTranslator::GetHlslDefaultForType(const FNiagaraTypeDefinition & Type)
```

[Разбор связанной реализации](symbols-0385.md#sym-384730)

<a id="sym-394855"></a>

## INiagaraEditorTypeUtilities::DECLARE_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 26 · prototype

```
INiagaraEditorTypeUtilities::DECLARE_DELEGATE(FNotifyValueChanged)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FNotifyValueChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-394856"></a>

## INiagaraEditorTypeUtilities::~INiagaraEditorTypeUtilities

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 28 · prototype

```
INiagaraEditorTypeUtilities::~INiagaraEditorTypeUtilities()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-394857"></a>

## INiagaraEditorTypeUtilities::CanProvideDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 30 · prototype

```
bool INiagaraEditorTypeUtilities::CanProvideDefaultValue() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-394858"></a>

## INiagaraEditorTypeUtilities::UpdateVariableWithDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 32 · prototype

```
void INiagaraEditorTypeUtilities::UpdateVariableWithDefaultValue(FNiagaraVariable & Variable) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-394859"></a>

## INiagaraEditorTypeUtilities::CanCreateParameterEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 34 · prototype

```
bool INiagaraEditorTypeUtilities::CanCreateParameterEditor() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-394860"></a>

## INiagaraEditorTypeUtilities::CreateParameterEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 36 · prototype

```
TSharedPtr<SNiagaraParameterEditor> INiagaraEditorTypeUtilities::CreateParameterEditor(const FNiagaraTypeDefinition & ParameterType,EUnit DisplayUnit=EUnit::Unspecified,const FNiagaraInputParameterCustomization & WidgetCustomization=FNiagaraInputParameterCustomization ()) const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-394861"></a>

## INiagaraEditorTypeUtilities::CanCreateDataInterfaceEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 38 · prototype

```
bool INiagaraEditorTypeUtilities::CanCreateDataInterfaceEditor() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-394862"></a>

## INiagaraEditorTypeUtilities::CreateDataInterfaceEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 40 · prototype

```
TSharedPtr<SWidget> INiagaraEditorTypeUtilities::CreateDataInterfaceEditor(UObject * DataInterface,FNotifyValueChanged DataInterfaceChangedHandler) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-394863"></a>

## INiagaraEditorTypeUtilities::CanHandlePinDefaults

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 42 · prototype

```
bool INiagaraEditorTypeUtilities::CanHandlePinDefaults() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-394864"></a>

## INiagaraEditorTypeUtilities::GetPinDefaultStringFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 44 · prototype

```
FString INiagaraEditorTypeUtilities::GetPinDefaultStringFromValue(const FNiagaraVariable & AllocatedVariable) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-394865"></a>

## INiagaraEditorTypeUtilities::SetValueFromPinDefaultString

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 46 · prototype

```
bool INiagaraEditorTypeUtilities::SetValueFromPinDefaultString(const FString & StringValue,FNiagaraVariable & Variable) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-394866"></a>

## INiagaraEditorTypeUtilities::CanSetValueFromDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 48 · prototype

```
bool INiagaraEditorTypeUtilities::CanSetValueFromDisplayName() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-394867"></a>

## INiagaraEditorTypeUtilities::SetValueFromDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 50 · prototype

```
bool INiagaraEditorTypeUtilities::SetValueFromDisplayName(const FText & TextValue,FNiagaraVariable & Variable) const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-394868"></a>

## INiagaraEditorTypeUtilities::GetSearchTextFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 52 · prototype

```
FText INiagaraEditorTypeUtilities::GetSearchTextFromValue(const FNiagaraVariable & AllocatedVariable) const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-394869"></a>

## INiagaraEditorTypeUtilities::GetStackDisplayText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 54 · prototype

```
FText INiagaraEditorTypeUtilities::GetStackDisplayText(const FNiagaraVariable & Variable) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-394870"></a>

## INiagaraEditorTypeUtilities::SupportsClipboardPortableValues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 56 · prototype

```
bool INiagaraEditorTypeUtilities::SupportsClipboardPortableValues() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-394871"></a>

## INiagaraEditorTypeUtilities::TryUpdateClipboardPortableValueFromTypedValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 58 · prototype

```
bool INiagaraEditorTypeUtilities::TryUpdateClipboardPortableValueFromTypedValue(const FNiagaraTypeDefinition & InSourceType,const FNiagaraVariant & InSourceValue,FNiagaraClipboardPortableValue & InTargetClipboardPortableValue) const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-394872"></a>

## INiagaraEditorTypeUtilities::CanUpdateTypedValueFromClipboardPortableValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 60 · prototype

```
bool INiagaraEditorTypeUtilities::CanUpdateTypedValueFromClipboardPortableValue(const FNiagaraClipboardPortableValue & InSourceClipboardPortableValue,const FNiagaraTypeDefinition & InTargetType) const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-394873"></a>

## INiagaraEditorTypeUtilities::TryUpdateTypedValueFromClipboardPortableValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 62 · prototype

```
bool INiagaraEditorTypeUtilities::TryUpdateTypedValueFromClipboardPortableValue(const FNiagaraClipboardPortableValue & InSourceClipboardPortableValue,const FNiagaraTypeDefinition & InTargetType,FNiagaraVariant & InTargetValue) const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-394874"></a>

## INiagaraEditorTypeUtilities::CanBeSelectValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 64 · prototype

```
bool INiagaraEditorTypeUtilities::CanBeSelectValue() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-394875"></a>

## INiagaraEditorTypeUtilities::VariableToSelectNumericValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 66 · prototype

```
int32 INiagaraEditorTypeUtilities::VariableToSelectNumericValue(const FNiagaraVariable & InVariableValue) const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-394876"></a>

## INiagaraEditorTypeUtilities::GetDebugNameForSelectValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 68 · prototype

```
FName INiagaraEditorTypeUtilities::GetDebugNameForSelectValue(const FNiagaraTypeDefinition & ValueType,int32 SelectValue) const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-394877"></a>

## FNiagaraEditorTypeUtilities::DECLARE_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 74 · prototype

```
FNiagaraEditorTypeUtilities::DECLARE_DELEGATE(FNotifyValueChanged)
```

Явное объявление · строки 74–74

```
Объявляет одноадресный делегат. Аргументы объявления — (FNotifyValueChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-394878"></a>

## FNiagaraEditorTypeUtilities::CanProvideDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 77 · function

```
bool FNiagaraEditorTypeUtilities::CanProvideDefaultValue() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 77–77

```
77 Возвращает false
```

<a id="sym-394879"></a>

## FNiagaraEditorTypeUtilities::UpdateVariableWithDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 78 · function

```
void FNiagaraEditorTypeUtilities::UpdateVariableWithDefaultValue(FNiagaraVariable & Variable) const
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-394880"></a>

## FNiagaraEditorTypeUtilities::CanCreateParameterEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 79 · function

```
bool FNiagaraEditorTypeUtilities::CanCreateParameterEditor() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 79–79

```
79 Возвращает false
```

<a id="sym-394881"></a>

## FNiagaraEditorTypeUtilities::CreateParameterEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 80 · function

```
TSharedPtr<SNiagaraParameterEditor> FNiagaraEditorTypeUtilities::CreateParameterEditor(const FNiagaraTypeDefinition & ParameterType,EUnit DisplayUnit,const FNiagaraInputParameterCustomization & WidgetCustomization) const
```

AST · строки 80–80

```
80 Возвращает TSharedPtr<SNiagaraParameterEditor>()
```

<a id="sym-394882"></a>

## FNiagaraEditorTypeUtilities::CanCreateDataInterfaceEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 81 · function

```
bool FNiagaraEditorTypeUtilities::CanCreateDataInterfaceEditor() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 81–81

```
81 Возвращает false
```

<a id="sym-394883"></a>

## FNiagaraEditorTypeUtilities::CreateDataInterfaceEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 82 · function

```
TSharedPtr<SWidget> FNiagaraEditorTypeUtilities::CreateDataInterfaceEditor(UObject * DataInterface,FNotifyValueChanged DataInterfaceChangedHandler) const
```

AST · строки 82–82

```
82 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-394884"></a>

## FNiagaraEditorTypeUtilities::CanHandlePinDefaults

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 83 · function

```
bool FNiagaraEditorTypeUtilities::CanHandlePinDefaults() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 83–83

```
83 Возвращает false
```

<a id="sym-394885"></a>

## FNiagaraEditorTypeUtilities::GetPinDefaultStringFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 84 · function

```
FString FNiagaraEditorTypeUtilities::GetPinDefaultStringFromValue(const FNiagaraVariable & AllocatedVariable) const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает FString()
```

<a id="sym-394886"></a>

## FNiagaraEditorTypeUtilities::SetValueFromPinDefaultString

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 85 · function

```
bool FNiagaraEditorTypeUtilities::SetValueFromPinDefaultString(const FString & StringValue,FNiagaraVariable & Variable) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 85–85

```
85 Возвращает false
```

<a id="sym-394887"></a>

## FNiagaraEditorTypeUtilities::CanSetValueFromDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 86 · function

```
bool FNiagaraEditorTypeUtilities::CanSetValueFromDisplayName() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 86–86

```
86 Возвращает false
```

<a id="sym-394888"></a>

## FNiagaraEditorTypeUtilities::SetValueFromDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 87 · function

```
bool FNiagaraEditorTypeUtilities::SetValueFromDisplayName(const FText & TextValue,FNiagaraVariable & Variable) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 87–87

```
87 Возвращает false
```

<a id="sym-394889"></a>

## FNiagaraEditorTypeUtilities::GetSearchTextFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 88 · function

```
FText FNiagaraEditorTypeUtilities::GetSearchTextFromValue(const FNiagaraVariable & AllocatedVariable) const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает FText()
```

<a id="sym-394890"></a>

## FNiagaraEditorTypeUtilities::GetStackDisplayText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 89 · function

```
FText FNiagaraEditorTypeUtilities::GetStackDisplayText(const FNiagaraVariable & Variable) const
```

AST · строки 89–93

```
91 Объявляет — FString DefaultString = GetPinDefaultStringFromValue(Variable);
92 Возвращает FText::FromString(DefaultString.IsEmpty() ? "[?]" : DefaultString)
```

<a id="sym-394891"></a>

## FNiagaraEditorTypeUtilities::SupportsClipboardPortableValues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 94 · function

```
bool FNiagaraEditorTypeUtilities::SupportsClipboardPortableValues() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 94–94

```
94 Возвращает false
```

<a id="sym-394892"></a>

## FNiagaraEditorTypeUtilities::TryUpdateClipboardPortableValueFromTypedValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 95 · function

```
bool FNiagaraEditorTypeUtilities::TryUpdateClipboardPortableValueFromTypedValue(const FNiagaraTypeDefinition & InSourceType,const FNiagaraVariant & InSourceValue,FNiagaraClipboardPortableValue & InTargetClipboardPortableValue) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 95–95

```
95 Возвращает false
```

<a id="sym-394893"></a>

## FNiagaraEditorTypeUtilities::CanUpdateTypedValueFromClipboardPortableValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 96 · function

```
bool FNiagaraEditorTypeUtilities::CanUpdateTypedValueFromClipboardPortableValue(const FNiagaraClipboardPortableValue & InSourceClipboardPortableValue,const FNiagaraTypeDefinition & InTargetType) const
```

AST · строки 96–100

```
98 Объявляет — FNiagaraVariant Unused;
99 Возвращает TryUpdateTypedValueFromClipboardPortableValue(InSourceClipboardPortableValue, InTargetType, Unused)
```

<a id="sym-394894"></a>

## FNiagaraEditorTypeUtilities::TryUpdateTypedValueFromClipboardPortableValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 101 · function

```
bool FNiagaraEditorTypeUtilities::TryUpdateTypedValueFromClipboardPortableValue(const FNiagaraClipboardPortableValue & InSourceClipboardPortableValue,const FNiagaraTypeDefinition & InTargetType,FNiagaraVariant & InTargetValue) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 101–101

```
101 Возвращает false
```

<a id="sym-394895"></a>

## FNiagaraEditorTypeUtilities::CanBeSelectValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 102 · function

```
bool FNiagaraEditorTypeUtilities::CanBeSelectValue() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 102–102

```
102 Возвращает false
```

<a id="sym-394896"></a>

## FNiagaraEditorTypeUtilities::VariableToSelectNumericValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 103 · function

```
int32 FNiagaraEditorTypeUtilities::VariableToSelectNumericValue(const FNiagaraVariable & InVariableValue) const
```

AST · строки 103–107

```
105 Вызывает unimplemented()
106 Возвращает INDEX_NONE
```

<a id="sym-394897"></a>

## FNiagaraEditorTypeUtilities::GetDebugNameForSelectValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 108 · function

```
FName FNiagaraEditorTypeUtilities::GetDebugNameForSelectValue(const FNiagaraTypeDefinition & ValueType,int32 SelectValue) const
```

AST · строки 108–112

```
110 Вызывает unimplemented()
111 Возвращает NAME_None
```

<a id="sym-394898"></a>

## INiagaraEditorPropertyUtilities::SupportsClipboardPortableValues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 118 · prototype

```
bool INiagaraEditorPropertyUtilities::SupportsClipboardPortableValues() const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-394899"></a>

## INiagaraEditorPropertyUtilities::TryUpdateClipboardPortableValueFromProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 119 · prototype

```
bool INiagaraEditorPropertyUtilities::TryUpdateClipboardPortableValueFromProperty(const IPropertyHandle & InPropertyHandle,FNiagaraClipboardPortableValue & InTargetClipboardPortableValue) const
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-394900"></a>

## INiagaraEditorPropertyUtilities::TryUpdatePropertyFromClipboardPortableValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 120 · prototype

```
bool INiagaraEditorPropertyUtilities::TryUpdatePropertyFromClipboardPortableValue(const FNiagaraClipboardPortableValue & InSourceClipboardPortableValue,IPropertyHandle & InPropertyHandle) const
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-394901"></a>

## FNiagaraEditorPropertyUtilities::SupportsClipboardPortableValues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 126 · function

```
bool FNiagaraEditorPropertyUtilities::SupportsClipboardPortableValues() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 126–126

```
126 Возвращает false
```

<a id="sym-394902"></a>

## FNiagaraEditorPropertyUtilities::TryUpdateClipboardPortableValueFromProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 127 · function

```
bool FNiagaraEditorPropertyUtilities::TryUpdateClipboardPortableValueFromProperty(const IPropertyHandle & InPropertyHandle,FNiagaraClipboardPortableValue & InTargetClipboardPortableValue) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 127–127

```
127 Возвращает false
```

<a id="sym-394903"></a>

## FNiagaraEditorPropertyUtilities::TryUpdatePropertyFromClipboardPortableValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 128 · function

```
bool FNiagaraEditorPropertyUtilities::TryUpdatePropertyFromClipboardPortableValue(const FNiagaraClipboardPortableValue & InSourceClipboardPortableValue,IPropertyHandle & InPropertyHandle) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 128–128

```
128 Возвращает false
```

<a id="sym-394904"></a>

## INiagaraEditorExternalObjectUtilities::~INiagaraEditorExternalObjectUtilities

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 134 · prototype

```
INiagaraEditorExternalObjectUtilities::~INiagaraEditorExternalObjectUtilities()
```

Явное объявление · строки 134–134

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-394905"></a>

## INiagaraEditorExternalObjectUtilities::SupportsClipboardPortableValues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 135 · prototype

```
bool INiagaraEditorExternalObjectUtilities::SupportsClipboardPortableValues() const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-394906"></a>

## INiagaraEditorExternalObjectUtilities::TryUpdateClipboardPortableValueFromObject

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 136 · prototype

```
bool INiagaraEditorExternalObjectUtilities::TryUpdateClipboardPortableValueFromObject(const UObject & InExternalObject,FNiagaraClipboardPortableValue & InTargetClipboardPortableValue) const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-394907"></a>

## FNiagaraEditorExternalObjectUtilities::SupportsClipboardPortableValues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 142 · function

```
bool FNiagaraEditorExternalObjectUtilities::SupportsClipboardPortableValues() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 142–142

```
142 Возвращает false
```

<a id="sym-394908"></a>

## FNiagaraEditorExternalObjectUtilities::TryUpdateClipboardPortableValueFromObject

Plugins/FX/Niagara/Source/NiagaraEditor/Public/INiagaraEditorTypeUtilities.h, строка 143 · function

```
bool FNiagaraEditorExternalObjectUtilities::TryUpdateClipboardPortableValueFromObject(const UObject & InExternalObject,FNiagaraClipboardPortableValue & InTargetClipboardPortableValue) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 143–143

```
143 Возвращает false
```

<a id="sym-394909"></a>

## FNiagaraActionSourceData::FNiagaraActionSourceData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 41 · function

```
FNiagaraActionSourceData::FNiagaraActionSourceData()
```

AST · строки 41–42

```
42 Пустое тело функции.
```

<a id="sym-394910"></a>

## FNiagaraActionSourceData::FNiagaraActionSourceData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 43 · function

```
FNiagaraActionSourceData::FNiagaraActionSourceData(const EScriptSource & InSource,const FText & InSourceText,bool bInDisplaySource=false)
```

AST · строки 43–48

```
45 Записывает в Source значение InSource
46 Записывает в SourceText значение InSourceText
47 Записывает в bDisplaySource значение bInDisplaySource
```

<a id="sym-394911"></a>

## FNiagaraMenuAction::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 58 · prototype

```
FNiagaraMenuAction::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-394912"></a>

## FNiagaraMenuAction::DECLARE_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 60 · prototype

```
FNiagaraMenuAction::DECLARE_DELEGATE(FOnExecuteStackAction)
```

Явное объявление · строки 60–60

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnExecuteStackAction). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-394913"></a>

## FNiagaraMenuAction::DECLARE_DELEGATE_RetVal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 61 · prototype

```
FNiagaraMenuAction::DECLARE_DELEGATE_RetVal(bool,FCanExecuteStackAction)
```

Явное объявление · строки 61–61

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanExecuteStackAction). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-394914"></a>

## FNiagaraMenuAction::FNiagaraMenuAction

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 63 · function

```
FNiagaraMenuAction::FNiagaraMenuAction()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-394915"></a>

## FNiagaraMenuAction::FNiagaraMenuAction

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 64 · prototype

```
FNiagaraMenuAction::FNiagaraMenuAction(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping,FText InKeywords,FOnExecuteStackAction InAction,int32 InSectionID=0)
```

[Разбор связанной реализации](symbols-0383.md#sym-382190)

<a id="sym-394916"></a>

## FNiagaraMenuAction::FNiagaraMenuAction

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 65 · prototype

```
FNiagaraMenuAction::FNiagaraMenuAction(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping,FText InKeywords,FOnExecuteStackAction InAction,FCanExecuteStackAction InCanPerformAction,int32 InSectionID=0)
```

[Разбор связанной реализации](symbols-0383.md#sym-382191)

<a id="sym-394917"></a>

## FNiagaraMenuAction::ExecuteAction

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 67 · function

```
void FNiagaraMenuAction::ExecuteAction()
```

AST · строки 67–73

```
69 Если (CanExecute())
71   Вызывает Action.ExecuteIfBound()
```

<a id="sym-394918"></a>

## FNiagaraMenuAction::CanExecute

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 75 · function

```
bool FNiagaraMenuAction::CanExecute() const
```

AST · строки 75–79

```
78 Возвращает CanPerformAction.IsBound() ? CanPerformAction.Execute() : true
```

<a id="sym-394919"></a>

## FNiagaraMenuAction::GetParameterVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 83 · prototype

```
TOptional<FNiagaraVariable> FNiagaraMenuAction::GetParameterVariable() const
```

[Разбор связанной реализации](symbols-0383.md#sym-382192)

<a id="sym-394920"></a>

## FNiagaraMenuAction::SetParameterVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 84 · prototype

```
void FNiagaraMenuAction::SetParameterVariable(const FNiagaraVariable & InParameterVariable)
```

[Разбор связанной реализации](symbols-0383.md#sym-382193)

<a id="sym-394921"></a>

## FNiagaraMenuAction::SetSectionId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 85 · function

```
void FNiagaraMenuAction::SetSectionId(const int32 NewSectionId)
```

Выполняет присваивание SectionID из NewSectionId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–85

```
85 Записывает в SectionID значение NewSectionId
```

<a id="sym-394922"></a>

## FNiagaraMenuActionCollector::AddAction

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 96 · prototype

```
void FNiagaraMenuActionCollector::AddAction(TSharedPtr<FNiagaraMenuAction> Action,int32 SortOrder)
```

[Разбор связанной реализации](symbols-0383.md#sym-382194)

<a id="sym-394923"></a>

## FNiagaraMenuActionCollector::AddAllActionsTo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 97 · prototype

```
void FNiagaraMenuActionCollector::AddAllActionsTo(FGraphActionListBuilderBase & ActionBuilder)
```

[Разбор связанной реализации](symbols-0383.md#sym-382195)

<a id="sym-394924"></a>

## FNiagaraMenuAction_Base::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 114 · prototype

```
FNiagaraMenuAction_Base::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-394925"></a>

## FNiagaraMenuAction_Base::DECLARE_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 116 · prototype

```
FNiagaraMenuAction_Base::DECLARE_DELEGATE(FOnExecuteAction)
```

Явное объявление · строки 116–116

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnExecuteAction). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-394926"></a>

## FNiagaraMenuAction_Base::DECLARE_DELEGATE_RetVal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 117 · prototype

```
FNiagaraMenuAction_Base::DECLARE_DELEGATE_RetVal(bool,FCanExecuteAction)
```

Явное объявление · строки 117–117

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanExecuteAction). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-394927"></a>

## FNiagaraMenuAction_Base::FNiagaraMenuAction_Base

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 119 · function

```
FNiagaraMenuAction_Base::FNiagaraMenuAction_Base()
```

AST · строки 119–119

```
119 Пустое тело функции.
```

<a id="sym-394928"></a>

## FNiagaraMenuAction_Base::FNiagaraMenuAction_Base

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 120 · prototype

```
FNiagaraMenuAction_Base::FNiagaraMenuAction_Base(FText DisplayName,TArray<FString> InNodeCategories,TOptional<FNiagaraFavoritesActionData> FavoritesActionData,FText InToolTip,FText InKeywords,float InIntrinsicWeightMultiplier=1.f)
```

[Разбор связанной реализации](symbols-0383.md#sym-382197)

<a id="sym-394929"></a>

## FNiagaraMenuAction_Base::UpdateFullSearchText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 122 · prototype

```
void FNiagaraMenuAction_Base::UpdateFullSearchText()
```

[Разбор связанной реализации](symbols-0383.md#sym-382198)

<a id="sym-394930"></a>

## FNiagaraMenuAction_Generic::FNiagaraMenuAction_Generic

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 164 · function

```
FNiagaraMenuAction_Generic::FNiagaraMenuAction_Generic()
```

AST · строки 164–164

```
164 Пустое тело функции.
```

<a id="sym-394931"></a>

## FNiagaraMenuAction_Generic::FNiagaraMenuAction_Generic

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 166 · function

```
FNiagaraMenuAction_Generic::FNiagaraMenuAction_Generic(FOnExecuteAction ExecuteAction,FCanExecuteAction InCanExecuteAction,FText InDisplayName,TArray<FString> InNodeCategories,TOptional<FNiagaraFavoritesActionData> FavoritesActionData,FText InToolTip,FText InKeywords,float InIntrinsicWeightMultiplier=1.f)
```

AST · строки 166–172

```
168 Инициализирует — : FNiagaraMenuAction_Base(InDisplayName, InNodeCategories, FavoritesActionData, InToolTip, InKeywords, InIntrinsicWeightMultiplier)
170 Записывает в Action значение ExecuteAction
171 Записывает в CanExecuteAction значение InCanExecuteAction
```

<a id="sym-394932"></a>

## FNiagaraMenuAction_Generic::FNiagaraMenuAction_Generic

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 174 · function

```
FNiagaraMenuAction_Generic::FNiagaraMenuAction_Generic(FOnExecuteAction ExecuteAction,FText InDisplayName,TArray<FString> InNodeCategories,TOptional<FNiagaraFavoritesActionData> FavoritesActionData,FText InToolTip,FText InKeywords,float InIntrinsicWeightMultiplier=1.f)
```

AST · строки 174–179

```
176 Инициализирует — : FNiagaraMenuAction_Base(InDisplayName, InNodeCategories, FavoritesActionData, InToolTip, InKeywords, InIntrinsicWeightMultiplier)
178 Записывает в Action значение ExecuteAction
```

<a id="sym-394933"></a>

## FNiagaraMenuAction_Generic::Execute

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 181 · function

```
void FNiagaraMenuAction_Generic::Execute()
```

AST · строки 181–194

```
183 Если (CanExecuteAction.IsBound())
185   Если (CanExecuteAction.Execute())
187     Вызывает Action.ExecuteIfBound()
190 Иначе
192   Вызывает Action.ExecuteIfBound()
```

<a id="sym-394934"></a>

## FNiagaraMenuAction_Generic::GetParameterVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 196 · prototype

```
TOptional<FNiagaraVariable> FNiagaraMenuAction_Generic::GetParameterVariable() const
```

[Разбор связанной реализации](symbols-0383.md#sym-382209)

<a id="sym-394935"></a>

## FNiagaraMenuAction_Generic::SetParameterVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 197 · prototype

```
void FNiagaraMenuAction_Generic::SetParameterVariable(const FNiagaraVariable & InParameterVariable)
```

[Разбор связанной реализации](symbols-0383.md#sym-382210)

<a id="sym-394936"></a>

## FNiagaraAction_NewNode::FNiagaraAction_NewNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 210 · function

```
FNiagaraAction_NewNode::FNiagaraAction_NewNode()
```

AST · строки 210–210

```
210 Пустое тело функции.
```

<a id="sym-394937"></a>

## FNiagaraAction_NewNode::FNiagaraAction_NewNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 211 · function

```
FNiagaraAction_NewNode::FNiagaraAction_NewNode(FText InDisplayName,TArray<FString> InNodeCategories,TOptional<FNiagaraFavoritesActionData> FavoritesActionData,FText InToolTip,FText InKeywords,float InIntrinsicWeightMultiplier=1.f)
```

AST · строки 211–215

```
213 Инициализирует — : FNiagaraMenuAction_Generic(FOnExecuteAction(), InDisplayName, InNodeCategories, FavoritesActionData, InToolTip, InKeywords, InIntrinsicWeightMultiplier)
214 Пустое тело функции.
```

<a id="sym-394938"></a>

## FNiagaraAction_NewNode::CreateNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 217 · prototype

```
class:UEdGraphNode * FNiagaraAction_NewNode::CreateNode(UEdGraph * Graph,UEdGraphPin * FromPin,FVector2D NodePosition,bool bSelectNewNode=true) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382207)

<a id="sym-394939"></a>

## FNiagaraAction_NewNode::CreateNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 218 · prototype

```
class:UEdGraphNode * FNiagaraAction_NewNode::CreateNode(UEdGraph * Graph,TArray<UEdGraphPin * > & FromPins,FVector2D NodePosition,bool bSelectNewNode=true) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382208)

<a id="sym-394940"></a>

## FNiagaraParameterAction::FNiagaraParameterAction

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 226 · function

```
FNiagaraParameterAction::FNiagaraParameterAction()
```

AST · строки 226–234

```
227 Инициализирует — : ScriptVar(nullptr) , Parameter(FNiagaraVariable()) , ReferenceCollection() , bIsExternallyReferenced(false) , bIsSourcedFromCustomStackContext(false) , ParametersWithNamespaceModifierRenamePendingWeak()
233 Пустое тело функции.
```

<a id="sym-394941"></a>

## FNiagaraParameterAction::FNiagaraParameterAction

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 236 · prototype

```
FNiagaraParameterAction::FNiagaraParameterAction(const FNiagaraVariable & InParameter,const TArray<FNiagaraGraphParameterReferenceCollection> & InReferenceCollection,FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping,FText InKeywords,TSharedPtr<TArray<FName>> ParametersWithNamespaceModifierRenamePending,int32 InSectionID=0)
```

[Разбор связанной реализации](symbols-0383.md#sym-382199)

<a id="sym-394942"></a>

## FNiagaraParameterAction::FNiagaraParameterAction

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 242 · prototype

```
FNiagaraParameterAction::FNiagaraParameterAction(const FNiagaraVariable & InParameter,FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping,FText InKeywords,TSharedPtr<TArray<FName>> ParametersWithNamespaceModifierRenamePending,int32 InSectionID=0)
```

[Разбор связанной реализации](symbols-0383.md#sym-382200)

<a id="sym-394943"></a>

## FNiagaraParameterAction::FNiagaraParameterAction

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 247 · prototype

```
FNiagaraParameterAction::FNiagaraParameterAction(const UNiagaraScriptVariable * InScriptVar,FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping,FText InKeywords,int32 InSectionID=0)
```

[Разбор связанной реализации](symbols-0383.md#sym-382201)

<a id="sym-394944"></a>

## FNiagaraParameterAction::StaticGetTypeId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 252 · function

```
FName FNiagaraParameterAction::StaticGetTypeId()
```

AST · строки 252–252

```
252 Возвращает FNiagaraEditorStrings::FNiagaraParameterActionId
```

<a id="sym-394945"></a>

## FNiagaraParameterAction::GetTypeId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 253 · function

```
FName FNiagaraParameterAction::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–253

```
253 Возвращает StaticGetTypeId()
```

<a id="sym-394946"></a>

## FNiagaraParameterAction::GetScriptVar

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 255 · prototype

```
const UNiagaraScriptVariable * FNiagaraParameterAction::GetScriptVar() const
```

[Разбор связанной реализации](symbols-0383.md#sym-382202)

<a id="sym-394947"></a>

## FNiagaraParameterAction::GetParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 257 · prototype

```
const FNiagaraVariable & FNiagaraParameterAction::GetParameter() const
```

[Разбор связанной реализации](symbols-0383.md#sym-382203)

<a id="sym-394948"></a>

## FNiagaraParameterAction::GetReferenceCollection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 259 · prototype

```
TArray<FNiagaraGraphParameterReferenceCollection> & FNiagaraParameterAction::GetReferenceCollection()
```

[Разбор связанной реализации](symbols-0383.md#sym-382204)

<a id="sym-394949"></a>

## FNiagaraParameterAction::GetIsNamespaceModifierRenamePending

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 261 · prototype

```
bool FNiagaraParameterAction::GetIsNamespaceModifierRenamePending() const
```

[Разбор связанной реализации](symbols-0383.md#sym-382205)

<a id="sym-394950"></a>

## FNiagaraParameterAction::SetIsNamespaceModifierRenamePending

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 263 · prototype

```
void FNiagaraParameterAction::SetIsNamespaceModifierRenamePending(bool bIsNamespaceModifierRenamePending)
```

[Разбор связанной реализации](symbols-0383.md#sym-382206)

<a id="sym-394951"></a>

## FNiagaraParameterAction::GetIsExternallyReferenced

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 265 · prototype

```
bool FNiagaraParameterAction::GetIsExternallyReferenced() const
```

[Разбор связанной реализации](symbols-0383.md#sym-382211)

<a id="sym-394952"></a>

## FNiagaraParameterAction::SetIsExternallyReferenced

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 267 · prototype

```
void FNiagaraParameterAction::SetIsExternallyReferenced(bool bInIsExternallyReferenced)
```

[Разбор связанной реализации](symbols-0383.md#sym-382212)

<a id="sym-394953"></a>

## FNiagaraParameterAction::GetIsSourcedFromCustomStackContext

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 269 · prototype

```
bool FNiagaraParameterAction::GetIsSourcedFromCustomStackContext() const
```

[Разбор связанной реализации](symbols-0383.md#sym-382213)

<a id="sym-394954"></a>

## FNiagaraParameterAction::SetIsSourcedFromCustomStackContext

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 271 · prototype

```
void FNiagaraParameterAction::SetIsSourcedFromCustomStackContext(bool bInIsSourcedFromCustomStackContext)
```

[Разбор связанной реализации](symbols-0383.md#sym-382214)

<a id="sym-394955"></a>

## FNiagaraScriptParameterAction::FNiagaraScriptParameterAction

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 289 · function

```
FNiagaraScriptParameterAction::FNiagaraScriptParameterAction()
```

AST · строки 289–289

```
289 Пустое тело функции.
```

<a id="sym-394956"></a>

## FNiagaraScriptParameterAction::FNiagaraScriptParameterAction

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 290 · prototype

```
FNiagaraScriptParameterAction::FNiagaraScriptParameterAction(const FNiagaraVariable & InVariable,const FNiagaraVariableMetaData & InVariableMetaData)
```

Реализация для этой записи пока не установлена.

<a id="sym-394957"></a>

## FNiagaraParameterGraphDragOperation::DRAG_DROP_OPERATOR_TYPE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 296 · prototype

```
FNiagaraParameterGraphDragOperation::DRAG_DROP_OPERATOR_TYPE(FNiagaraParameterGraphDragOperation,FGraphSchemaActionDragDropAction)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-394958"></a>

## FNiagaraParameterGraphDragOperation::HoverTargetChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 301 · prototype

```
void FNiagaraParameterGraphDragOperation::HoverTargetChanged()
```

[Разбор связанной реализации](symbols-0383.md#sym-382217)

Комментарий исходника

```
FGraphEditorDragDropAction interface
```

<a id="sym-394959"></a>

## FNiagaraParameterGraphDragOperation::DroppedOnNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 302 · prototype

```
FReply FNiagaraParameterGraphDragOperation::DroppedOnNode(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

[Разбор связанной реализации](symbols-0383.md#sym-382218)

<a id="sym-394960"></a>

## FNiagaraParameterGraphDragOperation::DroppedOnPanel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 303 · prototype

```
FReply FNiagaraParameterGraphDragOperation::DroppedOnPanel(const TSharedRef<class SWidget> & Panel,const FVector2f & ScreenPosition,const FVector2f & GraphPosition,UEdGraph & Graph)
```

[Разбор связанной реализации](symbols-0383.md#sym-382219)

<a id="sym-394961"></a>

## FNiagaraParameterGraphDragOperation::SetAltDrag

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 307 · function

```
void FNiagaraParameterGraphDragOperation::SetAltDrag(bool InIsAltDrag)
```

Выполняет присваивание bAltDrag из InIsAltDrag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 307–307

```
307 Записывает в bAltDrag значение InIsAltDrag
```

<a id="sym-394962"></a>

## FNiagaraParameterGraphDragOperation::SetCtrlDrag

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 310 · function

```
void FNiagaraParameterGraphDragOperation::SetCtrlDrag(bool InIsCtrlDrag)
```

Выполняет присваивание bControlDrag из InIsCtrlDrag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 310–310

```
310 Записывает в bControlDrag значение InIsCtrlDrag
```

<a id="sym-394963"></a>

## FNiagaraParameterGraphDragOperation::IsCurrentlyHoveringNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 313 · prototype

```
bool FNiagaraParameterGraphDragOperation::IsCurrentlyHoveringNode(const UEdGraphNode * TestNode) const
```

[Разбор связанной реализации](symbols-0383.md#sym-382221)

Комментарий исходника

```
Returns true if the drag operation is currently hovering over the supplied node
```

<a id="sym-394964"></a>

## FNiagaraParameterGraphDragOperation::GetSourceAction

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 315 · function

```
const TSharedPtr<FEdGraphSchemaAction> & FNiagaraParameterGraphDragOperation::GetSourceAction() const
```

Границы Ctags · строки 315–315

```
315 Возвращает SourceAction
```

<a id="sym-394965"></a>

## FNiagaraParameterGraphDragOperation::FNiagaraParameterGraphDragOperation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 319 · prototype

```
FNiagaraParameterGraphDragOperation::FNiagaraParameterGraphDragOperation()
```

[Разбор связанной реализации](symbols-0383.md#sym-382215)

Комментарий исходника

```
Constructor
```

<a id="sym-394966"></a>

## FNiagaraParameterGraphDragOperation::FNiagaraParameterNodeConstructionParams::FNiagaraParameterNodeConstructionParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 324 · prototype

```
FNiagaraParameterGraphDragOperation::FNiagaraParameterNodeConstructionParams::FNiagaraParameterNodeConstructionParams()
```

Явное объявление · строки 324–324

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-394967"></a>

## FNiagaraParameterGraphDragOperation::FNiagaraParameterNodeConstructionParams::FNiagaraParameterNodeConstructionParams

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 326 · function

```
FNiagaraParameterGraphDragOperation::FNiagaraParameterNodeConstructionParams::FNiagaraParameterNodeConstructionParams(const UE::Slate::FDeprecateVector2DParameter & InGraphPosition,UEdGraph * InGraph,const FNiagaraVariable & InParameter,const UNiagaraScriptVariable * InScriptVar)
```

AST · строки 326–335

```
331 Инициализирует — : GraphPosition(InGraphPosition) , Graph(InGraph) , Parameter(InParameter) , ScriptVar(InScriptVar)
335 Пустое тело функции.
```

<a id="sym-394968"></a>

## FNiagaraParameterGraphDragOperation::MakeGetMap

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 343 · prototype

```
void FNiagaraParameterGraphDragOperation::MakeGetMap(FNiagaraParameterNodeConstructionParams InParams)
```

[Разбор связанной реализации](symbols-0383.md#sym-382222)

<a id="sym-394969"></a>

## FNiagaraParameterGraphDragOperation::MakeSetMap

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 344 · prototype

```
void FNiagaraParameterGraphDragOperation::MakeSetMap(FNiagaraParameterNodeConstructionParams InParams)
```

[Разбор связанной реализации](symbols-0383.md#sym-382223)

<a id="sym-394970"></a>

## FNiagaraParameterGraphDragOperation::MakeStaticSwitch

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 345 · prototype

```
void FNiagaraParameterGraphDragOperation::MakeStaticSwitch(FNiagaraParameterNodeConstructionParams InParams,const UNiagaraScriptVariable * ScriptVariable)
```

[Разбор связанной реализации](symbols-0383.md#sym-382224)

<a id="sym-394971"></a>

## FNiagaraParameterGraphDragOperation::GetIconVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 347 · prototype

```
EVisibility FNiagaraParameterGraphDragOperation::GetIconVisible() const
```

[Разбор связанной реализации](symbols-0383.md#sym-382225)

<a id="sym-394972"></a>

## FNiagaraParameterGraphDragOperation::GetErrorIconVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 348 · prototype

```
EVisibility FNiagaraParameterGraphDragOperation::GetErrorIconVisible() const
```

[Разбор связанной реализации](symbols-0383.md#sym-382226)

<a id="sym-394973"></a>

## FNiagaraParameterDragOperation::DRAG_DROP_OPERATOR_TYPE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 359 · function

```
FNiagaraParameterDragOperation::DRAG_DROP_OPERATOR_TYPE(FNiagaraParameterDragOperation,FDecoratedDragDropOp)
```

Границы Ctags · строки 359–364

```
363 Пустое тело функции.
```

<a id="sym-394974"></a>

## FNiagaraParameterDragOperation::GetSourceAction

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 366 · function

```
const TSharedPtr<FEdGraphSchemaAction> & FNiagaraParameterDragOperation::GetSourceAction() const
```

Границы Ctags · строки 366–366

```
366 Возвращает SourceAction
```

<a id="sym-394975"></a>

## FNiagaraParameterDragOperation::GetDefaultDecorator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 368 · prototype

```
TSharedPtr<SWidget> FNiagaraParameterDragOperation::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-0383.md#sym-382227)

<a id="sym-394976"></a>

## FNiagaraParameterDragOperation::SetAdditionalText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 370 · function

```
void FNiagaraParameterDragOperation::SetAdditionalText(FText InAdditionalText)
```

Выполняет присваивание CurrentHoverText из InAdditionalText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 370–370

```
370 Записывает в CurrentHoverText значение InAdditionalText
```

<a id="sym-394977"></a>

## FNiagaraParameterDragOperation::IsTextVisible

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 371 · prototype

```
EVisibility FNiagaraParameterDragOperation::IsTextVisible() const
```

[Разбор связанной реализации](symbols-0383.md#sym-382228)

<a id="sym-394978"></a>

## FNiagaraScriptDragOperation::DRAG_DROP_OPERATOR_TYPE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 380 · function

```
FNiagaraScriptDragOperation::DRAG_DROP_OPERATOR_TYPE(FNiagaraScriptDragOperation,FDecoratedDragDropOp)
```

Границы Ctags · строки 380–385

```
384 Пустое тело функции.
```

<a id="sym-394979"></a>

## INiagaraDataInterfaceNodeActionProvider::INiagaraDataInterfaceNodeActionProvider

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 406 · prototype

```
INiagaraDataInterfaceNodeActionProvider::INiagaraDataInterfaceNodeActionProvider()
```

Явное объявление · строки 406–406

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-394980"></a>

## INiagaraDataInterfaceNodeActionProvider::INiagaraDataInterfaceNodeActionProvider

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 407 · prototype

```
INiagaraDataInterfaceNodeActionProvider::INiagaraDataInterfaceNodeActionProvider(INiagaraDataInterfaceNodeActionProvider &)
```

Явное объявление · строки 407–407

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-394981"></a>

## INiagaraDataInterfaceNodeActionProvider::INiagaraDataInterfaceNodeActionProvider

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 408 · prototype

```
INiagaraDataInterfaceNodeActionProvider::INiagaraDataInterfaceNodeActionProvider(INiagaraDataInterfaceNodeActionProvider &&)
```

Явное объявление · строки 408–408

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-394982"></a>

## INiagaraDataInterfaceNodeActionProvider::operator =

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 409 · prototype

```
INiagaraDataInterfaceNodeActionProvider & INiagaraDataInterfaceNodeActionProvider::operator =(INiagaraDataInterfaceNodeActionProvider &)
```

Явное объявление · строки 409–409

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-394983"></a>

## INiagaraDataInterfaceNodeActionProvider::operator =

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 410 · prototype

```
INiagaraDataInterfaceNodeActionProvider & INiagaraDataInterfaceNodeActionProvider::operator =(INiagaraDataInterfaceNodeActionProvider &&)
```

Явное объявление · строки 410–410

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-394984"></a>

## INiagaraDataInterfaceNodeActionProvider::~INiagaraDataInterfaceNodeActionProvider

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 411 · prototype

```
INiagaraDataInterfaceNodeActionProvider::~INiagaraDataInterfaceNodeActionProvider()
```

Явное объявление · строки 411–411

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-394985"></a>

## INiagaraDataInterfaceNodeActionProvider::GetNodeContextMenuActionsImpl

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 414 · function

```
void INiagaraDataInterfaceNodeActionProvider::GetNodeContextMenuActionsImpl(UToolMenu * Menu,UGraphNodeContextMenuContext * Context,const FNiagaraFunctionSignature & Signature) const
```

AST · строки 414–414

```
414 Пустое тело функции.
```

<a id="sym-394986"></a>

## INiagaraDataInterfaceNodeActionProvider::GetInlineNodeContextMenuActionsImpl

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 416 · function

```
void INiagaraDataInterfaceNodeActionProvider::GetInlineNodeContextMenuActionsImpl(UToolMenu * ToolMenu) const
```

AST · строки 416–416

```
416 Пустое тело функции.
```

<a id="sym-394987"></a>

## INiagaraDataInterfaceNodeActionProvider::GetInlineMenuDisplayOptionsImpl

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 418 · function

```
FInlineMenuDisplayOptions INiagaraDataInterfaceNodeActionProvider::GetInlineMenuDisplayOptionsImpl(UClass * DIClass,UEdGraphNode * Source) const
```

AST · строки 418–418

```
418 Возвращает {}
```

<a id="sym-394988"></a>

## INiagaraDataInterfaceNodeActionProvider::CollectAddPinActionsImpl

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 421 · function

```
void INiagaraDataInterfaceNodeActionProvider::CollectAddPinActionsImpl(FNiagaraMenuActionCollector & Collector,UEdGraphPin * AddPin) const
```

AST · строки 421–421

```
421 Пустое тело функции.
```

<a id="sym-394989"></a>

## INiagaraDataInterfaceNodeActionProvider::GetCustomFunctionSpecifierWidgetImpl

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 423 · function

```
TSharedPtr<SWidget> INiagaraDataInterfaceNodeActionProvider::GetCustomFunctionSpecifierWidgetImpl(UNiagaraNodeFunctionCall * FunctionCallNode) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 423–423

```
423 Возвращает nullptr
```

<a id="sym-394990"></a>

## INiagaraDataInterfaceNodeActionProvider::Register

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 426 · prototype

```
void INiagaraDataInterfaceNodeActionProvider::Register()
```

[Разбор связанной реализации](symbols-0395.md#sym-394999)

<a id="sym-394991"></a>

## INiagaraDataInterfaceNodeActionProvider::Unregister

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 429 · prototype

```
void INiagaraDataInterfaceNodeActionProvider::Unregister()
```

[Разбор связанной реализации](symbols-0395.md#sym-395000)

<a id="sym-394992"></a>

## INiagaraDataInterfaceNodeActionProvider::GetNodeContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 432 · prototype

```
void INiagaraDataInterfaceNodeActionProvider::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context,const FNiagaraFunctionSignature & Signature)
```

[Разбор связанной реализации](symbols-0396.md#sym-395001)

<a id="sym-394993"></a>

## INiagaraDataInterfaceNodeActionProvider::GetNodeContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 434 · prototype

```
void INiagaraDataInterfaceNodeActionProvider::GetNodeContextMenuActions(UClass * DIClass,UToolMenu * Menu,UGraphNodeContextMenuContext * Context,const FNiagaraFunctionSignature & Signature)
```

[Разбор связанной реализации](symbols-0383.md#sym-382229)

<a id="sym-394994"></a>

## INiagaraDataInterfaceNodeActionProvider::GetInlineNodeContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 436 · prototype

```
void INiagaraDataInterfaceNodeActionProvider::GetInlineNodeContextMenuActions(UClass * DIClass,UToolMenu * ToolMenu)
```

[Разбор связанной реализации](symbols-0383.md#sym-382230)

<a id="sym-394995"></a>

## INiagaraDataInterfaceNodeActionProvider::GetInlineMenuDisplayOptions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 438 · prototype

```
FInlineMenuDisplayOptions INiagaraDataInterfaceNodeActionProvider::GetInlineMenuDisplayOptions(UClass * DIClass,UEdGraphNode * Source)
```

[Разбор связанной реализации](symbols-0383.md#sym-382231)

<a id="sym-394996"></a>

## INiagaraDataInterfaceNodeActionProvider::CollectAddPinActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 441 · prototype

```
void INiagaraDataInterfaceNodeActionProvider::CollectAddPinActions(FNiagaraMenuActionCollector & Collector,UEdGraphPin * AddPin)
```

[Разбор связанной реализации](symbols-0396.md#sym-395002)

<a id="sym-394997"></a>

## INiagaraDataInterfaceNodeActionProvider::CollectAddPinActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 443 · prototype

```
void INiagaraDataInterfaceNodeActionProvider::CollectAddPinActions(UClass * DIClass,FNiagaraMenuActionCollector & Collector,UEdGraphPin * AddPin)
```

[Разбор связанной реализации](symbols-0383.md#sym-382232)

<a id="sym-394998"></a>

## INiagaraDataInterfaceNodeActionProvider::GetCustomFunctionSpecifierWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 445 · prototype

```
TSharedPtr<SWidget> INiagaraDataInterfaceNodeActionProvider::GetCustomFunctionSpecifierWidget(UClass * DIClass,UNiagaraNodeFunctionCall * FunctionCallNode)
```

[Разбор связанной реализации](symbols-0383.md#sym-382233)

<a id="sym-394999"></a>

## INiagaraDataInterfaceNodeActionProvider::Register

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 452 · function

```
void INiagaraDataInterfaceNodeActionProvider::Register()
```

AST · строки 452–456

```
454 Объявляет — TUniquePtr<INiagaraDataInterfaceNodeActionProvider>& Provider = RegisteredActionProviders.FindOrAdd(DIClass::StaticClass()->GetFName());
455 Записывает в Provider значение MakeUnique<ActionProviderClass>()
```

<a id="sym-395000"></a>

## INiagaraDataInterfaceNodeActionProvider::Unregister

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraActions.h, строка 459 · function

```
void INiagaraDataInterfaceNodeActionProvider::Unregister()
```

AST · строки 459–462

```
461 Вызывает RegisteredActionProviders.Remove(DIClass::StaticClass()->GetFName())
```

