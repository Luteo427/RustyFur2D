# Записи 677001–678000

[По модулям](README.md) · [Предыдущий том](symbols-0677.md) · [Следующий том](symbols-0679.md)

<a id="sym-677001"></a>

## Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e003b02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3502 · function

```
Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e003b02()
```

Лямбда AST · строки 3502–3502

```
3502 Захват лямбды — [this]
3502 Возвращает CanPromoteToDeferredVariable()
```

<a id="sym-677002"></a>

## Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e003c02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3515 · function

```
Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e003c02()
```

Лямбда AST · строки 3515–3515

```
3515 Захват лямбды — [this]
3515 Вызывает MetasoundGraphEditor->OnAlignTop()
```

<a id="sym-677003"></a>

## Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e003d02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3518 · function

```
Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e003d02()
```

Лямбда AST · строки 3518–3518

```
3518 Захват лямбды — [this]
3518 Вызывает MetasoundGraphEditor->OnAlignMiddle()
```

<a id="sym-677004"></a>

## Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e003e02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3521 · function

```
Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e003e02()
```

Лямбда AST · строки 3521–3521

```
3521 Захват лямбды — [this]
3521 Вызывает MetasoundGraphEditor->OnAlignBottom()
```

<a id="sym-677005"></a>

## Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e003f02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3524 · function

```
Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e003f02()
```

Лямбда AST · строки 3524–3524

```
3524 Захват лямбды — [this]
3524 Вызывает MetasoundGraphEditor->OnAlignLeft()
```

<a id="sym-677006"></a>

## Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e004002

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3527 · function

```
Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e004002()
```

Лямбда AST · строки 3527–3527

```
3527 Захват лямбды — [this]
3527 Вызывает MetasoundGraphEditor->OnAlignCenter()
```

<a id="sym-677007"></a>

## Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e004102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3530 · function

```
Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e004102()
```

Лямбда AST · строки 3530–3530

```
3530 Захват лямбды — [this]
3530 Вызывает MetasoundGraphEditor->OnAlignRight()
```

<a id="sym-677008"></a>

## Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e004202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3533 · function

```
Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e004202()
```

Лямбда AST · строки 3533–3533

```
3533 Захват лямбды — [this]
3533 Вызывает MetasoundGraphEditor->OnStraightenConnections()
```

<a id="sym-677009"></a>

## Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e004302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3537 · function

```
Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e004302()
```

Лямбда AST · строки 3537–3537

```
3537 Захват лямбды — [this]
3537 Вызывает MetasoundGraphEditor->OnDistributeNodesH()
```

<a id="sym-677010"></a>

## Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e004402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3540 · function

```
Metasound::Editor::FEditor::CreateGraphEditorWidget::__anone2013e004402()
```

Лямбда AST · строки 3540–3540

```
3540 Захват лямбды — [this]
3540 Вызывает MetasoundGraphEditor->OnDistributeNodesV()
```

<a id="sym-677011"></a>

## Metasound::Editor::FEditor::GetGraphAppearance

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3575 · function

```
FGraphAppearanceInfo Metasound::Editor::FEditor::GetGraphAppearance() const
```

AST · строки 3575–3587

```
3577 Объявляет — FGraphAppearanceInfo AppearanceInfo;
3579 Если (UObject* MetaSound = GetMetasoundObject())
3581   Объявляет — const FMetasoundAssetBase* MetaSoundAsset = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(MetaSound);
3582   Вызывает check(MetaSoundAsset)
3583   Записывает в AppearanceInfo.CornerText значение MetaSoundAsset->GetDisplayName()
3586 Возвращает AppearanceInfo
```

<a id="sym-677012"></a>

## Metasound::Editor::FEditor::OnSelectedNodesChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3589 · function

```
void Metasound::Editor::FEditor::OnSelectedNodesChanged(const TSet<UObject * > & InSelectedNodes)
```

AST · строки 3589–3617

```
3591 Объявляет — TArray<UObject*> Selection;
3592 Перебор — for (UObject* NodeObject : InSelectedNodes)
3594   Если (UMetasoundEditorGraphInputNode* InputNode = Cast<UMetasoundEditorGraphInputNode>(NodeObject))
3596     Вызывает Selection.Add(InputNode->Input)
3598   Иначе
3598     Если (UMetasoundEditorGraphOutputNode* OutputNode = Cast<UMetasoundEditorGraphOutputNode>(NodeObject))
3600       Вызывает Selection.Add(OutputNode->Output)
3602     Иначе
3602       Если (UMetasoundEditorGraphVariableNode* VariableNode = Cast<UMetasoundEditorGraphVariableNode>(NodeObject))
3604         Вызывает Selection.Add(VariableNode->Variable)
3606       Иначе
3608         Вызывает Selection.Add(NodeObject)
3612 Если (GraphMembersMenu.IsValid() && !bManuallyClearingGraphSelection)
3614   Вызывает GraphMembersMenu->SelectItemByName(FName())
3616 Вызывает SetSelection(Selection)
```

<a id="sym-677013"></a>

## Metasound::Editor::FEditor::OnNodeTitleCommitted

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3619 · function

```
void Metasound::Editor::FEditor::OnNodeTitleCommitted(const FText & NewText,ETextCommit::Type CommitInfo,UEdGraphNode * NodeBeingChanged)
```

AST · строки 3619–3627

```
3621 Если (NodeBeingChanged)
3623   Объявляет — const FScopedTransaction Transaction(TEXT(""), LOCTEXT("RenameNode", "Rename Node"), NodeBeingChanged);
3624   Вызывает NodeBeingChanged->Modify()
3625   Вызывает NodeBeingChanged->OnRenameNode(NewText.ToString())
```

<a id="sym-677014"></a>

## Metasound::Editor::FEditor::DeleteInterfaceItem

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3629 · function

```
void Metasound::Editor::FEditor::DeleteInterfaceItem(TSharedPtr<FMetasoundGraphMemberSchemaAction> ActionToDelete)
```

AST · строки 3629–3688

```
3631 Объявляет — using namespace Metasound::Frontend;
3632 Если (!Builder.IsValid())
3634   Завершает вызов без значения
3637 Объявляет — UObject* MetaSound = GetMetasoundObject();
3638 Если (!MetaSound)
3640   Завершает вызов без значения
3643 Объявляет — UMetasoundEditorGraphMember* GraphMember = ActionToDelete->GetGraphMember();
3644 Если (ensure(GraphMember))
3646   Объявляет — const FGuid MemberID = GraphMember->GetMemberID();
3647   Объявляет — UMetasoundEditorGraph& Graph = GetMetaSoundGraphChecked();
3648   Объявляет — UMetasoundEditorGraphMember* NextToSelect = Graph.FindAdjacentMember(*GraphMember);
3651   Объявляет — const FScopedTransaction Transaction(LOCTEXT("MetaSoundEditorDeleteSelectedMember", "Delete MetaSound Graph Member"));
3652   Вызывает MetaSound->Modify()
3653   Вызывает Graph.Modify()
3654   Вызывает GraphMember->Modify()
3656   Объявляет — const bool bRemovedMetadata = Builder->ClearMemberMetadata(GraphMember->GetMemberID());
3657   Если (bRemovedMetadata)
3659     Объявляет — const FName MemberName = GraphMember->GetMemberName();
3660     Объявляет — EMetaSoundBuilderResult Result = EMetaSoundBuilderResult::Failed;
3661     Если (GraphMember->IsA<UMetasoundEditorGraphInput>())
3663       Вызывает Builder->RemoveGraphInput(MemberName, Result)
3665     Иначе
3665       Если (GraphMember->IsA<UMetasoundEditorGraphOutput>())
3667         Вызывает Builder->RemoveGraphOutput(MemberName, Result)
3669       Иначе
3669         Если (UMetasoundEditorGraphVariable* Variable = Cast<UMetasoundEditorGraphVariable>(GraphMember))
3671           Вызывает Builder->RemoveGraphVariable(MemberName, Result)
3673     Вызывает ensure(Result == EMetaSoundBuilderResult::Succeeded)
3677   Если (NextToSelect && GraphMembersMenu.IsValid())
3679     Если (GraphMembersMenu->SelectItemByName(NextToSelect->GetMemberName(), ESelectInfo::Direct, static_cast<int32>(NextToSelect->GetSectionID())))
3681       Объявляет — const TArray<UObject*> GraphMembersToSelect { NextToSelect };
3682       Вызывает SetSelection(GraphMembersToSelect)
3687 Вызывает FGraphBuilder::RegisterGraphWithFrontend(*MetaSound)
```

<a id="sym-677015"></a>

## Metasound::Editor::FEditor::DeleteSelected

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3690 · function

```
void Metasound::Editor::FEditor::DeleteSelected()
```

AST · строки 3690–3704

```
3692 Объявляет — using namespace Frontend;
3694 Если (!IsGraphEditable())
3696   Завершает вызов без значения
3699 Если (CanDeleteNodes())
3701   Вызывает DeleteSelectedNodes()
3703 Вызывает DeleteSelectedInterfaceItems()
```

<a id="sym-677016"></a>

## Metasound::Editor::FEditor::DeleteSelectedNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3706 · function

```
void Metasound::Editor::FEditor::DeleteSelectedNodes()
```

AST · строки 3706–3739

```
3708 Объявляет — using namespace Metasound::Frontend;
3710 Объявляет — const FGraphPanelSelectionSet SelectedNodes = MetasoundGraphEditor->GetSelectedNodes();
3711 Вызывает MetasoundGraphEditor->ClearSelectionSet()
3713 Объявляет — UObject* MetaSound = GetMetasoundObject();
3714 Если (!MetaSound)
3716   Завершает вызов без значения
3719 Объявляет — const FScopedTransaction Transaction(LOCTEXT("MetaSoundEditorDeleteSelectedNode2", "Delete Selected MetaSound Node(s)"));
3720 Вызывает check(MetaSound)
3721 Вызывает MetaSound->Modify()
3722 Объявляет — UEdGraph* Graph = MetasoundGraphEditor->GetCurrentGraph();
3723 Вызывает check(Graph)
3724 Вызывает Graph->Modify()
3725 Перебор — for (UObject* NodeObj : SelectedNodes)
3727   Если (UMetasoundEditorGraphNode* Node = Cast<UMetasoundEditorGraphNode>(NodeObj))
3729     Если (Node->CanUserDeleteNode())
3731       Вызывает Node->RemoveFromDocument()
3734   Иначе
3734     Если (UMetasoundEditorGraphCommentNode* CommentNode = Cast<UMetasoundEditorGraphCommentNode>(NodeObj))
3736       Вызывает CommentNode->RemoveFromDocument()
```

<a id="sym-677017"></a>

## Metasound::Editor::FEditor::DeleteSelectedInterfaceItems

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3741 · function

```
void Metasound::Editor::FEditor::DeleteSelectedInterfaceItems()
```

AST · строки 3741–3794

```
3743 Если (!IsGraphEditable() || !GraphMembersMenu.IsValid())
3745   Завершает вызов без значения
3748 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction>> Actions;
3749 Вызывает GraphMembersMenu->GetSelectedActions(Actions)
3750 Если (Actions.IsEmpty())
3752   Завершает вызов без значения
3755 Объявляет — TSharedPtr<FMetasoundGraphMemberSchemaAction> ActionToDelete;
3756 Перебор — for (const TSharedPtr<FEdGraphSchemaAction>& Action : Actions)
3758   Объявляет — TSharedPtr<FMetasoundGraphMemberSchemaAction> MetasoundAction = StaticCastSharedPtr<FMetasoundGraphMemberSchemaAction>(Action);
3759   Если (MetasoundAction.IsValid())
3761     Объявляет — const UMetasoundEditorGraphMember* GraphMember = MetasoundAction->GetGraphMember();
3762     Если (ensure(nullptr != GraphMember))
3764       Объявляет — const FMetasoundFrontendVersion* InterfaceVersion = nullptr;
3765       Если (const UMetasoundEditorGraphVertex* Vertex = Cast<UMetasoundEditorGraphVertex>(GraphMember))
3767         Записывает в InterfaceVersion значение &Vertex->GetInterfaceVersion()
3770       Если (InterfaceVersion && InterfaceVersion->IsValid())
3772         Если (MetasoundGraphEditor.IsValid())
3774           Объявляет — const FText Notification = FText::Format(LOCTEXT("CannotDeleteInterfaceMemberNotificationFormat", "Cannot delete individual member of interface '{0}'."), FText::FromName(InterfaceVersion->Name));
3775           Объявляет — FNotificationInfo Info(Notification);
3776           Записывает в Info.bFireAndForget значение true
3777           Записывает в Info.bUseSuccessFailIcons значение false
3778           Записывает в Info.ExpireDuration значение 5.0f
3780           Вызывает MetasoundGraphEditor->AddNotification(Info, false /* bSuccess */)
3783       Иначе
3785         Записывает в ActionToDelete значение MetasoundAction
3786         Если (ActionToDelete.IsValid())
3788           Вызывает DeleteInterfaceItem(ActionToDelete)
```

<a id="sym-677018"></a>

## Metasound::Editor::FEditor::CutSelectedNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3796 · function

```
void Metasound::Editor::FEditor::CutSelectedNodes()
```

AST · строки 3796–3832

```
3798 Вызывает CopySelectedNodes()
3801 Объявляет — const FGraphPanelSelectionSet OldSelectedNodes = MetasoundGraphEditor->GetSelectedNodes();
3804 Объявляет — FGraphPanelSelectionSet RemainingNodes;
3805 Вызывает MetasoundGraphEditor->ClearSelectionSet()
3807 Цикл — for (FGraphPanelSelectionSet::TConstIterator SelectedIter(OldSelectedNodes); SelectedIter; ++SelectedIter)
3809   Объявляет — UEdGraphNode* Node = Cast<UEdGraphNode>(*SelectedIter);
3810   Если (Node && Node->CanUserDeleteNode())
3812     Вызывает MetasoundGraphEditor->SetNodeSelection(Node, true)
3814   Иначе
3816     Вызывает RemainingNodes.Add(Node)
3821 Вызывает DeleteSelectedNodes()
3824 Вызывает MetasoundGraphEditor->ClearSelectionSet()
3825 Перебор — for (UObject* RemainingNode : RemainingNodes)
3827   Если (UEdGraphNode* Node = Cast<UEdGraphNode>(RemainingNode))
3829     Вызывает MetasoundGraphEditor->SetNodeSelection(Node, true)
```

<a id="sym-677019"></a>

## Metasound::Editor::FEditor::ExportNodesToText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3834 · function

```
void Metasound::Editor::FEditor::ExportNodesToText(FString & OutText) const
```

AST · строки 3834–3846

```
3836 Объявляет — const FGraphPanelSelectionSet& SelectedNodes = MetasoundGraphEditor->GetSelectedNodes();
3837 Перебор — for (UObject* Object : SelectedNodes)
3839   Если (UMetasoundEditorGraphNode* Node = Cast<UMetasoundEditorGraphNode>(Object))
3841     Вызывает Node->CacheBreadcrumb()
3845 Вызывает FEdGraphUtilities::ExportNodesToText(SelectedNodes, OutText)
```

<a id="sym-677020"></a>

## Metasound::Editor::FEditor::CopySelectedNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3848 · function

```
void Metasound::Editor::FEditor::CopySelectedNodes() const
```

AST · строки 3848–3853

```
3850 Объявляет — FString NodeString;
3851 Вызывает ExportNodesToText(NodeString)
3852 Вызывает FPlatformApplicationMisc::ClipboardCopy(*NodeString)
```

<a id="sym-677021"></a>

## Metasound::Editor::FEditor::CanDuplicateNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3855 · function

```
bool Metasound::Editor::FEditor::CanDuplicateNodes() const
```

AST · строки 3855–3886

```
3857 Если (!IsGraphEditable())
3859   Возвращает false
3863 Объявляет — const FGraphPanelSelectionSet& SelectedNodes = MetasoundGraphEditor->GetSelectedNodes();
3864 Цикл — for (FGraphPanelSelectionSet::TConstIterator SelectedIter(SelectedNodes); SelectedIter; ++SelectedIter)
3866   Объявляет — UEdGraphNode* Node = Cast<UEdGraphNode>(*SelectedIter);
3867   Если (!Node)
3869     Возвращает false
3873 Объявляет — FString NodeString;
3874 Вызывает FEdGraphUtilities::ExportNodesToText(SelectedNodes, NodeString)
3876 Объявляет — FMetasoundAssetBase* MetaSoundAsset = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(GetMetasoundObject());
3877 Вызывает check(MetaSoundAsset)
3879 Объявляет — UEdGraph* Graph = MetaSoundAsset->GetGraph();
3880 Если (!Graph)
3882   Возвращает false
3885 Возвращает FEdGraphUtilities::CanImportNodesFromText(Graph, NodeString)
```

<a id="sym-677022"></a>

## Metasound::Editor::FEditor::CanDeleteNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3888 · function

```
bool Metasound::Editor::FEditor::CanDeleteNodes() const
```

AST · строки 3888–3910

```
3890 Если (MetasoundGraphEditor->GetSelectedNodes().IsEmpty())
3892   Возвращает false
3895 Объявляет — const FGraphPanelSelectionSet& SelectedNodes = MetasoundGraphEditor->GetSelectedNodes();
3896 Цикл — for (FGraphPanelSelectionSet::TConstIterator SelectedIter(SelectedNodes); SelectedIter; ++SelectedIter)
3900   Объявляет — UEdGraphNode* Node = Cast<UEdGraphNode>(*SelectedIter);
3901   Если (Node && Node->CanUserDeleteNode())
3903     Если (IsGraphEditable())
3905       Возвращает true
3909 Возвращает false
```

<a id="sym-677023"></a>

## Metasound::Editor::FEditor::CanDeleteInterfaceItems

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3912 · function

```
bool Metasound::Editor::FEditor::CanDeleteInterfaceItems() const
```

AST · строки 3912–3961

```
3914 Если (!IsGraphEditable())
3916   Возвращает false
3919 Если (!GraphMembersMenu.IsValid())
3921   Возвращает false
3924 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction>> Actions;
3925 Вызывает GraphMembersMenu->GetSelectedActions(Actions)
3927 Если (Actions.IsEmpty())
3929   Возвращает false
3932 Объявляет — TSharedPtr<FMetasoundGraphMemberSchemaAction> ActionToDelete;
3933 Перебор — for (const TSharedPtr<FEdGraphSchemaAction>& Action : Actions)
3935   Объявляет — TSharedPtr<FMetasoundGraphMemberSchemaAction> MetasoundAction = StaticCastSharedPtr<FMetasoundGraphMemberSchemaAction>(Action);
3936   Если (MetasoundAction.IsValid())
3938     Объявляет — const UMetasoundEditorGraphMember* GraphMember = MetasoundAction->GetGraphMember();
3939     Если (ensure(nullptr != GraphMember))
3941       Объявляет — const FMetasoundFrontendVersion* InterfaceVersion = nullptr;
3942       Если (const UMetasoundEditorGraphVertex* Vertex = Cast<UMetasoundEditorGraphVertex>(GraphMember))
3944         Записывает в InterfaceVersion значение &Vertex->GetInterfaceVersion()
3948       Объявляет — const bool bIsInterfaceMember = InterfaceVersion && InterfaceVersion->IsValid();
3949       Если (!bIsInterfaceMember)
3951         Возвращает true
3954     Иначе
3956       Возвращает true
3960 Возвращает false
```

<a id="sym-677024"></a>

## Metasound::Editor::FEditor::DuplicateNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3963 · function

```
void Metasound::Editor::FEditor::DuplicateNodes()
```

AST · строки 3963–3967

```
3965 Вызывает ExportNodesToText(NodeTextToPaste)
3966 Вызывает PasteNodes(nullptr, LOCTEXT("MetaSoundEditorDuplicate", "Duplicate MetaSound Node(s)"))
```

<a id="sym-677025"></a>

## Metasound::Editor::FEditor::PasteNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3969 · function

```
void Metasound::Editor::FEditor::PasteNodes(const FVector2D * InLocation)
```

AST · строки 3969–3972

```
3971 Вызывает PasteNodes(InLocation, LOCTEXT("MetaSoundEditorPaste", "Paste MetaSound Node(s)"))
```

<a id="sym-677026"></a>

## Metasound::Editor::FEditor::PasteNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 3974 · function

```
void Metasound::Editor::FEditor::PasteNodes(const FVector2D * InLocation,const FText & InTransactionText)
```

AST · строки 3974–4023

```
3976 Объявляет — using namespace Frontend;
3978 Объявляет — FVector2D Location;
3979 Если (InLocation)
3981   Записывает в Location значение *InLocation
3983 Иначе
3985   Вызывает check(MetasoundGraphEditor)
3986   Записывает в Location значение MetasoundGraphEditor->GetPasteLocation2f()
3989 Объявляет — FDocumentPasteNotifications Notifications;
3990 Объявляет — TArray<UEdGraphNode*> PastedNodes = FDocumentClipboardUtils::PasteClipboardString(InTransactionText, NodeTextToPaste, Location, *GetMetasoundObject(), Notifications);
3993 Если (Notifications.bPastedNodesCreateLoop)
3995   Вызывает NotifyNodePasteFailure_ReferenceLoop()
3998 Если (Notifications.bPastedNodesAddMultipleVariableSetters)
4000   Вызывает NotifyNodePasteFailure_MultipleVariableSetters()
4003 Если (Notifications.bPastedNodesAddMultipleOutputNodes)
4005   Вызывает NotifyNodePasteFailure_MultipleOutputs()
4009 Если (!PastedNodes.IsEmpty())
4011   Вызывает MetasoundGraphEditor->ClearSelectionSet()
4014   Перебор — for (UEdGraphNode* GraphNode : PastedNodes)
4016     Вызывает MetasoundGraphEditor->SetNodeSelection(GraphNode, true)
4019   Вызывает MetasoundGraphEditor->NotifyGraphChanged()
4022 Вызывает NodeTextToPaste.Empty()
```

<a id="sym-677027"></a>

## Metasound::Editor::FEditor::CanRenameSelectedNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4025 · function

```
bool Metasound::Editor::FEditor::CanRenameSelectedNodes() const
```

AST · строки 4025–4052

```
4027 Если (!IsGraphEditable())
4029   Возвращает false
4032 Объявляет — const FGraphPanelSelectionSet& SelectedNodes = MetasoundGraphEditor->GetSelectedNodes();
4033 Цикл — for (FGraphPanelSelectionSet::TConstIterator SelectedIter(SelectedNodes); SelectedIter; ++SelectedIter)
4036   Объявляет — const UEdGraphNode* Node = Cast<UEdGraphNode>(*SelectedIter);
4037   Если (Node && Node->GetCanRenameNode())
4039     Возвращает true
4043   Если (const UMetasoundEditorGraphMemberNode* MemberNode = Cast<UMetasoundEditorGraphMemberNode>(*SelectedIter))
4045     Если (const UMetasoundEditorGraphMember* Member = MemberNode->GetMember())
4047       Возвращает Member->CanRename()
4051 Возвращает false
```

<a id="sym-677028"></a>

## Metasound::Editor::FEditor::CanRenameSelectedInterfaceItems

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4054 · function

```
bool Metasound::Editor::FEditor::CanRenameSelectedInterfaceItems() const
```

AST · строки 4054–4080

```
4056 Если (GraphMembersMenu.IsValid())
4058   Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction>> Actions;
4059   Вызывает GraphMembersMenu->GetSelectedActions(Actions)
4061   Если (!Actions.IsEmpty())
4063     Перебор — for (const TSharedPtr<FEdGraphSchemaAction>& Action : Actions)
4065       Объявляет — TSharedPtr<FMetasoundGraphMemberSchemaAction> MetasoundAction = StaticCastSharedPtr<FMetasoundGraphMemberSchemaAction>(Action);
4066       Если (MetasoundAction.IsValid())
4068         Если (const UMetasoundEditorGraphMember* GraphMember = MetasoundAction->GetGraphMember())
4070           Если (GraphMember->CanRename())
4072             Возвращает true
4079 Возвращает false
```

<a id="sym-677029"></a>

## Metasound::Editor::FEditor::GetConnectionManager

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4082 · function

```
FGraphConnectionManager & Metasound::Editor::FEditor::GetConnectionManager()
```

Границы Ctags · строки 4082–4085

```
4084 Возвращает *GraphConnectionManager.Get()
```

<a id="sym-677030"></a>

## Metasound::Editor::FEditor::GetConnectionManager

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4087 · function

```
const FGraphConnectionManager & Metasound::Editor::FEditor::GetConnectionManager() const
```

Границы Ctags · строки 4087–4090

```
4089 Возвращает *GraphConnectionManager.Get()
```

<a id="sym-677031"></a>

## Metasound::Editor::FEditor::GetAudioComponent

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4092 · function

```
UAudioComponent * Metasound::Editor::FEditor::GetAudioComponent() const
```

AST · строки 4092–4101

```
4095 Если (IsPlaying())
4097   Возвращает GEditor->GetPreviewAudioComponent()
4100 Возвращает nullptr
```

<a id="sym-677032"></a>

## Metasound::Editor::FEditor::GetDocumentTemplate

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4103 · function

```
const Frontend::FMetaSoundTemplate * Metasound::Editor::FEditor::GetDocumentTemplate() const
```

AST · строки 4103–4111

```
4105 Если (const FMetaSoundFrontendDocumentBuilder* DocBuilder = GetFrontendBuilder())
4107   Возвращает DocBuilder->GetConstDocumentTemplate().GetPtr()
4110 Возвращает nullptr
```

<a id="sym-677033"></a>

## Metasound::Editor::FEditor::GetFrontendBuilder

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4113 · function

```
FMetaSoundFrontendDocumentBuilder * Metasound::Editor::FEditor::GetFrontendBuilder() const
```

AST · строки 4113–4125

```
4115 Если (Builder.IsValid())
4117   Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetBuilder();
4118   Если (DocBuilder.IsValid())
4120     Возвращает &DocBuilder
4124 Возвращает nullptr
```

<a id="sym-677034"></a>

## Metasound::Editor::FEditor::RenameSelectedNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4127 · function

```
void Metasound::Editor::FEditor::RenameSelectedNode()
```

AST · строки 4127–4176

```
4129 Если (!GraphMembersMenu.IsValid())
4131   Завершает вызов без значения
4134 Объявляет — const FGraphPanelSelectionSet SelectedNodes = MetasoundGraphEditor->GetSelectedNodes();
4135 Объявляет — const UMetasoundEditorGraphMember* ToRename = nullptr;
4136 Цикл — for (FGraphPanelSelectionSet::TConstIterator SelectedIter(SelectedNodes); SelectedIter; ++SelectedIter)
4139   Объявляет — UEdGraphNode* Node = Cast<UEdGraphNode>(*SelectedIter);
4140   Если (Node && Node->GetCanRenameNode())
4142     Если (TSharedPtr<SGraphEditor> GraphEditor = GetGraphEditor())
4144       Если (GraphEditor->IsNodeTitleVisible(Node, /*bRequestRename=*/ false))
4146         Вызывает GraphEditor->IsNodeTitleVisible(Node, /*bRequestRename=*/ true)
4148       Иначе
4150         Вызывает GraphEditor->JumpToNode(Node, /*bRequestRename=*/true)
4152       Завершает вызов без значения
4157   Если (UMetasoundEditorGraphMemberNode* MemberNode = Cast<UMetasoundEditorGraphMemberNode>(*SelectedIter))
4159     Если (const UMetasoundEditorGraphMember* Member = MemberNode->GetMember())
4161       Если (Member->CanRename())
4163         Записывает в ToRename значение Member
4164         Выходит из ближайшего цикла или switch — break;
4170 Если (ToRename)
4172   Вызывает GraphMembersMenu->SelectItemByName(ToRename->GetMemberName(), ESelectInfo::Direct, static_cast<int32>(ToRename->GetSectionID()))
4173   Вызывает GraphMembersMenu->RefreshAllActions(/*bPreserveExpansion=*/ true, /*bHandleOnSelectionEvent=*/ true)
4174   Вызывает GraphMembersMenu->OnRequestRenameOnActionNode()
```

<a id="sym-677035"></a>

## Metasound::Editor::FEditor::RenameSelectedInterfaceItem

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4178 · function

```
void Metasound::Editor::FEditor::RenameSelectedInterfaceItem()
```

AST · строки 4178–4204

```
4180 Если (GraphMembersMenu.IsValid())
4182   Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction>> Actions;
4183   Вызывает GraphMembersMenu->GetSelectedActions(Actions)
4185   Если (!Actions.IsEmpty())
4187     Перебор — for (const TSharedPtr<FEdGraphSchemaAction>& Action : Actions)
4189       Объявляет — TSharedPtr<FMetasoundGraphMemberSchemaAction> MetasoundAction = StaticCastSharedPtr<FMetasoundGraphMemberSchemaAction>(Action);
4190       Если (MetasoundAction.IsValid())
4192         Если (const UMetasoundEditorGraphMember* GraphMember = MetasoundAction->GetGraphMember())
4194           Если (GraphMember->CanRename())
4196             Вызывает GraphMembersMenu->RefreshAllActions(/*bPreserveExpansion=*/ true, /*bHandleOnSelectionEvent=*/ true)
4197             Вызывает GraphMembersMenu->OnRequestRenameOnActionNode()
```

<a id="sym-677036"></a>

## Metasound::Editor::FEditor::CanDuplicateSelectedMemberItems

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4206 · function

```
bool Metasound::Editor::FEditor::CanDuplicateSelectedMemberItems() const
```

AST · строки 4206–4242

```
4208 Если (!IsGraphEditable())
4210   Возвращает false
4213 Если (!GraphMembersMenu.IsValid())
4215   Возвращает false
4218 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction>> Actions;
4219 Вызывает GraphMembersMenu->GetSelectedActions(Actions)
4221 Если (Actions.IsEmpty())
4223   Возвращает false
4226 Перебор — for (const TSharedPtr<FEdGraphSchemaAction>& Action : Actions)
4228   Объявляет — TSharedPtr<FMetasoundGraphMemberSchemaAction> MetasoundAction = StaticCastSharedPtr<FMetasoundGraphMemberSchemaAction>(Action);
4229   Если (MetasoundAction.IsValid())
4231     Если (const UMetasoundEditorGraphVertex* GraphVertex = Cast<UMetasoundEditorGraphVertex>(MetasoundAction->GetGraphMember()))
4233       Если (GraphVertex->IsInterfaceMember())
4235         Возвращает false
4241 Возвращает true
```

<a id="sym-677037"></a>

## Metasound::Editor::FEditor::DuplicateSelectedMemberItems

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4244 · function

```
void Metasound::Editor::FEditor::DuplicateSelectedMemberItems()
```

AST · строки 4244–4355

```
4246 Объявляет — using namespace Frontend;
4248 Объявляет — UObject* MetaSound = GetMetasoundObject();
4249 Если (!MetaSound)
4251   Завершает вызов без значения
4254 Если (!GraphMembersMenu.IsValid())
4256   Завершает вызов без значения
4259 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction>> Actions;
4260 Вызывает GraphMembersMenu->GetSelectedActions(Actions)
4262 Если (Actions.IsEmpty())
4264   Завершает вызов без значения
4267 Объявляет — UMetasoundEditorGraph& Graph = GetMetaSoundGraphChecked();
4269 Объявляет — TArray<TObjectPtr<UObject>> SelectedObjects;
4270 Объявляет — FName NameToSelect;
4272 Перебор — for (const TSharedPtr<FEdGraphSchemaAction>& Action : Actions)
4274   Объявляет — TSharedPtr<FMetasoundGraphMemberSchemaAction> MetasoundAction = StaticCastSharedPtr<FMetasoundGraphMemberSchemaAction>(Action);
4275   Если (!MetasoundAction.IsValid())
4277     Переходит к следующей итерации — continue;
4280   Если (const UMetasoundEditorGraphMember* SourceGraphMember = MetasoundAction->GetGraphMember())
4282     Объявляет — const FScopedTransaction Transaction(TEXT(""), LOCTEXT("MetaSoundEditorDuplicateMember", "Duplicate MetaSound Member"), MetaSound);
4283     Вызывает MetaSound->Modify()
4285     Объявляет — UMetasoundEditorGraphMember* NewGraphMember = nullptr;
4286     Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = Graph.GetBuilderChecked().GetBuilder();
4289     Если (const UMetasoundEditorGraphVariable* SourceGraphVariable = Cast<UMetasoundEditorGraphVariable>(SourceGraphMember))
4291       Объявляет — const FName NewName = DocBuilder.GenerateUniqueVariableName(SourceGraphVariable->GetMemberName().ToString());
4292       Объявляет — const FMetasoundFrontendVariable* NewFrontendVariable = DocBuilder.DuplicateGraphVariable(SourceGraphVariable->GetMemberName(), NewName);
4293       Если (ensure(NewFrontendVariable))
4295         Записывает в NewGraphMember значение Graph.FindOrAddVariable(NewFrontendVariable->Name)
4298     Иначе
4298       Если (const UMetasoundEditorGraphVertex* SourceGraphVertex = Cast<UMetasoundEditorGraphVertex>(SourceGraphMember))
4300         Объявляет — const FName SourceMemberName = SourceGraphVertex->GetMemberName();
4301         Объявляет — const EMetasoundFrontendClassType ClassType = SourceGraphVertex->GetClassType();
4303         Если (ClassType == EMetasoundFrontendClassType::Input)
4305           Объявляет — const FName Name = DocBuilder.GenerateUniqueInputName(SourceMemberName.ToString());
4306           Если (const FMetasoundFrontendClassInput* NewInput = DocBuilder.DuplicateGraphInput(SourceMemberName, Name))
4308             Вызывает FGraphBuilder::SynchronizeGraphMembers(DocBuilder, Graph)
4309             Записывает в NewGraphMember значение Graph.FindInput(NewInput->Name)
4312         Иначе
4312           Если (ClassType == EMetasoundFrontendClassType::Output)
4314             Объявляет — const FName Name = DocBuilder.GenerateUniqueOutputName(SourceMemberName.ToString());
4315             Если (const FMetasoundFrontendClassOutput* NewOutput = DocBuilder.DuplicateGraphOutput(SourceMemberName, Name))
4317               Вызывает FGraphBuilder::SynchronizeGraphMembers(DocBuilder, Graph)
4318               Записывает в NewGraphMember значение Graph.FindOutput(NewOutput->Name)
4324     Если (NewGraphMember)
4326       Если (UMetaSoundEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UMetaSoundEditorSubsystem>())
4328         Объявляет — FMetaSoundFrontendDocumentBuilder& DocumentBuilder = IDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(MetaSound);
4329         Объявляет — TSubclassOf<UMetasoundEditorGraphMemberDefaultLiteral> SubClass = SourceGraphMember->GetLiteral()->GetClass();
4330         Вызывает EditorSubsystem->BindMemberMetadata(DocumentBuilder, *NewGraphMember, SubClass, SourceGraphMember->GetLiteral())
4332         Записывает в NameToSelect значение NewGraphMember->GetMemberName()
4333         Вызывает SelectedObjects.Add(NewGraphMember)
4340 Объявляет — Frontend::FMetaSoundAssetRegistrationOptions RegOptions = FGraphBuilder::GetDefaultRegistrationOptions();
4341 Записывает в RegOptions.bForceViewSynchronization значение true
4342 Вызывает FGraphBuilder::RegisterGraphWithFrontend(*MetaSound, MoveTemp(RegOptions))
4345 Если (GraphMembersMenu.IsValid())
4347   Вызывает GraphMembersMenu->RefreshAllActions(true)
4348   Если (!NameToSelect.IsNone())
4350     Вызывает GraphMembersMenu->SelectItemByName(NameToSelect)
4351     Вызывает SetSelection(SelectedObjects)
4352     Вызывает SetDelayedRename()
```

<a id="sym-677038"></a>

## Metasound::Editor::FEditor::CanCopySelectedMemberItems

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4357 · function

```
bool Metasound::Editor::FEditor::CanCopySelectedMemberItems() const
```

AST · строки 4357–4393

```
4359 Если (!GraphMembersMenu.IsValid())
4361   Возвращает false
4364 Если (!IsGraphEditable())
4366   Возвращает false
4369 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction>> Actions;
4370 Вызывает GraphMembersMenu->GetSelectedActions(Actions)
4372 Если (Actions.IsEmpty())
4374   Возвращает false
4377 Перебор — for (const TSharedPtr<FEdGraphSchemaAction>& Action : Actions)
4379   Объявляет — TSharedPtr<FMetasoundGraphMemberSchemaAction> MetasoundAction = StaticCastSharedPtr<FMetasoundGraphMemberSchemaAction>(Action);
4380   Если (MetasoundAction.IsValid())
4382     Если (const UMetasoundEditorGraphVertex* GraphVertex = Cast<UMetasoundEditorGraphVertex>(MetasoundAction->GetGraphMember()))
4384       Если (GraphVertex->IsInterfaceMember())
4386         Возвращает false
4392 Возвращает true
```

<a id="sym-677039"></a>

## Metasound::Editor::FEditor::CopySelectedMemberItems

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4395 · function

```
void Metasound::Editor::FEditor::CopySelectedMemberItems()
```

AST · строки 4395–4413

```
4397 Если (!GraphMembersMenu.IsValid())
4399   Завершает вызов без значения
4402 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction>> Actions;
4403 Вызывает GraphMembersMenu->GetSelectedActions(Actions)
4405 Если (Actions.IsEmpty())
4407   Завершает вызов без значения
4410 Объявляет — TSharedPtr<FMetasoundGraphMemberSchemaAction> MetasoundAction = StaticCastSharedPtr<FMetasoundGraphMemberSchemaAction>(Actions.Last());
4411 Вызывает MetasoundAction->GetGraphMember()->CacheBreadcrumb()
4412 Вызывает FDocumentClipboardUtils::CopyMemberToClipboard(MetasoundAction->GetGraphMember())
```

<a id="sym-677040"></a>

## Metasound::Editor::FEditor::CanCutSelectedMemberItems

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4415 · function

```
bool Metasound::Editor::FEditor::CanCutSelectedMemberItems() const
```

AST · строки 4415–4418

```
4417 Возвращает CanCopySelectedMemberItems() && CanDeleteInterfaceItems()
```

<a id="sym-677041"></a>

## Metasound::Editor::FEditor::CutSelectedMemberItems

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4420 · function

```
void Metasound::Editor::FEditor::CutSelectedMemberItems()
```

AST · строки 4420–4424

```
4422 Вызывает CopySelectedMemberItems()
4423 Вызывает DeleteSelectedInterfaceItems()
```

<a id="sym-677042"></a>

## Metasound::Editor::FEditor::CopySelectionAsConfiguratorCodeToClipboard

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4426 · function

```
void Metasound::Editor::FEditor::CopySelectionAsConfiguratorCodeToClipboard() const
```

AST · строки 4426–4437

```
4428 Если (const FMetaSoundFrontendDocumentBuilder* DocBuilder = GetFrontendBuilder())
4430   Объявляет — const FGraphPanelSelectionSet Selection = MetasoundGraphEditor->GetSelectedNodes();
4431   Объявляет — FMetasoundFrontendGraphLayer Layer = FDocumentClipboardUtils::CopySelectionToLayer(*DocBuilder, Selection);
4433   Объявляет — FString CodeString;
4434   Вызывает Engine::FDocumentConfigurator::Reflect(MoveTemp(Layer), CodeString)
4435   Вызывает FPlatformApplicationMisc::ClipboardCopy(*CodeString)
```

<a id="sym-677043"></a>

## Metasound::Editor::FEditor::CanPasteSelectedMemberItems

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4439 · function

```
bool Metasound::Editor::FEditor::CanPasteSelectedMemberItems() const
```

AST · строки 4439–4465

```
4441 Если (!GraphMembersMenu.IsValid())
4443   Возвращает false
4446 Если (!IsGraphEditable())
4448   Возвращает false
4451 Объявляет — FString ClipboardText;
4452 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
4454 Если (ClipboardText.IsEmpty())
4456   Возвращает false
4459 Если (FDocumentClipboardUtils::CanImportMemberFromText(ClipboardText))
4461   Возвращает true
4464 Возвращает false
```

<a id="sym-677044"></a>

## Metasound::Editor::FEditor::PasteSelectedMemberItems

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4467 · function

```
void Metasound::Editor::FEditor::PasteSelectedMemberItems()
```

AST · строки 4467–4552

```
4469 Если (const UMetasoundEditorGraphMember* Member = FDocumentClipboardUtils::GetMemberFromClipboard())
4471   Объявляет — UObject* MetaSound = GetMetasoundObject();
4472   Если (!MetaSound)
4474     Завершает вызов без значения
4477   Объявляет — UMetasoundEditorGraph& Graph = GetMetaSoundGraphChecked();
4478   Объявляет — const FText TransactionLabel = FText::Format(LOCTEXT("PasteSelectedMember_Vertex", "Paste {0} '{1}'"), Member->GetGraphMemberLabel(), FText::FromName(Member->GetMemberName()));
4479   Объявляет — const FScopedTransaction Transaction(TransactionLabel);
4480   Вызывает MetaSound->Modify()
4481   Вызывает Graph.Modify()
4483   Объявляет — FMetaSoundFrontendDocumentBuilder& DocumentBuilder = Frontend::IDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(&Graph.GetMetasoundChecked());
4485   Если (const UMetasoundEditorGraphVertex* SourceGraphVertex = Cast<UMetasoundEditorGraphVertex>(Member))
4487     Объявляет — const FMetasoundEditorGraphVertexBreadcrumb Breadcrumb = SourceGraphVertex->GetBreadcrumb();
4489     Объявляет — FCreateNodeVertexParams VertexParams;
4490     Записывает в VertexParams.DataType значение SourceGraphVertex->GetDataType()
4491     Записывает в VertexParams.AccessType значение Breadcrumb.AccessType
4493     Объявляет — const EMetasoundFrontendClassType ClassType = SourceGraphVertex->GetClassType();
4495     Если (ClassType == EMetasoundFrontendClassType::Input)
4497       Объявляет — TArray<FMetasoundFrontendClassInputDefault> InputDefaults;
4498       Вызывает Algo::Transform(Breadcrumb.DefaultLiterals, InputDefaults, [](const TPair<FGuid, FMetasoundFrontendLiteral>& Pair) { return FMetasoundFrontendClassInputDefault(Pair.Key, Pair.Value); })
4503       Объявляет — FMetasoundFrontendClassInput ClassInput = FGraphBuilder::CreateUniqueClassInput(*MetaSound, VertexParams, InputDefaults, &Breadcrumb.MemberName);
4504       Вызывает ClassInput.Metadata.SetDescription(Breadcrumb.Description)
4505       Вызывает ClassInput.Metadata.SetIsAdvancedDisplay(Breadcrumb.bIsAdvancedDisplay)
4506       Записывает в ClassInput.Metadata.SortOrderIndex значение Breadcrumb.SortOrderIndex
4508       Вызывает DocumentBuilder.AddGraphInput(MoveTemp(ClassInput))
4510     Иначе
4510       Если (ClassType == EMetasoundFrontendClassType::Output)
4512         Объявляет — FMetasoundFrontendClassOutput ClassOutput = FGraphBuilder::CreateUniqueClassOutput(*MetaSound, VertexParams, &Breadcrumb.MemberName);
4513         Вызывает ClassOutput.Metadata.SetDescription(Breadcrumb.Description)
4514         Вызывает ClassOutput.Metadata.SetIsAdvancedDisplay(Breadcrumb.bIsAdvancedDisplay)
4515         Записывает в ClassOutput.Metadata.SortOrderIndex значение Breadcrumb.SortOrderIndex
4517         Вызывает DocumentBuilder.AddGraphOutput(MoveTemp(ClassOutput))
4519       Иначе
4521         Вызывает checkNoEntry()
4524   Иначе
4524     Если (const UMetasoundEditorGraphVariable* SourceGraphVariable = Cast<UMetasoundEditorGraphVariable>(Member))
4526       Объявляет — const FMetasoundEditorGraphVariableBreadcrumb Breadcrumb = SourceGraphVariable->GetBreadcrumb();
4527       Объявляет — const FName VariableName = DocumentBuilder.GenerateUniqueVariableName(Breadcrumb.MemberName.ToString());
4528       Объявляет — const FMetasoundFrontendVariable* FrontendVariable = DocumentBuilder.AddGraphVariable( VariableName, SourceGraphVariable->GetDataType(), &Breadcrumb.DefaultLiteral, nullptr, // TODO: Add DisplayName to breadcrumb, and only paste if it doesn't conflict with existing variable &Breadcrumb.Description );
4536       Если (ensure(FrontendVariable))
4538         Вызывает Graph.FindOrAddVariable(FrontendVariable->Name)
4541     Иначе
4543       Вызывает checkNoEntry()
4547   Объявляет — Frontend::FMetaSoundAssetRegistrationOptions RegOptions = FGraphBuilder::GetDefaultRegistrationOptions();
4548   Записывает в RegOptions.bForceViewSynchronization значение true
4549   Вызывает FGraphBuilder::RegisterGraphWithFrontend(*MetaSound, MoveTemp(RegOptions))
```

<a id="sym-677045"></a>

## Metasound::Editor::FEditor::PasteSelectedMemberItems::__anone2013e004502

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4499 · function

```
Metasound::Editor::FEditor::PasteSelectedMemberItems::__anone2013e004502(const TPair<FGuid, FMetasoundFrontendLiteral>& Pair)
```

Лямбда AST · строки 4499–4501

```
4498 Захват лямбды — []
4500 Возвращает FMetasoundFrontendClassInputDefault(Pair.Key, Pair.Value)
```

<a id="sym-677046"></a>

## Metasound::Editor::FEditor::RefreshDetails

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4554 · function

```
void Metasound::Editor::FEditor::RefreshDetails()
```

AST · строки 4554–4564

```
4556 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::Editor::FEditor::RefreshDetails)
4558 Объявляет — using namespace Frontend;
4560 Если (MetasoundDetails.IsValid())
4562   Вызывает MetasoundDetails->ForceRefresh()
```

<a id="sym-677047"></a>

## Metasound::Editor::FEditor::RefreshPagesView

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4566 · function

```
void Metasound::Editor::FEditor::RefreshPagesView()
```

AST · строки 4566–4574

```
4568 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::Editor::FEditor::RefreshPages)
4570 Если (PagesDetails.IsValid())
4572   Вызывает PagesDetails->ForceRefresh()
```

<a id="sym-677048"></a>

## Metasound::Editor::FEditor::RefreshInterfaceView

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4576 · function

```
void Metasound::Editor::FEditor::RefreshInterfaceView()
```

AST · строки 4576–4584

```
4578 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::Editor::FEditor::RefreshInterfaces)
4580 Если (InterfacesDetails.IsValid())
4582   Вызывает InterfacesDetails->ForceRefresh()
```

<a id="sym-677049"></a>

## Metasound::Editor::FEditor::RefreshGraphMemberMenu

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4586 · function

```
UMetasoundEditorGraphMember * Metasound::Editor::FEditor::RefreshGraphMemberMenu()
```

AST · строки 4586–4612

```
4588 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::Editor::FEditor::RefreshGraphMemberMenu)
4590 Если (GraphMembersMenu.IsValid())
4592   Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction>> SelectedActions;
4593   Вызывает GraphMembersMenu->GetSelectedActions(SelectedActions)
4595   Вызывает GraphMembersMenu->RefreshAllActions(true /* bPreserveExpansion */, false /*bHandleOnSelectionEvent*/)
4597   Перебор — for (const TSharedPtr<FEdGraphSchemaAction>& Action : SelectedActions)
4599     Объявляет — TSharedPtr<FMetasoundGraphMemberSchemaAction> MetasoundAction = StaticCastSharedPtr<FMetasoundGraphMemberSchemaAction>(Action);
4600     Если (MetasoundAction.IsValid())
4602       Если (UMetasoundEditorGraphMember* Member = MetasoundAction->GetGraphMember())
4604         Объявляет — const FName ActionName = Member->GetMemberName();
4605         Вызывает GraphMembersMenu->SelectItemByName(ActionName, ESelectInfo::Direct, Action->GetSectionID())
4606         Возвращает Member
4611 Возвращает nullptr
```

<a id="sym-677050"></a>

## Metasound::Editor::FEditor::UpdateSelectedNodeClasses

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4614 · function

```
void Metasound::Editor::FEditor::UpdateSelectedNodeClasses()
```

AST с фрагментами · строки 4614–4666

```
4616 Объявляет — using namespace Metasound::Frontend;
4618 Объявляет — const FScopedTransaction Transaction(LOCTEXT("NodeVersionUpdate", "Update MetaSound Node(s) Class(es)"));
4619 Объявляет — UObject* MetaSound = GetMetasoundObject();
4620 Вызывает check(MetaSound)
4621 Вызывает MetaSound->Modify()
4623 Объявляет — UMetasoundEditorGraph& Graph = GetMetaSoundGraphChecked();
4624 Вызывает Graph.Modify()
4626 Объявляет — bool bReplacedNodes = false;
4627 Объявляет — const FGraphPanelSelectionSet Selection = MetasoundGraphEditor->GetSelectedNodes();
4628 Перебор — for (UObject* Object : Selection)
4630   Если (UMetasoundEditorGraphExternalNode* ExternalNode = Cast<UMetasoundEditorGraphExternalNode>(Object))
4632     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Metasound::Frontend::FNodeHandle NodeHandle = ExternalNode->GetNodeHandle();
4634     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS const FMetasoundFrontendClassMetadata
4635     Записывает в & Metadata значение NodeHandle->GetClassMetadata()
4638     Объявляет — FMetasoundFrontendVersionNumber HighestVersion = ExternalNode->FindHighestVersionInRegistry();
4639     Объявляет — const bool bHasNewVersion = HighestVersion.IsValid() && HighestVersion > Metadata.GetVersion();
4642     Объявляет — const bool bIsAssetClass = IMetaSoundAssetManager::GetChecked().IsAssetClass(Metadata);
4643     Если (bHasNewVersion || bIsAssetClass)
4647       Объявляет — constexpr TArray<INodeController::FVertexNameAndType>* DisconnectedInputs = nullptr;
4648       Объявляет — constexpr TArray<INodeController::FVertexNameAndType>* DisconnectedOutputs = nullptr;
4650       Объявляет — FNodeHandle NewNode = NodeHandle->ReplaceWithVersion(HighestVersion, DisconnectedInputs, DisconnectedOutputs);
4651       Записывает в bReplacedNodes значение true
4656 Если (bReplacedNodes)
4658   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FDocumentHandle DocumentHandle = Graph.GetDocumentHandle();
4660   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS DocumentHandle->RemoveUnreferencedDependencies();
4662   Вызывает DocumentHandle->SynchronizeDependencyMetadata()
4663   Объявляет — FMetasoundFrontendDocumentModifyContext& ModifyContext = FGraphBuilder::GetOutermostMetaSoundChecked(Graph).GetModifyContext();
4664   Вызывает ModifyContext.SetDocumentModified()
```

<a id="sym-677051"></a>

## Metasound::Editor::FEditor::HideUnconnectedPins

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4668 · function

```
void Metasound::Editor::FEditor::HideUnconnectedPins()
```

AST · строки 4668–4678

```
4670 Объявляет — const FGraphPanelSelectionSet& SelectedNodes = MetasoundGraphEditor->GetSelectedNodes();
4671 Перебор — for (UObject* Object : SelectedNodes)
4673   Если (UMetasoundEditorGraphExternalNode* ExternalNode = Cast<UMetasoundEditorGraphExternalNode>(Object))
4675     Вызывает ExternalNode->HideUnconnectedPins(true)
```

<a id="sym-677052"></a>

## Metasound::Editor::FEditor::ShowUnconnectedPins

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4680 · function

```
void Metasound::Editor::FEditor::ShowUnconnectedPins()
```

AST · строки 4680–4690

```
4682 Объявляет — const FGraphPanelSelectionSet& SelectedNodes = MetasoundGraphEditor->GetSelectedNodes();
4683 Перебор — for (UObject* Object : SelectedNodes)
4685   Если (UMetasoundEditorGraphExternalNode* ExternalNode = Cast<UMetasoundEditorGraphExternalNode>(Object))
4687     Вызывает ExternalNode->HideUnconnectedPins(false)
```

<a id="sym-677053"></a>

## Metasound::Editor::FEditor::CanPasteNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4692 · function

```
bool Metasound::Editor::FEditor::CanPasteNodes()
```

AST · строки 4692–4708

```
4694 Если (!IsGraphEditable())
4696   Возвращает false
4699 Объявляет — UMetasoundEditorGraph& Graph = GetMetaSoundGraphChecked();
4700 Вызывает FPlatformApplicationMisc::ClipboardPaste(NodeTextToPaste)
4701 Если (FEdGraphUtilities::CanImportNodesFromText(&Graph, NodeTextToPaste))
4703   Возвращает true
4706 Вызывает NodeTextToPaste.Empty()
4707 Возвращает false
```

<a id="sym-677054"></a>

## Metasound::Editor::FEditor::UndoGraphAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4710 · function

```
void Metasound::Editor::FEditor::UndoGraphAction()
```

AST · строки 4710–4714

```
4712 Вызывает check(GEditor)
4713 Вызывает GEditor->UndoTransaction()
```

<a id="sym-677055"></a>

## Metasound::Editor::FEditor::RedoGraphAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4716 · function

```
void Metasound::Editor::FEditor::RedoGraphAction()
```

AST · строки 4716–4723

```
4719 Вызывает MetasoundGraphEditor->ClearSelectionSet()
4721 Вызывает check(GEditor)
4722 Вызывает GEditor->RedoTransaction()
```

<a id="sym-677056"></a>

## Metasound::Editor::FEditor::CollectAllActions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4725 · function

```
void Metasound::Editor::FEditor::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 4725–4836

```
4727 Объявляет — using namespace Frontend;
4731 Если (!Builder.IsValid())
4733   Завершает вызов без значения
4736 Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetBuilder();
4738 Объявляет — auto GetMemberCategory = [](FName InFullCategoryName) { FName InterfaceName; FName MemberName; Audio::FParameterPath::SplitName(InFullCategoryName, InterfaceName, MemberName); if (InterfaceName.IsNone()) { return FText::GetEmpty(); } FString CategoryString = InterfaceName.ToString(); CategoryString.ReplaceInline(*Audio::FParameterPath::NamespaceDelimiter, TEXT("|")); return FText::FromString(CategoryString); };
4754 Операция — struct FAddActionParams { const FName FullName; const FText Tooltip; const FText MenuDesc; const ENodeSection Section; const FGuid MemberID; }
4763 Объявляет — constexpr bool bDisplayNamespace = false;
4764 Объявляет — const FMetasoundAssetBase& AssetBase = DocBuilder.GetMetasoundAsset();
4765 Объявляет — UEdGraph& EdGraph = AssetBase.GetGraphChecked();
4766 Объявляет — auto AddMemberAction = [&](const FAddActionParams& Params) { const FText Category = GetMemberCategory(Params.FullName); TSharedPtr<FMetasoundGraphMemberSchemaAction> NewFuncAction = MakeShared<FMetasoundGraphMemberSchemaAction>( Category, Params.MenuDesc, Params.Tooltip, 1, /* Grouping */ Params.Section); NewFuncAction->Graph = &EdGraph; NewFuncAction->SetMemberID(Params.MemberID); NewFuncAction->SetBuilder(*Builder.Get()); OutAllActions.AddAction(NewFuncAction); };
4781 Перебор — for (const FMetasoundFrontendClassInput& Input : DocBuilder.GetConstDocumentChecked().RootGraph.GetDefaultInterface().Inputs)
4783   Если (const FMetasoundFrontendNode* Node = DocBuilder.FindGraphInputNode(Input.Name))
4785     Объявляет — FText DisplayName;
4786     Если (const FMetasoundFrontendClassInput* ClassInput = DocBuilder.FindGraphInput(Node->Name))
4788       Записывает в DisplayName значение ClassInput->Metadata.GetDisplayName()
4791     Вызывает AddMemberAction(FAddActionParams { Input.Name, // FullName Input.Metadata.GetDescription(), // Tooltip INodeTemplate::ResolveMemberDisplayName(Node->Name, DisplayName, bDisplayNamespace), // MenuDesc ENodeSection::Inputs, // Section Node->GetID() // MemberID })
4802 Объявляет — const FMetasoundFrontendGraphClass& RootGraph = DocBuilder.GetConstDocumentChecked().RootGraph;
4803 Перебор — for (const FMetasoundFrontendClassOutput& Output : RootGraph.GetDefaultInterface().Outputs)
4805   Если (const FMetasoundFrontendNode* Node = DocBuilder.FindGraphOutputNode(Output.Name))
4807     Объявляет — FText DisplayName;
4808     Если (const FMetasoundFrontendClassOutput* ClassOutput = DocBuilder.FindGraphOutput(Node->Name))
4810       Записывает в DisplayName значение ClassOutput->Metadata.GetDisplayName()
4813     Вызывает AddMemberAction(FAddActionParams { Output.Name, // FullName Output.Metadata.GetDescription(), // Tooltip INodeTemplate::ResolveMemberDisplayName(Node->Name, DisplayName, bDisplayNamespace), // MenuDesc ENodeSection::Outputs, // Section Node->GetID() // MemberID })
4824 Объявляет — const FMetasoundFrontendGraph& Graph = DocBuilder.FindConstBuildGraphChecked();
4825 Перебор — for (const FMetasoundFrontendVariable& Variable : Graph.Variables)
4827   Вызывает AddMemberAction(FAddActionParams { Variable.Name, // FullName Variable.Description, // Tooltip INodeTemplate::ResolveMemberDisplayName(Variable.Name, Variable.DisplayName, bDisplayNamespace), // MenuDesc ENodeSection::Variables, // Section Variable.ID // MemberID })
```

<a id="sym-677057"></a>

## Metasound::Editor::FEditor::CollectAllActions::__anone2013e004602

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4739 · function

```
Metasound::Editor::FEditor::CollectAllActions::__anone2013e004602(FName InFullCategoryName)
```

Лямбда AST · строки 4739–4752

```
4738 Захват лямбды — []
4740 Объявляет — FName InterfaceName;
4741 Объявляет — FName MemberName;
4742 Вызывает Audio::FParameterPath::SplitName(InFullCategoryName, InterfaceName, MemberName)
4744 Если (InterfaceName.IsNone())
4746   Возвращает FText::GetEmpty()
4749 Объявляет — FString CategoryString = InterfaceName.ToString();
4750 Вызывает CategoryString.ReplaceInline(*Audio::FParameterPath::NamespaceDelimiter, TEXT("|"))
4751 Возвращает FText::FromString(CategoryString)
```

<a id="sym-677058"></a>

## Metasound::Editor::FEditor::CollectAllActions::__anone2013e004702

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4767 · function

```
Metasound::Editor::FEditor::CollectAllActions::__anone2013e004702(const FAddActionParams& Params)
```

Лямбда AST · строки 4767–4779

```
4766 Захват лямбды — [&]
4768 Объявляет — const FText Category = GetMemberCategory(Params.FullName);
4769 Объявляет — TSharedPtr<FMetasoundGraphMemberSchemaAction> NewFuncAction = MakeShared<FMetasoundGraphMemberSchemaAction>( Category, Params.MenuDesc, Params.Tooltip, 1, /* Grouping */ Params.Section);
4775 Записывает в NewFuncAction->Graph значение &EdGraph
4776 Вызывает NewFuncAction->SetMemberID(Params.MemberID)
4777 Вызывает NewFuncAction->SetBuilder(*Builder.Get())
4778 Вызывает OutAllActions.AddAction(NewFuncAction)
```

<a id="sym-677059"></a>

## Metasound::Editor::FEditor::CollectStaticSections

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4838 · function

```
void Metasound::Editor::FEditor::CollectStaticSections(TArray<int32> & StaticSectionIDs)
```

AST · строки 4838–4854

```
4840 Объявляет — const bool bIsReadOnly = Builder.IsValid() ? !Builder->GetConstBuilder().GetIsGraphEditable() : false;
4842 Цикл — for (int32 i = 0; i < static_cast<int32>(ENodeSection::COUNT); ++i)
4844   Если (static_cast<ENodeSection>(i) != ENodeSection::None)
4847     Если (bIsReadOnly && static_cast<ENodeSection>(i) == ENodeSection::Variables)
4849       Переходит к следующей итерации — continue;
4851     Вызывает StaticSectionIDs.Add(i)
```

<a id="sym-677060"></a>

## Metasound::Editor::FEditor::HandleActionMatchesName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4856 · function

```
bool Metasound::Editor::FEditor::HandleActionMatchesName(FEdGraphSchemaAction * InAction,const FName & InName) const
```

AST · строки 4856–4864

```
4858 Если (FMetasoundGraphMemberSchemaAction* Action = static_cast<FMetasoundGraphMemberSchemaAction*>(InAction))
4860   Возвращает InName == Action->GetMemberName()
4863 Возвращает false
```

<a id="sym-677061"></a>

## Metasound::Editor::FEditor::OnActionDragged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4866 · function

```
FReply Metasound::Editor::FEditor::OnActionDragged(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions,const FPointerEvent & MouseEvent)
```

AST · строки 4866–4887

```
4868 Если (!MetasoundGraphEditor.IsValid() || InActions.IsEmpty())
4870   Возвращает FReply::Unhandled()
4873 Объявляет — TSharedPtr<FEdGraphSchemaAction> DragAction = InActions.Last();
4874 Если (FMetasoundGraphMemberSchemaAction* MemberAction = static_cast<FMetasoundGraphMemberSchemaAction*>(DragAction.Get()))
4876   Если (UEdGraph* ActionGraph = MemberAction->Graph)
4878     Если (&GetMetaSoundGraphChecked() == ActionGraph)
4880       Объявляет — TSharedPtr<FEditor> ThisEditor = StaticCastSharedRef<FEditor>(AsShared());
4881       Возвращает FReply::Handled().BeginDragDrop(MakeShared<FMetaSoundDragDropMemberAction>(ThisEditor, MemberAction->GetGraphMember()))
4886 Возвращает FReply::Unhandled()
```

<a id="sym-677062"></a>

## Metasound::Editor::FEditor::OnMemberActionDoubleClicked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4889 · function

```
void Metasound::Editor::FEditor::OnMemberActionDoubleClicked(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions)
```

AST · строки 4889–4901

```
4891 Если (!MetasoundGraphEditor.IsValid() || InActions.IsEmpty())
4893   Завершает вызов без значения
4896 Объявляет — TSharedPtr<FMetasoundGraphMemberSchemaAction> MemberAction = StaticCastSharedPtr<FMetasoundGraphMemberSchemaAction>(InActions.Last());
4897 Если (UMetasoundEditorGraphMember* Member = MemberAction->GetGraphMember())
4899   Вызывает JumpToNodes(Member->GetNodes())
```

<a id="sym-677063"></a>

## Metasound::Editor::FEditor::CanJumpToNodesForSelectedInterfaceItem

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4903 · function

```
bool Metasound::Editor::FEditor::CanJumpToNodesForSelectedInterfaceItem() const
```

AST · строки 4903–4931

```
4905 Если (!GraphMembersMenu.IsValid())
4907   Возвращает false
4909 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction>> Actions;
4910 Вызывает GraphMembersMenu->GetSelectedActions(Actions)
4912 Если (!Actions.IsEmpty())
4914   Перебор — for (const TSharedPtr<FEdGraphSchemaAction>& Action : Actions)
4916     Объявляет — TSharedPtr<FMetasoundGraphMemberSchemaAction> MetasoundAction = StaticCastSharedPtr<FMetasoundGraphMemberSchemaAction>(Action);
4917     Если (MetasoundAction.IsValid())
4919       Если (const UMetasoundEditorGraphMember* GraphMember = MetasoundAction->GetGraphMember())
4921         Объявляет — TArray<UMetasoundEditorGraphMemberNode*> Nodes = GraphMember->GetNodes();
4922         Если (!Nodes.IsEmpty())
4924           Возвращает true
4930 Возвращает false
```

<a id="sym-677064"></a>

## Metasound::Editor::FEditor::JumpToNodesForSelectedInterfaceItem

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4933 · function

```
void Metasound::Editor::FEditor::JumpToNodesForSelectedInterfaceItem()
```

AST · строки 4933–4956

```
4935 Если (GraphMembersMenu.IsValid())
4937   Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction>> Actions;
4938   Вызывает GraphMembersMenu->GetSelectedActions(Actions)
4940   Если (!Actions.IsEmpty())
4942     Перебор — for (const TSharedPtr<FEdGraphSchemaAction>& Action : Actions)
4944       Объявляет — TSharedPtr<FMetasoundGraphMemberSchemaAction> MetasoundAction = StaticCastSharedPtr<FMetasoundGraphMemberSchemaAction>(Action);
4945       Если (MetasoundAction.IsValid())
4947         Если (const UMetasoundEditorGraphMember* GraphMember = MetasoundAction->GetGraphMember())
4949           Вызывает JumpToNodes(GraphMember->GetNodes())
4950           Завершает вызов без значения
```

<a id="sym-677065"></a>

## Metasound::Editor::FEditor::DeleteAllUnusedInSection

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4958 · function

```
void Metasound::Editor::FEditor::DeleteAllUnusedInSection()
```

AST · строки 4958–4995

```
4960 Объявляет — TArray<TSharedPtr<FMetasoundGraphMemberSchemaAction>> ActionsToDelete;
4961 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction>> Actions;
4962 Вызывает GraphMembersMenu->GetSelectedCategorySubActions(Actions)
4964 Перебор — for (TSharedPtr<FEdGraphSchemaAction> Action : Actions)
4966   Объявляет — const TSharedPtr<FMetasoundGraphMemberSchemaAction> MetasoundAction = StaticCastSharedPtr<FMetasoundGraphMemberSchemaAction>(Action);
4967   Если (MetasoundAction.IsValid())
4969     Если (const UMetasoundEditorGraphMember* GraphMember = MetasoundAction->GetGraphMember())
4971       Объявляет — const TArray<UMetasoundEditorGraphMemberNode*> Nodes = GraphMember->GetNodes();
4972       Если (Nodes.IsEmpty())
4974         Объявляет — const FMetasoundFrontendVersion* InterfaceVersion = nullptr;
4975         Если (const UMetasoundEditorGraphVertex* Vertex = Cast<UMetasoundEditorGraphVertex>(GraphMember))
4977           Записывает в InterfaceVersion значение &Vertex->GetInterfaceVersion()
4981         Объявляет — const bool bIsInterfaceMember = InterfaceVersion && InterfaceVersion->IsValid();
4982         Если (!bIsInterfaceMember)
4984           Вызывает ActionsToDelete.Add(MetasoundAction)
4991 Перебор — for (TSharedPtr<FMetasoundGraphMemberSchemaAction> Action : ActionsToDelete)
4993   Вызывает DeleteInterfaceItem(Action)
```

<a id="sym-677066"></a>

## Metasound::Editor::FEditor::CanDeleteUnusedMembers

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 4997 · function

```
bool Metasound::Editor::FEditor::CanDeleteUnusedMembers() const
```

AST · строки 4997–5026

```
4999 Если (!IsGraphEditable())
5001   Возвращает false
5004 Если (!GraphMembersMenu.IsValid())
5006   Возвращает false
5010 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction>> Actions;
5011 Вызывает GraphMembersMenu->GetSelectedCategorySubActions(Actions)
5012 Если (Actions.IsEmpty())
5014   Возвращает false
5018 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction>> SelectedActions;
5019 Вызывает GraphMembersMenu->GetSelectedActions(SelectedActions)
5020 Если (SelectedActions.IsEmpty())
5022   Возвращает true
5025 Возвращает false
```

<a id="sym-677067"></a>

## Metasound::Editor::FEditor::OnCreateGraphActionMenu

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5028 · function

```
FActionMenuContent Metasound::Editor::FEditor::OnCreateGraphActionMenu(UEdGraph * InGraph,const FVector2f & InNodePosition,const TArray<UEdGraphPin * > & InDraggedPins,bool bAutoExpand,SGraphEditor::FActionMenuClosed InOnMenuClosed)
```

AST · строки 5028–5040

```
5030 Объявляет — TSharedRef<SMetasoundActionMenu> ActionMenu = SNew(SMetasoundActionMenu) .AutoExpandActionMenu(bAutoExpand) .Graph(&GetMetaSoundGraphChecked()) .NewNodePosition(InNodePosition) .DraggedFromPins(InDraggedPins) .OnClosedCallback(InOnMenuClosed);
5038 Объявляет — TSharedPtr<SWidget> FilterTextBox = StaticCastSharedRef<SWidget>(ActionMenu->GetFilterTextBox());
5039 Возвращает FActionMenuContent(StaticCastSharedRef<SWidget>(ActionMenu), FilterTextBox)
```

<a id="sym-677068"></a>

## Metasound::Editor::FEditor::OnActionSelected

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5042 · function

```
void Metasound::Editor::FEditor::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions,ESelectInfo::Type InSelectionType)
```

AST · строки 5042–5067

```
5044 Если (InSelectionType == ESelectInfo::OnMouseClick || InSelectionType == ESelectInfo::OnKeyPress || InSelectionType == ESelectInfo::OnNavigation || InActions.IsEmpty())
5046   Объявляет — TArray<UObject*> SelectedObjects;
5047   Перебор — for (const TSharedPtr<FEdGraphSchemaAction>& Action : InActions)
5049     Объявляет — TSharedPtr<FMetasoundGraphMemberSchemaAction> MetasoundMemberAction = StaticCastSharedPtr<FMetasoundGraphMemberSchemaAction>(Action);
5050     Если (MetasoundMemberAction.IsValid())
5052       Вызывает SelectedObjects.Add(MetasoundMemberAction->GetGraphMember())
5056   Если (InSelectionType != ESelectInfo::Direct && !InActions.IsEmpty())
5058     Если (MetasoundGraphEditor.IsValid())
5060       Записывает в bManuallyClearingGraphSelection значение true
5061       Вызывает MetasoundGraphEditor->ClearSelectionSet()
5062       Записывает в bManuallyClearingGraphSelection значение false
5064     Вызывает SetSelection(SelectedObjects)
```

<a id="sym-677069"></a>

## Metasound::Editor::FEditor::GetFilterText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5070 · function

```
FText Metasound::Editor::FEditor::GetFilterText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5070–5073

```
5072 Возвращает FText::GetEmpty()
```

<a id="sym-677070"></a>

## Metasound::Editor::FEditor::OnCreateWidgetForAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5075 · function

```
TSharedRef<SWidget> Metasound::Editor::FEditor::OnCreateWidgetForAction(FCreateWidgetForActionData * const InCreateData)
```

Возвращает результат SNew с аргументами SMetaSoundGraphPaletteItem, InCreateData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5075–5078

```
5077 Возвращает SNew(SMetaSoundGraphPaletteItem, InCreateData)
```

<a id="sym-677071"></a>

## Metasound::Editor::FEditor::OnContextMenuOpening

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5080 · function

```
TSharedPtr<SWidget> Metasound::Editor::FEditor::OnContextMenuOpening()
```

AST · строки 5080–5153

```
5082 Если (!GraphMembersMenu.IsValid())
5084   Возвращает nullptr
5087 Если (!Builder.IsValid())
5089   Возвращает nullptr
5092 Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetConstBuilder();
5093 Если (!DocBuilder.IsValid())
5095   Возвращает nullptr
5098 Объявляет — FMenuBuilder MenuBuilder(true, ToolkitCommands);
5099 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction>> Actions;
5100 Вызывает GraphMembersMenu->GetSelectedActions(Actions)
5102 Если (Actions.IsEmpty())
5104   Если (DocBuilder.GetIsGraphEditable())
5106     Вызывает MenuBuilder.BeginSection("GraphActionMenuSectionActions", LOCTEXT("SectionActionsMenuHeader", "Section Actions"))
5108     Если (const UMetasoundEditorGraphMember* Member = FDocumentClipboardUtils::GetMemberFromClipboard())
5110       Объявляет — FText PasteTooltip;
5112       Если (Member->IsA<UMetasoundEditorGraphVertex>())
5114         Записывает в PasteTooltip значение FText::Format(LOCTEXT("PasteVertexTooltip", "Pastes the {0} to this MetaSound"), Member->GetGraphMemberLabel())
5116       Иначе
5116         Если (Member->IsA<UMetasoundEditorGraphVariable>())
5118           Записывает в PasteTooltip значение LOCTEXT("PasteVariableTooltip", "Pastes the Variable to this Graph")
5121       Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Paste, NAME_None, FText::Format(LOCTEXT("PasteMember","Paste {0}"), Member->GetGraphMemberLabel()), PasteTooltip)
5124     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DeleteAllUnusedInSection", "Delete Unused Members"), LOCTEXT("DeleteAllUnusedInSectionTooltip", "Delete all Unused Members under this Section"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FEditor::DeleteAllUnusedInSection), FCanExecuteAction::CreateSP(this, &FEditor::CanDeleteUnusedMembers)))
5131     Вызывает MenuBuilder.EndSection()
5134 Иначе
5136   Вызывает MenuBuilder.BeginSection("GraphActionMenuMemberActions", LOCTEXT("MemberActionsMenuHeader", "Member Actions"))
5137   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename)
5138   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("JumpToNodesMenuEntry", "Jump to Node(s) in Graph"), LOCTEXT("JumpToNodesMenuEntryTooltip", "Jump to the corresponding node(s) in the MetaSound graph"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FEditor::JumpToNodesForSelectedInterfaceItem), FCanExecuteAction::CreateSP(this, &FEditor::CanJumpToNodesForSelectedInterfaceItem)))
5145   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Cut)
5146   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy)
5147   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Duplicate)
5148   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
5149   Вызывает MenuBuilder.EndSection()
5152 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-677072"></a>

## Metasound::Editor::FEditor::RemoveInvalidSelection

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5155 · function

```
void Metasound::Editor::FEditor::RemoveInvalidSelection()
```

AST · строки 5155–5188

```
5157 Если (MetasoundDetails.IsValid())
5159   Объявляет — const TArray<TWeakObjectPtr<UObject>>& Objects = MetasoundDetails->GetSelectedObjects();
5160   Объявляет — TArray<UObject*> NewSelection;
5162   Объявляет — TSet<const UMetasoundEditorGraphMember*> GraphMembers;
5163   Вызывает GetMetaSoundGraphChecked().IterateMembers([&GraphMembers](UMetasoundEditorGraphMember& GraphMember) { GraphMembers.Add(&GraphMember); })
5165   Перебор — for (const TWeakObjectPtr<UObject>& Object : Objects)
5167     Если (Object.IsValid())
5169       Если (const UMetasoundEditorGraphMember* Member = Cast<UMetasoundEditorGraphMember>(Object.Get()))
5171         Если (GraphMembers.Contains(Member))
5173           Вызывает NewSelection.Add(Object.Get())
5176       Иначе
5178         Вызывает NewSelection.Add(Object.Get())
5183   Если (NewSelection.Num() != Objects.Num())
5185     Вызывает SetSelection(NewSelection)
```

<a id="sym-677073"></a>

## Metasound::Editor::FEditor::RemoveInvalidSelection::__anone2013e004802

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5163 · function

```
Metasound::Editor::FEditor::RemoveInvalidSelection::__anone2013e004802(UMetasoundEditorGraphMember& GraphMember)
```

Лямбда AST · строки 5163–5163

```
5163 Захват лямбды — [&GraphMembers]
5163 Вызывает GraphMembers.Add(&GraphMember)
```

<a id="sym-677074"></a>

## Metasound::Editor::FEditor::Tick

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5190 · function

```
void Metasound::Editor::FEditor::Tick(float DeltaTime)
```

AST · строки 5190–5216

```
5192 Объявляет — using namespace Metasound::Engine;
5194 Объявляет — UObject* MetaSound = GetMetasoundObject();
5195 Если (!MetaSound)
5197   Завершает вызов без значения
5200 Вызывает RefreshEditorContext(*MetaSound)
5202 Вызывает GraphConnectionManager->Update(DeltaTime)
5204 Если (LoadingNotificationPtr.IsValid())
5206   Объявляет — const int32 NumProcessing = FMetaSoundAssetManager::GetChecked().GetActiveAsyncLoadRequestCount();
5207   Если (NumProcessing > 0)
5209     Вызывает LoadingNotificationPtr->SetText(FText::Format(AssetEditorPrivate::LoadingAssetsFormat, NumProcessing))
5211   Иначе
5213     Вызывает NotifyAssetLoadingComplete()
```

<a id="sym-677075"></a>

## Metasound::Editor::FEditor::RefreshEditorContext

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5218 · function

```
void Metasound::Editor::FEditor::RefreshEditorContext(UObject & MetaSound)
```

AST · строки 5218–5368

```
5220 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::Editor::FEditor::RefreshEditorContext)
5222 Если (!Builder.IsValid())
5224   Завершает вызов без значения
5227 Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetConstBuilder();
5228 Если (!DocBuilder.IsValid())
5230   Завершает вызов без значения
5233 Объявляет — UMetasoundEditorGraph* Graph = nullptr;
5234 Вызывает FGraphBuilder::BindEditorGraph(DocBuilder, &Graph)
5235 Вызывает check(Graph)
5238 Объявляет — const bool bSynchronizedGraph = FGraphBuilder::SynchronizeGraph(Builder->GetBuilder(), *Graph, !bRefreshGraph);
5239 Записывает в bRefreshGraph значение false
5241 Объявляет — FMetasoundAssetBase* MetaSoundAsset = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(&MetaSound);
5242 Вызывает check(MetaSoundAsset)
5245 Объявляет — const FMetasoundFrontendDocumentModifyContext& ModifyContext = MetaSoundAsset->GetConstModifyContext();
5246 Объявляет — const bool bForceRefreshViews = ModifyContext.GetForceRefreshViews();
5247 Объявляет — const TSet<FName>& InterfacesModified = ModifyContext.GetInterfacesModified();
5248 Объявляет — const TSet<FGuid>& MembersModified = ModifyContext.GetMemberIDsModified();
5249 Объявляет — const TSet<FGuid>& NodesModified = ModifyContext.GetNodeIDsModified();
5250 Если (bSynchronizedGraph || bForceRefreshViews || !InterfacesModified.IsEmpty() || !NodesModified.IsEmpty() || !MembersModified.IsEmpty())
5252   Объявляет — FGraphValidationResults Results = FGraphBuilder::ValidateGraph(MetaSound);
5254   Перебор — for (const FGraphNodeValidationResult& Result : Results.GetResults())
5256     Объявляет — UMetasoundEditorGraphNode& Node = Result.GetNodeChecked();
5257     Объявляет — const bool bClassChanged = Node.ContainsClassChange();
5258     Объявляет — const FText Title = Node.GetCachedTitle();
5259     Вызывает Node.CacheTitle()
5260     Объявляет — const bool bTitleUpdated = !Title.IdenticalTo(Node.GetCachedTitle());
5261     Объявляет — const bool bRefreshNode = NodesModified.Contains(Node.GetNodeID());
5262     Если (Result.GetHasDirtiedNode() || bTitleUpdated || bClassChanged || bForceRefreshViews || bRefreshNode)
5264       Вызывает Node.SyncChangeIDs()
5265       Если (MetasoundGraphEditor.IsValid())
5267         Вызывает MetasoundGraphEditor->RefreshNode(Node)
5272   Объявляет — TArray<UObject*> Selection;
5274   Если (!MembersModified.IsEmpty() || bForceRefreshViews)
5276     Если (const Frontend::FMetaSoundTemplate* Template = GetDocumentTemplate(); !Template || Template->GetEditorOptions().bMemberEditingEnabled)
5279       Объявляет — UMetasoundEditorGraphMember* SelectedMember = RefreshGraphMemberMenu();
5282       Если (!SelectedMember)
5284         Перебор — for (const FGuid& MemberGuid : MembersModified)
5286           Если (UObject* Member = Graph->FindMember(MemberGuid))
5289             Вызывает Selection.Add(Member)
5290             Выходит из ближайшего цикла или switch — break;
5301   Если (bForceRefreshViews)
5303     Вызывает RefreshDetails()
5305   Иначе
5305     Если (!NodesModified.IsEmpty() || !MembersModified.IsEmpty())
5307       Если (MetasoundDetails.IsValid())
5309         Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects = MetasoundDetails->GetSelectedObjects();
5310         Объявляет — const bool bShouldRefreshDetails = Algo::AnyOf(SelectedObjects, [&NodesModified, &MembersModified](const TWeakObjectPtr<UObject>& Obj) { if (const UMetasoundEditorGraphNode* Node = Cast<const UMetasoundEditorGraphNode>(Obj.Get())) { return NodesModified.Contains(Node->GetNodeID()); } if (const UMetasoundEditorGraphMember* Member = Cast<const UMetasoundEditorGraphMember>(Obj.Get())) { return MembersModified.Contains(Member->GetMemberID()); } return false; });
5322         Если (bShouldRefreshDetails)
5324           Вызывает RefreshDetails()
5329   Если (!InterfacesModified.IsEmpty() || bForceRefreshViews)
5331     Вызывает RefreshInterfaceView()
5334     Если (UMetaSoundSource* MetaSoundSource = Cast<UMetaSoundSource>(&MetaSound))
5336       Вызывает CreateAnalyzers(*MetaSoundSource)
5340   Объявляет — constexpr bool bSetAuditionFocus = false;
5341   Вызывает SyncAuditionState(bSetAuditionFocus)
5345   Вызывает MetaSoundAsset->GetModifyContext().Reset()
5347   Если (!Selection.IsEmpty())
5352     Объявляет — constexpr bool bInvokeTabOnSelectionSet = false;
5353     Вызывает SetSelection(Selection, bInvokeTabOnSelectionSet)
5358   Вызывает RemoveInvalidSelection()
5362 Если (bMemberRenameRequested)
5364   Вызывает GraphMembersMenu->RefreshAllActions(/*bPreserveExpansion=*/ true, /*bHandleOnSelectionEvent=*/ true)
5365   Вызывает GraphMembersMenu->OnRequestRenameOnActionNode()
5366   Записывает в bMemberRenameRequested значение false
```

<a id="sym-677076"></a>

## Metasound::Editor::FEditor::RefreshEditorContext::__anone2013e004902

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5311 · function

```
Metasound::Editor::FEditor::RefreshEditorContext::__anone2013e004902(const TWeakObjectPtr<UObject>& Obj)
```

Лямбда AST · строки 5311–5321

```
5310 Захват лямбды — [&NodesModified, &MembersModified]
5312 Если (const UMetasoundEditorGraphNode* Node = Cast<const UMetasoundEditorGraphNode>(Obj.Get()))
5314   Возвращает NodesModified.Contains(Node->GetNodeID())
5316 Если (const UMetasoundEditorGraphMember* Member = Cast<const UMetasoundEditorGraphMember>(Obj.Get()))
5318   Возвращает MembersModified.Contains(Member->GetMemberID())
5320 Возвращает false
```

<a id="sym-677077"></a>

## Metasound::Editor::FEditor::GetStatId

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5370 · function

```
TStatId Metasound::Editor::FEditor::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FMetasoundEditor, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 5370–5373

```
5372 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FMetasoundEditor, STATGROUP_Tickables)
```

<a id="sym-677078"></a>

## Metasound::Editor::FEditor::GetSectionTitle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5375 · function

```
FText Metasound::Editor::FEditor::GetSectionTitle(ENodeSection InSection) const
```

AST · строки 5375–5384

```
5377 Объявляет — const int32 SectionIndex = static_cast<int32>(InSection);
5378 Если (ensure(NodeSectionNames.IsValidIndex(SectionIndex)))
5380   Возвращает NodeSectionNames[SectionIndex]
5383 Возвращает FText::GetEmpty()
```

<a id="sym-677079"></a>

## Metasound::Editor::FEditor::OnGetSectionTitle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5386 · function

```
FText Metasound::Editor::FEditor::OnGetSectionTitle(int32 InSectionID)
```

AST · строки 5386–5394

```
5388 Если (ensure(NodeSectionNames.IsValidIndex(InSectionID)))
5390   Возвращает NodeSectionNames[InSectionID]
5393 Возвращает FText::GetEmpty()
```

<a id="sym-677080"></a>

## Metasound::Editor::FEditor::IsAuditionable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5396 · function

```
bool Metasound::Editor::FEditor::IsAuditionable() const
```

AST · строки 5396–5404

```
5398 Если (const UObject* MetaSound = GetMetasoundObject())
5400   Возвращает MetaSound->IsA<USoundBase>()
5403 Возвращает false
```

<a id="sym-677081"></a>

## Metasound::Editor::FEditor::IsGraphEditable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5406 · function

```
bool Metasound::Editor::FEditor::IsGraphEditable() const
```

AST · строки 5406–5421

```
5408 Объявляет — using namespace Metasound::Editor;
5410 Если (Builder.IsValid())
5412   Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetConstBuilder();
5413   Если (DocBuilder.IsValid())
5415     Объявляет — const FMetasoundFrontendGraph& Graph = DocBuilder.FindConstBuildGraphChecked();
5416     Возвращает Graph.Style.bIsGraphEditable
5420 Возвращает false
```

<a id="sym-677082"></a>

## Metasound::Editor::FEditor::ClearSelectionAndSelectNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5423 · function

```
void Metasound::Editor::FEditor::ClearSelectionAndSelectNode(UEdGraphNode * Node)
```

AST · строки 5423–5430

```
5425 Если (MetasoundGraphEditor.IsValid())
5427   Вызывает MetasoundGraphEditor->ClearSelectionSet()
5428   Вызывает MetasoundGraphEditor->SetNodeSelection(Node, /*bSelect=*/true)
```

<a id="sym-677083"></a>

## Metasound::Editor::FEditor::GetNumNodesSelected

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5432 · function

```
int32 Metasound::Editor::FEditor::GetNumNodesSelected() const
```

AST · строки 5432–5440

```
5434 Если (MetasoundGraphEditor.IsValid())
5436   Возвращает MetasoundGraphEditor->GetSelectedNodes().Num()
5439 Возвращает 0
```

<a id="sym-677084"></a>

## Metasound::Editor::FEditor::OnGetMenuSectionWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5442 · function

```
TSharedRef<SWidget> Metasound::Editor::FEditor::OnGetMenuSectionWidget(TSharedRef<SWidget> RowWidget,int32 InSectionID)
```

AST · строки 5442–5480

```
5444 Объявляет — TWeakPtr<SWidget> WeakRowWidget = RowWidget;
5446 Объявляет — FText AddNewText;
5447 Объявляет — FName MetaDataTag;
5449 Если (IsGraphEditable())
5451   Выбор ветви — switch (static_cast<ENodeSection>(InSectionID))
5453     Ветка ENodeSection::Inputs
5455       Записывает в AddNewText значение LOCTEXT("AddNewInput", "Input")
5456       Записывает в MetaDataTag значение "AddNewInput"
5457       Возвращает CreateAddButton(InSectionID, AddNewText, MetaDataTag)
5460     Ветка ENodeSection::Outputs
5462       Записывает в AddNewText значение LOCTEXT("AddNewOutput", "Output")
5463       Записывает в MetaDataTag значение "AddNewOutput"
5464       Возвращает CreateAddButton(InSectionID, AddNewText, MetaDataTag)
5467     Ветка ENodeSection::Variables
5469       Записывает в AddNewText значение LOCTEXT("AddNewVariable", "Variable")
5470       Записывает в MetaDataTag значение "AddNewVariable"
5471       Возвращает CreateAddButton(InSectionID, AddNewText, MetaDataTag)
5474     Ветка default
5475       Выходит из ближайшего цикла или switch — break;
5479 Возвращает SNullWidget::NullWidget
```

<a id="sym-677085"></a>

## Metasound::Editor::FEditor::CanAddNewElementToSection

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5482 · function

```
bool Metasound::Editor::FEditor::CanAddNewElementToSection(int32 InSectionID) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 5482–5485

```
5484 Возвращает true
```

<a id="sym-677086"></a>

## Metasound::Editor::FEditor::OnAddButtonClickedOnSection

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5487 · function

```
FReply Metasound::Editor::FEditor::OnAddButtonClickedOnSection(int32 InSectionID)
```

AST · строки 5487–5592

```
5489 Объявляет — UObject* MetaSound = GetMetasoundObject();
5490 Если (!MetaSound)
5492   Возвращает FReply::Unhandled()
5495 Объявляет — const FName DataTypeName = GetMetasoundDataTypeName<float>();
5497 Объявляет — UMetasoundEditorGraph& Graph = GetMetaSoundGraphChecked();
5499 Объявляет — TArray<TObjectPtr<UObject>> SelectedObjects;
5501 Объявляет — FName NameToSelect;
5502 Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetBuilder();
5503 Выбор ветви — switch (static_cast<ENodeSection>(InSectionID))
5505   Ветка ENodeSection::Inputs
5507     Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddInputNode", "Add MetaSound Input"));
5508     Вызывает MetaSound->Modify()
5509     Вызывает Graph.Modify()
5511     Объявляет — FCreateNodeVertexParams VertexParams;
5512     Записывает в VertexParams.DataType значение DataTypeName
5514     Объявляет — FMetasoundFrontendClassInput ClassInput = FGraphBuilder::CreateUniqueClassInput(*MetaSound, VertexParams);
5515     Если (const FMetasoundFrontendNode* NewNode = DocBuilder.AddGraphInput(MoveTemp(ClassInput)))
5517       Записывает в NameToSelect значение NewNode->Name
5519       Объявляет — TObjectPtr<UMetasoundEditorGraphInput> Input = Graph.FindOrAddInput(NewNode->GetID());
5520       Если (ensure(Input))
5522         Вызывает SelectedObjects.Add(Input)
5526     Выходит из ближайшего цикла или switch — break;
5528   Ветка ENodeSection::Outputs
5530     Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddOutputNode", "Add MetaSound Output"));
5531     Вызывает MetaSound->Modify()
5532     Вызывает Graph.Modify()
5534     Объявляет — FCreateNodeVertexParams VertexParams;
5535     Записывает в VertexParams.DataType значение DataTypeName
5537     Объявляет — FMetasoundFrontendClassOutput ClassOutput = FGraphBuilder::CreateUniqueClassOutput(*MetaSound, VertexParams);
5538     Если (const FMetasoundFrontendNode* NewNode = DocBuilder.AddGraphOutput(MoveTemp(ClassOutput)))
5540       Записывает в NameToSelect значение NewNode->Name
5542       Объявляет — TObjectPtr<UMetasoundEditorGraphOutput> Output = Graph.FindOrAddOutput(NewNode->GetID());
5543       Если (ensure(Output))
5545         Вызывает SelectedObjects.Add(Output)
5549     Выходит из ближайшего цикла или switch — break;
5551   Ветка ENodeSection::Variables
5553     Объявляет — const FScopedTransaction Transaction(TEXT(""), LOCTEXT("AddVariableNode", "Add MetaSound Variable"), MetaSound);
5554     Вызывает MetaSound->Modify()
5555     Вызывает Graph.Modify()
5557     Объявляет — const FName VariableName = DocBuilder.GenerateUniqueVariableName(TEXT("Variable"));
5558     Объявляет — const FMetasoundFrontendVariable* FrontendVariable = DocBuilder.AddGraphVariable(VariableName, DataTypeName);
5559     Если (ensure(FrontendVariable))
5561       Объявляет — TObjectPtr<UMetasoundEditorGraphVariable> EditorVariable = Graph.FindOrAddVariable(FrontendVariable->Name);
5562       Если (ensure(EditorVariable))
5564         Вызывает SelectedObjects.Add(EditorVariable)
5565         Записывает в NameToSelect значение EditorVariable->GetMemberName()
5569     Выходит из ближайшего цикла или switch — break;
5571   Ветка default
5572     Возвращает FReply::Unhandled()
5576 Объявляет — Frontend::FMetaSoundAssetRegistrationOptions RegOptions = FGraphBuilder::GetDefaultRegistrationOptions();
5577 Записывает в RegOptions.bForceViewSynchronization значение true
5578 Вызывает FGraphBuilder::RegisterGraphWithFrontend(*MetaSound, MoveTemp(RegOptions))
5581 Если (GraphMembersMenu.IsValid())
5583   Вызывает GraphMembersMenu->RefreshAllActions(/* bPreserveExpansion */ true)
5584   Если (!NameToSelect.IsNone())
5586     Вызывает GraphMembersMenu->SelectItemByName(NameToSelect)
5587     Вызывает SetSelection(SelectedObjects)
5588     Вызывает SetDelayedRename()
5591 Возвращает FReply::Handled()
```

<a id="sym-677087"></a>

## Metasound::Editor::FEditor::CreateAddButton

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5594 · function

```
TSharedRef<SWidget> Metasound::Editor::FEditor::CreateAddButton(int32 InSectionID,FText AddNewText,FName MetaDataTag)
```

AST · строки 5594–5609

```
5596 Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &FEditor::OnAddButtonClickedOnSection, InSectionID) .IsEnabled(this, &FEditor::CanAddNewElementToSection, InSectionID) .ContentPadding(FMargin(1, 0)) .AddMetaData<FTagMetaData>(FTagMetaData(MetaDataTag)) .ToolTipText(AddNewText) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ]
```

<a id="sym-677088"></a>

## Metasound::Editor::FEditor::ShowFindInMetaSound

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5611 · function

```
void Metasound::Editor::FEditor::ShowFindInMetaSound()
```

AST · строки 5611–5618

```
5613 Вызывает TabManager->TryInvokeTab(TabNamesPrivate::Find)
5614 Если (FindWidget.IsValid())
5616   Вызывает FindWidget->FocusForUse()
```

<a id="sym-677089"></a>

## Metasound::Editor::FEditor::FindSelectedNodeInGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5620 · function

```
void Metasound::Editor::FEditor::FindSelectedNodeInGraph()
```

AST · строки 5620–5635

```
5622 Вызывает TabManager->TryInvokeTab(TabNamesPrivate::Find)
5623 Если (FindWidget.IsValid())
5625   Объявляет — const FGraphPanelSelectionSet& SelectedNodes = MetasoundGraphEditor->GetSelectedNodes();
5626   Перебор — for (UObject* Object : SelectedNodes)
5628     Если (UEdGraphNode* SelectedNode = Cast<UEdGraphNode>(Object))
5630       Объявляет — FString SearchTerms = SelectedNode->GetFindReferenceSearchString(EGetFindReferenceSearchStringFlags::UseSearchSyntax);
5631       Вызывает FindWidget->FocusForUse(SearchTerms)
```

<a id="sym-677090"></a>

## Metasound::Editor::FEditor::SetDelayedRename

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5637 · function

```
void Metasound::Editor::FEditor::SetDelayedRename()
```

Выполняет присваивание bMemberRenameRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 5637–5640

```
5639 Записывает в bMemberRenameRequested значение true
```

<a id="sym-677091"></a>

## Metasound::Editor::FEditor::UpdateEnabledTabs

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5642 · function

```
void Metasound::Editor::FEditor::UpdateEnabledTabs()
```

AST · строки 5642–5744

```
5644 Объявляет — using namespace Frontend;
5646 Если (!TabManager)
5648   Завершает вызов без значения
5651 Объявляет — auto ResolveTabEnablement = [this](FName TabName, bool bEnabled) { if (TSharedPtr<FTabSpawnerEntry> Spawner = TabManager->FindTabSpawnerFor(TabName)) { Spawner->SetMenuType(bEnabled ? ETabSpawnerMenuType::Enabled : ETabSpawnerMenuType::Hidden); } if (TSharedPtr<SDockTab> Tab = TabManager->FindExistingLiveTab(TabName)) { if (!bEnabled) { Tab->RequestCloseTab(); } } else { if (bEnabled) { TabManager->TryInvokeTab(TabName, false /* bInvokeAsInactive */); } } };
5674 Объявляет — auto RefreshViews = [this]() { RefreshGraphMemberMenu(); RefreshInterfaceView(); RefreshDetails(); };
5681 Если (FMetaSoundFrontendDocumentBuilder* DocBuilder = GetFrontendBuilder())
5683   Объявляет — const bool bHasProjectPageValues = DocBuilder->GetConstDocumentChecked().RootGraph.GetConstGraphPages().Num() > 1;
5685   Объявляет — const bool bEnablePageTab = IsPageGraphEditingEnabled(*DocBuilder, bHasProjectPageValues);
5687   Объявляет — bool bConfigVisibilitySet = false;
5688   Если (const FMetaSoundTemplate* Template = GetDocumentTemplate())
5690     Если (!AssetEditorPrivate::bIgnoreDocTemplateVisibilitySettings)
5692       Объявляет — const FMetaSoundTemplate::FEditorOptions& EdOptions = Template->GetEditorOptions();
5693       Объявляет — const bool bShowGraph = EdOptions.bGraphEditorVisible || AssetEditorPrivate::bShowGraphOverride;
5694       Вызывает ResolveTabEnablement(TabNamesPrivate::Find, bShowGraph)
5695       Вызывает ResolveTabEnablement(TabNamesPrivate::GraphCanvas, bShowGraph)
5696       Вызывает ResolveTabEnablement(TabNamesPrivate::Interfaces, EdOptions.bInterfaceEditingEnabled)
5697       Вызывает ResolveTabEnablement(TabNamesPrivate::Members, EdOptions.bMemberEditingEnabled)
5703       Перебор — for (const FBPIdWidgetDataPair& Pair : DocTemplateWidgetData)
5705         Вызывает ResolveTabEnablement(Pair.Value.TabInfo.TabName, EdOptions.bCustomTabEnabled)
5708       Вызывает RefreshViews()
5709       Записывает в bConfigVisibilitySet значение true
5713   Если (!bConfigVisibilitySet)
5716     Объявляет — constexpr bool bEnableTab = true;
5717     Вызывает ResolveTabEnablement(TabNamesPrivate::Find, bEnableTab)
5718     Вызывает ResolveTabEnablement(TabNamesPrivate::GraphCanvas, bEnableTab)
5719     Вызывает ResolveTabEnablement(TabNamesPrivate::Interfaces, bEnableTab)
5720     Вызывает ResolveTabEnablement(TabNamesPrivate::Members, bEnableTab)
5725     Объявляет — const bool bEnableTab = !AssetEditorPrivate::bIgnoreDocTemplateVisibilitySettings;
5726     Перебор — for (const FBPIdWidgetDataPair& Pair : DocTemplateWidgetData)
5728       Вызывает ResolveTabEnablement(Pair.Value.TabInfo.TabName, bEnableTab)
5734   Вызывает ResolveTabEnablement(TabNamesPrivate::Pages, bEnablePageTab)
5737   Объявляет — UObject* MetaSoundObject = GetMetasoundObject();
5738   Объявляет — const bool bEnableTab = MetaSoundObject && MetaSoundObject->IsA<USoundBase>();
5739   Вызывает ResolveTabEnablement(TabNamesPrivate::Analyzers, bEnableTab)
5742   Вызывает RefreshViews()
```

<a id="sym-677092"></a>

## Metasound::Editor::FEditor::UpdateEnabledTabs::__anone2013e004a02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5652 · function

```
Metasound::Editor::FEditor::UpdateEnabledTabs::__anone2013e004a02(FName TabName, bool bEnabled)
```

Лямбда AST · строки 5652–5672

```
5651 Захват лямбды — [this]
5653 Если (TSharedPtr<FTabSpawnerEntry> Spawner = TabManager->FindTabSpawnerFor(TabName))
5655   Вызывает Spawner->SetMenuType(bEnabled ? ETabSpawnerMenuType::Enabled : ETabSpawnerMenuType::Hidden)
5658 Если (TSharedPtr<SDockTab> Tab = TabManager->FindExistingLiveTab(TabName))
5660   Если (!bEnabled)
5662     Вызывает Tab->RequestCloseTab()
5665 Иначе
5667   Если (bEnabled)
5669     Вызывает TabManager->TryInvokeTab(TabName, false /* bInvokeAsInactive */)
```

<a id="sym-677093"></a>

## Metasound::Editor::FEditor::UpdateEnabledTabs::__anone2013e004b02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5675 · function

```
Metasound::Editor::FEditor::UpdateEnabledTabs::__anone2013e004b02()
```

Лямбда AST · строки 5675–5679

```
5674 Захват лямбды — [this]
5676 Вызывает RefreshGraphMemberMenu()
5677 Вызывает RefreshInterfaceView()
5678 Вызывает RefreshDetails()
```

<a id="sym-677094"></a>

## Metasound::Editor::FEditor::RebuildConnectionManager

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5746 · function

```
TUniquePtr<FGraphConnectionManager> Metasound::Editor::FEditor::RebuildConnectionManager(UAudioComponent * PreviewComp) const
```

AST · строки 5746–5785

```
5748 Объявляет — using namespace Engine;
5749 Объявляет — using namespace Frontend;
5751 Если (!PreviewComp || !Builder.IsValid())
5753   Возвращает MakeUnique<FGraphConnectionManager>()
5756 Объявляет — UMetaSoundSource* Source = Cast<UMetaSoundSource>(GetMetasoundObject());
5757 Если (!Source)
5759   Возвращает MakeUnique<FGraphConnectionManager>()
5762 Если (const FMetasoundFrontendGraph* GraphPage = FindPreferredPage(Source->GetConstDocument().RootGraph.GetConstGraphPages(), UMetaSoundSettings::GetPageOrder()))
5764   Если (GraphPage->PageID != Builder->GetConstBuilder().GetBuildPageID())
5766     Возвращает MakeUnique<FGraphConnectionManager>()
5769 Иначе
5771   Возвращает MakeUnique<FGraphConnectionManager>()
5774 Объявляет — FAudioDevice* AudioDevice = PreviewComp->GetAudioDevice();
5775 Если (!AudioDevice)
5777   Возвращает MakeUnique<FGraphConnectionManager>()
5780 Объявляет — const FSampleRate DeviceSampleRate = static_cast<FSampleRate>(AudioDevice->GetSampleRate());
5781 Объявляет — const uint32 PlayOrder = PreviewComp->GetLastPlayOrder();
5782 Объявляет — const uint64 TransmitterID = Audio::GetTransmitterID(PreviewComp->GetAudioComponentID(), 0, PlayOrder);
5784 Возвращает MakeUnique<FGraphConnectionManager>(*Source, *PreviewComp, TransmitterID, Source->GetOperatorSettings(DeviceSampleRate))
```

<a id="sym-677095"></a>

## Metasound::Editor::FEditor::UpdatePageInfo

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5787 · function

```
void Metasound::Editor::FEditor::UpdatePageInfo(bool bIsPlaying)
```

AST с фрагментами · строки 5787–5834

```
5789 Объявляет — using namespace Engine;
5790 Объявляет — using namespace Frontend;
5792 Объявляет — const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>();
5793 Вызывает check(Settings)
5795 Если (PageStatsWidget.IsValid())
5797   Объявляет — const FSlateColor* Color = nullptr;
5798   Объявляет — const FMetaSoundPageSettings* GraphPageSettings = nullptr;
5799   Объявляет — const FMetaSoundPageSettings* AuditionPageSettings = nullptr;
5801   Если (Builder.IsValid() && ShowPageGraphDetails())
5803     Если (const UMetasoundEditorSettings* EditorSettings = GetDefault<UMetasoundEditorSettings>())
5805       Записывает в AuditionPageSettings значение Settings->FindPageSettings(EditorSettings->GetAuditionPage())
5808     Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetConstBuilder();
5809     Объявляет — const FGuid& PageID = DocBuilder.GetBuildPageID();
5810     Если (bIsPlaying)
5812       Если (const FMetasoundFrontendGraph* Graph= FindPreferredPage(DocBuilder.GetConstDocumentChecked().RootGraph.GetConstGraphPages(), UMetaSoundSettings::GetPageOrder()))
5814         Если (Graph->PageID == PageID)
5816           Записывает в Color значение &Style::GetPageExecutingColor()
5820     Записывает в GraphPageSettings значение Settings->FindPageSettings(PageID)
5823   Вызывает PageStatsWidget->Update(AuditionPageSettings, GraphPageSettings, Color)
5826   Объявляет — TSharedPtr<SDockTab> GraphTab = TabManager->FindExistingLiveTab(TabNamesPrivate::GraphCanvas);
5827   Если (GraphTab.IsValid())
5829     Объявляет — const FText GraphTabLabel = FText::Format(LOCTEXT("GraphCanvasPageTab", "Graph Page: {0}"), PageStatsWidget.IsValid() ? FText::FromName(PageStatsWidget->GetDisplayedPageName()) : LOCTEXT("MetasoundGraphCanvasTitle", "MetaSound Graph"));
5831     Вызывает GraphTab->SetLabel(GraphTabLabel)
```

<a id="sym-677096"></a>

## Metasound::Editor::FEditor::UpdateRenderInfo

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5836 · function

```
void Metasound::Editor::FEditor::UpdateRenderInfo(bool bIsPlaying,float InDeltaTime)
```

AST · строки 5836–5847

```
5838 Если (!bIsPlaying)
5840   Вызывает SetPreviewID(INDEX_NONE)
5843 Если (RenderStatsWidget.IsValid())
5845   Вызывает RenderStatsWidget->Update(bIsPlaying, InDeltaTime, Cast<const UMetaSoundSource>(GetMetasoundObject()))
```

<a id="sym-677097"></a>

## Metasound::Editor::FEditor::FDocumentListener::OnBuilderReloaded

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5849 · function

```
void Metasound::Editor::FEditor::FDocumentListener::OnBuilderReloaded(Frontend::FDocumentModifyDelegates & OutDelegates)
```

Границы Ctags · строки 5849–5855

```
5851 Вызывает OutDelegates.PageDelegates.OnPageSet.AddSP(this, &FDocumentListener::OnPageSet)
5852 Вызывает OutDelegates.InterfaceDelegates.OnInputDefaultChanged.AddSP(this, &FDocumentListener::OnInputDefaultChanged)
5853 Вызывает OutDelegates.InterfaceDelegates.OnMemberMetadataSet.AddSP(this, &FDocumentListener::OnMemberMetadataSet)
5854 Вызывает OutDelegates.OnDocumentTemplateChanged.AddSP(this, &FDocumentListener::OnDocumentTemplateChanged)
```

<a id="sym-677098"></a>

## Metasound::Editor::FEditor::FDocumentListener::OnDocumentTemplateChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5857 · function

```
void Metasound::Editor::FEditor::FDocumentListener::OnDocumentTemplateChanged(const Frontend::FDocumentTemplateChangedArgs & Args)
```

Границы Ctags · строки 5857–5867

```
5859 Если (TSharedPtr<FEditor> ParentPtr = Parent.Pin())
5861   Если (Args.Type != Frontend::EDocumentTemplateChangeType::Property)
5863     Вызывает ParentPtr->ReloadAllDocTemplateTabs()
5864     Вызывает ParentPtr->UpdateEnabledTabs()
```

<a id="sym-677099"></a>

## Metasound::Editor::FEditor::FDocumentListener::OnPageSet

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5869 · function

```
void Metasound::Editor::FEditor::FDocumentListener::OnPageSet(const Frontend::FDocumentMutatePageArgs & Args)
```

Границы Ctags · строки 5869–5883

```
5871 Если (TSharedPtr<FEditor> ParentPtr = Parent.Pin())
5873   Вызывает ParentPtr->Stop()
5874   Вызывает ParentPtr->UpdatePageInfo(false)
5875   Записывает в ParentPtr->bRefreshGraph значение true
5876   Вызывает ParentPtr->RefreshExecVisibility(Args.PageID)
5878   Если (ParentPtr->GraphMembersMenu.IsValid())
5880     Вызывает ParentPtr->GraphMembersMenu->RefreshAllActions(true)
```

<a id="sym-677100"></a>

## Metasound::Editor::FEditor::RebuildUserWidgets

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5885 · function

```
void Metasound::Editor::FEditor::RebuildUserWidgets(UWorld & World,UAudioWidgetSubsystem & WidgetSubsystem,TSubclassOf<UInterface> InterfaceClass,TFunction<bool (UUserWidget *)> Filter,TFunction<FMetaSoundTemplateWidgetTabInfo (UUserWidget *)> OnTabConstruct,FGuid TargetBlueprintId)
```

AST · строки 5885–5951

```
5893 Объявляет — TFunction<bool(UBlueprint*)> BlueprintFilter;
5894 Если (TargetBlueprintId.IsValid())
5896   Записывает в BlueprintFilter значение [&TargetBlueprintId](UBlueprint* OtherBlueprint) { return OtherBlueprint && OtherBlueprint->GetBlueprintGuid() == TargetBlueprintId; }
5902 Объявляет — TArray<UUserWidget*> NewWidgets = WidgetSubsystem.CreateUserWidgets(World, InterfaceClass, MoveTemp(Filter), BlueprintFilter);
5903 Перебор — for (UUserWidget* UserWidget : NewWidgets)
5905   Вызывает check(UserWidget)
5906   Если (UBlueprint* OwningBlueprint = UBlueprint::GetBlueprintFromClass(UserWidget->GetClass()))
5908     Объявляет — const FBlueprintId& OwningBPId = OwningBlueprint->GetBlueprintGuid();
5910     Объявляет — FDelegateHandle RecompileHandle;
5914     Если (TargetBlueprintId.IsValid())
5916       Если (FUserWidgetData* WidgetData = DocTemplateWidgetData.Find(TargetBlueprintId))
5918         Записывает в RecompileHandle значение MoveTemp(WidgetData->RecompileHandle)
5921     Иначе
5923       Вызывает OwningBlueprint->OnCompiled().RemoveAll(this)
5926     Вызывает DocTemplateWidgetData.Remove(OwningBPId)
5928     Если (!RecompileHandle.IsValid())
5930       Записывает в RecompileHandle значение OwningBlueprint->OnCompiled().AddSP(this, &FEditor::OnDocTemplateWidgetBlueprintCompiled)
5933     Объявляет — TStrongObjectPtr<UUserWidget> UserWidgetPtr(UserWidget);
5934     Объявляет — FUserWidgetData& NewData = DocTemplateWidgetData.Add(OwningBPId, FUserWidgetData { .Class = InterfaceClass, .RecompileHandle = MoveTemp(RecompileHandle), .Widget = MoveTemp(UserWidgetPtr), .TabInfo = OnTabConstruct(UserWidget) });
5942     Объявляет — FMetaSoundFrontendDocumentBuilder* DocBuilder = GetFrontendBuilder();
5943     Вызывает checkf(DocBuilder, TEXT("Builder must exist by this point in user widget rebuild"))
5945     Объявляет — const UScriptStruct* ConfigStruct = DocBuilder->GetConstDocumentTemplate().GetScriptStruct();
5946     Вызывает checkf(ConfigStruct, TEXT("Builder must have a config set by this point in user widget rebuild"))
5948     Вызывает AssetEditorPrivate::SanitizeTabInfo(*ConfigStruct, NewData.TabInfo)
```

<a id="sym-677101"></a>

## Metasound::Editor::FEditor::RebuildUserWidgets::__anone2013e004c02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5897 · function

```
Metasound::Editor::FEditor::RebuildUserWidgets::__anone2013e004c02(UBlueprint* OtherBlueprint)
```

Лямбда AST · строки 5897–5899

```
5896 Захват лямбды — [&TargetBlueprintId]
5898 Возвращает OtherBlueprint && OtherBlueprint->GetBlueprintGuid() == TargetBlueprintId
```

<a id="sym-677102"></a>

## Metasound::Editor::FEditor::RefreshExecVisibility

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5953 · function

```
void Metasound::Editor::FEditor::RefreshExecVisibility(const FGuid & InPageID) const
```

AST · строки 5953–5971

```
5955 Если (PageStatsWidget.IsValid())
5957   Объявляет — TAttribute<EVisibility> ExecVisibility = TAttribute<EVisibility>::CreateSPLambda(AsShared(), [this, InPageID]() { using namespace Engine; if (Builder.IsValid() && ShowPageGraphDetails()) { const FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetConstBuilder(); const bool bIsPreviewing = IsPreviewingPageGraph(DocBuilder, InPageID); return bIsPreviewing ? EVisibility::HitTestInvisible : EVisibility::Collapsed; } return EVisibility::Collapsed; });
5969   Вызывает PageStatsWidget->SetExecVisibility(MoveTemp(ExecVisibility))
```

<a id="sym-677103"></a>

## Metasound::Editor::FEditor::RefreshExecVisibility::__anone2013e004d02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5958 · function

```
Metasound::Editor::FEditor::RefreshExecVisibility::__anone2013e004d02()
```

Лямбда AST · строки 5958–5968

```
5957 Захват лямбды — [this, InPageID]
5959 Объявляет — using namespace Engine;
5960 Если (Builder.IsValid() && ShowPageGraphDetails())
5962   Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetConstBuilder();
5963   Объявляет — const bool bIsPreviewing = IsPreviewingPageGraph(DocBuilder, InPageID);
5964   Возвращает bIsPreviewing ? EVisibility::HitTestInvisible : EVisibility::Collapsed
5967 Возвращает EVisibility::Collapsed
```

<a id="sym-677104"></a>

## Metasound::Editor::FEditor::FDocumentListener::OnInputDefaultChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 5973 · function

```
void Metasound::Editor::FEditor::FDocumentListener::OnInputDefaultChanged(const Frontend::FDocumentArrayPagedInputArgs & Args)
```

Границы Ctags · строки 5973–6017

```
5975 Если (TSharedPtr<FEditor> ParentPtr = Parent.Pin())
5977   Объявляет — UMetasoundEditorGraph* MetaSoundGraph = ParentPtr->GetMetaSoundGraph();
5978   Если (!MetaSoundGraph)
5980     Завершает вызов без значения
5983   Объявляет — const FMetaSoundFrontendDocumentBuilder& ConstBuilder = ParentPtr->Builder->GetConstBuilder();
5984   Объявляет — const FMetasoundFrontendGraphClass& GraphClass = ConstBuilder.GetConstDocumentChecked().RootGraph;
5985   Объявляет — const FMetasoundFrontendGraph& Graph = GraphClass.GetConstDefaultGraph();
5987   Объявляет — const TArray<FMetasoundFrontendClassInput>& GraphInputs = GraphClass.GetDefaultInterface().Inputs;
5988   Если (GraphInputs.IsValidIndex(Args.Index))
5990     Объявляет — const FMetasoundFrontendClassInput& GraphInput = GraphClass.GetDefaultInterface().Inputs[Args.Index];
5991     Объявляет — const FName InputName = GraphInput.Name;
5992     Объявляет — UMetasoundEditorGraphInput* EditorGraphInput = MetaSoundGraph->FindInput(InputName);
5996     Если (EditorGraphInput && GraphInput.TypeName == EditorGraphInput->GetDataType())
5998       Объявляет — UMetasoundEditorGraphMemberDefaultLiteral* Literal = EditorGraphInput->GetLiteral();
5999       Если (Literal)
6002         Вызывает Literal->Synchronize()
6003         Если (GEditor && MetaSoundGraph->IsPreviewing())
6005           Объявляет — UAudioComponent* PreviewComponent = GEditor->GetPreviewAudioComponent();
6006           Вызывает check(PreviewComponent)
6008           Если (TScriptInterface<IAudioParameterControllerInterface> ParamInterface = PreviewComponent)
6010             Вызывает Literal->UpdatePreviewInstance(InputName, ParamInterface)
```

<a id="sym-677105"></a>

## Metasound::Editor::FEditor::FDocumentListener::OnMemberMetadataSet

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 6019 · function

```
void Metasound::Editor::FEditor::FDocumentListener::OnMemberMetadataSet(FGuid MemberID)
```

Границы Ctags · строки 6019–6037

```
6021 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::Editor::FEditor::OnMemberMetadataSet)
6023 Если (TSharedPtr<FEditor> ParentPtr = Parent.Pin())
6025   Объявляет — UMetasoundEditorGraph* MetaSoundGraph = ParentPtr->GetMetaSoundGraph();
6026   Если (!MetaSoundGraph)
6028     Завершает вызов без значения
6031   Объявляет — UMetasoundEditorGraphMember* Member = MetaSoundGraph->FindMember(MemberID);
6032   Если (Member)
6034     Вызывает Member->InitializeLiteral(/*bForceRebind=*/ true)
```

<a id="sym-677106"></a>

## Metasound::Editor::FEditor::CanPromoteToInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 6039 · function

```
bool Metasound::Editor::FEditor::CanPromoteToInput()
```

AST · строки 6039–6050

```
6041 Если (MetasoundGraphEditor.IsValid())
6043   Объявляет — UMetasoundEditorGraph& Graph = GetMetaSoundGraphChecked();
6044   Если (const UEdGraphPin* TargetPin = MetasoundGraphEditor->GetGraphPinForMenu(); ensure(TargetPin))
6046     Возвращает TargetPin->Direction == EGPD_Input
6049 Возвращает false
```

<a id="sym-677107"></a>

## Metasound::Editor::FEditor::PromoteToInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 6052 · function

```
void Metasound::Editor::FEditor::PromoteToInput()
```

AST · строки 6052–6067

```
6054 Объявляет — using namespace Metasound::Frontend;
6056 Если (MetasoundGraphEditor.IsValid())
6058   Объявляет — UMetasoundEditorGraph& Graph = GetMetaSoundGraphChecked();
6060   Объявляет — UEdGraphPin* TargetPin = MetasoundGraphEditor->GetGraphPinForMenu();
6061   Вызывает check(TargetPin)
6063   Объявляет — UEdGraphNode* OwningNode = TargetPin->GetOwningNode();
6064   Объявляет — FVector2D Location = FVector2D(OwningNode->NodePosX, OwningNode->NodePosY);
6065   Вызывает SchemaUtils::PromoteToInput(&Graph, TargetPin, Location - DisplayStyle::NodeLayout::DefaultOffsetX, /*bSelectNewNode=*/ true)
```

<a id="sym-677108"></a>

## Metasound::Editor::FEditor::CanPromoteToOutput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 6069 · function

```
bool Metasound::Editor::FEditor::CanPromoteToOutput()
```

AST · строки 6069–6080

```
6071 Если (MetasoundGraphEditor.IsValid())
6073   Объявляет — UMetasoundEditorGraph& Graph = GetMetaSoundGraphChecked();
6074   Если (const UEdGraphPin* TargetPin = MetasoundGraphEditor->GetGraphPinForMenu(); ensure(TargetPin))
6076     Возвращает TargetPin->Direction == EGPD_Output
6079 Возвращает false
```

<a id="sym-677109"></a>

## Metasound::Editor::FEditor::PromoteToOutput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 6082 · function

```
void Metasound::Editor::FEditor::PromoteToOutput()
```

AST · строки 6082–6097

```
6084 Объявляет — using namespace Frontend;
6086 Если (MetasoundGraphEditor.IsValid())
6088   Объявляет — UMetasoundEditorGraph& Graph = GetMetaSoundGraphChecked();
6090   Объявляет — UEdGraphPin* TargetPin = MetasoundGraphEditor->GetGraphPinForMenu();
6091   Вызывает check(TargetPin)
6093   Объявляет — UEdGraphNode* OwningNode = TargetPin->GetOwningNode();
6094   Объявляет — FVector2D Location = FVector2D(OwningNode->NodePosX, OwningNode->NodePosY);
6095   Вызывает SchemaUtils::PromoteToOutput(&Graph, TargetPin, Location + DisplayStyle::NodeLayout::DefaultOffsetX * 2.f, /*bSelectNewNode=*/ true)
```

<a id="sym-677110"></a>

## Metasound::Editor::FEditor::CanPromoteToVariable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 6099 · function

```
bool Metasound::Editor::FEditor::CanPromoteToVariable()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 6099–6102

```
6101 Возвращает true
```

<a id="sym-677111"></a>

## Metasound::Editor::FEditor::PromoteToVariable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 6104 · function

```
void Metasound::Editor::FEditor::PromoteToVariable()
```

AST · строки 6104–6126

```
6106 Объявляет — using namespace Metasound::Frontend;
6108 Если (MetasoundGraphEditor.IsValid())
6110   Объявляет — UMetasoundEditorGraph& Graph = GetMetaSoundGraphChecked();
6112   Объявляет — UEdGraphPin* TargetPin = MetasoundGraphEditor->GetGraphPinForMenu();
6113   Вызывает check(TargetPin)
6115   Объявляет — UEdGraphNode* OwningNode = TargetPin->GetOwningNode();
6116   Объявляет — FVector2D Location = FVector2D(OwningNode->NodePosX, OwningNode->NodePosY);
6117   Если (TargetPin->Direction == EGPD_Input)
6119     Вызывает SchemaUtils::PromoteToVariable(&Graph, TargetPin, Location - DisplayStyle::NodeLayout::DefaultOffsetX, /*bSelectNewNode=*/ true)
6121   Иначе
6123     Вызывает SchemaUtils::PromoteToMutatorVariable(&Graph, TargetPin, Location + DisplayStyle::NodeLayout::DefaultOffsetX * 2.f, /*bSelectNewNode=*/ true)
```

<a id="sym-677112"></a>

## Metasound::Editor::FEditor::CanPromoteToDeferredVariable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 6128 · function

```
bool Metasound::Editor::FEditor::CanPromoteToDeferredVariable()
```

AST · строки 6128–6143

```
6130 Если (MetasoundGraphEditor.IsValid())
6132   Объявляет — UMetasoundEditorGraph& Graph = GetMetaSoundGraphChecked();
6134   Объявляет — UEdGraphPin* TargetPin = MetasoundGraphEditor->GetGraphPinForMenu();
6135   Вызывает check(TargetPin)
6137   Если (TargetPin->Direction == EGPD_Input)
6139     Возвращает true
6142 Возвращает false
```

<a id="sym-677113"></a>

## Metasound::Editor::FEditor::PromoteToDeferredVariable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 6145 · function

```
void Metasound::Editor::FEditor::PromoteToDeferredVariable()
```

AST · строки 6145–6160

```
6147 Объявляет — using namespace Frontend;
6149 Если (MetasoundGraphEditor.IsValid())
6151   Объявляет — UMetasoundEditorGraph& Graph = GetMetaSoundGraphChecked();
6153   Объявляет — UEdGraphPin* TargetPin = MetasoundGraphEditor->GetGraphPinForMenu();
6154   Вызывает check(TargetPin)
6156   Объявляет — UEdGraphNode* OwningNode = TargetPin->GetOwningNode();
6157   Объявляет — FVector2D Location = FVector2D(OwningNode->NodePosX, OwningNode->NodePosY);
6158   Вызывает SchemaUtils::PromoteToDeferredVariable(&Graph, TargetPin, Location - DisplayStyle::NodeLayout::DefaultOffsetX, /*bSelectNewNode=*/ true)
```

<a id="sym-677114"></a>

## Metasound::Editor::FEditor::PromotableSelectedNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 6162 · function

```
int32 Metasound::Editor::FEditor::PromotableSelectedNodes()
```

AST · строки 6162–6180

```
6164 Объявляет — int32 Counter = 0;
6166 Объявляет — FGraphPanelSelectionSet SelectedNodes = MetasoundGraphEditor->GetSelectedNodes();
6167 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
6169   Объявляет — UEdGraphNode* Node = Cast<UEdGraphNode>(*NodeIt);
6170   Перебор — for (const UEdGraphPin* Pin : Node->Pins)
6172     Если (Pin->Direction == EGPD_Input && !Pin->HasAnyConnections())
6174       Обновляет Counter операцией += с 1
6175       Выходит из ближайшего цикла или switch — break;
6179 Возвращает Counter
```

<a id="sym-677115"></a>

## Metasound::Editor::FEditor::CanPromoteAllToInputs

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 6182 · function

```
bool Metasound::Editor::FEditor::CanPromoteAllToInputs()
```

AST · строки 6182–6185

```
6184 Возвращает PromotableSelectedNodes() > 0
```

<a id="sym-677116"></a>

## Metasound::Editor::FEditor::PromoteAllToInputs

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 6187 · function

```
void Metasound::Editor::FEditor::PromoteAllToInputs()
```

AST · строки 6187–6260

```
6189 Объявляет — using namespace Frontend;
6191 Объявляет — UObject& ParentMetasound = *GetMetasoundObject();
6192 Объявляет — UMetasoundEditorGraph& MetasoundGraph = GetMetaSoundGraphChecked();
6194 Объявляет — const FScopedTransaction Transaction(LOCTEXT("PromoteNodeInputsToGraphInputs", "Promote MetaSound Node Inputs to Graph Inputs"));
6195 Вызывает ParentMetasound.Modify()
6196 Вызывает MetasoundGraph.Modify()
6198 Объявляет — FGraphPanelSelectionSet SelectedNodes = MetasoundGraphEditor->GetSelectedNodes();
6199 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
6201   Объявляет — UMetasoundEditorGraphNode* EdGraphNode = Cast<UMetasoundEditorGraphNode>(*NodeIt);
6202   Объявляет — FVector2D NodeOffset = FVector2D(0.f);
6204   Перебор — for (UEdGraphPin* Pin : EdGraphNode->Pins)
6206     Если (Pin->Direction != EGPD_Input || Pin->HasAnyConnections())
6208       Переходит к следующей итерации — continue;
6211     Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetBuilder();
6213     Объявляет — FMetasoundFrontendVertexHandle InputVertexHandle = FGraphBuilder::GetPinVertexHandle(DocBuilder, Pin);
6214     Вызывает check(InputVertexHandle.IsSet())
6215     Объявляет — const FMetasoundFrontendVertex* InputVertex = DocBuilder.FindNodeInput(InputVertexHandle.NodeID, InputVertexHandle.VertexID);
6216     Вызывает check(InputVertex)
6218     Объявляет — FName Name = DocBuilder.GenerateUniqueInputName(Pin->GetName());
6220     Объявляет — EMetaSoundBuilderResult Result = EMetaSoundBuilderResult::Failed;
6221     Объявляет — FMetasoundFrontendLiteral Literal;
6222     Вызывает FGraphBuilder::GetPinLiteral(*Pin, Literal)
6223     Объявляет — bool bIsConstructorInput = DocBuilder.GetNodeInputAccessType(InputVertexHandle.NodeID, InputVertexHandle.VertexID) == EMetasoundFrontendVertexAccessType::Value;
6224     Объявляет — FMetaSoundBuilderNodeOutputHandle OutputHandle = Builder->AddGraphInputNode(Name, InputVertex->TypeName, Literal, Result, bIsConstructorInput);
6225     Вызывает check(Result == EMetaSoundBuilderResult::Succeeded)
6227     Объявляет — FVector2D Location = FVector2D(EdGraphNode->NodePosX, EdGraphNode->NodePosY);
6228     Обновляет Location операцией -= с DisplayStyle::NodeLayout::DefaultOffsetX
6229     Обновляет Location операцией += с NodeOffset
6230     Обновляет NodeOffset операцией += с DisplayStyle::NodeLayout::DefaultOffsetY * 0.5f
6232     Вызывает Builder->SetNodeLocation(OutputHandle.NodeID, Location, Result)
6233     Вызывает check(Result == EMetaSoundBuilderResult::Succeeded)
6235     Если (const FMetasoundFrontendNode* NewTemplateNode = FInputNodeTemplate::CreateNode(DocBuilder, Name))
6237       Если (UMetasoundEditorGraphNode* NewGraphNode = FGraphBuilder::AddInputNode(ParentMetasound, NewTemplateNode->GetID()))
6239         Объявляет — FMetaSoundNodeHandle NewNodeHandle(NewGraphNode->GetFrontendNode()->GetID());
6240         Объявляет — FName OutputName = NewGraphNode->GetFrontendNode()->Interface.Outputs[0].Name;
6241         Записывает в OutputHandle значение Builder->FindNodeOutputByName(NewNodeHandle, OutputName, Result)
6242         Вызывает check(Result == EMetaSoundBuilderResult::Succeeded)
6244         Объявляет — FMetaSoundNodeHandle SourceNodeHandle(EdGraphNode->GetFrontendNode()->GetID());
6245         Объявляет — FMetaSoundBuilderNodeInputHandle InputHandle = Builder->FindNodeInputByName(SourceNodeHandle, InputVertex->Name, Result);
6246         Вызывает check(Result == EMetaSoundBuilderResult::Succeeded)
6248         Вызывает Builder->ConnectNodes(OutputHandle, InputHandle, Result)
6249         Вызывает check(Result == EMetaSoundBuilderResult::Succeeded)
6256 Объявляет — Frontend::FMetaSoundAssetRegistrationOptions RegOptions = FGraphBuilder::GetDefaultRegistrationOptions();
6257 Записывает в RegOptions.bForceViewSynchronization значение true
6258 Вызывает FGraphBuilder::RegisterGraphWithFrontend(ParentMetasound, MoveTemp(RegOptions))
```

<a id="sym-677117"></a>

## Metasound::Editor::FEditor::CanPromoteAllToCommonInputs

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 6262 · function

```
bool Metasound::Editor::FEditor::CanPromoteAllToCommonInputs()
```

AST · строки 6262–6265

```
6264 Возвращает PromotableSelectedNodes() > 1
```

<a id="sym-677118"></a>

## Metasound::Editor::FEditor::PromoteAllToCommonInputs

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 6267 · function

```
void Metasound::Editor::FEditor::PromoteAllToCommonInputs()
```

AST · строки 6267–6374

```
6269 Объявляет — using namespace Frontend;
6271 Объявляет — UObject& ParentMetasound = *GetMetasoundObject();
6272 Объявляет — UMetasoundEditorGraph& MetasoundGraph = GetMetaSoundGraphChecked();
6274 Объявляет — const FScopedTransaction Transaction(LOCTEXT("PromoteNodeInputsToCommonGraphInputs", "Promote MetaSound Node Inputs to Shared Graph Inputs"));
6275 Вызывает ParentMetasound.Modify()
6276 Вызывает MetasoundGraph.Modify()
6278 Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetBuilder();
6281 Объявляет — TMap<TPair<FName, FName>, TArray<UEdGraphPin*>> PinsMap;
6282 Объявляет — TMap<FGuid, FVector2D> NodeOffsets;
6285 Объявляет — FGraphPanelSelectionSet SelectedNodes = MetasoundGraphEditor->GetSelectedNodes();
6286 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
6288   Объявляет — UEdGraphNode* EdGraphNode = Cast<UEdGraphNode>(*NodeIt);
6289   Перебор — for (UEdGraphPin* Pin : EdGraphNode->Pins)
6291     Если (Pin->Direction == EGPD_Input && !Pin->HasAnyConnections())
6294       Объявляет — FMetasoundFrontendVertexHandle InputVertexHandle = FGraphBuilder::GetPinVertexHandle(DocBuilder, Pin);
6295       Вызывает check(InputVertexHandle.IsSet())
6296       Объявляет — const FMetasoundFrontendVertex* InputVertex = DocBuilder.FindNodeInput(InputVertexHandle.NodeID, InputVertexHandle.VertexID);
6297       Вызывает check(InputVertex)
6299       Объявляет — TPair<FName, FName> Pair = { Pin->GetFName(), InputVertex->TypeName };
6301       Если (TArray<UEdGraphPin*>* PtrArr = PinsMap.Find(Pair))
6303         Вызывает PtrArr->Add(Pin)
6305       Иначе
6307         Объявляет — TArray<UEdGraphPin*> Arr;
6308         Вызывает Arr.Add(Pin)
6309         Вызывает PinsMap.Add(Pair, Arr)
6313     Вызывает NodeOffsets.Add(EdGraphNode->NodeGuid, FVector2D(0.f))
6317 Перебор — for (const TPair<TPair<FName, FName>, TArray<UEdGraphPin*>>& Pair : PinsMap)
6319   Вызывает check(Pair.Value.Num() != 0)
6321   Объявляет — FName PinName = Pair.Key.Key;
6322   Объявляет — FName TypeName = Pair.Key.Value;
6323   Объявляет — UEdGraphPin* SourcePin = Pair.Value[0];
6324   Объявляет — FMetasoundFrontendVertexHandle InputVertexHandle = FGraphBuilder::GetPinVertexHandle(DocBuilder, SourcePin);
6325   Объявляет — FName InputName = DocBuilder.GenerateUniqueInputName(PinName.ToString());
6327   Объявляет — EMetaSoundBuilderResult Result = EMetaSoundBuilderResult::Failed;
6328   Объявляет — FMetasoundFrontendLiteral Literal;
6329   Вызывает FGraphBuilder::GetPinLiteral(*SourcePin, Literal)
6330   Объявляет — bool bIsConstructorInput = DocBuilder.GetNodeInputAccessType(InputVertexHandle.NodeID, InputVertexHandle.VertexID) == EMetasoundFrontendVertexAccessType::Value;
6331   Объявляет — FMetaSoundBuilderNodeOutputHandle OutputHandle = Builder->AddGraphInputNode(InputName, TypeName, Literal, Result, bIsConstructorInput);
6332   Вызывает check(Result == EMetaSoundBuilderResult::Succeeded)
6334   Объявляет — FVector2D* NodeOffset = NodeOffsets.Find(SourcePin->GetOwningNode()->NodeGuid);
6335   Вызывает check(NodeOffset)
6337   Объявляет — FVector2D Location = FVector2D(SourcePin->GetOwningNode()->NodePosX, SourcePin->GetOwningNode()->NodePosY);
6338   Обновляет Location операцией -= с DisplayStyle::NodeLayout::DefaultOffsetX
6339   Обновляет Location операцией += с *NodeOffset
6340   Обновляет *NodeOffset операцией += с DisplayStyle::NodeLayout::DefaultOffsetY * 0.5f
6342   Вызывает Builder->SetNodeLocation(OutputHandle.NodeID, Location, Result)
6343   Вызывает check(Result == EMetaSoundBuilderResult::Succeeded)
6345   Если (const FMetasoundFrontendNode* NewTemplateNode = FInputNodeTemplate::CreateNode(DocBuilder, InputName))
6347     Если (UMetasoundEditorGraphNode* NewGraphNode = FGraphBuilder::AddInputNode(ParentMetasound, NewTemplateNode->GetID()))
6349       Объявляет — FMetaSoundNodeHandle NewNodeHandle(NewGraphNode->GetFrontendNode()->GetID());
6350       Объявляет — FName OutputName = NewGraphNode->GetFrontendNode()->Interface.Outputs[0].Name;
6351       Записывает в OutputHandle значение Builder->FindNodeOutputByName(NewNodeHandle, OutputName, Result)
6352       Вызывает check(Result == EMetaSoundBuilderResult::Succeeded)
6354       Перебор — for (const UEdGraphPin* Pin : Pair.Value)
6356         Объявляет — UMetasoundEditorGraphNode* EdGraphNode = Cast<UMetasoundEditorGraphNode>(Pin->GetOwningNode());
6358         Объявляет — FMetaSoundNodeHandle SourceNodeHandle(EdGraphNode->GetFrontendNode()->GetID());
6359         Объявляет — FMetaSoundBuilderNodeInputHandle InputHandle = Builder->FindNodeInputByName(SourceNodeHandle, PinName, Result);
6360         Вызывает check(Result == EMetaSoundBuilderResult::Succeeded)
6362         Вызывает Builder->ConnectNodes(OutputHandle, InputHandle, Result)
6363         Вызывает check(Result == EMetaSoundBuilderResult::Succeeded)
6370 Объявляет — Frontend::FMetaSoundAssetRegistrationOptions RegOptions = FGraphBuilder::GetDefaultRegistrationOptions();
6371 Записывает в RegOptions.bForceViewSynchronization значение true
6372 Вызывает FGraphBuilder::RegisterGraphWithFrontend(ParentMetasound, MoveTemp(RegOptions))
```

<a id="sym-677119"></a>

## Metasound::Editor::FEditor::SetDroppedObjectsInfo

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 6376 · function

```
void Metasound::Editor::FEditor::SetDroppedObjectsInfo(FDroppedObjectsInfo InInfo)
```

AST · строки 6376–6379

```
6378 Записывает в DroppedObjectsInfo значение TOptional<FDroppedObjectsInfo>(MoveTemp(InInfo))
```

<a id="sym-677120"></a>

## Metasound::Editor::FEditor::GetDroppedObjectsInfo

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 6381 · function

```
const TOptional<FDroppedObjectsInfo> & Metasound::Editor::FEditor::GetDroppedObjectsInfo() const
```

Границы Ctags · строки 6381–6384

```
6383 Возвращает DroppedObjectsInfo
```

<a id="sym-677121"></a>

## Metasound::Editor::FEditor::ClearDroppedObjectsInfo

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.cpp, строка 6386 · function

```
void Metasound::Editor::FEditor::ClearDroppedObjectsInfo()
```

Передаёт управление DroppedObjectsInfo.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 6386–6389

```
6388 Вызывает DroppedObjectsInfo.Reset()
```

<a id="sym-677122"></a>

## UMetasoundEditorViewBase::SetMetasound

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 80 · function

```
void UMetasoundEditorViewBase::SetMetasound(UObject * InMetasound)
```

Выполняет присваивание Metasound из InMetasound. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–80

```
80 Записывает в Metasound значение InMetasound
```

<a id="sym-677123"></a>

## UMetasoundEditorViewBase::GetMetasound

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 81 · function

```
const UObject * UMetasoundEditorViewBase::GetMetasound() const
```

Возвращает результат Metasound.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает Metasound.Get()
```

<a id="sym-677124"></a>

## UMetasoundEditorViewBase::GetMetasound

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 82 · function

```
UObject * UMetasoundEditorViewBase::GetMetasound()
```

Возвращает результат Metasound.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает Metasound.Get()
```

<a id="sym-677125"></a>

## Metasound::Editor::IsPreviewingPageInputDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 104 · prototype

```
bool Metasound::Editor::IsPreviewingPageInputDefault(const FMetaSoundFrontendDocumentBuilder & Builder,const FMetasoundFrontendClassInput & InClassInput,const FGuid & InPageID)
```

[Разбор связанной реализации](symbols-0677.md#sym-676839)

<a id="sym-677126"></a>

## Metasound::Editor::IsPreviewingPageGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 105 · prototype

```
bool Metasound::Editor::IsPreviewingPageGraph(const FMetaSoundFrontendDocumentBuilder & Builder,const FGuid & InPageID)
```

[Разбор связанной реализации](symbols-0677.md#sym-676840)

<a id="sym-677127"></a>

## Metasound::Editor::IsPageAuditioningEnabled

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 107 · prototype

```
bool Metasound::Editor::IsPageAuditioningEnabled(const FMetaSoundFrontendDocumentBuilder & Builder,bool bHasProjectPageValues)
```

Реализация для этой записи пока не установлена.

<a id="sym-677128"></a>

## Metasound::Editor::IsPageGraphEditingEnabled

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 108 · prototype

```
bool Metasound::Editor::IsPageGraphEditingEnabled(const FMetaSoundFrontendDocumentBuilder & Builder,bool bHasProjectPageValues)
```

[Разбор связанной реализации](symbols-0677.md#sym-676842)

<a id="sym-677129"></a>

## Metasound::Editor::IsInputPageEditingEnabled

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 109 · prototype

```
bool Metasound::Editor::IsInputPageEditingEnabled(const FMetaSoundFrontendDocumentBuilder & Builder,bool bHasProjectPageValues)
```

[Разбор связанной реализации](symbols-0677.md#sym-676843)

<a id="sym-677130"></a>

## Metasound::Editor::FEditor::FEditor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 130 · prototype

```
Metasound::Editor::FEditor::FEditor()
```

[Разбор связанной реализации](symbols-0677.md#sym-676877)

<a id="sym-677131"></a>

## Metasound::Editor::FEditor::~FEditor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 131 · prototype

```
Metasound::Editor::FEditor::~FEditor()
```

[Разбор связанной реализации](symbols-0677.md#sym-676890)

<a id="sym-677132"></a>

## Metasound::Editor::FEditor::RegisterTabSpawners

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 133 · prototype

```
void Metasound::Editor::FEditor::RegisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0677.md#sym-676878)

<a id="sym-677133"></a>

## Metasound::Editor::FEditor::UnregisterTabSpawners

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 134 · prototype

```
void Metasound::Editor::FEditor::UnregisterTabSpawners(const TSharedRef<FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0677.md#sym-676886)

<a id="sym-677134"></a>

## Metasound::Editor::FEditor::GetGraphEditor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 136 · prototype

```
TSharedPtr<SGraphEditor> Metasound::Editor::FEditor::GetGraphEditor() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676968)

<a id="sym-677135"></a>

## Metasound::Editor::FEditor::InitMetasoundEditor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 139 · prototype

```
void Metasound::Editor::FEditor::InitMetasoundEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UObject * ObjectToEdit)
```

[Разбор связанной реализации](symbols-0677.md#sym-676891)

Комментарий исходника

```
Edits the specified Metasound object
```

<a id="sym-677136"></a>

## Metasound::Editor::FEditor::GetAudioComponent

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 141 · prototype

```
UAudioComponent * Metasound::Editor::FEditor::GetAudioComponent() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677031)

<a id="sym-677137"></a>

## Metasound::Editor::FEditor::GetDocumentTemplate

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 143 · prototype

```
const Frontend::FMetaSoundTemplate * Metasound::Editor::FEditor::GetDocumentTemplate() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677032)

<a id="sym-677138"></a>

## Metasound::Editor::FEditor::GetFrontendBuilder

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 144 · prototype

```
FMetaSoundFrontendDocumentBuilder * Metasound::Editor::FEditor::GetFrontendBuilder() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677033)

<a id="sym-677139"></a>

## Metasound::Editor::FEditor::GetMetasoundObject

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 147 · prototype

```
UObject * Metasound::Editor::FEditor::GetMetasoundObject() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676892)

Комментарий исходника

```
IMetasoundEditor interface
```

<a id="sym-677140"></a>

## Metasound::Editor::FEditor::SetSelection

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 148 · prototype

```
void Metasound::Editor::FEditor::SetSelection(const TArray<UObject * > & SelectedObjects,bool bInvokeTabOnSelectionSet=true)
```

[Разбор связанной реализации](symbols-0677.md#sym-676893)

<a id="sym-677141"></a>

## Metasound::Editor::FEditor::GetBoundsForSelectedNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 149 · prototype

```
bool Metasound::Editor::FEditor::GetBoundsForSelectedNodes(FSlateRect & Rect,float Padding)
```

[Разбор связанной реализации](symbols-0677.md#sym-676895)

<a id="sym-677142"></a>

## Metasound::Editor::FEditor::GetToolkitFName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 152 · prototype

```
FName Metasound::Editor::FEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676896)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-677143"></a>

## Metasound::Editor::FEditor::GetBaseToolkitName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 153 · prototype

```
FText Metasound::Editor::FEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676897)

<a id="sym-677144"></a>

## Metasound::Editor::FEditor::GetWorldCentricTabPrefix

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 154 · prototype

```
FString Metasound::Editor::FEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676898)

<a id="sym-677145"></a>

## Metasound::Editor::FEditor::GetWorldCentricTabColorScale

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 155 · prototype

```
FLinearColor Metasound::Editor::FEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676899)

<a id="sym-677146"></a>

## Metasound::Editor::FEditor::GetDefaultTabIcon

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 156 · prototype

```
const FSlateBrush * Metasound::Editor::FEditor::GetDefaultTabIcon() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676900)

<a id="sym-677147"></a>

## Metasound::Editor::FEditor::GetDefaultTabColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 157 · prototype

```
FLinearColor Metasound::Editor::FEditor::GetDefaultTabColor() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676901)

<a id="sym-677148"></a>

## Metasound::Editor::FEditor::GetEditorName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 160 · prototype

```
FName Metasound::Editor::FEditor::GetEditorName() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676902)

Комментарий исходника

```
IAssetEditorInstance interface
```

<a id="sym-677149"></a>

## Metasound::Editor::FEditor::GetDocumentationLink

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 162 · function

```
FString Metasound::Editor::FEditor::GetDocumentationLink() const
```

AST · строки 162–165

```
164 Возвращает FString(TEXT("working-with-audio/sound-sources/meta-sounds"))
```

<a id="sym-677150"></a>

## Metasound::Editor::FEditor::PostUndo

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 168 · prototype

```
void Metasound::Editor::FEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0677.md#sym-676903)

Комментарий исходника

```
FEditorUndoClient Interface
```

<a id="sym-677151"></a>

## Metasound::Editor::FEditor::PostRedo

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 169 · function

```
void Metasound::Editor::FEditor::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 169–169

```
169 Вызывает PostUndo(bSuccess)
```

<a id="sym-677152"></a>

## Metasound::Editor::FEditor::Tick

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 172 · prototype

```
void Metasound::Editor::FEditor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0678.md#sym-677074)

Комментарий исходника

```
FTickableEditorObject Interface
```

<a id="sym-677153"></a>

## Metasound::Editor::FEditor::GetStatId

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 173 · prototype

```
TStatId Metasound::Editor::FEditor::GetStatId() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677077)

<a id="sym-677154"></a>

## Metasound::Editor::FEditor::GetTickableTickType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 174 · function

```
ETickableTickType Metasound::Editor::FEditor::GetTickableTickType() const
```

AST · строки 174–174

```
174 Возвращает ETickableTickType::Always
```

<a id="sym-677155"></a>

## Metasound::Editor::FEditor::Play

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 176 · prototype

```
void Metasound::Editor::FEditor::Play()
```

[Разбор связанной реализации](symbols-0677.md#sym-676961)

<a id="sym-677156"></a>

## Metasound::Editor::FEditor::Stop

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 177 · prototype

```
void Metasound::Editor::FEditor::Stop()
```

[Разбор связанной реализации](symbols-0677.md#sym-676969)

<a id="sym-677157"></a>

## Metasound::Editor::FEditor::IgnoreDocTemplateVisibilitySettings

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 180 · prototype

```
bool Metasound::Editor::FEditor::IgnoreDocTemplateVisibilitySettings()
```

[Разбор связанной реализации](symbols-0677.md#sym-676887)

Комментарий исходника

```
Returns whether or not template visibility settings should be ignored (for debugging/development)
```

<a id="sym-677158"></a>

## Metasound::Editor::FEditor::IsLiveAuditionEnabled

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 183 · prototype

```
bool Metasound::Editor::FEditor::IsLiveAuditionEnabled()
```

[Разбор связанной реализации](symbols-0677.md#sym-676888)

Комментарий исходника

```
Returns whether or not live audition is enabled for previewing
```

<a id="sym-677159"></a>

## Metasound::Editor::FEditor::IsPlaying

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 185 · prototype

```
bool Metasound::Editor::FEditor::IsPlaying() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676889)

<a id="sym-677160"></a>

## Metasound::Editor::FEditor::CanPasteNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 188 · prototype

```
bool Metasound::Editor::FEditor::CanPasteNodes()
```

[Разбор связанной реализации](symbols-0678.md#sym-677053)

Комментарий исходника

```
Whether pasting the current data on the clipboard to the focused graph is permissible
```

<a id="sym-677161"></a>

## Metasound::Editor::FEditor::DuplicateNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 191 · prototype

```
void Metasound::Editor::FEditor::DuplicateNodes()
```

[Разбор связанной реализации](symbols-0678.md#sym-677024)

Комментарий исходника

```
Duplicates the selected node(s) in the graph
```

<a id="sym-677162"></a>

## Metasound::Editor::FEditor::RefreshDetails

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 194 · prototype

```
void Metasound::Editor::FEditor::RefreshDetails()
```

[Разбор связанной реализации](symbols-0678.md#sym-677046)

Комментарий исходника

```
Forces all UX pertaining to the root graph's details panel to be refreshed.
```

<a id="sym-677163"></a>

## Metasound::Editor::FEditor::PasteNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 197 · prototype

```
void Metasound::Editor::FEditor::PasteNodes(const FVector2D * InLocation=nullptr)
```

[Разбор связанной реализации](symbols-0678.md#sym-677025)

Комментарий исходника

```
Pastes node(s) from the clipboard to the graph
```

<a id="sym-677164"></a>

## Metasound::Editor::FEditor::PasteNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 198 · prototype

```
void Metasound::Editor::FEditor::PasteNodes(const FVector2D * InLocation,const FText & InTransactionText)
```

[Разбор связанной реализации](symbols-0678.md#sym-677026)

<a id="sym-677165"></a>

## Metasound::Editor::FEditor::GetConnectionManager

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 201 · prototype

```
FGraphConnectionManager & Metasound::Editor::FEditor::GetConnectionManager()
```

[Разбор связанной реализации](symbols-0678.md#sym-677029)

Комментарий исходника

```
Returns Graph Connection Manager associated with this editor
```

<a id="sym-677166"></a>

## Metasound::Editor::FEditor::GetConnectionManager

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 202 · prototype

```
const FGraphConnectionManager & Metasound::Editor::FEditor::GetConnectionManager() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677030)

<a id="sym-677167"></a>

## Metasound::Editor::FEditor::RefreshGraphMemberMenu

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 205 · prototype

```
UMetasoundEditorGraphMember * Metasound::Editor::FEditor::RefreshGraphMemberMenu()
```

[Разбор связанной реализации](symbols-0678.md#sym-677049)

Комментарий исходника

```
Forces all UX pertaining to the root graph's interface to be refreshed, returning the first selected member.
```

<a id="sym-677168"></a>

## Metasound::Editor::FEditor::UpdateSelectedNodeClasses

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 208 · prototype

```
void Metasound::Editor::FEditor::UpdateSelectedNodeClasses()
```

[Разбор связанной реализации](symbols-0678.md#sym-677050)

Комментарий исходника

```
Updates selected node classes to highest class found in the MetaSound Class Registry.
```

<a id="sym-677169"></a>

## Metasound::Editor::FEditor::IsAuditionable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 211 · prototype

```
bool Metasound::Editor::FEditor::IsAuditionable() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677080)

Комментарий исходника

```
Whether or not MetaSound can be auditioned
```

<a id="sym-677170"></a>

## Metasound::Editor::FEditor::IsGraphEditable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 214 · prototype

```
bool Metasound::Editor::FEditor::IsGraphEditable() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677081)

Комментарий исходника

```
Whether the displayed graph is marked as editable
```

<a id="sym-677171"></a>

## Metasound::Editor::FEditor::ClearSelectionAndSelectNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 216 · prototype

```
void Metasound::Editor::FEditor::ClearSelectionAndSelectNode(UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-0678.md#sym-677082)

<a id="sym-677172"></a>

## Metasound::Editor::FEditor::GetNumNodesSelected

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 218 · prototype

```
int32 Metasound::Editor::FEditor::GetNumNodesSelected() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677083)

<a id="sym-677173"></a>

## Metasound::Editor::FEditor::CreateAnalyzers

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 221 · prototype

```
void Metasound::Editor::FEditor::CreateAnalyzers(UMetaSoundSource & MetaSoundSource)
```

[Разбор связанной реализации](symbols-0677.md#sym-676917)

Комментарий исходника

```
Creates analyzers
```

<a id="sym-677174"></a>

## Metasound::Editor::FEditor::DestroyAnalyzers

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 224 · prototype

```
void Metasound::Editor::FEditor::DestroyAnalyzers()
```

[Разбор связанной реализации](symbols-0677.md#sym-676944)

Комментарий исходника

```
Destroys analyzers
```

<a id="sym-677175"></a>

## Metasound::Editor::FEditor::JumpToNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 228 · function

```
void Metasound::Editor::FEditor::JumpToNodes(const TArray<TNodeType * > & InNodes)
```

AST · строки 228–261

```
230 Если (!MetasoundGraphEditor.IsValid())
232   Завершает вызов без значения
235 Вызывает MetasoundGraphEditor->ClearSelectionSet()
236 Объявляет — const UMetasoundEditorGraph& Graph = GetMetaSoundGraphChecked();
237 Если (!InNodes.IsEmpty())
239   Если (SGraphPanel* GraphPanel = MetasoundGraphEditor->GetGraphPanel())
241     Объявляет — FVector2D BottomLeft = { TNumericLimits<float>::Max(), TNumericLimits<float>::Max() };
242     Объявляет — FVector2D TopRight = { TNumericLimits<float>::Min(), TNumericLimits<float>::Min() };
243     Перебор — for (TNodeType* Node : InNodes)
245       Если (!Node || Node->GetGraph() != &Graph)
247         Переходит к следующей итерации — continue;
250       Объявляет — constexpr bool bSelected = true;
251       Вызывает MetasoundGraphEditor->SetNodeSelection(Node, bSelected)
252       Записывает в BottomLeft.X значение FMath::Min(BottomLeft.X, Node->NodePosX)
253       Записывает в BottomLeft.Y значение FMath::Min(BottomLeft.Y, Node->NodePosY)
254       Записывает в TopRight.X значение FMath::Max(TopRight.X, Node->NodePosX + Node->EstimateNodeWidth())
255       Записывает в TopRight.Y значение FMath::Max(TopRight.Y, Node->NodePosY)
258     Вызывает GraphPanel->JumpToRect(BottomLeft, TopRight)
```

<a id="sym-677176"></a>

## Metasound::Editor::FEditor::SetDelayedRename

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 263 · prototype

```
void Metasound::Editor::FEditor::SetDelayedRename()
```

[Разбор связанной реализации](symbols-0678.md#sym-677090)

<a id="sym-677177"></a>

## Metasound::Editor::FEditor::SetDroppedObjectsInfo

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 265 · prototype

```
void Metasound::Editor::FEditor::SetDroppedObjectsInfo(FDroppedObjectsInfo InInfo)
```

[Разбор связанной реализации](symbols-0678.md#sym-677119)

<a id="sym-677178"></a>

## Metasound::Editor::FEditor::GetDroppedObjectsInfo

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 266 · prototype

```
const TOptional<FDroppedObjectsInfo> & Metasound::Editor::FEditor::GetDroppedObjectsInfo() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677120)

<a id="sym-677179"></a>

## Metasound::Editor::FEditor::ClearDroppedObjectsInfo

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 268 · prototype

```
void Metasound::Editor::FEditor::ClearDroppedObjectsInfo()
```

[Разбор связанной реализации](symbols-0678.md#sym-677121)

<a id="sym-677180"></a>

## Metasound::Editor::FEditor::ReloadAllDocTemplateTabs

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 271 · prototype

```
void Metasound::Editor::FEditor::ReloadAllDocTemplateTabs()
```

[Разбор связанной реализации](symbols-0677.md#sym-676918)

Комментарий исходника

```
Reloads all document template tabs
```

<a id="sym-677181"></a>

## Metasound::Editor::FEditor::CanRenameOnActionNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 275 · prototype

```
bool Metasound::Editor::FEditor::CanRenameOnActionNode(TWeakPtr<FGraphActionNode> InSelectedNode) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676916)

Комментарий исходника

```
Callbacks for action tree
```

<a id="sym-677182"></a>

## Metasound::Editor::FEditor::CanAddNewElementToSection

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 276 · prototype

```
bool Metasound::Editor::FEditor::CanAddNewElementToSection(int32 InSectionID) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677085)

<a id="sym-677183"></a>

## Metasound::Editor::FEditor::CollectAllActions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 277 · prototype

```
void Metasound::Editor::FEditor::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-0678.md#sym-677056)

<a id="sym-677184"></a>

## Metasound::Editor::FEditor::CollectStaticSections

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 278 · prototype

```
void Metasound::Editor::FEditor::CollectStaticSections(TArray<int32> & StaticSectionIDs)
```

[Разбор связанной реализации](symbols-0678.md#sym-677059)

<a id="sym-677185"></a>

## Metasound::Editor::FEditor::CreateAddButton

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 279 · prototype

```
TSharedRef<SWidget> Metasound::Editor::FEditor::CreateAddButton(int32 InSectionID,FText AddNewText,FName MetaDataTag)
```

[Разбор связанной реализации](symbols-0678.md#sym-677087)

<a id="sym-677186"></a>

## Metasound::Editor::FEditor::GetFilterText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 280 · prototype

```
FText Metasound::Editor::FEditor::GetFilterText() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677069)

<a id="sym-677187"></a>

## Metasound::Editor::FEditor::HandleActionMatchesName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 281 · prototype

```
bool Metasound::Editor::FEditor::HandleActionMatchesName(FEdGraphSchemaAction * InAction,const FName & InName) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677060)

<a id="sym-677188"></a>

## Metasound::Editor::FEditor::OnActionDragged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 282 · prototype

```
FReply Metasound::Editor::FEditor::OnActionDragged(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0678.md#sym-677061)

<a id="sym-677189"></a>

## Metasound::Editor::FEditor::OnMemberActionDoubleClicked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 283 · prototype

```
void Metasound::Editor::FEditor::OnMemberActionDoubleClicked(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions)
```

[Разбор связанной реализации](symbols-0678.md#sym-677062)

<a id="sym-677190"></a>

## Metasound::Editor::FEditor::OnCreateGraphActionMenu

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 284 · prototype

```
FActionMenuContent Metasound::Editor::FEditor::OnCreateGraphActionMenu(UEdGraph * InGraph,const FVector2f & InNodePosition,const TArray<UEdGraphPin * > & InDraggedPins,bool bAutoExpand,SGraphEditor::FActionMenuClosed InOnMenuClosed)
```

[Разбор связанной реализации](symbols-0678.md#sym-677067)

<a id="sym-677191"></a>

## Metasound::Editor::FEditor::OnActionSelected

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 285 · prototype

```
void Metasound::Editor::FEditor::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions,ESelectInfo::Type InSelectionType)
```

[Разбор связанной реализации](symbols-0678.md#sym-677068)

<a id="sym-677192"></a>

## Metasound::Editor::FEditor::OnAddButtonClickedOnSection

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 286 · prototype

```
FReply Metasound::Editor::FEditor::OnAddButtonClickedOnSection(int32 InSectionID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677086)

<a id="sym-677193"></a>

## Metasound::Editor::FEditor::OnGetMenuSectionWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 287 · prototype

```
TSharedRef<SWidget> Metasound::Editor::FEditor::OnGetMenuSectionWidget(TSharedRef<SWidget> RowWidget,int32 InSectionID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677084)

<a id="sym-677194"></a>

## Metasound::Editor::FEditor::GetSectionTitle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 288 · prototype

```
FText Metasound::Editor::FEditor::GetSectionTitle(ENodeSection InSection) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677078)

<a id="sym-677195"></a>

## Metasound::Editor::FEditor::OnGetSectionTitle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 289 · prototype

```
FText Metasound::Editor::FEditor::OnGetSectionTitle(int32 InSectionID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677079)

<a id="sym-677196"></a>

## Metasound::Editor::FEditor::OnCreateWidgetForAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 290 · prototype

```
TSharedRef<SWidget> Metasound::Editor::FEditor::OnCreateWidgetForAction(struct FCreateWidgetForActionData * const InCreateData)
```

[Разбор связанной реализации](symbols-0678.md#sym-677070)

<a id="sym-677197"></a>

## Metasound::Editor::FEditor::OnContextMenuOpening

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 291 · prototype

```
TSharedPtr<SWidget> Metasound::Editor::FEditor::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-0678.md#sym-677071)

<a id="sym-677198"></a>

## Metasound::Editor::FEditor::OnSelectedNodesChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 294 · prototype

```
void Metasound::Editor::FEditor::OnSelectedNodesChanged(const TSet<UObject * > & NewSelection)
```

[Разбор связанной реализации](symbols-0678.md#sym-677012)

Комментарий исходника

```
Called when the selection changes in the GraphEditor
```

<a id="sym-677199"></a>

## Metasound::Editor::FEditor::GetGraphAppearance

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 296 · prototype

```
FGraphAppearanceInfo Metasound::Editor::FEditor::GetGraphAppearance() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677011)

<a id="sym-677200"></a>

## Metasound::Editor::FEditor::GetMetaSoundGraphChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 298 · prototype

```
UMetasoundEditorGraph & Metasound::Editor::FEditor::GetMetaSoundGraphChecked()
```

[Разбор связанной реализации](symbols-0677.md#sym-676965)

<a id="sym-677201"></a>

## Metasound::Editor::FEditor::GetMetaSoundGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 299 · prototype

```
UMetasoundEditorGraph * Metasound::Editor::FEditor::GetMetaSoundGraph()
```

[Разбор связанной реализации](symbols-0677.md#sym-676964)

<a id="sym-677202"></a>

## Metasound::Editor::FEditor::GetGraphStatusDescription

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 301 · prototype

```
FText Metasound::Editor::FEditor::GetGraphStatusDescription() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676957)

<a id="sym-677203"></a>

## Metasound::Editor::FEditor::GetPlayIcon

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 302 · prototype

```
const FSlateIcon & Metasound::Editor::FEditor::GetPlayIcon() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676958)

<a id="sym-677204"></a>

## Metasound::Editor::FEditor::GetStopIcon

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 303 · prototype

```
const FSlateIcon & Metasound::Editor::FEditor::GetStopIcon() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676959)

<a id="sym-677205"></a>

## Metasound::Editor::FEditor::OnNodeTitleCommitted

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 312 · prototype

```
void Metasound::Editor::FEditor::OnNodeTitleCommitted(const FText & NewText,ETextCommit::Type CommitInfo,UEdGraphNode * NodeBeingChanged)
```

[Разбор связанной реализации](symbols-0678.md#sym-677013)

Комментарий исходника

```
Called when a node's title is committed for a rename

@param	NewText				New title text
@param	CommitInfo			How text was committed
@param	NodeBeingChanged	The node being changed
```

<a id="sym-677206"></a>

## Metasound::Editor::FEditor::DeleteSelected

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 315 · prototype

```
void Metasound::Editor::FEditor::DeleteSelected()
```

[Разбор связанной реализации](symbols-0678.md#sym-677015)

Комментарий исходника

```
Deletes from the Metasound Menu (i.e. input or output) if in focus, or the currently selected nodes if the graph editor is in focus.
```

<a id="sym-677207"></a>

## Metasound::Editor::FEditor::DeleteInterfaceItem

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 317 · prototype

```
void Metasound::Editor::FEditor::DeleteInterfaceItem(TSharedPtr<FMetasoundGraphMemberSchemaAction> ActionToDelete)
```

[Разбор связанной реализации](symbols-0678.md#sym-677014)

<a id="sym-677208"></a>

## Metasound::Editor::FEditor::DeleteSelectedNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 320 · prototype

```
void Metasound::Editor::FEditor::DeleteSelectedNodes()
```

[Разбор связанной реализации](symbols-0678.md#sym-677016)

Комментарий исходника

```
Delete the currently selected nodes
```

<a id="sym-677209"></a>

## Metasound::Editor::FEditor::DeleteSelectedInterfaceItems

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 323 · prototype

```
void Metasound::Editor::FEditor::DeleteSelectedInterfaceItems()
```

[Разбор связанной реализации](symbols-0678.md#sym-677017)

Комментарий исходника

```
Delete the currently selected interface items
```

<a id="sym-677210"></a>

## Metasound::Editor::FEditor::CutSelectedNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 326 · prototype

```
void Metasound::Editor::FEditor::CutSelectedNodes()
```

[Разбор связанной реализации](symbols-0678.md#sym-677018)

Комментарий исходника

```
Cut the currently selected nodes
```

<a id="sym-677211"></a>

## Metasound::Editor::FEditor::CopySelectedNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 329 · prototype

```
void Metasound::Editor::FEditor::CopySelectedNodes() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677020)

Комментарий исходника

```
Copy the currently selected nodes
```

<a id="sym-677212"></a>

## Metasound::Editor::FEditor::CanDuplicateNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 332 · prototype

```
bool Metasound::Editor::FEditor::CanDuplicateNodes() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677021)

Комментарий исходника

```
Whether or not the currently selected node(s) can be duplicated
```

<a id="sym-677213"></a>

## Metasound::Editor::FEditor::CanDeleteNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 335 · prototype

```
bool Metasound::Editor::FEditor::CanDeleteNodes() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677022)

Комментарий исходника

```
Whether the currently selected node(s) can be deleted
```

<a id="sym-677214"></a>

## Metasound::Editor::FEditor::CanDeleteInterfaceItems

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 338 · prototype

```
bool Metasound::Editor::FEditor::CanDeleteInterfaceItems() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677023)

Комментарий исходника

```
Whether the currently selected interface item(s) can be deleted
```

<a id="sym-677215"></a>

## Metasound::Editor::FEditor::CanRenameSelectedNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 341 · prototype

```
bool Metasound::Editor::FEditor::CanRenameSelectedNodes() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677027)

Комментарий исходника

```
Whether at least one of the currently selected node(s) can be renamed.
```

<a id="sym-677216"></a>

## Metasound::Editor::FEditor::RenameSelectedNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 344 · prototype

```
void Metasound::Editor::FEditor::RenameSelectedNode()
```

[Разбор связанной реализации](symbols-0678.md#sym-677034)

Комментарий исходника

```
Rename selected node (currently applies to comments and member nodes).
```

<a id="sym-677217"></a>

## Metasound::Editor::FEditor::CanRenameSelectedInterfaceItems

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 347 · prototype

```
bool Metasound::Editor::FEditor::CanRenameSelectedInterfaceItems() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677028)

Комментарий исходника

```
Whether at least one of the currently selected interface item(s) can be renamed.
```

<a id="sym-677218"></a>

## Metasound::Editor::FEditor::RenameSelectedInterfaceItem

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 350 · prototype

```
void Metasound::Editor::FEditor::RenameSelectedInterfaceItem()
```

[Разбор связанной реализации](symbols-0678.md#sym-677035)

Комментарий исходника

```
Rename selected interface item.
```

<a id="sym-677219"></a>

## Metasound::Editor::FEditor::CanDuplicateSelectedMemberItems

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 353 · prototype

```
bool Metasound::Editor::FEditor::CanDuplicateSelectedMemberItems() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677036)

Комментарий исходника

```
Whether the currently selected Member item(s) can be duplicated.
```

<a id="sym-677220"></a>

## Metasound::Editor::FEditor::DuplicateSelectedMemberItems

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 356 · prototype

```
void Metasound::Editor::FEditor::DuplicateSelectedMemberItems()
```

[Разбор связанной реализации](symbols-0678.md#sym-677037)

Комментарий исходника

```
Duplicate selected Member items.
```

<a id="sym-677221"></a>

## Metasound::Editor::FEditor::CanCopySelectedMemberItems

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 359 · prototype

```
bool Metasound::Editor::FEditor::CanCopySelectedMemberItems() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677038)

Комментарий исходника

```
Whether the currently selected Member item(s) can be copied.
```

<a id="sym-677222"></a>

## Metasound::Editor::FEditor::CopySelectedMemberItems

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 362 · prototype

```
void Metasound::Editor::FEditor::CopySelectedMemberItems()
```

[Разбор связанной реализации](symbols-0678.md#sym-677039)

Комментарий исходника

```
Copy selected Member items.
```

<a id="sym-677223"></a>

## Metasound::Editor::FEditor::CanCutSelectedMemberItems

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 365 · prototype

```
bool Metasound::Editor::FEditor::CanCutSelectedMemberItems() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677040)

Комментарий исходника

```
Whether the currently selected Member item(s) can be cut.
```

<a id="sym-677224"></a>

## Metasound::Editor::FEditor::CutSelectedMemberItems

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 368 · prototype

```
void Metasound::Editor::FEditor::CutSelectedMemberItems()
```

[Разбор связанной реализации](symbols-0678.md#sym-677041)

Комментарий исходника

```
Cut selected Member items.
```

<a id="sym-677225"></a>

## Metasound::Editor::FEditor::CanPasteSelectedMemberItems

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 371 · prototype

```
bool Metasound::Editor::FEditor::CanPasteSelectedMemberItems() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677043)

Комментарий исходника

```
Whether the currently selected Member item(s) can be pasted.
```

<a id="sym-677226"></a>

## Metasound::Editor::FEditor::CopySelectionAsConfiguratorCodeToClipboard

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 374 · prototype

```
void Metasound::Editor::FEditor::CopySelectionAsConfiguratorCodeToClipboard() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677042)

Комментарий исходника

```
Copies the selected nodes, shared connections, and required interfaces to the clipboard as configurator c++
```

<a id="sym-677227"></a>

## Metasound::Editor::FEditor::PasteSelectedMemberItems

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 377 · prototype

```
void Metasound::Editor::FEditor::PasteSelectedMemberItems()
```

[Разбор связанной реализации](symbols-0678.md#sym-677044)

Комментарий исходника

```
Paste selected Member items.
```

<a id="sym-677228"></a>

## Metasound::Editor::FEditor::CanJumpToNodesForSelectedInterfaceItem

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 380 · prototype

```
bool Metasound::Editor::FEditor::CanJumpToNodesForSelectedInterfaceItem() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677063)

Комментарий исходника

```
Whether there are nodes to jump to for the currently selected interface item.
```

<a id="sym-677229"></a>

## Metasound::Editor::FEditor::JumpToNodesForSelectedInterfaceItem

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 383 · prototype

```
void Metasound::Editor::FEditor::JumpToNodesForSelectedInterfaceItem()
```

[Разбор связанной реализации](symbols-0678.md#sym-677064)

Комментарий исходника

```
Jumps to the nodes corresponding to the first valid currently selected interface item.
```

<a id="sym-677230"></a>

## Metasound::Editor::FEditor::DeleteAllUnusedInSection

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 386 · prototype

```
void Metasound::Editor::FEditor::DeleteAllUnusedInSection()
```

[Разбор связанной реализации](symbols-0678.md#sym-677065)

Комментарий исходника

```
Delete all unused members from the selected section
```

<a id="sym-677231"></a>

## Metasound::Editor::FEditor::CanDeleteUnusedMembers

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 389 · prototype

```
bool Metasound::Editor::FEditor::CanDeleteUnusedMembers() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677066)

Комментарий исходника

```
Whether the selection is not to a valid member
```

<a id="sym-677232"></a>

## Metasound::Editor::FEditor::UndoGraphAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 392 · prototype

```
void Metasound::Editor::FEditor::UndoGraphAction()
```

[Разбор связанной реализации](symbols-0678.md#sym-677054)

Комментарий исходника

```
Called to undo the last action
```

<a id="sym-677233"></a>

## Metasound::Editor::FEditor::RedoGraphAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 395 · prototype

```
void Metasound::Editor::FEditor::RedoGraphAction()
```

[Разбор связанной реализации](symbols-0678.md#sym-677055)

Комментарий исходника

```
Called to redo the last undone action
```

<a id="sym-677234"></a>

## Metasound::Editor::FEditor::RefreshEditorContext

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 397 · prototype

```
void Metasound::Editor::FEditor::RefreshEditorContext(UObject & MetaSound)
```

[Разбор связанной реализации](symbols-0678.md#sym-677075)

<a id="sym-677235"></a>

## Metasound::Editor::FEditor::ShowFindInMetaSound

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 400 · prototype

```
void Metasound::Editor::FEditor::ShowFindInMetaSound()
```

[Разбор связанной реализации](symbols-0678.md#sym-677088)

Комментарий исходника

```
Show and focus the Find in MetaSound tab.
```

<a id="sym-677236"></a>

## Metasound::Editor::FEditor::FindSelectedNodeInGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 403 · prototype

```
void Metasound::Editor::FEditor::FindSelectedNodeInGraph()
```

[Разбор связанной реализации](symbols-0678.md#sym-677089)

Комментарий исходника

```
Find selected node from Graph
```

<a id="sym-677237"></a>

## Metasound::Editor::FEditor::HideUnconnectedPins

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 406 · prototype

```
void Metasound::Editor::FEditor::HideUnconnectedPins()
```

[Разбор связанной реализации](symbols-0678.md#sym-677051)

Комментарий исходника

```
Hide pins without connection
```

<a id="sym-677238"></a>

## Metasound::Editor::FEditor::ShowUnconnectedPins

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 409 · prototype

```
void Metasound::Editor::FEditor::ShowUnconnectedPins()
```

[Разбор связанной реализации](symbols-0678.md#sym-677052)

Комментарий исходника

```
Show pins without connection
```

<a id="sym-677239"></a>

## Metasound::Editor::FEditor::CanPromoteToInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 412 · prototype

```
bool Metasound::Editor::FEditor::CanPromoteToInput()
```

[Разбор связанной реализации](symbols-0678.md#sym-677106)

Комментарий исходника

```
Checks if pin can be promoted
```

<a id="sym-677240"></a>

## Metasound::Editor::FEditor::PromoteToInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 415 · prototype

```
void Metasound::Editor::FEditor::PromoteToInput()
```

[Разбор связанной реализации](symbols-0678.md#sym-677107)

Комментарий исходника

```
Promotes pin to graph input
```

<a id="sym-677241"></a>

## Metasound::Editor::FEditor::CanPromoteToOutput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 418 · prototype

```
bool Metasound::Editor::FEditor::CanPromoteToOutput()
```

[Разбор связанной реализации](symbols-0678.md#sym-677108)

Комментарий исходника

```
Checks if pin can be promoted
```

<a id="sym-677242"></a>

## Metasound::Editor::FEditor::PromoteToOutput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 421 · prototype

```
void Metasound::Editor::FEditor::PromoteToOutput()
```

[Разбор связанной реализации](symbols-0678.md#sym-677109)

Комментарий исходника

```
Promotes pin to graph output
```

<a id="sym-677243"></a>

## Metasound::Editor::FEditor::CanPromoteToVariable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 424 · prototype

```
bool Metasound::Editor::FEditor::CanPromoteToVariable()
```

[Разбор связанной реализации](symbols-0678.md#sym-677110)

Комментарий исходника

```
Checks if pin can be promoted
```

<a id="sym-677244"></a>

## Metasound::Editor::FEditor::PromoteToVariable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 427 · prototype

```
void Metasound::Editor::FEditor::PromoteToVariable()
```

[Разбор связанной реализации](symbols-0678.md#sym-677111)

Комментарий исходника

```
Promotes pin to graph variable
```

<a id="sym-677245"></a>

## Metasound::Editor::FEditor::CanPromoteToDeferredVariable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 430 · prototype

```
bool Metasound::Editor::FEditor::CanPromoteToDeferredVariable()
```

[Разбор связанной реализации](symbols-0678.md#sym-677112)

Комментарий исходника

```
Checks if pin can be promoted
```

<a id="sym-677246"></a>

## Metasound::Editor::FEditor::PromoteToDeferredVariable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 433 · prototype

```
void Metasound::Editor::FEditor::PromoteToDeferredVariable()
```

[Разбор связанной реализации](symbols-0678.md#sym-677113)

Комментарий исходника

```
Promotes pin to graph deferred variable
```

<a id="sym-677247"></a>

## Metasound::Editor::FEditor::CanPromoteAllToInputs

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 436 · prototype

```
bool Metasound::Editor::FEditor::CanPromoteAllToInputs()
```

[Разбор связанной реализации](symbols-0678.md#sym-677115)

Комментарий исходника

```
Checks if node's inputs can be promoted
```

<a id="sym-677248"></a>

## Metasound::Editor::FEditor::PromoteAllToInputs

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 439 · prototype

```
void Metasound::Editor::FEditor::PromoteAllToInputs()
```

[Разбор связанной реализации](symbols-0678.md#sym-677116)

Комментарий исходника

```
Promotes node's inputs to unique graph inputs
```

<a id="sym-677249"></a>

## Metasound::Editor::FEditor::CanPromoteAllToCommonInputs

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 442 · prototype

```
bool Metasound::Editor::FEditor::CanPromoteAllToCommonInputs()
```

[Разбор связанной реализации](symbols-0678.md#sym-677117)

Комментарий исходника

```
Checks if node's inputs can be promoted
```

<a id="sym-677250"></a>

## Metasound::Editor::FEditor::PromoteAllToCommonInputs

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 445 · prototype

```
void Metasound::Editor::FEditor::PromoteAllToCommonInputs()
```

[Разбор связанной реализации](symbols-0678.md#sym-677118)

Комментарий исходника

```
Promotes node's inputs to shared graph inputs
```

<a id="sym-677251"></a>

## Metasound::Editor::FEditor::PromotableSelectedNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 448 · prototype

```
int32 Metasound::Editor::FEditor::PromotableSelectedNodes()
```

[Разбор связанной реализации](symbols-0678.md#sym-677114)

<a id="sym-677252"></a>

## Metasound::Editor::FEditor::RebuildUserWidgets

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 451 · prototype

```
void Metasound::Editor::FEditor::RebuildUserWidgets(UWorld & World,UAudioWidgetSubsystem & WidgetSubsystem,TSubclassOf<UInterface> InterfaceClass,TFunction<bool (UUserWidget *)> Filter,TFunction<FMetaSoundTemplateWidgetTabInfo (UUserWidget *)> OnTabConstruct,FGuid TargetBlueprintId=FGuid ())
```

[Разбор связанной реализации](symbols-0678.md#sym-677100)

Комментарий исходника

```
If target BP Id set, only rebuilds the widget associated with that BP.
```

<a id="sym-677253"></a>

## Metasound::Editor::FEditor::RefreshExecVisibility

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 459 · prototype

```
void Metasound::Editor::FEditor::RefreshExecVisibility(const FGuid & InPageID) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677102)

<a id="sym-677254"></a>

## Metasound::Editor::FEditor::RefreshPagesView

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 462 · prototype

```
void Metasound::Editor::FEditor::RefreshPagesView()
```

[Разбор связанной реализации](symbols-0678.md#sym-677047)

Комментарий исходника

```
Forces refresh of pages view.
```

<a id="sym-677255"></a>

## Metasound::Editor::FEditor::RefreshInterfaceView

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 465 · prototype

```
void Metasound::Editor::FEditor::RefreshInterfaceView()
```

[Разбор связанной реализации](symbols-0678.md#sym-677048)

Комментарий исходника

```
Forces refresh of interfaces view.
```

<a id="sym-677256"></a>

## Metasound::Editor::FEditor::RemoveInvalidSelection

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 467 · prototype

```
void Metasound::Editor::FEditor::RemoveInvalidSelection()
```

[Разбор связанной реализации](symbols-0678.md#sym-677072)

<a id="sym-677257"></a>

## Metasound::Editor::FEditor::UpdateEnabledTabs

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 469 · prototype

```
void Metasound::Editor::FEditor::UpdateEnabledTabs()
```

[Разбор связанной реализации](symbols-0678.md#sym-677091)

<a id="sym-677258"></a>

## Metasound::Editor::FEditor::SetPreviewID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 471 · prototype

```
void Metasound::Editor::FEditor::SetPreviewID(uint32 InPreviewID)
```

[Разбор связанной реализации](symbols-0677.md#sym-676963)

<a id="sym-677259"></a>

## Metasound::Editor::FEditor::ExportNodesToText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 473 · prototype

```
void Metasound::Editor::FEditor::ExportNodesToText(FString & OutText) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677019)

<a id="sym-677260"></a>

## Metasound::Editor::FEditor::SyncAuditionState

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 475 · prototype

```
void Metasound::Editor::FEditor::SyncAuditionState(bool bSetAuditionFocus=true)
```

[Разбор связанной реализации](symbols-0677.md#sym-676970)

<a id="sym-677261"></a>

## Metasound::Editor::FEditor::NotifyPostChange

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 478 · prototype

```
void Metasound::Editor::FEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0677.md#sym-676911)

Комментарий исходника

```
FNotifyHook interface
```

<a id="sym-677262"></a>

## Metasound::Editor::FEditor::CreateInternalWidgets

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 481 · prototype

```
void Metasound::Editor::FEditor::CreateInternalWidgets(UObject & MetaSound)
```

[Разбор связанной реализации](symbols-0677.md#sym-676912)

Комментарий исходника

```
Creates all internal widgets for the tabs to point at
```

<a id="sym-677263"></a>

## Metasound::Editor::FEditor::RebuildDocTemplateUserWidgets

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 483 · prototype

```
void Metasound::Editor::FEditor::RebuildDocTemplateUserWidgets(const FGuid & TargetBlueprintId=FGuid ())
```

[Разбор связанной реализации](symbols-0677.md#sym-676919)

<a id="sym-677264"></a>

## Metasound::Editor::FEditor::ChangeDocTemplateWidgetWorld

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 487 · prototype

```
void Metasound::Editor::FEditor::ChangeDocTemplateWidgetWorld(UWorld * World,EMapChangeType MapChangeType)
```

[Разбор связанной реализации](symbols-0677.md#sym-676924)

Комментарий исходника

```
For teardown and regeneration of user document template widget on world change
Based on UEditorUtilityWidgetBlueprint::ChangeTabWorld
```

<a id="sym-677265"></a>

## Metasound::Editor::FEditor::OnDocTemplateWidgetBlueprintCompiled

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 490 · prototype

```
void Metasound::Editor::FEditor::OnDocTemplateWidgetBlueprintCompiled(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0677.md#sym-676923)

Комментарий исходника

```
Reload document template widget tab on associated widget blueprint recompile
```

<a id="sym-677266"></a>

## Metasound::Editor::FEditor::ExtendToolbarInternal

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 493 · prototype

```
void Metasound::Editor::FEditor::ExtendToolbarInternal()
```

[Разбор связанной реализации](symbols-0677.md#sym-676945)

Комментарий исходника

```
Builds the toolbar widget for the Metasound editor
```

<a id="sym-677267"></a>

## Metasound::Editor::FEditor::BindGraphCommands

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 496 · prototype

```
void Metasound::Editor::FEditor::BindGraphCommands()
```

[Разбор связанной реализации](symbols-0677.md#sym-676953)

Комментарий исходника

```
Binds new graph commands to delegates
```

<a id="sym-677268"></a>

## Metasound::Editor::FEditor::GetImportStatusImage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 498 · prototype

```
FSlateIcon Metasound::Editor::FEditor::GetImportStatusImage() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676951)

<a id="sym-677269"></a>

## Metasound::Editor::FEditor::GetExportStatusImage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 500 · prototype

```
FSlateIcon Metasound::Editor::FEditor::GetExportStatusImage() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676952)

<a id="sym-677270"></a>

## Metasound::Editor::FEditor::Import

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 503 · prototype

```
void Metasound::Editor::FEditor::Import()
```

[Разбор связанной реализации](symbols-0677.md#sym-676954)

Комментарий исходника

```
TODO: Move import/export out of editor and into import/export asset actions
```

<a id="sym-677271"></a>

## Metasound::Editor::FEditor::Export

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 504 · prototype

```
void Metasound::Editor::FEditor::Export()
```

[Разбор связанной реализации](symbols-0677.md#sym-676956)

<a id="sym-677272"></a>

## Metasound::Editor::FEditor::ExecuteNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 507 · prototype

```
void Metasound::Editor::FEditor::ExecuteNode()
```

[Разбор связанной реализации](symbols-0677.md#sym-676966)

Комментарий исходника

```
Toolbar command methods
```

<a id="sym-677273"></a>

## Metasound::Editor::FEditor::CanExecuteNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 510 · prototype

```
bool Metasound::Editor::FEditor::CanExecuteNode() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676967)

Комментарий исходника

```
Whether we can play the current selection of nodes
```

<a id="sym-677274"></a>

## Metasound::Editor::FEditor::TogglePlayback

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 513 · prototype

```
void Metasound::Editor::FEditor::TogglePlayback()
```

[Разбор связанной реализации](symbols-0677.md#sym-676971)

Комментарий исходника

```
Either play the Metasound or stop currently playing sound
```

<a id="sym-677275"></a>

## Metasound::Editor::FEditor::CanToggleShowHideGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 516 · prototype

```
bool Metasound::Editor::FEditor::CanToggleShowHideGraph() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676972)

Комментарий исходника

```
Whether or not to show the toggle for showing/hiding a graph (i.e. is or is not a MetaSound with a template set)
```

<a id="sym-677276"></a>

## Metasound::Editor::FEditor::ToggleShowHideGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 519 · prototype

```
void Metasound::Editor::FEditor::ToggleShowHideGraph()
```

[Разбор связанной реализации](symbols-0677.md#sym-676973)

Комментарий исходника

```
Toggles showing the graph for the given configured MetaSound
```

<a id="sym-677277"></a>

## Metasound::Editor::FEditor::ExecuteNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 522 · prototype

```
void Metasound::Editor::FEditor::ExecuteNode(UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-0677.md#sym-676974)

Комментарий исходника

```
Executes specified node (If supported)
```

<a id="sym-677278"></a>

## Metasound::Editor::FEditor::SyncInBrowser

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 525 · prototype

```
void Metasound::Editor::FEditor::SyncInBrowser()
```

[Разбор связанной реализации](symbols-0677.md#sym-676981)

Комментарий исходника

```
Sync the content browser to the current selection of nodes
```

<a id="sym-677279"></a>

## Metasound::Editor::FEditor::ShowConvertFromConfigDialog

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 528 · prototype

```
void Metasound::Editor::FEditor::ShowConvertFromConfigDialog()
```

[Разбор связанной реализации](symbols-0677.md#sym-676976)

Комментарий исходника

```
Shows dialog confirming converting from configured document to make parent MetaSound openly modifiable.
```

<a id="sym-677280"></a>

## Metasound::Editor::FEditor::ShowPageGraphDetails

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 531 · prototype

```
bool Metasound::Editor::FEditor::ShowPageGraphDetails() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676894)

Комментарий исходника

```
Whether or not page details should be visible/enabled.
```

<a id="sym-677281"></a>

## Metasound::Editor::FEditor::CreateAuditionMenuOptions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 534 · prototype

```
TSharedRef<SWidget> Metasound::Editor::FEditor::CreateAuditionMenuOptions()
```

[Разбор связанной реализации](symbols-0677.md#sym-676925)

Комментарий исходника

```
Creates audition menu options
```

<a id="sym-677282"></a>

## Metasound::Editor::FEditor::CreateTemplateMenuOptions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 537 · prototype

```
TSharedRef<SWidget> Metasound::Editor::FEditor::CreateTemplateMenuOptions()
```

[Разбор связанной реализации](symbols-0677.md#sym-676927)

Комментарий исходника

```
Creates template menu options
```

<a id="sym-677283"></a>

## Metasound::Editor::FEditor::CreateAuditionPageSubMenuOptions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 540 · prototype

```
void Metasound::Editor::FEditor::CreateAuditionPageSubMenuOptions(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0677.md#sym-676928)

Комментарий исходника

```
Creates page menu options
```

<a id="sym-677284"></a>

## Metasound::Editor::FEditor::CreateTemplateSubMenuOptions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 543 · prototype

```
void Metasound::Editor::FEditor::CreateTemplateSubMenuOptions(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0677.md#sym-676939)

Комментарий исходника

```
Creates template menu options
```

<a id="sym-677285"></a>

## Metasound::Editor::FEditor::EditSourceSettings

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 546 · prototype

```
void Metasound::Editor::FEditor::EditSourceSettings()
```

[Разбор связанной реализации](symbols-0677.md#sym-676979)

Комментарий исходника

```
Show the Metasound object's Source settings in the Details panel
```

<a id="sym-677286"></a>

## Metasound::Editor::FEditor::EditMetasoundSettings

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 549 · prototype

```
void Metasound::Editor::FEditor::EditMetasoundSettings()
```

[Разбор связанной реализации](symbols-0677.md#sym-676980)

Комментарий исходника

```
Show the Metasound object's settings in the Details panel
```

<a id="sym-677287"></a>

## Metasound::Editor::FEditor::AddInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 554 · prototype

```
void Metasound::Editor::FEditor::AddInput()
```

[Разбор связанной реализации](symbols-0677.md#sym-676982)

Комментарий исходника

```
Add an input to the currently selected node
```

<a id="sym-677288"></a>

## Metasound::Editor::FEditor::CanAddInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 557 · prototype

```
bool Metasound::Editor::FEditor::CanAddInput() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676983)

Комментарий исходника

```
Whether we can add an input to the currently selected node
```

<a id="sym-677289"></a>

## Metasound::Editor::FEditor::OnCreateComment

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 560 · prototype

```
void Metasound::Editor::FEditor::OnCreateComment()
```

[Разбор связанной реализации](symbols-0677.md#sym-676984)

Комментарий исходника

```
Create comment node on graph
```

<a id="sym-677290"></a>

## Metasound::Editor::FEditor::CreateGraphEditorWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 563 · prototype

```
void Metasound::Editor::FEditor::CreateGraphEditorWidget(UObject & MetaSound)
```

[Разбор связанной реализации](symbols-0677.md#sym-676985)

Комментарий исходника

```
Create new graph editor widget
```

<a id="sym-677291"></a>

## Metasound::Editor::FEditor::EditObjectSettings

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 565 · prototype

```
void Metasound::Editor::FEditor::EditObjectSettings()
```

[Разбор связанной реализации](symbols-0677.md#sym-676975)

<a id="sym-677292"></a>

## Metasound::Editor::FEditor::NotifyAssetLoadingComplete

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 567 · prototype

```
void Metasound::Editor::FEditor::NotifyAssetLoadingComplete()
```

[Разбор связанной реализации](symbols-0677.md#sym-676906)

<a id="sym-677293"></a>

## Metasound::Editor::FEditor::NotifyAssetLoadingInProgress

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 568 · prototype

```
void Metasound::Editor::FEditor::NotifyAssetLoadingInProgress(int32 NumProcessing)
```

[Разбор связанной реализации](symbols-0677.md#sym-676904)

<a id="sym-677294"></a>

## Metasound::Editor::FEditor::NotifyDocumentVersioned

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 569 · prototype

```
void Metasound::Editor::FEditor::NotifyDocumentVersioned()
```

[Разбор связанной реализации](symbols-0677.md#sym-676907)

<a id="sym-677295"></a>

## Metasound::Editor::FEditor::NotifyNodePasteFailure_MultipleVariableSetters

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 570 · prototype

```
void Metasound::Editor::FEditor::NotifyNodePasteFailure_MultipleVariableSetters()
```

[Разбор связанной реализации](symbols-0677.md#sym-676908)

<a id="sym-677296"></a>

## Metasound::Editor::FEditor::NotifyNodePasteFailure_ReferenceLoop

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 571 · prototype

```
void Metasound::Editor::FEditor::NotifyNodePasteFailure_ReferenceLoop()
```

[Разбор связанной реализации](symbols-0677.md#sym-676910)

<a id="sym-677297"></a>

## Metasound::Editor::FEditor::NotifyNodePasteFailure_MultipleOutputs

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 572 · prototype

```
void Metasound::Editor::FEditor::NotifyNodePasteFailure_MultipleOutputs()
```

[Разбор связанной реализации](symbols-0677.md#sym-676909)

<a id="sym-677298"></a>

## Metasound::Editor::FEditor::RebuildConnectionManager

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 574 · prototype

```
TUniquePtr<FGraphConnectionManager> Metasound::Editor::FEditor::RebuildConnectionManager(UAudioComponent * PreviewComponent=nullptr) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677094)

<a id="sym-677299"></a>

## Metasound::Editor::FEditor::UpdatePageInfo

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 577 · prototype

```
void Metasound::Editor::FEditor::UpdatePageInfo(bool bIsPlaying)
```

[Разбор связанной реализации](symbols-0678.md#sym-677095)

Комментарий исходника

```
Updates the page info widget.
```

<a id="sym-677300"></a>

## Metasound::Editor::FEditor::UpdateRenderInfo

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 580 · prototype

```
void Metasound::Editor::FEditor::UpdateRenderInfo(bool bIsPlaying,float InDeltaTime=0.0f)
```

[Разбор связанной реализации](symbols-0678.md#sym-677096)

Комментарий исходника

```
Updates the render info widget.
```

<a id="sym-677301"></a>

## Metasound::Editor::FEditor::FUserWidgetData::SetAuditionState

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 624 · prototype

```
void Metasound::Editor::FEditor::FUserWidgetData::SetAuditionState(UAudioComponent * AudioComponent,bool bIsAuditioning) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676960)

<a id="sym-677302"></a>

## Metasound::Editor::FEditor::FTemplateWidgetSummoner::FTemplateWidgetSummoner

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 637 · prototype

```
Metasound::Editor::FEditor::FTemplateWidgetSummoner::FTemplateWidgetSummoner(FName FactoryName,FBlueprintId InBlueprintId,TSharedPtr<class FAssetEditorToolkit> InHostingApp)
```

Реализация для этой записи пока не установлена.

<a id="sym-677303"></a>

## Metasound::Editor::FEditor::FTemplateWidgetSummoner::CreateTabBody

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 639 · prototype

```
TSharedRef<SWidget> Metasound::Editor::FEditor::FTemplateWidgetSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676872)

<a id="sym-677304"></a>

## Metasound::Editor::FEditor::FTemplateWidgetSummoner::SpawnTab

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 640 · prototype

```
TSharedRef<SDockTab> Metasound::Editor::FEditor::FTemplateWidgetSummoner::SpawnTab(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676873)

<a id="sym-677305"></a>

## Metasound::Editor::FEditor::FTemplateWidgetSummoner::GetTabToolTipText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 641 · prototype

```
FText Metasound::Editor::FEditor::FTemplateWidgetSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0677.md#sym-676876)

<a id="sym-677306"></a>

## Metasound::Editor::FEditor::FTemplateWidgetSummoner::GetParentEditor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 644 · prototype

```
TSharedPtr<FEditor> Metasound::Editor::FEditor::FTemplateWidgetSummoner::GetParentEditor() const
```

[Разбор связанной реализации](symbols-0677.md#sym-676874)

<a id="sym-677307"></a>

## Metasound::Editor::FEditor::FTemplateWidgetSummoner::GetWidgetData

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 645 · prototype

```
const FUserWidgetData * Metasound::Editor::FEditor::FTemplateWidgetSummoner::GetWidgetData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-677308"></a>

## Metasound::Editor::FEditor::FDocumentListener::FDocumentListener

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 684 · prototype

```
Metasound::Editor::FEditor::FDocumentListener::FDocumentListener()
```

Явное объявление · строки 684–684

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-677309"></a>

## Metasound::Editor::FEditor::FDocumentListener::FDocumentListener

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 685 · function

```
Metasound::Editor::FEditor::FDocumentListener::FDocumentListener(TSharedRef<FEditor> InParent)
```

AST · строки 685–688

```
686 Инициализирует — : Parent(InParent)
687 Пустое тело функции.
```

<a id="sym-677310"></a>

## Metasound::Editor::FEditor::FDocumentListener::~FDocumentListener

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 690 · prototype

```
Metasound::Editor::FEditor::FDocumentListener::~FDocumentListener()
```

Явное объявление · строки 690–690

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-677311"></a>

## Metasound::Editor::FEditor::FDocumentListener::OnBuilderReloaded

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 693 · prototype

```
void Metasound::Editor::FEditor::FDocumentListener::OnBuilderReloaded(Frontend::FDocumentModifyDelegates & OutDelegates)
```

[Разбор связанной реализации](symbols-0678.md#sym-677097)

<a id="sym-677312"></a>

## Metasound::Editor::FEditor::FDocumentListener::OnDocumentTemplateChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 694 · prototype

```
void Metasound::Editor::FEditor::FDocumentListener::OnDocumentTemplateChanged(const Frontend::FDocumentTemplateChangedArgs & Args)
```

[Разбор связанной реализации](symbols-0678.md#sym-677098)

<a id="sym-677313"></a>

## Metasound::Editor::FEditor::FDocumentListener::OnPageSet

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 695 · prototype

```
void Metasound::Editor::FEditor::FDocumentListener::OnPageSet(const Frontend::FDocumentMutatePageArgs & Args)
```

[Разбор связанной реализации](symbols-0678.md#sym-677099)

<a id="sym-677314"></a>

## Metasound::Editor::FEditor::FDocumentListener::OnInputDefaultChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 696 · prototype

```
void Metasound::Editor::FEditor::FDocumentListener::OnInputDefaultChanged(const Frontend::FDocumentArrayPagedInputArgs & Args)
```

[Разбор связанной реализации](symbols-0678.md#sym-677104)

<a id="sym-677315"></a>

## Metasound::Editor::FEditor::FDocumentListener::OnMemberMetadataSet

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditor.h, строка 697 · prototype

```
void Metasound::Editor::FEditor::FDocumentListener::OnMemberMetadataSet(FGuid MemberID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677105)

<a id="sym-677316"></a>

## UMetaSoundEditorBuilderListener::Init

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorBuilderListener.cpp, строка 9 · function

```
void UMetaSoundEditorBuilderListener::Init(const TWeakObjectPtr<UMetaSoundBuilderBase> InBuilder)
```

AST · строки 9–17

```
11 Если (InBuilder.IsValid())
13   Записывает в Builder значение InBuilder
14   Записывает в BuilderListener значение MakeShared<FEditorBuilderListener>(this)
15   Вызывает Builder->AddTransactionListener(BuilderListener->AsShared())
```

<a id="sym-677317"></a>

## UMetaSoundEditorBuilderListener::OnDocumentDisplayNameChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorBuilderListener.cpp, строка 19 · function

```
void UMetaSoundEditorBuilderListener::OnDocumentDisplayNameChanged()
```

AST · строки 19–29

```
21 Если (Builder.IsValid())
23   Объявляет — const FMetaSoundFrontendDocumentBuilder& ConstBuilder = Builder->GetConstBuilder();
24   Объявляет — const FMetasoundFrontendGraphClass& GraphClass = ConstBuilder.GetConstDocumentChecked().RootGraph;
25   Объявляет — const FText& DisplayName = GraphClass.Metadata.GetDisplayName();
27   Вызывает OnDocumentDisplayNameChangedDelegate.Broadcast(DisplayName)
```

<a id="sym-677318"></a>

## UMetaSoundEditorBuilderListener::OnDocumentDescriptionChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorBuilderListener.cpp, строка 31 · function

```
void UMetaSoundEditorBuilderListener::OnDocumentDescriptionChanged()
```

AST · строки 31–41

```
33 Если (Builder.IsValid())
35   Объявляет — const FMetaSoundFrontendDocumentBuilder& ConstBuilder = Builder->GetConstBuilder();
36   Объявляет — const FMetasoundFrontendGraphClass& GraphClass = ConstBuilder.GetConstDocumentChecked().RootGraph;
37   Объявляет — const FText& Description = GraphClass.Metadata.GetDescription();
39   Вызывает OnDocumentDescriptionChangedDelegate.Broadcast(Description)
```

<a id="sym-677319"></a>

## UMetaSoundEditorBuilderListener::OnDocumentAuthorChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorBuilderListener.cpp, строка 43 · function

```
void UMetaSoundEditorBuilderListener::OnDocumentAuthorChanged()
```

AST · строки 43–53

```
45 Если (Builder.IsValid())
47   Объявляет — const FMetaSoundFrontendDocumentBuilder& ConstBuilder = Builder->GetConstBuilder();
48   Объявляет — const FMetasoundFrontendGraphClass& GraphClass = ConstBuilder.GetConstDocumentChecked().RootGraph;
49   Объявляет — const FString& Author = GraphClass.Metadata.GetAuthor();
51   Вызывает OnDocumentAuthorChangedDelegate.Broadcast(Author)
```

<a id="sym-677320"></a>

## UMetaSoundEditorBuilderListener::OnDocumentKeywordsChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorBuilderListener.cpp, строка 55 · function

```
void UMetaSoundEditorBuilderListener::OnDocumentKeywordsChanged()
```

AST · строки 55–65

```
57 Если (Builder.IsValid())
59   Объявляет — const FMetaSoundFrontendDocumentBuilder& ConstBuilder = Builder->GetConstBuilder();
60   Объявляет — const FMetasoundFrontendGraphClass& GraphClass = ConstBuilder.GetConstDocumentChecked().RootGraph;
61   Объявляет — const TArray<FText>& Keywords = GraphClass.Metadata.GetKeywords();
63   Вызывает OnDocumentKeywordsChangedDelegate.Broadcast(Keywords)
```

<a id="sym-677321"></a>

## UMetaSoundEditorBuilderListener::OnDocumentCategoryHierarchyChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorBuilderListener.cpp, строка 67 · function

```
void UMetaSoundEditorBuilderListener::OnDocumentCategoryHierarchyChanged()
```

AST · строки 67–77

```
69 Если (Builder.IsValid())
71   Объявляет — const FMetaSoundFrontendDocumentBuilder& ConstBuilder = Builder->GetConstBuilder();
72   Объявляет — const FMetasoundFrontendGraphClass& GraphClass = ConstBuilder.GetConstDocumentChecked().RootGraph;
73   Объявляет — const TArray<FText>& CategoryHierarchy = GraphClass.Metadata.GetCategoryHierarchy();
75   Вызывает OnDocumentCategoryHierarchyChangedDelegate.Broadcast(CategoryHierarchy)
```

<a id="sym-677322"></a>

## UMetaSoundEditorBuilderListener::OnDocumentIsDeprecatedChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorBuilderListener.cpp, строка 79 · function

```
void UMetaSoundEditorBuilderListener::OnDocumentIsDeprecatedChanged()
```

AST · строки 79–89

```
81 Если (Builder.IsValid())
83   Объявляет — const FMetaSoundFrontendDocumentBuilder& ConstBuilder = Builder->GetConstBuilder();
84   Объявляет — const FMetasoundFrontendGraphClass& GraphClass = ConstBuilder.GetConstDocumentChecked().RootGraph;
85   Объявляет — const bool bIsDeprecated = EnumHasAnyFlags(GraphClass.Metadata.GetAccessFlags(), EMetasoundFrontendClassAccessFlags::Deprecated);
87   Вызывает OnDocumentIsDeprecatedChangedDelegate.Broadcast(bIsDeprecated)
```

<a id="sym-677323"></a>

## UMetaSoundEditorBuilderListener::OnPageAdded

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorBuilderListener.cpp, строка 91 · function

```
void UMetaSoundEditorBuilderListener::OnPageAdded(const Metasound::Frontend::FDocumentMutatePageArgs & PageArgs)
```

AST · строки 91–98

```
93 Если (Builder.IsValid())
95   Объявляет — const FName PageName = UMetaSoundSettings::GetPageName(PageArgs.PageID);
96   Вызывает OnPageAddedDelegate.Broadcast(PageName)
```

<a id="sym-677324"></a>

## UMetaSoundEditorBuilderListener::OnRemovingPage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorBuilderListener.cpp, строка 100 · function

```
void UMetaSoundEditorBuilderListener::OnRemovingPage(const Metasound::Frontend::FDocumentMutatePageArgs & PageArgs)
```

AST · строки 100–107

```
102 Если (Builder.IsValid())
104   Объявляет — const FName PageName = UMetaSoundSettings::GetPageName(PageArgs.PageID);
105   Вызывает OnRemovingPageDelegate.Broadcast(PageName)
```

<a id="sym-677325"></a>

## UMetaSoundEditorBuilderListener::OnBuildPageChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorBuilderListener.cpp, строка 109 · function

```
void UMetaSoundEditorBuilderListener::OnBuildPageChanged(const Metasound::Frontend::FDocumentMutatePageArgs & PageArgs)
```

AST · строки 109–116

```
111 Если (Builder.IsValid())
113   Объявляет — const FName PageName = UMetaSoundSettings::GetPageName(PageArgs.PageID);
114   Вызывает OnBuildPageChangedDelegate.Broadcast(PageName)
```

<a id="sym-677326"></a>

## UMetaSoundEditorBuilderListener::OnGraphInputAdded

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorBuilderListener.cpp, строка 118 · function

```
void UMetaSoundEditorBuilderListener::OnGraphInputAdded(int32 Index)
```

AST · строки 118–131

```
120 Если (Builder.IsValid())
122   Объявляет — const FMetaSoundFrontendDocumentBuilder& ConstBuilder = Builder->GetConstBuilder();
123   Объявляет — const FMetasoundFrontendGraphClass& GraphClass = ConstBuilder.GetConstDocumentChecked().RootGraph;
124   Объявляет — const TArray<FMetasoundFrontendClassInput>& Inputs = GraphClass.GetDefaultInterface().Inputs;
125   Если (ensure(Inputs.IsValidIndex(Index)))
127     Объявляет — const FMetasoundFrontendClassInput& GraphInput = Inputs[Index];
128     Вызывает OnGraphInputAddedDelegate.Broadcast(GraphInput.Name, GraphInput.TypeName)
```

<a id="sym-677327"></a>

## UMetaSoundEditorBuilderListener::OnGraphInputDefaultChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorBuilderListener.cpp, строка 133 · function

```
void UMetaSoundEditorBuilderListener::OnGraphInputDefaultChanged(int32 Index)
```

AST · строки 133–135

```
134 Пустое тело функции.
```

<a id="sym-677328"></a>

## UMetaSoundEditorBuilderListener::OnGraphInputDefaultChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorBuilderListener.cpp, строка 137 · function

```
void UMetaSoundEditorBuilderListener::OnGraphInputDefaultChanged(const Metasound::Frontend::FDocumentArrayPagedInputArgs & Args)
```

AST · строки 137–158

```
139 Если (Builder.IsValid())
141   Объявляет — const FMetaSoundFrontendDocumentBuilder& ConstBuilder = Builder->GetConstBuilder();
142   Объявляет — const FMetasoundFrontendGraphClass& GraphClass = ConstBuilder.GetConstDocumentChecked().RootGraph;
143   Объявляет — const TArray<FMetasoundFrontendClassInput>& Inputs = GraphClass.GetDefaultInterface().Inputs;
144   Если (ensure(Inputs.IsValidIndex(Args.Index)))
146     Объявляет — const FMetasoundFrontendClassInput& GraphInput = Inputs[Args.Index];
147     Объявляет — FMetasoundFrontendLiteral DefaultLiteral;
149     Если (const FMetasoundFrontendLiteral* CurrentLiteral = GraphInput.FindConstDefault(Args.PageID))
151       Записывает в DefaultLiteral значение *CurrentLiteral
153     Объявляет — const FName PageName = UMetaSoundSettings::GetPageName(Args.PageID);
154     Вызывает OnGraphInputDefaultChangedWithArgsDelegate.Broadcast(FGraphInputDefaultChangedArgs( GraphInput.Name, PageName, DefaultLiteral, Args.ChangeType))
```

<a id="sym-677329"></a>

## UMetaSoundEditorBuilderListener::OnGraphInputInheritsDefaultChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorBuilderListener.cpp, строка 160 · function

```
void UMetaSoundEditorBuilderListener::OnGraphInputInheritsDefaultChanged(int32 Index)
```

AST · строки 160–180

```
162 Объявляет — using namespace Metasound::Frontend;
164 Если (Builder.IsValid())
166   Объявляет — const FMetaSoundFrontendDocumentBuilder& ConstBuilder = Builder->GetConstBuilder();
167   Объявляет — const FMetasoundFrontendGraphClass& GraphClass = ConstBuilder.GetConstDocumentChecked().RootGraph;
168   Объявляет — const TArray<FMetasoundFrontendClassInput>& Inputs = GraphClass.GetDefaultInterface().Inputs;
169   Если (ensure(Inputs.IsValidIndex(Index)))
171     Объявляет — const FMetasoundFrontendClassInput& GraphInput = Inputs[Index];
172     Объявляет — bool bInheritsDefault = false;
173     Если (const FPresetVertexMetadata* VertexMetadata = ConstBuilder.FindConstVertexMetadata<FPresetVertexMetadata>(GraphInput.NodeID))
175       Записывает в bInheritsDefault значение !VertexMetadata->bOverrideInheritedDefault
177     Вызывает OnGraphInputInheritsDefaultChangedDelegate.Broadcast(GraphInput.Name, bInheritsDefault)
```

<a id="sym-677330"></a>

## UMetaSoundEditorBuilderListener::OnRemovingGraphInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorBuilderListener.cpp, строка 182 · function

```
void UMetaSoundEditorBuilderListener::OnRemovingGraphInput(int32 Index)
```

AST · строки 182–195

```
184 Если (Builder.IsValid())
186   Объявляет — const FMetaSoundFrontendDocumentBuilder& ConstBuilder = Builder->GetConstBuilder();
187   Объявляет — const FMetasoundFrontendGraphClass& GraphClass = ConstBuilder.GetConstDocumentChecked().RootGraph;
188   Объявляет — const TArray<FMetasoundFrontendClassInput>& Inputs = GraphClass.GetDefaultInterface().Inputs;
189   Если (ensure(Inputs.IsValidIndex(Index)))
191     Объявляет — const FMetasoundFrontendClassInput& GraphInput = Inputs[Index];
192     Вызывает OnRemovingGraphInputDelegate.Broadcast(GraphInput.Name, GraphInput.TypeName)
```

<a id="sym-677331"></a>

## UMetaSoundEditorBuilderListener::OnGraphOutputAdded

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorBuilderListener.cpp, строка 197 · function

```
void UMetaSoundEditorBuilderListener::OnGraphOutputAdded(int32 Index)
```

AST · строки 197–207

```
199 Если (Builder.IsValid())
201   Объявляет — const FMetaSoundFrontendDocumentBuilder& ConstBuilder = Builder->GetConstBuilder();
202   Объявляет — const FMetasoundFrontendGraphClass& GraphClass = ConstBuilder.GetConstDocumentChecked().RootGraph;
203   Объявляет — const FMetasoundFrontendClassOutput& GraphOutput = GraphClass.GetDefaultInterface().Outputs[Index];
205   Вызывает OnGraphOutputAddedDelegate.Broadcast(GraphOutput.Name, GraphOutput.TypeName)
```

<a id="sym-677332"></a>

## UMetaSoundEditorBuilderListener::OnRemovingGraphOutput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorBuilderListener.cpp, строка 209 · function

```
void UMetaSoundEditorBuilderListener::OnRemovingGraphOutput(int32 Index)
```

AST · строки 209–219

```
211 Если (Builder.IsValid())
213   Объявляет — const FMetaSoundFrontendDocumentBuilder& ConstBuilder = Builder->GetConstBuilder();
214   Объявляет — const FMetasoundFrontendGraphClass& GraphClass = ConstBuilder.GetConstDocumentChecked().RootGraph;
215   Объявляет — const FMetasoundFrontendClassOutput& GraphOutput = GraphClass.GetDefaultInterface().Outputs[Index];
217   Вызывает OnRemovingGraphOutputDelegate.Broadcast(GraphOutput.Name, GraphOutput.TypeName)
```

<a id="sym-677333"></a>

## UMetaSoundEditorBuilderListener::OnGraphInputDataTypeChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorBuilderListener.cpp, строка 221 · function

```
void UMetaSoundEditorBuilderListener::OnGraphInputDataTypeChanged(int32 Index)
```

AST · строки 221–234

```
223 Если (Builder.IsValid())
225   Объявляет — const FMetaSoundFrontendDocumentBuilder& ConstBuilder = Builder->GetConstBuilder();
226   Объявляет — const FMetasoundFrontendGraphClass& GraphClass = ConstBuilder.GetConstDocumentChecked().RootGraph;
227   Объявляет — const TArray<FMetasoundFrontendClassInput>& Inputs = GraphClass.GetDefaultInterface().Inputs;
228   Если (ensure(Inputs.IsValidIndex(Index)))
230     Объявляет — const FMetasoundFrontendClassInput& GraphInput = Inputs[Index];
231     Вызывает OnGraphInputDataTypeChangedDelegate.Broadcast(GraphInput.Name, GraphInput.TypeName)
```

<a id="sym-677334"></a>

## UMetaSoundEditorBuilderListener::OnGraphInputDisplayNameChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorBuilderListener.cpp, строка 236 · function

```
void UMetaSoundEditorBuilderListener::OnGraphInputDisplayNameChanged(int32 Index)
```

AST · строки 236–249

```
238 Если (Builder.IsValid())
240   Объявляет — const FMetaSoundFrontendDocumentBuilder& ConstBuilder = Builder->GetConstBuilder();
241   Объявляет — const FMetasoundFrontendGraphClass& GraphClass = ConstBuilder.GetConstDocumentChecked().RootGraph;
242   Объявляет — const TArray<FMetasoundFrontendClassInput>& Inputs = GraphClass.GetDefaultInterface().Inputs;
243   Если (ensure(Inputs.IsValidIndex(Index)))
245     Объявляет — const FMetasoundFrontendClassInput& GraphInput = Inputs[Index];
246     Вызывает OnGraphInputDisplayNameChangedDelegate.Broadcast(GraphInput.Name, GraphInput.Metadata.GetDisplayName())
```

<a id="sym-677335"></a>

## UMetaSoundEditorBuilderListener::OnGraphInputDescriptionChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorBuilderListener.cpp, строка 251 · function

```
void UMetaSoundEditorBuilderListener::OnGraphInputDescriptionChanged(int32 Index)
```

AST · строки 251–264

```
253 Если (Builder.IsValid())
255   Объявляет — const FMetaSoundFrontendDocumentBuilder& ConstBuilder = Builder->GetConstBuilder();
256   Объявляет — const FMetasoundFrontendGraphClass& GraphClass = ConstBuilder.GetConstDocumentChecked().RootGraph;
257   Объявляет — const TArray<FMetasoundFrontendClassInput>& Inputs = GraphClass.GetDefaultInterface().Inputs;
258   Если (ensure(Inputs.IsValidIndex(Index)))
260     Объявляет — const FMetasoundFrontendClassInput& GraphInput = Inputs[Index];
261     Вызывает OnGraphInputDescriptionChangedDelegate.Broadcast(GraphInput.Name, GraphInput.Metadata.GetDescription())
```

<a id="sym-677336"></a>

## UMetaSoundEditorBuilderListener::OnGraphInputSortOrderIndexChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorBuilderListener.cpp, строка 266 · function

```
void UMetaSoundEditorBuilderListener::OnGraphInputSortOrderIndexChanged(int32 Index)
```

AST · строки 266–279

```
268 Если (Builder.IsValid())
270   Объявляет — const FMetaSoundFrontendDocumentBuilder& ConstBuilder = Builder->GetConstBuilder();
271   Объявляет — const FMetasoundFrontendGraphClass& GraphClass = ConstBuilder.GetConstDocumentChecked().RootGraph;
272   Объявляет — const TArray<FMetasoundFrontendClassInput>& Inputs = GraphClass.GetDefaultInterface().Inputs;
273   Если (ensure(Inputs.IsValidIndex(Index)))
275     Объявляет — const FMetasoundFrontendClassInput& GraphInput = Inputs[Index];
276     Вызывает OnGraphInputSortOrderIndexChangedDelegate.Broadcast(GraphInput.Name, GraphInput.Metadata.SortOrderIndex)
```

<a id="sym-677337"></a>

## UMetaSoundEditorBuilderListener::OnGraphInputIsConstructorPinChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorBuilderListener.cpp, строка 281 · function

```
void UMetaSoundEditorBuilderListener::OnGraphInputIsConstructorPinChanged(int32 Index)
```

AST · строки 281–294

```
283 Если (Builder.IsValid())
285   Объявляет — const FMetaSoundFrontendDocumentBuilder& ConstBuilder = Builder->GetConstBuilder();
286   Объявляет — const FMetasoundFrontendGraphClass& GraphClass = ConstBuilder.GetConstDocumentChecked().RootGraph;
287   Объявляет — const TArray<FMetasoundFrontendClassInput>& Inputs = GraphClass.GetDefaultInterface().Inputs;
288   Если (ensure(Inputs.IsValidIndex(Index)))
290     Объявляет — const FMetasoundFrontendClassInput& GraphInput = Inputs[Index];
291     Вызывает OnGraphInputIsConstructorPinChangedDelegate.Broadcast(GraphInput.Name, GraphInput.AccessType == EMetasoundFrontendVertexAccessType::Value)
```

<a id="sym-677338"></a>

## UMetaSoundEditorBuilderListener::OnGraphInputIsAdvancedDisplayChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorBuilderListener.cpp, строка 296 · function

```
void UMetaSoundEditorBuilderListener::OnGraphInputIsAdvancedDisplayChanged(int32 Index)
```

AST · строки 296–309

```
298 Если (Builder.IsValid())
300   Объявляет — const FMetaSoundFrontendDocumentBuilder& ConstBuilder = Builder->GetConstBuilder();
301   Объявляет — const FMetasoundFrontendGraphClass& GraphClass = ConstBuilder.GetConstDocumentChecked().RootGraph;
302   Объявляет — const TArray<FMetasoundFrontendClassInput>& Inputs = GraphClass.GetDefaultInterface().Inputs;
303   Если (ensure(Inputs.IsValidIndex(Index)))
305     Объявляет — const FMetasoundFrontendClassInput& GraphInput = Inputs[Index];
306     Вызывает OnGraphInputIsAdvancedDisplayChangedDelegate.Broadcast(GraphInput.Name, GraphInput.Metadata.bIsAdvancedDisplay)
```

<a id="sym-677339"></a>

## UMetaSoundEditorBuilderListener::OnGraphOutputDataTypeChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorBuilderListener.cpp, строка 311 · function

```
void UMetaSoundEditorBuilderListener::OnGraphOutputDataTypeChanged(int32 Index)
```

AST · строки 311–321

```
313 Если (Builder.IsValid())
315   Объявляет — const FMetaSoundFrontendDocumentBuilder& ConstBuilder = Builder->GetConstBuilder();
316   Объявляет — const FMetasoundFrontendGraphClass& GraphClass = ConstBuilder.GetConstDocumentChecked().RootGraph;
317   Объявляет — const FMetasoundFrontendClassOutput& GraphOutput = GraphClass.GetDefaultInterface().Outputs[Index];
319   Вызывает OnGraphOutputDataTypeChangedDelegate.Broadcast(GraphOutput.Name, GraphOutput.TypeName)
```

<a id="sym-677340"></a>

## UMetaSoundEditorBuilderListener::OnGraphOutputDisplayNameChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorBuilderListener.cpp, строка 323 · function

```
void UMetaSoundEditorBuilderListener::OnGraphOutputDisplayNameChanged(int32 Index)
```

AST · строки 323–333

```
325 Если (Builder.IsValid())
327   Объявляет — const FMetaSoundFrontendDocumentBuilder& ConstBuilder = Builder->GetConstBuilder();
328   Объявляет — const FMetasoundFrontendGraphClass& GraphClass = ConstBuilder.GetConstDocumentChecked().RootGraph;
329   Объявляет — const FMetasoundFrontendClassOutput& GraphOutput = GraphClass.GetDefaultInterface().Outputs[Index];
331   Вызывает OnGraphOutputDisplayNameChangedDelegate.Broadcast(GraphOutput.Name, GraphOutput.Metadata.GetDisplayName())
```

<a id="sym-677341"></a>

## UMetaSoundEditorBuilderListener::OnGraphOutputDescriptionChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorBuilderListener.cpp, строка 335 · function

```
void UMetaSoundEditorBuilderListener::OnGraphOutputDescriptionChanged(int32 Index)
```

AST · строки 335–345

```
337 Если (Builder.IsValid())
339   Объявляет — const FMetaSoundFrontendDocumentBuilder& ConstBuilder = Builder->GetConstBuilder();
340   Объявляет — const FMetasoundFrontendGraphClass& GraphClass = ConstBuilder.GetConstDocumentChecked().RootGraph;
341   Объявляет — const FMetasoundFrontendClassOutput& GraphOutput = GraphClass.GetDefaultInterface().Outputs[Index];
343   Вызывает OnGraphOutputDescriptionChangedDelegate.Broadcast(GraphOutput.Name, GraphOutput.Metadata.GetDescription())
```

<a id="sym-677342"></a>

## UMetaSoundEditorBuilderListener::OnGraphOutputSortOrderIndexChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorBuilderListener.cpp, строка 347 · function

```
void UMetaSoundEditorBuilderListener::OnGraphOutputSortOrderIndexChanged(int32 Index)
```

AST · строки 347–357

```
349 Если (Builder.IsValid())
351   Объявляет — const FMetaSoundFrontendDocumentBuilder& ConstBuilder = Builder->GetConstBuilder();
352   Объявляет — const FMetasoundFrontendGraphClass& GraphClass = ConstBuilder.GetConstDocumentChecked().RootGraph;
353   Объявляет — const FMetasoundFrontendClassOutput& GraphOutput = GraphClass.GetDefaultInterface().Outputs[Index];
355   Вызывает OnGraphOutputSortOrderIndexChangedDelegate.Broadcast(GraphOutput.Name, GraphOutput.Metadata.SortOrderIndex)
```

<a id="sym-677343"></a>

## UMetaSoundEditorBuilderListener::OnGraphOutputIsConstructorPinChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorBuilderListener.cpp, строка 359 · function

```
void UMetaSoundEditorBuilderListener::OnGraphOutputIsConstructorPinChanged(int32 Index)
```

AST · строки 359–369

```
361 Если (Builder.IsValid())
363   Объявляет — const FMetaSoundFrontendDocumentBuilder& ConstBuilder = Builder->GetConstBuilder();
364   Объявляет — const FMetasoundFrontendGraphClass& GraphClass = ConstBuilder.GetConstDocumentChecked().RootGraph;
365   Объявляет — const FMetasoundFrontendClassOutput& GraphOutput = GraphClass.GetDefaultInterface().Outputs[Index];
367   Вызывает OnGraphOutputIsConstructorPinChangedDelegate.Broadcast(GraphOutput.Name, GraphOutput.AccessType == EMetasoundFrontendVertexAccessType::Value)
```

<a id="sym-677344"></a>

## UMetaSoundEditorBuilderListener::OnGraphOutputIsAdvancedDisplayChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorBuilderListener.cpp, строка 371 · function

```
void UMetaSoundEditorBuilderListener::OnGraphOutputIsAdvancedDisplayChanged(int32 Index)
```

AST · строки 371–381

```
373 Если (Builder.IsValid())
375   Объявляет — const FMetaSoundFrontendDocumentBuilder& ConstBuilder = Builder->GetConstBuilder();
376   Объявляет — const FMetasoundFrontendGraphClass& GraphClass = ConstBuilder.GetConstDocumentChecked().RootGraph;
377   Объявляет — const FMetasoundFrontendClassOutput& GraphOutput = GraphClass.GetDefaultInterface().Outputs[Index];
379   Вызывает OnGraphOutputIsAdvancedDisplayChangedDelegate.Broadcast(GraphOutput.Name, GraphOutput.Metadata.bIsAdvancedDisplay)
```

<a id="sym-677345"></a>

## UMetaSoundEditorBuilderListener::OnGraphInputNameChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorBuilderListener.cpp, строка 383 · function

```
void UMetaSoundEditorBuilderListener::OnGraphInputNameChanged(FName OldName,FName NewName)
```

AST · строки 383–389

```
385 Если (Builder.IsValid())
387   Вызывает OnGraphInputNameChangedDelegate.Broadcast(OldName, NewName)
```

<a id="sym-677346"></a>

## UMetaSoundEditorBuilderListener::OnGraphOutputNameChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorBuilderListener.cpp, строка 391 · function

```
void UMetaSoundEditorBuilderListener::OnGraphOutputNameChanged(FName OldName,FName NewName)
```

AST · строки 391–397

```
393 Если (Builder.IsValid())
395   Вызывает OnGraphOutputNameChangedDelegate.Broadcast(OldName, NewName)
```

<a id="sym-677347"></a>

## UMetaSoundEditorBuilderListener::RemoveAllDelegates

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorBuilderListener.cpp, строка 399 · function

```
void UMetaSoundEditorBuilderListener::RemoveAllDelegates()
```

AST с фрагментами · строки 399–467

```
402 Вызывает OnGraphInputAddedDelegate.RemoveAll(this)
403 Вызывает OnRemovingGraphInputDelegate.RemoveAll(this)
404 Вызывает OnGraphInputNameChangedDelegate.RemoveAll(this)
405 Вызывает OnGraphInputDataTypeChangedDelegate.RemoveAll(this)
406 Вызывает OnGraphInputDescriptionChangedDelegate.RemoveAll(this)
407 Вызывает OnGraphInputSortOrderIndexChangedDelegate.RemoveAll(this)
408 Вызывает OnGraphInputIsAdvancedDisplayChangedDelegate.RemoveAll(this)
409 Вызывает OnGraphInputIsConstructorPinChangedDelegate.RemoveAll(this)
410 Вызывает OnGraphInputDefaultChangedWithArgsDelegate.RemoveAll(this)
411 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OnGraphInputDefaultChangedDelegate.RemoveAll(this);
413 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS OnPageAddedDelegate.RemoveAll(this);
415 Вызывает OnRemovingPageDelegate.RemoveAll(this)
416 Вызывает OnBuildPageChangedDelegate.RemoveAll(this)
418 Вызывает OnGraphOutputAddedDelegate.RemoveAll(this)
419 Вызывает OnRemovingGraphOutputDelegate.RemoveAll(this)
420 Вызывает OnGraphOutputNameChangedDelegate.RemoveAll(this)
421 Вызывает OnGraphOutputDataTypeChangedDelegate.RemoveAll(this)
422 Вызывает OnGraphOutputDescriptionChangedDelegate.RemoveAll(this)
423 Вызывает OnGraphOutputSortOrderIndexChangedDelegate.RemoveAll(this)
424 Вызывает OnGraphOutputIsConstructorPinChangedDelegate.RemoveAll(this)
425 Вызывает OnGraphOutputIsAdvancedDisplayChangedDelegate.RemoveAll(this)
428 Если (Builder.IsValid())
430   Объявляет — FMetaSoundFrontendDocumentBuilder& DocumentBuilder = Builder->GetBuilder();
431   Объявляет — Metasound::Frontend::FDocumentModifyDelegates& BuilderDelegates = DocumentBuilder.GetDocumentDelegates();
432   Объявляет — Metasound::Frontend::FInterfaceModifyDelegates& InterfaceDelegates = BuilderDelegates.InterfaceDelegates;
434   Вызывает BuilderDelegates.OnDocumentMetadataChanged.Remove(OnDocumentDisplayNameChangedHandle)
435   Вызывает BuilderDelegates.OnDocumentMetadataChanged.Remove(OnDocumentDescriptionChangedHandle)
436   Вызывает BuilderDelegates.OnDocumentMetadataChanged.Remove(OnDocumentAuthorChangedHandle)
437   Вызывает BuilderDelegates.OnDocumentMetadataChanged.Remove(OnDocumentKeywordsChangedHandle)
438   Вызывает BuilderDelegates.OnDocumentMetadataChanged.Remove(OnDocumentCategoryHierarchyChangedHandle)
439   Вызывает BuilderDelegates.OnDocumentMetadataChanged.Remove(OnDocumentIsDeprecatedChangedHandle)
441   Вызывает BuilderDelegates.PageDelegates.OnPageAdded.Remove(OnPageAddedHandle)
442   Вызывает BuilderDelegates.PageDelegates.OnRemovingPage.Remove(OnRemovingPageHandle)
443   Вызывает BuilderDelegates.PageDelegates.OnPageSet.Remove(OnBuildPageChangedHandle)
445   Вызывает InterfaceDelegates.OnInputAdded.Remove(OnInputAddedHandle)
446   Вызывает InterfaceDelegates.OnRemovingInput.Remove(OnRemovingInputHandle)
447   Вызывает InterfaceDelegates.OnInputNameChanged.Remove(OnInputNameChangedHandle)
448   Вызывает InterfaceDelegates.OnInputDisplayNameChanged.Remove(OnInputDisplayNameChangedHandle)
449   Вызывает InterfaceDelegates.OnInputDataTypeChanged.Remove(OnInputDataTypeChangedHandle)
450   Вызывает InterfaceDelegates.OnInputDescriptionChanged.Remove(OnInputDescriptionChangedHandle)
451   Вызывает InterfaceDelegates.OnInputSortOrderIndexChanged.Remove(OnInputSortOrderIndexChangedHandle)
452   Вызывает InterfaceDelegates.OnInputIsConstructorPinChanged.Remove(OnInputIsConstructorPinChangedHandle)
453   Вызывает InterfaceDelegates.OnInputIsAdvancedDisplayChanged.Remove(OnInputIsAdvancedDisplayChangedHandle)
454   Вызывает InterfaceDelegates.OnInputDefaultChanged.Remove(OnInputDefaultChangedHandle)
455   Вызывает InterfaceDelegates.OnInputInheritsDefaultChanged.Remove(OnInputInheritsDefaultChangedHandle)
457   Вызывает InterfaceDelegates.OnOutputAdded.Remove(OnOutputAddedHandle)
458   Вызывает InterfaceDelegates.OnRemovingOutput.Remove(OnRemovingOutputHandle)
459   Вызывает InterfaceDelegates.OnOutputNameChanged.Remove(OnOutputNameChangedHandle)
460   Вызывает InterfaceDelegates.OnOutputDisplayNameChanged.Remove(OnOutputDisplayNameChangedHandle)
461   Вызывает InterfaceDelegates.OnOutputDataTypeChanged.Remove(OnOutputDataTypeChangedHandle)
462   Вызывает InterfaceDelegates.OnOutputDescriptionChanged.Remove(OnOutputDescriptionChangedHandle)
463   Вызывает InterfaceDelegates.OnOutputSortOrderIndexChanged.Remove(OnOutputSortOrderIndexChangedHandle)
464   Вызывает InterfaceDelegates.OnOutputIsConstructorPinChanged.Remove(OnOutputIsConstructorPinChangedHandle)
465   Вызывает InterfaceDelegates.OnOutputIsAdvancedDisplayChanged.Remove(OnOutputIsAdvancedDisplayChangedHandle)
```

<a id="sym-677348"></a>

## UMetaSoundEditorBuilderListener::FEditorBuilderListener::OnBuilderReloaded

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorBuilderListener.cpp, строка 469 · function

```
void UMetaSoundEditorBuilderListener::FEditorBuilderListener::OnBuilderReloaded(Metasound::Frontend::FDocumentModifyDelegates & OutDelegates)
```

Границы Ctags · строки 469–508

```
471 Если (Parent)
473   Объявляет — Metasound::Frontend::FInterfaceModifyDelegates& InterfaceDelegates = OutDelegates.InterfaceDelegates;
475   Записывает в Parent->OnDocumentDisplayNameChangedHandle значение OutDelegates.OnDocumentMetadataChanged.AddUObject(Parent, &UMetaSoundEditorBuilderListener::OnDocumentDisplayNameChanged)
476   Записывает в Parent->OnDocumentDescriptionChangedHandle значение OutDelegates.OnDocumentMetadataChanged.AddUObject(Parent, &UMetaSoundEditorBuilderListener::OnDocumentDescriptionChanged)
477   Записывает в Parent->OnDocumentAuthorChangedHandle значение OutDelegates.OnDocumentMetadataChanged.AddUObject(Parent, &UMetaSoundEditorBuilderListener::OnDocumentAuthorChanged)
478   Записывает в Parent->OnDocumentKeywordsChangedHandle значение OutDelegates.OnDocumentMetadataChanged.AddUObject(Parent, &UMetaSoundEditorBuilderListener::OnDocumentKeywordsChanged)
479   Записывает в Parent->OnDocumentCategoryHierarchyChangedHandle значение OutDelegates.OnDocumentMetadataChanged.AddUObject(Parent, &UMetaSoundEditorBuilderListener::OnDocumentCategoryHierarchyChanged)
480   Записывает в Parent->OnDocumentIsDeprecatedChangedHandle значение OutDelegates.OnDocumentMetadataChanged.AddUObject(Parent, &UMetaSoundEditorBuilderListener::OnDocumentIsDeprecatedChanged)
482   Записывает в Parent->OnPageAddedHandle значение OutDelegates.PageDelegates.OnPageAdded.AddUObject(Parent, &UMetaSoundEditorBuilderListener::OnPageAdded)
483   Записывает в Parent->OnRemovingPageHandle значение OutDelegates.PageDelegates.OnRemovingPage.AddUObject(Parent, &UMetaSoundEditorBuilderListener::OnRemovingPage)
484   Записывает в Parent->OnBuildPageChangedHandle значение OutDelegates.PageDelegates.OnPageSet.AddUObject(Parent, &UMetaSoundEditorBuilderListener::OnBuildPageChanged)
486   Записывает в Parent->OnInputAddedHandle значение InterfaceDelegates.OnInputAdded.AddUObject(Parent, &UMetaSoundEditorBuilderListener::OnGraphInputAdded)
487   Записывает в Parent->OnRemovingInputHandle значение InterfaceDelegates.OnRemovingInput.AddUObject(Parent, &UMetaSoundEditorBuilderListener::OnRemovingGraphInput)
488   Записывает в Parent->OnInputNameChangedHandle значение InterfaceDelegates.OnInputNameChanged.AddUObject(Parent, &UMetaSoundEditorBuilderListener::OnGraphInputNameChanged)
489   Записывает в Parent->OnInputDisplayNameChangedHandle значение InterfaceDelegates.OnInputDisplayNameChanged.AddUObject(Parent, &UMetaSoundEditorBuilderListener::OnGraphInputDisplayNameChanged)
490   Записывает в Parent->OnInputDataTypeChangedHandle значение InterfaceDelegates.OnInputDataTypeChanged.AddUObject(Parent, &UMetaSoundEditorBuilderListener::OnGraphInputDataTypeChanged)
491   Записывает в Parent->OnInputDescriptionChangedHandle значение InterfaceDelegates.OnInputDescriptionChanged.AddUObject(Parent, &UMetaSoundEditorBuilderListener::OnGraphInputDescriptionChanged)
492   Записывает в Parent->OnInputSortOrderIndexChangedHandle значение InterfaceDelegates.OnInputSortOrderIndexChanged.AddUObject(Parent, &UMetaSoundEditorBuilderListener::OnGraphInputSortOrderIndexChanged)
493   Записывает в Parent->OnInputIsConstructorPinChangedHandle значение InterfaceDelegates.OnInputIsConstructorPinChanged.AddUObject(Parent, &UMetaSoundEditorBuilderListener::OnGraphInputIsConstructorPinChanged)
494   Записывает в Parent->OnInputIsAdvancedDisplayChangedHandle значение InterfaceDelegates.OnInputIsAdvancedDisplayChanged.AddUObject(Parent, &UMetaSoundEditorBuilderListener::OnGraphInputIsAdvancedDisplayChanged)
495   Записывает в Parent->OnInputDefaultChangedHandle значение InterfaceDelegates.OnInputDefaultChanged.AddUObject(Parent, &UMetaSoundEditorBuilderListener::OnGraphInputDefaultChanged)
496   Записывает в Parent->OnInputInheritsDefaultChangedHandle значение InterfaceDelegates.OnInputInheritsDefaultChanged.AddUObject(Parent, &UMetaSoundEditorBuilderListener::OnGraphInputInheritsDefaultChanged)
498   Записывает в Parent->OnOutputAddedHandle значение InterfaceDelegates.OnOutputAdded.AddUObject(Parent, &UMetaSoundEditorBuilderListener::OnGraphOutputAdded)
499   Записывает в Parent->OnRemovingOutputHandle значение InterfaceDelegates.OnRemovingOutput.AddUObject(Parent, &UMetaSoundEditorBuilderListener::OnRemovingGraphOutput)
500   Записывает в Parent->OnOutputNameChangedHandle значение InterfaceDelegates.OnOutputNameChanged.AddUObject(Parent, &UMetaSoundEditorBuilderListener::OnGraphOutputNameChanged)
501   Записывает в Parent->OnOutputDisplayNameChangedHandle значение InterfaceDelegates.OnOutputDisplayNameChanged.AddUObject(Parent, &UMetaSoundEditorBuilderListener::OnGraphOutputDisplayNameChanged)
502   Записывает в Parent->OnOutputDataTypeChangedHandle значение InterfaceDelegates.OnOutputDataTypeChanged.AddUObject(Parent, &UMetaSoundEditorBuilderListener::OnGraphOutputDataTypeChanged)
503   Записывает в Parent->OnOutputDescriptionChangedHandle значение InterfaceDelegates.OnOutputDescriptionChanged.AddUObject(Parent, &UMetaSoundEditorBuilderListener::OnGraphOutputDescriptionChanged)
504   Записывает в Parent->OnOutputSortOrderIndexChangedHandle значение InterfaceDelegates.OnOutputSortOrderIndexChanged.AddUObject(Parent, &UMetaSoundEditorBuilderListener::OnGraphOutputSortOrderIndexChanged)
505   Записывает в Parent->OnOutputIsConstructorPinChangedHandle значение InterfaceDelegates.OnOutputIsConstructorPinChanged.AddUObject(Parent, &UMetaSoundEditorBuilderListener::OnGraphOutputIsConstructorPinChanged)
506   Записывает в Parent->OnOutputIsAdvancedDisplayChangedHandle значение InterfaceDelegates.OnOutputIsAdvancedDisplayChanged.AddUObject(Parent, &UMetaSoundEditorBuilderListener::OnGraphOutputIsAdvancedDisplayChanged)
```

<a id="sym-677349"></a>

## Metasound::Editor::FEditorCommands::RegisterCommands

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorCommands.cpp, строка 10 · function

```
void Metasound::Editor::FEditorCommands::RegisterCommands()
```

AST · строки 10–45

```
12 Вызывает UI_COMMAND(Play, "Play", "Plays (or restarts) the MetaSound", EUserInterfaceActionType::Button, FInputChord())
13 Вызывает UI_COMMAND(Stop, "Stop", "Stops MetaSound (If currently playing)", EUserInterfaceActionType::Button, FInputChord())
14 Вызывает UI_COMMAND(TogglePlayback, "Toggle Playback", "Plays or stops the currently playing MetaSound", EUserInterfaceActionType::Button, FInputChord(EKeys::SpaceBar))
16 Вызывает UI_COMMAND(ToggleShowGraph, "Show Graph", "Toggle showing/hiding the graph for the given configured MetaSound", EUserInterfaceActionType::Button, FInputChord(EKeys::G, EModifierKey::Control | EModifierKey::Shift))
18 Вызывает UI_COMMAND(Import, "Import", "Imports MetaSound from Json", EUserInterfaceActionType::Button, FInputChord())
19 Вызывает UI_COMMAND(Export, "Export", "Exports MetaSound to Json", EUserInterfaceActionType::Button, FInputChord())
21 Вызывает UI_COMMAND(BrowserSync, "Browse", "Selects the MetaSound in the content browser. If referencing MetaSound nodes are selected, selects referenced assets instead.", EUserInterfaceActionType::Button, FInputChord())
22 Вызывает UI_COMMAND(AddInput, "Add Input", "Adds an input to the node", EUserInterfaceActionType::Button, FInputChord())
24 Вызывает UI_COMMAND(EditMetasoundSettings, "MetaSound", "Edit MetaSound settings", EUserInterfaceActionType::Button, FInputChord())
25 Вызывает UI_COMMAND(EditSourceSettings, "Source", "Edit source specific settings", EUserInterfaceActionType::Button, FInputChord())
27 Вызывает UI_COMMAND(UpdateNodeClass, "Update Node Class", "Update selected node(s) class(es) that have an available update.", EUserInterfaceActionType::Button, FInputChord())
29 Вызывает UI_COMMAND(Delete, "Delete Selected", "Delete selected items.", EUserInterfaceActionType::None, FInputChord(EKeys::Delete))
30 Вызывает UI_COMMAND(FindInMetaSound, "Find in MetaSound", "Find a node or pin within this MetaSound.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::F))
32 Вызывает UI_COMMAND(PromoteToInput, "Promote To Graph Input", "Promotes pin to graph input.", EUserInterfaceActionType::Button, FInputChord())
33 Вызывает UI_COMMAND(PromoteToOutput, "Promote To Graph Output", "Promotes pin to graph output.", EUserInterfaceActionType::Button, FInputChord())
34 Вызывает UI_COMMAND(PromoteToVariable, "Promote To Graph Variable", "Promotes pin to graph variable.", EUserInterfaceActionType::Button, FInputChord())
35 Вызывает UI_COMMAND(PromoteToDeferredVariable, "Promote To Deferred Graph Variable", "Promotes pin to deferred graph variable.", EUserInterfaceActionType::Button, FInputChord())
37 Вызывает UI_COMMAND(PromoteAllToInput, "Promote All To Graph Input", "Promotes unconnected node inputs to graph inputs.", EUserInterfaceActionType::Button, FInputChord())
38 Вызывает UI_COMMAND(PromoteAllToCommonInputs, "Promote All To Common Graph Inputs", "Promotes unconnected input pins from selected nodes to graph inputs, sharing inputs if possible.", EUserInterfaceActionType::Button, FInputChord())
40 Вызывает UI_COMMAND(CopySelectionAsConfiguratorCodeToClipboard, "Copy Selected As Configurator Code to Clipboard", "Reflect configurator C++ code to the clipboard for the given graph selection", EUserInterfaceActionType::Button, FInputChord(EKeys::C, EModifierKey::Control | EModifierKey::Shift))
```

<a id="sym-677350"></a>

## Metasound::Editor::DocumentClipboardUtilsPrivate::FMemberClipboardObjectTextFactory::FMemberClipboardObjectTextFactory

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorDocumentClipboardUtils.cpp, строка 28 · function

```
Metasound::Editor::DocumentClipboardUtilsPrivate::FMemberClipboardObjectTextFactory::FMemberClipboardObjectTextFactory()
```

AST · строки 28–31

```
29 Инициализирует — : FCustomizableTextObjectFactory(GWarn)
30 Пустое тело функции.
```

<a id="sym-677351"></a>

## Metasound::Editor::DocumentClipboardUtilsPrivate::FMemberClipboardObjectTextFactory::CanCreateClass

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorDocumentClipboardUtils.cpp, строка 36 · function

```
bool Metasound::Editor::DocumentClipboardUtilsPrivate::FMemberClipboardObjectTextFactory::CanCreateClass(UClass * InObjectClass,bool & bOmitSubObjs) const
```

AST · строки 36–39

```
38 Возвращает InObjectClass->IsChildOf(UMetasoundEditorGraphMember::StaticClass())
```

<a id="sym-677352"></a>

## Metasound::Editor::DocumentClipboardUtilsPrivate::FMemberClipboardObjectTextFactory::ProcessConstructedObject

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorDocumentClipboardUtils.cpp, строка 41 · function

```
void Metasound::Editor::DocumentClipboardUtilsPrivate::FMemberClipboardObjectTextFactory::ProcessConstructedObject(UObject * CreatedObject)
```

AST · строки 41–44

```
43 Записывает в Member значение Cast<UMetasoundEditorGraphMember>(CreatedObject)
```

<a id="sym-677353"></a>

## Metasound::Editor::FDocumentClipboardUtils::ProcessPastedInputNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorDocumentClipboardUtils.cpp, строка 48 · function

```
void Metasound::Editor::FDocumentClipboardUtils::ProcessPastedInputNodes(FMetaSoundFrontendDocumentBuilder & Builder,FMetasoundAssetBase & OutAsset,TArray<UMetasoundEditorGraphNode * > & OutPastedNodes)
```

AST · строки 48–160

```
50 Объявляет — using namespace Engine;
51 Объявляет — using namespace Frontend;
53 Объявляет — TMap<FName, TObjectPtr<UMetasoundEditorGraphInput>> MappedGeneratedInputNames;
54 Объявляет — UMetasoundEditorGraph& Graph = *CastChecked<UMetasoundEditorGraph>(&OutAsset.GetGraphChecked());
55 Цикл — for (int32 Index = OutPastedNodes.Num() - 1; Index >= 0; --Index)
57   Объявляет — UMetasoundEditorGraphInputNode* InputNode = Cast<UMetasoundEditorGraphInputNode>(OutPastedNodes[Index]);
58   Если (!InputNode)
60     Переходит к следующей итерации — continue;
63   Вызывает InputNode->CreateNewGuid()
64   Объявляет — TObjectPtr<UMetasoundEditorGraphInput>& Input = InputNode->Input;
65   Если (!Input || !Graph.ContainsInput(*Input))
67     Записывает в Input значение nullptr
69     Объявляет — bool bNameMatchFound = false;
70     Объявляет — const FMetasoundEditorGraphVertexNodeBreadcrumb& Breadcrumb = InputNode->GetBreadcrumb();
71     Вызывает Graph.IterateInputs([&Input, &InputNode, &Graph, &Breadcrumb, &bNameMatchFound](UMetasoundEditorGraphInput& TestInput) { FConstNodeHandle InputHandle = TestInput.GetConstNodeHandle(); FConstOutputHandle TestOutput = InputHandle->GetConstOutputs().Last(); const bool bTypeMatches = TestOutput->GetDataType() == Breadcrumb.DataType; const bool bAccessMatches = TestOutput->GetVertexAccessType() == Breadcrumb.AccessType; const bool bNameMatches = InputHandle->GetNodeName() == Breadcrumb.MemberName; bNameMatchFound |= bNameMatches; if (bTypeMatches && bAccessMatches && bNameMatches) { Input = &TestInput; } })
85     Если (!Input)
87       Объявляет — FDataTypeRegistryInfo Info;
88       Если (!Input && IDataTypeRegistry::Get().GetDataTypeInfo(Breadcrumb.DataType, Info))
90         Объявляет — const FName InputName = Breadcrumb.MemberName;
91         Если (TObjectPtr<UMetasoundEditorGraphInput>* InputNodeHandle = MappedGeneratedInputNames.Find(InputName))
93           Записывает в Input значение *InputNodeHandle
95         Иначе
97           Объявляет — FCreateNodeVertexParams VertexParams;
98           Записывает в VertexParams.DataType значение Breadcrumb.DataType
99           Записывает в VertexParams.AccessType значение Breadcrumb.AccessType
101           Объявляет — TArray<FMetasoundFrontendClassInputDefault> InputDefaults;
102           Вызывает Algo::Transform(Breadcrumb.DefaultLiterals, InputDefaults, [](const TPair<FGuid, FMetasoundFrontendLiteral>& Pair) { return FMetasoundFrontendClassInputDefault(Pair.Key, Pair.Value); })
107           Объявляет — const FMetasoundFrontendNode* NewNode = nullptr;
109           Объявляет — FMetasoundFrontendClassInput ClassInput = FGraphBuilder::CreateUniqueClassInput(*OutAsset.GetOwningAsset(), VertexParams, InputDefaults, &Breadcrumb.MemberName);
110           Записывает в ClassInput.Metadata значение Breadcrumb.VertexMetadata
111           Записывает в NewNode значение Builder.AddGraphInput(MoveTemp(ClassInput))
114           Если (NewNode)
116             Записывает в Input значение Graph.FindOrAddInput(NewNode->GetID())
117             Если (Breadcrumb.MemberMetadataPath.IsSet())
119               Объявляет — UObject* MemberMetadata = Breadcrumb.MemberMetadataPath->TryLoad();
120               Если (UMetasoundEditorGraphMemberDefaultLiteral* DefaultLiteral = Cast<UMetasoundEditorGraphMemberDefaultLiteral>(MemberMetadata))
122                 Вызывает Builder.ClearMemberMetadata(NewNode->GetID())
123                 Объявляет — UMetaSoundEditorSubsystem& MetaSoundEditorSubsystem = UMetaSoundEditorSubsystem::GetChecked();
124                 Объявляет — TSubclassOf<UMetasoundEditorGraphMemberDefaultLiteral> LiteralClass = MetaSoundEditorSubsystem.GetLiteralClassForType(Breadcrumb.DataType);
125                 Вызывает MetaSoundEditorSubsystem.BindMemberMetadata(Builder, *Input, LiteralClass, DefaultLiteral)
128             Вызывает MappedGeneratedInputNames.Add(Breadcrumb.MemberName, Input)
135   Если (Input)
137     Объявляет — const FMetasoundFrontendNode* InputTemplateNode = FInputNodeTemplate::CreateNode(Builder, Input->GetMemberName());
138     Если (ensure(InputTemplateNode))
140       Объявляет — FGuid TemplateNodeID = InputTemplateNode->GetID();
141       Записывает в InputNode->NodeID значение TemplateNodeID
145       Объявляет — TArray<FGuid> NodeLocationGuids;
146       Вызывает InputTemplateNode->Style.Display.Locations.GetKeys(NodeLocationGuids)
147       Если (!NodeLocationGuids.IsEmpty())
149         Вызывает Builder.RemoveNodeLocation(TemplateNodeID)
153   Иначе
155     Объявляет — constexpr bool bAllowShrinking = false;
156     Вызывает Graph.RemoveNode(InputNode)
157     Вызывает OutPastedNodes.RemoveAtSwap(Index, 1, EAllowShrinking::No)
```

<a id="sym-677354"></a>

## Metasound::Editor::FDocumentClipboardUtils::ProcessPastedInputNodes::__anonceeabc800102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorDocumentClipboardUtils.cpp, строка 72 · function

```
Metasound::Editor::FDocumentClipboardUtils::ProcessPastedInputNodes::__anonceeabc800102(UMetasoundEditorGraphInput& TestInput)
```

Лямбда AST · строки 72–83

```
71 Захват лямбды — [&Input, &InputNode, &Graph, &Breadcrumb, &bNameMatchFound]
73 Объявляет — FConstNodeHandle InputHandle = TestInput.GetConstNodeHandle();
74 Объявляет — FConstOutputHandle TestOutput = InputHandle->GetConstOutputs().Last();
75 Объявляет — const bool bTypeMatches = TestOutput->GetDataType() == Breadcrumb.DataType;
76 Объявляет — const bool bAccessMatches = TestOutput->GetVertexAccessType() == Breadcrumb.AccessType;
77 Объявляет — const bool bNameMatches = InputHandle->GetNodeName() == Breadcrumb.MemberName;
78 Обновляет bNameMatchFound операцией |= с bNameMatches
79 Если (bTypeMatches && bAccessMatches && bNameMatches)
81   Записывает в Input значение &TestInput
```

<a id="sym-677355"></a>

## Metasound::Editor::FDocumentClipboardUtils::ProcessPastedInputNodes::__anonceeabc800202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorDocumentClipboardUtils.cpp, строка 103 · function

```
Metasound::Editor::FDocumentClipboardUtils::ProcessPastedInputNodes::__anonceeabc800202(const TPair<FGuid, FMetasoundFrontendLiteral>& Pair)
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — []
104 Возвращает FMetasoundFrontendClassInputDefault(Pair.Key, Pair.Value)
```

<a id="sym-677356"></a>

## Metasound::Editor::FDocumentClipboardUtils::ProcessPastedOutputNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorDocumentClipboardUtils.cpp, строка 162 · function

```
void Metasound::Editor::FDocumentClipboardUtils::ProcessPastedOutputNodes(FMetaSoundFrontendDocumentBuilder & Builder,FMetasoundAssetBase & OutAsset,TArray<UMetasoundEditorGraphNode * > & OutPastedNodes,FDocumentPasteNotifications & OutNotifications)
```

AST · строки 162–251

```
164 Объявляет — using namespace Frontend;
165 Объявляет — using namespace Engine;
166 Объявляет — UMetasoundEditorGraph& Graph = *CastChecked<UMetasoundEditorGraph>(&OutAsset.GetGraphChecked());
167 Цикл — for (int32 Index = OutPastedNodes.Num() - 1; Index >= 0; --Index)
169   Объявляет — UMetasoundEditorGraphOutputNode* OutputNode = Cast<UMetasoundEditorGraphOutputNode>(OutPastedNodes[Index]);
170   Если (!OutputNode)
172     Переходит к следующей итерации — continue;
175   Вызывает OutputNode->CreateNewGuid()
177   Если (OutputNode->Output && Graph.ContainsOutput(*OutputNode->Output))
179     Объявляет — auto IsOtherMatchingNode = [&OutputNode](const TObjectPtr<UEdGraphNode>& EdNode) { if (OutputNode != EdNode.Get()) { if (UMetasoundEditorGraphOutputNode* OtherOutputNode = Cast<UMetasoundEditorGraphOutputNode>(EdNode)) { return OutputNode->GetNodeID() == OtherOutputNode->GetNodeID(); } } return false; };
192     Если (Graph.Nodes.ContainsByPredicate(IsOtherMatchingNode))
194       Записывает в OutNotifications.bPastedNodesAddMultipleOutputNodes значение true
195       Вызывает Graph.RemoveNode(OutputNode)
196       Вызывает OutPastedNodes.RemoveAtSwap(Index, 1, EAllowShrinking::No)
199   Иначе
202     Объявляет — const FMetasoundEditorGraphVertexNodeBreadcrumb& Breadcrumb = OutputNode->GetBreadcrumb();
204     Объявляет — FDataTypeRegistryInfo Info;
205     Если (IDataTypeRegistry::Get().GetDataTypeInfo(Breadcrumb.DataType, Info))
207       Объявляет — FCreateNodeVertexParams VertexParams;
208       Записывает в VertexParams.DataType значение Breadcrumb.DataType
209       Записывает в VertexParams.AccessType значение Breadcrumb.AccessType
211       Объявляет — FMetasoundFrontendClassOutput ClassOutput = FGraphBuilder::CreateUniqueClassOutput(*OutAsset.GetOwningAsset(), VertexParams, &Breadcrumb.MemberName);
212       Записывает в ClassOutput.Metadata значение Breadcrumb.VertexMetadata
214       Если (const FMetasoundFrontendNode* NewNode = Builder.AddGraphOutput(ClassOutput))
216         Объявляет — UMetasoundEditorGraphOutput* Output = Graph.FindOrAddOutput(NewNode->GetID());
217         Если (Output)
219           Если (Breadcrumb.MemberMetadataPath.IsSet())
221             Объявляет — UObject* MemberMetadata = Breadcrumb.MemberMetadataPath->TryLoad();
222             Если (UMetasoundEditorGraphMemberDefaultLiteral* DefaultLiteral = Cast<UMetasoundEditorGraphMemberDefaultLiteral>(MemberMetadata))
224               Вызывает Builder.ClearMemberMetadata(ClassOutput.NodeID)
225               Объявляет — UMetaSoundEditorSubsystem& MetaSoundEditorSubsystem = UMetaSoundEditorSubsystem::GetChecked();
226               Объявляет — TSubclassOf<UMetasoundEditorGraphMemberDefaultLiteral> LiteralClass = MetaSoundEditorSubsystem.GetLiteralClassForType(Breadcrumb.DataType);
227               Вызывает MetaSoundEditorSubsystem.BindMemberMetadata(Builder, *Output, LiteralClass, DefaultLiteral)
233           Объявляет — TArray<FGuid> NodeLocationGuids;
234           Вызывает NewNode->Style.Display.Locations.GetKeys(NodeLocationGuids)
235           Если (!NodeLocationGuids.IsEmpty())
237             Вызывает Builder.RemoveNodeLocation(NewNode->GetID())
240           Записывает в OutputNode->Output значение Output
242         Иначе
244           Вызывает Graph.RemoveNode(OutputNode)
245           Вызывает OutPastedNodes.RemoveAtSwap(Index, 1, EAllowShrinking::No)
```

<a id="sym-677357"></a>

## Metasound::Editor::FDocumentClipboardUtils::ProcessPastedOutputNodes::__anonceeabc800302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorDocumentClipboardUtils.cpp, строка 180 · function

```
Metasound::Editor::FDocumentClipboardUtils::ProcessPastedOutputNodes::__anonceeabc800302(const TObjectPtr<UEdGraphNode>& EdNode)
```

Лямбда AST · строки 180–189

```
179 Захват лямбды — [&OutputNode]
181 Если (OutputNode != EdNode.Get())
183   Если (UMetasoundEditorGraphOutputNode* OtherOutputNode = Cast<UMetasoundEditorGraphOutputNode>(EdNode))
185     Возвращает OutputNode->GetNodeID() == OtherOutputNode->GetNodeID()
188 Возвращает false
```

<a id="sym-677358"></a>

## Metasound::Editor::FDocumentClipboardUtils::ProcessPastedVariableNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorDocumentClipboardUtils.cpp, строка 253 · function

```
void Metasound::Editor::FDocumentClipboardUtils::ProcessPastedVariableNodes(FMetasoundAssetBase & OutAsset,TArray<UMetasoundEditorGraphNode * > & OutPastedNodes,FDocumentPasteNotifications & OutNotifications)
```

AST · строки 253–359

```
255 Объявляет — using namespace Frontend;
257 Записывает в OutNotifications.bPastedNodesAddMultipleVariableSetters значение false
259 Объявляет — UMetasoundEditorGraph& Graph = *CastChecked<UMetasoundEditorGraph>(&OutAsset.GetGraphChecked());
260 Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = Graph.GetBuilderChecked().GetBuilder();
261 Объявляет — TMap<FName, TObjectPtr<UMetasoundEditorGraphVariable>> MappedGeneratedVariableNames;
262 Вызывает Graph.IterateVariables([&MappedGeneratedVariableNames](UMetasoundEditorGraphVariable& Variable) { MappedGeneratedVariableNames.Add(Variable.GetMemberName(), &Variable); })
267 Цикл — for (int32 Index = OutPastedNodes.Num() - 1; Index >= 0; --Index)
269   Объявляет — UMetasoundEditorGraphVariableNode* VariableNode = Cast<UMetasoundEditorGraphVariableNode>(OutPastedNodes[Index]);
270   Если (!VariableNode)
272     Переходит к следующей итерации — continue;
275   Вызывает VariableNode->CreateNewGuid()
277   Объявляет — TObjectPtr<UMetasoundEditorGraphVariable>& Variable = VariableNode->Variable;
278   Объявляет — const FMetasoundEditorGraphMemberNodeBreadcrumb PastedBreadcrumb = VariableNode->Breadcrumb;
279   Если (!Variable || !Graph.ContainsVariable(*Variable) || Variable->GetFrontendVariable() == nullptr)
281     Объявляет — const FName BaseName = PastedBreadcrumb.MemberName;
282     Объявляет — TObjectPtr<UMetasoundEditorGraphVariable> CachedVariable = MappedGeneratedVariableNames.FindRef(BaseName);
283     Объявляет — const FMetasoundFrontendVariable* FrontendVariable = nullptr;
284     Если (CachedVariable)
286       Записывает в FrontendVariable значение CachedVariable->GetFrontendVariable()
289     Если (FrontendVariable && FrontendVariable->TypeName == PastedBreadcrumb.DataType)
291       Записывает в Variable значение CachedVariable
293     Иначе
295       Объявляет — const FMetasoundFrontendLiteral* Literal = PastedBreadcrumb.DefaultLiterals.Find(Frontend::DefaultPageID);
296       Объявляет — const FName VariableName = DocBuilder.GenerateUniqueVariableName(BaseName.ToString());
297       Записывает в FrontendVariable значение DocBuilder.AddGraphVariable( VariableName, PastedBreadcrumb.DataType, Literal, &PastedBreadcrumb.VertexMetadata.GetDisplayName(), &PastedBreadcrumb.VertexMetadata.GetDescription() )
305       Записывает в Variable значение Graph.FindOrAddVariable(FrontendVariable->Name)
306       Вызывает check(Variable)
308       Вызывает VariableNode->CacheBreadcrumb()
309       Вызывает MappedGeneratedVariableNames.Add(BaseName, Variable)
313   Объявляет — const FMetasoundFrontendVariable* FrontendVariable = Variable->GetFrontendVariable();
314   Если (ensure(FrontendVariable))
318     Объявляет — const FNodeClassName NodeClassName = PastedBreadcrumb.ClassName.ToNodeClassName();
319     Объявляет — const bool bMatchesMutatorNodeID = VariableNode->GetNodeID() == FrontendVariable->MutatorNodeID;
320     Объявляет — bool bIsDuplicateMutatorNode = false;
321     Если (const FMetasoundFrontendNode* MutatorNode = DocBuilder.FindNode(FrontendVariable->MutatorNodeID))
323       Объявляет — const FMetasoundFrontendClass* MutatorClass = DocBuilder.FindDependency(MutatorNode->ClassID);
324       Вызывает check(MutatorClass)
325       Записывает в bIsDuplicateMutatorNode значение MutatorClass->Metadata.GetClassName() == NodeClassName
327     Если (bMatchesMutatorNodeID || bIsDuplicateMutatorNode)
329       Записывает в OutNotifications.bPastedNodesAddMultipleVariableSetters значение true
330       Вызывает OutPastedNodes.RemoveAtSwap(Index, 1, EAllowShrinking::No)
331       Вызывает Graph.RemoveNode(VariableNode)
333     Иначе
336       Объявляет — FMetasoundFrontendClass FrontendClass;
337       Объявляет — bool bDidFindClassWithName = ISearchEngine::Get().FindClassWithHighestVersion(NodeClassName, FrontendClass);
338       Если (ensure(bDidFindClassWithName))
340         Если (const FMetasoundFrontendNode* NewNode = DocBuilder.AddGraphVariableNode(FrontendVariable->Name, FrontendClass.Metadata.GetType()))
342           Вызывает VariableNode->SetNodeID(NewNode->GetID())
343           Вызывает VariableNode->CacheBreadcrumb()
345         Иначе
347           Вызывает OutPastedNodes.RemoveAtSwap(Index, 1, EAllowShrinking::No)
348           Вызывает Graph.RemoveNode(VariableNode)
353   Иначе
355     Вызывает OutPastedNodes.RemoveAtSwap(Index, 1, EAllowShrinking::No)
356     Вызывает Graph.RemoveNode(VariableNode)
```

<a id="sym-677359"></a>

## Metasound::Editor::FDocumentClipboardUtils::ProcessPastedVariableNodes::__anonceeabc800402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorDocumentClipboardUtils.cpp, строка 263 · function

```
Metasound::Editor::FDocumentClipboardUtils::ProcessPastedVariableNodes::__anonceeabc800402(UMetasoundEditorGraphVariable& Variable)
```

Лямбда AST · строки 263–265

```
262 Захват лямбды — [&MappedGeneratedVariableNames]
264 Вызывает MappedGeneratedVariableNames.Add(Variable.GetMemberName(), &Variable)
```

<a id="sym-677360"></a>

## Metasound::Editor::FDocumentClipboardUtils::ProcessPastedExternalNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorDocumentClipboardUtils.cpp, строка 361 · function

```
void Metasound::Editor::FDocumentClipboardUtils::ProcessPastedExternalNodes(FMetaSoundFrontendDocumentBuilder & Builder,FMetasoundAssetBase & OutAsset,TArray<UMetasoundEditorGraphNode * > & OutPastedNodes,FDocumentPasteNotifications & OutNotifications)
```

AST · строки 361–492

```
363 Объявляет — using namespace Engine;
364 Объявляет — using namespace Frontend;
366 Записывает в OutNotifications.bPastedNodesCreateLoop значение false
368 Объявляет — UMetasoundEditorGraph& Graph = *CastChecked<UMetasoundEditorGraph>(&OutAsset.GetGraphChecked());
369 Цикл — for (int32 Index = OutPastedNodes.Num() - 1; Index >= 0; --Index)
371   Объявляет — UMetasoundEditorGraphExternalNode* ExternalNode = Cast<UMetasoundEditorGraphExternalNode>(OutPastedNodes[Index]);
372   Если (!ExternalNode)
374     Переходит к следующей итерации — continue;
377   Вызывает ExternalNode->CreateNewGuid()
378   Объявляет — FMetasoundFrontendClassMetadata LookupMetadata;
379   Объявляет — const FMetasoundEditorGraphNodeBreadcrumb& Breadcrumb = ExternalNode->GetBreadcrumb();
380   Вызывает LookupMetadata.SetClassName(Breadcrumb.ClassName)
381   Вызывает LookupMetadata.SetType(EMetasoundFrontendClassType::External)
382   Объявляет — const FNodeRegistryKey PastedRegistryKey(LookupMetadata);
383   Объявляет — UObject& MetaSound = *OutAsset.GetOwningAsset();
385   Если (const FMetasoundAssetBase* Asset = IMetaSoundAssetManager::GetChecked().FindAsset(PastedRegistryKey))
387     Если (OutAsset.AddingReferenceCausesLoop(*Asset))
389       Объявляет — FMetasoundFrontendClass MetaSoundClass;
390       Вызывает FMetasoundFrontendRegistryContainer::Get()->FindFrontendClassFromRegistered(PastedRegistryKey, MetaSoundClass)
391       Объявляет — FString FriendlyClassName = MetaSoundClass.Metadata.GetDisplayName().ToString();
392       Если (FriendlyClassName.IsEmpty())
394         Записывает в FriendlyClassName значение MetaSoundClass.Metadata.GetClassName().ToString()
396       Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to paste node with class '%ls'.  Class would introduce cyclic asset dependency.", *FriendlyClassName)
397       Записывает в OutNotifications.bPastedNodesCreateLoop значение true
398       Вызывает OutPastedNodes.RemoveAtSwap(Index, 1, EAllowShrinking::No)
399       Вызывает Graph.RemoveNode(ExternalNode)
401     Иначе
403       Объявляет — FMetaSoundClassInfo ClassInfo;
404       Если (ISearchEngine::Get().FindRegisteredClass(Breadcrumb.ClassName, Breadcrumb.Version.Major, ClassInfo))
406         Если (EnumHasAnyFlags(ClassInfo.AccessFlags, EMetasoundFrontendClassAccessFlags::Referenceable))
408           Объявляет — const FMetasoundFrontendNode* NewNode = Builder.AddNodeByClassName(Breadcrumb.ClassName, Breadcrumb.Version.Major);
409           Если (NewNode)
411             Объявляет — const FGuid& NewNodeID = NewNode->GetID();
412             Записывает в ExternalNode->NodeID значение NewNodeID
413             Вызывает Builder.SetNodeConfiguration(NewNodeID, Breadcrumb.NodeConfiguration)
415           Иначе
417             Вызывает OutPastedNodes.RemoveAtSwap(Index, 1, EAllowShrinking::No)
418             Вызывает Graph.RemoveNode(ExternalNode)
421         Иначе
423           Вызывает OutPastedNodes.RemoveAtSwap(Index, 1, EAllowShrinking::No)
424           Вызывает Graph.RemoveNode(ExternalNode)
425           Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to add new node by name of class '%ls': Class access flag '%ls' not set.", *Breadcrumb.ClassName.ToString(), *LexToString(EMetasoundFrontendClassAccessFlags::Referenceable))
430       Иначе
432         Вызывает OutPastedNodes.RemoveAtSwap(Index, 1, EAllowShrinking::No)
433         Вызывает Graph.RemoveNode(ExternalNode)
434         Вызывает UE_LOGF(LogMetaSound, Error, "Failed to add new node by class name '%ls' and major version '%d': Class not found", *Breadcrumb.ClassName.ToString(), Breadcrumb.Version.Major)
438   Иначе
440     Если (const INodeTemplate* Template = INodeTemplateRegistry::Get().FindTemplate(Breadcrumb.ClassName))
442       Объявляет — const FNodeTemplateGenerateInterfaceParams TemplateParams = Breadcrumb.TemplateParams.IsSet() ? *Breadcrumb.TemplateParams : FNodeTemplateGenerateInterfaceParams();
443       Объявляет — const FMetasoundFrontendNode* TemplateNode = Builder.AddNodeByTemplate(*Template, TemplateParams);
444       Если (TemplateNode)
446         Записывает в ExternalNode->NodeID значение TemplateNode->GetID()
448       Иначе
450         Вызывает OutPastedNodes.RemoveAtSwap(Index, 1, EAllowShrinking::No)
451         Вызывает Graph.RemoveNode(ExternalNode)
454     Иначе
456       Объявляет — FMetaSoundClassInfo ClassInfo;
457       Если (ISearchEngine::Get().FindRegisteredClass(Breadcrumb.ClassName, Breadcrumb.Version.Major, ClassInfo))
459         Если (EnumHasAnyFlags(ClassInfo.AccessFlags, EMetasoundFrontendClassAccessFlags::Referenceable))
461           Объявляет — const FMetasoundFrontendNode* NewNode = Builder.AddNodeByClassName(Breadcrumb.ClassName, Breadcrumb.Version.Major);
462           Если (NewNode)
464             Объявляет — const FGuid& NewNodeID = NewNode->GetID();
465             Записывает в ExternalNode->NodeID значение NewNodeID
466             Вызывает Builder.SetNodeConfiguration(NewNodeID, Breadcrumb.NodeConfiguration)
468           Иначе
470             Вызывает OutPastedNodes.RemoveAtSwap(Index, 1, EAllowShrinking::No)
471             Вызывает Graph.RemoveNode(ExternalNode)
474         Иначе
476           Вызывает OutPastedNodes.RemoveAtSwap(Index, 1, EAllowShrinking::No)
477           Вызывает Graph.RemoveNode(ExternalNode)
478           Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to add new node by name of class '%ls': Class access flag '%ls' not set.", *Breadcrumb.ClassName.ToString(), *LexToString(EMetasoundFrontendClassAccessFlags::Referenceable))
483       Иначе
485         Вызывает OutPastedNodes.RemoveAtSwap(Index, 1, EAllowShrinking::No)
486         Вызывает Graph.RemoveNode(ExternalNode)
487         Вызывает UE_LOGF(LogMetaSound, Warning, "Cannot add pasted node with class '%ls': Node class not found", *Breadcrumb.ClassName.ToString())
```

<a id="sym-677361"></a>

## Metasound::Editor::FDocumentClipboardUtils::ProcessPastedCommentNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorDocumentClipboardUtils.cpp, строка 494 · function

```
void Metasound::Editor::FDocumentClipboardUtils::ProcessPastedCommentNodes(FMetaSoundFrontendDocumentBuilder & Builder,FMetasoundAssetBase & OutAsset,const TArrayView<UMetasoundEditorGraphCommentNode * > CommentNodes)
```

AST · строки 494–511

```
496 Объявляет — using namespace Engine;
497 Объявляет — using namespace Frontend;
499 Объявляет — UMetasoundEditorGraph& Graph = *CastChecked<UMetasoundEditorGraph>(&OutAsset.GetGraphChecked());
501 Перебор — for (UMetasoundEditorGraphCommentNode* CommentNode : CommentNodes)
504   Вызывает CommentNode->CreateNewGuid()
505   Вызывает CommentNode->SetCommentID(CommentNode->NodeGuid)
508   Объявляет — FMetaSoundFrontendGraphComment& NewComment = Builder.FindOrAddGraphComment(CommentNode->GetCommentID());
509   Вызывает UMetasoundEditorGraphCommentNode::ConvertToFrontendComment(*CommentNode, NewComment)
```

<a id="sym-677362"></a>

## Metasound::Editor::FDocumentClipboardUtils::ProcessPastedNodePositions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorDocumentClipboardUtils.cpp, строка 513 · function

```
void Metasound::Editor::FDocumentClipboardUtils::ProcessPastedNodePositions(FMetaSoundFrontendDocumentBuilder & OutBuilder,const FVector2D & InLocation,TArray<UMetasoundEditorGraphNode * > & OutPastedNodes,const TArrayView<UMetasoundEditorGraphCommentNode * > CommentNodes)
```

AST · строки 513–558

```
515 Объявляет — using namespace Frontend;
518 Объявляет — FVector2D AvgNodePosition = FVector2D::ZeroVector;
519 Перебор — for (UEdGraphNode* Node : OutPastedNodes)
521   Обновляет AvgNodePosition.X операцией += с Node->NodePosX
522   Обновляет AvgNodePosition.Y операцией += с Node->NodePosY
524 Перебор — for (UEdGraphNode* Node : CommentNodes)
526   Обновляет AvgNodePosition.X операцией += с Node->NodePosX
527   Обновляет AvgNodePosition.Y операцией += с Node->NodePosY
530 Если (!OutPastedNodes.IsEmpty())
532   Объявляет — float InvNumNodes = 1.0f / (OutPastedNodes.Num() + CommentNodes.Num());
533   Обновляет AvgNodePosition.X операцией *= с InvNumNodes
534   Обновляет AvgNodePosition.Y операцией *= с InvNumNodes
538 Перебор — for (UEdGraphNode* GraphNode : OutPastedNodes)
540   Записывает в GraphNode->NodePosX значение (GraphNode->NodePosX - AvgNodePosition.X) + InLocation.X
541   Записывает в GraphNode->NodePosY значение (GraphNode->NodePosY - AvgNodePosition.Y) + InLocation.Y
543   Вызывает GraphNode->SnapToGrid(SNodePanel::GetSnapGridSize())
544   Если (UMetasoundEditorGraphNode* MetasoundGraphNode = Cast<UMetasoundEditorGraphNode>(GraphNode))
546     Объявляет — const FVector2D NewNodeLocation = FVector2D(GraphNode->NodePosX, GraphNode->NodePosY);
547     Вызывает OutBuilder.SetNodeLocation(MetasoundGraphNode->GetNodeID(), NewNodeLocation, &MetasoundGraphNode->NodeGuid)
552 Перебор — for (UMetasoundEditorGraphCommentNode* CommentNode : CommentNodes)
554   Записывает в CommentNode->NodePosX значение (CommentNode->NodePosX - AvgNodePosition.X) + InLocation.X
555   Записывает в CommentNode->NodePosY значение (CommentNode->NodePosY - AvgNodePosition.Y) + InLocation.Y
556   Вызывает CommentNode->UpdateFrontendNodeLocation()
```

<a id="sym-677363"></a>

## Metasound::Editor::FDocumentClipboardUtils::ProcessPastedNodeConnections

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorDocumentClipboardUtils.cpp, строка 560 · function

```
void Metasound::Editor::FDocumentClipboardUtils::ProcessPastedNodeConnections(FMetasoundAssetBase & OutAsset,TArray<UMetasoundEditorGraphNode * > & OutPastedNodes)
```

AST · строки 560–604

```
562 Объявляет — using namespace Frontend;
564 Перебор — for (UEdGraphNode* GraphNode : OutPastedNodes)
566   Перебор — for (UEdGraphPin* Pin : GraphNode->Pins)
568     Если (Pin->Direction != EGPD_Input)
570       Переходит к следующей итерации — continue;
573     Объявляет — FInputHandle InputHandle = FGraphBuilder::GetInputHandleFromPin(Pin);
574     Если (InputHandle->IsValid() && InputHandle->GetDataType() != GetMetasoundDataTypeName<FTrigger>())
576       Объявляет — FMetasoundFrontendLiteral LiteralValue;
577       Если (FGraphBuilder::GetPinLiteral(*Pin, LiteralValue))
579         Если (const FMetasoundFrontendLiteral* ClassDefault = InputHandle->GetClassDefaultLiteral())
583           Если (!LiteralValue.IsEqual(*ClassDefault))
585             Вызывает InputHandle->SetLiteral(LiteralValue)
588         Иначе
590           Вызывает InputHandle->SetLiteral(LiteralValue)
595     Перебор — for (UEdGraphPin* LinkedPin : Pin->LinkedTo)
597       Если (UMetasoundEditorGraphNode* Node = Cast<UMetasoundEditorGraphNode>(LinkedPin->GetOwningNode()))
599         Вызывает FGraphBuilder::ConnectNodes(*Pin, *LinkedPin, false /* bConnectEdPins */)
```

<a id="sym-677364"></a>

## Metasound::Editor::FDocumentClipboardUtils::PasteClipboardString

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorDocumentClipboardUtils.cpp, строка 606 · function

```
TArray<UEdGraphNode * > Metasound::Editor::FDocumentClipboardUtils::PasteClipboardString(const FText & InTransactionText,const FString & InClipboardString,const FVector2D & InLocation,UObject & OutMetaSound,FDocumentPasteNotifications & OutNotifications)
```

AST · строки 606–651

```
608 Объявляет — using namespace Metasound::Engine;
610 Объявляет — FMetasoundAssetBase* Asset = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(&OutMetaSound);
611 Вызывает check(Asset)
613 Объявляет — const FScopedTransaction Transaction(InTransactionText);
615 Вызывает OutMetaSound.Modify()
616 Вызывает Asset->GetGraphChecked().Modify()
618 Объявляет — TArray<UMetasoundEditorGraphCommentNode*> PastedCommentNodes;
619 Объявляет — TArray<UMetasoundEditorGraphNode*> PastedGraphNodes;
621 Объявляет — TSet<UEdGraphNode*> PastedNodeSet;
622 Вызывает FEdGraphUtilities::ImportNodesFromText(Asset->GetGraph(), InClipboardString, PastedNodeSet)
624 Объявляет — auto CastToMetaSoundNode = [](UEdGraphNode* Node) { return Cast<UMetasoundEditorGraphNode>(Node); };
625 Вызывает Algo::TransformIf(PastedNodeSet, PastedGraphNodes, CastToMetaSoundNode, CastToMetaSoundNode)
627 Объявляет — auto CastToCommentNode = [](UEdGraphNode* Node) { return Cast<UMetasoundEditorGraphCommentNode>(Node); };
628 Вызывает Algo::TransformIf(PastedNodeSet, PastedCommentNodes, CastToCommentNode, CastToCommentNode)
631 Объявляет — TArray<UEdGraphNode*> PastedNodes;
632 Если (PastedGraphNodes.IsEmpty() && PastedCommentNodes.IsEmpty())
634   Возвращает PastedNodes
637 Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(Asset->GetOwningAsset());
639 Вызывает ProcessPastedCommentNodes(Builder, *Asset, PastedCommentNodes)
640 Вызывает ProcessPastedInputNodes(Builder, *Asset, PastedGraphNodes)
641 Вызывает ProcessPastedOutputNodes(Builder, *Asset, PastedGraphNodes, OutNotifications)
642 Вызывает ProcessPastedVariableNodes(*Asset, PastedGraphNodes, OutNotifications)
643 Вызывает ProcessPastedExternalNodes(Builder, *Asset, PastedGraphNodes, OutNotifications)
644 Вызывает ProcessPastedNodePositions(Builder, InLocation, PastedGraphNodes, PastedCommentNodes)
645 Вызывает ProcessPastedNodeConnections(*Asset, PastedGraphNodes)
647 Вызывает PastedNodes.Append(MoveTemp(PastedGraphNodes))
648 Вызывает PastedNodes.Append(MoveTemp(PastedCommentNodes))
650 Возвращает PastedNodes
```

<a id="sym-677365"></a>

## Metasound::Editor::FDocumentClipboardUtils::PasteClipboardString::__anonceeabc800502

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorDocumentClipboardUtils.cpp, строка 624 · function

```
Metasound::Editor::FDocumentClipboardUtils::PasteClipboardString::__anonceeabc800502(UEdGraphNode* Node)
```

Лямбда AST · строки 624–624

```
624 Захват лямбды — []
624 Возвращает Cast<UMetasoundEditorGraphNode>(Node)
```

<a id="sym-677366"></a>

## Metasound::Editor::FDocumentClipboardUtils::PasteClipboardString::__anonceeabc800602

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorDocumentClipboardUtils.cpp, строка 627 · function

```
Metasound::Editor::FDocumentClipboardUtils::PasteClipboardString::__anonceeabc800602(UEdGraphNode* Node)
```

Лямбда AST · строки 627–627

```
627 Захват лямбды — []
627 Возвращает Cast<UMetasoundEditorGraphCommentNode>(Node)
```

<a id="sym-677367"></a>

## Metasound::Editor::FDocumentClipboardUtils::CopyMemberToClipboard

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorDocumentClipboardUtils.cpp, строка 653 · function

```
void Metasound::Editor::FDocumentClipboardUtils::CopyMemberToClipboard(UMetasoundEditorGraphMember * Content)
```

AST · строки 653–663

```
656 Вызывает UnMarkAllObjects(EObjectMark(OBJECTMARK_TagExp | OBJECTMARK_TagImp))
659 Объявляет — FStringOutputDevice Archive;
660 Объявляет — const FExportObjectInnerContext Context;
661 Вызывает UExporter::ExportToOutputDevice(&Context, Content, nullptr, Archive, TEXT("copy"), 0, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited, false, Content->GetOuter())
662 Вызывает FPlatformApplicationMisc::ClipboardCopy(*Archive)
```

<a id="sym-677368"></a>

## Metasound::Editor::FDocumentClipboardUtils::CopySelectionToLayer

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorDocumentClipboardUtils.cpp, строка 665 · function

```
FMetasoundFrontendGraphLayer Metasound::Editor::FDocumentClipboardUtils::CopySelectionToLayer(const FMetaSoundFrontendDocumentBuilder & Builder,const FGraphPanelSelectionSet & Selection)
```

AST · строки 665–800

```
667 Объявляет — using namespace Engine;
668 Объявляет — using namespace Frontend;
670 Объявляет — FMetasoundFrontendGraphLayer Layer;
671 Записывает в Layer.Graph.PageID значение Builder.GetBuildPageID()
673 Объявляет — TSet<FGuid> NodeIDs;
674 Объявляет — TSet<FGuid> AddedVariableIDs;
675 Объявляет — TMap<FGuid, FMetasoundFrontendClass> DependenciesToAdd;
676 Перебор — for (UObject* Object : Selection)
678   Если (UMetasoundEditorGraphExternalNode* ExternalNode = Cast<UMetasoundEditorGraphExternalNode>(Object))
680     Объявляет — const FMetasoundFrontendNode& FrontendNode = ExternalNode->GetFrontendNodeChecked();
681     Если (const FMetasoundFrontendClass* Dependency = Builder.FindDependency(FrontendNode.ClassID))
683       Вызывает Layer.Graph.Nodes.Add(FrontendNode)
684       Вызывает NodeIDs.Add(FrontendNode.GetID())
685       Вызывает DependenciesToAdd.Add(Dependency->ID, *Dependency)
688   Иначе
688     Если (const UMetasoundEditorGraphInputNode* EdInputNode = Cast<UMetasoundEditorGraphInputNode>(Object))
690       Если (const UMetasoundEditorGraphInput* EdInput = EdInputNode->Input)
692         Объявляет — const FMetasoundFrontendNode& TemplateNode = EdInputNode->GetFrontendNodeChecked();
694         Если (const FMetasoundFrontendNode* InputNode = Builder.FindNode(EdInput->NodeID))
696           Если (const FMetasoundFrontendClassInput* FrontendInput = Builder.FindGraphInput(EdInput->GetMemberName()))
698             Объявляет — const FMetasoundFrontendClass* TemplateDependency = Builder.FindDependency(TemplateNode.ClassID);
699             Объявляет — const FMetasoundFrontendClass* InputDependency = Builder.FindDependency(InputNode->ClassID);
701             Если (TemplateDependency && InputDependency)
703               Вызывает Layer.Graph.Nodes.Add(TemplateNode)
704               Вызывает NodeIDs.Add(TemplateNode.GetID())
706               Вызывает DependenciesToAdd.Add(TemplateDependency->ID, *TemplateDependency)
707               Вызывает DependenciesToAdd.Add(InputDependency->ID, *InputDependency)
709               Если (!NodeIDs.Contains(InputNode->GetID()))
711                 Вызывает Layer.Graph.Nodes.Add(*InputNode)
712                 Вызывает NodeIDs.Add(InputNode->GetID())
713                 Вызывает Layer.Inputs.Add(*FrontendInput)
721     Иначе
721       Если (const UMetasoundEditorGraphOutputNode* OutputNode = Cast<UMetasoundEditorGraphOutputNode>(Object))
723         Объявляет — const FMetasoundFrontendNode& FrontendNode = OutputNode->GetFrontendNodeChecked();
724         Если (const FMetasoundFrontendClass* Dependency = Builder.FindDependency(FrontendNode.ClassID))
726           Вызывает Layer.Graph.Nodes.Add(FrontendNode)
727           Вызывает NodeIDs.Add(FrontendNode.GetID())
728           Вызывает DependenciesToAdd.Add(Dependency->ID, *Dependency)
730           Если (UMetasoundEditorGraphOutput* Output = OutputNode->Output)
732             Если (const FMetasoundFrontendClassOutput* FrontendOutput = Builder.FindGraphOutput(Output->GetMemberName()))
734               Вызывает Layer.Outputs.Add(*FrontendOutput)
739       Иначе
739         Если (const UMetasoundEditorGraphVariableNode* VariableNode = Cast<UMetasoundEditorGraphVariableNode>(Object))
741           Объявляет — const FGuid VariableNodeID = VariableNode->GetNodeID();
742           Если (const FMetasoundFrontendNode* FrontendNode = Builder.FindNode(VariableNodeID))
744             Если (const FMetasoundFrontendClass* Dependency = Builder.FindDependency(FrontendNode->ClassID))
746               Вызывает Layer.Graph.Nodes.Add(*FrontendNode)
747               Вызывает NodeIDs.Add(FrontendNode->GetID())
748               Вызывает DependenciesToAdd.Add(Dependency->ID, *Dependency)
751               Если (const FMetasoundFrontendVariable* Variable = Builder.FindGraphVariableByNodeID(VariableNodeID))
753                 Если (!AddedVariableIDs.Contains(Variable->ID))
755                   Вызывает AddedVariableIDs.Add(Variable->ID)
756                   Вызывает Layer.Graph.Variables.Add(*Variable)
759                   Если (Variable->VariableNodeID.IsValid() && !NodeIDs.Contains(Variable->VariableNodeID))
761                     Если (const FMetasoundFrontendNode* VarNode = Builder.FindNode(Variable->VariableNodeID))
763                       Вызывает Layer.Graph.Nodes.Add(*VarNode)
764                       Вызывает NodeIDs.Add(VarNode->GetID())
765                       Если (const FMetasoundFrontendClass* VarDep = Builder.FindDependency(VarNode->ClassID))
767                         Вызывает DependenciesToAdd.Add(VarDep->ID, *VarDep)
778 Перебор — for (const UObject* Object : Selection)
780   Если (const UMetasoundEditorGraphNode* EditorNode = Cast<const UMetasoundEditorGraphNode>(Object))
782     Объявляет — const FMetasoundFrontendNode& FrontendNode = EditorNode->GetFrontendNodeChecked();
783     Перебор — for (const FMetasoundFrontendVertex& Vertex : FrontendNode.Interface.Inputs)
785       Объявляет — const FMetasoundFrontendNode* OutputNode = nullptr;
786       Если (const FMetasoundFrontendVertex* Output = Builder.FindNodeOutputConnectedToNodeInput(EditorNode->GetNodeID(), Vertex.VertexID, &OutputNode))
788         Вызывает check(OutputNode)
789         Если (NodeIDs.Contains(OutputNode->GetID()))
791           Вызывает Layer.Graph.Edges.Add(FMetasoundFrontendEdge { OutputNode->GetID(), Output->VertexID, FrontendNode.GetID(), Vertex.VertexID })
798 Вызывает DependenciesToAdd.GenerateValueArray(Layer.Dependencies)
799 Возвращает Layer
```

<a id="sym-677369"></a>

## Metasound::Editor::FDocumentClipboardUtils::GetMemberFromClipboard

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorDocumentClipboardUtils.cpp, строка 802 · function

```
const UMetasoundEditorGraphMember * Metasound::Editor::FDocumentClipboardUtils::GetMemberFromClipboard()
```

AST · строки 802–818

```
804 Объявляет — using namespace DocumentClipboardUtilsPrivate;
807 Объявляет — FString ClipboardText;
808 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
810 Объявляет — FMemberClipboardObjectTextFactory Factory;
811 Если (Factory.CanCreateObjectsFromText(ClipboardText))
813   Вызывает Factory.ProcessBuffer(GetTransientPackage(), RF_Transactional, ClipboardText)
814   Возвращает Factory.Member
817 Возвращает nullptr
```

<a id="sym-677370"></a>

## Metasound::Editor::FDocumentClipboardUtils::CanImportMemberFromText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorDocumentClipboardUtils.cpp, строка 820 · function

```
const bool Metasound::Editor::FDocumentClipboardUtils::CanImportMemberFromText(const FString & TextToImport)
```

AST · строки 820–824

```
822 Объявляет — using namespace DocumentClipboardUtilsPrivate;
823 Возвращает FMemberClipboardObjectTextFactory().CanCreateObjectsFromText(TextToImport)
```

<a id="sym-677371"></a>

## Metasound::Editor::FDocumentClipboardUtils::PasteClipboardString

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorDocumentClipboardUtils.h, строка 31 · prototype

```
TArray<UEdGraphNode * > Metasound::Editor::FDocumentClipboardUtils::PasteClipboardString(const FText & InTransactionText,const FString & InClipboardString,const FVector2D & InLocation,UObject & OutMetaSound,FDocumentPasteNotifications & OutNotifications)
```

[Разбор связанной реализации](symbols-0678.md#sym-677364)

<a id="sym-677372"></a>

## Metasound::Editor::FDocumentClipboardUtils::CopyMemberToClipboard

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorDocumentClipboardUtils.h, строка 34 · prototype

```
void Metasound::Editor::FDocumentClipboardUtils::CopyMemberToClipboard(class UMetasoundEditorGraphMember * Content)
```

[Разбор связанной реализации](symbols-0678.md#sym-677367)

Комментарий исходника

```
Copy MetasoundMember to Clipboard
```

<a id="sym-677373"></a>

## Metasound::Editor::FDocumentClipboardUtils::CopySelectionToLayer

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorDocumentClipboardUtils.h, строка 36 · prototype

```
FMetasoundFrontendGraphLayer Metasound::Editor::FDocumentClipboardUtils::CopySelectionToLayer(const FMetaSoundFrontendDocumentBuilder & Builder,const FGraphPanelSelectionSet & Selection)
```

[Разбор связанной реализации](symbols-0678.md#sym-677368)

<a id="sym-677374"></a>

## Metasound::Editor::FDocumentClipboardUtils::GetMemberFromClipboard

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorDocumentClipboardUtils.h, строка 39 · prototype

```
const UMetasoundEditorGraphMember * Metasound::Editor::FDocumentClipboardUtils::GetMemberFromClipboard()
```

[Разбор связанной реализации](symbols-0678.md#sym-677369)

Комментарий исходника

```
Return MetasoundMember that is in Clipboard, if any
```

<a id="sym-677375"></a>

## Metasound::Editor::FDocumentClipboardUtils::CanImportMemberFromText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorDocumentClipboardUtils.h, строка 42 · prototype

```
const bool Metasound::Editor::FDocumentClipboardUtils::CanImportMemberFromText(const FString & TextToImport)
```

[Разбор связанной реализации](symbols-0678.md#sym-677370)

Комментарий исходника

```
Whether the string can be imported to a MetasoundMember
```

<a id="sym-677376"></a>

## Metasound::Editor::FDocumentClipboardUtils::ProcessPastedCommentNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorDocumentClipboardUtils.h, строка 45 · prototype

```
void Metasound::Editor::FDocumentClipboardUtils::ProcessPastedCommentNodes(FMetaSoundFrontendDocumentBuilder & Builder,FMetasoundAssetBase & OutAsset,const TArrayView<UMetasoundEditorGraphCommentNode * > CommentNodes)
```

[Разбор связанной реализации](symbols-0678.md#sym-677361)

<a id="sym-677377"></a>

## Metasound::Editor::FDocumentClipboardUtils::ProcessPastedExternalNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorDocumentClipboardUtils.h, строка 47 · prototype

```
void Metasound::Editor::FDocumentClipboardUtils::ProcessPastedExternalNodes(FMetaSoundFrontendDocumentBuilder & Builder,FMetasoundAssetBase & OutAsset,TArray<UMetasoundEditorGraphNode * > & OutPastedNodes,FDocumentPasteNotifications & OutNotifications)
```

[Разбор связанной реализации](symbols-0678.md#sym-677360)

<a id="sym-677378"></a>

## Metasound::Editor::FDocumentClipboardUtils::ProcessPastedInputNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorDocumentClipboardUtils.h, строка 49 · prototype

```
void Metasound::Editor::FDocumentClipboardUtils::ProcessPastedInputNodes(FMetaSoundFrontendDocumentBuilder & Builder,FMetasoundAssetBase & OutAsset,TArray<UMetasoundEditorGraphNode * > & OutPastedNodes)
```

[Разбор связанной реализации](symbols-0678.md#sym-677353)

<a id="sym-677379"></a>

## Metasound::Editor::FDocumentClipboardUtils::ProcessPastedNodePositions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorDocumentClipboardUtils.h, строка 51 · prototype

```
void Metasound::Editor::FDocumentClipboardUtils::ProcessPastedNodePositions(FMetaSoundFrontendDocumentBuilder & OutAsset,const FVector2D & InLocation,TArray<UMetasoundEditorGraphNode * > & OutPastedNodes,const TArrayView<UMetasoundEditorGraphCommentNode * > CommentNodes)
```

[Разбор связанной реализации](symbols-0678.md#sym-677362)

<a id="sym-677380"></a>

## Metasound::Editor::FDocumentClipboardUtils::ProcessPastedNodeConnections

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorDocumentClipboardUtils.h, строка 53 · prototype

```
void Metasound::Editor::FDocumentClipboardUtils::ProcessPastedNodeConnections(FMetasoundAssetBase & OutAsset,TArray<UMetasoundEditorGraphNode * > & OutPastedNodes)
```

[Разбор связанной реализации](symbols-0678.md#sym-677363)

<a id="sym-677381"></a>

## Metasound::Editor::FDocumentClipboardUtils::ProcessPastedOutputNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorDocumentClipboardUtils.h, строка 55 · prototype

```
void Metasound::Editor::FDocumentClipboardUtils::ProcessPastedOutputNodes(FMetaSoundFrontendDocumentBuilder & Builder,FMetasoundAssetBase & OutAsset,TArray<UMetasoundEditorGraphNode * > & OutPastedNodes,FDocumentPasteNotifications & OutNotifications)
```

[Разбор связанной реализации](symbols-0678.md#sym-677356)

<a id="sym-677382"></a>

## Metasound::Editor::FDocumentClipboardUtils::ProcessPastedVariableNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorDocumentClipboardUtils.h, строка 57 · prototype

```
void Metasound::Editor::FDocumentClipboardUtils::ProcessPastedVariableNodes(FMetasoundAssetBase & OutAsset,TArray<UMetasoundEditorGraphNode * > & OutPastedNodes,FDocumentPasteNotifications & OutNotifications)
```

[Разбор связанной реализации](symbols-0678.md#sym-677358)

<a id="sym-677383"></a>

## Metasound::Editor::GraphPrivate::GetUniqueTransientMemberName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 55 · function

```
FName Metasound::Editor::GraphPrivate::GetUniqueTransientMemberName()
```

AST · строки 55–62

```
61 Возвращает *FString::Printf(TEXT("Member_%s"), *FGuid::NewGuid().ToString())
```

<a id="sym-677384"></a>

## Metasound::Editor::GraphPrivate::OnLiteralChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 64 · function

```
void Metasound::Editor::GraphPrivate::OnLiteralChanged(UMetasoundEditorGraphMember & InMember,const FGuid * InPageID,EPropertyChangeType::Type InChangeType)
```

AST · строки 64–91

```
66 Объявляет — constexpr bool bPostTransaction = false;
67 Объявляет — EMetaSoundLiteralChangeType LiteralChangeType = EMetaSoundLiteralChangeType::Set;
68 Если (InChangeType & EPropertyChangeType::ResetToDefault)
70   Записывает в LiteralChangeType значение EMetaSoundLiteralChangeType::Reset
72 Вызывает InMember.UpdateFrontendDefaultLiteral(bPostTransaction, InPageID, LiteralChangeType)
74 Объявляет — const bool bCommitChange = InChangeType != EPropertyChangeType::Interactive;
75 Если (bCommitChange)
77   Если (UObject* MetaSound = InMember.GetOutermostObject())
80     Объявляет — Frontend::FMetaSoundAssetRegistrationOptions RegOptions = FGraphBuilder::GetDefaultRegistrationOptions();
81     Записывает в RegOptions.bIgnoreIfLiveAuditioning значение true
82     Вызывает FGraphBuilder::RegisterGraphWithFrontend(*MetaSound, MoveTemp(RegOptions))
85     Если (FMetasoundAssetBase* MetaSoundAsset = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(MetaSound))
87       Вызывает MetaSoundAsset->GetModifyContext().AddMemberIDsModified({ InMember.GetMemberID() })
```

<a id="sym-677385"></a>

## Metasound::Editor::GraphPrivate::SetOrClearIfLiteralMatchesNodeVertexDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 95 · function

```
void Metasound::Editor::GraphPrivate::SetOrClearIfLiteralMatchesNodeVertexDefault(FMetaSoundFrontendDocumentBuilder & InBuilder,const FMetasoundFrontendVertexHandle & VertexHandle,const FMetasoundFrontendLiteral & InDefaultLiteral)
```

AST · строки 95–127

```
97 Объявляет — using namespace Frontend;
99 Объявляет — const FMetasoundFrontendVertex* Vertex = InBuilder.FindNodeInput(VertexHandle.NodeID, VertexHandle.VertexID);
100 Вызывает check(Vertex)
102 Объявляет — bool bClearLiteral = false;
103 Объявляет — const TArray<FMetasoundFrontendClassInputDefault>* ClassDefaults = InBuilder.FindNodeClassInputDefaults(VertexHandle.NodeID, Vertex->Name);
104 Если (ClassDefaults)
106   Если (const FMetasoundFrontendClassInputDefault* ClassDefault = FindPreferredPage(*ClassDefaults, UMetaSoundSettings::GetPageOrder()))
108     Записывает в bClearLiteral значение ClassDefault->Literal.IsEqual(InDefaultLiteral)
112 Если (!bClearLiteral)
114   Объявляет — FMetasoundFrontendLiteral DefaultTypeLiteral;
115   Вызывает DefaultTypeLiteral.SetFromLiteral(Frontend::IDataTypeRegistry::Get().CreateDefaultLiteral(Vertex->TypeName))
116   Записывает в bClearLiteral значение InDefaultLiteral.IsEqual(DefaultTypeLiteral)
119 Если (bClearLiteral)
121   Вызывает InBuilder.RemoveNodeInputDefault(VertexHandle.NodeID, VertexHandle.VertexID)
123 Иначе
125   Вызывает InBuilder.SetNodeInputDefault(VertexHandle.NodeID, VertexHandle.VertexID, InDefaultLiteral)
```

<a id="sym-677386"></a>

## Metasound::Editor::GraphPrivate::UpdatePreviewParameter

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 129 · function

```
void Metasound::Editor::GraphPrivate::UpdatePreviewParameter(UMetasoundEditorGraph * MetaSoundGraph,FName MemberName,UMetasoundEditorGraphMemberDefaultLiteral & Literal)
```

AST · строки 129–144

```
131 Если (GEditor)
133   Если (MetaSoundGraph && MetaSoundGraph->IsPreviewing())
135     Объявляет — UAudioComponent* PreviewComponent = GEditor->GetPreviewAudioComponent();
136     Вызывает check(PreviewComponent)
138     Если (TScriptInterface<IAudioParameterControllerInterface> ParamInterface = PreviewComponent)
140       Вызывает Literal.UpdatePreviewInstance(MemberName, ParamInterface)
```

<a id="sym-677387"></a>

## UMetasoundEditorGraphMember::GetFrontendBuilderChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 148 · function

```
FMetaSoundFrontendDocumentBuilder & UMetasoundEditorGraphMember::GetFrontendBuilderChecked() const
```

Границы Ctags · строки 148–156

```
150 Объявляет — using namespace Metasound::Frontend;
152 Объявляет — const UMetasoundEditorGraph* Graph = GetOwningGraph();
153 Вызывает check(Graph)
154 Объявляет — UObject& MetaSound = Graph->GetMetasoundChecked();
155 Возвращает IDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(&MetaSound)
```

<a id="sym-677388"></a>

## UMetasoundEditorGraphMember::GetOwningGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 158 · function

```
UMetasoundEditorGraph * UMetasoundEditorGraphMember::GetOwningGraph()
```

AST · строки 158–164

```
163 Возвращает Cast<UMetasoundEditorGraph>(GetOuter())
```

<a id="sym-677389"></a>

## UMetasoundEditorGraphMember::GetOwningGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 166 · function

```
const UMetasoundEditorGraph * UMetasoundEditorGraphMember::GetOwningGraph() const
```

AST · строки 166–172

```
171 Возвращает Cast<const UMetasoundEditorGraph>(GetOuter())
```

<a id="sym-677390"></a>

## UMetasoundEditorGraphMember::InitializeLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 174 · function

```
void UMetasoundEditorGraphMember::InitializeLiteral(bool bForceRebind)
```

AST · строки 174–202

```
176 Объявляет — using namespace Metasound;
177 Объявляет — using namespace Metasound::Editor;
178 Объявляет — using namespace Metasound::Frontend;
180 Объявляет — FDataTypeRegistryInfo DataTypeInfo;
181 Объявляет — IMetasoundEditorModule& EditorModule = FModuleManager::GetModuleChecked<IMetasoundEditorModule>(IMetasoundEditorModule::ModuleName);
182 Вызывает IDataTypeRegistry::Get().GetDataTypeInfo(TypeName, DataTypeInfo)
183 Объявляет — const EMetasoundFrontendLiteralType LiteralType = static_cast<EMetasoundFrontendLiteralType>(DataTypeInfo.PreferredLiteralType);
185 Объявляет — TSubclassOf<UMetasoundEditorGraphMemberDefaultLiteral> LiteralClass = EditorModule.FindDefaultLiteralClass(LiteralType);
186 Если (!LiteralClass)
188   Записывает в LiteralClass значение UMetasoundEditorGraphMemberDefaultLiteral::StaticClass()
191 Если (bForceRebind || !Literal || Literal->GetClass() != LiteralClass)
193   Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = GetFrontendBuilderChecked();
194   Объявляет — const bool bIsNew = UMetaSoundEditorSubsystem::GetChecked().BindMemberMetadata(Builder, *this, LiteralClass);
195   Вызывает checkf(Literal, TEXT("Bind is required to initialize literal field on this member"))
197   Если (bIsNew)
199     Вызывает Literal->Initialize()
```

<a id="sym-677391"></a>

## UMetasoundEditorGraphMember::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 204 · function

```
FName UMetasoundEditorGraphMember::GetDataType() const
```

AST · строки 204–207

```
206 Возвращает TypeName
```

<a id="sym-677392"></a>

## UMetasoundEditorGraphMember::PostEditUndo

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 210 · function

```
void UMetasoundEditorGraphMember::PostEditUndo()
```

AST · строки 210–222

```
212 Объявляет — using namespace Metasound;
214 Вызывает Super::PostEditUndo()
216 Если (IsValidChecked(this))
218   Объявляет — constexpr bool bPostTransaction = false;
219   Вызывает SetDataType(TypeName, bPostTransaction)
220   Вызывает UpdateFrontendDefaultLiteral(bPostTransaction)
```

<a id="sym-677393"></a>

## UMetasoundEditorGraphMember::Synchronize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 225 · function

```
bool UMetasoundEditorGraphMember::Synchronize()
```

AST · строки 225–235

```
227 Объявляет — bool bModified = false;
228 Если (!Literal)
230   Записывает в bModified значение true
231   Вызывает InitializeLiteral()
234 Возвращает bModified
```

<a id="sym-677394"></a>

## UMetasoundEditorGraphVertex::InitMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 237 · function

```
void UMetasoundEditorGraphVertex::InitMember(FName InDataType,const FMetasoundFrontendLiteral & InDefaultLiteral,FGuid InNodeID,FMetasoundFrontendClassName && InClassName)
```

AST · строки 237–249

```
239 Записывает в TypeName значение InDataType
240 Записывает в NodeID значение InNodeID
241 Записывает в ClassName значение MoveTemp(InClassName)
243 Вызывает InitializeLiteral()
245 Если (ensure(Literal))
247   Вызывает Literal->SetFromLiteral(InDefaultLiteral)
```

<a id="sym-677395"></a>

## UMetasoundEditorGraphVertex::GetFrontendNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 251 · function

```
const FMetasoundFrontendNode * UMetasoundEditorGraphVertex::GetFrontendNode() const
```

AST · строки 251–262

```
253 Объявляет — using namespace Metasound::Engine;
255 Если (const UMetasoundEditorGraph* Graph = GetOwningGraph())
257   Объявляет — const FMetaSoundFrontendDocumentBuilder& Builder = FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(&Graph->GetMetasoundChecked());
258   Возвращает Builder.FindNode(NodeID)
261 Возвращает nullptr
```

<a id="sym-677396"></a>

## UMetasoundEditorGraphVertex::GetNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 264 · function

```
TArray<UMetasoundEditorGraphMemberNode * > UMetasoundEditorGraphVertex::GetNodes() const
```

AST · строки 264–283

```
266 Объявляет — TArray<UMetasoundEditorGraphMemberNode*> Nodes;
268 Объявляет — const UMetasoundEditorGraph* Graph = GetOwningGraph();
269 Если (ensure(Graph))
271   Вызывает Graph->GetNodesOfClassEx<UMetasoundEditorGraphMemberNode>(Nodes)
272   Цикл — for (int32 i = Nodes.Num() -1; i >= 0; --i)
274     Объявляет — UMetasoundEditorGraphNode* Node = Nodes[i];
275     Если (Node && Node->GetNodeID() != NodeID)
277       Вызывает Nodes.RemoveAtSwap(i, EAllowShrinking::No)
282 Возвращает Nodes
```

<a id="sym-677397"></a>

## UMetasoundEditorGraphVertex::SetDescription

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 285 · function

```
void UMetasoundEditorGraphVertex::SetDescription(const FText & InDescription,bool bPostTransaction)
```

Выполняет присваивание Breadcrumb.Description из InDescription. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 285–288

```
287 Записывает в Breadcrumb.Description значение InDescription
```

<a id="sym-677398"></a>

## UMetasoundEditorGraphVertex::GetMemberID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 290 · function

```
FGuid UMetasoundEditorGraphVertex::GetMemberID() const
```

AST · строки 290–293

```
292 Возвращает NodeID
```

<a id="sym-677399"></a>

## UMetasoundEditorGraphVertex::GetMemberName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 295 · function

```
FName UMetasoundEditorGraphVertex::GetMemberName() const
```

AST · строки 295–310

```
297 Объявляет — using namespace Metasound::Frontend;
299 Если (!Breadcrumb.MemberName.IsNone())
301   Возвращает Breadcrumb.MemberName
304 Если (const FMetasoundFrontendNode* FrontendNode = GetFrontendNode())
306   Возвращает FrontendNode->Name
309 Возвращает FName()
```

<a id="sym-677400"></a>

## UMetasoundEditorGraphVertex::SetMemberName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 312 · function

```
void UMetasoundEditorGraphVertex::SetMemberName(const FName & InNewName,bool bPostTransaction)
```

AST · строки 312–316

```
314 Объявляет — constexpr bool bPropagateToPinNames = true;
315 Вызывает SetMemberNameInternal(InNewName, bPropagateToPinNames, bPostTransaction)
```

<a id="sym-677401"></a>

## UMetasoundEditorGraphVertex::SetMemberNameInternal

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 318 · function

```
void UMetasoundEditorGraphVertex::SetMemberNameInternal(const FName & InNewName,bool bPropagateToPinNames,bool bPostTransaction)
```

AST · строки 318–367

```
320 Объявляет — using namespace Metasound;
321 Объявляет — using namespace Metasound::Editor;
322 Объявляет — using namespace Metasound::Frontend;
324 Объявляет — UMetasoundEditorGraph* Graph = GetOwningGraph();
325 Если (!ensure(Graph))
327   Завершает вызов без значения
330 Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = GetFrontendBuilderChecked();
331 Объявляет — FName OldName;
332 Если (const FMetasoundFrontendNode* Node = DocBuilder.FindNode(NodeID); ensure(Node))
334   Если (Node->Name == InNewName)
336     Завершает вызов без значения
338   Записывает в OldName значение Node->Name
341 Объявляет — const FText TransactionLabel = FText::Format(GraphPrivate::SetMemberNameTransactionLabelFormat, GetGraphMemberLabel(), FText::FromName(OldName), FText::FromName(InNewName));
342 Объявляет — const FScopedTransaction Transaction(TransactionLabel, bPostTransaction);
344 Вызывает Graph->Modify()
345 Вызывает Graph->GetMetasoundChecked().Modify()
347 Вызывает RenameFrontendMemberInternal(DocBuilder, OldName, InNewName)
348 Записывает в Breadcrumb.MemberName значение InNewName
350 Если (bPropagateToPinNames)
352   Объявляет — const TArray<UMetasoundEditorGraphMemberNode*> Nodes = GetNodes();
353   Перебор — for (UMetasoundEditorGraphMemberNode* Node : Nodes)
355     Объявляет — const TArray<UEdGraphPin*>& Pins = Node->GetAllPins();
356     Вызывает ensure(Pins.Num() == 1)
358     Перебор — for (UEdGraphPin* Pin : Pins)
360       Вызывает Pin->Modify()
361       Записывает в Pin->PinName значение InNewName
366 Вызывает Graph->RegisterGraphWithFrontend()
```

<a id="sym-677402"></a>

## UMetasoundEditorGraphVertex::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 369 · function

```
FText UMetasoundEditorGraphVertex::GetDisplayName() const
```

AST · строки 369–373

```
371 Объявляет — constexpr bool bIncludeNamespace = true;
372 Возвращает Metasound::Editor::FGraphBuilder::GetDisplayName(*GetConstNodeHandle(), bIncludeNamespace)
```

<a id="sym-677403"></a>

## UMetasoundEditorGraphVertex::SetIsAdvancedDisplay

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 376 · function

```
bool UMetasoundEditorGraphVertex::SetIsAdvancedDisplay(const bool IsAdvancedDisplay)
```

AST · строки 376–414

```
378 Объявляет — UMetasoundEditorGraph* Graph = GetOwningGraph();
379 Если (!ensure(Graph))
381   Возвращает false
384 Объявляет — const FText TransactionLabel = FText::Format(LOCTEXT("SetGraphVertexIsAdvancedDisplayState", "Set Metasound {0} IsAdvancedDisplay"), GetGraphMemberLabel());
385 Объявляет — const FScopedTransaction Transaction(TransactionLabel, true);
387 Вызывает Graph->Modify()
388 Вызывает Graph->GetMetasoundChecked().Modify()
389 Вызывает Modify()
391 Объявляет — bool bSucceeded = false;
393 Если (GetClassType() == EMetasoundFrontendClassType::Input)
395   Записывает в bSucceeded значение GetFrontendBuilderChecked().SetGraphInputAdvancedDisplay(GetMemberName(), IsAdvancedDisplay)
398 Иначе
398   Если (GetClassType() == EMetasoundFrontendClassType::Output)
400     Записывает в bSucceeded значение GetFrontendBuilderChecked().SetGraphOutputAdvancedDisplay(GetMemberName(), IsAdvancedDisplay)
403 Объявляет — const FMetaSoundFrontendDocumentBuilder& Builder = GetFrontendBuilderChecked();
404 Если (const FMetasoundFrontendNode* Node = Builder.FindNode(NodeID))
406   Если (const FMetasoundFrontendClass* Class = Builder.FindDependency(Node->ClassID))
408     Записывает в ClassName значение Class->Metadata.GetClassName()
412 Вызывает Graph->RegisterGraphWithFrontend()
413 Возвращает bSucceeded
```

<a id="sym-677404"></a>

## UMetasoundEditorGraphVertex::CacheBreadcrumb

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 417 · function

```
void UMetasoundEditorGraphVertex::CacheBreadcrumb()
```

AST · строки 417–434

```
419 Записывает в Breadcrumb значение { }
421 Если (const FMetasoundFrontendNode* FrontendNode = GetFrontendNode())
423   Записывает в Breadcrumb.MemberName значение FrontendNode->Name
426 Если (const FMetasoundFrontendClassVertex* FrontendVertex = GetFrontendClassVertex())
428   Записывает в Breadcrumb.bIsAdvancedDisplay значение FrontendVertex->GetIsAdvancedDisplay()
431 Записывает в Breadcrumb.AccessType значение GetVertexAccessType()
432 Записывает в Breadcrumb.Description значение GetDescription()
433 Записывает в Breadcrumb.SortOrderIndex значение GetSortOrderIndex()
```

<a id="sym-677405"></a>

## UMetasoundEditorGraphVertex::GetNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 436 · function

```
Metasound::Frontend::FNodeHandle UMetasoundEditorGraphVertex::GetNodeHandle()
```

AST · строки 436–453

```
438 Объявляет — using namespace Metasound;
440 Объявляет — UMetasoundEditorGraph* Graph = GetOwningGraph();
441 Вызывает check(Graph)
443 Объявляет — UObject* Object = Graph->GetMetasound();
444 Если (!ensure(Object))
446   Возвращает Frontend::INodeController::GetInvalidHandle()
449 Объявляет — FMetasoundAssetBase* MetasoundAsset = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(Object);
450 Вызывает check(MetasoundAsset)
452 Возвращает MetasoundAsset->GetRootGraphHandle()->GetNodeWithID(NodeID)
```

<a id="sym-677406"></a>

## UMetasoundEditorGraphVertex::GetConstNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 455 · function

```
Metasound::Frontend::FConstNodeHandle UMetasoundEditorGraphVertex::GetConstNodeHandle() const
```

AST · строки 455–461

```
457 Объявляет — using namespace Metasound;
459 Объявляет — const FMetasoundAssetBase& MetaSound = Editor::FGraphBuilder::GetOutermostConstMetaSoundChecked(*this);
460 Возвращает MetaSound.GetRootGraphHandle()->GetNodeWithID(NodeID)
```

<a id="sym-677407"></a>

## UMetasoundEditorGraphVertex::GetInterfaceVersion

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 463 · function

```
const FMetasoundFrontendVersion & UMetasoundEditorGraphVertex::GetInterfaceVersion() const
```

Границы Ctags · строки 463–466

```
465 Возвращает GetConstNodeHandle()->GetInterfaceVersion()
```

<a id="sym-677408"></a>

## UMetasoundEditorGraphVertex::IsInterfaceMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 468 · function

```
bool UMetasoundEditorGraphVertex::IsInterfaceMember(FMetasoundFrontendInterface * OutInterface) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 468–471

```
470 Возвращает false
```

<a id="sym-677409"></a>

## UMetasoundEditorGraphVertex::NameContainsInterfaceNamespace

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 473 · function

```
bool UMetasoundEditorGraphVertex::NameContainsInterfaceNamespace(FMetasoundFrontendInterface * OutInterface) const
```

AST · строки 473–503

```
475 Объявляет — using namespace Metasound::Frontend;
477 Объявляет — const FName MemberName = GetMemberName();
478 Объявляет — FName InterfaceNamespace;
479 Объявляет — FName ParamName;
480 Вызывает Audio::FParameterPath::SplitName(MemberName, InterfaceNamespace, ParamName)
482 Если (!InterfaceNamespace.IsNone())
484   Объявляет — FMetasoundFrontendVersion InterfaceVersion;
485   Объявляет — const bool bFoundVersion = ISearchEngine::Get().FindHighestInterfaceVersion(InterfaceNamespace, InterfaceVersion);
486   Если (bFoundVersion)
488     Если (OutInterface)
490       Объявляет — const bool bIsValid = IInterfaceRegistry::Get().FindInterface(InterfaceVersion, *OutInterface);
491       Вызывает checkf(bIsValid, TEXT("Version found in search engine must be registered with interface registry"))
492       Возвращает bIsValid
494     Возвращает true
498 Если (OutInterface)
500   Записывает в *OutInterface значение { }
502 Возвращает false
```

<a id="sym-677410"></a>

## UMetasoundEditorGraphVertex::CanRename

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 505 · function

```
bool UMetasoundEditorGraphVertex::CanRename() const
```

AST · строки 505–509

```
507 Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = GetFrontendBuilderChecked();
508 Возвращает Builder.GetIsGraphEditable() && !IsInterfaceMember()
```

<a id="sym-677411"></a>

## UMetasoundEditorGraphVertex::CanRename

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 511 · function

```
bool UMetasoundEditorGraphVertex::CanRename(const FText & InNewText,FText & OutError) const
```

AST · строки 511–582

```
513 Объявляет — using namespace Metasound::Frontend;
515 Если (InNewText.IsEmptyOrWhitespace())
517   Записывает в OutError значение FText::Format(LOCTEXT("GraphVertexRenameInvalid_NameEmpty", "{0} cannot be empty string."), InNewText)
518   Возвращает false
521 Объявляет — const FString NewNameString = InNewText.ToString();
522 Если (!FName::IsValidXName(NewNameString, INVALID_PARAMETER_NAME_CHARACTERS, &OutError))
524   Возвращает false
527 Если (NewNameString.Len() >= NAME_SIZE)
529   Записывает в OutError значение FText::Format(LOCTEXT("GraphVertexRenameInvalid_NameTooLong", "Name cannot be longer than {0} characters."), NAME_SIZE)
530   Возвращает false
533 Если (IsInterfaceMember())
535   Объявляет — const FText CurrentMemberName = FText::FromName(GetMemberName());
536   Записывает в OutError значение FText::Format(LOCTEXT("GraphVertexRenameInvalid_GraphVertexRequired", "{0} is interface member and cannot be renamed."), CurrentMemberName)
537   Возвращает false
540 Объявляет — const FMetaSoundFrontendDocumentBuilder& Builder = GetFrontendBuilderChecked();
541 Если (!Builder.GetIsGraphEditable())
543   Записывает в OutError значение FText::Format(LOCTEXT("GraphVertexRenameInvalid_Preset", "{0} is a vertex in a read-only graph and cannot be renamed."), InNewText)
544   Возвращает false
547 Объявляет — const FName NewName(*NewNameString);
548 Объявляет — FName Namespace;
549 Объявляет — FName ParameterName;
550 Вызывает Audio::FParameterPath::SplitName(NewName, Namespace, ParameterName)
552 Объявляет — bool bIsNameValid = true;
553 Вызывает Builder.IterateNodesByClassType([&](const FMetasoundFrontendClass&, const FMetasoundFrontendNode& NodeToCompare) { if (NodeID != NodeToCompare.GetID()) { FName OtherName = NodeToCompare.Name; if (NewName == OtherName) { bIsNameValid = false; OutError = FText::Format(LOCTEXT("GraphVertexRenameInvalid_NameTaken", "{0} is already in use"), InNewText); } else if (Namespace == OtherName) { bIsNameValid = false; OutError = FText::Format(LOCTEXT("GraphVertexRenameInvalid_NamespaceTaken", "Namespace of '{0}' cannot be the same as an existing member's name"), InNewText); } else { FName OtherNamespace; Audio::FParameterPath::SplitName(OtherName, OtherNamespace, OtherName); if (OtherNamespace == NewName) { bIsNameValid = false; OutError = FText::Format(LOCTEXT("GraphVertexRenameInvalid_NamespaceTaken2", "Name of '{0}' cannot be the same as an existing member's namespace"), InNewText); } } } }, GetClassType())
581 Возвращает bIsNameValid
```

<a id="sym-677412"></a>

## UMetasoundEditorGraphVertex::CanRename::__anona745d2d20102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 554 · function

```
UMetasoundEditorGraphVertex::CanRename::__anona745d2d20102(const FMetasoundFrontendClass&, const FMetasoundFrontendNode& NodeToCompare)
```

Лямбда AST · строки 554–579

```
553 Захват лямбды — [&]
555 Если (NodeID != NodeToCompare.GetID())
557   Объявляет — FName OtherName = NodeToCompare.Name;
558   Если (NewName == OtherName)
560     Записывает в bIsNameValid значение false
561     Записывает в OutError значение FText::Format(LOCTEXT("GraphVertexRenameInvalid_NameTaken", "{0} is already in use"), InNewText)
563   Иначе
563     Если (Namespace == OtherName)
565       Записывает в bIsNameValid значение false
566       Записывает в OutError значение FText::Format(LOCTEXT("GraphVertexRenameInvalid_NamespaceTaken", "Namespace of '{0}' cannot be the same as an existing member's name"), InNewText)
568     Иначе
570       Объявляет — FName OtherNamespace;
571       Вызывает Audio::FParameterPath::SplitName(OtherName, OtherNamespace, OtherName)
572       Если (OtherNamespace == NewName)
574         Записывает в bIsNameValid значение false
575         Записывает в OutError значение FText::Format(LOCTEXT("GraphVertexRenameInvalid_NamespaceTaken2", "Name of '{0}' cannot be the same as an existing member's namespace"), InNewText)
```

<a id="sym-677413"></a>

## UMetasoundEditorGraphVertex::Synchronize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 584 · function

```
bool UMetasoundEditorGraphVertex::Synchronize()
```

AST · строки 584–614

```
586 Объявляет — bool bModified = Super::Synchronize();
588 Если (const FMetasoundFrontendClassVertex* Vertex = GetFrontendClassVertex(); ensure(Vertex))
590   Если (TypeName != Vertex->TypeName)
592     Записывает в bModified значение true
593     Записывает в TypeName значение Vertex->TypeName
595     Вызывает InitializeLiteral()
598   Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = GetFrontendBuilderChecked();
599   Если (const FMetasoundFrontendNode* Node = Builder.FindNode(NodeID); ensure(Node))
601     Если (const FMetasoundFrontendClass* Class = Builder.FindDependency(Node->ClassID); ensure(Class))
603       Объявляет — const FMetasoundFrontendClassName& FrontendClassName = Class->Metadata.GetClassName();
604       Если (ClassName != FrontendClassName)
606         Записывает в bModified значение true
607         Записывает в ClassName значение FrontendClassName
613 Возвращает bModified
```

<a id="sym-677414"></a>

## UMetasoundEditorGraphMemberDefaultLiteral::FindMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 616 · function

```
UMetasoundEditorGraphMember * UMetasoundEditorGraphMemberDefaultLiteral::FindMember() const
```

AST · строки 616–627

```
618 Объявляет — using namespace Metasound;
620 Объявляет — const FMetasoundAssetBase& MetaSound = Editor::FGraphBuilder::GetOutermostConstMetaSoundChecked(*this);
621 Если (UMetasoundEditorGraph* Graph = Cast<UMetasoundEditorGraph>(MetaSound.GetGraph()))
623   Возвращает Graph->FindMember(MemberID)
626 Возвращает nullptr
```

<a id="sym-677415"></a>

## UMetasoundEditorGraphMemberDefaultLiteral::ForceRefresh

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 629 · function

```
void UMetasoundEditorGraphMemberDefaultLiteral::ForceRefresh()
```

AST · строки 629–631

```
630 Пустое тело функции.
```

<a id="sym-677416"></a>

## UMetasoundEditorGraphMemberDefaultLiteral::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 633 · function

```
FName UMetasoundEditorGraphMemberDefaultLiteral::GetDataType() const
```

AST · строки 633–636

```
635 Возвращает { }
```

<a id="sym-677417"></a>

## UMetasoundEditorGraphMemberDefaultLiteral::GetLiteralType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 638 · function

```
EMetasoundFrontendLiteralType UMetasoundEditorGraphMemberDefaultLiteral::GetLiteralType() const
```

AST · строки 638–641

```
640 Возвращает EMetasoundFrontendLiteralType::None
```

<a id="sym-677418"></a>

## UMetasoundEditorGraphMemberDefaultLiteral::InitDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 643 · function

```
void UMetasoundEditorGraphMemberDefaultLiteral::InitDefault(const FGuid & InPageID)
```

AST · строки 643–645

```
644 Пустое тело функции.
```

<a id="sym-677419"></a>

## UMetasoundEditorGraphMemberDefaultLiteral::IterateDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 647 · function

```
void UMetasoundEditorGraphMemberDefaultLiteral::IterateDefaults(TFunctionRef<void (const FGuid &,FMetasoundFrontendLiteral)> Iter) const
```

AST · строки 647–654

```
649 Объявляет — FMetasoundFrontendLiteral Literal;
650 Если (TryFindDefault(Literal))
652   Вызывает Iter(Metasound::Frontend::DefaultPageID, MoveTemp(Literal))
```

<a id="sym-677420"></a>

## UMetasoundEditorGraphMemberDefaultLiteral::RemoveDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 656 · function

```
bool UMetasoundEditorGraphMemberDefaultLiteral::RemoveDefault(const FGuid & InPageID)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 656–659

```
658 Возвращает false
```

<a id="sym-677421"></a>

## UMetasoundEditorGraphMemberDefaultLiteral::ResetDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 661 · function

```
void UMetasoundEditorGraphMemberDefaultLiteral::ResetDefaults()
```

AST · строки 661–663

```
662 Пустое тело функции.
```

<a id="sym-677422"></a>

## UMetasoundEditorGraphMemberDefaultLiteral::SetFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 665 · function

```
void UMetasoundEditorGraphMemberDefaultLiteral::SetFromLiteral(const FMetasoundFrontendLiteral & InLiteral,const FGuid & InPageID)
```

AST · строки 665–667

```
666 Пустое тело функции.
```

<a id="sym-677423"></a>

## UMetasoundEditorGraphMemberDefaultLiteral::TryFindDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 669 · function

```
bool UMetasoundEditorGraphMemberDefaultLiteral::TryFindDefault(FMetasoundFrontendLiteral & OutLiteral,const FGuid * InPageID) const
```

AST · строки 669–673

```
671 Записывает в OutLiteral значение { }
672 Возвращает true
```

<a id="sym-677424"></a>

## UMetasoundEditorGraphMemberDefaultLiteral::PostEditChangeProperty

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 676 · function

```
void UMetasoundEditorGraphMemberDefaultLiteral::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 676–682

```
678 Если (UMetasoundEditorGraphMember* Member = FindMember())
680   Вызывает Metasound::Editor::GraphPrivate::OnLiteralChanged(*Member, nullptr, InPropertyChangedEvent.ChangeType)
```

<a id="sym-677425"></a>

## UMetasoundEditorGraphMemberDefaultLiteral::PostEditChangeChainProperty

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 684 · function

```
void UMetasoundEditorGraphMemberDefaultLiteral::PostEditChangeChainProperty(FPropertyChangedChainEvent & InPropertyChangedEvent)
```

AST · строки 684–704

```
686 Если (const FEditPropertyChain::TDoubleLinkedListNode* MemberNode = InPropertyChangedEvent.PropertyChain.GetActiveMemberNode())
688   Если (const FProperty* ChildProperty = MemberNode->GetValue())
690     Объявляет — const FName ChildPropertyName = ChildProperty->GetFName();
692     Если (ChildPropertyName.IsEqual(GetDefaultsPropertyName()))
694       Вызывает ResolvePageDefaults()
695       Вызывает SortPageDefaults()
700 Если (UMetasoundEditorGraphMember* Member = FindMember())
702   Вызывает Metasound::Editor::GraphPrivate::OnLiteralChanged(*Member, nullptr, InPropertyChangedEvent.ChangeType)
```

<a id="sym-677426"></a>

## UMetasoundEditorGraphMemberDefaultLiteral::PostEditUndo

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 706 · function

```
void UMetasoundEditorGraphMemberDefaultLiteral::PostEditUndo()
```

AST · строки 706–735

```
708 Объявляет — using namespace Metasound::Editor;
709 Объявляет — using namespace Metasound::Frontend;
711 Если (!IsValidChecked(this))
713   Вызывает Super::PostEditUndo()
714   Завершает вызов без значения
720 Объявляет — UMetasoundEditorGraphMember* Member = FindMember();
721 Если (Member)
723   Объявляет — const FMetaSoundFrontendDocumentBuilder& Builder = Member->GetFrontendBuilderChecked();
724   Объявляет — const FMetasoundFrontendClassName& ClassName = Builder.GetConstDocumentChecked().RootGraph.Metadata.GetClassName();
725   Вызывает IDocumentBuilderRegistry::GetChecked().ReloadBuilder(ClassName)
728 Вызывает Super::PostEditUndo()
730 Объявляет — constexpr bool bPostTransaction = false;
731 Если (Member)
733   Вызывает Member->UpdateFrontendDefaultLiteral(bPostTransaction)
```

<a id="sym-677427"></a>

## UMetasoundEditorGraphMemberDefaultLiteral::TryGetPreviewPageID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 738 · function

```
bool UMetasoundEditorGraphMemberDefaultLiteral::TryGetPreviewPageID(FGuid & OutPreviewPageID) const
```

AST · строки 738–773

```
740 Объявляет — using namespace Metasound::Engine;
741 Объявляет — using namespace Metasound::Frontend;
743 Объявляет — const UMetasoundEditorGraphMember* Member = FindMember();
744 Если (!ensure(Member))
746   Записывает в OutPreviewPageID значение Metasound::Frontend::DefaultPageID
747   Возвращает false
750 Объявляет — const FMetaSoundFrontendDocumentBuilder& Builder = Member->GetFrontendBuilderChecked();
751 Если (const FMetasoundFrontendClassInput* Input = Builder.FindGraphInput(Member->GetMemberName()))
753   Объявляет — const UMetasoundEditorSettings* EdSettings = ::GetDefault<UMetasoundEditorSettings>();
754   Объявляет — const UMetaSoundSettings* Settings = ::GetDefault<UMetaSoundSettings>();
755   Если (Settings && EdSettings)
757     Объявляет — const FMetasoundFrontendClassInputDefault* DefaultLiteral = FindPreferredPage(Input->GetDefaults(), Settings->GetPageOrder());
758     Объявляет — const FMetaSoundPageSettings* PageSettings = Settings->FindPageSettings(EdSettings->GetAuditionPage());
760     Если (DefaultLiteral && PageSettings)
762       Если (DefaultLiteral->PageID == PageSettings->UniqueId)
764         Записывает в OutPreviewPageID значение PageSettings->UniqueId
765         Возвращает true
771 Записывает в OutPreviewPageID значение Metasound::Frontend::DefaultPageID
772 Возвращает false
```

<a id="sym-677428"></a>

## UMetasoundEditorGraphInput::GetSectionID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 775 · function

```
Metasound::Editor::ENodeSection UMetasoundEditorGraphInput::GetSectionID() const
```

AST · строки 775–778

```
777 Возвращает Metasound::Editor::ENodeSection::Inputs
```

<a id="sym-677429"></a>

## UMetasoundEditorGraphInput::GetGraphMemberLabel

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 780 · function

```
const FText & UMetasoundEditorGraphInput::GetGraphMemberLabel() const
```

Границы Ctags · строки 780–784

```
782 Объявляет — static const FText Label = LOCTEXT("GraphMemberLabel_Input", "Input");
783 Возвращает Label
```

<a id="sym-677430"></a>

## UMetasoundEditorGraphInput::GetFrontendClassVertex

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 786 · function

```
const FMetasoundFrontendClassVertex * UMetasoundEditorGraphInput::GetFrontendClassVertex() const
```

AST · строки 786–789

```
788 Возвращает GetFrontendBuilderChecked().FindGraphInput(GetMemberName())
```

<a id="sym-677431"></a>

## UMetasoundEditorGraphInput::GetDescription

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 791 · function

```
FText UMetasoundEditorGraphInput::GetDescription() const
```

AST · строки 791–805

```
793 Если (!Breadcrumb.Description.IsEmpty())
795   Возвращает Breadcrumb.Description
798 Объявляет — const FMetaSoundFrontendDocumentBuilder& Builder = GetFrontendBuilderChecked();
799 Если (const FMetasoundFrontendClassInput* Input = Builder.FindGraphInput(GetMemberName()))
801   Возвращает Input->Metadata.GetDescription()
804 Возвращает { }
```

<a id="sym-677432"></a>

## UMetasoundEditorGraphInput::GetSortOrderIndex

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 807 · function

```
int32 UMetasoundEditorGraphInput::GetSortOrderIndex() const
```

AST · строки 807–817

```
809 Объявляет — using namespace Metasound::Editor;
810 Объявляет — using namespace Metasound::Frontend;
812 Объявляет — const UMetasoundEditorGraph* MetaSoundGraph = GetOwningGraph();
813 Объявляет — FConstGraphHandle GraphHandle = MetaSoundGraph->GetGraphHandle();
814 Объявляет — FConstNodeHandle NodeHandle = GetConstNodeHandle();
815 Объявляет — const Metasound::FVertexName& NodeName = NodeHandle->GetNodeName();
816 Возвращает GraphHandle->GetSortOrderIndexForInput(NodeName)
```

<a id="sym-677433"></a>

## UMetasoundEditorGraphInput::GetNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 819 · function

```
TArray<UMetasoundEditorGraphMemberNode * > UMetasoundEditorGraphInput::GetNodes() const
```

AST · строки 819–840

```
821 Объявляет — TArray<UMetasoundEditorGraphMemberNode*> Nodes;
823 Объявляет — const UMetasoundEditorGraph* Graph = GetOwningGraph();
824 Если (ensure(Graph))
826   Объявляет — TArray<UMetasoundEditorGraphInputNode*> InputNodes;
827   Вызывает Graph->GetNodesOfClassEx<UMetasoundEditorGraphInputNode>(InputNodes)
828   Вызывает Algo::TransformIf(InputNodes, Nodes, [this](const UMetasoundEditorGraphMemberNode* Node) { return Node->GetMember() == this; }, [](UMetasoundEditorGraphMemberNode* Node) { return Node; })
839 Возвращает Nodes
```

<a id="sym-677434"></a>

## UMetasoundEditorGraphInput::GetNodes::__anona745d2d20202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 830 · function

```
UMetasoundEditorGraphInput::GetNodes::__anona745d2d20202(const UMetasoundEditorGraphMemberNode* Node)
```

Лямбда AST · строки 830–832

```
829 Захват лямбды — [this]
831 Возвращает Node->GetMember() == this
```

<a id="sym-677435"></a>

## UMetasoundEditorGraphInput::GetNodes::__anona745d2d20302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 834 · function

```
UMetasoundEditorGraphInput::GetNodes::__anona745d2d20302(UMetasoundEditorGraphMemberNode* Node)
```

Лямбда AST · строки 834–836

```
833 Захват лямбды — []
835 Возвращает Node
```

<a id="sym-677436"></a>

## UMetasoundEditorGraphInput::IsDefaultPaged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 842 · function

```
bool UMetasoundEditorGraphInput::IsDefaultPaged() const
```

AST · строки 842–848

```
847 Возвращает TypeName != Metasound::GetMetasoundDataTypeName<Metasound::FTrigger>()
```

<a id="sym-677437"></a>

## UMetasoundEditorGraphInput::IsInterfaceMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 850 · function

```
bool UMetasoundEditorGraphInput::IsInterfaceMember(FMetasoundFrontendInterface * OutInterface) const
```

AST · строки 850–886

```
852 Объявляет — FMetasoundFrontendInterface Interface;
853 Если (NameContainsInterfaceNamespace(&Interface))
856   Объявляет — const UObject& MetaSoundObject = GetOwningGraph()->GetMetasoundChecked();
857   Объявляет — const FMetasoundAssetBase* MetaSoundAsset = Metasound::IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(&MetaSoundObject);
858   Если (MetaSoundAsset && MetaSoundAsset->IsInterfaceDeclared(Interface.Metadata.Version))
861     Если (const FMetasoundFrontendNode* InputNode = GetFrontendNode())
863       Объявляет — const FMetasoundFrontendVertex& Input = InputNode->Interface.Inputs.Last();
864       Объявляет — auto IsInput = [&Input](const FMetasoundFrontendClassInput& InterfaceInput) { return FMetasoundFrontendVertex::IsFunctionalEquivalent(Input, InterfaceInput); };
869       Если (Interface.Inputs.ContainsByPredicate(IsInput))
871         Если (OutInterface)
873           Записывает в *OutInterface значение MoveTemp(Interface)
875         Возвращает true
881 Если (OutInterface)
883   Записывает в *OutInterface значение { }
885 Возвращает false
```

<a id="sym-677438"></a>

## UMetasoundEditorGraphInput::IsInterfaceMember::__anona745d2d20402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 865 · function

```
UMetasoundEditorGraphInput::IsInterfaceMember::__anona745d2d20402(const FMetasoundFrontendClassInput& InterfaceInput)
```

Лямбда AST · строки 865–867

```
864 Захват лямбды — [&Input]
866 Возвращает FMetasoundFrontendVertex::IsFunctionalEquivalent(Input, InterfaceInput)
```

<a id="sym-677439"></a>

## UMetasoundEditorGraphInput::SetSortOrderIndex

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 888 · function

```
void UMetasoundEditorGraphInput::SetSortOrderIndex(int32 InSortOrderIndex)
```

AST с фрагментами · строки 888–904

```
890 Объявляет — using namespace Metasound::Editor;
891 Объявляет — using namespace Metasound::Frontend;
893 Объявляет — UMetasoundEditorGraph* MetaSoundGraph = GetOwningGraph();
894 Вызывает check(MetaSoundGraph)
896 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FGraphHandle GraphHandle = MetaSoundGraph->GetGraphHandle();
898 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS FConstNodeHandle NodeHandle = GetConstNodeHandle();
900 Объявляет — const Metasound::FVertexName& NodeName = NodeHandle->GetNodeName();
902 Вызывает GraphHandle->SetSortOrderIndexForInput(NodeName, InSortOrderIndex)
903 Вызывает FGraphBuilder::GetOutermostMetaSoundChecked(*MetaSoundGraph).GetModifyContext().AddMemberIDsModified({ GetMemberID() })
```

<a id="sym-677440"></a>

## UMetasoundEditorGraphInput::ResetToClassDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 906 · function

```
void UMetasoundEditorGraphInput::ResetToClassDefault()
```

AST · строки 906–926

```
908 Объявляет — using namespace Metasound;
909 Объявляет — using namespace Metasound::Editor;
911 Если (ensure(Literal))
913   Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = GetFrontendBuilderChecked();
915   Вызывает Builder.CastDocumentObjectChecked<UObject>().Modify()
916   Вызывает Literal->Modify()
918   Объявляет — const FName MemberName = GetMemberName();
919   Вызывает Builder.ResetGraphInputDefault(MemberName)
921   Объявляет — constexpr bool bPostTransaction = false;
922   Вызывает UpdateFrontendDefaultLiteral(bPostTransaction)
924   Вызывает GraphPrivate::UpdatePreviewParameter(GetOwningGraph(), MemberName, *Literal)
```

<a id="sym-677441"></a>

## UMetasoundEditorGraphInput::SetDataType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 928 · function

```
void UMetasoundEditorGraphInput::SetDataType(FName InNewType,bool bPostTransaction)
```

AST · строки 928–963

```
930 Объявляет — using namespace Metasound::Editor;
931 Объявляет — using namespace Metasound::Frontend;
933 Если (InNewType != GetDataType())
935   Если (UMetasoundEditorGraph* Graph = GetOwningGraph())
937     Объявляет — UObject& MetaSound = Graph->GetMetasoundChecked();
938     Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetGraphInputData", "Set MetaSound Graph Input DataType"), bPostTransaction);
939     Вызывает MetaSound.Modify()
940     Вызывает Graph->Modify()
941     Вызывает Modify()
943     Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = GetFrontendBuilderChecked();
944     Объявляет — const bool bSuccess = Builder.SetGraphInputDataType(GetMemberName(), InNewType);
945     Вызывает ensure(bSuccess)
948     Записывает в TypeName значение InNewType
950     Если (const FMetasoundFrontendNode* Node = Builder.FindNode(NodeID); ensure(Node))
952       Если (const FMetasoundFrontendClass* Dependency = Builder.FindDependency(Node->ClassID); ensure(Dependency))
954         Записывает в ClassName значение Dependency->Metadata.GetClassName()
958     Вызывает InitializeLiteral()
960     Вызывает FGraphBuilder::RegisterGraphWithFrontend(MetaSound)
```

<a id="sym-677442"></a>

## UMetasoundEditorGraphInput::SetDescription

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 965 · function

```
void UMetasoundEditorGraphInput::SetDescription(const FText & InDescription,bool bPostTransaction)
```

AST · строки 965–986

```
967 Объявляет — using namespace Metasound::Editor;
968 Объявляет — using namespace Metasound::Frontend;
970 Объявляет — UMetasoundEditorGraph* Graph = GetOwningGraph();
971 Если (!ensure(Graph))
973   Завершает вызов без значения
976 Объявляет — const FText TransactionLabel = FText::Format(GraphPrivate::SetMemberDescriptionTransactionLabelFormat, GetGraphMemberLabel(), GetDisplayName());
977 Объявляет — const FScopedTransaction Transaction(TransactionLabel, bPostTransaction);
979 Вызывает Graph->Modify()
980 Вызывает Graph->GetMetasoundChecked().Modify()
981 Вызывает GetFrontendBuilderChecked().SetGraphInputDescription(GetMemberName(), InDescription)
982 Записывает в Breadcrumb.Description значение InDescription
983 Вызывает Graph->RegisterGraphWithFrontend()
985 Вызывает Super::SetDescription(InDescription, bPostTransaction)
```

<a id="sym-677443"></a>

## UMetasoundEditorGraphInput::SetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 988 · function

```
void UMetasoundEditorGraphInput::SetDisplayName(const FText & InNewName,bool bPostTransaction)
```

AST · строки 988–1027

```
990 Объявляет — using namespace Metasound::Editor;
991 Объявляет — using namespace Metasound::Frontend;
993 Объявляет — UMetasoundEditorGraph* Graph = GetOwningGraph();
994 Если (!ensure(Graph))
996   Завершает вызов без значения
999 Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = GetFrontendBuilderChecked();
1000 Объявляет — const FMetasoundFrontendClassInput* Input = DocBuilder.FindGraphInput(GetMemberName());
1001 Если (!Input || Input->Metadata.GetDisplayName().EqualTo(InNewName))
1003   Завершает вызов без значения
1006 Объявляет — const FText TransactionLabel = FText::Format(GraphPrivate::SetMemberDisplayNameTransactionLabelFormat, GetGraphMemberLabel(), GetDisplayName(), InNewName);
1007 Объявляет — const FScopedTransaction Transaction(TransactionLabel, bPostTransaction);
1009 Вызывает Graph->Modify()
1010 Вызывает Graph->GetMetasoundChecked().Modify()
1012 Вызывает DocBuilder.SetGraphInputDisplayName(Input->Name, InNewName)
1014 Объявляет — const TArray<UMetasoundEditorGraphMemberNode*> Nodes = GetNodes();
1015 Перебор — for (UMetasoundEditorGraphMemberNode* Node : Nodes)
1017   Объявляет — const TArray<UEdGraphPin*>& Pins = Node->GetAllPins();
1018   Вызывает ensure(Pins.Num() == 1)
1020   Перебор — for (UEdGraphPin* Pin : Pins)
1022     Записывает в Pin->PinFriendlyName значение InNewName
1026 Вызывает Graph->RegisterGraphWithFrontend()
```

<a id="sym-677444"></a>

## UMetasoundEditorGraphInput::SetVertexAccessType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1029 · function

```
void UMetasoundEditorGraphInput::SetVertexAccessType(EMetasoundFrontendVertexAccessType InNewAccessType,bool bPostTransaction)
```

AST · строки 1029–1056

```
1031 Объявляет — using namespace Metasound::Editor;
1032 Объявляет — using namespace Metasound::Frontend;
1034 Если (InNewAccessType != GetVertexAccessType())
1036   Если (UMetasoundEditorGraph* Graph = GetOwningGraph(); ensure(Graph))
1038     Объявляет — const FScopedTransaction Transaction(FText::Format(GraphPrivate::SetMemberAccessTypeTransactionLabelFormat, GetGraphMemberLabel(), GetDisplayName()), bPostTransaction);
1039     Вызывает Graph->GetMetasoundChecked().Modify()
1040     Вызывает Graph->Modify()
1041     Вызывает Modify()
1043     Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = GetFrontendBuilderChecked();
1044     Вызывает DocBuilder.SetGraphInputAccessType(GetMemberName(), InNewAccessType)
1046     Если (const FMetasoundFrontendNode* Node = GetFrontendNode(); ensure(Node))
1048       Если (const FMetasoundFrontendClass* Class = DocBuilder.FindDependency(Node->ClassID); ensure(Class))
1050         Записывает в ClassName значение Class->Metadata.GetClassName()
1053     Вызывает Graph->RegisterGraphWithFrontend()
```

<a id="sym-677445"></a>

## UMetasoundEditorGraphInput::SetMemberName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1058 · function

```
void UMetasoundEditorGraphInput::SetMemberName(const FName & InNewName,bool bPostTransaction)
```

AST · строки 1058–1073

```
1062 Если (UMetasoundEditorGraph* Graph = GetOwningGraph())
1064   Если (GEditor && Graph->IsPreviewing())
1066     Вызывает GEditor->ResetPreviewAudioComponent()
1071 Объявляет — constexpr bool bPropagateToPinNames = false;
1072 Вызывает SetMemberNameInternal(InNewName, bPropagateToPinNames, bPostTransaction)
```

<a id="sym-677446"></a>

## UMetasoundEditorGraphInput::RenameFrontendMemberInternal

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1075 · function

```
bool UMetasoundEditorGraphInput::RenameFrontendMemberInternal(FMetaSoundFrontendDocumentBuilder & Builder,FName OldName,FName InNewName) const
```

Возвращает результат Builder.SetGraphInputName с аргументами OldName, InNewName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1075–1078

```
1077 Возвращает Builder.SetGraphInputName(OldName, InNewName)
```

<a id="sym-677447"></a>

## UMetasoundEditorGraphInput::Synchronize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1080 · function

```
bool UMetasoundEditorGraphInput::Synchronize()
```

AST · строки 1080–1090

```
1082 Объявляет — bool bModified = Super::Synchronize();
1084 Если (ensure(Literal))
1086   Обновляет bModified операцией |= с Literal->Synchronize()
1089 Возвращает bModified
```

<a id="sym-677448"></a>

## UMetasoundEditorGraphInput::CacheBreadcrumb

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1092 · function

```
void UMetasoundEditorGraphInput::CacheBreadcrumb()
```

AST · строки 1092–1104

```
1094 Вызывает Super::CacheBreadcrumb()
1096 Объявляет — const FMetaSoundFrontendDocumentBuilder& Builder = GetFrontendBuilderChecked();
1097 Если (const FMetasoundFrontendClassInput* Input = Builder.FindGraphInput(GetMemberName()))
1099   Вызывает Input->IterateDefaults([this](const FGuid& InPageID, const FMetasoundFrontendLiteral& InLiteral) { Breadcrumb.DefaultLiterals.Add(InPageID, InLiteral); })
```

<a id="sym-677449"></a>

## UMetasoundEditorGraphInput::CacheBreadcrumb::__anona745d2d20502

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1100 · function

```
UMetasoundEditorGraphInput::CacheBreadcrumb::__anona745d2d20502(const FGuid& InPageID, const FMetasoundFrontendLiteral& InLiteral)
```

Лямбда AST · строки 1100–1102

```
1099 Захват лямбды — [this]
1101 Вызывает Breadcrumb.DefaultLiterals.Add(InPageID, InLiteral)
```

<a id="sym-677450"></a>

## UMetasoundEditorGraphInput::UpdateFrontendDefaultLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1106 · function

```
void UMetasoundEditorGraphInput::UpdateFrontendDefaultLiteral(bool bPostTransaction,const FGuid * InPageID,EMetaSoundLiteralChangeType InChangeType)
```

AST · строки 1106–1152

```
1108 Объявляет — using namespace Metasound::Editor;
1110 Если (Literal)
1112   Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = GetFrontendBuilderChecked();
1114   Объявляет — const FScopedTransaction Transaction(FText::Format(GraphPrivate::SetMemberDefaultTransactionLabelFormat, GetGraphMemberLabel(), GetDisplayName()), bPostTransaction);
1115   Вызывает Builder.CastDocumentObjectChecked<UObject>().Modify()
1116   Вызывает Literal->Modify()
1118   Объявляет — const FName MemberName = GetMemberName();
1119   Если (InPageID)
1121     Объявляет — FMetasoundFrontendLiteral Default;
1122     Если (Literal->TryFindDefault(Default, InPageID))
1124       Объявляет — const FMetasoundFrontendLiteral* ExistingDefault = Builder.GetGraphInputDefault(MemberName, InPageID);
1125       Если (!ExistingDefault || *ExistingDefault != Default)
1127         Вызывает Builder.SetGraphInputDefault(MemberName, Default, InPageID, InChangeType)
1131   Иначе
1133     Объявляет — bool bDefaultsModified = false;
1134     Объявляет — TArray<FMetasoundFrontendClassInputDefault> NewDefaults;
1135     Вызывает Literal->IterateDefaults([&NewDefaults, &MemberName, &Builder, &bDefaultsModified](const FGuid& PageID, FMetasoundFrontendLiteral Default) { const FMetasoundFrontendLiteral* ExistingDefault = Builder.GetGraphInputDefault(MemberName, &PageID); if (!ExistingDefault || *ExistingDefault != Default) { bDefaultsModified |= true; } NewDefaults.Add(FMetasoundFrontendClassInputDefault(PageID, MoveTemp(Default))); })
1145     Объявляет — const FMetasoundFrontendClassInput* GraphInput = Builder.FindGraphInput(MemberName);
1146     Если (!GraphInput || bDefaultsModified || NewDefaults.Num() != GraphInput->GetDefaults().Num())
1148       Вызывает Builder.SetGraphInputDefaults(MemberName, MoveTemp(NewDefaults), InChangeType)
```

<a id="sym-677451"></a>

## UMetasoundEditorGraphInput::UpdateFrontendDefaultLiteral::__anona745d2d20602

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1136 · function

```
UMetasoundEditorGraphInput::UpdateFrontendDefaultLiteral::__anona745d2d20602(const FGuid& PageID, FMetasoundFrontendLiteral Default)
```

Лямбда AST · строки 1136–1143

```
1135 Захват лямбды — [&NewDefaults, &MemberName, &Builder, &bDefaultsModified]
1137 Объявляет — const FMetasoundFrontendLiteral* ExistingDefault = Builder.GetGraphInputDefault(MemberName, &PageID);
1138 Если (!ExistingDefault || *ExistingDefault != Default)
1140   Обновляет bDefaultsModified операцией |= с true
1142 Вызывает NewDefaults.Add(FMetasoundFrontendClassInputDefault(PageID, MoveTemp(Default)))
```

<a id="sym-677452"></a>

## UMetasoundEditorGraphInput::GetVertexAccessType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1154 · function

```
EMetasoundFrontendVertexAccessType UMetasoundEditorGraphInput::GetVertexAccessType() const
```

AST · строки 1154–1169

```
1156 Если (Breadcrumb.AccessType != EMetasoundFrontendVertexAccessType::Unset)
1158   Возвращает Breadcrumb.AccessType
1161 Объявляет — const FName MemberName = GetMemberName();
1162 Объявляет — const FMetaSoundFrontendDocumentBuilder& Builder = GetFrontendBuilderChecked();
1163 Если (const FMetasoundFrontendClassInput* Input = Builder.FindGraphInput(MemberName))
1165   Возвращает Input->AccessType
1168 Возвращает EMetasoundFrontendVertexAccessType::Reference
```

<a id="sym-677453"></a>

## UMetasoundEditorGraphOutput::GetDescription

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1171 · function

```
FText UMetasoundEditorGraphOutput::GetDescription() const
```

AST · строки 1171–1185

```
1173 Если (!Breadcrumb.Description.IsEmpty())
1175   Возвращает Breadcrumb.Description
1178 Объявляет — const FMetaSoundFrontendDocumentBuilder& Builder = GetFrontendBuilderChecked();
1179 Если (const FMetasoundFrontendClassOutput* Output = Builder.FindGraphOutput(GetMemberName()))
1181   Возвращает Output->Metadata.GetDescription()
1184 Возвращает { }
```

<a id="sym-677454"></a>

## UMetasoundEditorGraphOutput::GetFrontendClassVertex

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1187 · function

```
const FMetasoundFrontendClassVertex * UMetasoundEditorGraphOutput::GetFrontendClassVertex() const
```

AST · строки 1187–1190

```
1189 Возвращает GetFrontendBuilderChecked().FindGraphOutput(GetMemberName())
```

<a id="sym-677455"></a>

## UMetasoundEditorGraphOutput::GetSortOrderIndex

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1192 · function

```
int32 UMetasoundEditorGraphOutput::GetSortOrderIndex() const
```

AST · строки 1192–1202

```
1194 Объявляет — using namespace Metasound::Editor;
1195 Объявляет — using namespace Metasound::Frontend;
1197 Объявляет — const UMetasoundEditorGraph* MetaSoundGraph = GetOwningGraph();
1198 Объявляет — FConstGraphHandle GraphHandle = MetaSoundGraph->GetGraphHandle();
1199 Объявляет — FConstNodeHandle NodeHandle = GetConstNodeHandle();
1200 Объявляет — const Metasound::FVertexName& NodeName = NodeHandle->GetNodeName();
1201 Возвращает GraphHandle->GetSortOrderIndexForOutput(NodeName)
```

<a id="sym-677456"></a>

## UMetasoundEditorGraphOutput::IsInterfaceMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1204 · function

```
bool UMetasoundEditorGraphOutput::IsInterfaceMember(FMetasoundFrontendInterface * OutInterface) const
```

AST · строки 1204–1242

```
1206 Объявляет — using namespace Metasound::Frontend;
1208 Объявляет — FMetasoundFrontendInterface Interface;
1209 Если (NameContainsInterfaceNamespace(&Interface))
1212   Объявляет — const UObject& MetaSoundObject = GetOwningGraph()->GetMetasoundChecked();
1213   Объявляет — const FMetasoundAssetBase* MetaSoundAsset = Metasound::IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(&MetaSoundObject);
1214   Если (MetaSoundAsset && MetaSoundAsset->IsInterfaceDeclared(Interface.Metadata.Version))
1217     Если (const FMetasoundFrontendNode* OutputNode = GetFrontendNode())
1219       Объявляет — const FMetasoundFrontendVertex& Output = OutputNode->Interface.Outputs.Last();
1220       Объявляет — auto IsOutput = [&Output](const FMetasoundFrontendClassOutput& InterfaceOutput) { return FMetasoundFrontendVertex::IsFunctionalEquivalent(Output, InterfaceOutput); };
1225       Если (Interface.Outputs.ContainsByPredicate(IsOutput))
1227         Если (OutInterface)
1229           Записывает в *OutInterface значение MoveTemp(Interface)
1231         Возвращает true
1237 Если (OutInterface)
1239   Записывает в *OutInterface значение { }
1241 Возвращает false
```

<a id="sym-677457"></a>

## UMetasoundEditorGraphOutput::IsInterfaceMember::__anona745d2d20702

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1221 · function

```
UMetasoundEditorGraphOutput::IsInterfaceMember::__anona745d2d20702(const FMetasoundFrontendClassOutput& InterfaceOutput)
```

Лямбда AST · строки 1221–1223

```
1220 Захват лямбды — [&Output]
1222 Возвращает FMetasoundFrontendVertex::IsFunctionalEquivalent(Output, InterfaceOutput)
```

<a id="sym-677458"></a>

## UMetasoundEditorGraphOutput::SetSortOrderIndex

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1244 · function

```
void UMetasoundEditorGraphOutput::SetSortOrderIndex(int32 InSortOrderIndex)
```

AST с фрагментами · строки 1244–1261

```
1246 Объявляет — using namespace Metasound::Editor;
1247 Объявляет — using namespace Metasound::Frontend;
1249 Объявляет — UMetasoundEditorGraph* MetaSoundGraph = GetOwningGraph();
1250 Вызывает check(MetaSoundGraph)
1252 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FGraphHandle GraphHandle = MetaSoundGraph->GetGraphHandle();
1254 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS FConstNodeHandle NodeHandle = GetConstNodeHandle();
1257 Объявляет — const Metasound::FVertexName& NodeName = NodeHandle->GetNodeName();
1259 Вызывает GraphHandle->SetSortOrderIndexForOutput(NodeName, InSortOrderIndex)
1260 Вызывает FGraphBuilder::GetOutermostMetaSoundChecked(*MetaSoundGraph).GetModifyContext().AddMemberIDsModified({ GetMemberID() })
```

<a id="sym-677459"></a>

## UMetasoundEditorGraphOutput::GetGraphMemberLabel

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1263 · function

```
const FText & UMetasoundEditorGraphOutput::GetGraphMemberLabel() const
```

Границы Ctags · строки 1263–1267

```
1265 Объявляет — static const FText Label = LOCTEXT("GraphMemberLabel_Output", "Output");
1266 Возвращает Label
```

<a id="sym-677460"></a>

## UMetasoundEditorGraphOutput::ResetToClassDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1269 · function

```
void UMetasoundEditorGraphOutput::ResetToClassDefault()
```

AST · строки 1269–1285

```
1271 Объявляет — using namespace Metasound;
1272 Объявляет — using namespace Metasound::Editor;
1273 Объявляет — using namespace Metasound::Frontend;
1275 Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = GetFrontendBuilderChecked();
1276 Объявляет — TArray<UMetasoundEditorGraphMemberNode*> Nodes = GetNodes();
1277 Перебор — for (UMetasoundEditorGraphMemberNode* Node : Nodes)
1279   Объявляет — TArray<const FMetasoundFrontendVertex*> InputVertices = Builder.FindNodeInputs(Node->GetNodeID());
1280   Если (ensure(InputVertices.Num() == 1))
1282     Вызывает Builder.RemoveNodeInputDefault(Node->GetNodeID(), InputVertices.Last()->VertexID)
```

<a id="sym-677461"></a>

## UMetasoundEditorGraphOutput::SetDataType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1287 · function

```
void UMetasoundEditorGraphOutput::SetDataType(FName InNewType,bool bPostTransaction)
```

AST · строки 1287–1314

```
1289 Объявляет — using namespace Metasound::Editor;
1290 Объявляет — using namespace Metasound::Frontend;
1292 Если (InNewType != GetDataType())
1294   Если (UMetasoundEditorGraph* Graph = GetOwningGraph())
1296     Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetGraphOutputData", "Set MetaSound Graph Output DataType"), bPostTransaction);
1297     Вызывает Graph->GetMetasoundChecked().Modify()
1298     Вызывает Graph->Modify()
1299     Вызывает Modify()
1301     Объявляет — EMetaSoundBuilderResult Result = EMetaSoundBuilderResult::Failed;
1302     Вызывает Graph->GetBuilderChecked().SetGraphOutputDataType(GetMemberName(), InNewType, Result)
1303     Вызывает ensure(Result == EMetaSoundBuilderResult::Succeeded)
1306     Записывает в TypeName значение InNewType
1307     Записывает в ClassName значение GetConstNodeHandle()->GetClassMetadata().GetClassName()
1309     Вызывает InitializeLiteral()
1311     Вызывает Graph->RegisterGraphWithFrontend()
```

<a id="sym-677462"></a>

## UMetasoundEditorGraphOutput::SetDescription

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1316 · function

```
void UMetasoundEditorGraphOutput::SetDescription(const FText & InDescription,bool bPostTransaction)
```

AST · строки 1316–1336

```
1318 Объявляет — using namespace Metasound::Editor;
1319 Объявляет — using namespace Metasound::Frontend;
1321 Объявляет — UMetasoundEditorGraph* Graph = GetOwningGraph();
1322 Если (!ensure(Graph))
1324   Завершает вызов без значения
1327 Объявляет — const FText TransactionLabel = FText::Format(GraphPrivate::SetMemberDescriptionTransactionLabelFormat, GetGraphMemberLabel(), GetDisplayName());
1328 Объявляет — const FScopedTransaction Transaction(TransactionLabel, bPostTransaction);
1330 Вызывает Graph->Modify()
1331 Вызывает Graph->GetMetasoundChecked().Modify()
1332 Вызывает GetFrontendBuilderChecked().SetGraphOutputDescription(GetMemberName(), InDescription)
1333 Вызывает Graph->RegisterGraphWithFrontend()
1335 Вызывает Super::SetDescription(InDescription, bPostTransaction)
```

<a id="sym-677463"></a>

## UMetasoundEditorGraphOutput::SetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1338 · function

```
void UMetasoundEditorGraphOutput::SetDisplayName(const FText & InNewName,bool bPostTransaction)
```

AST · строки 1338–1377

```
1340 Объявляет — using namespace Metasound::Editor;
1341 Объявляет — using namespace Metasound::Frontend;
1343 Объявляет — UMetasoundEditorGraph* Graph = GetOwningGraph();
1344 Если (!ensure(Graph))
1346   Завершает вызов без значения
1349 Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = GetFrontendBuilderChecked();
1350 Объявляет — const FMetasoundFrontendClassOutput* Output = DocBuilder.FindGraphOutput(GetMemberName());
1351 Если (!Output || Output->Metadata.GetDisplayName().EqualTo(InNewName))
1353   Завершает вызов без значения
1356 Объявляет — const FText TransactionLabel = FText::Format(GraphPrivate::SetMemberDisplayNameTransactionLabelFormat, GetGraphMemberLabel(), GetDisplayName(), InNewName);
1357 Объявляет — const FScopedTransaction Transaction(TransactionLabel, bPostTransaction);
1359 Вызывает Graph->Modify()
1360 Вызывает Graph->GetMetasoundChecked().Modify()
1362 Вызывает DocBuilder.SetGraphOutputDisplayName(Output->Name, InNewName)
1364 Объявляет — const TArray<UMetasoundEditorGraphMemberNode*> Nodes = GetNodes();
1365 Перебор — for (UMetasoundEditorGraphMemberNode* Node : Nodes)
1367   Объявляет — const TArray<UEdGraphPin*>& Pins = Node->GetAllPins();
1368   Вызывает ensure(Pins.Num() == 1)
1370   Перебор — for (UEdGraphPin* Pin : Pins)
1372     Записывает в Pin->PinFriendlyName значение InNewName
1376 Вызывает Graph->RegisterGraphWithFrontend()
```

<a id="sym-677464"></a>

## UMetasoundEditorGraphOutput::SetVertexAccessType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1379 · function

```
void UMetasoundEditorGraphOutput::SetVertexAccessType(EMetasoundFrontendVertexAccessType InNewAccessType,bool bPostTransaction)
```

AST · строки 1379–1406

```
1381 Объявляет — using namespace Metasound::Editor;
1382 Объявляет — using namespace Metasound::Frontend;
1384 Если (InNewAccessType != GetVertexAccessType())
1386   Если (UMetasoundEditorGraph* Graph = GetOwningGraph(); ensure(Graph))
1388     Объявляет — const FScopedTransaction Transaction(FText::Format(GraphPrivate::SetMemberAccessTypeTransactionLabelFormat, GetGraphMemberLabel(), GetDisplayName()), bPostTransaction);
1389     Вызывает Graph->GetMetasoundChecked().Modify()
1390     Вызывает Graph->Modify()
1391     Вызывает Modify()
1393     Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = GetFrontendBuilderChecked();
1394     Вызывает DocBuilder.SetGraphOutputAccessType(GetMemberName(), InNewAccessType)
1396     Если (const FMetasoundFrontendNode* Node = GetFrontendNode(); ensure(Node))
1398       Если (const FMetasoundFrontendClass* Class = DocBuilder.FindDependency(Node->ClassID); ensure(Class))
1400         Записывает в ClassName значение Class->Metadata.GetClassName()
1403     Вызывает Graph->RegisterGraphWithFrontend()
```

<a id="sym-677465"></a>

## UMetasoundEditorGraphOutput::UpdateFrontendDefaultLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1408 · function

```
void UMetasoundEditorGraphOutput::UpdateFrontendDefaultLiteral(bool bPostTransaction,const FGuid * InPageID,EMetaSoundLiteralChangeType InChangeType)
```

AST · строки 1408–1446

```
1410 Объявляет — using namespace Metasound;
1411 Объявляет — using namespace Metasound::Editor;
1412 Объявляет — using namespace Metasound::Frontend;
1414 Объявляет — UObject* Metasound = nullptr;
1415 Объявляет — UMetasoundEditorGraph* MetaSoundGraph = GetOwningGraph();
1416 Если (ensure(MetaSoundGraph))
1418   Записывает в Metasound значение MetaSoundGraph->GetMetasound()
1421 Если (!ensure(Metasound))
1423   Завершает вызов без значения
1426 Если (!ensure(Literal))
1428   Завершает вызов без значения
1432 Объявляет — FMetasoundFrontendLiteral DefaultLiteral;
1433 Если (ensure(Literal->TryFindDefault(DefaultLiteral)))
1435   Объявляет — const FScopedTransaction Transaction(FText::Format(GraphPrivate::SetMemberDefaultTransactionLabelFormat, GetGraphMemberLabel(), GetDisplayName()), bPostTransaction);
1436   Вызывает Metasound->Modify()
1438   Если (const FMetasoundFrontendNode* FrontendNode = GetFrontendNode())
1440     Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = GetFrontendBuilderChecked();
1441     Объявляет — const FGuid& VertexID = FrontendNode->Interface.Inputs.Last().VertexID;
1442     Объявляет — const FMetasoundFrontendVertexHandle VertexHandle { NodeID, VertexID };
1443     Вызывает GraphPrivate::SetOrClearIfLiteralMatchesNodeVertexDefault(Builder, VertexHandle, DefaultLiteral)
```

<a id="sym-677466"></a>

## UMetasoundEditorGraphOutput::GetVertexAccessType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1448 · function

```
EMetasoundFrontendVertexAccessType UMetasoundEditorGraphOutput::GetVertexAccessType() const
```

AST · строки 1448–1463

```
1450 Если (Breadcrumb.AccessType != EMetasoundFrontendVertexAccessType::Unset)
1452   Возвращает Breadcrumb.AccessType
1455 Объявляет — const FName MemberName = GetMemberName();
1456 Объявляет — const FMetaSoundFrontendDocumentBuilder& Builder = GetFrontendBuilderChecked();
1457 Если (const FMetasoundFrontendClassOutput* Output = Builder.FindGraphOutput(MemberName))
1459   Возвращает Output->AccessType
1462 Возвращает EMetasoundFrontendVertexAccessType::Reference
```

<a id="sym-677467"></a>

## UMetasoundEditorGraphOutput::GetSectionID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1465 · function

```
Metasound::Editor::ENodeSection UMetasoundEditorGraphOutput::GetSectionID() const
```

AST · строки 1465–1468

```
1467 Возвращает Metasound::Editor::ENodeSection::Outputs
```

<a id="sym-677468"></a>

## UMetasoundEditorGraphOutput::Synchronize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1470 · function

```
bool UMetasoundEditorGraphOutput::Synchronize()
```

AST · строки 1470–1516

```
1472 Объявляет — using namespace Metasound;
1474 Объявляет — bool bModified = Super::Synchronize();
1476 Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = GetFrontendBuilderChecked();
1477 Объявляет — const FName MemberName = GetMemberName();
1478 Если (const FMetasoundFrontendClassOutput* ClassOutput = Builder.FindGraphOutput(MemberName))
1480   Если (ensure(Literal))
1482     Объявляет — TOptional<FMetasoundFrontendLiteral> NewDefault;
1483     Если (const FMetasoundFrontendNode* OutputNode = Builder.FindGraphOutputNode(GetMemberName()); ensure(OutputNode))
1485       Объявляет — FMetasoundFrontendLiteral DefaultLiteral;
1486       Вызывает Literal->TryFindDefault(DefaultLiteral)
1487       Если (!OutputNode->InputLiterals.IsEmpty())
1489         Объявляет — const FMetasoundFrontendVertexLiteral& VertexLiteral = OutputNode->InputLiterals.Last();
1490         Если (!VertexLiteral.Value.IsEqual(DefaultLiteral))
1492           Записывает в NewDefault значение VertexLiteral.Value
1495       Иначе
1497         Объявляет — FMetasoundFrontendLiteral TypeDefault;
1498         Вызывает TypeDefault.SetFromLiteral(Frontend::IDataTypeRegistry::Get().CreateDefaultLiteral(TypeName))
1499         Если (!TypeDefault.IsEqual(DefaultLiteral))
1501           Записывает в NewDefault значение TypeDefault
1506     Если (NewDefault.IsSet())
1508       Записывает в bModified значение true
1509       Вызывает Literal->ResetDefaults()
1510       Вызывает Literal->SetFromLiteral(*NewDefault)
1515 Возвращает bModified
```

<a id="sym-677469"></a>

## UMetasoundEditorGraphOutput::RenameFrontendMemberInternal

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1518 · function

```
bool UMetasoundEditorGraphOutput::RenameFrontendMemberInternal(FMetaSoundFrontendDocumentBuilder & Builder,FName OldName,FName InNewName) const
```

Возвращает результат Builder.SetGraphOutputName с аргументами OldName, InNewName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1518–1521

```
1520 Возвращает Builder.SetGraphOutputName(OldName, InNewName)
```

<a id="sym-677470"></a>

## UMetasoundEditorGraphVariable::InitMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1523 · function

```
void UMetasoundEditorGraphVariable::InitMember(FName InDataType,const FMetasoundFrontendLiteral & InDefaultLiteral,FGuid InVariableID)
```

AST · строки 1523–1534

```
1525 Записывает в TypeName значение InDataType
1526 Записывает в VariableID значение InVariableID
1528 Вызывает InitializeLiteral()
1530 Если (ensure(Literal))
1532   Вызывает Literal->SetFromLiteral(InDefaultLiteral)
```

<a id="sym-677471"></a>

## UMetasoundEditorGraphVariable::GetGraphMemberLabel

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1536 · function

```
const FText & UMetasoundEditorGraphVariable::GetGraphMemberLabel() const
```

Границы Ctags · строки 1536–1540

```
1538 Объявляет — static const FText Label = LOCTEXT("GraphMemberLabel_Variable", "Variable");
1539 Возвращает Label
```

<a id="sym-677472"></a>

## UMetasoundEditorGraphVariable::CacheBreadcrumb

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1542 · function

```
void UMetasoundEditorGraphVariable::CacheBreadcrumb()
```

AST · строки 1542–1552

```
1544 Записывает в Breadcrumb значение { }
1546 Если (const FMetasoundFrontendVariable* Variable = GetFrontendVariable())
1548   Записывает в Breadcrumb.MemberName значение Variable->Name
1549   Записывает в Breadcrumb.DefaultLiteral значение Variable->Literal
1550   Записывает в Breadcrumb.Description значение Variable->Description
```

<a id="sym-677473"></a>

## UMetasoundEditorGraphVariable::GetVariableHandle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1554 · function

```
Metasound::Frontend::FVariableHandle UMetasoundEditorGraphVariable::GetVariableHandle()
```

AST · строки 1554–1560

```
1556 Объявляет — using namespace Metasound;
1558 Объявляет — FMetasoundAssetBase& MetasoundAsset = Editor::FGraphBuilder::GetOutermostMetaSoundChecked(*this);
1559 Возвращает MetasoundAsset.GetRootGraphHandle()->FindVariable(VariableID)
```

<a id="sym-677474"></a>

## UMetasoundEditorGraphVariable::GetConstVariableHandle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1562 · function

```
Metasound::Frontend::FConstVariableHandle UMetasoundEditorGraphVariable::GetConstVariableHandle() const
```

AST · строки 1562–1568

```
1564 Объявляет — using namespace Metasound;
1566 Объявляет — const FMetasoundAssetBase& MetaSound = Editor::FGraphBuilder::GetOutermostConstMetaSoundChecked(*this);
1567 Возвращает MetaSound.GetRootGraphHandle()->FindVariable(VariableID)
```

<a id="sym-677475"></a>

## UMetasoundEditorGraphVariable::SetMemberName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1570 · function

```
void UMetasoundEditorGraphVariable::SetMemberName(const FName & InNewName,bool bPostTransaction)
```

AST · строки 1570–1589

```
1572 Объявляет — using namespace Metasound::Editor;
1574 Объявляет — UMetasoundEditorGraph* Graph = GetOwningGraph();
1575 Если (!ensure(Graph))
1577   Завершает вызов без значения
1580 Объявляет — const FName OldName = GetMemberName();
1581 Объявляет — const FText TransactionLabel = FText::Format(GraphPrivate::SetMemberNameTransactionLabelFormat, GetGraphMemberLabel(), FText::FromName(OldName), FText::FromName(InNewName));
1582 Объявляет — const FScopedTransaction Transaction(TransactionLabel, bPostTransaction);
1584 Вызывает Graph->Modify()
1585 Объявляет — UObject& MetaSound = Graph->GetMetasoundChecked();
1586 Вызывает MetaSound.Modify()
1588 Вызывает Graph->GetBuilderChecked().GetBuilder().SetGraphVariableName(OldName, InNewName)
```

<a id="sym-677476"></a>

## UMetasoundEditorGraphVariable::GetMemberID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1591 · function

```
FGuid UMetasoundEditorGraphVariable::GetMemberID() const
```

AST · строки 1591–1594

```
1593 Возвращает VariableID
```

<a id="sym-677477"></a>

## UMetasoundEditorGraphVariable::GetMemberName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1596 · function

```
FName UMetasoundEditorGraphVariable::GetMemberName() const
```

AST · строки 1596–1609

```
1598 Если (!Breadcrumb.MemberName.IsNone())
1600   Возвращает Breadcrumb.MemberName
1603 Если (const FMetasoundFrontendVariable* Variable = GetFrontendVariable())
1605   Возвращает Variable->Name
1608 Возвращает { }
```

<a id="sym-677478"></a>

## UMetasoundEditorGraphVariable::GetSectionID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1611 · function

```
Metasound::Editor::ENodeSection UMetasoundEditorGraphVariable::GetSectionID() const
```

AST · строки 1611–1614

```
1613 Возвращает Metasound::Editor::ENodeSection::Variables
```

<a id="sym-677479"></a>

## UMetasoundEditorGraphVariable::GetDescription

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1616 · function

```
FText UMetasoundEditorGraphVariable::GetDescription() const
```

AST · строки 1616–1629

```
1618 Если (!Breadcrumb.Description.IsEmpty())
1620   Возвращает Breadcrumb.Description
1623 Если (const FMetasoundFrontendVariable* Variable = GetFrontendVariable())
1625   Возвращает Variable->Description
1628 Возвращает { }
```

<a id="sym-677480"></a>

## UMetasoundEditorGraphVariable::SetDescription

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1631 · function

```
void UMetasoundEditorGraphVariable::SetDescription(const FText & InDescription,bool bPostTransaction)
```

AST · строки 1631–1646

```
1633 Объявляет — using namespace Metasound::Editor;
1635 Объявляет — const FText TransactionLabel = FText::Format(GraphPrivate::SetMemberDescriptionTransactionLabelFormat, GetGraphMemberLabel(), GetDisplayName());
1636 Объявляет — const FScopedTransaction Transaction(TransactionLabel, bPostTransaction);
1638 Если (UMetasoundEditorGraph* Graph = GetOwningGraph())
1640   Вызывает Graph->Modify()
1641   Объявляет — UObject& MetaSound = Graph->GetMetasoundChecked();
1642   Вызывает MetaSound.Modify()
1644   Вызывает Graph->GetBuilderChecked().GetBuilder().SetGraphVariableDescription(GetMemberName(), InDescription)
```

<a id="sym-677481"></a>

## UMetasoundEditorGraphVariable::CanRename

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1648 · function

```
bool UMetasoundEditorGraphVariable::CanRename() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1648–1651

```
1650 Возвращает true
```

<a id="sym-677482"></a>

## UMetasoundEditorGraphVariable::CanRename

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1653 · function

```
bool UMetasoundEditorGraphVariable::CanRename(const FText & InNewText,FText & OutError) const
```

AST · строки 1653–1710

```
1655 Объявляет — using namespace Metasound::Frontend;
1657 Если (InNewText.IsEmptyOrWhitespace())
1659   Записывает в OutError значение FText::Format(LOCTEXT("GraphVariableRenameInvalid_NameEmpty", "{0} cannot be empty string."), InNewText)
1660   Возвращает false
1663 Объявляет — const FString NewNameString = InNewText.ToString();
1664 Если (!FName::IsValidXName(NewNameString, INVALID_PARAMETER_NAME_CHARACTERS, &OutError))
1666   Возвращает false
1669 Если (NewNameString.Len() >= NAME_SIZE)
1671   Записывает в OutError значение FText::Format(LOCTEXT("GraphVariableRenameInvalid_NameTooLong", "Name cannot be longer than {0} characters."), NAME_SIZE)
1672   Возвращает false
1675 Объявляет — const FName NewName(*NewNameString);
1676 Объявляет — FName Namespace;
1677 Объявляет — FName ParameterName;
1678 Вызывает Audio::FParameterPath::SplitName(NewName, Namespace, ParameterName)
1680 Объявляет — FConstVariableHandle VariableHandle = GetConstVariableHandle();
1681 Объявляет — TArray<FConstVariableHandle> Variables = VariableHandle->GetOwningGraph()->GetVariables();
1682 Перебор — for (const FConstVariableHandle& OtherVariable : Variables)
1684   Если (VariableID != OtherVariable->GetID())
1686     Объявляет — FName OtherName = OtherVariable->GetName();
1687     Если (NewName == OtherName)
1689       Записывает в OutError значение FText::Format(LOCTEXT("GraphVariableRenameInvalid_NameTaken", "{0} is already in use"), InNewText)
1690       Возвращает false
1693     Если (Namespace == OtherName)
1695       Записывает в OutError значение FText::Format(LOCTEXT("GraphVariableRenameInvalid_NamespaceTaken", "Namespace of '{0}' cannot be the same as an existing variable's name"), InNewText)
1696       Возвращает false
1699     Объявляет — FName OtherNamespace;
1700     Вызывает Audio::FParameterPath::SplitName(OtherName, OtherNamespace, OtherName)
1701     Если (OtherNamespace == NewName)
1703       Записывает в OutError значение FText::Format(LOCTEXT("GraphVariableRenameInvalid_NamespaceTaken2", "Name of '{0}' cannot be the same as an existing variable's namespace"), InNewText)
1704       Возвращает false
1709 Возвращает true
```

<a id="sym-677483"></a>

## UMetasoundEditorGraphVariable::GetNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1712 · function

```
TArray<UMetasoundEditorGraphMemberNode * > UMetasoundEditorGraphVariable::GetNodes() const
```

AST · строки 1712–1725

```
1714 Объявляет — TArray<UMetasoundEditorGraphMemberNode*> Nodes;
1716 Объявляет — FVariableEditorNodes EditorNodes = GetVariableNodes();
1717 Если (nullptr != EditorNodes.MutatorNode)
1719   Вызывает Nodes.Add(EditorNodes.MutatorNode)
1721 Вызывает Nodes.Append(EditorNodes.AccessorNodes)
1722 Вызывает Nodes.Append(EditorNodes.DeferredAccessorNodes)
1724 Возвращает Nodes
```

<a id="sym-677484"></a>

## UMetasoundEditorGraphVariable::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1727 · function

```
FText UMetasoundEditorGraphVariable::GetDisplayName() const
```

AST · строки 1727–1731

```
1729 Объявляет — constexpr bool bIncludeNamespace = true;
1730 Возвращает Metasound::Editor::FGraphBuilder::GetDisplayName(*GetConstVariableHandle(), bIncludeNamespace)
```

<a id="sym-677485"></a>

## UMetasoundEditorGraphVariable::SetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1733 · function

```
void UMetasoundEditorGraphVariable::SetDisplayName(const FText & InNewName,bool bPostTransaction)
```

AST · строки 1733–1752

```
1735 Объявляет — using namespace Metasound::Editor;
1736 Объявляет — using namespace Metasound::Frontend;
1738 Объявляет — UMetasoundEditorGraph* Graph = GetOwningGraph();
1739 Если (!ensure(Graph))
1741   Завершает вызов без значения
1744 Объявляет — const FText TransactionLabel = FText::Format(GraphPrivate::SetMemberDisplayNameTransactionLabelFormat, GetGraphMemberLabel(), GetDisplayName(), InNewName);
1745 Объявляет — const FScopedTransaction Transaction(TransactionLabel, bPostTransaction);
1747 Вызывает Graph->Modify()
1748 Вызывает Graph->GetMetasoundChecked().Modify()
1751 Вызывает GetFrontendBuilderChecked().SetGraphVariableDisplayName(GetMemberName(), InNewName)
```

<a id="sym-677486"></a>

## UMetasoundEditorGraphVariable::SetDataType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1754 · function

```
void UMetasoundEditorGraphVariable::SetDataType(FName InNewType,bool bPostTransaction)
```

AST · строки 1754–1841

```
1756 Объявляет — using namespace Metasound::Editor;
1757 Объявляет — using namespace Metasound::Frontend;
1759 Если (InNewType == GetDataType())
1761   Завершает вызов без значения
1764 Объявляет — UMetasoundEditorGraph* Graph = GetOwningGraph();
1765 Если (!ensure(Graph))
1767   Завершает вызов без значения
1770 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetGraphVariableType", "Set MetaSound GraphVariable Type"), bPostTransaction);
1772 Вызывает Graph->GetMetasoundChecked().Modify()
1773 Вызывает Graph->Modify()
1774 Вызывает Modify()
1780 Объявляет — struct FCachedData { FName MemberName; FText DisplayName; FText Description; FVariableNodeLocations Locations; } CachedData;
1788 Объявляет — const FMetasoundFrontendVariable* OrigVariable = GetFrontendVariable();
1789 Вызывает check(OrigVariable)
1792 Записывает в CachedData.MemberName значение OrigVariable->Name
1793 Записывает в CachedData.DisplayName значение OrigVariable->DisplayName
1794 Записывает в CachedData.Description значение OrigVariable->Description
1795 Записывает в CachedData.Locations значение GetVariableNodeLocations()
1799 Объявляет — const TArray<UMetasoundEditorGraphMemberNode*> Nodes = GetNodes();
1800 Перебор — for (UMetasoundEditorGraphMemberNode* Node : Nodes)
1802   Вызывает Graph->RemoveNode(Node)
1806 Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = GetFrontendBuilderChecked();
1807 Вызывает DocBuilder.RemoveGraphVariable(CachedData.MemberName)
1808 Записывает в VariableID значение FGuid()
1811 Объявляет — const FMetasoundFrontendVariable* FrontendVariable = DocBuilder.AddGraphVariable( CachedData.MemberName, InNewType, nullptr, &CachedData.DisplayName, &CachedData.Description);
1818 Если (!ensure(FrontendVariable))
1821   Завершает вызов без значения
1825 Записывает в VariableID значение FrontendVariable->ID
1826 Записывает в TypeName значение InNewType
1827 Вызывает InitializeLiteral()
1830 Объявляет — FMetasoundFrontendLiteral DefaultLiteral;
1831 Вызывает DefaultLiteral.SetFromLiteral(IDataTypeRegistry::Get().CreateDefaultLiteral(GetDataType()))
1832 Вызывает check(Literal)
1833 Вызывает Literal->SetFromLiteral(DefaultLiteral)
1834 Записывает в Literal->MemberID значение VariableID
1838 Вызывает AddVariableNodes(Graph->GetMetasoundChecked(), CachedData.Locations)
```

<a id="sym-677487"></a>

## UMetasoundEditorGraphVariable::GetVariableNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1843 · function

```
UMetasoundEditorGraphVariable::FVariableEditorNodes UMetasoundEditorGraphVariable::GetVariableNodes() const
```

AST · строки 1843–1905

```
1845 Объявляет — using namespace Metasound::Frontend;
1847 Объявляет — FVariableEditorNodes VariableNodes;
1848 Объявляет — TArray<UMetasoundEditorGraphMemberNode*> AllMetasoundNodes;
1850 Объявляет — const UMetasoundEditorGraph* Graph = GetOwningGraph();
1851 Если (ensure(Graph))
1853   Вызывает Graph->GetNodesOfClassEx<UMetasoundEditorGraphMemberNode>(AllMetasoundNodes)
1854   Объявляет — FConstVariableHandle FrontendVariable = GetConstVariableHandle();
1858   Объявляет — FConstNodeHandle FrontendMutatorNode = FrontendVariable->FindMutatorNode();
1859   Если (FrontendMutatorNode->IsValid())
1861     Объявляет — const FGuid& MutatorNodeID = FrontendMutatorNode->GetID();
1862     Объявляет — auto IsNodeWithID = [&MutatorNodeID](const UMetasoundEditorGraphMemberNode* InNode) { return (nullptr != InNode) && (MutatorNodeID == InNode->GetNodeID()); };
1867     Если (UMetasoundEditorGraphMemberNode** FoundMutatorNode = AllMetasoundNodes.FindByPredicate(IsNodeWithID))
1869       Записывает в VariableNodes.MutatorNode значение *FoundMutatorNode
1876   Объявляет — TSet<FGuid> AccessorNodeIDs;
1877   Перебор — for (const FConstNodeHandle& FrontendAccessorNode : FrontendVariable->FindAccessorNodes())
1879     Вызывает AccessorNodeIDs.Add(FrontendAccessorNode->GetID())
1881   Объявляет — auto IsNodeInAccessorSet = [&AccessorNodeIDs](const UMetasoundEditorGraphMemberNode* InNode) { return (nullptr != InNode) && AccessorNodeIDs.Contains(InNode->GetNodeID()); };
1885   Записывает в VariableNodes.AccessorNodes значение AllMetasoundNodes.FilterByPredicate(IsNodeInAccessorSet)
1890   Объявляет — TSet<FGuid> DeferredAccessorNodeIDs;
1891   Перебор — for (const FConstNodeHandle& FrontendAccessorNode : FrontendVariable->FindDeferredAccessorNodes())
1893     Вызывает DeferredAccessorNodeIDs.Add(FrontendAccessorNode->GetID())
1895   Объявляет — auto IsNodeInDeferredAccessorSet = [&DeferredAccessorNodeIDs](const UMetasoundEditorGraphMemberNode* InNode) { return (nullptr != InNode) && DeferredAccessorNodeIDs.Contains(InNode->GetNodeID()); };
1899   Записывает в VariableNodes.DeferredAccessorNodes значение AllMetasoundNodes.FilterByPredicate(IsNodeInDeferredAccessorSet)
1903 Возвращает VariableNodes
```

<a id="sym-677488"></a>

## UMetasoundEditorGraphVariable::GetVariableNodes::__anona745d2d20802

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1863 · function

```
UMetasoundEditorGraphVariable::GetVariableNodes::__anona745d2d20802(const UMetasoundEditorGraphMemberNode* InNode)
```

Лямбда AST · строки 1863–1865

```
1862 Захват лямбды — [&MutatorNodeID]
1864 Возвращает (nullptr != InNode) && (MutatorNodeID == InNode->GetNodeID())
```

<a id="sym-677489"></a>

## UMetasoundEditorGraphVariable::GetVariableNodes::__anona745d2d20902

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1882 · function

```
UMetasoundEditorGraphVariable::GetVariableNodes::__anona745d2d20902(const UMetasoundEditorGraphMemberNode* InNode)
```

Лямбда AST · строки 1882–1884

```
1881 Захват лямбды — [&AccessorNodeIDs]
1883 Возвращает (nullptr != InNode) && AccessorNodeIDs.Contains(InNode->GetNodeID())
```

<a id="sym-677490"></a>

## UMetasoundEditorGraphVariable::GetVariableNodes::__anona745d2d20a02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1896 · function

```
UMetasoundEditorGraphVariable::GetVariableNodes::__anona745d2d20a02(const UMetasoundEditorGraphMemberNode* InNode)
```

Лямбда AST · строки 1896–1898

```
1895 Захват лямбды — [&DeferredAccessorNodeIDs]
1897 Возвращает (nullptr != InNode) && DeferredAccessorNodeIDs.Contains(InNode->GetNodeID())
```

<a id="sym-677491"></a>

## UMetasoundEditorGraphVariable::GetVariableNodeLocations

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1907 · function

```
UMetasoundEditorGraphVariable::FVariableNodeLocations UMetasoundEditorGraphVariable::GetVariableNodeLocations() const
```

AST · строки 1907–1922

```
1909 Объявляет — FVariableNodeLocations Locations;
1911 Объявляет — FVariableEditorNodes EditorNodes = GetVariableNodes();
1912 Объявляет — auto GetNodeLocation = [](const UMetasoundEditorGraphMemberNode* InNode) { return FVector2D(InNode->NodePosX, InNode->NodePosY); };
1914 Если (nullptr != EditorNodes.MutatorNode)
1916   Записывает в Locations.MutatorLocation значение GetNodeLocation(EditorNodes.MutatorNode)
1918 Вызывает Algo::Transform(EditorNodes.AccessorNodes, Locations.AccessorLocations, GetNodeLocation)
1919 Вызывает Algo::Transform(EditorNodes.DeferredAccessorNodes, Locations.DeferredAccessorLocations, GetNodeLocation)
1921 Возвращает Locations
```

<a id="sym-677492"></a>

## UMetasoundEditorGraphVariable::GetVariableNodeLocations::__anona745d2d20b02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1912 · function

```
UMetasoundEditorGraphVariable::GetVariableNodeLocations::__anona745d2d20b02(const UMetasoundEditorGraphMemberNode* InNode)
```

Лямбда AST · строки 1912–1912

```
1912 Захват лямбды — []
1912 Возвращает FVector2D(InNode->NodePosX, InNode->NodePosY)
```

<a id="sym-677493"></a>

## UMetasoundEditorGraphVariable::AddVariableNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1924 · function

```
void UMetasoundEditorGraphVariable::AddVariableNodes(UObject & InMetaSound,const FVariableNodeLocations & InNodeLocs)
```

AST · строки 1924–1963

```
1926 Объявляет — using namespace Metasound::Frontend;
1927 Объявляет — using namespace Metasound::Editor;
1929 Объявляет — auto AddAndSyncEdGraphNode = [&](const FMetasoundFrontendNode* InNode, const FVector2D& Location) { check(InNode); UMetasoundEditorGraphNode* NewGraphNode = FGraphBuilder::AddVariableNode(InMetaSound, InNode->GetID(), false /* bInSelectNewNode */); check(NewGraphNode); NewGraphNode->UpdateFrontendNodeLocation(Location); NewGraphNode->SyncLocationFromFrontendNode(); };
1940 Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = GetFrontendBuilderChecked();
1941 Объявляет — const FMetasoundFrontendVariable* FrontendVariable = GetFrontendVariable();
1942 Вызывает check(FrontendVariable)
1943 Если (InNodeLocs.MutatorLocation)
1945   Если (ensure(!FrontendVariable->MutatorNodeID.IsValid()))
1947     Объявляет — const FMetasoundFrontendNode* NewFrontendNode = DocBuilder.AddGraphVariableMutatorNode(FrontendVariable->Name);
1948     Вызывает AddAndSyncEdGraphNode(NewFrontendNode, *InNodeLocs.MutatorLocation)
1952 Перебор — for (const FVector2D& Location : InNodeLocs.AccessorLocations)
1954   Объявляет — const FMetasoundFrontendNode* NewFrontendNode = DocBuilder.AddGraphVariableAccessorNode(FrontendVariable->Name);
1955   Вызывает AddAndSyncEdGraphNode(NewFrontendNode, Location)
1958 Перебор — for (const FVector2D& Location : InNodeLocs.DeferredAccessorLocations)
1960   Объявляет — const FMetasoundFrontendNode* NewFrontendNode = DocBuilder.AddGraphVariableDeferredAccessorNode(FrontendVariable->Name);
1961   Вызывает AddAndSyncEdGraphNode(NewFrontendNode, Location)
```

<a id="sym-677494"></a>

## UMetasoundEditorGraphVariable::AddVariableNodes::__anona745d2d20c02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1930 · function

```
UMetasoundEditorGraphVariable::AddVariableNodes::__anona745d2d20c02(const FMetasoundFrontendNode* InNode, const FVector2D& Location)
```

Лямбда AST · строки 1930–1938

```
1929 Захват лямбды — [&]
1931 Вызывает check(InNode)
1933 Объявляет — UMetasoundEditorGraphNode* NewGraphNode = FGraphBuilder::AddVariableNode(InMetaSound, InNode->GetID(), false /* bInSelectNewNode */);
1934 Вызывает check(NewGraphNode)
1936 Вызывает NewGraphNode->UpdateFrontendNodeLocation(Location)
1937 Вызывает NewGraphNode->SyncLocationFromFrontendNode()
```

<a id="sym-677495"></a>

## UMetasoundEditorGraphVariable::GetVariableID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1965 · function

```
const FGuid & UMetasoundEditorGraphVariable::GetVariableID() const
```

Границы Ctags · строки 1965–1968

```
1967 Возвращает VariableID
```

<a id="sym-677496"></a>

## UMetasoundEditorGraphVariable::GetFrontendVariable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1970 · function

```
const FMetasoundFrontendVariable * UMetasoundEditorGraphVariable::GetFrontendVariable() const
```

AST · строки 1970–1973

```
1972 Возвращает GetFrontendBuilderChecked().FindGraphVariable(VariableID)
```

<a id="sym-677497"></a>

## UMetasoundEditorGraphVariable::ResetToClassDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 1975 · function

```
void UMetasoundEditorGraphVariable::ResetToClassDefault()
```

AST · строки 1975–2001

```
1977 Объявляет — using namespace Metasound;
1978 Объявляет — using namespace Metasound::Frontend;
1979 Объявляет — using namespace Metasound::VariableNames;
1981 Объявляет — FMetasoundFrontendLiteral DefaultLiteral;
1982 Вызывает DefaultLiteral.SetFromLiteral(IDataTypeRegistry::Get().CreateDefaultLiteral(GetDataType()))
1984 Вызывает Literal->Modify()
1985 Вызывает Literal->SetFromLiteral(DefaultLiteral)
1987 Объявляет — UObject* MetaSound = Literal->GetOutermostObject();
1988 Вызывает check(MetaSound)
1989 Вызывает MetaSound->Modify()
1991 Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = GetFrontendBuilderChecked();
1992 Вызывает DocBuilder.SetGraphVariableDefault(GetMemberName(), MoveTemp(DefaultLiteral))
1994 Если (const FMetasoundFrontendVariable* FrontendVariable = DocBuilder.FindGraphVariable(GetMemberName()); ensure(FrontendVariable))
1996   Если (const FMetasoundFrontendVertex* FrontendVertex = DocBuilder.FindNodeInput(FrontendVariable->MutatorNodeID, METASOUND_GET_PARAM_NAME(InputData)))
1998     Вызывает DocBuilder.RemoveNodeInputDefault(FrontendVariable->MutatorNodeID, FrontendVertex->VertexID)
```

<a id="sym-677498"></a>

## UMetasoundEditorGraphVariable::Synchronize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2003 · function

```
bool UMetasoundEditorGraphVariable::Synchronize()
```

AST · строки 2003–2063

```
2005 Объявляет — using namespace Metasound;
2007 Объявляет — bool bModified = Super::Synchronize();
2008 Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = GetFrontendBuilderChecked();
2009 Объявляет — const FMetasoundFrontendGraph& Graph = Builder.FindConstBuildGraphChecked();
2010 Объявляет — const FMetasoundFrontendVariable* Variable = GetFrontendVariable();
2011 Если (!Variable)
2013   Возвращает false
2016 Если (TypeName != Variable->TypeName)
2018   Записывает в bModified значение true
2019   Записывает в TypeName значение Variable->TypeName
2021   Вызывает InitializeLiteral()
2024 Если (ensure(Literal))
2026   Объявляет — TOptional<FMetasoundFrontendLiteral> NewDefault;
2027   Объявляет — FMetasoundFrontendLiteral DefaultLiteral;
2028   Вызывает Literal->TryFindDefault(DefaultLiteral)
2029   Если (const FMetasoundFrontendNode* MutatorNode = Builder.FindNode(Variable->MutatorNodeID))
2031     Если (!MutatorNode->InputLiterals.IsEmpty())
2033       Объявляет — const FMetasoundFrontendVertexLiteral& VertexLiteral = MutatorNode->InputLiterals.Last();
2034       Если (!VertexLiteral.Value.IsEqual(DefaultLiteral))
2036         Записывает в NewDefault значение VertexLiteral.Value
2039     Иначе
2041       Объявляет — FMetasoundFrontendLiteral TypeDefault;
2042       Вызывает TypeDefault.SetFromLiteral(Frontend::IDataTypeRegistry::Get().CreateDefaultLiteral(TypeName))
2043       Если (!TypeDefault.IsEqual(DefaultLiteral))
2045         Записывает в NewDefault значение TypeDefault
2049   Иначе
2049     Если (!Variable->Literal.IsEqual(DefaultLiteral))
2051       Записывает в NewDefault значение Variable->Literal
2054   Если (NewDefault.IsSet())
2056     Записывает в bModified значение true
2057     Вызывает Literal->ResetDefaults()
2058     Вызывает Literal->SetFromLiteral(*NewDefault)
2062 Возвращает bModified
```

<a id="sym-677499"></a>

## UMetasoundEditorGraphVariable::UpdateFrontendDefaultLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2065 · function

```
void UMetasoundEditorGraphVariable::UpdateFrontendDefaultLiteral(bool bPostTransaction,const FGuid * InPageID,EMetaSoundLiteralChangeType InChangeType)
```

AST · строки 2065–2105

```
2067 Объявляет — using namespace Metasound;
2068 Объявляет — using namespace Metasound::Editor;
2069 Объявляет — using namespace Metasound::Frontend;
2070 Объявляет — using namespace Metasound::VariableNames;
2072 Если (!Literal)
2074   Завершает вызов без значения
2077 Объявляет — const FMetasoundFrontendVariable* Variable = GetFrontendVariable();
2078 Если (!Variable)
2080   Завершает вызов без значения
2083 Объявляет — const FScopedTransaction Transaction(FText::Format(GraphPrivate::SetMemberDefaultTransactionLabelFormat, GetGraphMemberLabel(), GetDisplayName()), bPostTransaction);
2084 Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = GetFrontendBuilderChecked();
2085 Вызывает Builder.CastDocumentObjectChecked<UObject>().Modify()
2089 Объявляет — FMetasoundFrontendLiteral DefaultLiteral;
2090 Вызывает Literal->TryFindDefault(DefaultLiteral)
2094 Вызывает Builder.SetGraphVariableDefault(Variable->Name, DefaultLiteral, InPageID)
2096 Если (const FMetasoundFrontendNode* MutatorNode = Builder.FindNode(Variable->MutatorNodeID, InPageID))
2098   Объявляет — const FMetasoundFrontendVertex* Input = MutatorNode->Interface.Inputs.FindByPredicate([](const FMetasoundFrontendVertex& Vertex) { return Vertex.Name == METASOUND_GET_PARAM_NAME(InputData); });
2099   Если (ensure(Input))
2101     Объявляет — const FMetasoundFrontendVertexHandle VertexHandle { MutatorNode->GetID(), Input->VertexID };
2102     Вызывает GraphPrivate::SetOrClearIfLiteralMatchesNodeVertexDefault(Builder, VertexHandle, DefaultLiteral)
```

<a id="sym-677500"></a>

## UMetasoundEditorGraphVariable::UpdateFrontendDefaultLiteral::__anona745d2d20d02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2098 · function

```
UMetasoundEditorGraphVariable::UpdateFrontendDefaultLiteral::__anona745d2d20d02(const FMetasoundFrontendVertex& Vertex)
```

Лямбда AST · строки 2098–2098

```
2098 Захват лямбды — []
2098 Возвращает Vertex.Name == METASOUND_GET_PARAM_NAME(InputData)
```

<a id="sym-677501"></a>

## UMetasoundEditorGraph::CreateInputNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2107 · function

```
UMetasoundEditorGraphInputNode * UMetasoundEditorGraph::CreateInputNode(Metasound::Frontend::FNodeHandle InNodeHandle,bool bInSelectNewNode)
```

AST · строки 2107–2111

```
2109 Вызывает checkNoEntry()
2110 Возвращает nullptr
```

<a id="sym-677502"></a>

## UMetasoundEditorGraph::GetDocumentHandle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2113 · function

```
Metasound::Frontend::FDocumentHandle UMetasoundEditorGraph::GetDocumentHandle()
```

AST с фрагментами · строки 2113–2118

```
2115 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GetGraphHandle()->GetOwningDocument();
2117 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-677503"></a>

## UMetasoundEditorGraph::GetDocumentHandle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2120 · function

```
Metasound::Frontend::FConstDocumentHandle UMetasoundEditorGraph::GetDocumentHandle() const
```

AST · строки 2120–2123

```
2122 Возвращает GetGraphHandle()->GetOwningDocument()
```

<a id="sym-677504"></a>

## UMetasoundEditorGraph::GetGraphHandle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2125 · function

```
Metasound::Frontend::FGraphHandle UMetasoundEditorGraph::GetGraphHandle()
```

AST · строки 2125–2131

```
2127 Объявляет — FMetasoundAssetBase* MetasoundAsset = Metasound::IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(&GetMetasoundChecked());
2128 Вызывает check(MetasoundAsset)
2130 Возвращает MetasoundAsset->GetRootGraphHandle()
```

<a id="sym-677505"></a>

## UMetasoundEditorGraph::GetGraphHandle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2133 · function

```
Metasound::Frontend::FConstGraphHandle UMetasoundEditorGraph::GetGraphHandle() const
```

AST · строки 2133–2139

```
2135 Объявляет — const FMetasoundAssetBase* MetasoundAsset = Metasound::IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(&GetMetasoundChecked());
2136 Вызывает check(MetasoundAsset)
2138 Возвращает MetasoundAsset->GetRootGraphHandle()
```

<a id="sym-677506"></a>

## UMetasoundEditorGraph::PreSave

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2141 · function

```
void UMetasoundEditorGraph::PreSave(FObjectPreSaveContext InSaveContext)
```

AST · строки 2141–2161

```
2143 Объявляет — using namespace Metasound::Frontend;
2145 Ветка препроцессора — #if WITH_EDITOR
2146   Если (!InSaveContext.IsCooking())
2148     Объявляет — TArray<UMetasoundEditorGraphNode*> MetaSoundNodes;
2149     Вызывает GetNodesOfClass<UMetasoundEditorGraphNode>(MetaSoundNodes)
2150     Перебор — for (UMetasoundEditorGraphNode* Node : MetaSoundNodes)
2152       Если (const FMetasoundFrontendNode* FrontendNode = Node->GetFrontendNode())
2154         Записывает в FrontendNode->Style.bMessageNodeUpdated значение false
2160 Вызывает Super::PreSave(InSaveContext)
```

<a id="sym-677507"></a>

## UMetasoundEditorGraph::GetBuilderChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2163 · function

```
UMetaSoundBuilderBase & UMetasoundEditorGraph::GetBuilderChecked() const
```

Границы Ctags · строки 2163–2167

```
2165 Объявляет — using namespace Metasound::Engine;
2166 Возвращает FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(GetMetasoundChecked())
```

<a id="sym-677508"></a>

## UMetasoundEditorGraph::GetMetasound

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2169 · function

```
UObject * UMetasoundEditorGraph::GetMetasound() const
```

Возвращает результат GetOutermostObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2169–2172

```
2171 Возвращает GetOutermostObject()
```

<a id="sym-677509"></a>

## UMetasoundEditorGraph::GetMetasoundChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2174 · function

```
UObject & UMetasoundEditorGraph::GetMetasoundChecked() const
```

Границы Ctags · строки 2174–2179

```
2176 Объявляет — UObject* ParentMetasound = GetMetasound();
2177 Вызывает check(ParentMetasound)
2178 Возвращает *ParentMetasound
```

<a id="sym-677510"></a>

## UMetasoundEditorGraph::RegisterGraphWithFrontend

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2181 · function

```
void UMetasoundEditorGraph::RegisterGraphWithFrontend(Metasound::Frontend::FMetaSoundAssetRegistrationOptions * RegOptions)
```

AST · строки 2181–2191

```
2183 Объявляет — using namespace Metasound::Editor;
2185 Если (UObject* ParentMetasound = GetOutermostObject())
2187   Вызывает FGraphBuilder::RegisterGraphWithFrontend(*ParentMetasound, RegOptions ? *RegOptions : Metasound::Editor::FGraphBuilder::GetDefaultRegistrationOptions())
```

<a id="sym-677511"></a>

## UMetasoundEditorGraph::FindInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2193 · function

```
UMetasoundEditorGraphInput * UMetasoundEditorGraph::FindInput(FGuid InNodeID) const
```

AST · строки 2193–2205

```
2195 Объявляет — const TObjectPtr<UMetasoundEditorGraphInput>* Input = Inputs.FindByPredicate([InNodeID](const TObjectPtr<UMetasoundEditorGraphInput>& InInput) { if (InInput) { return InInput->NodeID == InNodeID; } return false; });
2204 Возвращает Input ? Input->Get() : nullptr
```

<a id="sym-677512"></a>

## UMetasoundEditorGraph::FindInput::__anona745d2d20e02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2196 · function

```
UMetasoundEditorGraph::FindInput::__anona745d2d20e02(const TObjectPtr<UMetasoundEditorGraphInput>& InInput)
```

Лямбда AST · строки 2196–2203

```
2195 Захват лямбды — [InNodeID]
2197 Если (InInput)
2199   Возвращает InInput->NodeID == InNodeID
2202 Возвращает false
```

<a id="sym-677513"></a>

## UMetasoundEditorGraph::FindInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2207 · function

```
UMetasoundEditorGraphInput * UMetasoundEditorGraph::FindInput(FName InName) const
```

AST · строки 2207–2220

```
2209 Объявляет — const TObjectPtr<UMetasoundEditorGraphInput>* Input = Inputs.FindByPredicate([InName](const TObjectPtr<UMetasoundEditorGraphInput>& InInput) { if (InInput) { const FName NodeName = InInput->GetMemberName(); return NodeName == InName; } return false; });
2219 Возвращает Input ? Input->Get() : nullptr
```

<a id="sym-677514"></a>

## UMetasoundEditorGraph::FindInput::__anona745d2d20f02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2210 · function

```
UMetasoundEditorGraph::FindInput::__anona745d2d20f02(const TObjectPtr<UMetasoundEditorGraphInput>& InInput)
```

Лямбда AST · строки 2210–2218

```
2209 Захват лямбды — [InName]
2211 Если (InInput)
2213   Объявляет — const FName NodeName = InInput->GetMemberName();
2214   Возвращает NodeName == InName
2217 Возвращает false
```

<a id="sym-677515"></a>

## UMetasoundEditorGraph::FindOrAddInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2222 · function

```
UMetasoundEditorGraphInput * UMetasoundEditorGraph::FindOrAddInput(const FGuid & InNodeID)
```

AST · строки 2222–2254

```
2224 Объявляет — using namespace Metasound;
2226 Если (TObjectPtr<UMetasoundEditorGraphInput> Input = FindInput(InNodeID))
2228   Возвращает Input
2231 Объявляет — const FMetaSoundFrontendDocumentBuilder& Builder = GetBuilderChecked().GetConstBuilder();
2232 Если (const FMetasoundFrontendNode* Node = Builder.FindNode(InNodeID))
2234   Если (const FMetasoundFrontendClassInput* ClassInput = Builder.FindGraphInput(Node->Name))
2236     Объявляет — const FMetasoundFrontendLiteral& DefaultLiteral = ClassInput->FindConstDefaultChecked(Frontend::DefaultPageID);
2237     Если (const FMetasoundFrontendClass* Class = Builder.FindDependency(Node->ClassID))
2239       Объявляет — FMetasoundFrontendClassName ClassName = Class->Metadata.GetClassName();
2241       Объявляет — UMetasoundEditorGraphInput* NewInput = NewObject<UMetasoundEditorGraphInput>(this, Editor::GraphPrivate::GetUniqueTransientMemberName(), RF_Transactional);
2242       Если (ensure(NewInput))
2244         Вызывает NewInput->InitMember(ClassInput->TypeName, DefaultLiteral, InNodeID, MoveTemp(ClassName))
2245         Вызывает Inputs.Add(NewInput)
2248       Возвращает NewInput
2253 Возвращает nullptr
```

<a id="sym-677516"></a>

## UMetasoundEditorGraph::FindOrAddInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2256 · function

```
UMetasoundEditorGraphInput * UMetasoundEditorGraph::FindOrAddInput(Metasound::Frontend::FConstNodeHandle InNodeHandle)
```

AST · строки 2256–2292

```
2258 Объявляет — using namespace Metasound::Editor;
2259 Объявляет — using namespace Metasound::Frontend;
2261 Объявляет — FConstGraphHandle Graph = InNodeHandle->GetOwningGraph();
2263 Объявляет — FName TypeName;
2264 Объявляет — FGuid VertexID;
2266 Вызывает ensure(InNodeHandle->GetNumInputs() == 1)
2267 Вызывает InNodeHandle->IterateConstInputs([InGraph = &Graph, InTypeName = &TypeName, InVertexID = &VertexID](FConstInputHandle InputHandle) { *InTypeName = InputHandle->GetDataType(); *InVertexID = (*InGraph)->GetVertexIDForInputVertex(InputHandle->GetName()); })
2273 Объявляет — const FGuid NodeID = InNodeHandle->GetID();
2274 Если (TObjectPtr<UMetasoundEditorGraphInput> Input = FindInput(NodeID))
2276   Вызывает ensure(Input->TypeName == TypeName)
2277   Возвращает Input
2280 Объявляет — UMetasoundEditorGraphInput* NewInput = NewObject<UMetasoundEditorGraphInput>(this, GraphPrivate::GetUniqueTransientMemberName(), RF_Transactional);
2281 Если (ensure(NewInput))
2283   Объявляет — FMetasoundFrontendLiteral DefaultLiteral = Graph->GetDefaultInput(VertexID);
2284   Объявляет — FMetasoundFrontendClassName ClassName = InNodeHandle->GetClassMetadata().GetClassName();
2285   Вызывает NewInput->InitMember(TypeName, DefaultLiteral, NodeID, MoveTemp(ClassName))
2286   Вызывает Inputs.Add(NewInput)
2288   Возвращает NewInput
2291 Возвращает nullptr
```

<a id="sym-677517"></a>

## UMetasoundEditorGraph::FindOrAddInput::__anona745d2d21002

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2268 · function

```
UMetasoundEditorGraph::FindOrAddInput::__anona745d2d21002(FConstInputHandle InputHandle)
```

Лямбда AST · строки 2268–2271

```
2267 Захват лямбды — [InGraph = &Graph, InTypeName = &TypeName, InVertexID = &VertexID]
2269 Записывает в *InTypeName значение InputHandle->GetDataType()
2270 Записывает в *InVertexID значение (*InGraph)->GetVertexIDForInputVertex(InputHandle->GetName())
```

<a id="sym-677518"></a>

## UMetasoundEditorGraph::FindOutput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2294 · function

```
UMetasoundEditorGraphOutput * UMetasoundEditorGraph::FindOutput(FGuid InNodeID) const
```

AST · строки 2294–2305

```
2296 Объявляет — const TObjectPtr<UMetasoundEditorGraphOutput>* Output = Outputs.FindByPredicate([InNodeID](const TObjectPtr<UMetasoundEditorGraphOutput>& InOutput) { if (InOutput) { return InOutput->NodeID == InNodeID; } return false; });
2304 Возвращает Output ? Output->Get() : nullptr
```

<a id="sym-677519"></a>

## UMetasoundEditorGraph::FindOutput::__anona745d2d21102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2297 · function

```
UMetasoundEditorGraph::FindOutput::__anona745d2d21102(const TObjectPtr<UMetasoundEditorGraphOutput>& InOutput)
```

Лямбда AST · строки 2297–2303

```
2296 Захват лямбды — [InNodeID]
2298 Если (InOutput)
2300   Возвращает InOutput->NodeID == InNodeID
2302 Возвращает false
```

<a id="sym-677520"></a>

## UMetasoundEditorGraph::FindOutput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2307 · function

```
UMetasoundEditorGraphOutput * UMetasoundEditorGraph::FindOutput(FName InName) const
```

AST · строки 2307–2318

```
2309 Объявляет — const TObjectPtr<UMetasoundEditorGraphOutput>* Output = Outputs.FindByPredicate([&InName](const TObjectPtr<UMetasoundEditorGraphOutput>& InOutput) { if (InOutput) { return InName == InOutput->GetMemberName(); } return false; });
2317 Возвращает Output ? Output->Get() : nullptr
```

<a id="sym-677521"></a>

## UMetasoundEditorGraph::FindOutput::__anona745d2d21202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2310 · function

```
UMetasoundEditorGraph::FindOutput::__anona745d2d21202(const TObjectPtr<UMetasoundEditorGraphOutput>& InOutput)
```

Лямбда AST · строки 2310–2316

```
2309 Захват лямбды — [&InName]
2311 Если (InOutput)
2313   Возвращает InName == InOutput->GetMemberName()
2315 Возвращает false
```

<a id="sym-677522"></a>

## UMetasoundEditorGraph::FindOrAddOutput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2320 · function

```
UMetasoundEditorGraphOutput * UMetasoundEditorGraph::FindOrAddOutput(const FGuid & InNodeID)
```

AST · строки 2320–2354

```
2322 Объявляет — using namespace Metasound::Editor;
2323 Объявляет — using namespace Metasound::Frontend;
2325 Если (TObjectPtr<UMetasoundEditorGraphOutput> Output = FindOutput(InNodeID))
2327   Возвращает Output
2330 Объявляет — const FMetaSoundFrontendDocumentBuilder& Builder = GetBuilderChecked().GetConstBuilder();
2331 Если (const FMetasoundFrontendNode* Node = Builder.FindNode(InNodeID))
2333   Если (const FMetasoundFrontendClassOutput* ClassOutput = Builder.FindGraphOutput(Node->Name))
2335     Если (const FMetasoundFrontendClass* Class = Builder.FindDependency(Node->ClassID))
2337       Объявляет — FMetasoundFrontendClassName ClassName = Class->Metadata.GetClassName();
2339       Объявляет — UMetasoundEditorGraphOutput* NewOutput = NewObject<UMetasoundEditorGraphOutput>(this, GraphPrivate::GetUniqueTransientMemberName(), RF_Transactional);
2340       Если (ensure(NewOutput))
2342         Объявляет — FMetasoundFrontendLiteral DefaultLiteral;
2343         Вызывает DefaultLiteral.SetFromLiteral(IDataTypeRegistry::Get().CreateDefaultLiteral(ClassOutput->TypeName))
2344         Вызывает NewOutput->InitMember(ClassOutput->TypeName, DefaultLiteral, InNodeID, MoveTemp(ClassName))
2345         Вызывает Outputs.Add(NewOutput)
2348       Возвращает NewOutput
2353 Возвращает nullptr
```

<a id="sym-677523"></a>

## UMetasoundEditorGraph::FindOrAddOutput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2356 · function

```
UMetasoundEditorGraphOutput * UMetasoundEditorGraph::FindOrAddOutput(Metasound::Frontend::FConstNodeHandle InNodeHandle)
```

AST · строки 2356–2394

```
2358 Объявляет — using namespace Metasound::Editor;
2359 Объявляет — using namespace Metasound::Frontend;
2361 Объявляет — FConstGraphHandle Graph = InNodeHandle->GetOwningGraph();
2363 Объявляет — FName TypeName;
2364 Объявляет — FGuid VertexID;
2366 Вызывает ensure(InNodeHandle->GetNumOutputs() == 1)
2367 Вызывает InNodeHandle->IterateConstOutputs([InGraph = &Graph, InTypeName = &TypeName, InVertexID = &VertexID](FConstOutputHandle OutputHandle) { *InTypeName = OutputHandle->GetDataType(); *InVertexID = (*InGraph)->GetVertexIDForInputVertex(OutputHandle->GetName()); })
2373 Объявляет — const FGuid NodeID = InNodeHandle->GetID();
2374 Если (TObjectPtr<UMetasoundEditorGraphOutput> Output = FindOutput(NodeID))
2376   Вызывает ensure(Output->TypeName == TypeName)
2377   Возвращает Output
2380 Объявляет — UMetasoundEditorGraphOutput* NewOutput = NewObject<UMetasoundEditorGraphOutput>(this, GraphPrivate::GetUniqueTransientMemberName(), RF_Transactional);
2381 Если (ensure(NewOutput))
2383   Объявляет — FMetasoundFrontendLiteral DefaultLiteral;
2384   Вызывает DefaultLiteral.SetFromLiteral(IDataTypeRegistry::Get().CreateDefaultLiteral(TypeName))
2386   Объявляет — FMetasoundFrontendClassName ClassName = InNodeHandle->GetClassMetadata().GetClassName();
2387   Вызывает NewOutput->InitMember(TypeName, DefaultLiteral, NodeID, MoveTemp(ClassName))
2388   Вызывает Outputs.Add(NewOutput)
2390   Возвращает NewOutput
2393 Возвращает nullptr
```

<a id="sym-677524"></a>

## UMetasoundEditorGraph::FindOrAddOutput::__anona745d2d21302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2368 · function

```
UMetasoundEditorGraph::FindOrAddOutput::__anona745d2d21302(FConstOutputHandle OutputHandle)
```

Лямбда AST · строки 2368–2371

```
2367 Захват лямбды — [InGraph = &Graph, InTypeName = &TypeName, InVertexID = &VertexID]
2369 Записывает в *InTypeName значение OutputHandle->GetDataType()
2370 Записывает в *InVertexID значение (*InGraph)->GetVertexIDForInputVertex(OutputHandle->GetName())
```

<a id="sym-677525"></a>

## UMetasoundEditorGraph::FindVariable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2396 · function

```
UMetasoundEditorGraphVariable * UMetasoundEditorGraph::FindVariable(const FGuid & InVariableID) const
```

AST · строки 2396–2408

```
2398 Объявляет — const TObjectPtr<UMetasoundEditorGraphVariable>* Variable = Variables.FindByPredicate([&InVariableID](const TObjectPtr<UMetasoundEditorGraphVariable>& InVariable) { if (InVariable) { return InVariable->GetVariableID() == InVariableID; } return false; });
2407 Возвращает Variable ? Variable->Get() : nullptr
```

<a id="sym-677526"></a>

## UMetasoundEditorGraph::FindVariable::__anona745d2d21402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2399 · function

```
UMetasoundEditorGraph::FindVariable::__anona745d2d21402(const TObjectPtr<UMetasoundEditorGraphVariable>& InVariable)
```

Лямбда AST · строки 2399–2406

```
2398 Захват лямбды — [&InVariableID]
2400 Если (InVariable)
2402   Возвращает InVariable->GetVariableID() == InVariableID
2405 Возвращает false
```

<a id="sym-677527"></a>

## UMetasoundEditorGraph::FindOrAddVariable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2410 · function

```
UMetasoundEditorGraphVariable * UMetasoundEditorGraph::FindOrAddVariable(FName VariableName)
```

AST · строки 2410–2433

```
2412 Объявляет — using namespace Metasound::Editor;
2413 Объявляет — using namespace Metasound::Frontend;
2415 Если (const FMetasoundFrontendVariable* Variable = GetBuilderChecked().GetBuilder().FindGraphVariable(VariableName))
2417   Если (TObjectPtr<UMetasoundEditorGraphVariable> EditorVariable = FindVariable(Variable->ID))
2419     Вызывает ensure(EditorVariable->TypeName == Variable->TypeName)
2420     Возвращает EditorVariable
2423   Объявляет — UMetasoundEditorGraphVariable* NewVariable = NewObject<UMetasoundEditorGraphVariable>(this, GraphPrivate::GetUniqueTransientMemberName(), RF_Transactional);
2424   Если (ensure(NewVariable))
2426     Вызывает NewVariable->InitMember(Variable->TypeName, Variable->Literal, Variable->ID)
2427     Вызывает Variables.Add(NewVariable)
2428     Возвращает NewVariable
2432 Возвращает nullptr
```

<a id="sym-677528"></a>

## UMetasoundEditorGraph::FindOrAddVariable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2435 · function

```
UMetasoundEditorGraphVariable * UMetasoundEditorGraph::FindOrAddVariable(const Metasound::Frontend::FConstVariableHandle & InVariableHandle)
```

AST · строки 2435–2459

```
2437 Объявляет — using namespace Metasound::Editor;
2438 Объявляет — using namespace Metasound::Frontend;
2440 Объявляет — FName TypeName = InVariableHandle->GetDataType();
2441 Объявляет — const FGuid VariableID = InVariableHandle->GetID();
2443 Если (TObjectPtr<UMetasoundEditorGraphVariable> EditorVariable = FindVariable(VariableID))
2445   Вызывает ensure(EditorVariable->TypeName == TypeName)
2446   Возвращает EditorVariable
2449 Объявляет — UMetasoundEditorGraphVariable* NewVariable = NewObject<UMetasoundEditorGraphVariable>(this, GraphPrivate::GetUniqueTransientMemberName(), RF_Transactional);
2450 Если (ensure(NewVariable))
2452   Объявляет — const FMetasoundFrontendLiteral DefaultLiteral = InVariableHandle->GetLiteral();
2453   Вызывает NewVariable->InitMember(InVariableHandle->GetDataType(), DefaultLiteral, VariableID)
2454   Вызывает Variables.Add(NewVariable)
2455   Возвращает NewVariable
2458 Возвращает nullptr
```

<a id="sym-677529"></a>

## UMetasoundEditorGraph::FindMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2461 · function

```
UMetasoundEditorGraphMember * UMetasoundEditorGraph::FindMember(FGuid InMemberID) const
```

AST · строки 2461–2474

```
2463 Если (UMetasoundEditorGraphOutput* Output = FindOutput(InMemberID))
2465   Возвращает Output
2468 Если (UMetasoundEditorGraphInput* Input = FindInput(InMemberID))
2470   Возвращает Input
2473 Возвращает FindVariable(InMemberID)
```

<a id="sym-677530"></a>

## UMetasoundEditorGraph::FindAdjacentMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2476 · function

```
UMetasoundEditorGraphMember * UMetasoundEditorGraph::FindAdjacentMember(const UMetasoundEditorGraphMember & InMember)
```

AST · строки 2476–2547

```
2478 Объявляет — auto CheckPredicate = [&InMember](const TObjectPtr<UMetasoundEditorGraphMember>& InGraphMember) { return &InMember == ToRawPtr(InGraphMember); };
2484 Объявляет — int32 IndexInArray = Inputs.IndexOfByPredicate(CheckPredicate);
2486 Если (INDEX_NONE != IndexInArray)
2488   Если (TObjectPtr<UMetasoundEditorGraphInput> Input = FindAdjacentMemberFromSorted<UMetasoundEditorGraphInput>(Inputs, CheckPredicate))
2490     Возвращает Input
2492   Иначе
2492     Если (Outputs.Num() > 0)
2494       Возвращает Outputs[0]
2496     Иначе
2496       Если (Variables.Num() > 0)
2498         Возвращает Variables[0]
2501   Возвращает nullptr
2505 Записывает в IndexInArray значение Outputs.IndexOfByPredicate(CheckPredicate)
2507 Если (INDEX_NONE != IndexInArray)
2509   Если (TObjectPtr<UMetasoundEditorGraphOutput> Output = FindAdjacentMemberFromSorted<UMetasoundEditorGraphOutput>(Outputs, CheckPredicate))
2511     Возвращает Output
2513   Иначе
2513     Если (Inputs.Num() > 0)
2515       Возвращает Inputs.Last()
2517     Иначе
2517       Если (Variables.Num() > 0)
2519         Возвращает Variables[0]
2522   Возвращает nullptr
2526 Записывает в IndexInArray значение Variables.IndexOfByPredicate(CheckPredicate)
2528 Если (INDEX_NONE != IndexInArray)
2530   Если (TObjectPtr<UMetasoundEditorGraphVariable> Variable = FindAdjacentMemberFromSorted<UMetasoundEditorGraphVariable>(Variables, CheckPredicate))
2532     Возвращает Variable
2534   Иначе
2534     Если (Outputs.Num() > 0)
2536       Возвращает Outputs.Last()
2538     Иначе
2538       Если (Inputs.Num() > 0)
2540         Возвращает Inputs.Last()
2543   Возвращает nullptr
2546 Возвращает nullptr
```

<a id="sym-677531"></a>

## UMetasoundEditorGraph::FindAdjacentMember::__anona745d2d21502

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2479 · function

```
UMetasoundEditorGraph::FindAdjacentMember::__anona745d2d21502(const TObjectPtr<UMetasoundEditorGraphMember>& InGraphMember)
```

Лямбда AST · строки 2479–2481

```
2478 Захват лямбды — [&InMember]
2480 Возвращает &InMember == ToRawPtr(InGraphMember)
```

<a id="sym-677532"></a>

## UMetasoundEditorGraph::ContainsInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2549 · function

```
bool UMetasoundEditorGraph::ContainsInput(const UMetasoundEditorGraphInput & InInput) const
```

Возвращает результат Inputs.Contains с аргументами &InInput. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2549–2552

```
2551 Возвращает Inputs.Contains(&InInput)
```

<a id="sym-677533"></a>

## UMetasoundEditorGraph::ContainsOutput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2554 · function

```
bool UMetasoundEditorGraph::ContainsOutput(const UMetasoundEditorGraphOutput & InOutput) const
```

Возвращает результат Outputs.Contains с аргументами &InOutput. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2554–2557

```
2556 Возвращает Outputs.Contains(&InOutput)
```

<a id="sym-677534"></a>

## UMetasoundEditorGraph::ContainsVariable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2559 · function

```
bool UMetasoundEditorGraph::ContainsVariable(const UMetasoundEditorGraphVariable & InVariable) const
```

Возвращает результат Variables.Contains с аргументами &InVariable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2559–2562

```
2561 Возвращает Variables.Contains(&InVariable)
```

<a id="sym-677535"></a>

## UMetasoundEditorGraph::MigrateEditorDocumentData

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2564 · function

```
void UMetasoundEditorGraph::MigrateEditorDocumentData(FMetaSoundFrontendDocumentBuilder & OutBuilder)
```

AST с фрагментами · строки 2564–2784

```
2566 Объявляет — using namespace Metasound::Editor;
2567 Объявляет — using namespace Metasound::Frontend;
2570 Объявляет — TArray<UMetasoundEditorGraphNode*> AllMetaSoundNodes;
2571 Вызывает GetNodesOfClass(AllMetaSoundNodes)
2573 Объявляет — constexpr bool bIsVisible = true;
2574 Перебор — for (UMetasoundEditorGraphNode* Node : AllMetaSoundNodes)
2577   Если (!Node->IsA<UEdGraphNode_Comment>() && !Node->NodeComment.IsEmpty())
2579     Объявляет — const FGuid& NodeID = Node->GetNodeID();
2580     Если (NodeID.IsValid())
2582       Вызывает OutBuilder.SetNodeComment(NodeID, MoveTemp(Node->NodeComment))
2583       Вызывает OutBuilder.SetNodeCommentVisible(NodeID, Node->bCommentBubblePinned)
2588 Объявляет — const INodeTemplate* Template = INodeTemplateRegistry::Get().FindTemplate(FInputNodeTemplate::GetRegistryKey());
2589 Вызывает checkf(Template, TEXT("Failed to find InputNodeTemplate, which is required for migrating editor document data"))
2594 Вызывает IterateInputs([this, &OutBuilder, Template](UMetasoundEditorGraphInput& Input) { #if WITH_EDITOR if (GEditor) // Have to check if valid as its unavailable in standalone editor builds` { if (UMetaSoundEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UMetaSoundEditorSubsystem>()) { if (UMetasoundEditorGraphMemberDefaultLiteral* DefaultLiteral = Input.GetLiteral()) { TSubclassOf<UMetasoundEditorGraphMemberDefaultLiteral> SubClass = DefaultLiteral->GetClass(); EditorSubsystem->BindMemberMetadata(OutBuilder, Input, SubClass, DefaultLiteral); } } } #endif // WITH_EDITOR PRAGMA_DISABLE_DEPRECATION_WARNINGS // Presets get rebuilt anyway and may have invalid connections (newly referenced vertices) // that need to be rebuilt later in asset load. if (OutBuilder.GetConstDocumentChecked().RootGraph.PresetOptions.bIsPreset) { return; } PRAGMA_ENABLE_DEPRECATION_WARNINGS // Cache data to be used in edge swapping below, being careful to not reference the input node pointer // or vertex reference within the lower inner loop as the underlying node array may be reallocated by // template nodes being added. const FMetasoundFrontendNode* InputNode = OutBuilder.FindNode(Input.NodeID); // Potentially not used input, which is perfectly valid so early out if (!InputNode) { return; } const FName InputName = InputNode->Name; if (InputNode->Interface.Outputs.IsEmpty()) { UE_LOGF(LogMetaSound, Error, "Failed to migrate input node '%ls': Input has no outputs assigned on interface.", *InputName.ToString()); return; } const FMetasoundFrontendVertex InputNodeOutputVertex = InputNode->Interface.Outputs.Last(); const FGuid InputNodeID = InputNode->GetID(); FMetasoundFrontendEdge EdgeToRemove { InputNodeID, InputNodeOutputVertex.VertexID }; TArray<UMetasoundEditorGraphMemberNode*> Nodes = Input.GetNodes(); for (UMetasoundEditorGraphMemberNode* EdNode : Nodes) { FNodeTemplateGenerateInterfaceParams Params { { InputNodeOutputVertex.TypeName }, { } }; const FMetasoundFrontendNode* TemplateNode = OutBuilder.AddNodeByTemplate(*Template, MoveTemp(Params)); check(TemplateNode); const FGuid& TemplateNodeID = TemplateNode->GetID(); const FGuid& TemplateInputID = TemplateNode->Interface.Inputs.Last().VertexID; const FGuid& TemplateOutputID = TemplateNode->Interface.Outputs.Last().VertexID; OutBuilder.SetNodeLocation(TemplateNodeID, FVector2D(EdNode->NodePosX, EdNode->NodePosY)); // Transform comment to template from input node OutBuilder.SetNodeComment(TemplateNodeID, MoveTemp(EdNode->NodeComment)); OutBuilder.SetNodeCommentVisible(TemplateNodeID, EdNode->bCommentBubblePinned); // Add edge between input node and new template node OutBuilder.AddEdge(FMetasoundFrontendEdge { InputNodeID, InputNodeOutputVertex.VertexID, TemplateNodeID, TemplateInputID }); for (const UEdGraphPin* Pin : EdNode->Pins) { if (Pin && Pin->Direction == EGPD_Output) { for (const UEdGraphPin* Linked : Pin->LinkedTo) { if (Linked) { const UMetasoundEditorGraphNode* ConnectedNode = CastChecked<const UMetasoundEditorGraphNode>(Linked->GetOwningNode()); const FGuid ConnectedNodeID = ConnectedNode->GetNodeID(); if (const FMetasoundFrontendVertex* ConnectedInput = OutBuilder.FindNodeInput(ConnectedNodeID, Linked->GetFName())) { // Swap connection from input node to connected node to now be from template node to connected node EdgeToRemove.ToNodeID = ConnectedNodeID, EdgeToRemove.ToVertexID = ConnectedInput->VertexID; bool bEdgeRemoved = OutBuilder.RemoveEdge(EdgeToRemove); if (!bEdgeRemoved) { UE_LOGF(LogMetaSound, Display, "Editor graph '%ls' migration failed to remove exact node '%ls' connection to class output '%ls': Removing any existing connections.", *ConnectedNode->GetDisplayName().ToString(), *Linked->GetName(), *InputName.ToString()); bEdgeRemoved = OutBuilder.RemoveEdgeToNodeInput(ConnectedNodeID, ConnectedInput->VertexID); } if (bEdgeRemoved) { OutBuilder.AddEdge(FMetasoundFrontendEdge { TemplateNodeID, TemplateOutputID, ConnectedNodeID, ConnectedInput->VertexID }); } else { UE_LOGF(LogMetaSound, Display, "Editor graph '%ls' migration failed to remove connected for node '%ls' class output '%ls': Ignoring connection upgrade from input '%ls' ", *OutBuilder.GetDebugName(), *ConnectedNode->GetDisplayName().ToString(), *Linked->GetName(), *InputName.ToString()); } } else { UE_LOGF(LogMetaSound, Display, "Editor graph '%ls' migration failed to find node '%ls' class output '%ls': Ignoring connection upgrade from input '%ls'", *OutBuilder.GetDebugName(), *ConnectedNode->GetDisplayName().ToString(), *Linked->GetName(), *InputName.ToString()); } } } } } } })
2726 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // 4. Add comment nodes as builder graph comments to frontend document // (No need to propagate comments for presets) if (!OutBuilder.GetConstDocumentChecked().RootGraph.PresetOptions.bIsPreset)
2731 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS TArray<UEdGraphNode_Comment*> CommentNodes;
2733 Вызывает GetNodesOfClass(CommentNodes)
2734 Перебор — for (UEdGraphNode_Comment* Node : CommentNodes)
2736   Объявляет — FMetaSoundFrontendGraphComment& NewComment = OutBuilder.FindOrAddGraphComment(FGuid::NewGuid());
2737   Вызывает UMetasoundEditorGraphCommentNode::ConvertToFrontendComment(*Node, NewComment)
2744 Объявляет — const TArray<FMetasoundFrontendNode>& GraphNodes = OutBuilder.FindConstBuildGraphChecked().Nodes;
2745 Объявляет — TMap<FGuid, const UMetasoundEditorGraphNode*> EdNodeMap;
2746 Вызывает Algo::Transform(AllMetaSoundNodes, EdNodeMap, [](const UEdGraphNode* Node) { return TTuple<FGuid, const UMetasoundEditorGraphNode*>(Node->NodeGuid, Cast<const UMetasoundEditorGraphNode>(Node)); })
2750 Перебор — for (const FMetasoundFrontendNode& Node : GraphNodes)
2752   Если (const FMetasoundFrontendClass* Class = OutBuilder.FindDependency(Node.ClassID))
2755     Если (Class->Metadata.GetType() == EMetasoundFrontendClassType::Input)
2757       Вызывает OutBuilder.RemoveNodeLocation(Node.GetID())
2759     Иначе
2761       Объявляет — const TMap<FGuid, FVector2D>& Locations = Node.Style.Display.Locations;
2762       Если (Locations.Num() > 1)
2764         Объявляет — TPair<FGuid, FVector2D> DefaultLocation;
2765         Перебор — for (const TPair<FGuid, FVector2D>& Pair : Locations)
2767           Записывает в DefaultLocation значение Pair
2768           Если (const UMetasoundEditorGraphNode* MetaSoundNode = EdNodeMap.FindRef(Pair.Key))
2770             Если (MetaSoundNode->GetNodeID() == Node.GetID())
2772               Выходит из ближайшего цикла или switch — break;
2778         Вызывает OutBuilder.RemoveNodeLocation(Node.GetID())
2779         Вызывает OutBuilder.SetNodeLocation(Node.GetID(), DefaultLocation.Value, &DefaultLocation.Key)
```

<a id="sym-677536"></a>

## UMetasoundEditorGraph::MigrateEditorDocumentData::__anona745d2d21602

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2595 · function

```
UMetasoundEditorGraph::MigrateEditorDocumentData::__anona745d2d21602(UMetasoundEditorGraphInput& Input)
```

Лямбда AST с фрагментами · строки 2595–2724

```
2594 Захват лямбды — [this, &OutBuilder, Template]
2596 Ветка препроцессора — #if WITH_EDITOR
2597   Если (GEditor)
2599     Если (UMetaSoundEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UMetaSoundEditorSubsystem>())
2601       Если (UMetasoundEditorGraphMemberDefaultLiteral* DefaultLiteral = Input.GetLiteral())
2603         Объявляет — TSubclassOf<UMetasoundEditorGraphMemberDefaultLiteral> SubClass = DefaultLiteral->GetClass();
2604         Вызывает EditorSubsystem->BindMemberMetadata(OutBuilder, Input, SubClass, DefaultLiteral)
2610 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Presets get rebuilt anyway and may have invalid connections (newly referenced vertices) // that need to be rebuilt later in asset load. if (OutBuilder.GetConstDocumentChecked().RootGraph.PresetOptions.bIsPreset)
2615 Завершает вызов без значения
2617 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Cache data to be used in edge swapping below, being careful to not reference the input node pointer // or vertex reference within the lower inner loop as the underlying node array may be reallocated by // template nodes being added. const FMetasoundFrontendNode* InputNode = OutBuilder.FindNode(Input.NodeID);
2625 Если (!InputNode)
2627   Завершает вызов без значения
2630 Объявляет — const FName InputName = InputNode->Name;
2631 Если (InputNode->Interface.Outputs.IsEmpty())
2633   Вызывает UE_LOGF(LogMetaSound, Error, "Failed to migrate input node '%ls': Input has no outputs assigned on interface.", *InputName.ToString())
2634   Завершает вызов без значения
2637 Объявляет — const FMetasoundFrontendVertex InputNodeOutputVertex = InputNode->Interface.Outputs.Last();
2639 Объявляет — const FGuid InputNodeID = InputNode->GetID();
2640 Объявляет — FMetasoundFrontendEdge EdgeToRemove { InputNodeID, InputNodeOutputVertex.VertexID };
2642 Объявляет — TArray<UMetasoundEditorGraphMemberNode*> Nodes = Input.GetNodes();
2643 Перебор — for (UMetasoundEditorGraphMemberNode* EdNode : Nodes)
2645   Объявляет — FNodeTemplateGenerateInterfaceParams Params { { InputNodeOutputVertex.TypeName }, { } };
2646   Объявляет — const FMetasoundFrontendNode* TemplateNode = OutBuilder.AddNodeByTemplate(*Template, MoveTemp(Params));
2647   Вызывает check(TemplateNode)
2649   Объявляет — const FGuid& TemplateNodeID = TemplateNode->GetID();
2650   Объявляет — const FGuid& TemplateInputID = TemplateNode->Interface.Inputs.Last().VertexID;
2651   Объявляет — const FGuid& TemplateOutputID = TemplateNode->Interface.Outputs.Last().VertexID;
2652   Вызывает OutBuilder.SetNodeLocation(TemplateNodeID, FVector2D(EdNode->NodePosX, EdNode->NodePosY))
2655   Вызывает OutBuilder.SetNodeComment(TemplateNodeID, MoveTemp(EdNode->NodeComment))
2656   Вызывает OutBuilder.SetNodeCommentVisible(TemplateNodeID, EdNode->bCommentBubblePinned)
2659   Вызывает OutBuilder.AddEdge(FMetasoundFrontendEdge { InputNodeID, InputNodeOutputVertex.VertexID, TemplateNodeID, TemplateInputID })
2667   Перебор — for (const UEdGraphPin* Pin : EdNode->Pins)
2669     Если (Pin && Pin->Direction == EGPD_Output)
2671       Перебор — for (const UEdGraphPin* Linked : Pin->LinkedTo)
2673         Если (Linked)
2675           Объявляет — const UMetasoundEditorGraphNode* ConnectedNode = CastChecked<const UMetasoundEditorGraphNode>(Linked->GetOwningNode());
2676           Объявляет — const FGuid ConnectedNodeID = ConnectedNode->GetNodeID();
2677           Если (const FMetasoundFrontendVertex* ConnectedInput = OutBuilder.FindNodeInput(ConnectedNodeID, Linked->GetFName()))
2680             Операция — EdgeToRemove.ToNodeID = ConnectedNodeID, EdgeToRemove.ToVertexID = ConnectedInput->VertexID
2682             Объявляет — bool bEdgeRemoved = OutBuilder.RemoveEdge(EdgeToRemove);
2683             Если (!bEdgeRemoved)
2685               Вызывает UE_LOGF(LogMetaSound, Display, "Editor graph '%ls' migration failed to remove exact node '%ls' connection to class output '%ls': Removing any existing connections.", *ConnectedNode->GetDisplayName().ToString(), *Linked->GetName(), *InputName.ToString())
2689               Записывает в bEdgeRemoved значение OutBuilder.RemoveEdgeToNodeInput(ConnectedNodeID, ConnectedInput->VertexID)
2692             Если (bEdgeRemoved)
2694               Вызывает OutBuilder.AddEdge(FMetasoundFrontendEdge { TemplateNodeID, TemplateOutputID, ConnectedNodeID, ConnectedInput->VertexID })
2702             Иначе
2704               Вызывает UE_LOGF(LogMetaSound, Display, "Editor graph '%ls' migration failed to remove connected for node '%ls' class output '%ls': Ignoring connection upgrade from input '%ls' ", *OutBuilder.GetDebugName(), *ConnectedNode->GetDisplayName().ToString(), *Linked->GetName(), *InputName.ToString())
2711           Иначе
2713             Вызывает UE_LOGF(LogMetaSound, Display, "Editor graph '%ls' migration failed to find node '%ls' class output '%ls': Ignoring connection upgrade from input '%ls'", *OutBuilder.GetDebugName(), *ConnectedNode->GetDisplayName().ToString(), *Linked->GetName(), *InputName.ToString())
```

<a id="sym-677537"></a>

## UMetasoundEditorGraph::MigrateEditorDocumentData::__anona745d2d21702

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2747 · function

```
UMetasoundEditorGraph::MigrateEditorDocumentData::__anona745d2d21702(const UEdGraphNode* Node)
```

Лямбда AST · строки 2747–2749

```
2746 Захват лямбды — []
2748 Возвращает TTuple<FGuid, const UMetasoundEditorGraphNode*>(Node->NodeGuid, Cast<const UMetasoundEditorGraphNode>(Node))
```

<a id="sym-677538"></a>

## UMetasoundEditorGraph::SetPreviewID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2786 · function

```
void UMetasoundEditorGraph::SetPreviewID(uint32 InPreviewID)
```

Выполняет присваивание PreviewID из InPreviewID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2786–2789

```
2788 Записывает в PreviewID значение InPreviewID
```

<a id="sym-677539"></a>

## UMetasoundEditorGraph::IsPreviewing

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2791 · function

```
bool UMetasoundEditorGraph::IsPreviewing() const
```

AST · строки 2791–2810

```
2793 Если (GEditor)
2795   Объявляет — UAudioComponent* PreviewComponent = GEditor->GetPreviewAudioComponent();
2796   Если (!PreviewComponent)
2798     Возвращает false
2801   Если (!PreviewComponent->IsPlaying())
2803     Возвращает false
2806   Возвращает PreviewComponent->GetUniqueID() == PreviewID
2809 Возвращает false
```

<a id="sym-677540"></a>

## UMetasoundEditorGraph::IsEditable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2812 · function

```
bool UMetasoundEditorGraph::IsEditable() const
```

AST · строки 2812–2815

```
2814 Возвращает GetGraphHandle()->GetGraphStyle().bIsGraphEditable
```

<a id="sym-677541"></a>

## UMetasoundEditorGraph::IterateInputs

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2817 · function

```
void UMetasoundEditorGraph::IterateInputs(TFunctionRef<void (UMetasoundEditorGraphInput &)> InFunction) const
```

AST · строки 2817–2826

```
2819 Перебор — for (UMetasoundEditorGraphInput* Input : Inputs)
2821   Если (Input)
2823     Вызывает InFunction(*Input)
```

<a id="sym-677542"></a>

## UMetasoundEditorGraph::IterateOutputs

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2828 · function

```
void UMetasoundEditorGraph::IterateOutputs(TFunctionRef<void (UMetasoundEditorGraphOutput &)> InFunction) const
```

AST · строки 2828–2837

```
2830 Перебор — for (UMetasoundEditorGraphOutput* Output : Outputs)
2832   Если (ensure(Output))
2834     Вызывает InFunction(*Output)
```

<a id="sym-677543"></a>

## UMetasoundEditorGraph::IterateVariables

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2839 · function

```
void UMetasoundEditorGraph::IterateVariables(TFunctionRef<void (UMetasoundEditorGraphVariable &)> InFunction) const
```

AST · строки 2839–2848

```
2841 Перебор — for (UMetasoundEditorGraphVariable* Variable : Variables)
2843   Если (ensure(Variable))
2845     Вызывает InFunction(*Variable)
```

<a id="sym-677544"></a>

## UMetasoundEditorGraph::IterateMembers

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2850 · function

```
void UMetasoundEditorGraph::IterateMembers(TFunctionRef<void (UMetasoundEditorGraphMember &)> InFunction) const
```

AST · строки 2850–2875

```
2852 Перебор — for (UMetasoundEditorGraphInput* Input : Inputs)
2854   Если (Input)
2856     Вызывает InFunction(*Input)
2860 Перебор — for (UMetasoundEditorGraphOutput* Output : Outputs)
2862   Если (ensure(Output))
2864     Вызывает InFunction(*Output)
2868 Перебор — for (UMetasoundEditorGraphVariable* Variable : Variables)
2870   Если (ensure(Variable))
2872     Вызывает InFunction(*Variable)
```

<a id="sym-677545"></a>

## UMetasoundEditorGraph::ValidateInternal

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraph.cpp, строка 2877 · function

```
void UMetasoundEditorGraph::ValidateInternal(Metasound::Editor::FGraphValidationResults & OutResults)
```

AST · строки 2877–2910

```
2879 Объявляет — using namespace Metasound::Editor;
2880 Объявляет — using namespace Metasound::Engine;
2881 Объявляет — using namespace Metasound::Frontend;
2883 Записывает в OutResults значение FGraphValidationResults()
2884 Объявляет — TSet<FGuid> NodeGuids;
2885 Объявляет — TArray<UMetasoundEditorGraphNode*> NodesToValidate;
2886 Вызывает GetNodesOfClass<UMetasoundEditorGraphNode>(NodesToValidate)
2887 Объявляет — bool bNodeIdFound = false;
2888 Объявляет — const FMetaSoundFrontendDocumentBuilder& Builder = FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(&GetMetasoundChecked());
2889 Перебор — for (UMetasoundEditorGraphNode* Node : NodesToValidate)
2891   Вызывает Node->CacheBreadcrumb()
2892   Объявляет — FGraphNodeValidationResult NodeResult(*Node);
2897   Если (!Node->IsA<UMetasoundEditorGraphInputNode>() && !Node->IsA<UMetasoundEditorGraphVariableNode>())
2899     Вызывает NodeGuids.Add(Node->GetNodeID(), &bNodeIdFound)
2900     Если (bNodeIdFound)
2902       Вызывает NodeResult.SetMessage(EMessageSeverity::Warning, TEXT("The internal node this represents is referenced multiple times and may have unintended behavior. Please delete and readd this node."))
2906   Вызывает Node->Validate(Builder, NodeResult)
2908   Вызывает OutResults.NodeResults.Add(MoveTemp(NodeResult))
```

<a id="sym-677546"></a>

## Metasound::Editor::GraphBuilderPrivate::RecurseClearDocumentModified

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 99 · function

```
void Metasound::Editor::GraphBuilderPrivate::RecurseClearDocumentModified(FMetasoundAssetBase & InAssetBase)
```

AST · строки 99–113

```
101 Объявляет — using namespace Metasound::Frontend;
103 Вызывает InAssetBase.GetModifyContext().ClearDocumentModified()
105 Объявляет — TArray<FMetasoundAssetBase*> References;
106 Вызывает ensureAlways(IMetaSoundAssetManager::GetChecked().TryLoadReferencedAssets(InAssetBase, References))
107 Перебор — for (FMetasoundAssetBase* Reference : References)
109   Вызывает check(Reference)
110   Вызывает Reference->GetModifyContext().ClearDocumentModified()
111   Вызывает RecurseClearDocumentModified(*Reference)
```

<a id="sym-677547"></a>

## Metasound::Editor::GraphBuilderPrivate::SynchronizeGraphRecursively

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 115 · function

```
void Metasound::Editor::GraphBuilderPrivate::SynchronizeGraphRecursively(const FMetaSoundFrontendDocumentBuilder & InBuilder,UMetasoundEditorGraph & OutGraph,bool bSkipIfModifyContextUnchanged)
```

AST · строки 115–150

```
117 Объявляет — using namespace Engine;
118 Объявляет — using namespace Frontend;
120 Объявляет — UObject& MetaSound = InBuilder.CastDocumentObjectChecked<UObject>();
121 Объявляет — FMetasoundAssetBase* MetaSoundAsset = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(&MetaSound);
122 Вызывает check(MetaSoundAsset)
126 Объявляет — TArray<FMetasoundAssetBase*> References;
127 Вызывает ensureAlways(IMetaSoundAssetManager::GetChecked().TryLoadReferencedAssets(*MetaSoundAsset, References))
128 Перебор — for (FMetasoundAssetBase* Reference : References)
130   Вызывает check(Reference)
131   Объявляет — UObject* RefObject = Reference->GetOwningAsset();
132   Вызывает check(RefObject)
133   Объявляет — FMetaSoundFrontendDocumentBuilder& RefBuilder = FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(RefObject);
135   Объявляет — UMetasoundEditorGraph* Graph = nullptr;
136   Вызывает FGraphBuilder::BindEditorGraph(RefBuilder, &Graph)
137   Вызывает SynchronizeGraphRecursively(RefBuilder, *Graph, bSkipIfModifyContextUnchanged)
140 Если (bSkipIfModifyContextUnchanged && !MetaSoundAsset->GetConstModifyContext().GetDocumentModified())
142   Завершает вызов без значения
145 Вызывает FGraphBuilder::SynchronizeComments(InBuilder, OutGraph)
146 Вызывает FGraphBuilder::SynchronizeGraphMembers(InBuilder, OutGraph)
147 Вызывает FGraphBuilder::SynchronizeOutputNodes(InBuilder, OutGraph)
148 Вызывает FGraphBuilder::SynchronizeNodes(InBuilder, OutGraph)
149 Вызывает FGraphBuilder::SynchronizeConnections(InBuilder, OutGraph)
```

<a id="sym-677548"></a>

## Metasound::Editor::FGraphBuilder::CanInspectPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 153 · function

```
bool Metasound::Editor::FGraphBuilder::CanInspectPin(const UEdGraphPin * InPin)
```

AST · строки 153–221

```
156 Если (!InPin || InPin->IsPendingKill())
158   Возвращает false
162 Если (InPin->bOrphanedPin)
164   Возвращает false
168 Если (InPin->LinkedTo.IsEmpty())
170   Возвращает false
174 Объявляет — const UEdGraphNode* OwningNode = InPin->GetOwningNodeUnchecked();
175 Если (!OwningNode || !OwningNode->IsNodeEnabled())
177   Возвращает false
180 Объявляет — TSharedPtr<FEditor> Editor = GetEditorForPin(*InPin);
181 Если (!Editor.IsValid())
183   Возвращает false
186 Если (!Editor->IsPlaying())
188   Возвращает false
191 Объявляет — FName DataType;
192 Если (InPin->Direction == EGPD_Input)
194   Объявляет — Frontend::FConstInputHandle InputHandle = GetConstInputHandleFromPin(InPin);
195   Записывает в DataType значение InputHandle->GetDataType()
197 Иначе
199   Объявляет — Frontend::FConstOutputHandle OutputHandle = GetConstOutputHandleFromPin(InPin);
200   Записывает в DataType значение OutputHandle->GetDataType()
203 Объявляет — const bool bIsSupportedType = DataType == GetMetasoundDataTypeName<float>() || DataType == GetMetasoundDataTypeName<int32>() || DataType == GetMetasoundDataTypeName<FString>() || DataType == GetMetasoundDataTypeName<bool>() || DataType == GetMetasoundDataTypeName<FAudioBuffer>();
209 Если (!bIsSupportedType)
211   Возвращает false
214 Объявляет — const UEdGraphPin* ReroutedPin = FindReroutedOutputPin(InPin);
215 Если (ReroutedPin != InPin)
217   Возвращает false
220 Возвращает true
```

<a id="sym-677549"></a>

## Metasound::Editor::FGraphBuilder::CreateCommentNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 223 · function

```
UMetasoundEditorGraphCommentNode * Metasound::Editor::FGraphBuilder::CreateCommentNode(UObject & InMetaSound,bool bInSelectNewNode,FGuid InCommentID)
```

AST · строки 223–237

```
225 Объявляет — FMetasoundAssetBase* MetaSoundAsset = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(&InMetaSound);
226 Вызывает check(MetaSoundAsset)
227 Объявляет — UEdGraph& Graph = MetaSoundAsset->GetGraphChecked();
228 Объявляет — FGraphNodeCreator<UMetasoundEditorGraphCommentNode> NodeCreator(Graph);
229 Если (UMetasoundEditorGraphCommentNode* NewNode = NodeCreator.CreateNode(bInSelectNewNode))
231   Записывает в NewNode->CommentID значение InCommentID
232   Вызывает NodeCreator.Finalize()
233   Возвращает NewNode
236 Возвращает nullptr
```

<a id="sym-677550"></a>

## Metasound::Editor::FGraphBuilder::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 239 · function

```
FText Metasound::Editor::FGraphBuilder::GetDisplayName(const FMetasoundFrontendClassMetadata & InClassMetadata,FName InNodeName,bool bInIncludeNamespace)
```

AST · строки 239–299

```
241 Объявляет — using namespace Frontend;
243 Объявляет — FText DisplayName;
244 Объявляет — auto GetAssetDisplayNameFromMetadata = [&DisplayName](const FMetasoundFrontendClassMetadata& Metadata) { DisplayName = Metadata.GetDisplayName(); if (DisplayName.IsEmptyOrWhitespace()) { const bool bIsAssetClass = IMetaSoundAssetManager::GetChecked().IsAssetClass(Metadata); if (bIsAssetClass) { const FTopLevelAssetPath Path = IMetaSoundAssetManager::GetChecked().FindAssetPath(FMetaSoundAssetKey(Metadata)); if (Path.IsValid()) { DisplayName = FText::FromName(Path.GetAssetName()); } } } };
262 Вызывает GetAssetDisplayNameFromMetadata(InClassMetadata)
267 Если (DisplayName.IsEmptyOrWhitespace())
269   Объявляет — FMetasoundFrontendClass ClassWithHighestVersion;
270   Если (ISearchEngine::Get().FindClassWithHighestVersion(InClassMetadata.GetClassName(), ClassWithHighestVersion))
272     Вызывает GetAssetDisplayNameFromMetadata(ClassWithHighestVersion.Metadata)
276 Если (DisplayName.IsEmptyOrWhitespace() || bInIncludeNamespace)
278   Объявляет — FName Namespace;
279   Объявляет — FName ParameterName;
280   Вызывает Audio::FParameterPath::SplitName(InNodeName, Namespace, ParameterName)
283   Если (DisplayName.IsEmptyOrWhitespace())
285     Записывает в DisplayName значение FText::FromString(ParameterName.ToString())
289   Если (bInIncludeNamespace)
291     Если (!Namespace.IsNone())
293       Возвращает FText::Format(LOCTEXT("ClassMetadataDisplayNameWithNamespaceFormat", "{0} ({1})"), DisplayName, FText::FromName(Namespace))
298 Возвращает DisplayName
```

<a id="sym-677551"></a>

## Metasound::Editor::FGraphBuilder::GetDisplayName::__anoncf56bf390102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 245 · function

```
Metasound::Editor::FGraphBuilder::GetDisplayName::__anoncf56bf390102(const FMetasoundFrontendClassMetadata& Metadata)
```

Лямбда AST · строки 245–259

```
244 Захват лямбды — [&DisplayName]
246 Записывает в DisplayName значение Metadata.GetDisplayName()
247 Если (DisplayName.IsEmptyOrWhitespace())
249   Объявляет — const bool bIsAssetClass = IMetaSoundAssetManager::GetChecked().IsAssetClass(Metadata);
250   Если (bIsAssetClass)
252     Объявляет — const FTopLevelAssetPath Path = IMetaSoundAssetManager::GetChecked().FindAssetPath(FMetaSoundAssetKey(Metadata));
253     Если (Path.IsValid())
255       Записывает в DisplayName значение FText::FromName(Path.GetAssetName())
```

<a id="sym-677552"></a>

## Metasound::Editor::FGraphBuilder::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 301 · function

```
FText Metasound::Editor::FGraphBuilder::GetDisplayName(const Frontend::INodeController & InFrontendNode,bool bInIncludeNamespace)
```

AST · строки 301–312

```
303 Объявляет — using namespace Frontend;
305 Объявляет — FText DisplayName = InFrontendNode.GetDisplayName();
306 Если (!DisplayName.IsEmptyOrWhitespace())
308   Возвращает DisplayName
311 Возвращает GetDisplayName(InFrontendNode.GetClassMetadata(), InFrontendNode.GetNodeName(), bInIncludeNamespace)
```

<a id="sym-677553"></a>

## Metasound::Editor::FGraphBuilder::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 314 · function

```
FText Metasound::Editor::FGraphBuilder::GetDisplayName(const Frontend::IInputController & InFrontendInput)
```

AST · строки 314–322

```
316 Объявляет — FText DisplayName = InFrontendInput.GetDisplayName();
317 Если (DisplayName.IsEmptyOrWhitespace())
319   Записывает в DisplayName значение FText::FromName(InFrontendInput.GetName())
321 Возвращает DisplayName
```

<a id="sym-677554"></a>

## Metasound::Editor::FGraphBuilder::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 324 · function

```
FText Metasound::Editor::FGraphBuilder::GetDisplayName(const Frontend::IOutputController & InFrontendOutput)
```

AST · строки 324–332

```
326 Объявляет — FText DisplayName = InFrontendOutput.GetDisplayName();
327 Если (DisplayName.IsEmptyOrWhitespace())
329   Записывает в DisplayName значение FText::FromName(InFrontendOutput.GetName())
331 Возвращает DisplayName
```

<a id="sym-677555"></a>

## Metasound::Editor::FGraphBuilder::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 334 · function

```
FText Metasound::Editor::FGraphBuilder::GetDisplayName(const Frontend::IVariableController & InFrontendVariable,bool bInIncludeNamespace)
```

AST · строки 334–351

```
336 Объявляет — FText DisplayName = InFrontendVariable.GetDisplayName();
337 Если (DisplayName.IsEmptyOrWhitespace())
339   Объявляет — FName Namespace;
340   Объявляет — FName ParameterName;
341   Вызывает Audio::FParameterPath::SplitName(InFrontendVariable.GetName(), Namespace, ParameterName)
343   Записывает в DisplayName значение FText::FromName(ParameterName)
344   Если (bInIncludeNamespace && !Namespace.IsNone())
346     Возвращает FText::Format(LOCTEXT("ClassMetadataDisplayNameWithNamespaceFormat", "{0} ({1})"), DisplayName, FText::FromName(Namespace))
350 Возвращает DisplayName
```

<a id="sym-677556"></a>

## Metasound::Editor::FGraphBuilder::AddTemplateNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 353 · function

```
UMetasoundEditorGraphExternalNode * Metasound::Editor::FGraphBuilder::AddTemplateNode(UObject & InMetaSound,const FGuid & InNodeID,const FMetasoundFrontendClassMetadata & InMetadata,bool bInSelectNewNode)
```

AST · строки 353–367

```
355 Объявляет — const EMetasoundFrontendClassType ClassType = InMetadata.GetType();
356 Если (ensureMsgf(ClassType == EMetasoundFrontendClassType::Template, TEXT("Cannot call 'AddTemplateNode' with node of class type '%s'."), LexToString(ClassType)))
358   Объявляет — auto InitNodeFunc = [&InMetadata, &InNodeID](UMetasoundEditorGraph&, UMetasoundEditorGraphExternalNode& NewGraphNode) { NewGraphNode.NodeID = InNodeID; NewGraphNode.ClassName = InMetadata.GetClassName(); };
363   Возвращает GraphBuilderPrivate::AddNode<UMetasoundEditorGraphExternalNode>(InMetaSound, InitNodeFunc, bInSelectNewNode)
366 Возвращает nullptr
```

<a id="sym-677557"></a>

## Metasound::Editor::FGraphBuilder::AddTemplateNode::__anoncf56bf390202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 359 · function

```
Metasound::Editor::FGraphBuilder::AddTemplateNode::__anoncf56bf390202(UMetasoundEditorGraph&, UMetasoundEditorGraphExternalNode& NewGraphNode)
```

Лямбда AST · строки 359–362

```
358 Захват лямбды — [&InMetadata, &InNodeID]
360 Записывает в NewGraphNode.NodeID значение InNodeID
361 Записывает в NewGraphNode.ClassName значение InMetadata.GetClassName()
```

<a id="sym-677558"></a>

## Metasound::Editor::FGraphBuilder::AddExternalNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 369 · function

```
UMetasoundEditorGraphExternalNode * Metasound::Editor::FGraphBuilder::AddExternalNode(UObject & InMetaSound,const FGuid & InNodeID,const FMetasoundFrontendClassMetadata & InMetadata,bool bInSelectNewNode)
```

AST · строки 369–388

```
371 Объявляет — using namespace Frontend;
373 Объявляет — const EMetasoundFrontendClassType ClassType = InMetadata.GetType();
374 Если (ensureMsgf(ClassType == EMetasoundFrontendClassType::External, TEXT("Cannot call 'AddExternalNode' with node of class type '%s'."), LexToString(ClassType)))
376   Объявляет — auto InitNodeFunc = [&InMetadata, &InNodeID](UMetasoundEditorGraph& MetasoundGraph, UMetasoundEditorGraphExternalNode& NewGraphNode) { const bool bIsAssetClass = IMetaSoundAssetManager::GetChecked().IsAssetClass(InMetadata); NewGraphNode.bIsClassNative = !bIsAssetClass; NewGraphNode.NodeID = InNodeID; NewGraphNode.ClassName = InMetadata.GetClassName(); };
384   Возвращает GraphBuilderPrivate::AddNode<UMetasoundEditorGraphExternalNode>(InMetaSound, InitNodeFunc, bInSelectNewNode)
387 Возвращает nullptr
```

<a id="sym-677559"></a>

## Metasound::Editor::FGraphBuilder::AddExternalNode::__anoncf56bf390302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 377 · function

```
Metasound::Editor::FGraphBuilder::AddExternalNode::__anoncf56bf390302(UMetasoundEditorGraph& MetasoundGraph, UMetasoundEditorGraphExternalNode& NewGraphNode)
```

Лямбда AST · строки 377–382

```
376 Захват лямбды — [&InMetadata, &InNodeID]
378 Объявляет — const bool bIsAssetClass = IMetaSoundAssetManager::GetChecked().IsAssetClass(InMetadata);
379 Записывает в NewGraphNode.bIsClassNative значение !bIsAssetClass
380 Записывает в NewGraphNode.NodeID значение InNodeID
381 Записывает в NewGraphNode.ClassName значение InMetadata.GetClassName()
```

<a id="sym-677560"></a>

## Metasound::Editor::FGraphBuilder::AddExternalNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 390 · function

```
UMetasoundEditorGraphExternalNode * Metasound::Editor::FGraphBuilder::AddExternalNode(UObject & InMetaSound,const FMetasoundFrontendClassMetadata & InMetadata,bool bInSelectNewNode)
```

AST · строки 390–414

```
392 Объявляет — using namespace Frontend;
393 Объявляет — using namespace Engine;
395 Объявляет — UMetaSoundBuilderBase& Builder = FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(InMetaSound);
396 Объявляет — EMetaSoundBuilderResult Result;
397 Объявляет — const FMetaSoundNodeHandle NewNodeHandle = Builder.AddNodeByClassName(InMetadata.GetClassName(), Result, InMetadata.GetVersion().Major);
398 Если (Result == EMetaSoundBuilderResult::Succeeded && NewNodeHandle.IsSet())
400   Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder.GetConstBuilder();
401   Объявляет — const FMetasoundFrontendNode* NewNode = DocBuilder.FindNode(NewNodeHandle.NodeID);
402   Вызывает check(NewNode)
403   Объявляет — const FMetasoundFrontendClass* Dependency = DocBuilder.FindDependency(NewNode->ClassID);
404   Если (ensure(Dependency))
406     Объявляет — FMetasoundAssetBase* MetaSoundAsset = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(&InMetaSound);
407     Вызывает check(MetaSoundAsset)
408     Вызывает MetaSoundAsset->GetModifyContext().AddNodeIDModified(NewNode->GetID())
409     Возвращает AddExternalNode(InMetaSound, NewNode->GetID(), Dependency->Metadata, bInSelectNewNode)
413 Возвращает nullptr
```

<a id="sym-677561"></a>

## Metasound::Editor::FGraphBuilder::AddExternalNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 416 · function

```
Frontend::FNodeHandle Metasound::Editor::FGraphBuilder::AddExternalNodeHandle(UObject & InMetaSound,const FMetasoundFrontendClassName & InClassName)
```

AST · строки 416–430

```
418 Объявляет — using namespace Frontend;
420 Объявляет — FMetasoundFrontendClass FrontendClass;
421 Объявляет — bool bDidFindClassWithName = ISearchEngine::Get().FindClassWithHighestVersion(InClassName, FrontendClass);
422 Если (ensure(bDidFindClassWithName))
424   Объявляет — FMetasoundAssetBase* MetaSoundAsset = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(&InMetaSound);
425   Вызывает check(MetaSoundAsset)
426   Возвращает MetaSoundAsset->GetRootGraphHandle()->AddNode(FrontendClass.Metadata)
429 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-677562"></a>

## Metasound::Editor::FGraphBuilder::AddVariableNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 432 · function

```
UMetasoundEditorGraphVariableNode * Metasound::Editor::FGraphBuilder::AddVariableNode(UObject & InMetaSound,const FGuid & InNodeID,bool bInSelectNewNode)
```

AST · строки 432–472

```
434 Объявляет — using namespace Frontend;
436 Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = IDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(&InMetaSound);
438 Объявляет — const FMetasoundFrontendNode* FrontendNode = Builder.FindNode(InNodeID);
439 Вызывает check(FrontendNode)
441 Объявляет — const FMetasoundFrontendClass* Class = Builder.FindDependency(FrontendNode->ClassID);
442 Вызывает check(Class)
444 Объявляет — const FMetasoundFrontendClassMetadata& Metadata = Class->Metadata;
445 Объявляет — EMetasoundFrontendClassType ClassType = Metadata.GetType();
446 Объявляет — const bool bIsSupportedClassType = (ClassType == EMetasoundFrontendClassType::VariableAccessor) || (ClassType == EMetasoundFrontendClassType::VariableDeferredAccessor) || (ClassType == EMetasoundFrontendClassType::VariableMutator);
450 Если (ensureMsgf(bIsSupportedClassType, TEXT("Cannot call 'AddVariableNode' with node of class type '%s'"), LexToString(ClassType)))
452   Объявляет — const FMetasoundFrontendVariable* FrontendVariable = Builder.FindGraphVariableByNodeID(InNodeID);
453   Если (ensure(FrontendVariable))
455     Объявляет — auto InitNodeFunc = [&FrontendVariable, &InNodeID, &Metadata](UMetasoundEditorGraph& MetasoundGraph, UMetasoundEditorGraphVariableNode& NewGraphNode) { UMetasoundEditorGraphVariable* Variable = MetasoundGraph.FindOrAddVariable(FrontendVariable->Name); if (ensure(Variable)) { NewGraphNode.Variable = Variable; NewGraphNode.NodeID = InNodeID; NewGraphNode.ClassName = Metadata.GetClassName(); NewGraphNode.ClassType = Metadata.GetType(); } };
467     Возвращает GraphBuilderPrivate::AddNode<UMetasoundEditorGraphVariableNode>(InMetaSound, InitNodeFunc, bInSelectNewNode)
471 Возвращает nullptr
```

<a id="sym-677563"></a>

## Metasound::Editor::FGraphBuilder::AddVariableNode::__anoncf56bf390402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 456 · function

```
Metasound::Editor::FGraphBuilder::AddVariableNode::__anoncf56bf390402(UMetasoundEditorGraph& MetasoundGraph, UMetasoundEditorGraphVariableNode& NewGraphNode)
```

Лямбда AST · строки 456–465

```
455 Захват лямбды — [&FrontendVariable, &InNodeID, &Metadata]
457 Объявляет — UMetasoundEditorGraphVariable* Variable = MetasoundGraph.FindOrAddVariable(FrontendVariable->Name);
458 Если (ensure(Variable))
460   Записывает в NewGraphNode.Variable значение Variable
461   Записывает в NewGraphNode.NodeID значение InNodeID
462   Записывает в NewGraphNode.ClassName значение Metadata.GetClassName()
463   Записывает в NewGraphNode.ClassType значение Metadata.GetType()
```

<a id="sym-677564"></a>

## Metasound::Editor::FGraphBuilder::AddInputNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 474 · function

```
UMetasoundEditorGraphInputNode * Metasound::Editor::FGraphBuilder::AddInputNode(UObject & InMetaSound,const FGuid & InTemplateNodeID,bool bInSelectNewNode)
```

AST · строки 474–514

```
476 Объявляет — using namespace Frontend;
478 Объявляет — using namespace Engine;
479 Объявляет — using namespace Frontend;
481 Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(&InMetaSound);
482 Если (const FMetasoundFrontendNode* TemplateNode = Builder.FindNode(InTemplateNodeID))
484   Если (const FMetasoundFrontendClass* Class = Builder.FindDependency(TemplateNode->ClassID))
486     Объявляет — const EMetasoundFrontendClassType& ClassType = Class->Metadata.GetType();
487     Если (ensureMsgf(ClassType == EMetasoundFrontendClassType::Template, TEXT("Cannot call 'AddInputNode' with node of class type '%s': Must be input template."), LexToString(ClassType)))
489       Если (ensureMsgf(Class->Metadata.GetClassName() == FInputNodeTemplate::ClassName, TEXT("Cannot call 'AddInputNode with node handle that is not of class '%s'"), *FInputNodeTemplate::ClassName.ToString()))
491         Объявляет — const FGuid& TemplateNodeInputVertexID = TemplateNode->Interface.Inputs.Last().VertexID;
492         Объявляет — auto InitNodeFunc = [&Builder, &TemplateNodeInputVertexID, &InTemplateNodeID](UMetasoundEditorGraph& MetasoundGraph, UMetasoundEditorGraphInputNode& NewGraphNode) { const FMetasoundFrontendNode* ConnectedInputNode = nullptr; Builder.FindNodeOutputConnectedToNodeInput(InTemplateNodeID, TemplateNodeInputVertexID, &ConnectedInputNode); if (ensureMsgf(ConnectedInputNode, TEXT("Failed to find required input connected to template node"))) { UMetasoundEditorGraphInput* Input = MetasoundGraph.FindOrAddInput(ConnectedInputNode->GetID()); if (ensure(Input)) { NewGraphNode.Input = Input; NewGraphNode.NodeID = InTemplateNodeID; } } };
507         Возвращает GraphBuilderPrivate::AddNode<UMetasoundEditorGraphInputNode>(InMetaSound, InitNodeFunc, bInSelectNewNode)
513 Возвращает nullptr
```

<a id="sym-677565"></a>

## Metasound::Editor::FGraphBuilder::AddInputNode::__anoncf56bf390502

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 493 · function

```
Metasound::Editor::FGraphBuilder::AddInputNode::__anoncf56bf390502(UMetasoundEditorGraph& MetasoundGraph, UMetasoundEditorGraphInputNode& NewGraphNode)
```

Лямбда AST · строки 493–505

```
492 Захват лямбды — [&Builder, &TemplateNodeInputVertexID, &InTemplateNodeID]
494 Объявляет — const FMetasoundFrontendNode* ConnectedInputNode = nullptr;
495 Вызывает Builder.FindNodeOutputConnectedToNodeInput(InTemplateNodeID, TemplateNodeInputVertexID, &ConnectedInputNode)
496 Если (ensureMsgf(ConnectedInputNode, TEXT("Failed to find required input connected to template node")))
498   Объявляет — UMetasoundEditorGraphInput* Input = MetasoundGraph.FindOrAddInput(ConnectedInputNode->GetID());
499   Если (ensure(Input))
501     Записывает в NewGraphNode.Input значение Input
502     Записывает в NewGraphNode.NodeID значение InTemplateNodeID
```

<a id="sym-677566"></a>

## Metasound::Editor::FGraphBuilder::AddOutputNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 516 · function

```
UMetasoundEditorGraphOutputNode * Metasound::Editor::FGraphBuilder::AddOutputNode(UObject & InMetaSound,const FGuid & InNodeID,bool bInSelectNewNode)
```

AST · строки 516–545

```
518 Объявляет — using namespace Engine;
519 Объявляет — using namespace Frontend;
521 Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(&InMetaSound);
522 Если (const FMetasoundFrontendNode* Node = Builder.FindNode(InNodeID))
524   Если (const FMetasoundFrontendClass* Class = Builder.FindDependency(Node->ClassID))
526     Объявляет — const EMetasoundFrontendClassType& ClassType = Class->Metadata.GetType();
527     Если (ensureMsgf(ClassType == EMetasoundFrontendClassType::Output, TEXT("Cannot call 'AddOutputNode' with node of class type '%s'"), LexToString(ClassType)))
529       Объявляет — auto InitNodeFunc = [&InNodeID](UMetasoundEditorGraph& MetasoundGraph, UMetasoundEditorGraphOutputNode& NewGraphNode) { UMetasoundEditorGraphOutput* Output = MetasoundGraph.FindOrAddOutput(InNodeID); if (ensure(Output)) { NewGraphNode.Output = Output; } };
538       Вызывает Builder.GetConstDocumentChecked().Metadata.ModifyContext.AddNodeIDModified(InNodeID)
539       Возвращает GraphBuilderPrivate::AddNode<UMetasoundEditorGraphOutputNode>(InMetaSound, InitNodeFunc, bInSelectNewNode)
544 Возвращает nullptr
```

<a id="sym-677567"></a>

## Metasound::Editor::FGraphBuilder::AddOutputNode::__anoncf56bf390602

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 530 · function

```
Metasound::Editor::FGraphBuilder::AddOutputNode::__anoncf56bf390602(UMetasoundEditorGraph& MetasoundGraph, UMetasoundEditorGraphOutputNode& NewGraphNode)
```

Лямбда AST · строки 530–536

```
529 Захват лямбды — [&InNodeID]
531 Объявляет — UMetasoundEditorGraphOutput* Output = MetasoundGraph.FindOrAddOutput(InNodeID);
532 Если (ensure(Output))
534   Записывает в NewGraphNode.Output значение Output
```

<a id="sym-677568"></a>

## Metasound::Editor::FGraphBuilder::ValidateGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 547 · function

```
FGraphValidationResults Metasound::Editor::FGraphBuilder::ValidateGraph(UObject & InMetaSound)
```

AST · строки 547–571

```
549 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::Editor::FGraphBuilder::ValidateGraph)
551 Объявляет — using namespace Frontend;
553 Объявляет — FMetasoundAssetBase* MetaSoundAsset = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(&InMetaSound);
554 Вызывает check(MetaSoundAsset)
559 Объявляет — TArray<FMetasoundAssetBase*> References;
560 Вызывает ensureAlways(IMetaSoundAssetManager::GetChecked().TryLoadReferencedAssets(*MetaSoundAsset, References))
561 Перебор — for (FMetasoundAssetBase* Reference : References)
563   Вызывает check(Reference)
564   Вызывает ValidateGraph(*Reference->GetOwningAsset())
567 Объявляет — FGraphValidationResults Results;
568 Объявляет — UMetasoundEditorGraph& Graph = *CastChecked<UMetasoundEditorGraph>(&MetaSoundAsset->GetGraphChecked());
569 Вызывает Graph.ValidateInternal(Results)
570 Возвращает Results
```

<a id="sym-677569"></a>

## Metasound::Editor::FGraphBuilder::GetBuilderFromPinChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 573 · function

```
UMetaSoundBuilderBase & Metasound::Editor::FGraphBuilder::GetBuilderFromPinChecked(const UEdGraphPin & InPin)
```

Границы Ctags · строки 573–578

```
575 Объявляет — const UMetasoundEditorGraphNode* Node = CastChecked<UMetasoundEditorGraphNode>(InPin.GetOwningNode());
576 Вызывает check(Node)
577 Возвращает Node->GetBuilderChecked()
```

<a id="sym-677570"></a>

## Metasound::Editor::FGraphBuilder::GetDataTypeNameCategories

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 580 · function

```
TArray<FString> Metasound::Editor::FGraphBuilder::GetDataTypeNameCategories(const FName & InDataTypeName)
```

AST · строки 580–594

```
582 Объявляет — FString CategoryString = InDataTypeName.ToString();
584 Объявляет — TArray<FString> Categories;
585 Вызывает CategoryString.ParseIntoArray(Categories, TEXT(":"))
587 Если (Categories.Num() > 0)
590   Вызывает Categories.RemoveAt(Categories.Num() - 1)
593 Возвращает Categories
```

<a id="sym-677571"></a>

## Metasound::Editor::FGraphBuilder::GetEditorForMetasound

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 596 · function

```
TSharedPtr<FEditor> Metasound::Editor::FGraphBuilder::GetEditorForMetasound(const UObject & Metasound)
```

AST · строки 596–608

```
599 Если (TSharedPtr<IToolkit> FoundAssetEditor = FToolkitManager::Get().FindEditorForAsset(&Metasound))
601   Если (FEditor::EditorName == FoundAssetEditor->GetToolkitFName())
603     Возвращает StaticCastSharedPtr<FEditor, IToolkit>(FoundAssetEditor)
607 Возвращает { }
```

<a id="sym-677572"></a>

## Metasound::Editor::FGraphBuilder::GetEditorForGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 610 · function

```
TSharedPtr<FEditor> Metasound::Editor::FGraphBuilder::GetEditorForGraph(const UEdGraph & EdGraph)
```

AST · строки 610–618

```
612 Если (const UMetasoundEditorGraph* MetasoundGraph = Cast<const UMetasoundEditorGraph>(&EdGraph))
614   Возвращает GetEditorForMetasound(MetasoundGraph->GetMetasoundChecked())
617 Возвращает { }
```

<a id="sym-677573"></a>

## Metasound::Editor::FGraphBuilder::GetEditorForNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 620 · function

```
TSharedPtr<FEditor> Metasound::Editor::FGraphBuilder::GetEditorForNode(const UEdGraphNode & InEdNode)
```

AST · строки 620–628

```
622 Если (const UMetasoundEditorGraph* Graph = Cast<UMetasoundEditorGraph>(InEdNode.GetGraph()))
624   Возвращает FGraphBuilder::GetEditorForGraph(*Graph)
627 Возвращает { }
```

<a id="sym-677574"></a>

## Metasound::Editor::FGraphBuilder::GetEditorForPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 630 · function

```
TSharedPtr<FEditor> Metasound::Editor::FGraphBuilder::GetEditorForPin(const UEdGraphPin & InEdPin)
```

AST · строки 630–638

```
632 Если (const UMetasoundEditorGraphNode* Node = Cast<UMetasoundEditorGraphNode>(InEdPin.GetOwningNode()))
634   Возвращает GetEditorForNode(*Node)
637 Возвращает { }
```

<a id="sym-677575"></a>

## Metasound::Editor::FGraphBuilder::GetInputHandleFromPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 640 · function

```
Frontend::FInputHandle Metasound::Editor::FGraphBuilder::GetInputHandleFromPin(const UEdGraphPin * InPin)
```

AST с фрагментами · строки 640–666

```
642 Объявляет — using namespace Frontend;
643 Объявляет — using namespace VariableNames;
645 Если (InPin && ensure(InPin->Direction == EGPD_Input))
647   Если (UMetasoundEditorGraphVariableNode* EdVariableNode = Cast<UMetasoundEditorGraphVariableNode>(InPin->GetOwningNode()))
653     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return EdVariableNode->GetNodeHandle()->GetInputWithVertexName(METASOUND_GET_PARAM_NAME(InputData));
655     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
657   Иначе
657     Если (UMetasoundEditorGraphNode* EdNode = CastChecked<UMetasoundEditorGraphNode>(InPin->GetOwningNode()))
659       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return EdNode->GetNodeHandle()->GetInputWithVertexName(InPin->GetFName());
661       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
665 Возвращает IInputController::GetInvalidHandle()
```

<a id="sym-677576"></a>

## Metasound::Editor::FGraphBuilder::GetConstInputHandleFromPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 668 · function

```
Frontend::FConstInputHandle Metasound::Editor::FGraphBuilder::GetConstInputHandleFromPin(const UEdGraphPin * InPin)
```

AST · строки 668–690

```
670 Объявляет — using namespace Frontend;
671 Объявляет — using namespace VariableNames;
673 Если (InPin && ensure(InPin->Direction == EGPD_Input))
675   Если (const UMetasoundEditorGraphVariableNode* EdVariableNode = Cast<UMetasoundEditorGraphVariableNode>(InPin->GetOwningNode()))
681     Возвращает EdVariableNode->GetConstNodeHandle()->GetConstInputWithVertexName(METASOUND_GET_PARAM_NAME(InputData))
683   Иначе
683     Если (const UMetasoundEditorGraphNode* EdNode = CastChecked<UMetasoundEditorGraphNode>(InPin->GetOwningNode()))
685       Возвращает EdNode->GetConstNodeHandle()->GetConstInputWithVertexName(InPin->GetFName())
689 Возвращает IInputController::GetInvalidHandle()
```

<a id="sym-677577"></a>

## Metasound::Editor::FGraphBuilder::GetPinDataType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 692 · function

```
FName Metasound::Editor::FGraphBuilder::GetPinDataType(const UEdGraphPin * InPin)
```

AST · строки 692–711

```
694 Объявляет — using namespace Frontend;
696 Если (InPin)
698   Если (InPin->Direction == EGPD_Input)
700     Объявляет — FConstInputHandle InputHandle = GetConstInputHandleFromPin(InPin);
701     Возвращает InputHandle->GetDataType()
703   Иначе
705     Объявляет — FConstOutputHandle OutputHandle = GetConstOutputHandleFromPin(InPin);
706     Возвращает OutputHandle->GetDataType()
710 Возвращает { }
```

<a id="sym-677578"></a>

## Metasound::Editor::FGraphBuilder::GetPinVertexHandle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 713 · function

```
FMetasoundFrontendVertexHandle Metasound::Editor::FGraphBuilder::GetPinVertexHandle(const FMetaSoundFrontendDocumentBuilder & InBuilder,const UEdGraphPin * InPin)
```

AST · строки 713–781

```
715 Объявляет — using namespace VariableNames;
717 Если (!InPin)
719   Возвращает { }
722 Объявляет — const UMetasoundEditorGraphNode* OwningNode = CastChecked<UMetasoundEditorGraphNode>(InPin->GetOwningNode());
724 Объявляет — const FGuid NodeID = OwningNode->GetNodeID();
725 Объявляет — const FMetasoundFrontendNode* Node = InBuilder.FindNode(NodeID);
726 Если (!Node)
728   Возвращает { }
731 Объявляет — const FMetasoundFrontendClass* Class = InBuilder.FindDependency(Node->ClassID);
732 Если (!Class)
734   Возвращает { }
737 Объявляет — const FMetasoundFrontendVertex* Vertex = nullptr;
738 Выбор ветви — switch (Class->Metadata.GetType())
740   Ветка EMetasoundFrontendClassType::Variable
741   Ветка EMetasoundFrontendClassType::VariableAccessor
742   Ветка EMetasoundFrontendClassType::VariableDeferredAccessor
743   Ветка EMetasoundFrontendClassType::VariableMutator
749     Записывает в Vertex значение InPin->Direction == EGPD_Input ? InBuilder.FindNodeInput(NodeID, METASOUND_GET_PARAM_NAME(InputData)) : InBuilder.FindNodeOutput(NodeID, METASOUND_GET_PARAM_NAME(OutputData))
752     Выходит из ближайшего цикла или switch — break;
755   Ветка EMetasoundFrontendClassType::Input
757     Записывает в Vertex значение &Node->Interface.Outputs.Last()
758     Выходит из ближайшего цикла или switch — break;
761   Ветка EMetasoundFrontendClassType::Output
763     Записывает в Vertex значение &Node->Interface.Inputs.Last()
764     Выходит из ближайшего цикла или switch — break;
767   Ветка default
769     Записывает в Vertex значение InPin->Direction == EGPD_Input ? InBuilder.FindNodeInput(NodeID, InPin->GetFName()) : InBuilder.FindNodeOutput(NodeID, InPin->GetFName())
775 Объявляет — FMetasoundFrontendVertexHandle VertexHandle { NodeID };
776 Если (Vertex)
778   Записывает в VertexHandle.VertexID значение Vertex->VertexID
780 Возвращает VertexHandle
```

<a id="sym-677579"></a>

## Metasound::Editor::FGraphBuilder::GetPinVertex

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 783 · function

```
const FMetasoundFrontendVertex * Metasound::Editor::FGraphBuilder::GetPinVertex(const FMetaSoundFrontendDocumentBuilder & InBuilder,const UEdGraphPin * InPin,const FMetasoundFrontendNode ** Node)
```

AST · строки 783–850

```
785 Объявляет — using namespace VariableNames;
787 Если (Node)
789   Записывает в *Node значение nullptr
792 Если (!InPin)
794   Возвращает nullptr
797 Объявляет — const UMetasoundEditorGraphNode* OwningNode = CastChecked<UMetasoundEditorGraphNode>(InPin->GetOwningNode());
799 Объявляет — const FGuid NodeID = OwningNode->GetNodeID();
800 Объявляет — const FMetasoundFrontendNode* FoundNode = InBuilder.FindNode(NodeID);
801 Если (!FoundNode)
803   Возвращает nullptr
806 Если (Node)
808   Записывает в *Node значение FoundNode
811 Объявляет — const FMetasoundFrontendClass* Class = InBuilder.FindDependency(FoundNode->ClassID);
812 Если (!Class)
814   Возвращает nullptr
817 Выбор ветви — switch (Class->Metadata.GetType())
819   Ветка EMetasoundFrontendClassType::Variable
820   Ветка EMetasoundFrontendClassType::VariableAccessor
821   Ветка EMetasoundFrontendClassType::VariableDeferredAccessor
822   Ветка EMetasoundFrontendClassType::VariableMutator
828     Возвращает InPin->Direction == EGPD_Input ? InBuilder.FindNodeInput(NodeID, METASOUND_GET_PARAM_NAME(InputData)) : InBuilder.FindNodeOutput(NodeID, METASOUND_GET_PARAM_NAME(OutputData))
832   Ветка EMetasoundFrontendClassType::Input
834     Вызывает ensureMsgf(InPin->Direction == EGPD_Output, TEXT("Querying for hidden input node output vertex, which should never be represented on an editor graph."))
835     Возвращает &FoundNode->Interface.Outputs.Last()
837   Ветка EMetasoundFrontendClassType::Output
839     Вызывает ensureMsgf(InPin->Direction == EGPD_Input, TEXT("Querying for hidden output node input vertex, which should never be represented on an editor graph."))
840     Возвращает &FoundNode->Interface.Inputs.Last()
843   Ветка default
845     Возвращает InPin->Direction == EGPD_Input ? InBuilder.FindNodeInput(NodeID, InPin->GetFName()) : InBuilder.FindNodeOutput(NodeID, InPin->GetFName())
```

<a id="sym-677580"></a>

## Metasound::Editor::FGraphBuilder::GetOutputHandleFromPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 852 · function

```
Frontend::FOutputHandle Metasound::Editor::FGraphBuilder::GetOutputHandleFromPin(const UEdGraphPin * InPin)
```

AST с фрагментами · строки 852–878

```
854 Объявляет — using namespace Frontend;
855 Объявляет — using namespace VariableNames;
857 Если (InPin && ensure(InPin->Direction == EGPD_Output))
859   Если (UMetasoundEditorGraphVariableNode* EdVariableNode = Cast<UMetasoundEditorGraphVariableNode>(InPin->GetOwningNode()))
865     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return EdVariableNode->GetNodeHandle()->GetOutputWithVertexName(METASOUND_GET_PARAM_NAME(OutputData));
867     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
869   Иначе
869     Если (UMetasoundEditorGraphNode* EdNode = CastChecked<UMetasoundEditorGraphNode>(InPin->GetOwningNode()))
871       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return EdNode->GetNodeHandle()->GetOutputWithVertexName(InPin->GetFName());
873       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
877 Возвращает IOutputController::GetInvalidHandle()
```

<a id="sym-677581"></a>

## Metasound::Editor::FGraphBuilder::GetConstOutputHandleFromPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 880 · function

```
Frontend::FConstOutputHandle Metasound::Editor::FGraphBuilder::GetConstOutputHandleFromPin(const UEdGraphPin * InPin)
```

AST · строки 880–902

```
882 Объявляет — using namespace Frontend;
883 Объявляет — using namespace VariableNames;
885 Если (InPin && ensure(InPin->Direction == EGPD_Output))
887   Если (const UMetasoundEditorGraphVariableNode* EdVariableNode = Cast<UMetasoundEditorGraphVariableNode>(InPin->GetOwningNode()))
893     Возвращает EdVariableNode->GetConstNodeHandle()->GetConstOutputWithVertexName(METASOUND_GET_PARAM_NAME(OutputData))
895   Иначе
895     Если (const UMetasoundEditorGraphNode* EdNode = CastChecked<UMetasoundEditorGraphNode>(InPin->GetOwningNode()))
897       Возвращает EdNode->GetConstNodeHandle()->GetConstOutputWithVertexName(InPin->GetFName())
901 Возвращает IOutputController::GetInvalidHandle()
```

<a id="sym-677582"></a>

## Metasound::Editor::FGraphBuilder::IsPreviewingMetaSound

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 904 · function

```
bool Metasound::Editor::FGraphBuilder::IsPreviewingMetaSound(const UObject & InMetaSound)
```

AST · строки 904–923

```
906 Объявляет — using namespace Engine;
908 Если (GEditor)
910   Если (const UAudioComponent* PreviewComponent = GEditor->GetPreviewAudioComponent())
912     Если (PreviewComponent->IsPlaying())
914       Если (const USoundBase* Sound = PreviewComponent->Sound)
916         Возвращает Sound->GetUniqueID() == InMetaSound.GetUniqueID()
922 Возвращает false
```

<a id="sym-677583"></a>

## Metasound::Editor::FGraphBuilder::FindReroutedOutputPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 925 · function

```
UEdGraphPin * Metasound::Editor::FGraphBuilder::FindReroutedOutputPin(UEdGraphPin * OutputPin)
```

AST · строки 925–950

```
927 Объявляет — using namespace Frontend;
929 Если (OutputPin)
931   Если (UMetasoundEditorGraphExternalNode* ExternalNode = Cast<UMetasoundEditorGraphExternalNode>(OutputPin->GetOwningNode()))
933     Если (ExternalNode->GetBreadcrumb().ClassName == FRerouteNodeTemplate::ClassName)
935       Объявляет — auto IsInput = [](UEdGraphPin* Pin) { check(Pin); return Pin->Direction == EGPD_Input; };
936       Если (UEdGraphPin** RerouteInput = ExternalNode->Pins.FindByPredicate(IsInput); RerouteInput && *RerouteInput)
938         Объявляет — TArray<UEdGraphPin*>& LinkedTo = (*RerouteInput)->LinkedTo;
939         Если (!LinkedTo.IsEmpty())
941           Объявляет — UEdGraphPin* ReroutedOutput = LinkedTo.Last();
942           Возвращает FindReroutedOutputPin(ReroutedOutput)
949 Возвращает OutputPin
```

<a id="sym-677584"></a>

## Metasound::Editor::FGraphBuilder::FindReroutedOutputPin::__anoncf56bf390702

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 935 · function

```
Metasound::Editor::FGraphBuilder::FindReroutedOutputPin::__anoncf56bf390702(UEdGraphPin* Pin)
```

Лямбда AST · строки 935–935

```
935 Захват лямбды — []
935 Вызывает check(Pin)
935 Возвращает Pin->Direction == EGPD_Input
```

<a id="sym-677585"></a>

## Metasound::Editor::FGraphBuilder::FindReroutedOutputPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 952 · function

```
const UEdGraphPin * Metasound::Editor::FGraphBuilder::FindReroutedOutputPin(const UEdGraphPin * OutputPin)
```

AST · строки 952–977

```
954 Объявляет — using namespace Frontend;
956 Если (OutputPin)
958   Если (UMetasoundEditorGraphExternalNode* ExternalNode = Cast<UMetasoundEditorGraphExternalNode>(OutputPin->GetOwningNode()))
960     Если (ExternalNode->GetBreadcrumb().ClassName == FRerouteNodeTemplate::ClassName)
962       Объявляет — auto IsInput = [](const UEdGraphPin* Pin) { check(Pin); return Pin->Direction == EGPD_Input; };
963       Если (const UEdGraphPin* const* RerouteInput = ExternalNode->Pins.FindByPredicate(IsInput))
965         Объявляет — const TArray<UEdGraphPin*>& LinkedTo = (*RerouteInput)->LinkedTo;
966         Если (!LinkedTo.IsEmpty())
968           Объявляет — const UEdGraphPin* ReroutedOutput = LinkedTo.Last();
969           Возвращает FindReroutedOutputPin(ReroutedOutput)
976 Возвращает OutputPin
```

<a id="sym-677586"></a>

## Metasound::Editor::FGraphBuilder::FindReroutedOutputPin::__anoncf56bf390802

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 962 · function

```
Metasound::Editor::FGraphBuilder::FindReroutedOutputPin::__anoncf56bf390802(const UEdGraphPin* Pin)
```

Лямбда AST · строки 962–962

```
962 Захват лямбды — []
962 Вызывает check(Pin)
962 Возвращает Pin->Direction == EGPD_Input
```

<a id="sym-677587"></a>

## Metasound::Editor::FGraphBuilder::FindReroutedConstOutputHandleFromPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 979 · function

```
Frontend::FConstOutputHandle Metasound::Editor::FGraphBuilder::FindReroutedConstOutputHandleFromPin(const UEdGraphPin * OutputPin)
```

AST · строки 979–1006

```
981 Объявляет — using namespace Frontend;
983 Если (OutputPin)
985   Если (const UMetasoundEditorGraphExternalNode* ExternalNode = Cast<UMetasoundEditorGraphExternalNode>(OutputPin->GetOwningNode()))
987     Если (ExternalNode->GetBreadcrumb().ClassName == FRerouteNodeTemplate::ClassName)
989       Объявляет — auto IsInput = [](UEdGraphPin* Pin) { check(Pin); return Pin->Direction == EGPD_Input; };
990       Если (const UEdGraphPin* const* RerouteInput = ExternalNode->Pins.FindByPredicate(IsInput))
992         Объявляет — const TArray<UEdGraphPin*>& LinkedTo = (*RerouteInput)->LinkedTo;
993         Если (!LinkedTo.IsEmpty())
995           Объявляет — const UEdGraphPin* ReroutedOutput = LinkedTo.Last();
996           Возвращает FindReroutedConstOutputHandleFromPin(ReroutedOutput)
1002   Возвращает GetConstOutputHandleFromPin(OutputPin)
1005 Возвращает IOutputController::GetInvalidHandle()
```

<a id="sym-677588"></a>

## Metasound::Editor::FGraphBuilder::FindReroutedConstOutputHandleFromPin::__anoncf56bf390902

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 989 · function

```
Metasound::Editor::FGraphBuilder::FindReroutedConstOutputHandleFromPin::__anoncf56bf390902(UEdGraphPin* Pin)
```

Лямбда AST · строки 989–989

```
989 Захват лямбды — []
989 Вызывает check(Pin)
989 Возвращает Pin->Direction == EGPD_Input
```

<a id="sym-677589"></a>

## Metasound::Editor::FGraphBuilder::FindReroutedInputPins

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 1008 · function

```
void Metasound::Editor::FGraphBuilder::FindReroutedInputPins(UEdGraphPin * InPinToCheck,TArray<UEdGraphPin * > & InOutInputPins)
```

AST · строки 1008–1035

```
1010 Объявляет — using namespace Frontend;
1012 Если (InPinToCheck && InPinToCheck->Direction == EGPD_Input)
1014   Если (UMetasoundEditorGraphExternalNode* ExternalNode = Cast<UMetasoundEditorGraphExternalNode>(InPinToCheck->GetOwningNode()))
1016     Если (ExternalNode->GetBreadcrumb().ClassName == FRerouteNodeTemplate::ClassName)
1018       Перебор — for (UEdGraphPin* Pin : ExternalNode->Pins)
1020         Если (Pin->Direction == EGPD_Output)
1022           Перебор — for (UEdGraphPin* LinkedInput : Pin->LinkedTo)
1024             Вызывает FindReroutedInputPins(LinkedInput, InOutInputPins)
1029       Завершает вызов без значения
1033   Вызывает InOutInputPins.Add(InPinToCheck)
```

<a id="sym-677590"></a>

## Metasound::Editor::FGraphBuilder::GetPinLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 1037 · function

```
bool Metasound::Editor::FGraphBuilder::GetPinLiteral(const UEdGraphPin & InInputPin,FMetasoundFrontendLiteral & OutDefaultLiteral)
```

AST · строки 1037–1209

```
1039 Объявляет — using namespace Frontend;
1041 Объявляет — IMetasoundEditorModule& EditorModule = FModuleManager::GetModuleChecked<IMetasoundEditorModule>(IMetasoundEditorModule::ModuleName);
1043 Объявляет — const FMetaSoundFrontendDocumentBuilder& Builder = GetBuilderFromPinChecked(InInputPin).GetConstBuilder();
1044 Объявляет — FMetasoundFrontendVertexHandle InputHandle = GetPinVertexHandle(Builder, &InInputPin);
1045 Если (!ensure(InputHandle.IsSet()))
1047   Возвращает false
1050 Объявляет — const FMetasoundFrontendVertex* Vertex = GetPinVertex(Builder, &InInputPin);
1051 Если (!ensure(Vertex))
1053   Возвращает false
1056 Объявляет — const FString& InStringValue = InInputPin.DefaultValue;
1057 Объявляет — const FName TypeName = Vertex->TypeName;
1059 Объявляет — FDataTypeRegistryInfo DataTypeInfo;
1060 Вызывает IDataTypeRegistry::Get().GetDataTypeInfo(TypeName, DataTypeInfo)
1061 Выбор ветви — switch (DataTypeInfo.PreferredLiteralType)
1063   Ветка ELiteralType::Boolean
1066     Если (GetMetasoundDataTypeName<FTrigger>() != TypeName)
1068       Вызывает OutDefaultLiteral.Set(FCString::ToBool(*InStringValue))
1071     Выходит из ближайшего цикла или switch — break;
1073   Ветка ELiteralType::Float
1075     Вызывает OutDefaultLiteral.Set(FCString::Atof(*InStringValue))
1077     Выходит из ближайшего цикла или switch — break;
1079   Ветка ELiteralType::Integer
1081     Вызывает OutDefaultLiteral.Set(FCString::Atoi(*InStringValue))
1083     Выходит из ближайшего цикла или switch — break;
1085   Ветка ELiteralType::String
1087     Вызывает OutDefaultLiteral.Set(InStringValue)
1089     Выходит из ближайшего цикла или switch — break;
1091   Ветка ELiteralType::UObjectProxy
1093     Объявляет — bool bObjectFound = false;
1094     Если (!InInputPin.DefaultValue.IsEmpty())
1096       Если (UClass* Class = IDataTypeRegistry::Get().GetUClassForDataType(TypeName))
1098         Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
1101         Объявляет — FString ObjectPath = InInputPin.DefaultValue;
1102         Вызывает ObjectPath.RemoveFromStart(Class->GetName() + TEXT(" "))
1104         Объявляет — FARFilter Filter;
1105         Записывает в Filter.bRecursiveClasses значение false
1106         Вызывает Filter.SoftObjectPaths.Add(FSoftObjectPath(ObjectPath))
1108         Объявляет — TArray<FAssetData> AssetData;
1109         Вызывает AssetRegistryModule.Get().GetAssets(Filter, AssetData)
1110         Если (!AssetData.IsEmpty())
1112           Если (UObject* AssetObject = AssetData.GetData()->GetAsset())
1114             Объявляет — const UClass* AssetClass = AssetObject->GetClass();
1115             Если (ensureAlways(AssetClass))
1117               Если (AssetClass->IsChildOf(Class))
1119                 Вызывает Filter.ClassPaths.Add(Class->GetClassPathName())
1120                 Вызывает OutDefaultLiteral.Set(AssetObject)
1121                 Записывает в bObjectFound значение true
1129     Если (!bObjectFound)
1135       Объявляет — const TArray<FMetasoundFrontendClassInputDefault>* ClassInputDefaults = Builder.FindNodeClassInputDefaults(InputHandle.NodeID, Vertex->Name);
1136       Если (ClassInputDefaults)
1138         Если (const FMetasoundFrontendClassInputDefault* ClassDefault = FindPreferredPage(*ClassInputDefaults, UMetaSoundSettings::GetPageOrder()))
1140           Если (ClassDefault->Literal.GetType() == EMetasoundFrontendLiteralType::None)
1142             Вызывает OutDefaultLiteral.Clear()
1144           Иначе
1146             Записывает в OutDefaultLiteral значение ClassDefault->Literal
1149         Возвращает true
1152       Вызывает OutDefaultLiteral.Set(static_cast<UObject*>(nullptr))
1155     Выходит из ближайшего цикла или switch — break;
1157   Ветка ELiteralType::BooleanArray
1159     Вызывает OutDefaultLiteral.Set(TArray<bool>())
1161     Выходит из ближайшего цикла или switch — break;
1163   Ветка ELiteralType::FloatArray
1165     Вызывает OutDefaultLiteral.Set(TArray<float>())
1167     Выходит из ближайшего цикла или switch — break;
1169   Ветка ELiteralType::IntegerArray
1171     Вызывает OutDefaultLiteral.Set(TArray<int32>())
1173     Выходит из ближайшего цикла или switch — break;
1175   Ветка ELiteralType::NoneArray
1177     Вызывает OutDefaultLiteral.Set(FMetasoundFrontendLiteral::FDefaultArray())
1179     Выходит из ближайшего цикла или switch — break;
1181   Ветка ELiteralType::StringArray
1183     Вызывает OutDefaultLiteral.Set(TArray<FString>())
1185     Выходит из ближайшего цикла или switch — break;
1187   Ветка ELiteralType::UObjectProxyArray
1189     Вызывает OutDefaultLiteral.Set(TArray<UObject*>())
1191     Выходит из ближайшего цикла или switch — break;
1193   Ветка ELiteralType::None
1195     Вызывает OutDefaultLiteral.Set(FMetasoundFrontendLiteral::FDefault())
1197     Выходит из ближайшего цикла или switch — break;
1199   Ветка ELiteralType::Invalid
1200   Ветка default
1202     Операция — static_assert(static_cast<int32>(ELiteralType::COUNT) == 13, "Possible missing ELiteralType case coverage.");
1203     Вызывает ensureMsgf(false, TEXT("Failed to set input node default: Literal type not supported"))
1204     Возвращает false
1208 Возвращает true
```

<a id="sym-677591"></a>

## Metasound::Editor::FGraphBuilder::CreateUniqueClassInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 1211 · function

```
FMetasoundFrontendClassInput Metasound::Editor::FGraphBuilder::CreateUniqueClassInput(UObject & InMetaSound,const FCreateNodeVertexParams & InParams,const TArray<FMetasoundFrontendClassInputDefault> & InDefaultLiterals,const FName * InNameBase)
```

AST · строки 1211–1253

```
1213 Объявляет — using namespace Engine;
1214 Объявляет — using namespace Frontend;
1216 Объявляет — FMetasoundFrontendClassInput ClassInput;
1217 Объявляет — UMetaSoundBuilderBase& Builder = FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(InMetaSound);
1218 Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder.GetConstBuilder();
1219 Объявляет — const FMetasoundFrontendDocument& Document = DocBuilder.GetConstDocumentChecked();
1220 Записывает в ClassInput.Name значение DocBuilder.GenerateUniqueInputName(InNameBase ? InNameBase->ToString() : TEXT("Input"))
1221 Записывает в ClassInput.TypeName значение InParams.DataType
1222 Записывает в ClassInput.VertexID значение FDocumentIDGenerator::Get().CreateVertexID(Document)
1223 Записывает в ClassInput.NodeID значение FDocumentIDGenerator::Get().CreateNodeID(Document)
1226 Записывает в ClassInput.AccessType значение InParams.AccessType == EMetasoundFrontendVertexAccessType::Unset ? EMetasoundFrontendVertexAccessType::Reference : InParams.AccessType
1229 Если (InDefaultLiterals.IsEmpty())
1231   Вызывает ClassInput.InitDefault()
1233 Иначе
1235   Если (const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>())
1237     Объявляет — TSet<FGuid> ValidPageIDs;
1238     Вызывает Settings->IteratePageSettings([&ValidPageIDs](const FMetaSoundPageSettings& PageSetting) { ValidPageIDs.Add(PageSetting.UniqueId); })
1242     Перебор — for (const FMetasoundFrontendClassInputDefault& InputDefault : InDefaultLiterals)
1244       Если (ValidPageIDs.Contains(InputDefault.PageID))
1246         Записывает в ClassInput.AddDefault(InputDefault.PageID) значение InputDefault.Literal
1252 Возвращает ClassInput
```

<a id="sym-677592"></a>

## Metasound::Editor::FGraphBuilder::CreateUniqueClassInput::__anoncf56bf390a02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 1239 · function

```
Metasound::Editor::FGraphBuilder::CreateUniqueClassInput::__anoncf56bf390a02(const FMetaSoundPageSettings& PageSetting)
```

Лямбда AST · строки 1239–1241

```
1238 Захват лямбды — [&ValidPageIDs]
1240 Вызывает ValidPageIDs.Add(PageSetting.UniqueId)
```

<a id="sym-677593"></a>

## Metasound::Editor::FGraphBuilder::CreateUniqueClassOutput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 1255 · function

```
FMetasoundFrontendClassOutput Metasound::Editor::FGraphBuilder::CreateUniqueClassOutput(UObject & InMetaSound,const FCreateNodeVertexParams & InParams,const FName * InNameBase)
```

AST · строки 1255–1270

```
1257 Объявляет — using namespace Metasound::Engine;
1259 Объявляет — FMetasoundFrontendClassOutput ClassOutput;
1260 Объявляет — UMetaSoundBuilderBase& Builder = FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(InMetaSound);
1261 Записывает в ClassOutput.Name значение Builder.GetConstBuilder().GenerateUniqueOutputName(InNameBase ? InNameBase->ToString() : TEXT("Output"))
1262 Записывает в ClassOutput.TypeName значение InParams.DataType
1263 Записывает в ClassOutput.VertexID значение FGuid::NewGuid()
1264 Записывает в ClassOutput.NodeID значение FGuid::NewGuid()
1267 Записывает в ClassOutput.AccessType значение InParams.AccessType == EMetasoundFrontendVertexAccessType::Unset ? EMetasoundFrontendVertexAccessType::Reference : InParams.AccessType
1269 Возвращает ClassOutput
```

<a id="sym-677594"></a>

## Metasound::Editor::FGraphBuilder::GetOutermostMetaSoundChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 1272 · function

```
FMetasoundAssetBase & Metasound::Editor::FGraphBuilder::GetOutermostMetaSoundChecked(UObject & InSubObject)
```

Границы Ctags · строки 1272–1277

```
1274 Объявляет — FMetasoundAssetBase* MetaSoundAsset = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(InSubObject.GetOutermostObject());
1275 Вызывает check(MetaSoundAsset)
1276 Возвращает *MetaSoundAsset
```

<a id="sym-677595"></a>

## Metasound::Editor::FGraphBuilder::GetOutermostConstMetaSoundChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 1279 · function

```
const FMetasoundAssetBase & Metasound::Editor::FGraphBuilder::GetOutermostConstMetaSoundChecked(const UObject & InSubObject)
```

Границы Ctags · строки 1279–1284

```
1281 Объявляет — const FMetasoundAssetBase* MetaSoundAsset = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(InSubObject.GetOutermostObject());
1282 Вызывает check(MetaSoundAsset)
1283 Возвращает *MetaSoundAsset
```

<a id="sym-677596"></a>

## Metasound::Editor::FGraphBuilder::ConnectNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 1286 · function

```
bool Metasound::Editor::FGraphBuilder::ConnectNodes(UEdGraphPin & InInputPin,UEdGraphPin & InOutputPin,bool bInConnectEdPins)
```

AST · строки 1286–1328

```
1288 Объявляет — using namespace Frontend;
1292 Если (bInConnectEdPins)
1294   Объявляет — const UEdGraphSchema* Schema = InInputPin.GetSchema();
1295   Если (ensure(Schema))
1297     Если (!Schema->TryCreateConnection(&InInputPin, &InOutputPin))
1299       Возвращает false
1302   Иначе
1304     Возвращает false
1308 Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = GetBuilderFromPinChecked(InInputPin).GetBuilder();
1309 Объявляет — const FMetasoundFrontendVertexHandle InputVertexHandle = GetPinVertexHandle(Builder, &InInputPin);
1310 Объявляет — const FMetasoundFrontendVertexHandle OutputVertexHandle = GetPinVertexHandle(Builder, &InOutputPin);
1311 Если (!InputVertexHandle.IsSet() || !OutputVertexHandle.IsSet())
1313   Вызывает InInputPin.BreakLinkTo(&InOutputPin)
1314   Возвращает false
1317 Вызывает Builder.RemoveEdgeToNodeInput(InputVertexHandle.NodeID, InputVertexHandle.VertexID)
1319 Объявляет — FMetasoundFrontendEdge NewEdge { OutputVertexHandle.NodeID, OutputVertexHandle.VertexID, InputVertexHandle.NodeID, InputVertexHandle.VertexID, };
1326 Вызывает Builder.AddEdge(MoveTemp(NewEdge))
1327 Возвращает true
```

<a id="sym-677597"></a>

## Metasound::Editor::FGraphBuilder::DisconnectPinVertex

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 1330 · function

```
void Metasound::Editor::FGraphBuilder::DisconnectPinVertex(UEdGraphPin & InPin)
```

AST · строки 1330–1345

```
1332 Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = GetBuilderFromPinChecked(InPin).GetBuilder();
1333 Объявляет — const FMetasoundFrontendVertexHandle VertexHandle = GetPinVertexHandle(Builder, &InPin);
1334 Если (VertexHandle.IsSet())
1336   Если (InPin.Direction == EGPD_Input)
1338     Вызывает Builder.RemoveEdgeToNodeInput(VertexHandle.NodeID, VertexHandle.VertexID)
1340   Иначе
1342     Вызывает Builder.RemoveEdgesFromNodeOutput(VertexHandle.NodeID, VertexHandle.VertexID)
```

<a id="sym-677598"></a>

## Metasound::Editor::FGraphBuilder::DeleteNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 1347 · function

```
bool Metasound::Editor::FGraphBuilder::DeleteNode(UEdGraphNode & InNode,bool bRemoveUnusedDependencies)
```

AST · строки 1347–1376

```
1349 Объявляет — using namespace Engine;
1350 Объявляет — using namespace Frontend;
1352 Объявляет — UMetasoundEditorGraph* Graph = CastChecked<UMetasoundEditorGraph>(InNode.GetGraph());
1353 Объявляет — UObject& MetaSound = Graph->GetMetasoundChecked();
1354 Объявляет — UMetaSoundBuilderBase& Builder = FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(MetaSound);
1356 Если (UMetasoundEditorGraphCommentNode* Node = Cast<UMetasoundEditorGraphCommentNode>(&InNode))
1358   Объявляет — const bool bFrontendCommentRemoved = Builder.RemoveGraphComment(Node->CommentID);
1359   Если (ensure(bFrontendCommentRemoved))
1361     Возвращает ensure(Graph->RemoveNode(&InNode))
1365 Объявляет — UMetasoundEditorGraphNode* Node = Cast<UMetasoundEditorGraphNode>(&InNode);
1366 Если (ensure(Node))
1370   Объявляет — EMetaSoundBuilderResult Result = EMetaSoundBuilderResult::Failed;
1371   Вызывает Builder.RemoveNode({ Node->GetNodeID() }, Result, bRemoveUnusedDependencies)
1375 Возвращает ensure(Graph->RemoveNode(&InNode))
```

<a id="sym-677599"></a>

## Metasound::Editor::FGraphBuilder::BindEditorGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 1378 · function

```
bool Metasound::Editor::FGraphBuilder::BindEditorGraph(const FMetaSoundFrontendDocumentBuilder & InBuilder,UMetasoundEditorGraph ** OutGraph)
```

AST · строки 1378–1398

```
1380 Объявляет — using namespace Frontend;
1382 Объявляет — bool bNewGraphBound = false;
1383 Объявляет — FMetasoundAssetBase& MetaSound = InBuilder.GetMetasoundAsset();
1384 Объявляет — UMetasoundEditorGraph* Graph = Cast<UMetasoundEditorGraph>(MetaSound.GetGraph());
1385 Если (!Graph)
1387   Записывает в Graph значение NewObject<UMetasoundEditorGraph>(MetaSound.GetOwningAsset(), FName(), RF_Transactional | RF_Transient)
1388   Записывает в Graph->Schema значение UMetasoundEditorGraphSchema::StaticClass()
1389   Вызывает MetaSound.SetGraph(Graph)
1390   Записывает в bNewGraphBound значение true
1393 Если (OutGraph)
1395   Записывает в *OutGraph значение Graph
1397 Возвращает bNewGraphBound
```

<a id="sym-677600"></a>

## Metasound::Editor::FGraphBuilder::RefreshPinMetadata

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 1400 · function

```
void Metasound::Editor::FGraphBuilder::RefreshPinMetadata(UEdGraphPin & InPin,bool bAdvancedView)
```

AST · строки 1400–1419

```
1402 Объявляет — UMetasoundEditorGraphNode* MetasoundGraphNode = Cast<UMetasoundEditorGraphNode>(InPin.GetOwningNode());
1403 Вызывает check(MetasoundGraphNode)
1406 Записывает в InPin.PinToolTip значение { }
1407 Записывает в InPin.bAdvancedView значение bAdvancedView
1409 Объявляет — const FMetasoundFrontendNode& FrontendNode = MetasoundGraphNode->GetFrontendNodeChecked();
1410 Если (InPin.bAdvancedView || FrontendNode.Style.bUnconnectedPinsHidden)
1412   Объявляет — UEdGraphNode* OwningNode = InPin.GetOwningNode();
1413   Вызывает check(OwningNode)
1414   Если (OwningNode->AdvancedPinDisplay == ENodeAdvancedPins::NoPins)
1416     Записывает в OwningNode->AdvancedPinDisplay значение ENodeAdvancedPins::Hidden
```

<a id="sym-677601"></a>

## Metasound::Editor::FGraphBuilder::RegisterGraphWithFrontend

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 1421 · function

```
void Metasound::Editor::FGraphBuilder::RegisterGraphWithFrontend(UObject & InMetaSound,Frontend::FMetaSoundAssetRegistrationOptions RegOptions)
```

AST · строки 1421–1493

```
1423 Объявляет — using namespace Frontend;
1425 Объявляет — FMetasoundAssetBase* MetaSoundAsset = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(&InMetaSound);
1426 Вызывает check(MetaSoundAsset)
1428 Объявляет — TArray<FMetasoundAssetBase*> EditedReferencingMetaSounds;
1429 Если (GEditor)
1431   Если (UAssetEditorSubsystem* AssetSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
1433     Объявляет — TArray<UObject*> EditedAssets = AssetSubsystem->GetAllEditedAssets();
1434     Перебор — for (UObject* Asset : EditedAssets)
1436       Если (Asset != &InMetaSound)
1438         Если (FMetasoundAssetBase* EditedMetaSound = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(Asset))
1440           Вызывает EditedMetaSound->RebuildReferencedAssetClasses()
1441           Если (EditedMetaSound->IsReferencedAsset(*MetaSoundAsset))
1443             Вызывает EditedReferencingMetaSounds.Add(EditedMetaSound)
1451 Объявляет — auto CheckShouldIgnore = [&](const FMetasoundAssetBase& InAsset) { if (FEditor::IsLiveAuditionEnabled()) { if (RegOptions.bIgnoreIfLiveAuditioning) { const UObject* AssetToTest = InAsset.GetOwningAsset(); check(AssetToTest); const bool bIsPreviewing = FGraphBuilder::IsPreviewingMetaSound(*AssetToTest); if (bIsPreviewing) { return true; } return false; } } return false; };
1476 Если (EditedReferencingMetaSounds.IsEmpty())
1478   Если (!CheckShouldIgnore(*MetaSoundAsset))
1480     Вызывает MetaSoundAsset->UpdateAndRegisterForExecution(RegOptions)
1483 Иначе
1485   Перебор — for (FMetasoundAssetBase* RefMetaSound : EditedReferencingMetaSounds)
1487     Если (!CheckShouldIgnore(*RefMetaSound))
1489       Вызывает RefMetaSound->UpdateAndRegisterForExecution(RegOptions)
```

<a id="sym-677602"></a>

## Metasound::Editor::FGraphBuilder::RegisterGraphWithFrontend::__anoncf56bf390b02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 1452 · function

```
Metasound::Editor::FGraphBuilder::RegisterGraphWithFrontend::__anoncf56bf390b02(const FMetasoundAssetBase& InAsset)
```

Лямбда AST · строки 1452–1470

```
1451 Захват лямбды — [&]
1453 Если (FEditor::IsLiveAuditionEnabled())
1455   Если (RegOptions.bIgnoreIfLiveAuditioning)
1457     Объявляет — const UObject* AssetToTest = InAsset.GetOwningAsset();
1458     Вызывает check(AssetToTest)
1459     Объявляет — const bool bIsPreviewing = FGraphBuilder::IsPreviewingMetaSound(*AssetToTest);
1460     Если (bIsPreviewing)
1462       Возвращает true
1465     Возвращает false
1469 Возвращает false
```

<a id="sym-677603"></a>

## Metasound::Editor::FGraphBuilder::IsMatchingInputAndPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 1495 · function

```
bool Metasound::Editor::FGraphBuilder::IsMatchingInputAndPin(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FMetasoundFrontendVertex & InVertex,const UEdGraphPin & InEditorPin)
```

AST · строки 1495–1504

```
1497 Если (InEditorPin.Direction == EGPD_Input)
1499   Объявляет — const FMetasoundFrontendVertex* PinVertex = GetPinVertex(InBuilder, &InEditorPin);
1500   Возвращает PinVertex && PinVertex->VertexID == InVertex.VertexID && InVertex.Name == InEditorPin.PinName
1503 Возвращает false
```

<a id="sym-677604"></a>

## Metasound::Editor::FGraphBuilder::IsMatchingOutputAndPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 1506 · function

```
bool Metasound::Editor::FGraphBuilder::IsMatchingOutputAndPin(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FMetasoundFrontendVertex & InVertex,const UEdGraphPin & InEditorPin)
```

AST · строки 1506–1515

```
1508 Если (InEditorPin.Direction == EGPD_Output)
1510   Объявляет — const FMetasoundFrontendVertex* PinVertex = GetPinVertex(InBuilder, &InEditorPin);
1511   Возвращает PinVertex && PinVertex->VertexID == InVertex.VertexID && InVertex.Name == InEditorPin.PinName
1514 Возвращает false
```

<a id="sym-677605"></a>

## Metasound::Editor::FGraphBuilder::DepthFirstTraversal

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 1517 · function

```
void Metasound::Editor::FGraphBuilder::DepthFirstTraversal(UEdGraphNode * InInitialNode,FDepthFirstVisitFunction InVisitFunction)
```

AST · строки 1517–1537

```
1520 Объявляет — TArray<UEdGraphNode*> Stack({InInitialNode});
1521 Объявляет — TSet<UEdGraphNode*> Visited;
1523 Цикл с условием — while (Stack.Num() > 0)
1525   Объявляет — UEdGraphNode* CurrentNode = Stack.Pop();
1526   Если (Visited.Contains(CurrentNode))
1529     Переходит к следующей итерации — continue;
1532   Объявляет — TArray<UEdGraphNode*> Children = InVisitFunction(CurrentNode).Array();
1533   Вызывает Stack.Append(Children)
1535   Вызывает Visited.Add(CurrentNode)
```

<a id="sym-677606"></a>

## Metasound::Editor::FGraphBuilder::AddPinToNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 1539 · function

```
UEdGraphPin * Metasound::Editor::FGraphBuilder::AddPinToNode(const IMetasoundEditorModule & EditorModule,const FMetaSoundFrontendDocumentBuilder & InBuilder,UMetasoundEditorGraphNode & InEditorNode,const FMetasoundFrontendClass & InClass,const FMetasoundFrontendNode & InNode,const FMetasoundFrontendVertex & InVertex,EEdGraphPinDirection Direction)
```

AST · строки 1539–1576

```
1548 Объявляет — using namespace Frontend;
1550 Объявляет — FEdGraphPinType PinType;
1551 Если (const FEdGraphPinType* RegisteredPinType = FMetaSoundGraphPanelPinFactory::GetChecked()->FindPinType(InVertex.TypeName))
1553   Записывает в PinType значение *RegisteredPinType
1556 Объявляет — UEdGraphPin* NewPin = InEditorNode.CreatePin(Direction, PinType, InVertex.Name);
1557 Если (ensure(NewPin))
1559   Объявляет — auto IsVertexMetadata = [&InVertex](const FMetasoundFrontendClassVertex& ClassVertex) { return ClassVertex.Name == InVertex.Name; };
1560   Объявляет — const FMetasoundFrontendClassVertex* ClassVertex = nullptr;
1561   Если (Direction == EGPD_Input)
1563     Записывает в ClassVertex значение InClass.GetInterfaceForNode(InNode).Inputs.FindByPredicate(IsVertexMetadata)
1564     Вызывает SynchronizePinLiteral(InBuilder, *NewPin)
1566   Иначе
1568     Записывает в ClassVertex значение InClass.GetInterfaceForNode(InNode).Outputs.FindByPredicate(IsVertexMetadata)
1571   Вызывает RefreshPinMetadata(*NewPin, ClassVertex ? ClassVertex->Metadata.bIsAdvancedDisplay : false)
1575 Возвращает NewPin
```

<a id="sym-677607"></a>

## Metasound::Editor::FGraphBuilder::AddPinToNode::__anoncf56bf390c02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 1559 · function

```
Metasound::Editor::FGraphBuilder::AddPinToNode::__anoncf56bf390c02(const FMetasoundFrontendClassVertex& ClassVertex)
```

Лямбда AST · строки 1559–1559

```
1559 Захват лямбды — [&InVertex]
1559 Возвращает ClassVertex.Name == InVertex.Name
```

<a id="sym-677608"></a>

## Metasound::Editor::FGraphBuilder::RecurseGetDocumentModified

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 1578 · function

```
bool Metasound::Editor::FGraphBuilder::RecurseGetDocumentModified(FMetasoundAssetBase & InAssetBase)
```

AST · строки 1578–1600

```
1580 Объявляет — using namespace Metasound::Frontend;
1582 Если (InAssetBase.GetConstModifyContext().GetDocumentModified())
1584   Возвращает true
1587 Объявляет — TArray<FMetasoundAssetBase*> References;
1588 Вызывает ensureAlways(IMetaSoundAssetManager::GetChecked().TryLoadReferencedAssets(InAssetBase, References))
1589 Перебор — for (FMetasoundAssetBase* Reference : References)
1591   Вызывает check(Reference)
1592   Объявляет — const bool bReferenceDocumentModified = RecurseGetDocumentModified(*Reference);
1593   Если (bReferenceDocumentModified)
1595     Возвращает true
1599 Возвращает false
```

<a id="sym-677609"></a>

## Metasound::Editor::FGraphBuilder::SynchronizePinType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 1602 · function

```
bool Metasound::Editor::FGraphBuilder::SynchronizePinType(const IMetasoundEditorModule & InEditorModule,UEdGraphPin & InPin,const FName InDataType)
```

AST · строки 1602–1617

```
1604 Объявляет — FEdGraphPinType PinType;
1605 Если (const FEdGraphPinType* RegisteredPinType = FMetaSoundGraphPanelPinFactory::GetChecked()->FindPinType(InDataType))
1607   Записывает в PinType значение *RegisteredPinType
1610 Если (InPin.PinType != PinType)
1612   Записывает в InPin.PinType значение PinType
1613   Возвращает true
1616 Возвращает false
```

<a id="sym-677610"></a>

## Metasound::Editor::FGraphBuilder::SynchronizeComments

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 1619 · function

```
bool Metasound::Editor::FGraphBuilder::SynchronizeComments(const FMetaSoundFrontendDocumentBuilder & InBuilder,UMetasoundEditorGraph & OutGraph)
```

AST · строки 1619–1682

```
1621 Объявляет — bool bModified = false;
1623 Объявляет — TMap<FGuid, UMetasoundEditorGraphCommentNode*> CommentIDToEdNode;
1624 Вызывает Algo::TransformIf(OutGraph.Nodes, CommentIDToEdNode, [](const UEdGraphNode* Node) { return Node->IsA<UMetasoundEditorGraphCommentNode>(); }, [](UEdGraphNode* Node) { UMetasoundEditorGraphCommentNode* CommentNode = CastChecked<UMetasoundEditorGraphCommentNode>(Node); return TPair<FGuid, UMetasoundEditorGraphCommentNode*>(CommentNode->GetCommentID(), CommentNode); })
1635 Объявляет — const FMetasoundFrontendDocument& Document = InBuilder.GetConstDocumentChecked();
1636 Объявляет — const TMap<FGuid, FMetaSoundFrontendGraphComment>& Comments = InBuilder.FindConstBuildGraphChecked().Style.Comments;
1637 Перебор — for (const TPair<FGuid, FMetaSoundFrontendGraphComment>& Pair : Comments)
1639   Объявляет — UMetasoundEditorGraphCommentNode* CommentNode = nullptr;
1640   Если (!CommentIDToEdNode.RemoveAndCopyValue(Pair.Key, CommentNode))
1642     Записывает в bModified значение true
1643     Объявляет — constexpr bool bSelectNode = false;
1646     Объявляет — UClass* CommentClass = UMetasoundEditorGraphCommentNode::StaticClass();
1647     Вызывает check(CommentClass)
1648     Объявляет — UMetasoundEditorGraphCommentNode* CommentCDO = CommentClass->GetDefaultObject<UMetasoundEditorGraphCommentNode>();
1649     Вызывает check(CommentCDO)
1651     Объявляет — const UGraphEditorSettings* GraphEditorSettings = GetDefault<UGraphEditorSettings>();
1652     Вызывает check(GraphEditorSettings)
1654     Объявляет — UMetasoundEditorGraphCommentNode* NewNode = CastChecked<UMetasoundEditorGraphCommentNode>(DuplicateObject<UEdGraphNode>(CommentCDO, &OutGraph));
1655     Вызывает NewNode->SetFlags(RF_Transactional)
1656     Вызывает OutGraph.AddNode(NewNode, false, false)
1658     Вызывает NewNode->CreateNewGuid()
1659     Записывает в NewNode->bCommentBubbleVisible_InDetailsPanel значение GraphEditorSettings->bShowCommentBubbleWhenZoomedOut
1662     Записывает в NewNode->CommentID значение Pair.Key
1663     Вызывает UMetasoundEditorGraphCommentNode::ConvertFromFrontendComment(Pair.Value, *NewNode)
1665   Иначе
1667     Объявляет — const FMetaSoundFrontendGraphComment* Comment = InBuilder.FindGraphComment(Pair.Key);
1668     Вызывает UMetasoundEditorGraphCommentNode::ConvertFromFrontendComment(*Comment, *CommentNode)
1673 Обновляет bModified операцией |= с !CommentIDToEdNode.IsEmpty()
1674 Перебор — for (const TPair<FGuid, UMetasoundEditorGraphCommentNode*>& Comment : CommentIDToEdNode)
1676   Объявляет — constexpr bool bMarkDirty = false;
1677   Объявляет — constexpr bool bBreakAllLinks = true;
1678   Вызывает OutGraph.RemoveNode(Comment.Value, bBreakAllLinks, bMarkDirty)
1681 Возвращает bModified
```

<a id="sym-677611"></a>

## Metasound::Editor::FGraphBuilder::SynchronizeComments::__anoncf56bf390d02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 1626 · function

```
Metasound::Editor::FGraphBuilder::SynchronizeComments::__anoncf56bf390d02(const UEdGraphNode* Node)
```

Лямбда AST · строки 1626–1628

```
1625 Захват лямбды — []
1627 Возвращает Node->IsA<UMetasoundEditorGraphCommentNode>()
```

<a id="sym-677612"></a>

## Metasound::Editor::FGraphBuilder::SynchronizeComments::__anoncf56bf390e02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 1630 · function

```
Metasound::Editor::FGraphBuilder::SynchronizeComments::__anoncf56bf390e02(UEdGraphNode* Node)
```

Лямбда AST · строки 1630–1633

```
1629 Захват лямбды — []
1631 Объявляет — UMetasoundEditorGraphCommentNode* CommentNode = CastChecked<UMetasoundEditorGraphCommentNode>(Node);
1632 Возвращает TPair<FGuid, UMetasoundEditorGraphCommentNode*>(CommentNode->GetCommentID(), CommentNode)
```

<a id="sym-677613"></a>

## Metasound::Editor::FGraphBuilder::SynchronizeConnections

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 1684 · function

```
bool Metasound::Editor::FGraphBuilder::SynchronizeConnections(const FMetaSoundFrontendDocumentBuilder & InBuilder,UMetasoundEditorGraph & OutGraph)
```

AST · строки 1684–1834

```
1686 Объявляет — using namespace Frontend;
1688 Объявляет — bool bIsGraphDirty = false;
1690 Объявляет — TArray<UMetasoundEditorGraphNode*> EditorNodes;
1692 Вызывает OutGraph.GetNodesOfClass(EditorNodes)
1695 Объявляет — TMap<FGuid, UMetasoundEditorGraphNode*> EditorNodesByFrontendID;
1696 Перебор — for (UMetasoundEditorGraphNode* EditorNode : EditorNodes)
1698   Объявляет — const FGuid& NodeID = EditorNode->GetNodeID();
1699   Если (EditorNodesByFrontendID.Contains(NodeID))
1701     Вызывает UE_LOGF(LogMetasoundEditor, Error, "Multiple editor nodes associated with FrontendDocument node with ID '%ls'", *NodeID.ToString())
1703   Иначе
1705     Вызывает EditorNodesByFrontendID.Add(NodeID, EditorNode)
1710 Перебор — for (UMetasoundEditorGraphNode* EditorNode : EditorNodes)
1712   Объявляет — bool bIsNodeDirty = false;
1714   Объявляет — TArray<UEdGraphPin*> Pins = EditorNode->GetAllPins();
1715   Объявляет — TArray<const FMetasoundFrontendVertex*> NodeInputs = InBuilder.FindUserModifiableNodeInputs(EditorNode->GetNodeID());
1716   Перебор — for (const FMetasoundFrontendVertex* NodeInput : NodeInputs)
1718     Объявляет — auto IsMatchingInputPin = [&](const UEdGraphPin* Pin) { return IsMatchingInputAndPin(InBuilder, *NodeInput, *Pin); };
1720     Объявляет — UEdGraphPin* MatchingPin = nullptr;
1721     Объявляет — const int32 PinIndex = Pins.IndexOfByPredicate(IsMatchingInputPin);
1722     Если (!ensure(PinIndex != INDEX_NONE))
1724       Переходит к следующей итерации — continue;
1727     Записывает в MatchingPin значение Pins[PinIndex]
1728     Вызывает Pins.RemoveAtSwap(PinIndex, EAllowShrinking::No)
1730     Объявляет — const FMetasoundFrontendNode* ConnectedOutputNode = nullptr;
1731     Если (const FMetasoundFrontendVertex* Output = InBuilder.FindNodeOutputConnectedToNodeInput(EditorNode->GetNodeID(), NodeInput->VertexID, &ConnectedOutputNode))
1733       Объявляет — bool bAddLink = false;
1735       Если (MatchingPin->LinkedTo.IsEmpty())
1738         Записывает в bAddLink значение true
1740       Иначе
1740         Если (!IsMatchingOutputAndPin(InBuilder, *Output, *MatchingPin->LinkedTo[0]))
1743           Объявляет — constexpr bool bNotifyNodes = false;
1744           Объявляет — constexpr bool bMarkDirty = false;
1745           Вызывает MatchingPin->BreakAllPinLinks(bNotifyNodes, bMarkDirty)
1746           Записывает в bAddLink значение true
1749       Если (bAddLink)
1751         Объявляет — const FText& OwningNodeName = EditorNode->GetDisplayName();
1752         Объявляет — UMetasoundEditorGraphNode* OutputEditorNode = EditorNodesByFrontendID.FindRef(ConnectedOutputNode->GetID());
1753         Если (OutputEditorNode)
1755           Объявляет — UEdGraphPin* OutputPin = OutputEditorNode->FindPinChecked(Output->Name, EEdGraphPinDirection::EGPD_Output);
1757           Вызывает UE_LOGF(LogMetasoundEditor, Verbose, "Synchronizing Node '%ls' Connection: Linking Pin '%ls' to '%ls'", *OwningNodeName.ToString(), *MatchingPin->GetName(), *OutputPin->GetName())
1759           Объявляет — constexpr bool bAlwaysMarkDirty = false;
1760           Вызывает MatchingPin->MakeLinkTo(OutputPin, bAlwaysMarkDirty)
1761           Записывает в bIsNodeDirty значение true
1763         Иначе
1765           Вызывает UE_LOGF(LogMetasoundEditor, Warning, "Failed to synchronize Frontend Node '%ls' Connection: Pin '%ls'", *OwningNodeName.ToString(), *MatchingPin->GetName())
1769     Иначе
1772       Если (!MatchingPin->LinkedTo.IsEmpty())
1774         Объявляет — constexpr bool bNotifyNodes = false;
1775         Объявляет — constexpr bool bMarkDirty = false;
1776         Вызывает MatchingPin->BreakAllPinLinks(bNotifyNodes, bMarkDirty)
1777         Записывает в bIsNodeDirty значение true
1781     Вызывает SynchronizePinLiteral(InBuilder, *MatchingPin)
1787   Объявляет — TArray<const FMetasoundFrontendVertex*> NodeOutputs = InBuilder.FindUserModifiableNodeOutputs(EditorNode->GetNodeID());
1788   Перебор — for (const FMetasoundFrontendVertex* NodeOutput : NodeOutputs)
1791     Объявляет — auto IsMatchingOutputPin = [&](const UEdGraphPin* Pin) { return IsMatchingOutputAndPin(InBuilder, *NodeOutput, *Pin); };
1793     Объявляет — UEdGraphPin* MatchingPin = nullptr;
1794     Если (UEdGraphPin** DoublePointer = Pins.FindByPredicate(IsMatchingOutputPin))
1796       Записывает в MatchingPin значение *DoublePointer
1799     Если (!ensure(MatchingPin))
1801       Переходит к следующей итерации — continue;
1805     Объявляет — TArray<UEdGraphPin*> PinsToBreak = MatchingPin->LinkedTo;
1806     Объявляет — TArray<const FMetasoundFrontendNode*> ConnectedInputNodes;
1807     Объявляет — TArray<const FMetasoundFrontendVertex*> ConnectedInputs = InBuilder.FindNodeInputsConnectedToNodeOutput(EditorNode->GetNodeID(), NodeOutput->VertexID, &ConnectedInputNodes);
1808     Перебор — for (const FMetasoundFrontendVertex* ConnectedInput : ConnectedInputs)
1810       Объявляет — UEdGraphPin** InputPin = PinsToBreak.FindByPredicate([&](const UEdGraphPin* Pin) { return IsMatchingInputAndPin(InBuilder, *ConnectedInput, *Pin); });
1811       Если (InputPin)
1813         Объявляет — UEdGraphPin* FoundPin = *InputPin;
1814         Если (FoundPin)
1816           Вызывает PinsToBreak.Remove(FoundPin)
1822     Перебор — for (UEdGraphPin* PinToBreak : PinsToBreak)
1824       Объявляет — constexpr bool bMarkDirty = false;
1825       Вызывает MatchingPin->BreakLinkTo(PinToBreak, bMarkDirty)
1826       Записывает в bIsNodeDirty значение true
1830   Обновляет bIsGraphDirty операцией |= с bIsNodeDirty
1833 Возвращает bIsGraphDirty
```

<a id="sym-677614"></a>

## Metasound::Editor::FGraphBuilder::SynchronizeConnections::__anoncf56bf390f02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 1718 · function

```
Metasound::Editor::FGraphBuilder::SynchronizeConnections::__anoncf56bf390f02(const UEdGraphPin* Pin)
```

Лямбда AST · строки 1718–1718

```
1718 Захват лямбды — [&]
1718 Возвращает IsMatchingInputAndPin(InBuilder, *NodeInput, *Pin)
```

<a id="sym-677615"></a>

## Metasound::Editor::FGraphBuilder::SynchronizeConnections::__anoncf56bf391002

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 1791 · function

```
Metasound::Editor::FGraphBuilder::SynchronizeConnections::__anoncf56bf391002(const UEdGraphPin* Pin)
```

Лямбда AST · строки 1791–1791

```
1791 Захват лямбды — [&]
1791 Возвращает IsMatchingOutputAndPin(InBuilder, *NodeOutput, *Pin)
```

<a id="sym-677616"></a>

## Metasound::Editor::FGraphBuilder::SynchronizeConnections::__anoncf56bf391102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 1810 · function

```
Metasound::Editor::FGraphBuilder::SynchronizeConnections::__anoncf56bf391102(const UEdGraphPin* Pin)
```

Лямбда AST · строки 1810–1810

```
1810 Захват лямбды — [&]
1810 Возвращает IsMatchingInputAndPin(InBuilder, *ConnectedInput, *Pin)
```

<a id="sym-677617"></a>

## Metasound::Editor::FGraphBuilder::SynchronizeGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 1836 · function

```
bool Metasound::Editor::FGraphBuilder::SynchronizeGraph(FMetaSoundFrontendDocumentBuilder & InBuilder,UMetasoundEditorGraph & OutGraph,bool bSkipIfModifyContextUnchanged)
```

AST · строки 1836–1898

```
1838 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::Editor::FGraphBuilder::SynchronizeGraph)
1840 Объявляет — using namespace Frontend;
1842 Объявляет — UObject& MetaSound = InBuilder.CastDocumentObjectChecked<UObject>();
1843 Объявляет — FMetasoundAssetBase* MetaSoundAsset = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(&MetaSound);
1844 Вызывает check(MetaSoundAsset)
1846 Если (!bSkipIfModifyContextUnchanged || RecurseGetDocumentModified(*MetaSoundAsset))
1848   Объявляет — TSet<FMetasoundAssetBase*> EditedReferencingMetaSounds;
1849   Если (GEditor)
1851     Если (UAssetEditorSubsystem* AssetSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
1853       Объявляет — TArray<UObject*> EditedAssets = AssetSubsystem->GetAllEditedAssets();
1854       Перебор — for (UObject* Asset : EditedAssets)
1856         Если (Asset != &MetaSound)
1858           Если (FMetasoundAssetBase* EditedMetaSound = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(Asset))
1860             Если (EditedMetaSound->IsReferencedAsset(*MetaSoundAsset))
1865               Если (const UEdGraph* EdGraph = EditedMetaSound->GetGraph())
1867                 Вызывает EditedReferencingMetaSounds.Add(EditedMetaSound)
1876   Если (EditedReferencingMetaSounds.IsEmpty())
1878     Вызывает InBuilder.CacheRegistryMetadata()
1879     Вызывает GraphBuilderPrivate::SynchronizeGraphRecursively(InBuilder, OutGraph, bSkipIfModifyContextUnchanged)
1880     Вызывает GraphBuilderPrivate::RecurseClearDocumentModified(*MetaSoundAsset)
1882   Иначе
1884     Перебор — for (FMetasoundAssetBase* EditedMetaSound : EditedReferencingMetaSounds)
1886       Вызывает check(EditedMetaSound)
1887       Объявляет — UObject* OwningMetaSound = EditedMetaSound->GetOwningAsset();
1888       Вызывает check(OwningMetaSound)
1889       Объявляет — FMetaSoundFrontendDocumentBuilder& EditedBuilder = IDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(OwningMetaSound);
1890       Вызывает SynchronizeGraph(EditedBuilder, *CastChecked<UMetasoundEditorGraph>(&EditedMetaSound->GetGraphChecked()), bSkipIfModifyContextUnchanged)
1894   Возвращает true
1897 Возвращает false
```

<a id="sym-677618"></a>

## Metasound::Editor::FGraphBuilder::SynchronizeOutputNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 1900 · function

```
bool Metasound::Editor::FGraphBuilder::SynchronizeOutputNodes(const FMetaSoundFrontendDocumentBuilder & InBuilder,UMetasoundEditorGraph & OutGraph)
```

AST · строки 1900–1940

```
1902 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::Editor::FGraphBuilder::SynchronizeOutputNodes)
1904 Объявляет — using namespace Frontend;
1906 Объявляет — bool bEditorGraphModified = false;
1908 Объявляет — const UObject& MetaSoundObject = InBuilder.CastDocumentObjectChecked<const UObject>();
1909 Объявляет — const FMetasoundAssetBase* MetaSoundAsset = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(&MetaSoundObject);
1910 Вызывает check(MetaSoundAsset)
1911 Объявляет — FConstGraphHandle GraphHandle = MetaSoundAsset->GetRootGraphHandle();
1913 Объявляет — TArray<UMetasoundEditorGraphOutputNode*> OutputNodes;
1914 Вызывает OutGraph.GetNodesOfClassEx<UMetasoundEditorGraphOutputNode>(OutputNodes)
1915 Перебор — for (UMetasoundEditorGraphOutputNode* Node : OutputNodes)
1917   Объявляет — FConstNodeHandle NodeHandle = Node->GetConstNodeHandle();
1918   Если (!NodeHandle->IsValid())
1920     Перебор — for (UEdGraphPin* Pin : Node->Pins)
1922       Вызывает check(Pin)
1923       Объявляет — FConstClassOutputAccessPtr ClassOutputPtr = GraphHandle->FindClassOutputWithName(Pin->PinName);
1924       Если (const FMetasoundFrontendClassOutput* Output = ClassOutputPtr.Get())
1926         Объявляет — const FGuid& InitialID = Node->GetNodeID();
1927         Если (NodeHandle->GetID() != Output->NodeID)
1929           Вызывает Node->SetNodeID(Output->NodeID)
1930           Вызывает UE_LOGF(LogMetasoundEditor, Verbose, "Editor Output Node '%ls' interface versioned", *Node->GetDisplayName().ToString())
1932           Записывает в bEditorGraphModified значение true
1939 Возвращает bEditorGraphModified
```

<a id="sym-677619"></a>

## Metasound::Editor::FGraphBuilder::SynchronizeNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 1942 · function

```
void Metasound::Editor::FGraphBuilder::SynchronizeNodes(const FMetaSoundFrontendDocumentBuilder & InBuilder,UMetasoundEditorGraph & OutGraph)
```

AST · строки 1942–2165

```
1944 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::Editor::FGraphBuilder::SynchronizeNodes)
1946 Объявляет — using namespace Frontend;
1947 Операция — using FNodeClassPair = TPair<const FMetasoundFrontendNode*, const FMetasoundFrontendClass*>;
1951 Объявляет — UObject& MetaSoundObject = InBuilder.CastDocumentObjectChecked<UObject>();
1952 Объявляет — const FMetasoundAssetBase* MetaSoundAsset = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(&MetaSoundObject);
1953 Вызывает check(MetaSoundAsset)
1954 Объявляет — TArray<FNodeClassPair> FrontendNodeAndClass;
1955 Объявляет — TArray<UMetasoundEditorGraphNode*> EditorNodes;
1958 Вызывает InBuilder.IterateNodes([&FrontendNodeAndClass](const FMetasoundFrontendClass& Class, const FMetasoundFrontendNode& Node) { // Input nodes use template input nodes to visually distinguish location, so ignore them. if (Class.Metadata.GetType() != EMetasoundFrontendClassType::Input) { FrontendNodeAndClass.Add(FNodeClassPair(&Node, &Class)); } })
1966 Вызывает OutGraph.GetNodesOfClass(EditorNodes)
1970 Операция — struct FAssociatedNodes { TArray<UMetasoundEditorGraphNode*> EditorNodes; const FMetasoundFrontendNode* Node = nullptr; const FMetasoundFrontendClass* Class = nullptr; }
1976 Объявляет — TMap<FGuid, FAssociatedNodes> AssociatedNodes;
1980 Цикл — for (int32 i = FrontendNodeAndClass.Num() - 1; i >= 0; i--)
1982   Объявляет — bool bFoundEditorNode = false;
1983   Объявляет — const FMetasoundFrontendNode& Node = *FrontendNodeAndClass[i].Key;
1984   Объявляет — const FMetasoundFrontendClass& Class = *FrontendNodeAndClass[i].Value;
1985   Цикл — for (int32 j = EditorNodes.Num() - 1; j >= 0; --j)
1987     Объявляет — UMetasoundEditorGraphNode* EditorNode = EditorNodes[j];
1988     Вызывает EditorNode->CacheBreadcrumb()
1989     Если (EditorNode->GetNodeID() == Node.GetID())
1994       Объявляет — constexpr bool bUpdateEditorNodeID = true;
1995       Объявляет — const bool bLocationFound = EditorNode->SyncLocationFromFrontendNode(bUpdateEditorNodeID);
1996       Если (bLocationFound)
1998         Объявляет — FAssociatedNodes& AssociatedNodeData = AssociatedNodes.FindOrAdd(Node.GetID());
2004         Если (AssociatedNodeData.EditorNodes.IsEmpty())
2006           Записывает в bFoundEditorNode значение true
2008           Если (AssociatedNodeData.Node)
2010             Вызывает ensure(AssociatedNodeData.Node == &Node)
2012           Иначе
2014             Записывает в AssociatedNodeData.Node значение &Node
2015             Записывает в AssociatedNodeData.Class значение &Class
2018           Вызывает EditorNode->SyncCommentFromFrontendNode()
2020           Вызывает AssociatedNodeData.EditorNodes.Add(EditorNode)
2021           Вызывает EditorNodes.RemoveAtSwap(j, EAllowShrinking::No)
2027   Если (bFoundEditorNode)
2029     Вызывает FrontendNodeAndClass.RemoveAtSwap(i, EAllowShrinking::No)
2040 Перебор — for (UMetasoundEditorGraphNode* EditorNode : EditorNodes)
2042   Объявляет — constexpr bool bMarkDirty = false;
2043   Объявляет — constexpr bool bBreakAllLinks = true;
2044   Вызывает OutGraph.RemoveNode(EditorNode, bBreakAllLinks, bMarkDirty)
2048 Перебор — for (const FNodeClassPair& Pair : FrontendNodeAndClass)
2050   Объявляет — const FMetasoundFrontendNodeStyle& CurrentStyle = Pair.Key->Style;
2051   Объявляет — const FGuid& NodeID = Pair.Key->GetID();
2052   Объявляет — const FMetasoundFrontendClassMetadata& ClassMetadata = Pair.Value->Metadata;
2053   Перебор — for (const TPair<FGuid, FVector2D>& Location : CurrentStyle.Display.Locations)
2055     Объявляет — UMetasoundEditorGraphNode* NewGraphNode = nullptr;
2056     Выбор ветви — switch (ClassMetadata.GetType())
2058       Ветка EMetasoundFrontendClassType::External
2060         Записывает в NewGraphNode значение Cast<UMetasoundEditorGraphNode>(AddExternalNode(MetaSoundObject, NodeID, ClassMetadata, false))
2062         Выходит из ближайшего цикла или switch — break;
2064       Ветка EMetasoundFrontendClassType::Template
2066         Если (Pair.Value->Metadata.GetClassName() == FInputNodeTemplate::ClassName)
2068           Записывает в NewGraphNode значение Cast<UMetasoundEditorGraphNode>(AddInputNode(MetaSoundObject, NodeID, false))
2070         Иначе
2072           Записывает в NewGraphNode значение Cast<UMetasoundEditorGraphNode>(AddTemplateNode(MetaSoundObject, NodeID, ClassMetadata, false))
2075         Выходит из ближайшего цикла или switch — break;
2077       Ветка EMetasoundFrontendClassType::Output
2079         Записывает в NewGraphNode значение Cast<UMetasoundEditorGraphNode>(AddOutputNode(MetaSoundObject, NodeID, false))
2081         Выходит из ближайшего цикла или switch — break;
2083       Ветка EMetasoundFrontendClassType::VariableMutator
2084       Ветка EMetasoundFrontendClassType::VariableAccessor
2085       Ветка EMetasoundFrontendClassType::VariableDeferredAccessor
2086       Ветка EMetasoundFrontendClassType::Variable
2088         Записывает в NewGraphNode значение Cast<UMetasoundEditorGraphNode>(AddVariableNode(MetaSoundObject, NodeID, false))
2090         Выходит из ближайшего цикла или switch — break;
2092       Ветка EMetasoundFrontendClassType::Invalid
2095       Ветка EMetasoundFrontendClassType::Graph
2098       Ветка EMetasoundFrontendClassType::Literal
2101       Ветка EMetasoundFrontendClassType::Input
2102       Ветка default
2104         Вызывает checkNoEntry()
2105         Операция — static_assert(static_cast<int32>(EMetasoundFrontendClassType::Invalid) == 10, "Possible missing FMetasoundFrontendClassType case coverage");
2107         Выходит из ближайшего цикла или switch — break;
2110     Если (ensure(NewGraphNode))
2116       Если (Location.Key.IsValid())
2118         Записывает в NewGraphNode->NodeGuid значение Location.Key
2120       Иначе
2126         Вызывает UE_LOGF(LogMetasoundEditor, Display, "Frontend node %ls has an invalid Display.Locations key; editor node will use a fresh GUID until next user move.", *NodeID.ToString())
2129       Объявляет — FAssociatedNodes& AssociatedNodeData = AssociatedNodes.FindOrAdd(NodeID);
2130       Если (AssociatedNodeData.EditorNodes.IsEmpty())
2132         Если (AssociatedNodeData.Node)
2134           Вызывает ensure(AssociatedNodeData.Node == Pair.Key)
2136         Иначе
2138           Записывает в AssociatedNodeData.Node значение Pair.Key
2139           Записывает в AssociatedNodeData.Class значение Pair.Value
2142         Вызывает AssociatedNodeData.EditorNodes.Add(NewGraphNode)
2147       Иначе
2149         Объявляет — constexpr bool bMarkDirty = false;
2150         Объявляет — constexpr bool bBreakAllLinks = true;
2151         Вызывает OutGraph.RemoveNode(NewGraphNode, bBreakAllLinks, bMarkDirty)
2158 Перебор — for (const TPair<FGuid, FAssociatedNodes>& IdNodePair : AssociatedNodes)
2160   Перебор — for (UMetasoundEditorGraphNode* EditorNode : IdNodePair.Value.EditorNodes)
2162     Вызывает SynchronizeNodePins(InBuilder, *EditorNode, *IdNodePair.Value.Node, *IdNodePair.Value.Class)
```

<a id="sym-677620"></a>

## Metasound::Editor::FGraphBuilder::SynchronizeNodes::__anoncf56bf391202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 1959 · function

```
Metasound::Editor::FGraphBuilder::SynchronizeNodes::__anoncf56bf391202(const FMetasoundFrontendClass& Class, const FMetasoundFrontendNode& Node)
```

Лямбда AST · строки 1959–1965

```
1958 Захват лямбды — [&FrontendNodeAndClass]
1961 Если (Class.Metadata.GetType() != EMetasoundFrontendClassType::Input)
1963   Вызывает FrontendNodeAndClass.Add(FNodeClassPair(&Node, &Class))
```

<a id="sym-677621"></a>

## Metasound::Editor::FGraphBuilder::SynchronizeNodePins

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 2167 · function

```
bool Metasound::Editor::FGraphBuilder::SynchronizeNodePins(const FMetaSoundFrontendDocumentBuilder & InBuilder,UMetasoundEditorGraphNode & InEditorNode,const FMetasoundFrontendNode & InNode,const FMetasoundFrontendClass & InClass,bool bRemoveUnusedPins)
```

AST · строки 2167–2314

```
2174 Объявляет — using namespace Frontend;
2176 Объявляет — bool bIsNodeDirty = false;
2178 Объявляет — IMetasoundEditorModule& EditorModule = FModuleManager::GetModuleChecked<IMetasoundEditorModule>(IMetasoundEditorModule::ModuleName);
2180 Объявляет — const FGuid& NodeID = InNode.GetID();
2181 Объявляет — TArray<const FMetasoundFrontendVertex*> NodeInputs = InBuilder.FindUserModifiableNodeInputs(NodeID);
2182 Объявляет — TArray<const FMetasoundFrontendVertex*> NodeOutputs = InBuilder.FindUserModifiableNodeOutputs(NodeID);
2185 Объявляет — TArray<UEdGraphPin*> EditorPins = InEditorNode.Pins;
2186 Цикл — for (int32 i = EditorPins.Num() - 1; i >= 0; i--)
2188   Объявляет — UEdGraphPin* Pin = EditorPins[i];
2189   Выбор ветви — switch (Pin->Direction)
2191     Ветка EEdGraphPinDirection::EGPD_Input
2193       Объявляет — auto IsMatchingInput = [&](const FMetasoundFrontendVertex* Input) { return IsMatchingInputAndPin(InBuilder, *Input, *Pin); };
2194       Объявляет — const int32 MatchingInputIndex = NodeInputs.FindLastByPredicate(IsMatchingInput);
2195       Если (INDEX_NONE != MatchingInputIndex)
2197         Обновляет bIsNodeDirty операцией |= с SynchronizePinType(EditorModule, *EditorPins[i], NodeInputs[MatchingInputIndex]->TypeName)
2198         Вызывает NodeInputs.RemoveAtSwap(MatchingInputIndex)
2199         Вызывает EditorPins.RemoveAtSwap(i)
2202       Выходит из ближайшего цикла или switch — break;
2204     Ветка EEdGraphPinDirection::EGPD_Output
2206       Объявляет — auto IsMatchingOutput = [&](const FMetasoundFrontendVertex* Output) { return IsMatchingOutputAndPin(InBuilder, *Output, *Pin); };
2207       Объявляет — const int32 MatchingOutputIndex = NodeOutputs.FindLastByPredicate(IsMatchingOutput);
2208       Если (INDEX_NONE != MatchingOutputIndex)
2210         Обновляет bIsNodeDirty операцией |= с SynchronizePinType(EditorModule, *EditorPins[i], NodeOutputs[MatchingOutputIndex]->TypeName)
2211         Вызывает NodeOutputs.RemoveAtSwap(MatchingOutputIndex)
2212         Вызывает EditorPins.RemoveAtSwap(i)
2215       Выходит из ближайшего цикла или switch — break;
2220 Если (bRemoveUnusedPins)
2222   Обновляет bIsNodeDirty операцией |= с !EditorPins.IsEmpty()
2223   Перебор — for (UEdGraphPin* Pin : EditorPins)
2225     Вызывает InEditorNode.RemovePin(Pin)
2230 Если (!NodeInputs.IsEmpty())
2232   Записывает в bIsNodeDirty значение true
2233   Перебор — for (const FMetasoundFrontendVertex* NodeInput : NodeInputs)
2235     Вызывает AddPinToNode(EditorModule, InBuilder, InEditorNode, InClass, InNode, *NodeInput, EGPD_Input)
2239 Если (!NodeOutputs.IsEmpty())
2241   Записывает в bIsNodeDirty значение true
2242   Перебор — for (const FMetasoundFrontendVertex* NodeOutput : NodeOutputs)
2244     Вызывает AddPinToNode(EditorModule, InBuilder, InEditorNode, InClass, InNode, *NodeOutput, EGPD_Output)
2249 Записывает в NodeInputs значение InBuilder.FindUserModifiableNodeInputs(NodeID)
2250 Записывает в NodeOutputs значение InBuilder.FindUserModifiableNodeOutputs(NodeID)
2252 Объявляет — auto GetInputDisplayName = [&InBuilder, &NodeID](const FMetasoundFrontendVertex& Vertex) { return InBuilder.GetNodeInputDisplayName(NodeID, Vertex.Name); };
2256 Вызывает InClass.GetInterfaceForNode(InNode).GetInputStyle().SortVertices(NodeInputs, GetInputDisplayName)
2258 Объявляет — auto GetOutputDisplayName = [&InBuilder, &NodeID](const FMetasoundFrontendVertex& Vertex) { return InBuilder.GetNodeOutputDisplayName(NodeID, Vertex.Name); };
2262 Вызывает InClass.GetInterfaceForNode(InNode).GetOutputStyle().SortVertices(NodeOutputs, GetOutputDisplayName)
2264 Объявляет — auto SwapAndDirty = [&](int32 IndexA, int32 IndexB) { const bool bRequiresSwap = IndexA != IndexB; if (bRequiresSwap) { InEditorNode.Pins.Swap(IndexA, IndexB); bIsNodeDirty |= bRequiresSwap; } };
2274 Цикл — for (int32 i = InEditorNode.Pins.Num() - 1; i >= 0; --i)
2276   Объявляет — UEdGraphPin* Pin = InEditorNode.Pins[i];
2277   Если (Pin->Direction == EGPD_Input)
2279     Если (!NodeInputs.IsEmpty())
2281       Объявляет — const FMetasoundFrontendVertex* Input = NodeInputs.Pop(EAllowShrinking::No);
2282       Цикл — for (int32 j = i; j >= 0; --j)
2284         Если (IsMatchingInputAndPin(InBuilder, *Input, *InEditorNode.Pins[j]))
2286           Вызывает SwapAndDirty(i, j)
2287           Выходит из ближайшего цикла или switch — break;
2292   Иначе
2294     Если (!NodeOutputs.IsEmpty())
2296       Объявляет — const FMetasoundFrontendVertex* Output = NodeOutputs.Pop(EAllowShrinking::No);
2297       Цикл — for (int32 j = i; j >= 0; --j)
2299         Если (IsMatchingOutputAndPin(InBuilder, *Output, *InEditorNode.Pins[j]))
2301           Вызывает SwapAndDirty(i, j)
2302           Выходит из ближайшего цикла или switch — break;
2309 Если (bIsNodeDirty)
2311   Вызывает InBuilder.GetConstDocumentChecked().Metadata.ModifyContext.AddNodeIDModified(NodeID)
2313 Возвращает bIsNodeDirty
```

<a id="sym-677622"></a>

## Metasound::Editor::FGraphBuilder::SynchronizeNodePins::__anoncf56bf391302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 2193 · function

```
Metasound::Editor::FGraphBuilder::SynchronizeNodePins::__anoncf56bf391302(const FMetasoundFrontendVertex* Input)
```

Лямбда AST · строки 2193–2193

```
2193 Захват лямбды — [&]
2193 Возвращает IsMatchingInputAndPin(InBuilder, *Input, *Pin)
```

<a id="sym-677623"></a>

## Metasound::Editor::FGraphBuilder::SynchronizeNodePins::__anoncf56bf391402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 2206 · function

```
Metasound::Editor::FGraphBuilder::SynchronizeNodePins::__anoncf56bf391402(const FMetasoundFrontendVertex* Output)
```

Лямбда AST · строки 2206–2206

```
2206 Захват лямбды — [&]
2206 Возвращает IsMatchingOutputAndPin(InBuilder, *Output, *Pin)
```

<a id="sym-677624"></a>

## Metasound::Editor::FGraphBuilder::SynchronizeNodePins::__anoncf56bf391502

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 2253 · function

```
Metasound::Editor::FGraphBuilder::SynchronizeNodePins::__anoncf56bf391502(const FMetasoundFrontendVertex& Vertex)
```

Лямбда AST · строки 2253–2255

```
2252 Захват лямбды — [&InBuilder, &NodeID]
2254 Возвращает InBuilder.GetNodeInputDisplayName(NodeID, Vertex.Name)
```

<a id="sym-677625"></a>

## Metasound::Editor::FGraphBuilder::SynchronizeNodePins::__anoncf56bf391602

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 2259 · function

```
Metasound::Editor::FGraphBuilder::SynchronizeNodePins::__anoncf56bf391602(const FMetasoundFrontendVertex& Vertex)
```

Лямбда AST · строки 2259–2261

```
2258 Захват лямбды — [&InBuilder, &NodeID]
2260 Возвращает InBuilder.GetNodeOutputDisplayName(NodeID, Vertex.Name)
```

<a id="sym-677626"></a>

## Metasound::Editor::FGraphBuilder::SynchronizeNodePins::__anoncf56bf391702

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 2265 · function

```
Metasound::Editor::FGraphBuilder::SynchronizeNodePins::__anoncf56bf391702(int32 IndexA, int32 IndexB)
```

Лямбда AST · строки 2265–2272

```
2264 Захват лямбды — [&]
2266 Объявляет — const bool bRequiresSwap = IndexA != IndexB;
2267 Если (bRequiresSwap)
2269   Вызывает InEditorNode.Pins.Swap(IndexA, IndexB)
2270   Обновляет bIsNodeDirty операцией |= с bRequiresSwap
```

<a id="sym-677627"></a>

## Metasound::Editor::FGraphBuilder::SynchronizePinLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 2316 · function

```
bool Metasound::Editor::FGraphBuilder::SynchronizePinLiteral(const FMetaSoundFrontendDocumentBuilder & InBuilder,UEdGraphPin & InPin)
```

AST · строки 2316–2365

```
2318 Объявляет — using namespace Engine;
2319 Объявляет — using namespace Frontend;
2321 Если (!ensure(InPin.Direction == EGPD_Input))
2323   Возвращает false
2326 Объявляет — const FString OldValue = InPin.DefaultValue;
2328 Объявляет — const FMetasoundFrontendVertex* InputVertex = GetPinVertex(InBuilder, &InPin);
2329 Если (!ensure(InputVertex))
2331   Возвращает false
2334 Объявляет — FMetasoundFrontendVertexHandle InputHandle = GetPinVertexHandle(InBuilder, &InPin);
2335 Вызывает check(InputHandle.IsSet())
2337 Если (const FMetasoundFrontendVertexLiteral* VertexLiteral = InBuilder.FindNodeInputDefault(InputHandle.NodeID, InputVertex->Name))
2339   Записывает в InPin.DefaultValue значение VertexLiteral->Value.ToString()
2340   Возвращает OldValue != InPin.DefaultValue
2343 Объявляет — const TArray<FMetasoundFrontendClassInputDefault>* ClassDefaults = InBuilder.FindNodeClassInputDefaults(InputHandle.NodeID, InputVertex->Name);
2344 Если (ClassDefaults)
2346   Объявляет — const UMetasoundEditorSettings* EditorSettings = GetDefault<UMetasoundEditorSettings>();
2347   Вызывает check(EditorSettings)
2349   Объявляет — TArray<FGuid> PageIDs;
2350   Вызывает Algo::Transform(*ClassDefaults, PageIDs, [](const FMetasoundFrontendClassInputDefault& InputDefault) { return InputDefault.PageID; })
2351   Объявляет — const FGuid PageID = EditorSettings->ResolveAuditionPage(PageIDs, InBuilder.GetBuildPageID());
2352   Объявляет — auto MatchesPageID = [&PageID](const FMetasoundFrontendClassInputDefault& InputDefault) { return InputDefault.PageID == PageID; };
2353   Если (const FMetasoundFrontendClassInputDefault* ClassDefault = ClassDefaults->FindByPredicate(MatchesPageID))
2355     Записывает в InPin.DefaultValue значение ClassDefault->Literal.ToString()
2356     Возвращает OldValue != InPin.DefaultValue
2360 Объявляет — FMetasoundFrontendLiteral DefaultLiteral;
2361 Вызывает DefaultLiteral.SetFromLiteral(IDataTypeRegistry::Get().CreateDefaultLiteral(InputVertex->TypeName))
2363 Записывает в InPin.DefaultValue значение DefaultLiteral.ToString()
2364 Возвращает OldValue != InPin.DefaultValue
```

<a id="sym-677628"></a>

## Metasound::Editor::FGraphBuilder::SynchronizePinLiteral::__anoncf56bf391802

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 2350 · function

```
Metasound::Editor::FGraphBuilder::SynchronizePinLiteral::__anoncf56bf391802(const FMetasoundFrontendClassInputDefault& InputDefault)
```

Лямбда AST · строки 2350–2350

```
2350 Захват лямбды — []
2350 Возвращает InputDefault.PageID
```

<a id="sym-677629"></a>

## Metasound::Editor::FGraphBuilder::SynchronizePinLiteral::__anoncf56bf391902

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 2352 · function

```
Metasound::Editor::FGraphBuilder::SynchronizePinLiteral::__anoncf56bf391902(const FMetasoundFrontendClassInputDefault& InputDefault)
```

Лямбда AST · строки 2352–2352

```
2352 Захват лямбды — [&PageID]
2352 Возвращает InputDefault.PageID == PageID
```

<a id="sym-677630"></a>

## Metasound::Editor::FGraphBuilder::SynchronizeGraphMembers

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 2367 · function

```
bool Metasound::Editor::FGraphBuilder::SynchronizeGraphMembers(const FMetaSoundFrontendDocumentBuilder & InBuilder,UMetasoundEditorGraph & OutGraph)
```

AST · строки 2367–2483

```
2369 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::Editor::FGraphBuilder::SynchronizeGraphMembers)
2371 Объявляет — using namespace Frontend;
2373 Объявляет — bool bEditorGraphModified = false;
2374 Объявляет — auto GetMemberID = [](const TObjectPtr<UMetasoundEditorGraphMember>& Member) { return Member->GetMemberID(); };
2375 Объявляет — auto IsValidMember = [](const TObjectPtr<UMetasoundEditorGraphMember>& Member) { return Member != nullptr; };
2377 Объявляет — auto DeleteMemberNodes = [&OutGraph](const TObjectPtr<UMetasoundEditorGraphMember>& Member) { if (Member) { const TArray<UMetasoundEditorGraphMemberNode*> Nodes = Member->GetNodes(); for (UMetasoundEditorGraphMemberNode* Node : Nodes) { OutGraph.RemoveNode(Node); } } };
2389 Объявляет — const FMetasoundFrontendGraphClass& RootGraph = InBuilder.GetConstDocumentChecked().RootGraph;
2393 Объявляет — TSet<FGuid> EdMemberIDs;
2394 Вызывает Algo::TransformIf(OutGraph.Inputs, EdMemberIDs, IsValidMember, GetMemberID)
2395 Перебор — for (const FMetasoundFrontendClassInput& FrontendInput : RootGraph.GetDefaultInterface().Inputs)
2397   Если (EdMemberIDs.Remove(FrontendInput.NodeID) == 0)
2399     Записывает в bEditorGraphModified значение true
2400     Вызывает OutGraph.FindOrAddInput(FrontendInput.NodeID)
2404 Цикл — for (int32 Index = OutGraph.Inputs.Num() - 1; Index >= 0; --Index)
2406   Объявляет — TObjectPtr<UMetasoundEditorGraphMember> Member = OutGraph.Inputs[Index];
2407   Если (!Member || EdMemberIDs.Contains(Member->GetMemberID()))
2409     Вызывает DeleteMemberNodes(Member)
2410     Вызывает OutGraph.Inputs.RemoveAtSwap(Index, EAllowShrinking::No)
2411     Записывает в bEditorGraphModified значение true
2413   Иначе
2415     Вызывает Member->CacheBreadcrumb()
2416     Обновляет bEditorGraphModified операцией |= с Member->Synchronize()
2419 Вызывает OutGraph.Inputs.Shrink()
2424 Объявляет — TSet<FGuid> EdMemberIDs;
2425 Вызывает Algo::TransformIf(OutGraph.Outputs, EdMemberIDs, IsValidMember, GetMemberID)
2426 Перебор — for (const FMetasoundFrontendClassOutput& FrontendOutput : RootGraph.GetDefaultInterface().Outputs)
2428   Если (EdMemberIDs.Remove(FrontendOutput.NodeID) == 0)
2430     Записывает в bEditorGraphModified значение true
2431     Вызывает OutGraph.FindOrAddOutput(FrontendOutput.NodeID)
2435 Цикл — for (int32 Index = OutGraph.Outputs.Num() - 1; Index >= 0; --Index)
2437   Объявляет — TObjectPtr<UMetasoundEditorGraphMember> Member = OutGraph.Outputs[Index];
2438   Если (!Member || EdMemberIDs.Contains(Member->GetMemberID()))
2440     Вызывает DeleteMemberNodes(Member)
2441     Вызывает OutGraph.Outputs.RemoveAtSwap(Index, EAllowShrinking::No)
2443   Иначе
2445     Вызывает Member->CacheBreadcrumb()
2446     Обновляет bEditorGraphModified операцией |= с Member->Synchronize()
2449 Вызывает OutGraph.Outputs.Shrink()
2454 Объявляет — TSet<FGuid> EdMemberIDs;
2455 Вызывает Algo::TransformIf(OutGraph.Variables, EdMemberIDs, IsValidMember, GetMemberID)
2456 Перебор — for (const FMetasoundFrontendVariable& FrontendVariable : InBuilder.FindConstBuildGraphChecked().Variables)
2458   Если (EdMemberIDs.Remove(FrontendVariable.ID) == 0)
2460     Записывает в bEditorGraphModified значение true
2461     Вызывает OutGraph.FindOrAddVariable(FrontendVariable.Name)
2465 Цикл — for (int32 Index = OutGraph.Variables.Num() - 1; Index >= 0; --Index)
2467   Объявляет — TObjectPtr<UMetasoundEditorGraphMember> Member = OutGraph.Variables[Index];
2468   Если (!Member || EdMemberIDs.Contains(Member->GetMemberID()))
2470     Вызывает DeleteMemberNodes(Member)
2471     Вызывает OutGraph.Variables.RemoveAtSwap(Index, EAllowShrinking::No)
2473   Иначе
2475     Вызывает Member->CacheBreadcrumb()
2476     Обновляет bEditorGraphModified операцией |= с Member->Synchronize()
2479 Вызывает OutGraph.Variables.Shrink()
2482 Возвращает bEditorGraphModified
```

<a id="sym-677631"></a>

## Metasound::Editor::FGraphBuilder::SynchronizeGraphMembers::__anoncf56bf391a02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 2374 · function

```
Metasound::Editor::FGraphBuilder::SynchronizeGraphMembers::__anoncf56bf391a02(const TObjectPtr<UMetasoundEditorGraphMember>& Member)
```

Лямбда AST · строки 2374–2374

```
2374 Захват лямбды — []
2374 Возвращает Member->GetMemberID()
```

<a id="sym-677632"></a>

## Metasound::Editor::FGraphBuilder::SynchronizeGraphMembers::__anoncf56bf391b02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 2375 · function

```
Metasound::Editor::FGraphBuilder::SynchronizeGraphMembers::__anoncf56bf391b02(const TObjectPtr<UMetasoundEditorGraphMember>& Member)
```

Лямбда AST · строки 2375–2375

```
2375 Захват лямбды — []
2375 Возвращает Member != nullptr
```

<a id="sym-677633"></a>

## Metasound::Editor::FGraphBuilder::SynchronizeGraphMembers::__anoncf56bf391c02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.cpp, строка 2378 · function

```
Metasound::Editor::FGraphBuilder::SynchronizeGraphMembers::__anoncf56bf391c02(const TObjectPtr<UMetasoundEditorGraphMember>& Member)
```

Лямбда AST · строки 2378–2387

```
2377 Захват лямбды — [&OutGraph]
2379 Если (Member)
2381   Объявляет — const TArray<UMetasoundEditorGraphMemberNode*> Nodes = Member->GetNodes();
2382   Перебор — for (UMetasoundEditorGraphMemberNode* Node : Nodes)
2384     Вызывает OutGraph.RemoveNode(Node)
```

<a id="sym-677634"></a>

## Metasound::Editor::FGraphBuilder::GetEditorForMetasound

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 56 · prototype

```
TSharedPtr<FEditor> Metasound::Editor::FGraphBuilder::GetEditorForMetasound(const UObject & InMetaSound)
```

[Разбор связанной реализации](symbols-0678.md#sym-677571)

Комментарий исходника

```
Convenience functions for retrieving the editor for the given UObject
```

<a id="sym-677635"></a>

## Metasound::Editor::FGraphBuilder::GetEditorForGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 57 · prototype

```
TSharedPtr<FEditor> Metasound::Editor::FGraphBuilder::GetEditorForGraph(const UEdGraph & InEdGraph)
```

[Разбор связанной реализации](symbols-0678.md#sym-677572)

<a id="sym-677636"></a>

## Metasound::Editor::FGraphBuilder::GetEditorForNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 58 · prototype

```
TSharedPtr<FEditor> Metasound::Editor::FGraphBuilder::GetEditorForNode(const UEdGraphNode & InEdNode)
```

[Разбор связанной реализации](symbols-0678.md#sym-677573)

<a id="sym-677637"></a>

## Metasound::Editor::FGraphBuilder::GetEditorForPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 59 · prototype

```
TSharedPtr<FEditor> Metasound::Editor::FGraphBuilder::GetEditorForPin(const UEdGraphPin & InEdPin)
```

[Разбор связанной реализации](symbols-0678.md#sym-677574)

<a id="sym-677638"></a>

## Metasound::Editor::FGraphBuilder::ValidateGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 62 · prototype

```
FGraphValidationResults Metasound::Editor::FGraphBuilder::ValidateGraph(UObject & InMetaSound)
```

[Разбор связанной реализации](symbols-0678.md#sym-677568)

Комментарий исходника

```
Validates MetaSound graph, returning the highest EMessageSeverity integer value
```

<a id="sym-677639"></a>

## Metasound::Editor::FGraphBuilder::RecurseGetDocumentModified

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 66 · prototype

```
bool Metasound::Editor::FGraphBuilder::RecurseGetDocumentModified(FMetasoundAssetBase & InAssetBase)
```

[Разбор связанной реализации](symbols-0678.md#sym-677608)

Комментарий исходника

```
Recursively checks whether the provided Asset's Document is marked as modified since last
EdGraph synchronization, or if any of its referenced asset graphs have been marked as modified.
```

<a id="sym-677640"></a>

## Metasound::Editor::FGraphBuilder::GetDefaultRegistrationOptions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 69 · function

```
Frontend::FMetaSoundAssetRegistrationOptions Metasound::Editor::FGraphBuilder::GetDefaultRegistrationOptions()
```

AST · строки 69–75

```
71 Объявляет — Frontend::FMetaSoundAssetRegistrationOptions RegOptions;
72 Записывает в RegOptions.bForceViewSynchronization значение false
73 Записывает в RegOptions.PageOrder значение UMetaSoundSettings::GetPageOrder()
74 Возвращает RegOptions
```

<a id="sym-677641"></a>

## Metasound::Editor::FGraphBuilder::RegisterGraphWithFrontend

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 80 · prototype

```
void Metasound::Editor::FGraphBuilder::RegisterGraphWithFrontend(UObject & InMetaSound,Frontend::FMetaSoundAssetRegistrationOptions RegOptions=GetDefaultRegistrationOptions ())
```

[Разбор связанной реализации](symbols-0678.md#sym-677601)

Комментарий исходника

```
Wraps RegisterGraphWithFrontend logic in Frontend with any additional logic required to refresh editor & respective editor object state.
@param InMetaSound - MetaSound to register
@param RegOptions - Registration options utilized
```

<a id="sym-677642"></a>

## Metasound::Editor::FGraphBuilder::CanInspectPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 83 · prototype

```
bool Metasound::Editor::FGraphBuilder::CanInspectPin(const UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0678.md#sym-677548)

Комментарий исходника

```
Determines if pin supports inspection/probe view.
```

<a id="sym-677643"></a>

## Metasound::Editor::FGraphBuilder::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 88 · prototype

```
FText Metasound::Editor::FGraphBuilder::GetDisplayName(const FMetasoundFrontendClassMetadata & InClassMetadata,FName InNodeName,bool bInIncludeNamespace)
```

[Разбор связанной реализации](symbols-0678.md#sym-677550)

Комментарий исходника

```
Returns a display name for a node. If the node has an empty or whitespace
only DisplayName, first attempts to use the asset name if class is defined
in an asset, and finally the NodeName is used.
```

<a id="sym-677644"></a>

## Metasound::Editor::FGraphBuilder::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 93 · prototype

```
FText Metasound::Editor::FGraphBuilder::GetDisplayName(const Frontend::INodeController & InFrontendNode,bool bInIncludeNamespace)
```

[Разбор связанной реализации](symbols-0678.md#sym-677552)

Комментарий исходника

```
Returns a display name for a node. If the node has an empty or whitespace
only DisplayName, first attempts to use the asset name if class is defined
in an asset, and finally the NodeName is used.
```

<a id="sym-677645"></a>

## Metasound::Editor::FGraphBuilder::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 97 · prototype

```
FText Metasound::Editor::FGraphBuilder::GetDisplayName(const Frontend::IInputController & InFrontendInput)
```

[Разбор связанной реализации](symbols-0678.md#sym-677553)

Комментарий исходника

```
Returns a display name for an input. If the input has an empty or whitespace
only DisplayName, then the VertexName is used.
```

<a id="sym-677646"></a>

## Metasound::Editor::FGraphBuilder::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 101 · prototype

```
FText Metasound::Editor::FGraphBuilder::GetDisplayName(const Frontend::IOutputController & InFrontendOutput)
```

[Разбор связанной реализации](symbols-0678.md#sym-677554)

Комментарий исходника

```
Returns a display name for a output. If the output has an empty or whitespace
only DisplayName, then the VertexName is used.
```

<a id="sym-677647"></a>

## Metasound::Editor::FGraphBuilder::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 105 · prototype

```
FText Metasound::Editor::FGraphBuilder::GetDisplayName(const Frontend::IVariableController & InFrontendVariable,bool bInIncludeNamespace=false)
```

[Разбор связанной реализации](symbols-0678.md#sym-677555)

Комментарий исходника

```
Returns a display name for a variable. If the variable has an empty or whitespace
only DisplayName, then the VariableName is used.
```

<a id="sym-677648"></a>

## Metasound::Editor::FGraphBuilder::CreateCommentNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 108 · prototype

```
UMetasoundEditorGraphCommentNode * Metasound::Editor::FGraphBuilder::CreateCommentNode(UObject & InMetaSound,bool bInSelectNewNode=true,FGuid InCommentID=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0678.md#sym-677549)

Комментарий исходника

```
Adds a new EdGraph comment node associated with the given MetaSoundFrontendGraph comment ID
```

<a id="sym-677649"></a>

## Metasound::Editor::FGraphBuilder::AddExternalNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 111 · prototype

```
UMetasoundEditorGraphExternalNode * Metasound::Editor::FGraphBuilder::AddExternalNode(UObject & InMetaSound,const FGuid & InNodeID,const FMetasoundFrontendClassMetadata & InMetadata,bool bInSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0678.md#sym-677558)

Комментарий исходника

```
Adds a corresponding UMetasoundEditorGraphExternalNode for the provided node handle.
```

<a id="sym-677650"></a>

## Metasound::Editor::FGraphBuilder::AddTemplateNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 114 · prototype

```
UMetasoundEditorGraphExternalNode * Metasound::Editor::FGraphBuilder::AddTemplateNode(UObject & InMetaSound,const FGuid & InNodeID,const FMetasoundFrontendClassMetadata & InMetadata,bool bInSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0678.md#sym-677556)

Комментарий исходника

```
Adds an editor graph node that corresponds with an instance of a node that is defined by an external MetaSound node class.
```

<a id="sym-677651"></a>

## Metasound::Editor::FGraphBuilder::AddExternalNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 118 · prototype

```
UMetasoundEditorGraphExternalNode * Metasound::Editor::FGraphBuilder::AddExternalNode(UObject & InMetaSound,const FMetasoundFrontendClassMetadata & InMetadata,bool bInSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0678.md#sym-677560)

Комментарий исходника

```
Adds an externally-defined node with the given class info to both the editor and document graphs.
Generates analogous FNodeHandle.
```

<a id="sym-677652"></a>

## Metasound::Editor::FGraphBuilder::AddExternalNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 120 · prototype

```
Frontend::FNodeHandle Metasound::Editor::FGraphBuilder::AddExternalNodeHandle(UObject & InMetaSound,const FMetasoundFrontendClassName & InClassName)
```

[Разбор связанной реализации](symbols-0678.md#sym-677561)

<a id="sym-677653"></a>

## Metasound::Editor::FGraphBuilder::AddVariableNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 123 · prototype

```
UMetasoundEditorGraphVariableNode * Metasound::Editor::FGraphBuilder::AddVariableNode(UObject & InMetaSound,const FGuid & InNodeID,bool bInSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0678.md#sym-677562)

Комментарий исходника

```
Adds an variable editor node with the given variable node (ex. mutator, accessor) to the editor graph.
```

<a id="sym-677654"></a>

## Metasound::Editor::FGraphBuilder::AddInputNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 126 · prototype

```
UMetasoundEditorGraphInputNode * Metasound::Editor::FGraphBuilder::AddInputNode(UObject & InMetaSound,const FGuid & InInputTemplateNodeID,bool bInSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0678.md#sym-677564)

Комментарий исходника

```
Adds an input node to the editor graph that corresponds to the provided input template node in the document with the given ID.
```

<a id="sym-677655"></a>

## Metasound::Editor::FGraphBuilder::AddOutputNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 129 · prototype

```
UMetasoundEditorGraphOutputNode * Metasound::Editor::FGraphBuilder::AddOutputNode(UObject & InMetaSound,const FGuid & InNodeID,bool bInSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0678.md#sym-677566)

Комментарий исходника

```
Adds an output node to the editor graph that corresponds to the provided output node ID.
```

<a id="sym-677656"></a>

## Metasound::Editor::FGraphBuilder::GetOutermostMetaSoundChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 132 · prototype

```
FMetasoundAssetBase & Metasound::Editor::FGraphBuilder::GetOutermostMetaSoundChecked(UObject & InSubObject)
```

[Разбор связанной реализации](symbols-0678.md#sym-677594)

Комментарий исходника

```
Convenience method for walking to the outermost object and transforming to a base MetaSound
```

<a id="sym-677657"></a>

## Metasound::Editor::FGraphBuilder::GetOutermostConstMetaSoundChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 133 · prototype

```
const FMetasoundAssetBase & Metasound::Editor::FGraphBuilder::GetOutermostConstMetaSoundChecked(const UObject & InSubObject)
```

[Разбор связанной реализации](symbols-0678.md#sym-677595)

<a id="sym-677658"></a>

## Metasound::Editor::FGraphBuilder::ConnectNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 138 · prototype

```
bool Metasound::Editor::FGraphBuilder::ConnectNodes(UEdGraphPin & InInputPin,UEdGraphPin & InOutputPin,bool bInConnectEdPins)
```

[Разбор связанной реализации](symbols-0678.md#sym-677596)

Комментарий исходника

```
Attempts to connect Frontend node counterparts together for provided pins.  Returns true if succeeded,
and breaks pin link and returns false if failed.  If bConnectEdPins is set, will attempt to connect
the Editor Graph representation of the pins.
```

<a id="sym-677659"></a>

## Metasound::Editor::FGraphBuilder::CreateUniqueClassInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 141 · prototype

```
FMetasoundFrontendClassInput Metasound::Editor::FGraphBuilder::CreateUniqueClassInput(UObject & InMetaSound,const FCreateNodeVertexParams & InVertexParams,const TArray<FMetasoundFrontendClassInputDefault> & InDefaultLiterals={ },const FName * InNameBase=nullptr)
```

[Разбор связанной реализации](symbols-0678.md#sym-677591)

Комментарий исходника

```
Creates a unique class input with the given default data.
```

<a id="sym-677660"></a>

## Metasound::Editor::FGraphBuilder::CreateUniqueClassOutput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 148 · prototype

```
FMetasoundFrontendClassOutput Metasound::Editor::FGraphBuilder::CreateUniqueClassOutput(UObject & InMetaSound,const FCreateNodeVertexParams & InVertexParams,const FName * InNameBase=nullptr)
```

[Разбор связанной реализации](symbols-0678.md#sym-677593)

Комментарий исходника

```
Creates a unique class output with the given default data.
```

<a id="sym-677661"></a>

## Metasound::Editor::FGraphBuilder::DisconnectPinVertex

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 156 · prototype

```
void Metasound::Editor::FGraphBuilder::DisconnectPinVertex(UEdGraphPin & InPin)
```

[Разбор связанной реализации](symbols-0678.md#sym-677597)

Комментарий исходника

```
Disconnects pin's associated frontend vertex from any linked input
or output nodes, and reflects change in the Frontend graph. Does *not*
disconnect the EdGraph pins.
```

<a id="sym-677662"></a>

## Metasound::Editor::FGraphBuilder::GetBuilderFromPinChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 158 · prototype

```
UMetaSoundBuilderBase & Metasound::Editor::FGraphBuilder::GetBuilderFromPinChecked(const UEdGraphPin & InPin)
```

[Разбор связанной реализации](symbols-0678.md#sym-677569)

<a id="sym-677663"></a>

## Metasound::Editor::FGraphBuilder::GetDataTypeNameCategories

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 160 · prototype

```
TArray<FString> Metasound::Editor::FGraphBuilder::GetDataTypeNameCategories(const FName & InDataTypeName)
```

[Разбор связанной реализации](symbols-0678.md#sym-677570)

<a id="sym-677664"></a>

## Metasound::Editor::FGraphBuilder::GetInputHandleFromPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 164 · prototype

```
Frontend::FInputHandle Metasound::Editor::FGraphBuilder::GetInputHandleFromPin(const UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0678.md#sym-677575)

Комментарий исходника

```
Get the input handle from an input pin.  Ensures pin is an input pin.
TODO: use IDs to connect rather than names. Likely need an UMetasoundEditorGraphPin
```

<a id="sym-677665"></a>

## Metasound::Editor::FGraphBuilder::GetConstInputHandleFromPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 165 · prototype

```
Frontend::FConstInputHandle Metasound::Editor::FGraphBuilder::GetConstInputHandleFromPin(const UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0678.md#sym-677576)

<a id="sym-677666"></a>

## Metasound::Editor::FGraphBuilder::GetPinDataType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 167 · prototype

```
FName Metasound::Editor::FGraphBuilder::GetPinDataType(const UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0678.md#sym-677577)

<a id="sym-677667"></a>

## Metasound::Editor::FGraphBuilder::GetPinVertexHandle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 168 · prototype

```
FMetasoundFrontendVertexHandle Metasound::Editor::FGraphBuilder::GetPinVertexHandle(const FMetaSoundFrontendDocumentBuilder & InBuilder,const UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0678.md#sym-677578)

<a id="sym-677668"></a>

## Metasound::Editor::FGraphBuilder::GetPinVertex

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 169 · prototype

```
const FMetasoundFrontendVertex * Metasound::Editor::FGraphBuilder::GetPinVertex(const FMetaSoundFrontendDocumentBuilder & InBuilder,const UEdGraphPin * InPin,const FMetasoundFrontendNode ** Node=nullptr)
```

[Разбор связанной реализации](symbols-0678.md#sym-677579)

<a id="sym-677669"></a>

## Metasound::Editor::FGraphBuilder::GetOutputHandleFromPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 173 · prototype

```
Frontend::FOutputHandle Metasound::Editor::FGraphBuilder::GetOutputHandleFromPin(const UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0678.md#sym-677580)

Комментарий исходника

```
Get the output handle from an output pin.  Ensures pin is an output pin.
TODO: use IDs to connect rather than names. Likely need an UMetasoundEditorGraphPin
```

<a id="sym-677670"></a>

## Metasound::Editor::FGraphBuilder::GetConstOutputHandleFromPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 174 · prototype

```
Frontend::FConstOutputHandle Metasound::Editor::FGraphBuilder::GetConstOutputHandleFromPin(const UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0678.md#sym-677581)

<a id="sym-677671"></a>

## Metasound::Editor::FGraphBuilder::IsPreviewingMetaSound

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 176 · prototype

```
bool Metasound::Editor::FGraphBuilder::IsPreviewingMetaSound(const UObject & InObject)
```

[Разбор связанной реализации](symbols-0678.md#sym-677582)

<a id="sym-677672"></a>

## Metasound::Editor::FGraphBuilder::FindReroutedOutputPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 178 · prototype

```
UEdGraphPin * Metasound::Editor::FGraphBuilder::FindReroutedOutputPin(UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0678.md#sym-677583)

<a id="sym-677673"></a>

## Metasound::Editor::FGraphBuilder::FindReroutedOutputPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 179 · prototype

```
const UEdGraphPin * Metasound::Editor::FGraphBuilder::FindReroutedOutputPin(const UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0678.md#sym-677585)

<a id="sym-677674"></a>

## Metasound::Editor::FGraphBuilder::FindReroutedConstOutputHandleFromPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 183 · prototype

```
Frontend::FConstOutputHandle Metasound::Editor::FGraphBuilder::FindReroutedConstOutputHandleFromPin(const UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0678.md#sym-677587)

Комментарий исходника

```
Find the "concrete" output handle associated with an output pin.  If the given output pin is on
a reroute node, will recursively search for the non-rerouted output its representing.
```

<a id="sym-677675"></a>

## Metasound::Editor::FGraphBuilder::FindReroutedInputPins

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 187 · prototype

```
void Metasound::Editor::FGraphBuilder::FindReroutedInputPins(UEdGraphPin * InPinToCheck,TArray<UEdGraphPin * > & InOutInputPins)
```

[Разбор связанной реализации](symbols-0678.md#sym-677589)

Комментарий исходника

```
Find the "concrete" input handle associated with an output pin.  If the given input pin is on
a reroute node, will recursively search for all the non-rerouted input pins its representing.
```

<a id="sym-677676"></a>

## Metasound::Editor::FGraphBuilder::GetPinLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 190 · prototype

```
bool Metasound::Editor::FGraphBuilder::GetPinLiteral(const UEdGraphPin & InInputPin,FMetasoundFrontendLiteral & OutLiteralDefault)
```

[Разбор связанной реализации](symbols-0678.md#sym-677590)

Комментарий исходника

```
Returns the default literal stored on the respective Frontend Node's Input.
```

<a id="sym-677677"></a>

## Metasound::Editor::FGraphBuilder::DeleteNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 193 · prototype

```
bool Metasound::Editor::FGraphBuilder::DeleteNode(UEdGraphNode & InNode,bool bRemoveUnusedDependencies=true)
```

[Разбор связанной реализации](symbols-0678.md#sym-677598)

Комментарий исходника

```
Deletes both the editor graph & frontend nodes from respective graphs
```

<a id="sym-677678"></a>

## Metasound::Editor::FGraphBuilder::BindEditorGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 197 · prototype

```
bool Metasound::Editor::FGraphBuilder::BindEditorGraph(const FMetaSoundFrontendDocumentBuilder & InBuilder,UMetasoundEditorGraph ** OutGraph=nullptr)
```

[Разбор связанной реализации](symbols-0678.md#sym-677599)

Комментарий исходника

```
Returns Editor Graph associated with the given builder's MetaSound object. If the editor graph was created, initialized, and
bound to builder's MetaSound object, returns true (false if it already existed).  Sets (optional) pointer to the bound graph.
```

<a id="sym-677679"></a>

## Metasound::Editor::FGraphBuilder::RefreshPinMetadata

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 200 · prototype

```
void Metasound::Editor::FGraphBuilder::RefreshPinMetadata(UEdGraphPin & InPin,bool bAdvancedView=false)
```

[Разбор связанной реализации](symbols-0678.md#sym-677600)

Комментарий исходника

```
Refreshes pin state from class FrontendClassVertexMetadata
```

<a id="sym-677680"></a>

## Metasound::Editor::FGraphBuilder::SynchronizeGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 209 · prototype

```
bool Metasound::Editor::FGraphBuilder::SynchronizeGraph(FMetaSoundFrontendDocumentBuilder & InBuilder,UMetasoundEditorGraph & OutGraph,bool bSkipIfModifyContextUnchanged=true)
```

[Разбор связанной реализации](symbols-0678.md#sym-677617)

Комментарий исходника

```
Adds and removes nodes, pins and connections so that the UEdGraph of the MetaSound matches the
FMetasoundFrontendDocument model. Validates the graph (and those referenced recursively).

@param InBuilder - Builder to synchronize ed graph with.
@param OutGraph - Graph to mutate to conform to provided builder's selected build graph
@param bSkipIfModifyContextUnchanged - If true, recursively checks deprecated document modification for builder's document and all referenced documents, and skips EdGraph synchronization if no modifications are logged.
@return whether or not EditorGraph synchronization was performed.
```

<a id="sym-677681"></a>

## Metasound::Editor::FGraphBuilder::SynchronizeNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 212 · prototype

```
void Metasound::Editor::FGraphBuilder::SynchronizeNodes(const FMetaSoundFrontendDocumentBuilder & InBuilder,UMetasoundEditorGraph & OutGraph)
```

[Разбор связанной реализации](symbols-0678.md#sym-677619)

Комментарий исходника

```
Synchronizes editor nodes with frontend nodes, removing editor nodes that are not represented in the frontend, and adding editor nodes to represent missing frontend nodes.
```

<a id="sym-677682"></a>

## Metasound::Editor::FGraphBuilder::SynchronizeOutputNodes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 217 · prototype

```
bool Metasound::Editor::FGraphBuilder::SynchronizeOutputNodes(const FMetaSoundFrontendDocumentBuilder & InBuilder,UMetasoundEditorGraph & OutGraph)
```

[Разбор связанной реализации](symbols-0678.md#sym-677618)

Комментарий исходника

```
Synchronizes and reports to log whether or not an output node's associated FrontendNode ID has changed and therefore been updated through node versioning.

@return True if the UMetasoundEditorGraphNode was altered. False otherwise.
```

<a id="sym-677683"></a>

## Metasound::Editor::FGraphBuilder::SynchronizeNodePins

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 222 · prototype

```
bool Metasound::Editor::FGraphBuilder::SynchronizeNodePins(const FMetaSoundFrontendDocumentBuilder & InBuilder,UMetasoundEditorGraphNode & InEditorNode,const FMetasoundFrontendNode & InNode,const FMetasoundFrontendClass & InClass,bool bRemoveUnusedPins=true)
```

[Разбор связанной реализации](symbols-0678.md#sym-677621)

Комментарий исходника

```
Adds and removes pins so that the UMetasoundEditorGraphNode matches the InNode.

@return True if the UMetasoundEditorGraphNode was altered. False otherwise.
```

<a id="sym-677684"></a>

## Metasound::Editor::FGraphBuilder::SynchronizeComments

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 229 · prototype

```
bool Metasound::Editor::FGraphBuilder::SynchronizeComments(const FMetaSoundFrontendDocumentBuilder & InBuilder,UMetasoundEditorGraph & OutGraph)
```

[Разбор связанной реализации](symbols-0678.md#sym-677610)

<a id="sym-677685"></a>

## Metasound::Editor::FGraphBuilder::SynchronizeConnections

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 235 · prototype

```
bool Metasound::Editor::FGraphBuilder::SynchronizeConnections(const FMetaSoundFrontendDocumentBuilder & InBuilder,UMetasoundEditorGraph & OutGraph)
```

[Разбор связанной реализации](symbols-0678.md#sym-677613)

Комментарий исходника

```
Adds and removes connections so that the UEdGraph of the MetaSound has the same
connections as the FMetasoundFrontendDocument graph.

@return True if the UEdGraph was altered. False otherwise.
```

<a id="sym-677686"></a>

## Metasound::Editor::FGraphBuilder::SynchronizePinLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 238 · prototype

```
bool Metasound::Editor::FGraphBuilder::SynchronizePinLiteral(const FMetaSoundFrontendDocumentBuilder & InBuilder,UEdGraphPin & InPin)
```

[Разбор связанной реализации](symbols-0678.md#sym-677627)

Комментарий исходника

```
Synchronizes literal for a given input with the EdGraph's pin value.
```

<a id="sym-677687"></a>

## Metasound::Editor::FGraphBuilder::SynchronizePinType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 241 · prototype

```
bool Metasound::Editor::FGraphBuilder::SynchronizePinType(const IMetasoundEditorModule & InEditorModule,UEdGraphPin & InPin,const FName InDataType)
```

[Разбор связанной реализации](symbols-0678.md#sym-677609)

Комментарий исходника

```
Synchronizes pin type for a given pin with that registered with the MetaSound editor module provided.
```

<a id="sym-677688"></a>

## Metasound::Editor::FGraphBuilder::SynchronizeGraphMembers

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 246 · prototype

```
bool Metasound::Editor::FGraphBuilder::SynchronizeGraphMembers(const FMetaSoundFrontendDocumentBuilder & InBuilder,UMetasoundEditorGraph & OutGraph)
```

[Разбор связанной реализации](symbols-0678.md#sym-677630)

Комментарий исходника

```
Synchronizes inputs, variables, and outputs for the given MetaSound.

@return True if the UEdGraph was altered. False otherwise.
```

<a id="sym-677689"></a>

## Metasound::Editor::FGraphBuilder::DepthFirstTraversal

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 259 · prototype

```
void Metasound::Editor::FGraphBuilder::DepthFirstTraversal(UEdGraphNode * InInitialNode,FDepthFirstVisitFunction InVisitFunction)
```

[Разбор связанной реализации](symbols-0678.md#sym-677605)

Комментарий исходника

```
Traverse depth first starting at the InInitialNode and calling the InVisitFunction
for each node.

This implementation avoids recursive function calls to support deep
graphs.
```

<a id="sym-677690"></a>

## Metasound::Editor::FGraphBuilder::AddPinToNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 263 · prototype

```
UEdGraphPin * Metasound::Editor::FGraphBuilder::AddPinToNode(const IMetasoundEditorModule & EditorModule,const FMetaSoundFrontendDocumentBuilder & InBuilder,UMetasoundEditorGraphNode & InEditorNode,const FMetasoundFrontendClass & InClass,const FMetasoundFrontendNode & InNode,const FMetasoundFrontendVertex & InVertex,EEdGraphPinDirection Direction)
```

[Разбор связанной реализации](symbols-0678.md#sym-677606)

Комментарий исходника

```
Adds an input or output UEdGraphPin to a UMetasoundEditorGraphNode
```

<a id="sym-677691"></a>

## Metasound::Editor::FGraphBuilder::IsMatchingInputAndPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 273 · prototype

```
bool Metasound::Editor::FGraphBuilder::IsMatchingInputAndPin(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FMetasoundFrontendVertex & InVertex,const UEdGraphPin & InEditorPin)
```

[Разбор связанной реализации](symbols-0678.md#sym-677603)

Комментарий исходника

```
Returns true if the given input vertex and UEdGraphPin match each other.
```

<a id="sym-677692"></a>

## Metasound::Editor::FGraphBuilder::IsMatchingOutputAndPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphBuilder.h, строка 276 · prototype

```
bool Metasound::Editor::FGraphBuilder::IsMatchingOutputAndPin(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FMetasoundFrontendVertex & InVertex,const UEdGraphPin & InEditorPin)
```

[Разбор связанной реализации](symbols-0678.md#sym-677604)

Комментарий исходника

```
Returns true if the given output vertex and UEdGraphPin match each other.
```

<a id="sym-677693"></a>

## UMetasoundEditorGraphCommentNode::GetAssetChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphCommentNode.cpp, строка 22 · function

```
FMetasoundAssetBase & UMetasoundEditorGraphCommentNode::GetAssetChecked()
```

Границы Ctags · строки 22–33

```
24 Объявляет — using namespace Metasound;
25 Объявляет — using namespace Metasound::Frontend;
27 Объявляет — UObject* Outermost = GetOutermostObject();
28 Вызывает check(Outermost)
30 Объявляет — FMetasoundAssetBase* MetaSound = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(Outermost);
31 Вызывает check(MetaSound)
32 Возвращает *MetaSound
```

<a id="sym-677694"></a>

## UMetasoundEditorGraphCommentNode::CanUserDeleteNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphCommentNode.cpp, строка 35 · function

```
bool UMetasoundEditorGraphCommentNode::CanUserDeleteNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–38

```
37 Возвращает true
```

<a id="sym-677695"></a>

## UMetasoundEditorGraphCommentNode::ConvertToFrontendComment

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphCommentNode.cpp, строка 40 · function

```
void UMetasoundEditorGraphCommentNode::ConvertToFrontendComment(const UEdGraphNode_Comment & InEdNode,FMetaSoundFrontendGraphComment & OutComment)
```

AST · строки 40–50

```
42 Записывает в OutComment.bColorBubble значение InEdNode.bColorCommentBubble != 0
43 Записывает в OutComment.Color значение InEdNode.CommentColor
44 Записывает в OutComment.Comment значение InEdNode.NodeComment
45 Записывает в OutComment.Depth значение InEdNode.CommentDepth
46 Записывает в OutComment.FontSize значение InEdNode.FontSize
47 Записывает в OutComment.MoveMode значение InEdNode.MoveMode == ECommentBoxMode::GroupMovement ? EMetaSoundFrontendGraphCommentMoveMode::GroupMovement : EMetaSoundFrontendGraphCommentMoveMode::NoGroupMovement
48 Записывает в OutComment.Position значение FIntVector2(InEdNode.NodePosX, InEdNode.NodePosY)
49 Записывает в OutComment.Size значение FIntVector2(InEdNode.NodeWidth, InEdNode.NodeHeight)
```

<a id="sym-677696"></a>

## UMetasoundEditorGraphCommentNode::ConvertFromFrontendComment

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphCommentNode.cpp, строка 52 · function

```
void UMetasoundEditorGraphCommentNode::ConvertFromFrontendComment(const FMetaSoundFrontendGraphComment & InComment,UEdGraphNode_Comment & OutEdNode)
```

AST · строки 52–64

```
54 Записывает в OutEdNode.bColorCommentBubble значение (uint32)InComment.bColorBubble
55 Записывает в OutEdNode.CommentColor значение InComment.Color
56 Записывает в OutEdNode.NodeComment значение InComment.Comment
57 Записывает в OutEdNode.CommentDepth значение InComment.Depth
58 Записывает в OutEdNode.FontSize значение InComment.FontSize
59 Записывает в OutEdNode.MoveMode значение InComment.MoveMode == EMetaSoundFrontendGraphCommentMoveMode::GroupMovement ? ECommentBoxMode::GroupMovement : ECommentBoxMode::NoGroupMovement
60 Записывает в OutEdNode.NodePosX значение InComment.Position.X
61 Записывает в OutEdNode.NodePosY значение InComment.Position.Y
62 Записывает в OutEdNode.NodeWidth значение InComment.Size.X
63 Записывает в OutEdNode.NodeHeight значение InComment.Size.Y
```

<a id="sym-677697"></a>

## UMetasoundEditorGraphCommentNode::PostEditChangeProperty

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphCommentNode.cpp, строка 66 · function

```
void UMetasoundEditorGraphCommentNode::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 66–76

```
68 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
70 Объявляет — FMetaSoundFrontendGraphComment Comment;
71 Вызывает ConvertToFrontendComment(*this, Comment)
72 Если (FMetaSoundFrontendGraphComment* FrontendComment = GetBuilderChecked().FindGraphComment(CommentID))
74   Записывает в *FrontendComment значение MoveTemp(Comment)
```

<a id="sym-677698"></a>

## UMetasoundEditorGraphCommentNode::ResizeNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphCommentNode.cpp, строка 78 · function

```
void UMetasoundEditorGraphCommentNode::ResizeNode(const FVector2f & NewSize)
```

AST · строки 78–88

```
80 Объявляет — using namespace Metasound::Engine;
82 Вызывает Super::ResizeNode(NewSize)
83 Если (bCanResizeNode)
86   Вызывает UpdateFrontendNodeLocation()
```

<a id="sym-677699"></a>

## UMetasoundEditorGraphCommentNode::GetBuilderChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphCommentNode.cpp, строка 90 · function

```
UMetaSoundBuilderBase & UMetasoundEditorGraphCommentNode::GetBuilderChecked() const
```

Границы Ctags · строки 90–94

```
92 Объявляет — UMetasoundEditorGraph* EdGraph = CastChecked<UMetasoundEditorGraph>(GetGraph());
93 Возвращает EdGraph->GetBuilderChecked()
```

<a id="sym-677700"></a>

## UMetasoundEditorGraphCommentNode::GetCommentID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphCommentNode.cpp, строка 96 · function

```
FGuid UMetasoundEditorGraphCommentNode::GetCommentID() const
```

AST · строки 96–99

```
98 Возвращает CommentID
```

<a id="sym-677701"></a>

## UMetasoundEditorGraphCommentNode::GetMetasoundChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphCommentNode.cpp, строка 101 · function

```
UObject & UMetasoundEditorGraphCommentNode::GetMetasoundChecked() const
```

Границы Ctags · строки 101–105

```
103 Объявляет — UMetasoundEditorGraph* EdGraph = CastChecked<UMetasoundEditorGraph>(GetGraph());
104 Возвращает EdGraph->GetMetasoundChecked()
```

<a id="sym-677702"></a>

## UMetasoundEditorGraphCommentNode::RemoveFromDocument

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphCommentNode.cpp, строка 107 · function

```
bool UMetasoundEditorGraphCommentNode::RemoveFromDocument() const
```

AST · строки 107–110

```
109 Возвращает GetBuilderChecked().RemoveGraphComment(CommentID)
```

<a id="sym-677703"></a>

## UMetasoundEditorGraphCommentNode::SetBounds

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphCommentNode.cpp, строка 112 · function

```
void UMetasoundEditorGraphCommentNode::SetBounds(const class FSlateRect & Rect)
```

AST · строки 112–116

```
114 Вызывает Super::SetBounds(Rect)
115 Вызывает UpdateFrontendNodeLocation()
```

<a id="sym-677704"></a>

## UMetasoundEditorGraphCommentNode::SetCommentID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphCommentNode.cpp, строка 118 · function

```
void UMetasoundEditorGraphCommentNode::SetCommentID(const FGuid & InGuid)
```

Выполняет присваивание CommentID из InGuid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 118–121

```
120 Записывает в CommentID значение InGuid
```

<a id="sym-677705"></a>

## UMetasoundEditorGraphCommentNode::OnRenameNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphCommentNode.cpp, строка 123 · function

```
void UMetasoundEditorGraphCommentNode::OnRenameNode(const FString & NewName)
```

AST · строки 123–129

```
125 Вызывает Super::OnRenameNode(NewName)
127 Объявляет — UMetaSoundBuilderBase& Builder = GetBuilderChecked();
128 Записывает в Builder.FindOrAddGraphComment(CommentID).Comment значение NewName
```

<a id="sym-677706"></a>

## UMetasoundEditorGraphCommentNode::UpdateFrontendNodeLocation

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphCommentNode.cpp, строка 131 · function

```
void UMetasoundEditorGraphCommentNode::UpdateFrontendNodeLocation()
```

AST · строки 131–137

```
133 Объявляет — using namespace Metasound::Frontend;
134 Объявляет — FMetaSoundFrontendGraphComment& FrontendComment = GetBuilderChecked().FindOrAddGraphComment(CommentID);
135 Записывает в FrontendComment.Position значение FIntVector2(NodePosX, NodePosY)
136 Записывает в FrontendComment.Size значение FIntVector2(NodeWidth, NodeHeight)
```

<a id="sym-677707"></a>

## Metasound::Editor::DrawingPolicyPrivate::DrawDebugConnection

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.cpp, строка 40 · function

```
void Metasound::Editor::DrawingPolicyPrivate::DrawDebugConnection(FSlateWindowElementList & InDrawElementsList,uint32 InLayerId,const FDrawConnectionData & InDrawConnectionData)
```

AST · строки 40–58

```
42 Объявляет — const FVector2f& TL = InDrawConnectionData.Bounds.Min;
43 Объявляет — const FVector2f& BR = InDrawConnectionData.Bounds.Max;
44 Объявляет — const FVector2f TR = FVector2f(InDrawConnectionData.Bounds.Max.X, InDrawConnectionData.Bounds.Min.Y);
45 Объявляет — const FVector2f BL = FVector2f(InDrawConnectionData.Bounds.Min.X, InDrawConnectionData.Bounds.Max.Y);
47 Объявляет — auto DrawSpaceLine = [&](const FVector2f& Point1, const FVector2f& Point2, const FLinearColor& InColor) { const FVector2f FakeTangent = (Point2 - Point1).GetSafeNormal(); FSlateDrawElement::MakeDrawSpaceSpline(InDrawElementsList, InLayerId, Point1, FakeTangent, Point2, FakeTangent, 1.0f, ESlateDrawEffect::None); };
53 Объявляет — const FLinearColor BoundsWireColor = InDrawConnectionData.bCloseToSpline ? FLinearColor::Green : FLinearColor::White;
54 Вызывает DrawSpaceLine(TL, TR, BoundsWireColor)
55 Вызывает DrawSpaceLine(TR, BR, BoundsWireColor)
56 Вызывает DrawSpaceLine(BR, BL, BoundsWireColor)
57 Вызывает DrawSpaceLine(BL, TL, BoundsWireColor)
```

<a id="sym-677708"></a>

## Metasound::Editor::DrawingPolicyPrivate::DrawDebugConnection::__anonbdbc5d5e0102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.cpp, строка 48 · function

```
Metasound::Editor::DrawingPolicyPrivate::DrawDebugConnection::__anonbdbc5d5e0102(const FVector2f& Point1, const FVector2f& Point2, const FLinearColor& InColor)
```

Лямбда AST · строки 48–51

```
47 Захват лямбды — [&]
49 Объявляет — const FVector2f FakeTangent = (Point2 - Point1).GetSafeNormal();
50 Вызывает FSlateDrawElement::MakeDrawSpaceSpline(InDrawElementsList, InLayerId, Point1, FakeTangent, Point2, FakeTangent, 1.0f, ESlateDrawEffect::None)
```

<a id="sym-677709"></a>

## Metasound::Editor::DrawingPolicyPrivate::DetermineWiringStyle_Envelope

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.cpp, строка 83 · function

```
void Metasound::Editor::DrawingPolicyPrivate::DetermineWiringStyle_Envelope(bool bIsPlaying,FGraphConnectionManager & ConnectionManager,const FGuid & NodeID,FName OutputName,UEdGraphPin * InputPin,FConnectionParams & OutParams)
```

AST · строки 83–101

```
85 Объявляет — using namespace Frontend;
87 Записывает в OutParams.bDrawBubbles значение false
89 Если (bIsPlaying)
91   Записывает в OutParams.bDrawBubbles значение ConnectionManager.IsTracked(NodeID, OutputName, TAnalyzerType::GetAnalyzerName())
92   Если (OutParams.bDrawBubbles)
94     Объявляет — const float WindowValue = ConnectionManager.UpdateValueWindow<TAnalyzerType>(NodeID, OutputName);
95     Записывает в OutParams.WireThickness значение FMath::Clamp(WindowValue, 0.0f, 1.0f)
96     Объявляет — FLinearColor HSV = OutParams.WireColor.LinearRGBToHSV();
97     Записывает в HSV.G значение FMath::Lerp(HSV.G, 1.0f, WindowValue)
98     Записывает в OutParams.WireColor значение HSV.HSVToLinearRGB()
```

<a id="sym-677710"></a>

## Metasound::Editor::DrawingPolicyPrivate::DrawConnectionSpline_Numeric

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.cpp, строка 104 · function

```
void Metasound::Editor::DrawingPolicyPrivate::DrawConnectionSpline_Numeric(FGraphConnectionDrawingPolicy & InDrawingPolicy,const FEditor & InEditor,int32 InLayerId,const FDrawConnectionData & InData,TNumericType InDefaultValue)
```

AST · строки 104–160

```
106 Если (!InData.OutputVertex || !InData.OutputNode)
108   Завершает вызов без значения
111 Объявляет — TNumericType Value = InDefaultValue;
112 Вызывает InEditor.GetConnectionManager().GetValue(InData.OutputNode->GetID(), InData.OutputVertex->Name, Value)
114 Объявляет — FLinearColor InnerColor = Frontend::DisplayStyle::EdgeAnimation::DefaultColor;
116 Если (!InData.EdgeStyle || InData.EdgeStyle->LiteralColorPairs.IsEmpty())
118   Вызывает InDrawingPolicy.DrawConnectionSpline(InLayerId, InData)
119   Завершает вызов без значения
122 Цикл — for (int32 i = 0; i < InData.EdgeStyle->LiteralColorPairs.Num() - 1; ++i)
124   Объявляет — const FMetasoundFrontendEdgeStyleLiteralColorPair& PairA = InData.EdgeStyle->LiteralColorPairs[i];
126   Объявляет — float ValueFloat = static_cast<float>(Value);
127   Объявляет — TNumericType ValueA = InDefaultValue;
128   Если (PairA.Value.TryGet(ValueA))
130     Объявляет — const float ValueAFloat = static_cast<float>(ValueA);
131     Если (ValueFloat > ValueAFloat)
133       Объявляет — const FMetasoundFrontendEdgeStyleLiteralColorPair& PairB = InData.EdgeStyle->LiteralColorPairs[i + 1];
134       Объявляет — TNumericType ValueB = InDefaultValue;
135       Если (PairB.Value.TryGet(ValueB))
137         Объявляет — float Denom = static_cast<float>(ValueB) - ValueAFloat;
138         Если (FMath::IsNearlyZero(Denom))
140           Записывает в Denom значение SMALL_NUMBER
142         Объявляет — const float Alpha = (ValueFloat - ValueAFloat) / Denom;
143         Записывает в InnerColor значение PairA.Color + FMath::Clamp(Alpha, 0.0f, 1.0f) * (PairB.Color - PairA.Color)
145       Выходит из ближайшего цикла или switch — break;
149   Записывает в InnerColor значение PairA.Color
153 Вызывает InDrawingPolicy.DrawSpline(InData)
156 Объявляет — FDrawConnectionData InnerSplineData = InData;
157 Обновляет InnerSplineData.Params.WireThickness операцией *= с 0.6666f
158 Записывает в InnerSplineData.Params.WireColor значение InnerColor
159 Вызывает InDrawingPolicy.DrawAnimatedSpline(InnerSplineData)
```

<a id="sym-677711"></a>

## Metasound::Editor::FDrawConnectionData::FDrawConnectionData

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.cpp, строка 163 · function

```
Metasound::Editor::FDrawConnectionData::FDrawConnectionData(const UE::Slate::FDeprecateVector2DParameter & InStart,const UE::Slate::FDeprecateVector2DParameter & InEnd,const FEditor & Editor,const UE::Slate::FDeprecateVector2DParameter & InSplineTangent,const FConnectionParams & InParams,const UGraphEditorSettings & InSettings,const UE::Slate::FDeprecateVector2DParameter & InMousePosition)
```

AST · строки 163–232

```
164 Инициализирует — : P0(InStart) , P0Tangent(InParams.StartDirection == EGPD_Output ? UE::Slate::CastToVector2f(InSplineTangent) : UE::Slate::CastToVector2f(-InSplineTangent)) , P1(InEnd) , P1Tangent(InParams.EndDirection == EGPD_Input ? UE::Slate::CastToVector2f(InSplineTangent) : UE::Slate::CastToVector2f(-InSplineTangent)) , Params(InParams)
170 Если (Params.AssociatedPin1)
172   Записывает в OutputPin значение Params.AssociatedPin1->Direction == EGPD_Output ? Params.AssociatedPin1 : Params.AssociatedPin2
177 Объявляет — constexpr float MaximumTangentContribution = 4.0f / 27.0f;
178 Записывает в Bounds значение FBox2f(ForceInit)
180 Обновляет Bounds операцией += с P0
181 Обновляет Bounds операцией += с P0 + MaximumTangentContribution * P0Tangent
182 Обновляет Bounds операцией += с P1
183 Обновляет Bounds операцией += с P1 - MaximumTangentContribution * P1Tangent
185 Если (InSettings.bTreatSplinesLikePins)
187   Записывает в QueryDistanceTriggerThresholdSquared значение FMath::Square(InSettings.SplineHoverTolerance + Params.WireThickness * 0.5f)
188   Записывает в QueryDistanceForCloseSquared значение FMath::Square(FMath::Sqrt(QueryDistanceTriggerThresholdSquared) + InSettings.SplineCloseTolerance)
189   Записывает в bCloseToSpline значение Bounds.ComputeSquaredDistanceToPoint(InMousePosition) < QueryDistanceForCloseSquared
192 Записывает в ClosestPoint значение FVector2f(ForceInit)
193 Если (InSettings.bTreatSplinesLikePins)
195   Если (bCloseToSpline)
197     Объявляет — const int32 NumStepsToTest = 16;
198     Объявляет — const float StepInterval = 1.0f / (float)NumStepsToTest;
199     Объявляет — FVector2f Point1 = FMath::CubicInterp(P0, P0Tangent, P1, P1Tangent, 0.0f);
200     Цикл — for (float TestAlpha = 0.0f; TestAlpha < 1.0f; TestAlpha += StepInterval)
202       Объявляет — const FVector2f Point2 = FMath::CubicInterp(P0, P0Tangent, P1, P1Tangent, TestAlpha + StepInterval);
204       Объявляет — const FVector2f ClosestPointToSegment = FMath::ClosestPointOnSegment2D(InMousePosition, Point1, Point2);
205       Объявляет — const float DistanceSquared = (InMousePosition - ClosestPointToSegment).SizeSquared();
207       Если (DistanceSquared < ClosestDistanceSquared)
209         Записывает в ClosestDistanceSquared значение DistanceSquared
210         Записывает в ClosestPoint значение ClosestPointToSegment
213       Записывает в Point1 значение Point2
218 Если (const FMetaSoundFrontendDocumentBuilder* Builder = Editor.GetFrontendBuilder())
220   Если (ensure(Builder->IsValid()))
222     Если (const UEdGraphPin* ReroutePin = FGraphBuilder::FindReroutedOutputPin(OutputPin))
224       Записывает в OutputVertex значение FGraphBuilder::GetPinVertex(*Builder, ReroutePin, &OutputNode)
225       Если (OutputVertex && OutputNode)
227         Записывает в EdgeStyle значение Builder->FindConstEdgeStyle(OutputNode->GetID(), OutputVertex->Name)
```

<a id="sym-677712"></a>

## Metasound::Editor::FDrawConnectionData::UpdateSplineOverlap

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.cpp, строка 234 · function

```
void Metasound::Editor::FDrawConnectionData::UpdateSplineOverlap(FGraphSplineOverlapResult & OutResult) const
```

AST · строки 234–255

```
236 Если (!bCloseToSpline)
238   Завершает вызов без значения
241 Если (ClosestDistanceSquared < QueryDistanceTriggerThresholdSquared)
243   Если (ClosestDistanceSquared < OutResult.GetDistanceSquared())
245     Объявляет — const float SquaredDistToPin1 = Params.AssociatedPin1 ? (P0 - ClosestPoint).SizeSquared() : TNumericLimits<float>::Max();
246     Объявляет — const float SquaredDistToPin2 = Params.AssociatedPin2 ? (P1 - ClosestPoint).SizeSquared() : TNumericLimits<float>::Max();
248     Записывает в OutResult значение FGraphSplineOverlapResult(Params.AssociatedPin1, Params.AssociatedPin2, ClosestDistanceSquared, SquaredDistToPin1, SquaredDistToPin2, bCloseToSpline)
251 Иначе
251   Если (ClosestDistanceSquared < QueryDistanceForCloseSquared)
253     Вызывает OutResult.SetCloseToSpline(bCloseToSpline)
```

<a id="sym-677713"></a>

## Metasound::Editor::FGraphConnectionDrawingPolicyFactory::CreateConnectionPolicy

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.cpp, строка 257 · function

```
FConnectionDrawingPolicy * Metasound::Editor::FGraphConnectionDrawingPolicyFactory::CreateConnectionPolicy(const UEdGraphSchema * Schema,int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj) const
```

AST · строки 257–272

```
266 Если (Schema->IsA(UMetasoundEditorGraphSchema::StaticClass()))
268   Возвращает new FGraphConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, ZoomFactor, InClippingRect, InDrawElements, InGraphObj)
271 Возвращает nullptr
```

<a id="sym-677714"></a>

## Metasound::Editor::FGraphConnectionDrawingPolicy::FGraphConnectionDrawingPolicy

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.cpp, строка 274 · function

```
Metasound::Editor::FGraphConnectionDrawingPolicy::FGraphConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj)
```

AST · строки 274–294

```
275 Инициализирует — : FConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, InZoomFactor, InClippingRect, InDrawElements) , GraphObj(InGraphObj)
279 Записывает в ArrowImage значение nullptr
280 Записывает в ArrowRadius значение FVector2f::ZeroVector
282 Записывает в WireAnimationLayerID значение (InFrontLayerID + InBackLayerID) / 2
285 Если (const UMetasoundEditorSettings* MetasoundSettings = GetDefault<UMetasoundEditorSettings>())
287   Записывает в AnalyzerSettings значение MetasoundSettings->AnalyzerAnimationSettings
290 Если (GraphObj)
292   Записывает в MetasoundEditor значение FGraphBuilder::GetEditorForGraph(*GraphObj)
```

<a id="sym-677715"></a>

## Metasound::Editor::FGraphConnectionDrawingPolicy::ScaleEnvelopeWireThickness

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.cpp, строка 296 · function

```
void Metasound::Editor::FGraphConnectionDrawingPolicy::ScaleEnvelopeWireThickness(FConnectionParams & OutParams) const
```

AST · строки 296–306

```
298 Если (OutParams.bDrawBubbles)
300   Записывает в OutParams.WireThickness значение FMath::Lerp(Settings->TraceReleaseWireThickness * AnalyzerSettings.WireScalarMin, AnalyzerSettings.EnvelopeWireThickness * AnalyzerSettings.WireScalarMax, OutParams.WireThickness)
302 Иначе
304   Записывает в OutParams.WireThickness значение Settings->TraceReleaseWireThickness
```

<a id="sym-677716"></a>

## Metasound::Editor::FGraphConnectionDrawingPolicy::GetEditor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.cpp, строка 308 · function

```
const TSharedPtr<const FEditor> Metasound::Editor::FGraphConnectionDrawingPolicy::GetEditor() const
```

Возвращает результат MetasoundEditor.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–311

```
310 Возвращает MetasoundEditor.Pin()
```

<a id="sym-677717"></a>

## Metasound::Editor::FGraphConnectionDrawingPolicy::GetEditor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.cpp, строка 313 · function

```
TSharedPtr<FEditor> Metasound::Editor::FGraphConnectionDrawingPolicy::GetEditor()
```

Возвращает результат MetasoundEditor.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–316

```
315 Возвращает MetasoundEditor.Pin()
```

<a id="sym-677718"></a>

## Metasound::Editor::FGraphConnectionDrawingPolicy::DetermineWiringStyle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.cpp, строка 318 · function

```
void Metasound::Editor::FGraphConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * InPinA,UEdGraphPin * InPinB,FConnectionParams & OutParams)
```

AST · строки 318–424

```
320 Объявляет — using namespace Frontend;
322 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::Editor::FGraphConnectionDrawingPolicy::DetermineWiringStyle)
324 Объявляет — TSharedPtr<FEditor> EditorPtr = MetasoundEditor.Pin();
325 Если (!EditorPtr)
327   Вызывает FConnectionDrawingPolicy::DetermineWiringStyle(InPinA, InPinB, OutParams)
328   Завершает вызов без значения
331 Объявляет — UEdGraphPin* InputPin = nullptr;
332 Объявляет — UEdGraphPin* OutputPin = nullptr;
333 Если (InPinA && InPinA->Direction == EGPD_Input)
335   Записывает в InputPin значение InPinA
337 Иначе
337   Если (InPinB && InPinB->Direction == EGPD_Input)
339     Записывает в InputPin значение InPinB
342 Если (InPinA && InPinA->Direction == EGPD_Output)
344   Записывает в OutputPin значение InPinA
346 Иначе
346   Если (InPinB && InPinB->Direction == EGPD_Output)
348     Записывает в OutputPin значение InPinB
351 Записывает в OutParams.AssociatedPin1 значение InputPin
352 Записывает в OutParams.AssociatedPin2 значение OutputPin
354 Объявляет — const UEdGraphPin* AnyPin = InputPin ? InputPin : OutputPin;
356 Объявляет — const bool bInputOrphaned = InputPin && InputPin->bOrphanedPin;
357 Объявляет — const bool bOutputOrphaned = OutputPin && OutputPin->bOrphanedPin;
358 Если (bInputOrphaned || bOutputOrphaned)
360   Записывает в OutParams.WireColor значение FLinearColor::Red
362 Иначе
362   Если (AnyPin)
364     Записывает в OutParams.WireColor значение FMetaSoundGraphPanelPinFactory::GetChecked()->GetPinColor(AnyPin->PinType)
367 Объявляет — bool bThicknessSet = false;
368 Если (AnyPin && AnalyzerSettings.bAnimateConnections)
370   Если (const UEdGraphPin* ReroutePin = FGraphBuilder::FindReroutedOutputPin(OutputPin))
372     Если (const FMetaSoundFrontendDocumentBuilder* Builder = EditorPtr->GetFrontendBuilder())
374       Если (ensure(Builder->IsValid()))
376         Объявляет — const FMetasoundFrontendNode* OutputNode = nullptr;
377         Если (const FMetasoundFrontendVertex* OutputVertex = FGraphBuilder::GetPinVertex(*Builder, ReroutePin, &OutputNode))
379           Вызывает check(OutputNode)
380           Объявляет — const bool bIsPlaying = EditorPtr->IsPlaying();
381           Объявляет — const FGuid& NodeID = OutputNode->GetID();
382           Если (AnyPin->PinType.PinCategory == FMetaSoundGraphPanelPinFactory::PinCategoryTrigger)
384             Объявляет — FGraphConnectionManager& ConnectionManager = EditorPtr->GetConnectionManager();
385             Вызывает DrawingPolicyPrivate::DetermineWiringStyle_Envelope<FVertexAnalyzerTriggerDensity>(bIsPlaying, ConnectionManager, NodeID, OutputVertex->Name, InputPin, OutParams)
386             Вызывает ScaleEnvelopeWireThickness(OutParams)
387             Записывает в bThicknessSet значение true
389           Иначе
389             Если (AnyPin->PinType.PinCategory == FMetaSoundGraphPanelPinFactory::PinCategoryAudio)
391               Объявляет — FGraphConnectionManager& ConnectionManager = EditorPtr->GetConnectionManager();
392               Вызывает DrawingPolicyPrivate::DetermineWiringStyle_Envelope<FVertexAnalyzerEnvelopeFollower>(bIsPlaying, ConnectionManager, NodeID, OutputVertex->Name, InputPin, OutParams)
393               Вызывает ScaleEnvelopeWireThickness(OutParams)
394               Записывает в bThicknessSet значение true
396             Иначе
396               Если (FGraphBuilder::CanInspectPin(AnyPin))
398                 Если (const FMetasoundFrontendEdgeStyle* EdgeStyle = Builder->FindConstEdgeStyle(NodeID, OutputVertex->Name))
400                   Если (!EdgeStyle->LiteralColorPairs.IsEmpty())
402                     Записывает в OutParams.WireThickness значение AnalyzerSettings.NumericWireThickness
403                     Записывает в bThicknessSet значение true
413 Если (!bThicknessSet)
415   Записывает в OutParams.WireThickness значение Settings->TraceReleaseWireThickness
418 Объявляет — const bool bDeemphasizeUnhoveredPins = HoveredPins.Num() > 0;
419 Если (bDeemphasizeUnhoveredPins)
421   Объявляет — const bool bIsPlaying = EditorPtr->IsPlaying();
422   Вызывает ApplyHoverDeemphasisMetaSound(OutputPin, InputPin, bIsPlaying, /*inout*/ OutParams.WireThickness, /*inout*/ OutParams.WireColor)
```

<a id="sym-677719"></a>

## Metasound::Editor::FGraphConnectionDrawingPolicy::ApplyHoverDeemphasisMetaSound

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.cpp, строка 426 · function

```
void Metasound::Editor::FGraphConnectionDrawingPolicy::ApplyHoverDeemphasisMetaSound(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,const bool bIsPlaying,float & Thickness,FLinearColor & WireColor)
```

AST · строки 426–452

```
429 Объявляет — const float FadeInBias = 0.75f;
430 Объявляет — const float FadeInPeriod = 0.6f;
431 Объявляет — const float TimeFraction = FMath::SmoothStep(0.0f, FadeInPeriod, (float)(FSlateApplication::Get().GetCurrentTime() - LastHoverTimeEvent - FadeInBias));
433 Объявляет — const float LightFraction = 0.25f;
434 Объявляет — const FLinearColor DarkenedColor(0.0f, 0.0f, 0.0f, 0.5f);
435 Объявляет — const FLinearColor LightenedColor(1.0f, 1.0f, 1.0f, 1.0f);
437 Объявляет — const bool bContainsBoth = HoveredPins.Contains(InputPin) && HoveredPins.Contains(OutputPin);
438 Объявляет — const bool bContainsOutput = HoveredPins.Contains(OutputPin);
439 Объявляет — const bool bEmphasize = bContainsBoth || (bContainsOutput && (InputPin == nullptr));
440 Если (bEmphasize)
442   Если (!bIsPlaying)
444     Записывает в Thickness значение FMath::Lerp(Thickness, Thickness * ((Thickness < 2.5f) ? 3.5f : 2.5f), TimeFraction)
446   Записывает в WireColor значение FMath::Lerp<FLinearColor>(WireColor, LightenedColor, LightFraction * TimeFraction)
448 Иначе
450   Записывает в WireColor значение FMath::Lerp<FLinearColor>(WireColor, DarkenedColor, HoverDeemphasisDarkFraction * TimeFraction)
```

<a id="sym-677720"></a>

## Metasound::Editor::FGraphConnectionDrawingPolicy::DrawConnection

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.cpp, строка 454 · function

```
void Metasound::Editor::FGraphConnectionDrawingPolicy::DrawConnection(int32 LayerId,const FVector2f & Start,const FVector2f & End,const FConnectionParams & Params)
```

AST · строки 454–554

```
456 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::Editor::FGraphConnectionDrawingPolicy::DrawConnection)
458 Объявляет — using namespace Frontend;
460 Объявляет — TSharedPtr<FEditor> EditorPtr = MetasoundEditor.Pin();
461 Если (!EditorPtr)
463   Вызывает FConnectionDrawingPolicy::DrawConnection(LayerId, Start, End, Params)
464   Завершает вызов без значения
467 Если (!GraphObj || !EditorPtr->IsPlaying() || !AnalyzerSettings.bAnimateConnections)
469   Вызывает FConnectionDrawingPolicy::DrawConnection(LayerId, Start, End, Params)
470   Завершает вызов без значения
473 Объявляет — const FDrawConnectionData ConnectionData(Start, End, *EditorPtr, FGraphConnectionDrawingPolicy::ComputeSplineTangent(Start, End), Params, *Settings, AbsoluteMousePosition);
474 Если (Settings->bTreatSplinesLikePins)
476   Ветка препроцессора — #if METASOUND_EDITOR_DEBUG_CONNECTIONS
477     Вызывает DrawingPolicyPrivate::DrawDebugConnection(DrawElementsList, ArrowLayerID, ConnectionData)
480   Вызывает ConnectionData.UpdateSplineOverlap(SplineOverlapResult)
484 Если (Params.bDrawBubbles || MidpointImage)
487   Объявляет — FInterpCurve<float> SplineReparamTable;
488   Объявляет — const float SplineLength = MakeSplineReparamTable(ConnectionData.P0, ConnectionData.P0Tangent, ConnectionData.P1, ConnectionData.P1Tangent, SplineReparamTable);
491   Если (Params.bDrawBubbles)
493     Объявляет — const float AppTime = FPlatformTime::Seconds() - GStartTime;
494     Объявляет — FDrawConnectionSignalData SignalParams = { AppTime, LayerId, SplineReparamTable, SplineLength, ConnectionData };
496     Объявляет — FName DataType;
497     Если (const FMetasoundFrontendVertex* OutputVertex = SignalParams.ConnectionData.OutputVertex)
499       Записывает в DataType значение OutputVertex->TypeName
502     Если (DataType == GetMetasoundDataTypeName<FAudioBuffer>())
504       Записывает в SignalParams.SpacingFactor значение DrawingPolicyPrivate::EnvelopeConnectionSpacingCVar
505       Записывает в SignalParams.SpeedFactor значение AnalyzerSettings.EnvelopeSpeed * DrawingPolicyPrivate::EnvelopeConnectionSpeedCVar
506       Объявляет — const FName AnalyzerName = Frontend::FVertexAnalyzerEnvelopeFollower::GetAnalyzerName();
507       Вызывает DrawConnectionSignal_Envelope(SignalParams, AnalyzerName)
509     Иначе
509       Если (DataType == GetMetasoundDataTypeName<FTrigger>())
511         Записывает в SignalParams.SpacingFactor значение DrawingPolicyPrivate::EnvelopeConnectionSpacingCVar
512         Записывает в SignalParams.SpeedFactor значение AnalyzerSettings.EnvelopeSpeed * DrawingPolicyPrivate::EnvelopeConnectionSpeedCVar
513         Объявляет — const FName AnalyzerName = Frontend::FVertexAnalyzerTriggerDensity::GetAnalyzerName();
514         Вызывает DrawConnectionSignal_Envelope(SignalParams, AnalyzerName)
516       Иначе
518         Вызывает DrawConnectionSignal(SignalParams)
522   Если (MidpointImage)
524     Вызывает DrawConnection_MidpointImage(LayerId, SplineReparamTable, SplineLength, ConnectionData)
526   Завершает вызов без значения
530 Если (ConnectionData.OutputVertex && MetasoundEditor.IsValid())
532   Объявляет — const FName DataType = ConnectionData.OutputVertex->TypeName;
533   Если (DataType == GetMetasoundDataTypeName<float>())
535     Вызывает DrawingPolicyPrivate::DrawConnectionSpline_Numeric<float>(*this, *EditorPtr, LayerId, ConnectionData, 0.0f)
537   Иначе
537     Если (DataType == GetMetasoundDataTypeName<int32>())
539       Вызывает DrawingPolicyPrivate::DrawConnectionSpline_Numeric<int32>(*this, *EditorPtr, LayerId, ConnectionData, 0)
541     Иначе
541       Если (DataType == GetMetasoundDataTypeName<bool>())
543         Вызывает DrawingPolicyPrivate::DrawConnectionSpline_Numeric<bool>(*this, *EditorPtr, LayerId, ConnectionData, 0)
545       Иначе
547         Вызывает DrawConnectionSpline(LayerId, ConnectionData)
550 Иначе
552   Вызывает DrawConnectionSpline(LayerId, ConnectionData)
```

<a id="sym-677721"></a>

## Metasound::Editor::FGraphConnectionDrawingPolicy::DrawConnection_MidpointImage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.cpp, строка 556 · function

```
void Metasound::Editor::FGraphConnectionDrawingPolicy::DrawConnection_MidpointImage(int32 InLayerId,const FInterpCurve<float> & InSplineReparamTable,float InSplineLength,const FDrawConnectionData & InData)
```

AST · строки 556–584

```
558 Вызывает check(MidpointImage)
561 Объявляет — const float MidpointAlpha = InSplineReparamTable.Eval(InSplineLength * 0.5f, 0.f);
562 Объявляет — const FVector2f Midpoint = FMath::CubicInterp(InData.P0, InData.P0Tangent, InData.P1, InData.P1Tangent, MidpointAlpha);
565 Объявляет — const FVector2f MidpointPlusE = FMath::CubicInterp(InData.P0, InData.P0Tangent, InData.P1, InData.P1Tangent, MidpointAlpha + KINDA_SMALL_NUMBER);
566 Объявляет — const FVector2f MidpointMinusE = FMath::CubicInterp(InData.P0, InData.P0Tangent, InData.P1, InData.P1Tangent, MidpointAlpha - KINDA_SMALL_NUMBER);
567 Объявляет — const FVector2f SlopeUnnormalized = MidpointPlusE - MidpointMinusE;
570 Объявляет — const FVector2f MidpointDrawPos = Midpoint - MidpointRadius;
571 Объявляет — const float AngleInRadians = SlopeUnnormalized.IsNearlyZero() ? 0.0f : FMath::Atan2(SlopeUnnormalized.Y, SlopeUnnormalized.X);
573 Вызывает FSlateDrawElement::MakeRotatedBox( DrawElementsList, InLayerId, FPaintGeometry(MidpointDrawPos, MidpointImage->ImageSize * ZoomFactor, ZoomFactor), MidpointImage, ESlateDrawEffect::None, AngleInRadians, TOptional<FVector2f>(), FSlateDrawElement::RelativeToElement, InData.Params.WireColor )
```

<a id="sym-677722"></a>

## Metasound::Editor::FGraphConnectionDrawingPolicy::DrawConnectionSpline

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.cpp, строка 586 · function

```
void Metasound::Editor::FGraphConnectionDrawingPolicy::DrawConnectionSpline(int32 InLayerId,const FDrawConnectionData & InData)
```

Передаёт управление FSlateDrawElement::MakeDrawSpaceSpline с аргументами  DrawElementsList, InLayerId, InData.P0, InData.P0Tangent, InData.P1, InData.P1Tangent, InData.Params.WireThickness, ESlateDrawEffect::None, InData.Params.WireColor . Сам вызов записан как отдельная инструкция.

AST · строки 586–597

```
588 Вызывает FSlateDrawElement::MakeDrawSpaceSpline( DrawElementsList, InLayerId, InData.P0, InData.P0Tangent, InData.P1, InData.P1Tangent, InData.Params.WireThickness, ESlateDrawEffect::None, InData.Params.WireColor )
```

<a id="sym-677723"></a>

## Metasound::Editor::FGraphConnectionDrawingPolicy::DrawConnectionSignal

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.cpp, строка 599 · function

```
void Metasound::Editor::FGraphConnectionDrawingPolicy::DrawConnectionSignal(const FDrawConnectionSignalData & InParams)
```

AST · строки 599–628

```
601 Объявляет — const float BubbleSpacing = InParams.SpacingFactor * ZoomFactor;
602 Объявляет — float BubbleSpeed = InParams.SpeedFactor * ZoomFactor;
604 Объявляет — const FVector2f BubbleSize = BubbleImage->ImageSize * ZoomFactor * 0.2f * InParams.ConnectionData.Params.WireThickness;
606 Объявляет — const float BubbleOffset = FMath::Fmod(InParams.AppTime * BubbleSpeed, BubbleSpacing);
607 Объявляет — const int32 NumBubbles = FMath::CeilToInt(InParams.SplineLength / BubbleSpacing);
609 Цикл — for (int32 i = 0; i < NumBubbles; ++i)
611   Объявляет — const float Distance = (i * BubbleSpacing) + BubbleOffset;
612   Если (Distance < InParams.SplineLength)
614     Объявляет — const float Alpha = InParams.SplineReparamTable.Eval(Distance, 0.f);
615     Объявляет — FVector2f BubblePos = FMath::CubicInterp(InParams.ConnectionData.P0, InParams.ConnectionData.P0Tangent, InParams.ConnectionData.P1, InParams.ConnectionData.P1Tangent, Alpha);
616     Обновляет BubblePos операцией -= с BubbleSize * 0.5f
618     Вызывает FSlateDrawElement::MakeBox( DrawElementsList, InParams.LayerId, FPaintGeometry(BubblePos, BubbleSize, ZoomFactor), BubbleImage, ESlateDrawEffect::None, InParams.ConnectionData.Params.WireColor )
```

<a id="sym-677724"></a>

## Metasound::Editor::FGraphConnectionDrawingPolicy::DrawConnectionSignal_Envelope

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.cpp, строка 630 · function

```
void Metasound::Editor::FGraphConnectionDrawingPolicy::DrawConnectionSignal_Envelope(const FDrawConnectionSignalData & InParams,FName InAnalyzerName)
```

AST · строки 630–790

```
632 Объявляет — using namespace Frontend;
634 Объявляет — TSharedPtr<FEditor> Editor = GetEditor();
635 Если (!Editor)
637   Завершает вызов без значения
640 Объявляет — const float PointSpacing = FMath::Max(1.0f, InParams.SpacingFactor * ZoomFactor);
641 Объявляет — const float PointSize = ZoomFactor * InParams.ConnectionData.Params.WireThickness;
642 Объявляет — const float PointOffset = FMath::Fmod(InParams.AppTime * ZoomFactor, PointSpacing);
643 Объявляет — const int32 NumPoints = FMath::Min(FMath::CeilToInt(InParams.SplineLength / PointSpacing), DrawingPolicyPrivate::EnvelopeConnectionMaxPointsPerConnection);
645 Объявляет — TArray<float> EnvMagnitudes;
646 Вызывает EnvMagnitudes.Init(PointSize, NumPoints)
647 Если (const UMetasoundEditorGraphNode* Node = Cast<UMetasoundEditorGraphNode>(InParams.ConnectionData.OutputPin->GetOwningNode()))
649   Если (const UEdGraph* Graph = Node->GetGraph())
651     Если (MetasoundEditor.IsValid())
653       Объявляет — FConstOutputHandle OutputHandle = FGraphBuilder::FindReroutedConstOutputHandleFromPin(InParams.ConnectionData.OutputPin);
654       Объявляет — const FGuid NodeId = OutputHandle->GetOwningNodeID();
655       Объявляет — FName OutputName = OutputHandle->GetName();
657       Объявляет — const float SpeedFactor = FMath::Clamp(1.0f - InParams.SpeedFactor, 0.0f, 1.0f);
658       Объявляет — const int32 NumTrackedPoints = FMath::Max(1, (int32)(SpeedFactor * NumPoints));
660       Объявляет — FGraphConnectionManager& ConnectionManager = Editor->GetConnectionManager();
661       Если (const FFloatMovingWindow* Window = ConnectionManager.GetValueWindow(NodeId, OutputName, InAnalyzerName))
663         Если (NumTrackedPoints > Window->Num())
665           Вызывает ConnectionManager.TrackValue(NodeId, OutputName, InAnalyzerName, NumTrackedPoints)
668         Объявляет — auto SampleWindowFunction = [&Window, this](TArrayView<float> SampleEnvelope) { switch(AnalyzerSettings.EnvelopeDirection) { case EMetasoundActiveAnalyzerEnvelopeDirection::FromSourceOutput: { for (int32 i = 0; i < SampleEnvelope.Num(); ++i) { const float ClampedScalar = FMath::Clamp(Window->GetValueWrapped(i), 0.0f, 1.0f) * AnalyzerSettings.WireScalarMax; SampleEnvelope[i] *= ClampedScalar; } } break; case EMetasoundActiveAnalyzerEnvelopeDirection::FromDestinationInput: { for (int32 i = 0; i < SampleEnvelope.Num(); ++i) { const float ClampedScalar = FMath::Clamp(Window->GetValueWrapped(SampleEnvelope.Num() - 1 - i), 0.0f, 1.0f) * AnalyzerSettings.WireScalarMax; SampleEnvelope[i] *= ClampedScalar; } } break; default: { checkNoEntry(); } break; } };
700         Если (FMath::IsNearlyEqual(SpeedFactor, 1.0f))
702           Вызывает SampleWindowFunction(EnvMagnitudes)
704         Иначе
706           Объявляет — TArray<float> EnvSampled;
707           Вызывает EnvSampled.Init(PointSize, NumTrackedPoints)
709           Вызывает SampleWindowFunction(EnvSampled)
711           Объявляет — const float StepRatio = ((float)EnvSampled.Num()) / EnvMagnitudes.Num();
712           Цикл — for (int32 i = 0; i < EnvMagnitudes.Num(); ++i)
714             Записывает в EnvMagnitudes[i] значение StepRatio * i
716           Объявляет — constexpr auto InterpMode = WaveTable::FWaveTableSampler::EInterpolationMode::Cubic;
717           Вызывает WaveTable::FWaveTableSampler::Interpolate(EnvSampled, EnvMagnitudes, InterpMode)
720       Иначе
722         Вызывает ConnectionManager.TrackValue(NodeId, OutputName, InAnalyzerName, NumTrackedPoints)
728 Объявляет — TArray<FVector2f> PointsUp;
729 Объявляет — TArray<FVector2f> PointsDown;
730 Объявляет — FVector2f LastPointPos = FVector2f::Zero();
731 Объявляет — FVector2f LastTangent = FVector2f::Zero();
733 Объявляет — auto AddPoint = [&](const float EnvMagnitude, const float Distance) { const float Alpha = InParams.SplineReparamTable.Eval(Distance, 0.f); FVector2f PointPos = FMath::CubicInterp(InParams.ConnectionData.P0, InParams.ConnectionData.P0Tangent, InParams.ConnectionData.P1, InParams.ConnectionData.P1Tangent, Alpha); LastTangent = FVector2f(PointPos.X - LastPointPos.X, PointPos.Y - LastPointPos.Y); const FVector2f Normal = FVector2f(LastTangent.Y, -1.0f * LastTangent.X).GetSafeNormal(); LastPointPos = PointPos; const float HalfEnvMagnitude = EnvMagnitude * 0.5f; const FVector2f Top = { static_cast<float>(PointPos.X - (Normal.X * HalfEnvMagnitude)), static_cast<float>(PointPos.Y - (Normal.Y * HalfEnvMagnitude)) }; const FVector2f Bottom = { static_cast<float>(PointPos.X + (Normal.X * HalfEnvMagnitude)), static_cast<float>(PointPos.Y + (Normal.Y * HalfEnvMagnitude)) }; if (Top.Equals(Bottom)) { PointsUp.Add(Top); PointsDown.Add(Bottom); } else { PointsUp.Add(Top); PointsUp.Add(Bottom); PointsDown.Add(Bottom); PointsDown.Add(Top); } };
760 Цикл — for (int32 i = 0; i < EnvMagnitudes.Num(); ++i)
762   Объявляет — const float Distance = (i * PointSpacing) + PointOffset;
763   Если (Distance < InParams.SplineLength)
765     Вызывает AddPoint(EnvMagnitudes[i], Distance)
769 Объявляет — bool bDrawRemainingSpline = false;
770 Объявляет — const float TermDistance = (EnvMagnitudes.Num() * PointSpacing) + PointOffset;
771 Если (TermDistance < InParams.SplineLength)
773   Вызывает AddPoint(0.0f, TermDistance)
774   Записывает в bDrawRemainingSpline значение true
776 Иначе
778   Вызывает AddPoint(0.0f, InParams.SplineLength)
781 Вызывает FSlateDrawElement::MakeLines(DrawElementsList, InParams.LayerId, FPaintGeometry(), PointsUp, ESlateDrawEffect::None, InParams.ConnectionData.Params.WireColor, true, InParams.ConnectionData.Params.WireThickness)
782 Вызывает FSlateDrawElement::MakeLines(DrawElementsList, InParams.LayerId, FPaintGeometry(), PointsDown, ESlateDrawEffect::None, InParams.ConnectionData.Params.WireColor, true, InParams.ConnectionData.Params.WireThickness)
783 Если (bDrawRemainingSpline)
785   Объявляет — FDrawConnectionData FinalData = InParams.ConnectionData;
786   Записывает в FinalData.P0 значение LastPointPos
787   Записывает в FinalData.P0Tangent значение LastTangent
788   Вызывает DrawSpline(FinalData)
```

<a id="sym-677725"></a>

## Metasound::Editor::FGraphConnectionDrawingPolicy::DrawConnectionSignal_Envelope::__anonbdbc5d5e0202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.cpp, строка 669 · function

```
Metasound::Editor::FGraphConnectionDrawingPolicy::DrawConnectionSignal_Envelope::__anonbdbc5d5e0202(TArrayView<float> SampleEnvelope)
```

Лямбда AST · строки 669–698

```
668 Захват лямбды — [&Window, this]
670 Выбор ветви — switch(AnalyzerSettings.EnvelopeDirection)
672   Ветка EMetasoundActiveAnalyzerEnvelopeDirection::FromSourceOutput
674     Цикл — for (int32 i = 0; i < SampleEnvelope.Num(); ++i)
676       Объявляет — const float ClampedScalar = FMath::Clamp(Window->GetValueWrapped(i), 0.0f, 1.0f) * AnalyzerSettings.WireScalarMax;
677       Обновляет SampleEnvelope[i] операцией *= с ClampedScalar
680     Выходит из ближайшего цикла или switch — break;
682   Ветка EMetasoundActiveAnalyzerEnvelopeDirection::FromDestinationInput
684     Цикл — for (int32 i = 0; i < SampleEnvelope.Num(); ++i)
686       Объявляет — const float ClampedScalar = FMath::Clamp(Window->GetValueWrapped(SampleEnvelope.Num() - 1 - i), 0.0f, 1.0f) * AnalyzerSettings.WireScalarMax;
687       Обновляет SampleEnvelope[i] операцией *= с ClampedScalar
690     Выходит из ближайшего цикла или switch — break;
692   Ветка default
694     Вызывает checkNoEntry()
696     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-677726"></a>

## Metasound::Editor::FGraphConnectionDrawingPolicy::DrawConnectionSignal_Envelope::__anonbdbc5d5e0302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.cpp, строка 734 · function

```
Metasound::Editor::FGraphConnectionDrawingPolicy::DrawConnectionSignal_Envelope::__anonbdbc5d5e0302(const float EnvMagnitude, const float Distance)
```

Лямбда AST · строки 734–758

```
733 Захват лямбды — [&]
735 Объявляет — const float Alpha = InParams.SplineReparamTable.Eval(Distance, 0.f);
736 Объявляет — FVector2f PointPos = FMath::CubicInterp(InParams.ConnectionData.P0, InParams.ConnectionData.P0Tangent, InParams.ConnectionData.P1, InParams.ConnectionData.P1Tangent, Alpha);
738 Записывает в LastTangent значение FVector2f(PointPos.X - LastPointPos.X, PointPos.Y - LastPointPos.Y)
739 Объявляет — const FVector2f Normal = FVector2f(LastTangent.Y, -1.0f * LastTangent.X).GetSafeNormal();
740 Записывает в LastPointPos значение PointPos
742 Объявляет — const float HalfEnvMagnitude = EnvMagnitude * 0.5f;
743 Объявляет — const FVector2f Top = { static_cast<float>(PointPos.X - (Normal.X * HalfEnvMagnitude)), static_cast<float>(PointPos.Y - (Normal.Y * HalfEnvMagnitude)) };
744 Объявляет — const FVector2f Bottom = { static_cast<float>(PointPos.X + (Normal.X * HalfEnvMagnitude)), static_cast<float>(PointPos.Y + (Normal.Y * HalfEnvMagnitude)) };
746 Если (Top.Equals(Bottom))
748   Вызывает PointsUp.Add(Top)
749   Вызывает PointsDown.Add(Bottom)
751 Иначе
753   Вызывает PointsUp.Add(Top)
754   Вызывает PointsUp.Add(Bottom)
755   Вызывает PointsDown.Add(Bottom)
756   Вызывает PointsDown.Add(Top)
```

<a id="sym-677727"></a>

## Metasound::Editor::FGraphConnectionDrawingPolicy::DrawSpline

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.cpp, строка 792 · function

```
void Metasound::Editor::FGraphConnectionDrawingPolicy::DrawSpline(const FDrawConnectionData & InData)
```

Передаёт управление FSlateDrawElement::MakeDrawSpaceSpline с аргументами  DrawElementsList, WireLayerID, InData.P0, InData.P0Tangent, InData.P1, InData.P1Tangent, InData.Params.WireThickness, ESlateDrawEffect::None, InData.Params.WireColor . Сам вызов записан как отдельная инструкция.

AST · строки 792–803

```
794 Вызывает FSlateDrawElement::MakeDrawSpaceSpline( DrawElementsList, WireLayerID, InData.P0, InData.P0Tangent, InData.P1, InData.P1Tangent, InData.Params.WireThickness, ESlateDrawEffect::None, InData.Params.WireColor )
```

<a id="sym-677728"></a>

## Metasound::Editor::FGraphConnectionDrawingPolicy::DrawAnimatedSpline

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.cpp, строка 805 · function

```
void Metasound::Editor::FGraphConnectionDrawingPolicy::DrawAnimatedSpline(const FDrawConnectionData & InData)
```

Передаёт управление FSlateDrawElement::MakeDrawSpaceSpline с аргументами  DrawElementsList, WireAnimationLayerID, InData.P0, InData.P0Tangent, InData.P1, InData.P1Tangent, InData.Params.WireThickness, ESlateDrawEffect::None, InData.Params.WireColor . Сам вызов записан как отдельная инструкция.

AST · строки 805–816

```
807 Вызывает FSlateDrawElement::MakeDrawSpaceSpline( DrawElementsList, WireAnimationLayerID, InData.P0, InData.P0Tangent, InData.P1, InData.P1Tangent, InData.Params.WireThickness, ESlateDrawEffect::None, InData.Params.WireColor )
```

<a id="sym-677729"></a>

## Metasound::Editor::FDrawConnectionData::FDrawConnectionData

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.h, строка 61 · prototype

```
Metasound::Editor::FDrawConnectionData::FDrawConnectionData(const UE::Slate::FDeprecateVector2DParameter & InStart,const UE::Slate::FDeprecateVector2DParameter & InEnd,const FEditor & Editor,const UE::Slate::FDeprecateVector2DParameter & InSplineTangent,const FConnectionParams & InParams,const UGraphEditorSettings & InSettings,const UE::Slate::FDeprecateVector2DParameter & InMousePosition)
```

[Разбор связанной реализации](symbols-0678.md#sym-677711)

<a id="sym-677730"></a>

## Metasound::Editor::FDrawConnectionData::UpdateSplineOverlap

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.h, строка 63 · prototype

```
void Metasound::Editor::FDrawConnectionData::UpdateSplineOverlap(FGraphSplineOverlapResult & OutResult) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677712)

<a id="sym-677731"></a>

## Metasound::Editor::FGraphConnectionDrawingPolicyFactory::~FGraphConnectionDrawingPolicyFactory

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.h, строка 69 · prototype

```
Metasound::Editor::FGraphConnectionDrawingPolicyFactory::~FGraphConnectionDrawingPolicyFactory()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-677732"></a>

## Metasound::Editor::FGraphConnectionDrawingPolicyFactory::CreateConnectionPolicy

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.h, строка 72 · prototype

```
class:FConnectionDrawingPolicy * Metasound::Editor::FGraphConnectionDrawingPolicyFactory::CreateConnectionPolicy(const UEdGraphSchema * Schema,int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677713)

Комментарий исходника

```
FGraphPanelPinConnectionFactory
```

<a id="sym-677733"></a>

## Metasound::Editor::FGraphConnectionDrawingPolicy::FGraphConnectionDrawingPolicy

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.h, строка 112 · prototype

```
Metasound::Editor::FGraphConnectionDrawingPolicy::FGraphConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj)
```

[Разбор связанной реализации](symbols-0678.md#sym-677714)

<a id="sym-677734"></a>

## Metasound::Editor::FGraphConnectionDrawingPolicy::DrawConnection

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.h, строка 115 · prototype

```
void Metasound::Editor::FGraphConnectionDrawingPolicy::DrawConnection(int32 LayerId,const FVector2f & Start,const FVector2f & End,const FConnectionParams & InParams)
```

[Разбор связанной реализации](symbols-0678.md#sym-677720)

Комментарий исходника

```
FConnectionDrawingPolicy interface
```

<a id="sym-677735"></a>

## Metasound::Editor::FGraphConnectionDrawingPolicy::DetermineWiringStyle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.h, строка 116 · prototype

```
void Metasound::Editor::FGraphConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * InPinA,UEdGraphPin * InPinB,FConnectionParams & OutParams)
```

[Разбор связанной реализации](symbols-0678.md#sym-677718)

<a id="sym-677736"></a>

## Metasound::Editor::FGraphConnectionDrawingPolicy::DrawAnimatedSpline

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.h, строка 119 · prototype

```
void Metasound::Editor::FGraphConnectionDrawingPolicy::DrawAnimatedSpline(const FDrawConnectionData & InData)
```

[Разбор связанной реализации](symbols-0678.md#sym-677728)

<a id="sym-677737"></a>

## Metasound::Editor::FGraphConnectionDrawingPolicy::DrawSpline

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.h, строка 120 · prototype

```
void Metasound::Editor::FGraphConnectionDrawingPolicy::DrawSpline(const FDrawConnectionData & InData)
```

[Разбор связанной реализации](symbols-0678.md#sym-677727)

<a id="sym-677738"></a>

## Metasound::Editor::FGraphConnectionDrawingPolicy::DrawConnectionSpline

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.h, строка 121 · prototype

```
void Metasound::Editor::FGraphConnectionDrawingPolicy::DrawConnectionSpline(int32 InLayerId,const FDrawConnectionData & InData)
```

[Разбор связанной реализации](symbols-0678.md#sym-677722)

<a id="sym-677739"></a>

## Metasound::Editor::FGraphConnectionDrawingPolicy::ApplyHoverDeemphasisMetaSound

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.h, строка 124 · prototype

```
void Metasound::Editor::FGraphConnectionDrawingPolicy::ApplyHoverDeemphasisMetaSound(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,const bool bIsPlaying,float & Thickness,FLinearColor & WireColor)
```

[Разбор связанной реализации](symbols-0678.md#sym-677719)

Комментарий исходника

```
Copied from FConnectionDrawingPolicy::ApplyHoverDeemphasis, with modification to only apply thickness emphasis when not playing
```

<a id="sym-677740"></a>

## Metasound::Editor::FGraphConnectionDrawingPolicy::GetEditor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.h, строка 126 · prototype

```
const TSharedPtr<const FEditor> Metasound::Editor::FGraphConnectionDrawingPolicy::GetEditor() const
```

[Разбор связанной реализации](symbols-0678.md#sym-677716)

<a id="sym-677741"></a>

## Metasound::Editor::FGraphConnectionDrawingPolicy::GetEditor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.h, строка 127 · prototype

```
TSharedPtr<FEditor> Metasound::Editor::FGraphConnectionDrawingPolicy::GetEditor()
```

[Разбор связанной реализации](symbols-0678.md#sym-677717)

<a id="sym-677742"></a>

## Metasound::Editor::FGraphConnectionDrawingPolicy::ScaleEnvelopeWireThickness

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.h, строка 143 · prototype

```
void Metasound::Editor::FGraphConnectionDrawingPolicy::ScaleEnvelopeWireThickness(FConnectionParams & OutParams) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677715)

<a id="sym-677743"></a>

## Metasound::Editor::FGraphConnectionDrawingPolicy::DrawConnectionSignal

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.h, строка 145 · prototype

```
void Metasound::Editor::FGraphConnectionDrawingPolicy::DrawConnectionSignal(const FDrawConnectionSignalData & InParams)
```

[Разбор связанной реализации](symbols-0678.md#sym-677723)

<a id="sym-677744"></a>

## Metasound::Editor::FGraphConnectionDrawingPolicy::DrawConnectionSignal_Envelope

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.h, строка 146 · prototype

```
void Metasound::Editor::FGraphConnectionDrawingPolicy::DrawConnectionSignal_Envelope(const FDrawConnectionSignalData & InParams,FName InAnalyzerName)
```

[Разбор связанной реализации](symbols-0678.md#sym-677724)

<a id="sym-677745"></a>

## Metasound::Editor::FGraphConnectionDrawingPolicy::DrawConnection_MidpointImage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionDrawingPolicy.h, строка 147 · prototype

```
void Metasound::Editor::FGraphConnectionDrawingPolicy::DrawConnection_MidpointImage(int32 InLayerId,const FInterpCurve<float> & SplineReparamTable,float InSplineLength,const FDrawConnectionData & InData)
```

[Разбор связанной реализации](symbols-0678.md#sym-677721)

<a id="sym-677746"></a>

## Metasound::Editor::FGraphConnectionManager::FGraphConnectionManager

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.cpp, строка 17 · function

```
Metasound::Editor::FGraphConnectionManager::FGraphConnectionManager(const FMetasoundAssetBase & InAssetBase,const UAudioComponent & InAudioComponent,uint64 InTransmitterID,const FOperatorSettings & InOperatorSettings)
```

AST · строки 17–30

```
18 Инициализирует — : AudioComponent(&InAudioComponent) , GraphAnalyzerView(MakeUnique<Frontend::FMetasoundGraphAnalyzerView>(InAssetBase, InTransmitterID, InOperatorSettings))
21 Объявляет — using namespace Frontend;
23 Вызывает GraphAnalyzerView->AddAnalyzerForAllSupportedOutputs(FVertexAnalyzerForwardBool::GetAnalyzerName())
24 Вызывает GraphAnalyzerView->AddAnalyzerForAllSupportedOutputs(FVertexAnalyzerForwardFloat::GetAnalyzerName())
25 Вызывает GraphAnalyzerView->AddAnalyzerForAllSupportedOutputs(FVertexAnalyzerForwardInt::GetAnalyzerName())
26 Вызывает GraphAnalyzerView->AddAnalyzerForAllSupportedOutputs(FVertexAnalyzerForwardString::GetAnalyzerName())
28 Вызывает GraphAnalyzerView->AddAnalyzerForAllSupportedOutputs(FVertexAnalyzerEnvelopeFollower::GetAnalyzerName())
29 Вызывает GraphAnalyzerView->AddAnalyzerForAllSupportedOutputs(FVertexAnalyzerTriggerDensity::GetAnalyzerName())
```

<a id="sym-677747"></a>

## Metasound::Editor::FGraphConnectionManager::GetValue

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.cpp, строка 32 · function

```
bool Metasound::Editor::FGraphConnectionManager::GetValue(const FGuid & InNodeID,FVertexName InOutputName,float & OutValue) const
```

AST · строки 32–45

```
34 Объявляет — const FString AnalyzerKey = GetAnalyzerKey<Frontend::FVertexAnalyzerForwardFloat>(InNodeID, InOutputName);
35 Если (!AnalyzerKey.IsEmpty())
37   Если (const Audio::FVolumeFader* Fader = ConnectionFaders.Find(AnalyzerKey))
39     Записывает в OutValue значение Fader->GetVolume()
40     Возвращает true
44 Возвращает false
```

<a id="sym-677748"></a>

## Metasound::Editor::FGraphConnectionManager::GetValue

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.cpp, строка 47 · function

```
bool Metasound::Editor::FGraphConnectionManager::GetValue(const FGuid & InNodeID,FVertexName InOutputName,bool & OutValue) const
```

AST · строки 47–50

```
49 Возвращает GetPrimativeValue<Frontend::FVertexAnalyzerForwardBool, bool>(InNodeID, InOutputName, BoolConnectionValues, OutValue)
```

<a id="sym-677749"></a>

## Metasound::Editor::FGraphConnectionManager::GetValue

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.cpp, строка 52 · function

```
bool Metasound::Editor::FGraphConnectionManager::GetValue(const FGuid & InNodeID,FVertexName InOutputName,int32 & OutValue) const
```

AST · строки 52–55

```
54 Возвращает GetPrimativeValue<Frontend::FVertexAnalyzerForwardInt, int32>(InNodeID, InOutputName, IntConnectionValues, OutValue)
```

<a id="sym-677750"></a>

## Metasound::Editor::FGraphConnectionManager::GetValue

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.cpp, строка 57 · function

```
bool Metasound::Editor::FGraphConnectionManager::GetValue(const FGuid & InNodeID,FVertexName InOutputName,FString & OutValue) const
```

AST · строки 57–60

```
59 Возвращает GetPrimativeValue<Frontend::FVertexAnalyzerForwardString, FString>(InNodeID, InOutputName, StringConnectionValues, OutValue)
```

<a id="sym-677751"></a>

## Metasound::Editor::FGraphConnectionManager::GetValueWindow

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.cpp, строка 62 · function

```
const FFloatMovingWindow * Metasound::Editor::FGraphConnectionManager::GetValueWindow(const FGuid & InNodeID,FVertexName InOutputName,FName InAnalyzerName) const
```

Возвращает результат WindowedValues.Find с аргументами { InNodeID, InOutputName, InAnalyzerName }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает WindowedValues.Find({ InNodeID, InOutputName, InAnalyzerName })
```

<a id="sym-677752"></a>

## Metasound::Editor::FGraphConnectionManager::IsTracked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.cpp, строка 67 · function

```
bool Metasound::Editor::FGraphConnectionManager::IsTracked(const FGuid & InNodeID,FVertexName InOutputName,FName InAnalyzerName) const
```

Возвращает результат WindowedValues.Contains с аргументами { InNodeID, InOutputName, InAnalyzerName }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает WindowedValues.Contains({ InNodeID, InOutputName, InAnalyzerName })
```

<a id="sym-677753"></a>

## Metasound::Editor::FGraphConnectionManager::TrackValue

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.cpp, строка 72 · function

```
void Metasound::Editor::FGraphConnectionManager::TrackValue(const FGuid & InNodeID,FVertexName InOutputName,FName InAnalyzerName,int32 InWindowSize)
```

AST · строки 72–76

```
74 Объявляет — FFloatMovingWindow& Window = WindowedValues.FindOrAdd({ InNodeID, InOutputName, InAnalyzerName });
75 Вызывает Window.SetNumZeroed(InWindowSize)
```

<a id="sym-677754"></a>

## Metasound::Editor::FGraphConnectionManager::AddAudioBusWriter

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.cpp, строка 78 · function

```
FGuid Metasound::Editor::FGraphConnectionManager::AddAudioBusWriter(const FGuid & InNodeID,FVertexName InOutputName,Audio::FDeviceId InDeviceID,const UAudioBus * InAudioBus)
```

AST · строки 78–91

```
80 Объявляет — FGuid AnalyzerInstanceID;
82 Если (GraphAnalyzerView.IsValid())
84   Объявляет — const uint32 AudioBusID = InAudioBus->GetUniqueID();
85   Объявляет — const FName AnalyzerName = Engine::FVertexAnalyzerAudioBusWriter::GetAnalyzerName();
86   Объявляет — const FName AnalyzerMemberName = Engine::FVertexAnalyzerAudioBusWriter::GetAnalyzerMemberName(InDeviceID, AudioBusID);
87   Записывает в AnalyzerInstanceID значение GraphAnalyzerView->AddAnalyzerForSpecifiedOutput(InNodeID, InOutputName, AnalyzerName, AnalyzerMemberName)
90 Возвращает AnalyzerInstanceID
```

<a id="sym-677755"></a>

## Metasound::Editor::FGraphConnectionManager::RemoveAudioBusWriter

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.cpp, строка 93 · function

```
void Metasound::Editor::FGraphConnectionManager::RemoveAudioBusWriter(const FGuid & InAnalyzerInstanceID)
```

AST · строки 93–100

```
95 Если (GraphAnalyzerView.IsValid())
97   Объявляет — const FName AnalyzerName = Engine::FVertexAnalyzerAudioBusWriter::GetAnalyzerName();
98   Вызывает GraphAnalyzerView->RemoveAnalyzerInstance(AnalyzerName, InAnalyzerInstanceID)
```

<a id="sym-677756"></a>

## Metasound::Editor::FGraphConnectionManager::HasAudioBusWriter

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.cpp, строка 102 · function

```
bool Metasound::Editor::FGraphConnectionManager::HasAudioBusWriter(const FGuid & InAnalyzerInstanceID) const
```

AST · строки 102–113

```
104 Объявляет — bool bResult = false;
106 Если (GraphAnalyzerView.IsValid())
108   Объявляет — const FName AnalyzerName = Engine::FVertexAnalyzerAudioBusWriter::GetAnalyzerName();
109   Записывает в bResult значение GraphAnalyzerView->HasAnalyzerInstance(AnalyzerName, InAnalyzerInstanceID)
112 Возвращает bResult
```

<a id="sym-677757"></a>

## Metasound::Editor::FGraphConnectionManager::Update

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.cpp, строка 115 · function

```
void Metasound::Editor::FGraphConnectionManager::Update(float InDeltaTime)
```

AST · строки 115–161

```
117 Объявляет — using namespace Frontend;
119 Если (AudioComponent.IsValid())
121   Объявляет — float FadeDuration = 0.0001f;
122   Объявляет — auto UpdateSmoothedFloat = [this, FadeDur = &FadeDuration](const FAnalyzerAddress& AnalyzerAddress, const float& NewValue) { const FString AnalyzerKey = AnalyzerAddress.ToString(); Audio::FVolumeFader* Fader = ConnectionFaders.Find(AnalyzerKey); if (!Fader) { Audio::FVolumeFader NewFader; NewFader.SetVolume(0.0f); Fader = &ConnectionFaders.Add(AnalyzerKey, MoveTemp(NewFader)); } if (!FMath::IsNearlyEqual(NewValue, Fader->GetTargetVolume(), UE_KINDA_SMALL_NUMBER)) { constexpr Audio::EFaderCurve Curve = Audio::EFaderCurve::Linear; Fader->StartFade(NewValue, *FadeDur, Curve); } };
141   Вызывает UpdateConnections<FVertexAnalyzerForwardFloat, float>(InDeltaTime, UpdateSmoothedFloat)
142   Вызывает UpdateConnections<FVertexAnalyzerForwardInt, int32>(InDeltaTime, IntConnectionValues)
143   Вызывает UpdateConnections<FVertexAnalyzerForwardBool, bool>(InDeltaTime, BoolConnectionValues)
144   Вызывает UpdateConnections<FVertexAnalyzerForwardString, FString>(InDeltaTime, StringConnectionValues)
146   Объявляет — auto UpdateWindowedFloat = [this, &UpdateSmoothedFloat](const FAnalyzerAddress& AnalyzerAddress, const float& NewValue) { UpdateSmoothedFloat(AnalyzerAddress, NewValue); WindowedValues.FindOrAdd({ AnalyzerAddress.NodeID, AnalyzerAddress.OutputName, AnalyzerAddress.AnalyzerName }); };
151   Вызывает UpdateConnections<FVertexAnalyzerEnvelopeFollower, float>(InDeltaTime, UpdateWindowedFloat)
153   Записывает в FadeDuration значение 0.01f
154   Вызывает UpdateConnections<FVertexAnalyzerTriggerDensity, float>(InDeltaTime, UpdateWindowedFloat)
156   Перебор — for (TPair<FString, Audio::FVolumeFader>& Pair : ConnectionFaders)
158     Вызывает Pair.Value.Update(InDeltaTime)
```

<a id="sym-677758"></a>

## Metasound::Editor::FGraphConnectionManager::Update::__anonb2d130bd0102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.cpp, строка 123 · function

```
Metasound::Editor::FGraphConnectionManager::Update::__anonb2d130bd0102(const FAnalyzerAddress& AnalyzerAddress, const float& NewValue)
```

Лямбда AST · строки 123–139

```
122 Захват лямбды — [this, FadeDur = &FadeDuration]
124 Объявляет — const FString AnalyzerKey = AnalyzerAddress.ToString();
125 Объявляет — Audio::FVolumeFader* Fader = ConnectionFaders.Find(AnalyzerKey);
126 Если (!Fader)
128   Объявляет — Audio::FVolumeFader NewFader;
129   Вызывает NewFader.SetVolume(0.0f)
130   Записывает в Fader значение &ConnectionFaders.Add(AnalyzerKey, MoveTemp(NewFader))
133 Если (!FMath::IsNearlyEqual(NewValue, Fader->GetTargetVolume(), UE_KINDA_SMALL_NUMBER))
135   Объявляет — constexpr Audio::EFaderCurve Curve = Audio::EFaderCurve::Linear;
137   Вызывает Fader->StartFade(NewValue, *FadeDur, Curve)
```

<a id="sym-677759"></a>

## Metasound::Editor::FGraphConnectionManager::Update::__anonb2d130bd0202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.cpp, строка 147 · function

```
Metasound::Editor::FGraphConnectionManager::Update::__anonb2d130bd0202(const FAnalyzerAddress& AnalyzerAddress, const float& NewValue)
```

Лямбда AST · строки 147–150

```
146 Захват лямбды — [this, &UpdateSmoothedFloat]
148 Вызывает UpdateSmoothedFloat(AnalyzerAddress, NewValue)
149 Вызывает WindowedValues.FindOrAdd({ AnalyzerAddress.NodeID, AnalyzerAddress.OutputName, AnalyzerAddress.AnalyzerName })
```

<a id="sym-677760"></a>

## Metasound::Editor::FGraphConnectionManager::UpdateValueWindow

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.cpp, строка 163 · function

```
float Metasound::Editor::FGraphConnectionManager::UpdateValueWindow(const FGuid & InNodeID,FVertexName InOutputName,FName InAnalyzerName,FName InAnalyzerOutputName)
```

AST · строки 163–194

```
165 Объявляет — using namespace Frontend;
167 Объявляет — float CurrentValue = 0.0f;
169 Объявляет — TArray<FMetasoundAnalyzerView*> Views = GraphAnalyzerView->GetAnalyzerViews(InAnalyzerName);
170 Перебор — for (const FMetasoundAnalyzerView* View : Views)
172   Вызывает check(View)
173   Объявляет — const FAnalyzerAddress& Address = View->AnalyzerAddress;
174   Объявляет — const bool bOutputsMatch = Address.AnalyzerMemberName == InAnalyzerOutputName && Address.OutputName == InOutputName && Address.NodeID == InNodeID;
177   Если (bOutputsMatch)
179     Объявляет — const FString AnalyzerKey = Address.ToString();
180     Если (Audio::FVolumeFader* Fader = ConnectionFaders.Find(AnalyzerKey))
182       Записывает в CurrentValue значение Fader->GetVolume()
183       Объявляет — FFloatMovingWindow* Window = WindowedValues.Find({ Address.NodeID, Address.OutputName, Address.AnalyzerName });
184       Если (Window && !Window->IsEmpty())
186         Вызывает Window->SetValue(CurrentValue)
187         Возвращает CurrentValue
193 Возвращает CurrentValue
```

<a id="sym-677761"></a>

## Metasound::Editor::FFloatMovingWindow::IsEmpty

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.h, строка 32 · function

```
bool Metasound::Editor::FFloatMovingWindow::IsEmpty() const
```

Возвращает результат Data.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает Data.IsEmpty()
```

<a id="sym-677762"></a>

## Metasound::Editor::FFloatMovingWindow::Num

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.h, строка 37 · function

```
int32 Metasound::Editor::FFloatMovingWindow::Num() const
```

Возвращает результат Data.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает Data.Num()
```

<a id="sym-677763"></a>

## Metasound::Editor::FFloatMovingWindow::SetNumZeroed

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.h, строка 42 · function

```
void Metasound::Editor::FFloatMovingWindow::SetNumZeroed(int32 InNum)
```

AST · строки 42–58

```
44 Вызывает check(InNum >= 0)
46 Вызывает Data.SetNumZeroed(InNum, EAllowShrinking::No)
50 Если (WriteIndex < 0)
52   Записывает в WriteIndex значение Data.Num() - 1
54 Иначе
56   Обновляет WriteIndex операцией %= с Data.Num()
```

<a id="sym-677764"></a>

## Metasound::Editor::FFloatMovingWindow::SetValue

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.h, строка 60 · function

```
void Metasound::Editor::FFloatMovingWindow::SetValue(float InValue)
```

AST · строки 60–69

```
62 Вызывает check(!Data.IsEmpty())
63 Записывает в Data[WriteIndex] значение InValue
64 Операция — WriteIndex--
65 Если (WriteIndex < 0)
67   Обновляет WriteIndex операцией += с Data.Num()
```

<a id="sym-677765"></a>

## Metasound::Editor::FFloatMovingWindow::GetValueWrapped

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.h, строка 71 · function

```
float Metasound::Editor::FFloatMovingWindow::GetValueWrapped(int32 Index) const
```

AST · строки 71–77

```
73 Вызывает check(!Data.IsEmpty())
75 Объявляет — const int32 WrappedIndex = (WriteIndex + Index) % Data.Num();
76 Возвращает Data[WrappedIndex]
```

<a id="sym-677766"></a>

## Metasound::Editor::FGraphConnectionManager::FGraphConnectionManager

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.h, строка 82 · prototype

```
Metasound::Editor::FGraphConnectionManager::FGraphConnectionManager(const FGraphConnectionManager &)
```

Явное объявление · строки 82–82

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-677767"></a>

## Metasound::Editor::FGraphConnectionManager::FGraphConnectionManager

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.h, строка 85 · prototype

```
Metasound::Editor::FGraphConnectionManager::FGraphConnectionManager()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-677768"></a>

## Metasound::Editor::FGraphConnectionManager::~FGraphConnectionManager

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.h, строка 86 · prototype

```
Metasound::Editor::FGraphConnectionManager::~FGraphConnectionManager()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-677769"></a>

## Metasound::Editor::FGraphConnectionManager::FGraphConnectionManager

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.h, строка 88 · prototype

```
Metasound::Editor::FGraphConnectionManager::FGraphConnectionManager(const FMetasoundAssetBase & InAssetBase,const UAudioComponent & InAudioComponent,uint64 InTransmitterID,const FOperatorSettings & InOperatorSettings)
```

[Разбор связанной реализации](symbols-0678.md#sym-677746)

<a id="sym-677770"></a>

## Metasound::Editor::FGraphConnectionManager::GetValue

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.h, строка 89 · prototype

```
bool Metasound::Editor::FGraphConnectionManager::GetValue(const FGuid & InNodeID,FVertexName InOutputName,float & OutValue) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677747)

<a id="sym-677771"></a>

## Metasound::Editor::FGraphConnectionManager::GetValue

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.h, строка 90 · prototype

```
bool Metasound::Editor::FGraphConnectionManager::GetValue(const FGuid & InNodeID,FVertexName InOutputName,bool & OutValue) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677748)

<a id="sym-677772"></a>

## Metasound::Editor::FGraphConnectionManager::GetValue

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.h, строка 91 · prototype

```
bool Metasound::Editor::FGraphConnectionManager::GetValue(const FGuid & InNodeID,FVertexName InOutputName,int32 & OutValue) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677749)

<a id="sym-677773"></a>

## Metasound::Editor::FGraphConnectionManager::GetValue

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.h, строка 92 · prototype

```
bool Metasound::Editor::FGraphConnectionManager::GetValue(const FGuid & InNodeID,FVertexName InOutputName,FString & OutValue) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677750)

<a id="sym-677774"></a>

## Metasound::Editor::FGraphConnectionManager::GetValueWindow

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.h, строка 94 · prototype

```
const FFloatMovingWindow * Metasound::Editor::FGraphConnectionManager::GetValueWindow(const FGuid & InNodeID,FVertexName InOutputName,FName InAnalyzerName) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677751)

<a id="sym-677775"></a>

## Metasound::Editor::FGraphConnectionManager::IsTracked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.h, строка 96 · prototype

```
bool Metasound::Editor::FGraphConnectionManager::IsTracked(const FGuid & InNodeID,FVertexName InOutputName,FName InAnalyzerName) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677752)

<a id="sym-677776"></a>

## Metasound::Editor::FGraphConnectionManager::TrackValue

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.h, строка 100 · prototype

```
void Metasound::Editor::FGraphConnectionManager::TrackValue(const FGuid & InNodeID,FVertexName InOutputName,FName InAnalyzerName,int32 InWindowSize)
```

[Разбор связанной реализации](symbols-0678.md#sym-677753)

Комментарий исходника

```
Marks to track (if not yet tracked) & sets the window size of cached values.
Retains existing values provided from update up to given size.
```

<a id="sym-677777"></a>

## Metasound::Editor::FGraphConnectionManager::AddAudioBusWriter

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.h, строка 103 · prototype

```
FGuid Metasound::Editor::FGraphConnectionManager::AddAudioBusWriter(const FGuid & InNodeID,FVertexName InOutputName,Audio::FDeviceId InDeviceID,const UAudioBus * InAudioBus)
```

[Разбор связанной реализации](symbols-0678.md#sym-677754)

Комментарий исходника

```
Send the audio from the given node output to the given bus. If successful, an AnalyzerInstanceID will be returned.
```

<a id="sym-677778"></a>

## Metasound::Editor::FGraphConnectionManager::RemoveAudioBusWriter

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.h, строка 106 · prototype

```
void Metasound::Editor::FGraphConnectionManager::RemoveAudioBusWriter(const FGuid & InAnalyzerInstanceID)
```

[Разбор связанной реализации](symbols-0678.md#sym-677755)

Комментарий исходника

```
Remove the specified analyzer. InAnalyzerInstanceID is an FGuid that was previously returned from a call to AddAudioBusWriter(...).
```

<a id="sym-677779"></a>

## Metasound::Editor::FGraphConnectionManager::HasAudioBusWriter

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.h, строка 109 · prototype

```
bool Metasound::Editor::FGraphConnectionManager::HasAudioBusWriter(const FGuid & InAnalyzerInstanceID) const
```

[Разбор связанной реализации](symbols-0678.md#sym-677756)

Комментарий исходника

```
Does this connection manager have the specified analyzer? InAnalyzerInstanceID is an FGuid that was previously returned from a call to AddAudioBusWriter(...).
```

<a id="sym-677780"></a>

## Metasound::Editor::FGraphConnectionManager::Update

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.h, строка 111 · prototype

```
void Metasound::Editor::FGraphConnectionManager::Update(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0678.md#sym-677757)

<a id="sym-677781"></a>

## Metasound::Editor::FGraphConnectionManager::UpdateValueWindow

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.h, строка 114 · function

```
float Metasound::Editor::FGraphConnectionManager::UpdateValueWindow(const FGuid & InNodeID,FVertexName InOutputName)
```

AST · строки 114–118

```
116 Объявляет — using namespace Frontend;
117 Возвращает UpdateValueWindow(InNodeID, InOutputName, TAnalyzerName::GetAnalyzerName(), TAnalyzerName::FOutputs::GetValue().Name)
```

<a id="sym-677782"></a>

## Metasound::Editor::FGraphConnectionManager::GetAnalyzerKey

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.h, строка 122 · function

```
FString Metasound::Editor::FGraphConnectionManager::GetAnalyzerKey(const FGuid & InNodeID,FVertexName InOutputName) const
```

AST · строки 122–148

```
124 Объявляет — using namespace Frontend;
126 Объявляет — const Frontend::FMetasoundGraphAnalyzerView* GraphView = GraphAnalyzerView.Get();
127 Если (GraphView)
129   Объявляет — TArray<const FMetasoundAnalyzerView*> Views = GraphView->GetAnalyzerViewsForOutput(InNodeID, InOutputName, ForwardValueAnalyzerClass::GetAnalyzerName());
130   Если (!Views.IsEmpty())
132     Объявляет — const FMetasoundAnalyzerView** View = Views.FindByPredicate([](const FMetasoundAnalyzerView* Candidate) { check(Candidate); return Candidate->AnalyzerAddress.AnalyzerMemberName == ForwardValueAnalyzerClass::FOutputs::GetValue().Name; });
138     Если (View)
140       Вызывает check(*View)
141       Объявляет — const FAnalyzerAddress& Address = (*View)->AnalyzerAddress;
142       Объявляет — const FString AnalyzerKey = Address.ToString();
143       Возвращает AnalyzerKey
147 Возвращает { }
```

<a id="sym-677783"></a>

## Metasound::Editor::FGraphConnectionManager::GetAnalyzerKey::__anon817506a20102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.h, строка 133 · function

```
Metasound::Editor::FGraphConnectionManager::GetAnalyzerKey::__anon817506a20102(const FMetasoundAnalyzerView* Candidate)
```

Лямбда AST · строки 133–136

```
132 Захват лямбды — []
134 Вызывает check(Candidate)
135 Возвращает Candidate->AnalyzerAddress.AnalyzerMemberName == ForwardValueAnalyzerClass::FOutputs::GetValue().Name
```

<a id="sym-677784"></a>

## Metasound::Editor::FGraphConnectionManager::GetPrimativeValue

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.h, строка 151 · function

```
bool Metasound::Editor::FGraphConnectionManager::GetPrimativeValue(const FGuid & InNodeID,FVertexName InOutputName,const TMap<FString,TDataType> & InDataMap,TDataType & OutValue) const
```

AST · строки 151–164

```
153 Объявляет — const FString AnalyzerKey = GetAnalyzerKey<TVertexAnalyzerValue>(InNodeID, InOutputName);
154 Если (!AnalyzerKey.IsEmpty())
156   Если (const TDataType* Value = InDataMap.Find(AnalyzerKey))
158     Записывает в OutValue значение *Value
159     Возвращает true
163 Возвращает false
```

<a id="sym-677785"></a>

## Metasound::Editor::FGraphConnectionManager::UpdateValueWindow

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.h, строка 167 · prototype

```
float Metasound::Editor::FGraphConnectionManager::UpdateValueWindow(const FGuid & InNodeID,FVertexName InOutputName,FName InAnalyzerName,FName InAnalyzerOutputName)
```

[Разбор связанной реализации](symbols-0678.md#sym-677760)

Комментарий исходника

```
Updates the value window, returning the most recent value
```

<a id="sym-677786"></a>

## Metasound::Editor::FGraphConnectionManager::UpdateConnections

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.h, строка 170 · function

```
void Metasound::Editor::FGraphConnectionManager::UpdateConnections(float InDeltaTime,TFunctionRef<void (const Frontend::FAnalyzerAddress &,const AnalyzerOutputDataType &)> InUpdateFunction)
```

AST · строки 170–189

```
172 Объявляет — using namespace Frontend;
174 Объявляет — TArray<FMetasoundAnalyzerView*> Views = GraphAnalyzerView->GetAnalyzerViews(ForwardValueAnalyzerClass::GetAnalyzerName());
175 Перебор — for (FMetasoundAnalyzerView* View : Views)
177   Вызывает check(View)
178   Объявляет — const FAnalyzerAddress& Address = View->AnalyzerAddress;
179   Объявляет — const bool bOutputsMatch = Address.AnalyzerMemberName == ForwardValueAnalyzerClass::FOutputs::GetValue().Name;
180   Если (bOutputsMatch)
182     Объявляет — AnalyzerOutputDataType Value;
183     Если (View->TryGetOutputData<AnalyzerOutputDataType>(Address.AnalyzerMemberName, Value))
185       Вызывает InUpdateFunction(Address, Value)
```

<a id="sym-677787"></a>

## Metasound::Editor::FGraphConnectionManager::UpdateConnections

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.h, строка 192 · function

```
void Metasound::Editor::FGraphConnectionManager::UpdateConnections(float InDeltaTime,TMap<FString,AnalyzerOutputDataType> & OutMap)
```

AST · строки 192–199

```
194 Вызывает UpdateConnections<ForwardValueAnalyzerClass, AnalyzerOutputDataType>(InDeltaTime, [this, &OutMap](const Frontend::FAnalyzerAddress& AnalyzerAddress, const AnalyzerOutputDataType& NewValue) { FString AnalyzerKey = AnalyzerAddress.ToString(); OutMap.FindOrAdd(AnalyzerKey) = NewValue; })
```

<a id="sym-677788"></a>

## Metasound::Editor::FGraphConnectionManager::UpdateConnections::__anon817506a20202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.h, строка 195 · function

```
Metasound::Editor::FGraphConnectionManager::UpdateConnections::__anon817506a20202(const Frontend::FAnalyzerAddress& AnalyzerAddress, const AnalyzerOutputDataType& NewValue)
```

Лямбда AST · строки 195–198

```
194 Захват лямбды — [this, &OutMap]
196 Объявляет — FString AnalyzerKey = AnalyzerAddress.ToString();
197 Записывает в OutMap.FindOrAdd(AnalyzerKey) значение NewValue
```

<a id="sym-677789"></a>

## Metasound::Editor::FGraphConnectionManager::GetTypeHash

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.h, строка 207 · function

```
uint32 Metasound::Editor::FGraphConnectionManager::GetTypeHash(const FWindowValueKey & Key)
```

AST · строки 207–213

```
209 Объявляет — uint32 Hash = GetTypeHash(Key.NodeID);
210 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Key.OutputName))
211 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Key.AnalyzerName))
212 Возвращает Hash
```

<a id="sym-677790"></a>

## Metasound::Editor::FGraphConnectionManager::FWindowValueKey::operator ==

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.h, строка 215 · function

```
bool Metasound::Editor::FGraphConnectionManager::FWindowValueKey::operator ==(const FWindowValueKey & Other) const
```

AST · строки 215–218

```
217 Возвращает (NodeID == Other.NodeID) && (OutputName == Other.OutputName) && (AnalyzerName == Other.AnalyzerName)
```

<a id="sym-677791"></a>

## Metasound::Editor::FGraphConnectionManager::FWindowValueKey::operator !=

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphConnectionManager.h, строка 220 · function

```
bool Metasound::Editor::FGraphConnectionManager::FWindowValueKey::operator !=(const FWindowValueKey & Other) const
```

AST · строки 220–223

```
222 Возвращает !(*this == Other)
```

<a id="sym-677792"></a>

## UMetasoundEditorGraphInputNode::CacheTitle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphInputNode.cpp, строка 32 · function

```
void UMetasoundEditorGraphInputNode::CacheTitle()
```

AST · строки 32–36

```
34 Объявляет — static FText InputDisplayTitle = LOCTEXT("InputNode_Title", "Input");
35 Записывает в CachedTitle значение InputDisplayTitle
```

<a id="sym-677793"></a>

## UMetasoundEditorGraphInputNode::GetBreadcrumb

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphInputNode.cpp, строка 38 · function

```
const FMetasoundEditorGraphVertexNodeBreadcrumb & UMetasoundEditorGraphInputNode::GetBreadcrumb() const
```

Границы Ctags · строки 38–41

```
40 Возвращает Breadcrumb
```

<a id="sym-677794"></a>

## UMetasoundEditorGraphInputNode::CacheBreadcrumb

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphInputNode.cpp, строка 43 · function

```
void UMetasoundEditorGraphInputNode::CacheBreadcrumb()
```

AST · строки 43–80

```
45 Объявляет — using namespace Metasound;
47 Записывает в Breadcrumb значение { }
52 Если (Input)
54   Записывает в Breadcrumb.MemberName значение Input->GetMemberName()
56   Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = Input->GetFrontendBuilderChecked();
57   Если (const FMetasoundFrontendClassInput* ClassInput = Builder.FindGraphInput(Breadcrumb.MemberName))
59     Если (const FMetasoundFrontendNode* Node = Builder.FindGraphInputNode(Breadcrumb.MemberName))
61       Если (const FMetasoundFrontendClass* Class = Builder.FindDependency(Node->ClassID))
63         Записывает в Breadcrumb.ClassName значение Class->Metadata.GetClassName()
64         Записывает в Breadcrumb.AccessType значение ClassInput->AccessType
65         Записывает в Breadcrumb.DataType значение ClassInput->TypeName
66         Записывает в Breadcrumb.VertexMetadata значение ClassInput->Metadata
67         Если (UMetaSoundFrontendMemberMetadata* MemberMetadata = Builder.FindMemberMetadata(Node->GetID()))
69           Записывает в Breadcrumb.MemberMetadataPath значение FSoftObjectPath(MemberMetadata)
71         Вызывает ClassInput->IterateDefaults([this](const FGuid& PageID, const FMetasoundFrontendLiteral& Literal) { Breadcrumb.DefaultLiterals.Add(PageID, Literal); })
```

<a id="sym-677795"></a>

## UMetasoundEditorGraphInputNode::CacheBreadcrumb::__anon43c1d8680102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphInputNode.cpp, строка 72 · function

```
UMetasoundEditorGraphInputNode::CacheBreadcrumb::__anon43c1d8680102(const FGuid& PageID, const FMetasoundFrontendLiteral& Literal)
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — [this]
73 Вызывает Breadcrumb.DefaultLiterals.Add(PageID, Literal)
```

<a id="sym-677796"></a>

## UMetasoundEditorGraphInputNode::GetMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphInputNode.cpp, строка 82 · function

```
UMetasoundEditorGraphMember * UMetasoundEditorGraphInputNode::GetMember() const
```

AST · строки 82–85

```
84 Возвращает Input
```

<a id="sym-677797"></a>

## UMetasoundEditorGraphInputNode::GetClassName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphInputNode.cpp, строка 87 · function

```
FMetasoundFrontendClassName UMetasoundEditorGraphInputNode::GetClassName() const
```

AST · строки 87–104

```
89 Объявляет — using namespace Metasound::Frontend;
91 Если (Input)
93   Объявляет — const FMetaSoundFrontendDocumentBuilder& Builder = Input->GetFrontendBuilderChecked();
94   Если (const FMetasoundFrontendNode* Node = Builder.FindNode(Input->NodeID))
96     Если (const FMetasoundFrontendClass* Class = Builder.FindDependency(Node->ClassID))
98       Возвращает Class->Metadata.GetClassName()
103 Возвращает Breadcrumb.ClassName
```

<a id="sym-677798"></a>

## UMetasoundEditorGraphInputNode::UpdatePreviewInstance

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphInputNode.cpp, строка 106 · function

```
void UMetasoundEditorGraphInputNode::UpdatePreviewInstance(const Metasound::FVertexName & InParameterName,TScriptInterface<IAudioParameterControllerInterface> & InParameterInterface) const
```

AST · строки 106–115

```
108 Если (Input)
110   Если (UMetasoundEditorGraphMemberDefaultLiteral* DefaultLiteral = Input->GetLiteral())
112     Вызывает DefaultLiteral->UpdatePreviewInstance(InParameterName, InParameterInterface)
```

<a id="sym-677799"></a>

## UMetasoundEditorGraphInputNode::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphInputNode.cpp, строка 117 · function

```
FText UMetasoundEditorGraphInputNode::GetDisplayName() const
```

AST · строки 117–125

```
119 Объявляет — const FMetaSoundFrontendDocumentBuilder& Builder = Input->GetFrontendBuilderChecked();
120 Если (const FMetasoundFrontendClassInput* ClassInput = Builder.FindGraphInput(Input->GetMemberName()))
122   Возвращает ClassInput->Metadata.GetDisplayName()
124 Возвращает FText::GetEmpty()
```

<a id="sym-677800"></a>

## UMetasoundEditorGraphInputNode::GetNodeID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphInputNode.cpp, строка 127 · function

```
FGuid UMetasoundEditorGraphInputNode::GetNodeID() const
```

AST · строки 127–130

```
129 Возвращает NodeID
```

<a id="sym-677801"></a>

## UMetasoundEditorGraphInputNode::GetNodeTitleTextColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphInputNode.cpp, строка 132 · function

```
FLinearColor UMetasoundEditorGraphInputNode::GetNodeTitleTextColor() const
```

AST · строки 132–140

```
134 Если (const UMetasoundEditorSettings* EditorSettings = GetDefault<UMetasoundEditorSettings>())
136   Возвращает EditorSettings->InputNodeTitleColor
139 Возвращает Super::GetNodeTitleColor()
```

<a id="sym-677802"></a>

## UMetasoundEditorGraphInputNode::GetNodeTitleIconBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphInputNode.cpp, строка 142 · function

```
const FSlateBrush * UMetasoundEditorGraphInputNode::GetNodeTitleIconBrush() const
```

AST · строки 142–146

```
144 Объявляет — const FSlateIcon InputIcon = FSlateIcon("MetaSoundStyle", "MetasoundEditor.Graph.Node.Class.Input");
145 Возвращает InputIcon.GetIcon()
```

<a id="sym-677803"></a>

## UMetasoundEditorGraphInputNode::GetPinHoverText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphInputNode.cpp, строка 148 · function

```
void UMetasoundEditorGraphInputNode::GetPinHoverText(const UEdGraphPin & Pin,FString & OutHoverText) const
```

AST · строки 148–173

```
150 Объявляет — using namespace Metasound::Editor;
151 Объявляет — using namespace Metasound::Frontend;
153 Если (ensure(Pin.Direction == EGPD_Output))
155   Если (ensure(Input))
157     Записывает в OutHoverText значение Input->GetDescription().ToString()
158     Если (ShowNodeDebugData())
160       Если (const FMetasoundFrontendClassVertex* Vertex = Input->GetFrontendClassVertex())
162         Записывает в OutHoverText значение FString::Format(TEXT("Description: {0}\nVertex Name: {1}\nDataType: {2}\nID: {3}"), { OutHoverText, Vertex->Name.ToString(), Vertex->TypeName.ToString(), Vertex->NodeID.ToString(), })
```

<a id="sym-677804"></a>

## UMetasoundEditorGraphInputNode::ReconstructNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphInputNode.cpp, строка 175 · function

```
void UMetasoundEditorGraphInputNode::ReconstructNode()
```

AST · строки 175–181

```
177 Объявляет — using namespace Metasound::Editor;
178 Объявляет — using namespace Metasound::Frontend;
180 Вызывает Super::ReconstructNode()
```

<a id="sym-677805"></a>

## UMetasoundEditorGraphInputNode::Validate

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphInputNode.cpp, строка 183 · function

```
void UMetasoundEditorGraphInputNode::Validate(const FMetaSoundFrontendDocumentBuilder & InBuilder,Metasound::Editor::FGraphNodeValidationResult & OutResult) const
```

AST · строки 183–213

```
185 Объявляет — using namespace Metasound::Editor;
186 Объявляет — using namespace Metasound::Frontend;
188 Вызывает Super::Validate(InBuilder, OutResult)
190 Если (const UMetasoundEditorGraphVertex* Vertex = Cast<UMetasoundEditorGraphVertex>(GetMember()))
192   Объявляет — FMetasoundFrontendInterface InterfaceToValidate;
193   Если (Vertex->IsInterfaceMember(&InterfaceToValidate))
195     Объявляет — FText RequiredText;
197     Если (InterfaceToValidate.IsMemberInputRequired(Vertex->GetMemberName(), RequiredText))
199       Если (const FMetasoundFrontendNode* Node = GetFrontendNode())
201         Объявляет — const TArray<FMetasoundFrontendVertex>& Outputs = Node->Interface.Outputs;
202         Если (ensure(!Outputs.IsEmpty()))
204           Если (!InBuilder.IsNodeOutputConnected(Node->GetID(), Outputs.Last().VertexID))
206             Вызывает OutResult.SetMessage(EMessageSeverity::Warning, *RequiredText.ToString())
```

<a id="sym-677806"></a>

## UMetasoundEditorGraphInputNode::GetTooltipText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphInputNode.cpp, строка 215 · function

```
FText UMetasoundEditorGraphInputNode::GetTooltipText() const
```

AST · строки 215–277

```
218 Если (Input)
220   Если (Input->GetVertexAccessType() == EMetasoundFrontendVertexAccessType::Value)
222     Объявляет — UMetasoundEditorGraph* Graph = CastChecked<UMetasoundEditorGraph>(GetGraph());
223     Если (Graph->IsPreviewing())
225       Объявляет — FText ToolTip = LOCTEXT("Metasound_ConstructorInputNodeDescription", "Editing constructor values is disabled while previewing.");
226       Возвращает ToolTip
230   Если (UMetasoundEditorGraphMemberDefaultLiteral* Literal = Input->GetLiteral())
232     Объявляет — bool bPageDefaultImplemented = false;
233     Объявляет — const FMetaSoundFrontendDocumentBuilder& Builder = Input->GetFrontendBuilderChecked();
234     Объявляет — const FGuid& BuildPageID = Builder.GetBuildPageID();
235     Вызывает Literal->IterateDefaults([&bPageDefaultImplemented, &BuildPageID](const FGuid& InDefaultPageID, FMetasoundFrontendLiteral) { bPageDefaultImplemented |= InDefaultPageID == BuildPageID; })
240     Если (!bPageDefaultImplemented)
242       Объявляет — const UMetaSoundSettings* MetaSoundSettings = GetDefault<UMetaSoundSettings>();
243       Вызывает check(MetaSoundSettings)
245       Объявляет — const UMetasoundEditorSettings* EditorSettings = GetDefault<UMetasoundEditorSettings>();
246       Вызывает check(EditorSettings)
248       Если (const FMetaSoundPageSettings* PageSettings = MetaSoundSettings->FindPageSettings(BuildPageID))
250         Если (const FMetasoundFrontendClassInput* ClassInput = Builder.FindGraphInput(Input->GetMemberName()))
252           Объявляет — const FGuid FallbackPageID = EditorSettings->ResolveAuditionPage(*ClassInput, BuildPageID);
253           Если (const FMetaSoundPageSettings* FallbackSettings = MetaSoundSettings->FindPageSettings(FallbackPageID))
255             Возвращает FText::Format( LOCTEXT("DefaultPageValueDisabledNotImplemented", "No '{0}' page default value implemented.\r\n" "Showing platform/platform group '{1}' fallback '{2}'.\r\n" "(See 'Audition' menu or 'MetaSound' Editor Preferences to change 'Audition Platform')."), FText::FromName(PageSettings->Name), FText::FromName(EditorSettings->GetAuditionPlatform()), FText::FromName(FallbackSettings->Name))
269   Объявляет — const FText InputDescription = Input->GetDescription();
270   Если (!InputDescription.IsEmpty())
272     Возвращает InputDescription
276 Возвращает Super::GetTooltipText()
```

<a id="sym-677807"></a>

## UMetasoundEditorGraphInputNode::GetTooltipText::__anon43c1d8680202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphInputNode.cpp, строка 236 · function

```
UMetasoundEditorGraphInputNode::GetTooltipText::__anon43c1d8680202(const FGuid& InDefaultPageID, FMetasoundFrontendLiteral)
```

Лямбда AST · строки 236–238

```
235 Захват лямбды — [&bPageDefaultImplemented, &BuildPageID]
237 Обновляет bPageDefaultImplemented операцией |= с InDefaultPageID == BuildPageID
```

<a id="sym-677808"></a>

## UMetasoundEditorGraphInputNode::EnableInteractWidgets

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphInputNode.cpp, строка 279 · function

```
bool UMetasoundEditorGraphInputNode::EnableInteractWidgets() const
```

AST · строки 279–304

```
281 Объявляет — using namespace Metasound::Frontend;
283 Если (Input)
285   Если (Input->GetVertexAccessType() == EMetasoundFrontendVertexAccessType::Value)
287     Объявляет — UMetasoundEditorGraph* Graph = CastChecked<UMetasoundEditorGraph>(GetGraph());
288     Возвращает !Graph->IsPreviewing()
291   Объявляет — bool bPageDefaultImplemented = false;
292   Объявляет — const FGuid& BuildPageID = Input->GetFrontendBuilderChecked().GetBuildPageID();
293   Если (UMetasoundEditorGraphMemberDefaultLiteral* Literal = Input->GetLiteral())
295     Вызывает Literal->IterateDefaults([&bPageDefaultImplemented, &BuildPageID](const FGuid& InDefaultPageID, FMetasoundFrontendLiteral) { bPageDefaultImplemented |= InDefaultPageID == BuildPageID; })
300   Возвращает bPageDefaultImplemented
303 Возвращает false
```

<a id="sym-677809"></a>

## UMetasoundEditorGraphInputNode::EnableInteractWidgets::__anon43c1d8680302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphInputNode.cpp, строка 296 · function

```
UMetasoundEditorGraphInputNode::EnableInteractWidgets::__anon43c1d8680302(const FGuid& InDefaultPageID, FMetasoundFrontendLiteral)
```

Лямбда AST · строки 296–298

```
295 Захват лямбды — [&bPageDefaultImplemented, &BuildPageID]
297 Обновляет bPageDefaultImplemented операцией |= с InDefaultPageID == BuildPageID
```

<a id="sym-677810"></a>

## Metasound::Editor::MemberDefaultsPrivate::GetPageSettingsByName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 38 · function

```
TMap<FName,const FMetaSoundPageSettings * > Metasound::Editor::MemberDefaultsPrivate::GetPageSettingsByName()
```

AST · строки 38–49

```
40 Объявляет — TMap<FName, const FMetaSoundPageSettings*> PageMap;
41 Если (const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>())
43   Вызывает Settings->IteratePageSettings([&PageMap](const FMetaSoundPageSettings& PageSettings) { PageMap.Add(PageSettings.Name, &PageSettings); })
48 Возвращает PageMap
```

<a id="sym-677811"></a>

## Metasound::Editor::MemberDefaultsPrivate::GetPageSettingsByName::__anon8d37ffa20102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 44 · function

```
Metasound::Editor::MemberDefaultsPrivate::GetPageSettingsByName::__anon8d37ffa20102(const FMetaSoundPageSettings& PageSettings)
```

Лямбда AST · строки 44–46

```
43 Захват лямбды — [&PageMap]
45 Вызывает PageMap.Add(PageSettings.Name, &PageSettings)
```

<a id="sym-677812"></a>

## Metasound::Editor::MemberDefaultsPrivate::GetPageSettingsByID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 51 · function

```
TMap<FGuid,const FMetaSoundPageSettings * > Metasound::Editor::MemberDefaultsPrivate::GetPageSettingsByID()
```

AST · строки 51–62

```
53 Объявляет — TMap<FGuid, const FMetaSoundPageSettings*> PageMap;
54 Если (const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>())
56   Вызывает Settings->IteratePageSettings([&PageMap](const FMetaSoundPageSettings& PageSettings) { PageMap.Add(PageSettings.UniqueId, &PageSettings); })
61 Возвращает PageMap
```

<a id="sym-677813"></a>

## Metasound::Editor::MemberDefaultsPrivate::GetPageSettingsByID::__anon8d37ffa20202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 57 · function

```
Metasound::Editor::MemberDefaultsPrivate::GetPageSettingsByID::__anon8d37ffa20202(const FMetaSoundPageSettings& PageSettings)
```

Лямбда AST · строки 57–59

```
56 Захват лямбды — [&PageMap]
58 Вызывает PageMap.Add(PageSettings.UniqueId, &PageSettings)
```

<a id="sym-677814"></a>

## Metasound::Editor::MemberDefaultsPrivate::InitDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 65 · function

```
void Metasound::Editor::MemberDefaultsPrivate::InitDefault(UMetasoundEditorGraphMemberDefaultLiteral & EditorLiteral,const FGuid & InPageID)
```

AST · строки 65–70

```
67 Объявляет — FMetasoundFrontendLiteral DefaultLiteral;
68 Вызывает DefaultLiteral.SetFromLiteral(Frontend::IDataTypeRegistry::Get().CreateDefaultLiteral(GetMetasoundDataTypeName<LiteralType>()))
69 Вызывает EditorLiteral.SetFromLiteral(DefaultLiteral, InPageID)
```

<a id="sym-677815"></a>

## Metasound::Editor::MemberDefaultsPrivate::IterateDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 73 · function

```
void Metasound::Editor::MemberDefaultsPrivate::IterateDefaults(TFunctionRef<void (const FGuid &,FMetasoundFrontendLiteral)> Iter,TFunctionRef<LiteralType (const MemberType &)> MemberToLiteral,const TArray<PageDefaultType> & Defaults)
```

AST · строки 73–81

```
75 Перебор — for (const PageDefaultType& PageDefault : Defaults)
77   Объявляет — FMetasoundFrontendLiteral Value;
78   Вызывает Value.Set(MemberToLiteral(PageDefault.Value))
79   Вызывает Iter(PageDefault.PageID, MoveTemp(Value))
```

<a id="sym-677816"></a>

## Metasound::Editor::MemberDefaultsPrivate::IterateDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 84 · function

```
void Metasound::Editor::MemberDefaultsPrivate::IterateDefaults(TFunctionRef<void (const FGuid &,FMetasoundFrontendLiteral)> Iter,const TArray<PageDefaultType> & Defaults)
```

AST · строки 84–92

```
86 Перебор — for (const PageDefaultType& PageDefault : Defaults)
88   Объявляет — FMetasoundFrontendLiteral Value;
89   Вызывает Value.Set(PageDefault.Value)
90   Вызывает Iter(PageDefault.PageID, MoveTemp(Value))
```

<a id="sym-677817"></a>

## Metasound::Editor::MemberDefaultsPrivate::RemoveDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 95 · function

```
bool Metasound::Editor::MemberDefaultsPrivate::RemoveDefault(const FGuid & InPageID,TArray<PageDefaultType> & OutDefaults)
```

AST · строки 95–101

```
97 Возвращает OutDefaults.RemoveAllSwap([&InPageID](const FMetasoundEditorMemberPageDefault& PageDefault) { return PageDefault.PageID == InPageID; }) > 0
```

<a id="sym-677818"></a>

## Metasound::Editor::MemberDefaultsPrivate::RemoveDefault::__anon8d37ffa20302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 98 · function

```
Metasound::Editor::MemberDefaultsPrivate::RemoveDefault::__anon8d37ffa20302(const FMetasoundEditorMemberPageDefault& PageDefault)
```

Лямбда AST · строки 98–100

```
97 Захват лямбды — [&InPageID]
99 Возвращает PageDefault.PageID == InPageID
```

<a id="sym-677819"></a>

## Metasound::Editor::MemberDefaultsPrivate::ResolvePageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 104 · function

```
void Metasound::Editor::MemberDefaultsPrivate::ResolvePageDefaults(TArray<PageDefaultType> & OutPageDefaults)
```

AST · строки 104–188

```
106 Объявляет — TMap<FName, const FMetaSoundPageSettings*> PageSettingsByName = MemberDefaultsPrivate::GetPageSettingsByName();
107 Если (OutPageDefaults.IsEmpty() || PageSettingsByName.IsEmpty() || PageSettingsByName.Num() == 1)
109   Вызывает OutPageDefaults.SetNum(1)
110   Записывает в OutPageDefaults.Last().PageName значение Frontend::DefaultPageName
111   Записывает в OutPageDefaults.Last().PageID значение Frontend::DefaultPageID
112   Завершает вызов без значения
118 Объявляет — TArray<FName> MissingPages;
119 Объявляет — TArray<FName> DuplicatePages;
121 Вызывает PageSettingsByName.GetKeys(MissingPages)
122 Цикл — for (int32 Index = OutPageDefaults.Num() - 1; Index >= 0; --Index)
124   Объявляет — const FName PageName = OutPageDefaults[Index].PageName;
125   Если (MissingPages.Remove(PageName) == 0)
127     Вызывает DuplicatePages.AddUnique(PageName)
132 Объявляет — auto InitPageDefault = [&PageSettingsByName](FName NewPageName, FMetasoundEditorMemberPageDefault& OutDefault) { const FMetaSoundPageSettings* NewPageSettings = PageSettingsByName.FindChecked(NewPageName); check(NewPageSettings); OutDefault.PageID = NewPageSettings->UniqueId; OutDefault.PageName = NewPageSettings->Name; };
140 Цикл — for (int32 Index = OutPageDefaults.Num() - 1; Index >= 0; --Index)
142   Объявляет — FMetasoundEditorMemberPageDefault& Default = OutPageDefaults[Index];
146   Если (const FMetaSoundPageSettings* PageSettings = PageSettingsByName.FindRef(Default.PageName))
148     Если (Default.PageID == PageSettings->UniqueId)
150       Объявляет — const bool bIsDuplicate = DuplicatePages.RemoveSwap(Default.PageName, EAllowShrinking::No) > 0;
151       Если (bIsDuplicate)
153         Вызывает OutPageDefaults.RemoveAtSwap(Index, EAllowShrinking::No)
156     Иначе
158       Записывает в Default.PageID значение PageSettings->UniqueId
165   Иначе
165     Если (Default.PageID == FMetasoundEditorMemberPageDefault::GetNewEntryID())
167       Если (MissingPages.IsEmpty())
169         Вызывает OutPageDefaults.RemoveAtSwap(Index, EAllowShrinking::No)
171       Иначе
173         Объявляет — const FName NewPageName = MissingPages.Pop();
174         Вызывает InitPageDefault(NewPageName, Default)
180 Если (MissingPages.Contains(Frontend::DefaultPageName))
182   Объявляет — PageDefaultType NewDefault;
183   Вызывает InitPageDefault(Frontend::DefaultPageName, NewDefault)
184   Вызывает OutPageDefaults.Add(MoveTemp(NewDefault))
187 Вызывает OutPageDefaults.Shrink()
```

<a id="sym-677820"></a>

## Metasound::Editor::MemberDefaultsPrivate::ResolvePageDefaults::__anon8d37ffa20402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 133 · function

```
Metasound::Editor::MemberDefaultsPrivate::ResolvePageDefaults::__anon8d37ffa20402(FName NewPageName, FMetasoundEditorMemberPageDefault& OutDefault)
```

Лямбда AST · строки 133–138

```
132 Захват лямбды — [&PageSettingsByName]
134 Объявляет — const FMetaSoundPageSettings* NewPageSettings = PageSettingsByName.FindChecked(NewPageName);
135 Вызывает check(NewPageSettings)
136 Записывает в OutDefault.PageID значение NewPageSettings->UniqueId
137 Записывает в OutDefault.PageName значение NewPageSettings->Name
```

<a id="sym-677821"></a>

## Metasound::Editor::MemberDefaultsPrivate::SortPageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 191 · function

```
void Metasound::Editor::MemberDefaultsPrivate::SortPageDefaults(TArray<PageDefaultType> & OutPageDefaults)
```

AST · строки 191–213

```
193 Объявляет — TMap<FGuid, int32> PageIDToSortOrder;
194 Объявляет — const UMetaSoundSettings* Settings = ::GetDefault<UMetaSoundSettings>();
195 Вызывает check(Settings)
197 Объявляет — constexpr bool bReverse = true;
198 Объявляет — int32 Index = Settings->GetProjectPageSettings().Num();
199 Вызывает Settings->IteratePageSettings([&PageIDToSortOrder, &Index](const FMetaSoundPageSettings& PageSettings) { PageIDToSortOrder.Add(PageSettings.UniqueId, Index); --Index; }, bReverse)
205 Вызывает Algo::SortBy(OutPageDefaults, [&PageIDToSortOrder, &OutPageDefaults](const PageDefaultType& PageDefault) -> int32 { if (const int32* SortValue = PageIDToSortOrder.Find(PageDefault.PageID)) { return *SortValue; } return FMath::Max(OutPageDefaults.Num() + 1, PageIDToSortOrder.Num() + 1); })
```

<a id="sym-677822"></a>

## Metasound::Editor::MemberDefaultsPrivate::SortPageDefaults::__anon8d37ffa20502

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 200 · function

```
Metasound::Editor::MemberDefaultsPrivate::SortPageDefaults::__anon8d37ffa20502(const FMetaSoundPageSettings& PageSettings)
```

Лямбда AST · строки 200–203

```
199 Захват лямбды — [&PageIDToSortOrder, &Index]
201 Вызывает PageIDToSortOrder.Add(PageSettings.UniqueId, Index)
202 Операция — --Index
```

<a id="sym-677823"></a>

## Metasound::Editor::MemberDefaultsPrivate::SortPageDefaults::__anon8d37ffa20602

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 206 · function

```
int32 Metasound::Editor::MemberDefaultsPrivate::SortPageDefaults::__anon8d37ffa20602(const PageDefaultType& PageDefault)
```

Лямбда AST · строки 206–212

```
205 Захват лямбды — [&PageIDToSortOrder, &OutPageDefaults]
207 Если (const int32* SortValue = PageIDToSortOrder.Find(PageDefault.PageID))
209   Возвращает *SortValue
211 Возвращает FMath::Max(OutPageDefaults.Num() + 1, PageIDToSortOrder.Num() + 1)
```

<a id="sym-677824"></a>

## Metasound::Editor::MemberDefaultsPrivate::SetFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 216 · function

```
void Metasound::Editor::MemberDefaultsPrivate::SetFromLiteral(const TFunctionRef<void (MemberType &)> SetMemberFunc,const FGuid & InPageID,TArray<PageDefaultType> & OutPageDefaults)
```

AST · строки 216–236

```
218 Объявляет — auto MatchesID = [&InPageID](const PageDefaultType& Default) { return Default.PageID == InPageID; };
219 Если (PageDefaultType* DefaultEntry = OutPageDefaults.FindByPredicate(MatchesID))
221   Вызывает SetMemberFunc(DefaultEntry->Value)
223 Иначе
225   Объявляет — PageDefaultType PageDefault(InPageID);
226   Объявляет — const UMetaSoundSettings* Settings = ::GetDefault<UMetaSoundSettings>();
227   Вызывает check(Settings)
228   Если (const FMetaSoundPageSettings* PageSettings = Settings->FindPageSettings(InPageID))
230     Записывает в PageDefault.PageName значение PageSettings->Name
231     Вызывает SetMemberFunc(PageDefault.Value)
232     Вызывает OutPageDefaults.Add(MoveTemp(PageDefault))
233     Вызывает SortPageDefaults(OutPageDefaults)
```

<a id="sym-677825"></a>

## Metasound::Editor::MemberDefaultsPrivate::SetFromLiteral::__anon8d37ffa20702

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 218 · function

```
Metasound::Editor::MemberDefaultsPrivate::SetFromLiteral::__anon8d37ffa20702(const PageDefaultType& Default)
```

Лямбда AST · строки 218–218

```
218 Захват лямбды — [&InPageID]
218 Возвращает Default.PageID == InPageID
```

<a id="sym-677826"></a>

## Metasound::Editor::MemberDefaultsPrivate::SetFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 239 · function

```
void Metasound::Editor::MemberDefaultsPrivate::SetFromLiteral(const FMetasoundFrontendLiteral & InLiteral,const FGuid & InPageID,TArray<PageDefaultType> & OutPageDefaults)
```

AST · строки 239–246

```
241 Объявляет — auto SetMemberFunc = [&InLiteral](MemberType& MemberValue) { InLiteral.TryGet(MemberValue); };
245 Вызывает SetFromLiteral<PageDefaultType, MemberType>(SetMemberFunc, InPageID, OutPageDefaults)
```

<a id="sym-677827"></a>

## Metasound::Editor::MemberDefaultsPrivate::SetFromLiteral::__anon8d37ffa20802

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 242 · function

```
Metasound::Editor::MemberDefaultsPrivate::SetFromLiteral::__anon8d37ffa20802(MemberType& MemberValue)
```

Лямбда AST · строки 242–244

```
241 Захват лямбды — [&InLiteral]
243 Вызывает InLiteral.TryGet(MemberValue)
```

<a id="sym-677828"></a>

## Metasound::Editor::MemberDefaultsPrivate::SynchronizePageDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 249 · function

```
bool Metasound::Editor::MemberDefaultsPrivate::SynchronizePageDefault(UMetasoundEditorGraphMember * Member,TFunctionRef<MemberType (const LiteralType &)> LiteralToMember,TFunctionRef<LiteralType (const MemberType &)> MemberToLiteral,TArray<PageDefaultType> & OutPageDefaults)
```

AST · строки 249–350

```
255 Объявляет — using namespace Frontend;
257 Объявляет — bool bModified = false;
258 Если (ensure(Member))
260   Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = Member->GetFrontendBuilderChecked();
261   Если (const FMetasoundFrontendClassInput* ClassInput = Builder.FindGraphInput(Member->GetMemberName()))
263     Объявляет — TMap<FGuid, const FMetasoundFrontendLiteral*> FrontendDefaults;
264     Вызывает Algo::Transform(ClassInput->GetDefaults(), FrontendDefaults, [](const FMetasoundFrontendClassInputDefault& Default) { return TPair<FGuid, const FMetasoundFrontendLiteral*>(Default.PageID, &Default.Literal); })
269     Объявляет — TMap<FGuid, const FMetaSoundPageSettings*> PageSettingsByID = MemberDefaultsPrivate::GetPageSettingsByID();
270     Объявляет — FMetasoundFrontendLiteral Value;
271     Цикл — for (int32 Index = OutPageDefaults.Num() - 1; Index >= 0; --Index)
273       Объявляет — PageDefaultType& Default = OutPageDefaults[Index];
274       Если (const FMetaSoundPageSettings* PageSettings = PageSettingsByID.FindRef(Default.PageID))
276         Если (const FMetasoundFrontendLiteral* FrontendLiteral = FrontendDefaults.FindRef(Default.PageID))
278           Объявляет — FMetasoundFrontendLiteral TestLiteral;
279           Если (FrontendLiteral->GetType() == EMetasoundFrontendLiteralType::None)
281             Вызывает TestLiteral.SetFromLiteral(IDataTypeRegistry::Get().CreateDefaultLiteral(ClassInput->TypeName))
283           Иначе
285             Записывает в TestLiteral значение *FrontendLiteral
287           Вызывает Value.Set(MemberToLiteral(Default.Value))
288           Если (!TestLiteral.IsEqual(Value))
290             Записывает в bModified значение true
292             Объявляет — LiteralType NewValue {};
293             Если (!TestLiteral.TryGet(NewValue))
295               Вызывает UE_LOGF(LogMetasoundEditor, Verbose, "Synchronizing Page Default: Setting member '%ls' (type '%ls') to literal value '%ls'. Type has changed or literal could not be set and will be set to type's default constructed value.", *Member->GetMemberName().ToString(), *Member->GetDataType().ToString(), *TestLiteral.ToString())
300             Записывает в Default.Value значение LiteralToMember(NewValue)
303           Если (Default.PageName != PageSettings->Name)
305             Записывает в bModified значение true
306             Записывает в Default.PageName значение PageSettings->Name
309           Вызывает FrontendDefaults.Remove(Default.PageID)
311         Иначе
313           Вызывает OutPageDefaults.RemoveAtSwap(Index, EAllowShrinking::No)
316       Иначе
318         Вызывает OutPageDefaults.RemoveAtSwap(Index, EAllowShrinking::No)
322     Перебор — for (const TPair<FGuid, const FMetasoundFrontendLiteral*>& Pair : FrontendDefaults)
324       Если (const FMetaSoundPageSettings* PageSettings = PageSettingsByID.FindRef(Pair.Key))
326         Записывает в bModified значение true
327         Объявляет — PageDefaultType NewPageDefault;
328         Записывает в NewPageDefault.PageID значение Pair.Key
329         Записывает в NewPageDefault.PageName значение PageSettings->Name
331         Объявляет — LiteralType NewValue;
332         Вызывает check(Pair.Value)
333         Вызывает ensure(Pair.Value->TryGet(NewValue))
335         Записывает в NewPageDefault.Value значение LiteralToMember(NewValue)
336         Вызывает OutPageDefaults.Add(MoveTemp(NewPageDefault))
340     Вызывает OutPageDefaults.Shrink()
344 Если (bModified)
346   Вызывает MemberDefaultsPrivate::SortPageDefaults<PageDefaultType>(OutPageDefaults)
349 Возвращает bModified
```

<a id="sym-677829"></a>

## Metasound::Editor::MemberDefaultsPrivate::SynchronizePageDefault::__anon8d37ffa20902

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 265 · function

```
Metasound::Editor::MemberDefaultsPrivate::SynchronizePageDefault::__anon8d37ffa20902(const FMetasoundFrontendClassInputDefault& Default)
```

Лямбда AST · строки 265–267

```
264 Захват лямбды — []
266 Возвращает TPair<FGuid, const FMetasoundFrontendLiteral*>(Default.PageID, &Default.Literal)
```

<a id="sym-677830"></a>

## Metasound::Editor::MemberDefaultsPrivate::SynchronizePageDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 353 · function

```
bool Metasound::Editor::MemberDefaultsPrivate::SynchronizePageDefault(UMetasoundEditorGraphMember * Member,TArray<PageDefaultType> & OutPageDefaults)
```

AST · строки 353–358

```
355 Объявляет — auto LiteralToMember = [](const LiteralType& Literal) -> MemberType { return Literal; };
356 Объявляет — auto MemberToLiteral = [](const MemberType& Literal) -> LiteralType { return Literal; };
357 Возвращает SynchronizePageDefault<PageDefaultType, MemberType, LiteralType>(Member, LiteralToMember, MemberToLiteral, OutPageDefaults)
```

<a id="sym-677831"></a>

## Metasound::Editor::MemberDefaultsPrivate::SynchronizePageDefault::__anon8d37ffa20a02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 355 · function

```
MemberType Metasound::Editor::MemberDefaultsPrivate::SynchronizePageDefault::__anon8d37ffa20a02(const LiteralType& Literal)
```

Лямбда AST · строки 355–355

```
355 Захват лямбды — []
355 Возвращает Literal
```

<a id="sym-677832"></a>

## Metasound::Editor::MemberDefaultsPrivate::SynchronizePageDefault::__anon8d37ffa20b02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 356 · function

```
LiteralType Metasound::Editor::MemberDefaultsPrivate::SynchronizePageDefault::__anon8d37ffa20b02(const MemberType& Literal)
```

Лямбда AST · строки 356–356

```
356 Захват лямбды — []
356 Возвращает Literal
```

<a id="sym-677833"></a>

## Metasound::Editor::MemberDefaultsPrivate::TryFindDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 361 · function

```
bool Metasound::Editor::MemberDefaultsPrivate::TryFindDefault(const TArray<PageDefaultType> & PageDefaults,const FGuid * InPageID,TFunctionRef<LiteralType (const MemberType &)> MemberToLiteral,FMetasoundFrontendLiteral & OutLiteral)
```

AST · строки 361–373

```
363 Объявляет — const FGuid PageID = InPageID ? *InPageID : Metasound::Frontend::DefaultPageID;
364 Объявляет — auto IsPageDefault = [&PageID](const PageDefaultType& PageDefault) { return PageDefault.PageID == PageID; };
365 Если (const PageDefaultType* PageDefaultPtr = PageDefaults.FindByPredicate(IsPageDefault))
367   Вызывает OutLiteral.Set(MemberToLiteral(PageDefaultPtr->Value))
368   Возвращает true
371 Записывает в OutLiteral значение { }
372 Возвращает false
```

<a id="sym-677834"></a>

## Metasound::Editor::MemberDefaultsPrivate::TryFindDefault::__anon8d37ffa20c02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 364 · function

```
Metasound::Editor::MemberDefaultsPrivate::TryFindDefault::__anon8d37ffa20c02(const PageDefaultType& PageDefault)
```

Лямбда AST · строки 364–364

```
364 Захват лямбды — [&PageID]
364 Возвращает PageDefault.PageID == PageID
```

<a id="sym-677835"></a>

## Metasound::Editor::MemberDefaultsPrivate::TryFindDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 376 · function

```
bool Metasound::Editor::MemberDefaultsPrivate::TryFindDefault(const TArray<PageDefaultType> & PageDefaults,const FGuid * InPageID,FMetasoundFrontendLiteral & OutLiteral)
```

AST · строки 376–380

```
378 Объявляет — auto MemberToLiteral = [](const MemberType& Member) -> LiteralType { return Member; };
379 Возвращает TryFindDefault<PageDefaultType, MemberType, LiteralType>(PageDefaults, InPageID, MemberToLiteral, OutLiteral)
```

<a id="sym-677836"></a>

## Metasound::Editor::MemberDefaultsPrivate::TryFindDefault::__anon8d37ffa20d02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 378 · function

```
LiteralType Metasound::Editor::MemberDefaultsPrivate::TryFindDefault::__anon8d37ffa20d02(const MemberType& Member)
```

Лямбда AST · строки 378–378

```
378 Захват лямбды — []
378 Возвращает Member
```

<a id="sym-677837"></a>

## UMetasoundEditorGraphMemberDefaultBool::GetLiteralType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 384 · function

```
EMetasoundFrontendLiteralType UMetasoundEditorGraphMemberDefaultBool::GetLiteralType() const
```

AST · строки 384–387

```
386 Возвращает EMetasoundFrontendLiteralType::Boolean
```

<a id="sym-677838"></a>

## UMetasoundEditorGraphMemberDefaultBool::InitDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 389 · function

```
void UMetasoundEditorGraphMemberDefaultBool::InitDefault(const FGuid & InPageID)
```

AST · строки 389–393

```
391 Объявляет — using namespace Metasound::Editor;
392 Вызывает MemberDefaultsPrivate::InitDefault<bool>(*this, InPageID)
```

<a id="sym-677839"></a>

## UMetasoundEditorGraphMemberDefaultBool::IterateDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 395 · function

```
void UMetasoundEditorGraphMemberDefaultBool::IterateDefaults(TFunctionRef<void (const FGuid &,FMetasoundFrontendLiteral)> Iter) const
```

AST · строки 395–400

```
397 Объявляет — using namespace Metasound::Editor;
398 Объявляет — auto MemberToLiteral = [](const FMetasoundEditorGraphMemberDefaultBoolRef& Ref) { return Ref.Value; };
399 Вызывает MemberDefaultsPrivate::IterateDefaults<FMetasoundEditorMemberPageDefaultBool, FMetasoundEditorGraphMemberDefaultBoolRef, bool>(Iter, MemberToLiteral, Defaults)
```

<a id="sym-677840"></a>

## UMetasoundEditorGraphMemberDefaultBool::IterateDefaults::__anon8d37ffa20e02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 398 · function

```
UMetasoundEditorGraphMemberDefaultBool::IterateDefaults::__anon8d37ffa20e02(const FMetasoundEditorGraphMemberDefaultBoolRef& Ref)
```

Лямбда AST · строки 398–398

```
398 Захват лямбды — []
398 Возвращает Ref.Value
```

<a id="sym-677841"></a>

## UMetasoundEditorGraphMemberDefaultBool::RemoveDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 402 · function

```
bool UMetasoundEditorGraphMemberDefaultBool::RemoveDefault(const FGuid & InPageID)
```

AST · строки 402–406

```
404 Объявляет — using namespace Metasound::Editor;
405 Возвращает MemberDefaultsPrivate::RemoveDefault(InPageID, Defaults)
```

<a id="sym-677842"></a>

## UMetasoundEditorGraphMemberDefaultBool::ResetDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 408 · function

```
void UMetasoundEditorGraphMemberDefaultBool::ResetDefaults()
```

AST · строки 408–412

```
410 Вызывает Defaults.Empty()
411 Вызывает InitDefault(Metasound::Frontend::DefaultPageID)
```

<a id="sym-677843"></a>

## UMetasoundEditorGraphMemberDefaultBool::ResolvePageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 414 · function

```
void UMetasoundEditorGraphMemberDefaultBool::ResolvePageDefaults()
```

AST · строки 414–418

```
416 Объявляет — using namespace Metasound::Editor;
417 Вызывает MemberDefaultsPrivate::ResolvePageDefaults(Defaults)
```

<a id="sym-677844"></a>

## UMetasoundEditorGraphMemberDefaultBool::SetFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 420 · function

```
void UMetasoundEditorGraphMemberDefaultBool::SetFromLiteral(const FMetasoundFrontendLiteral & InLiteral,const FGuid & InPageID)
```

AST · строки 420–430

```
422 Объявляет — using namespace Metasound::Editor;
423 Объявляет — auto SetLiteral = [&InLiteral](FMetasoundEditorGraphMemberDefaultBoolRef& OutRef) { bool bValue = false; InLiteral.TryGet(bValue); OutRef.Value = bValue; };
429 Вызывает MemberDefaultsPrivate::SetFromLiteral<FMetasoundEditorMemberPageDefaultBool, FMetasoundEditorGraphMemberDefaultBoolRef>(SetLiteral, InPageID, Defaults)
```

<a id="sym-677845"></a>

## UMetasoundEditorGraphMemberDefaultBool::SetFromLiteral::__anon8d37ffa20f02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 424 · function

```
UMetasoundEditorGraphMemberDefaultBool::SetFromLiteral::__anon8d37ffa20f02(FMetasoundEditorGraphMemberDefaultBoolRef& OutRef)
```

Лямбда AST · строки 424–428

```
423 Захват лямбды — [&InLiteral]
425 Объявляет — bool bValue = false;
426 Вызывает InLiteral.TryGet(bValue)
427 Записывает в OutRef.Value значение bValue
```

<a id="sym-677846"></a>

## UMetasoundEditorGraphMemberDefaultBool::SortPageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 432 · function

```
void UMetasoundEditorGraphMemberDefaultBool::SortPageDefaults()
```

AST · строки 432–436

```
434 Объявляет — using namespace Metasound::Editor;
435 Вызывает MemberDefaultsPrivate::SortPageDefaults(Defaults)
```

<a id="sym-677847"></a>

## UMetasoundEditorGraphMemberDefaultBool::Synchronize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 438 · function

```
bool UMetasoundEditorGraphMemberDefaultBool::Synchronize()
```

AST · строки 438–458

```
440 Объявляет — using namespace Metasound::Editor;
441 Объявляет — auto LiteralToMember = [](bool bValue) { FMetasoundEditorGraphMemberDefaultBoolRef Ref; Ref.Value = bValue; return Ref; };
448 Объявляет — auto MemberToLiteral = [](const FMetasoundEditorGraphMemberDefaultBoolRef& Ref) { return Ref.Value; };
453 Возвращает MemberDefaultsPrivate::SynchronizePageDefault<FMetasoundEditorMemberPageDefaultBool, FMetasoundEditorGraphMemberDefaultBoolRef, bool>( FindMember(), LiteralToMember, MemberToLiteral, Defaults)
```

<a id="sym-677848"></a>

## UMetasoundEditorGraphMemberDefaultBool::Synchronize::__anon8d37ffa21002

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 442 · function

```
UMetasoundEditorGraphMemberDefaultBool::Synchronize::__anon8d37ffa21002(bool bValue)
```

Лямбда AST · строки 442–446

```
441 Захват лямбды — []
443 Объявляет — FMetasoundEditorGraphMemberDefaultBoolRef Ref;
444 Записывает в Ref.Value значение bValue
445 Возвращает Ref
```

<a id="sym-677849"></a>

## UMetasoundEditorGraphMemberDefaultBool::Synchronize::__anon8d37ffa21102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 449 · function

```
UMetasoundEditorGraphMemberDefaultBool::Synchronize::__anon8d37ffa21102(const FMetasoundEditorGraphMemberDefaultBoolRef& Ref)
```

Лямбда AST · строки 449–451

```
448 Захват лямбды — []
450 Возвращает Ref.Value
```

<a id="sym-677850"></a>

## UMetasoundEditorGraphMemberDefaultBool::TryFindDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 460 · function

```
bool UMetasoundEditorGraphMemberDefaultBool::TryFindDefault(FMetasoundFrontendLiteral & OutLiteral,const FGuid * InPageID) const
```

AST · строки 460–469

```
462 Объявляет — using namespace Metasound::Editor;
463 Объявляет — auto MemberToLiteral = [](const FMetasoundEditorGraphMemberDefaultBoolRef& Ref) { return Ref.Value; };
464 Возвращает MemberDefaultsPrivate::TryFindDefault<FMetasoundEditorMemberPageDefaultBool, FMetasoundEditorGraphMemberDefaultBoolRef, bool>( Defaults, InPageID, MemberToLiteral, OutLiteral)
```

<a id="sym-677851"></a>

## UMetasoundEditorGraphMemberDefaultBool::TryFindDefault::__anon8d37ffa21202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 463 · function

```
UMetasoundEditorGraphMemberDefaultBool::TryFindDefault::__anon8d37ffa21202(const FMetasoundEditorGraphMemberDefaultBoolRef& Ref)
```

Лямбда AST · строки 463–463

```
463 Захват лямбды — []
463 Возвращает Ref.Value
```

<a id="sym-677852"></a>

## UMetasoundEditorGraphMemberDefaultBool::UpdatePreviewInstance

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 471 · function

```
void UMetasoundEditorGraphMemberDefaultBool::UpdatePreviewInstance(const Metasound::FVertexName & InParameterName,TScriptInterface<IAudioParameterControllerInterface> & InParameterInterface) const
```

AST · строки 471–478

```
473 Объявляет — FGuid PageID;
474 Если (TryGetPreviewPageID(PageID))
476   Вызывает InParameterInterface->SetBoolParameter(InParameterName, GetDefaultAs<bool>(PageID))
```

<a id="sym-677853"></a>

## UMetasoundEditorGraphMemberDefaultBoolArray::GetLiteralType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 480 · function

```
EMetasoundFrontendLiteralType UMetasoundEditorGraphMemberDefaultBoolArray::GetLiteralType() const
```

AST · строки 480–483

```
482 Возвращает EMetasoundFrontendLiteralType::BooleanArray
```

<a id="sym-677854"></a>

## UMetasoundEditorGraphMemberDefaultBoolArray::InitDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 485 · function

```
void UMetasoundEditorGraphMemberDefaultBoolArray::InitDefault(const FGuid & InPageID)
```

AST · строки 485–489

```
487 Объявляет — using namespace Metasound::Editor;
488 Вызывает MemberDefaultsPrivate::InitDefault<TArray<bool>>(*this, InPageID)
```

<a id="sym-677855"></a>

## UMetasoundEditorGraphMemberDefaultBoolArray::IterateDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 491 · function

```
void UMetasoundEditorGraphMemberDefaultBoolArray::IterateDefaults(TFunctionRef<void (const FGuid &,FMetasoundFrontendLiteral)> Iter) const
```

AST · строки 491–501

```
493 Объявляет — using namespace Metasound::Editor;
494 Объявляет — auto MemberToLiteral = [](const TArray<FMetasoundEditorGraphMemberDefaultBoolRef>& MemberValues) { TArray<bool> LiteralValues; Algo::Transform(MemberValues, LiteralValues, [](const FMetasoundEditorGraphMemberDefaultBoolRef& Ref) { return Ref.Value; }); return LiteralValues; };
500 Вызывает MemberDefaultsPrivate::IterateDefaults<FMetasoundEditorMemberPageDefaultBoolArray, TArray<FMetasoundEditorGraphMemberDefaultBoolRef>, TArray<bool>>(Iter, MemberToLiteral, Defaults)
```

<a id="sym-677856"></a>

## UMetasoundEditorGraphMemberDefaultBoolArray::IterateDefaults::__anon8d37ffa21302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 495 · function

```
UMetasoundEditorGraphMemberDefaultBoolArray::IterateDefaults::__anon8d37ffa21302(const TArray<FMetasoundEditorGraphMemberDefaultBoolRef>& MemberValues)
```

Лямбда AST · строки 495–499

```
494 Захват лямбды — []
496 Объявляет — TArray<bool> LiteralValues;
497 Вызывает Algo::Transform(MemberValues, LiteralValues, [](const FMetasoundEditorGraphMemberDefaultBoolRef& Ref) { return Ref.Value; })
498 Возвращает LiteralValues
```

<a id="sym-677857"></a>

## UMetasoundEditorGraphMemberDefaultBoolArray::IterateDefaults::__anon8d37ffa21302::__anon8d37ffa21402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 497 · function

```
UMetasoundEditorGraphMemberDefaultBoolArray::IterateDefaults::__anon8d37ffa21302::__anon8d37ffa21402(const FMetasoundEditorGraphMemberDefaultBoolRef& Ref)
```

Лямбда AST · строки 497–497

```
497 Захват лямбды — []
497 Возвращает Ref.Value
```

<a id="sym-677858"></a>

## UMetasoundEditorGraphMemberDefaultBoolArray::RemoveDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 503 · function

```
bool UMetasoundEditorGraphMemberDefaultBoolArray::RemoveDefault(const FGuid & InPageID)
```

AST · строки 503–507

```
505 Объявляет — using namespace Metasound::Editor;
506 Возвращает MemberDefaultsPrivate::RemoveDefault(InPageID, Defaults)
```

<a id="sym-677859"></a>

## UMetasoundEditorGraphMemberDefaultBoolArray::ResetDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 509 · function

```
void UMetasoundEditorGraphMemberDefaultBoolArray::ResetDefaults()
```

AST · строки 509–513

```
511 Вызывает Defaults.Empty()
512 Вызывает InitDefault(Metasound::Frontend::DefaultPageID)
```

<a id="sym-677860"></a>

## UMetasoundEditorGraphMemberDefaultBoolArray::ResolvePageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 515 · function

```
void UMetasoundEditorGraphMemberDefaultBoolArray::ResolvePageDefaults()
```

AST · строки 515–519

```
517 Объявляет — using namespace Metasound::Editor;
518 Вызывает MemberDefaultsPrivate::ResolvePageDefaults(Defaults)
```

<a id="sym-677861"></a>

## UMetasoundEditorGraphMemberDefaultBoolArray::SetFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 521 · function

```
void UMetasoundEditorGraphMemberDefaultBoolArray::SetFromLiteral(const FMetasoundFrontendLiteral & InLiteral,const FGuid & InPageID)
```

AST · строки 521–538

```
523 Объявляет — using namespace Metasound::Editor;
525 Объявляет — auto SetLiteral = [&InLiteral](TArray<FMetasoundEditorGraphMemberDefaultBoolRef>& OutRefs) { OutRefs.Reset(); TArray<bool> Values; InLiteral.TryGet(Values); Algo::Transform(Values, OutRefs, [](bool Value) { FMetasoundEditorGraphMemberDefaultBoolRef Ref; Ref.Value = Value; return Ref; }); };
537 Вызывает MemberDefaultsPrivate::SetFromLiteral<FMetasoundEditorMemberPageDefaultBoolArray, TArray<FMetasoundEditorGraphMemberDefaultBoolRef>>(SetLiteral, InPageID, Defaults)
```

<a id="sym-677862"></a>

## UMetasoundEditorGraphMemberDefaultBoolArray::SetFromLiteral::__anon8d37ffa21502

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 526 · function

```
UMetasoundEditorGraphMemberDefaultBoolArray::SetFromLiteral::__anon8d37ffa21502(TArray<FMetasoundEditorGraphMemberDefaultBoolRef>& OutRefs)
```

Лямбда AST · строки 526–536

```
525 Захват лямбды — [&InLiteral]
527 Вызывает OutRefs.Reset()
528 Объявляет — TArray<bool> Values;
529 Вызывает InLiteral.TryGet(Values)
530 Вызывает Algo::Transform(Values, OutRefs, [](bool Value) { FMetasoundEditorGraphMemberDefaultBoolRef Ref; Ref.Value = Value; return Ref; })
```

<a id="sym-677863"></a>

## UMetasoundEditorGraphMemberDefaultBoolArray::SetFromLiteral::__anon8d37ffa21502::__anon8d37ffa21602

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 531 · function

```
UMetasoundEditorGraphMemberDefaultBoolArray::SetFromLiteral::__anon8d37ffa21502::__anon8d37ffa21602(bool Value)
```

Лямбда AST · строки 531–535

```
530 Захват лямбды — []
532 Объявляет — FMetasoundEditorGraphMemberDefaultBoolRef Ref;
533 Записывает в Ref.Value значение Value
534 Возвращает Ref
```

<a id="sym-677864"></a>

## UMetasoundEditorGraphMemberDefaultBoolArray::SortPageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 540 · function

```
void UMetasoundEditorGraphMemberDefaultBoolArray::SortPageDefaults()
```

AST · строки 540–544

```
542 Объявляет — using namespace Metasound::Editor;
543 Вызывает MemberDefaultsPrivate::SortPageDefaults<FMetasoundEditorMemberPageDefaultBoolArray>(Defaults)
```

<a id="sym-677865"></a>

## UMetasoundEditorGraphMemberDefaultBoolArray::Synchronize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 546 · function

```
bool UMetasoundEditorGraphMemberDefaultBoolArray::Synchronize()
```

AST · строки 546–569

```
548 Объявляет — using namespace Metasound::Editor;
550 Объявляет — auto LiteralToMember = [](const TArray<bool>& Values) { TArray<FMetasoundEditorGraphMemberDefaultBoolRef> DefaultValues; Algo::Transform(Values, DefaultValues, [](bool Value) { FMetasoundEditorGraphMemberDefaultBoolRef Ref; Ref.Value = Value; return Ref; }); return DefaultValues; };
557 Объявляет — auto MemberToLiteral = [](const TArray<FMetasoundEditorGraphMemberDefaultBoolRef>& Values) { TArray<bool> DefaultValues; Algo::Transform(Values, DefaultValues, [](const FMetasoundEditorGraphMemberDefaultBoolRef& Ref) { return Ref.Value; }); return DefaultValues; };
564 Возвращает MemberDefaultsPrivate::SynchronizePageDefault<FMetasoundEditorMemberPageDefaultBoolArray, TArray<FMetasoundEditorGraphMemberDefaultBoolRef>, TArray<bool>>( FindMember(), LiteralToMember, MemberToLiteral, Defaults)
```

<a id="sym-677866"></a>

## UMetasoundEditorGraphMemberDefaultBoolArray::Synchronize::__anon8d37ffa21702

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 551 · function

```
UMetasoundEditorGraphMemberDefaultBoolArray::Synchronize::__anon8d37ffa21702(const TArray<bool>& Values)
```

Лямбда AST · строки 551–555

```
550 Захват лямбды — []
552 Объявляет — TArray<FMetasoundEditorGraphMemberDefaultBoolRef> DefaultValues;
553 Вызывает Algo::Transform(Values, DefaultValues, [](bool Value) { FMetasoundEditorGraphMemberDefaultBoolRef Ref; Ref.Value = Value; return Ref; })
554 Возвращает DefaultValues
```

<a id="sym-677867"></a>

## UMetasoundEditorGraphMemberDefaultBoolArray::Synchronize::__anon8d37ffa21702::__anon8d37ffa21802

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 553 · function

```
UMetasoundEditorGraphMemberDefaultBoolArray::Synchronize::__anon8d37ffa21702::__anon8d37ffa21802(bool Value)
```

Лямбда AST · строки 553–553

```
553 Захват лямбды — []
553 Объявляет — FMetasoundEditorGraphMemberDefaultBoolRef Ref;
553 Записывает в Ref.Value значение Value
553 Возвращает Ref
```

<a id="sym-677868"></a>

## UMetasoundEditorGraphMemberDefaultBoolArray::Synchronize::__anon8d37ffa21902

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 558 · function

```
UMetasoundEditorGraphMemberDefaultBoolArray::Synchronize::__anon8d37ffa21902(const TArray<FMetasoundEditorGraphMemberDefaultBoolRef>& Values)
```

Лямбда AST · строки 558–562

```
557 Захват лямбды — []
559 Объявляет — TArray<bool> DefaultValues;
560 Вызывает Algo::Transform(Values, DefaultValues, [](const FMetasoundEditorGraphMemberDefaultBoolRef& Ref) { return Ref.Value; })
561 Возвращает DefaultValues
```

<a id="sym-677869"></a>

## UMetasoundEditorGraphMemberDefaultBoolArray::Synchronize::__anon8d37ffa21902::__anon8d37ffa21a02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 560 · function

```
UMetasoundEditorGraphMemberDefaultBoolArray::Synchronize::__anon8d37ffa21902::__anon8d37ffa21a02(const FMetasoundEditorGraphMemberDefaultBoolRef& Ref)
```

Лямбда AST · строки 560–560

```
560 Захват лямбды — []
560 Возвращает Ref.Value
```

<a id="sym-677870"></a>

## UMetasoundEditorGraphMemberDefaultBoolArray::TryFindDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 571 · function

```
bool UMetasoundEditorGraphMemberDefaultBoolArray::TryFindDefault(FMetasoundFrontendLiteral & OutLiteral,const FGuid * InPageID) const
```

AST · строки 571–581

```
573 Объявляет — using namespace Metasound::Editor;
574 Объявляет — auto MemberToLiteral = [](const TArray<FMetasoundEditorGraphMemberDefaultBoolRef>& Refs) { TArray<bool> Values; Algo::Transform(Refs, Values, [](const FMetasoundEditorGraphMemberDefaultBoolRef& Ref) { return Ref.Value; }); return Values; };
580 Возвращает MemberDefaultsPrivate::TryFindDefault<FMetasoundEditorMemberPageDefaultBoolArray, TArray<FMetasoundEditorGraphMemberDefaultBoolRef>, TArray<bool>>(Defaults, InPageID, MemberToLiteral, OutLiteral)
```

<a id="sym-677871"></a>

## UMetasoundEditorGraphMemberDefaultBoolArray::TryFindDefault::__anon8d37ffa21b02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 575 · function

```
UMetasoundEditorGraphMemberDefaultBoolArray::TryFindDefault::__anon8d37ffa21b02(const TArray<FMetasoundEditorGraphMemberDefaultBoolRef>& Refs)
```

Лямбда AST · строки 575–579

```
574 Захват лямбды — []
576 Объявляет — TArray<bool> Values;
577 Вызывает Algo::Transform(Refs, Values, [](const FMetasoundEditorGraphMemberDefaultBoolRef& Ref) { return Ref.Value; })
578 Возвращает Values
```

<a id="sym-677872"></a>

## UMetasoundEditorGraphMemberDefaultBoolArray::TryFindDefault::__anon8d37ffa21b02::__anon8d37ffa21c02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 577 · function

```
UMetasoundEditorGraphMemberDefaultBoolArray::TryFindDefault::__anon8d37ffa21b02::__anon8d37ffa21c02(const FMetasoundEditorGraphMemberDefaultBoolRef& Ref)
```

Лямбда AST · строки 577–577

```
577 Захват лямбды — []
577 Возвращает Ref.Value
```

<a id="sym-677873"></a>

## UMetasoundEditorGraphMemberDefaultBoolArray::UpdatePreviewInstance

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 583 · function

```
void UMetasoundEditorGraphMemberDefaultBoolArray::UpdatePreviewInstance(const Metasound::FVertexName & InParameterName,TScriptInterface<IAudioParameterControllerInterface> & InParameterInterface) const
```

AST · строки 583–590

```
585 Объявляет — FGuid PageID;
586 Если (TryGetPreviewPageID(PageID))
588   Вызывает InParameterInterface->SetBoolArrayParameter(InParameterName, GetDefaultAs<TArray<bool>>(PageID))
```

<a id="sym-677874"></a>

## UMetasoundEditorGraphMemberDefaultFloat::ClampDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 592 · function

```
void UMetasoundEditorGraphMemberDefaultFloat::ClampDefaults()
```

AST · строки 592–605

```
594 Объявляет — using namespace Metasound::Editor;
596 Перебор — for (FMetasoundEditorMemberPageDefaultFloat& PageDefault : Defaults)
598   Объявляет — const float ClampedValue = FMath::Clamp(PageDefault.Value, Range.X, Range.Y);
599   Если (!FMath::IsNearlyEqual(PageDefault.Value, ClampedValue))
601     Записывает в PageDefault.Value значение ClampedValue
602     Вызывает OnDefaultValueChanged.Broadcast(PageDefault.PageID, PageDefault.Value)
```

<a id="sym-677875"></a>

## UMetasoundEditorGraphMemberDefaultFloat::GetLiteralType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 607 · function

```
EMetasoundFrontendLiteralType UMetasoundEditorGraphMemberDefaultFloat::GetLiteralType() const
```

AST · строки 607–610

```
609 Возвращает EMetasoundFrontendLiteralType::Float
```

<a id="sym-677876"></a>

## UMetasoundEditorGraphMemberDefaultFloat::InitDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 612 · function

```
void UMetasoundEditorGraphMemberDefaultFloat::InitDefault(const FGuid & InPageID)
```

AST · строки 612–616

```
614 Объявляет — using namespace Metasound::Editor;
615 Вызывает MemberDefaultsPrivate::InitDefault<float>(*this, InPageID)
```

<a id="sym-677877"></a>

## UMetasoundEditorGraphMemberDefaultFloat::MigrateProperties

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 619 · function

```
bool UMetasoundEditorGraphMemberDefaultFloat::MigrateProperties()
```

AST · строки 619–648

```
621 Объявляет — using namespace Metasound::Editor;
622 Объявляет — using namespace Metasound::Frontend;
624 Объявляет — bool bMigrated = false;
626 Объявляет — FMetasoundAssetBase& MetaSound = FGraphBuilder::GetOutermostMetaSoundChecked(*this);
627 Объявляет — const FMetasoundFrontendDocument& Document = MetaSound.GetConstDocumentChecked();
631 Объявляет — bool bIsPreset = Document.RootGraph.PresetOptions.bIsPreset;
632 Если (!bIsPreset)
634   Объявляет — const UStruct* Struct = Document.Template.GetScriptStruct();
635   Записывает в bIsPreset значение Struct && Struct->IsChildOf(FPresetTemplate::StaticStruct())
638 Если (bIsPreset)
640   Если (WidgetType != EMetasoundMemberDefaultWidget::None)
642     Записывает в WidgetType значение EMetasoundMemberDefaultWidget::None
643     Записывает в bMigrated значение true
647 Возвращает bMigrated
```

<a id="sym-677878"></a>

## UMetasoundEditorGraphMemberDefaultFloat::Initialize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 651 · function

```
void UMetasoundEditorGraphMemberDefaultFloat::Initialize()
```

AST · строки 651–680

```
653 Объявляет — using namespace Metasound::Editor;
654 Объявляет — using namespace Metasound::Frontend;
656 Объявляет — FMetasoundAssetBase& MetaSound = FGraphBuilder::GetOutermostMetaSoundChecked(*this);
657 Объявляет — const FMetaSoundFrontendDocumentBuilder& Builder = IDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(MetaSound.GetOwningAsset());
658 Объявляет — const bool bIsPreset = Builder.IsPreset();
661 Если (!bIsPreset)
663   Если (const UMetasoundEditorSettings* EditorSettings = ::GetDefault<UMetasoundEditorSettings>())
665     Записывает в WidgetType значение EditorSettings->DefaultInputWidgetType
672 Иначе
674   Если (WidgetType != EMetasoundMemberDefaultWidget::None)
676     Записывает в ClampDefault значение true
677     Записывает в WidgetType значение EMetasoundMemberDefaultWidget::None
```

<a id="sym-677879"></a>

## UMetasoundEditorGraphMemberDefaultFloat::IterateDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 682 · function

```
void UMetasoundEditorGraphMemberDefaultFloat::IterateDefaults(TFunctionRef<void (const FGuid &,FMetasoundFrontendLiteral)> Iter) const
```

AST · строки 682–686

```
684 Объявляет — using namespace Metasound::Editor;
685 Вызывает MemberDefaultsPrivate::IterateDefaults<FMetasoundEditorMemberPageDefaultFloat>(Iter, Defaults)
```

<a id="sym-677880"></a>

## UMetasoundEditorGraphMemberDefaultFloat::ForceRefresh

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 688 · function

```
void UMetasoundEditorGraphMemberDefaultFloat::ForceRefresh()
```

AST · строки 688–702

```
690 Объявляет — using namespace Metasound::Editor;
692 Вызывает OnRangeChanged.Broadcast(Range)
693 Перебор — for (FMetasoundEditorMemberPageDefaultFloat& PageDefault : Defaults)
695   Объявляет — const float ClampedFloat = FMath::Clamp(PageDefault.Value, Range.X, Range.Y);
696   Записывает в PageDefault.Value значение ClampedFloat
701 Вызывает SetInitialRange()
```

<a id="sym-677881"></a>

## UMetasoundEditorGraphMemberDefaultFloat::UpdatePreviewInstance

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 704 · function

```
void UMetasoundEditorGraphMemberDefaultFloat::UpdatePreviewInstance(const Metasound::FVertexName & InParameterName,TScriptInterface<IAudioParameterControllerInterface> & InParameterInterface) const
```

AST · строки 704–711

```
706 Объявляет — FGuid PageID;
707 Если (TryGetPreviewPageID(PageID))
709   Вызывает InParameterInterface->SetFloatParameter(InParameterName, GetDefaultAs<float>(PageID))
```

<a id="sym-677882"></a>

## UMetasoundEditorGraphMemberDefaultFloat::PostEditChangeChainProperty

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 713 · function

```
void UMetasoundEditorGraphMemberDefaultFloat::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 713–846

```
715 Объявляет — using namespace Metasound::Editor;
717 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
718 Если (PropertyName.IsEqual(GET_MEMBER_NAME_CHECKED(UMetasoundEditorGraphMemberDefaultFloat, WidgetType)) || PropertyName.IsEqual(GET_MEMBER_NAME_CHECKED(UMetasoundEditorGraphMemberDefaultFloat, WidgetUnitValueType)))
722   Если (WidgetUnitValueType == EAudioUnitsValueType::Volume && VolumeWidgetUseLinearOutput)
724     Записывает в VolumeWidgetDecibelRange значение FVector2D(Audio::ConvertToDecibels(Range.X), Audio::ConvertToDecibels(Range.Y))
726   Иначе
726     Если (WidgetUnitValueType == EAudioUnitsValueType::Frequency)
729       Если (Range.Equals(FVector2D(0.0f, 1.0f)))
731         Вызывает SetRange(FVector2D(MIN_FILTER_FREQUENCY, MAX_FILTER_FREQUENCY))
734     Иначе
736       Вызывает SetInitialRange()
740   Если (WidgetType == EMetasoundMemberDefaultWidget::None)
742     Записывает в ClampDefault значение true
744   Вызывает OnClampChanged.Broadcast(ClampDefault)
746 Иначе
746   Если (PropertyName.IsEqual(GET_MEMBER_NAME_CHECKED(UMetasoundEditorGraphMemberDefaultFloat, ClampDefault)))
748     Вызывает SetInitialRange()
749     Вызывает OnClampChanged.Broadcast(ClampDefault)
751   Иначе
751     Если (PropertyName.IsEqual(GET_MEMBER_NAME_CHECKED(UMetasoundEditorGraphMemberDefaultFloat, VolumeWidgetUseLinearOutput)))
753       Перебор — for (FMetasoundEditorMemberPageDefaultFloat& PageDefault : Defaults)
755         Если (VolumeWidgetUseLinearOutput)
758           Объявляет — float DbDefault = PageDefault.Value;
759           Записывает в VolumeWidgetDecibelRange значение Range
760           Записывает в Range значение FVector2D(Audio::ConvertToLinear(VolumeWidgetDecibelRange.X), Audio::ConvertToLinear(VolumeWidgetDecibelRange.Y))
761           Записывает в PageDefault.Value значение Audio::ConvertToLinear(DbDefault)
763         Иначе
766           Записывает в Range значение VolumeWidgetDecibelRange
767           Записывает в PageDefault.Value значение Audio::ConvertToDecibels(PageDefault.Value)
771     Иначе
773       Объявляет — FName ChildPropertyName;
774       Если (const FEditPropertyChain::TDoubleLinkedListNode* MemberNode = PropertyChangedEvent.PropertyChain.GetActiveMemberNode())
776         Если (const FProperty* ChildProperty = MemberNode->GetValue())
778           Записывает в ChildPropertyName значение ChildProperty->GetFName()
782       Если (ChildPropertyName.IsEqual(GET_MEMBER_NAME_CHECKED(UMetasoundEditorGraphMemberDefaultFloat, Range)))
784         Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
786           Если (WidgetType != EMetasoundMemberDefaultWidget::None && WidgetUnitValueType == EAudioUnitsValueType::Volume)
789             Если (VolumeWidgetUseLinearOutput)
791               Записывает в Range.X значение FMath::Max(Range.X, Audio::ConvertToLinear(SAudioVolumeRadialSlider::MinDbValue))
792               Записывает в Range.Y значение FMath::Min(Range.Y, Audio::ConvertToLinear(SAudioVolumeRadialSlider::MaxDbValue))
793               Если (Range.X > Range.Y)
795                 Записывает в Range.Y значение Range.X
797               Записывает в VolumeWidgetDecibelRange значение FVector2D(Audio::ConvertToDecibels(Range.X), Audio::ConvertToDecibels(Range.Y))
798               Вызывает OnRangeChanged.Broadcast(VolumeWidgetDecibelRange)
799               Вызывает ClampDefaults()
802           Иначе
805             Если (Range.X > Range.Y)
807               Вызывает SetRange(FVector2D(Range.X, FMath::Max(Range.X, Range.Y)))
809             Иначе
811               Вызывает ForceRefresh()
816       Иначе
816         Если (ChildPropertyName.IsEqual(GET_MEMBER_NAME_CHECKED(UMetasoundEditorGraphMemberDefaultFloat, VolumeWidgetDecibelRange)))
818           Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
820             Записывает в VolumeWidgetDecibelRange.X значение FMath::Max(VolumeWidgetDecibelRange.X, SAudioVolumeRadialSlider::MinDbValue)
821             Записывает в VolumeWidgetDecibelRange.Y значение FMath::Min(VolumeWidgetDecibelRange.Y, SAudioVolumeRadialSlider::MaxDbValue)
822             Вызывает SetRange(FVector2D(Audio::ConvertToLinear(VolumeWidgetDecibelRange.X), Audio::ConvertToLinear(VolumeWidgetDecibelRange.Y)))
828 Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
830   Объявляет — UMetasoundEditorGraphMember* Member = FindMember();
831   Если (ensure(Member))
833     Объявляет — FMetasoundFrontendDocumentModifyContext& ModifyContext = FGraphBuilder::GetOutermostMetaSoundChecked(*Member).GetModifyContext();
836     Объявляет — const TArray<UMetasoundEditorGraphMemberNode*> MemberNodes = Member->GetNodes();
837     Объявляет — TSet<FGuid> NodesToRefresh;
838     Вызывает Algo::Transform(MemberNodes, NodesToRefresh, [](const UMetasoundEditorGraphMemberNode* MemberNode) { return MemberNode->GetNodeID(); })
841     Вызывает ModifyContext.AddNodeIDsModified({ NodesToRefresh })
845 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
```

<a id="sym-677883"></a>

## UMetasoundEditorGraphMemberDefaultFloat::PostEditChangeChainProperty::__anon8d37ffa21d02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 838 · function

```
UMetasoundEditorGraphMemberDefaultFloat::PostEditChangeChainProperty::__anon8d37ffa21d02(const UMetasoundEditorGraphMemberNode* MemberNode)
```

Лямбда AST · строки 838–838

```
838 Захват лямбды — []
838 Возвращает MemberNode->GetNodeID()
```

<a id="sym-677884"></a>

## UMetasoundEditorGraphMemberDefaultFloat::RemoveDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 848 · function

```
bool UMetasoundEditorGraphMemberDefaultFloat::RemoveDefault(const FGuid & InPageID)
```

AST · строки 848–852

```
850 Объявляет — using namespace Metasound::Editor;
851 Возвращает MemberDefaultsPrivate::RemoveDefault(InPageID, Defaults)
```

<a id="sym-677885"></a>

## UMetasoundEditorGraphMemberDefaultFloat::ResetDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 854 · function

```
void UMetasoundEditorGraphMemberDefaultFloat::ResetDefaults()
```

AST · строки 854–858

```
856 Вызывает Defaults.Empty()
857 Вызывает InitDefault(Metasound::Frontend::DefaultPageID)
```

<a id="sym-677886"></a>

## UMetasoundEditorGraphMemberDefaultFloat::ResolvePageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 860 · function

```
void UMetasoundEditorGraphMemberDefaultFloat::ResolvePageDefaults()
```

AST · строки 860–864

```
862 Объявляет — using namespace Metasound::Editor;
863 Вызывает MemberDefaultsPrivate::ResolvePageDefaults(Defaults)
```

<a id="sym-677887"></a>

## UMetasoundEditorGraphMemberDefaultFloat::SetFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 866 · function

```
void UMetasoundEditorGraphMemberDefaultFloat::SetFromLiteral(const FMetasoundFrontendLiteral & InLiteral,const FGuid & InPageID)
```

AST · строки 866–873

```
868 Объявляет — using namespace Metasound::Editor;
869 Вызывает MemberDefaultsPrivate::SetFromLiteral<FMetasoundEditorMemberPageDefaultFloat, float>(InLiteral, InPageID, Defaults)
872 Вызывает SetInitialRange()
```

<a id="sym-677888"></a>

## UMetasoundEditorGraphMemberDefaultFloat::SortPageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 875 · function

```
void UMetasoundEditorGraphMemberDefaultFloat::SortPageDefaults()
```

AST · строки 875–879

```
877 Объявляет — using namespace Metasound::Editor;
878 Вызывает MemberDefaultsPrivate::SortPageDefaults<FMetasoundEditorMemberPageDefaultFloat>(Defaults)
```

<a id="sym-677889"></a>

## UMetasoundEditorGraphMemberDefaultFloat::Synchronize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 881 · function

```
bool UMetasoundEditorGraphMemberDefaultFloat::Synchronize()
```

AST · строки 881–894

```
883 Объявляет — using namespace Metasound::Editor;
884 Объявляет — const bool bModified = MemberDefaultsPrivate::SynchronizePageDefault<FMetasoundEditorMemberPageDefaultFloat, float>(FindMember(), Defaults);
885 Если (bModified)
888   Перебор — for (const FMetasoundEditorMemberPageDefaultFloat& PageDefault : Defaults)
890     Вызывает OnDefaultValueChanged.Broadcast(PageDefault.PageID, PageDefault.Value)
893 Возвращает bModified
```

<a id="sym-677890"></a>

## UMetasoundEditorGraphMemberDefaultFloat::SetInitialRange

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 896 · function

```
void UMetasoundEditorGraphMemberDefaultFloat::SetInitialRange()
```

AST · строки 896–936

```
899 Объявляет — bool bDefaultsInRange = true;
900 Объявляет — float Min = TNumericLimits<float>::Min();
901 Объявляет — float Max = TNumericLimits<float>::Max();
902 Перебор — for (const FMetasoundEditorMemberPageDefaultFloat& PageDefault : Defaults)
904   Обновляет bDefaultsInRange операцией &= с PageDefault.Value >= Range.X && PageDefault.Value <= Range.Y
905   Записывает в Min значение FMath::Max(PageDefault.Value, Min)
906   Записывает в Max значение FMath::Min(PageDefault.Value, Max)
909 Если (!bDefaultsInRange)
911   Если (Min > Max)
913     Вызывает Swap(Min, Max)
916   Если (FMath::IsNearlyEqual(Min, 0.0f) && FMath::IsNearlyEqual(Max, 0.0f))
918     Вызывает SetRange(FVector2D(0.0f, 1.0f))
920   Иначе
920     Если (FMath::IsNearlyEqual(Min, Max))
922       Если (Min > 0.0f)
924         Вызывает SetRange(FVector2D(0.0f, Min))
926       Иначе
928         Вызывает SetRange(FVector2D(Min, 0.0f))
931     Иначе
933       Вызывает SetRange(FVector2D(FMath::Min(0.0f, Min), FMath::Max(0.0f, Max)))
```

<a id="sym-677891"></a>

## UMetasoundEditorGraphMemberDefaultFloat::TryFindDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 938 · function

```
bool UMetasoundEditorGraphMemberDefaultFloat::TryFindDefault(FMetasoundFrontendLiteral & OutLiteral,const FGuid * InPageID) const
```

AST · строки 938–942

```
940 Объявляет — using namespace Metasound::Editor;
941 Возвращает MemberDefaultsPrivate::TryFindDefault<FMetasoundEditorMemberPageDefaultFloat, float>(Defaults, InPageID, OutLiteral)
```

<a id="sym-677892"></a>

## UMetasoundEditorGraphMemberDefaultFloat::GetRange

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 944 · function

```
FVector2D UMetasoundEditorGraphMemberDefaultFloat::GetRange() const
```

AST · строки 944–947

```
946 Возвращает Range
```

<a id="sym-677893"></a>

## UMetasoundEditorGraphMemberDefaultFloat::SetRange

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 949 · function

```
void UMetasoundEditorGraphMemberDefaultFloat::SetRange(const FVector2D InRange)
```

AST · строки 949–959

```
951 Объявляет — using namespace Metasound::Editor;
953 Если (!(Range - InRange).IsNearlyZero())
955   Записывает в Range значение InRange
956   Вызывает OnRangeChanged.Broadcast(InRange)
957   Вызывает ClampDefaults()
```

<a id="sym-677894"></a>

## UMetasoundEditorGraphMemberDefaultFloatArray::GetLiteralType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 961 · function

```
EMetasoundFrontendLiteralType UMetasoundEditorGraphMemberDefaultFloatArray::GetLiteralType() const
```

AST · строки 961–964

```
963 Возвращает EMetasoundFrontendLiteralType::FloatArray
```

<a id="sym-677895"></a>

## UMetasoundEditorGraphMemberDefaultFloatArray::InitDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 966 · function

```
void UMetasoundEditorGraphMemberDefaultFloatArray::InitDefault(const FGuid & InPageID)
```

AST · строки 966–971

```
968 Объявляет — using namespace Metasound::Editor;
969 Вызывает MemberDefaultsPrivate::InitDefault<TArray<float>>(*this, InPageID)
```

<a id="sym-677896"></a>

## UMetasoundEditorGraphMemberDefaultFloatArray::IterateDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 973 · function

```
void UMetasoundEditorGraphMemberDefaultFloatArray::IterateDefaults(TFunctionRef<void (const FGuid &,FMetasoundFrontendLiteral)> Iter) const
```

AST · строки 973–977

```
975 Объявляет — using namespace Metasound::Editor;
976 Вызывает MemberDefaultsPrivate::IterateDefaults(Iter, Defaults)
```

<a id="sym-677897"></a>

## UMetasoundEditorGraphMemberDefaultFloatArray::RemoveDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 979 · function

```
bool UMetasoundEditorGraphMemberDefaultFloatArray::RemoveDefault(const FGuid & InPageID)
```

AST · строки 979–983

```
981 Объявляет — using namespace Metasound::Editor;
982 Возвращает MemberDefaultsPrivate::RemoveDefault(InPageID, Defaults)
```

<a id="sym-677898"></a>

## UMetasoundEditorGraphMemberDefaultFloatArray::ResetDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 985 · function

```
void UMetasoundEditorGraphMemberDefaultFloatArray::ResetDefaults()
```

AST · строки 985–989

```
987 Вызывает Defaults.Empty()
988 Вызывает InitDefault(Metasound::Frontend::DefaultPageID)
```

<a id="sym-677899"></a>

## UMetasoundEditorGraphMemberDefaultFloatArray::ResolvePageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 991 · function

```
void UMetasoundEditorGraphMemberDefaultFloatArray::ResolvePageDefaults()
```

AST · строки 991–995

```
993 Объявляет — using namespace Metasound::Editor;
994 Вызывает MemberDefaultsPrivate::ResolvePageDefaults(Defaults)
```

<a id="sym-677900"></a>

## UMetasoundEditorGraphMemberDefaultFloatArray::SetFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 997 · function

```
void UMetasoundEditorGraphMemberDefaultFloatArray::SetFromLiteral(const FMetasoundFrontendLiteral & InLiteral,const FGuid & InPageID)
```

AST · строки 997–1001

```
999 Объявляет — using namespace Metasound::Editor;
1000 Вызывает MemberDefaultsPrivate::SetFromLiteral<FMetasoundEditorMemberPageDefaultFloatArray, TArray<float>>(InLiteral, InPageID, Defaults)
```

<a id="sym-677901"></a>

## UMetasoundEditorGraphMemberDefaultFloatArray::SortPageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1003 · function

```
void UMetasoundEditorGraphMemberDefaultFloatArray::SortPageDefaults()
```

AST · строки 1003–1007

```
1005 Объявляет — using namespace Metasound::Editor;
1006 Вызывает MemberDefaultsPrivate::SortPageDefaults<FMetasoundEditorMemberPageDefaultFloatArray>(Defaults)
```

<a id="sym-677902"></a>

## UMetasoundEditorGraphMemberDefaultFloatArray::Synchronize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1009 · function

```
bool UMetasoundEditorGraphMemberDefaultFloatArray::Synchronize()
```

AST · строки 1009–1013

```
1011 Объявляет — using namespace Metasound::Editor;
1012 Возвращает MemberDefaultsPrivate::SynchronizePageDefault<FMetasoundEditorMemberPageDefaultFloatArray, TArray<float>>(FindMember(), Defaults)
```

<a id="sym-677903"></a>

## UMetasoundEditorGraphMemberDefaultFloatArray::TryFindDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1015 · function

```
bool UMetasoundEditorGraphMemberDefaultFloatArray::TryFindDefault(FMetasoundFrontendLiteral & OutLiteral,const FGuid * InPageID) const
```

AST · строки 1015–1019

```
1017 Объявляет — using namespace Metasound::Editor;
1018 Возвращает MemberDefaultsPrivate::TryFindDefault<FMetasoundEditorMemberPageDefaultFloatArray, TArray<float>>(Defaults, InPageID, OutLiteral)
```

<a id="sym-677904"></a>

## UMetasoundEditorGraphMemberDefaultFloatArray::UpdatePreviewInstance

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1021 · function

```
void UMetasoundEditorGraphMemberDefaultFloatArray::UpdatePreviewInstance(const Metasound::FVertexName & InParameterName,TScriptInterface<IAudioParameterControllerInterface> & InParameterInterface) const
```

AST · строки 1021–1028

```
1023 Объявляет — FGuid PageID;
1024 Если (TryGetPreviewPageID(PageID))
1026   Вызывает InParameterInterface->SetFloatArrayParameter(InParameterName, GetDefaultAs<TArray<float>>(PageID))
```

<a id="sym-677905"></a>

## UMetasoundEditorGraphMemberDefaultInt::GetLiteralType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1030 · function

```
EMetasoundFrontendLiteralType UMetasoundEditorGraphMemberDefaultInt::GetLiteralType() const
```

AST · строки 1030–1033

```
1032 Возвращает EMetasoundFrontendLiteralType::Integer
```

<a id="sym-677906"></a>

## UMetasoundEditorGraphMemberDefaultInt::InitDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1035 · function

```
void UMetasoundEditorGraphMemberDefaultInt::InitDefault(const FGuid & InPageID)
```

AST · строки 1035–1040

```
1037 Объявляет — using namespace Metasound::Editor;
1038 Вызывает MemberDefaultsPrivate::InitDefault<int32>(*this, InPageID)
```

<a id="sym-677907"></a>

## UMetasoundEditorGraphMemberDefaultInt::IterateDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1042 · function

```
void UMetasoundEditorGraphMemberDefaultInt::IterateDefaults(TFunctionRef<void (const FGuid &,FMetasoundFrontendLiteral)> Iter) const
```

AST · строки 1042–1047

```
1044 Объявляет — using namespace Metasound::Editor;
1045 Объявляет — auto MemberToLiteral = [](const FMetasoundEditorGraphMemberDefaultIntRef& Ref) { return Ref.Value; };
1046 Вызывает MemberDefaultsPrivate::IterateDefaults<FMetasoundEditorMemberPageDefaultInt, FMetasoundEditorGraphMemberDefaultIntRef, int32>(Iter, MemberToLiteral, Defaults)
```

<a id="sym-677908"></a>

## UMetasoundEditorGraphMemberDefaultInt::IterateDefaults::__anon8d37ffa21e02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1045 · function

```
UMetasoundEditorGraphMemberDefaultInt::IterateDefaults::__anon8d37ffa21e02(const FMetasoundEditorGraphMemberDefaultIntRef& Ref)
```

Лямбда AST · строки 1045–1045

```
1045 Захват лямбды — []
1045 Возвращает Ref.Value
```

<a id="sym-677909"></a>

## UMetasoundEditorGraphMemberDefaultInt::RemoveDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1049 · function

```
bool UMetasoundEditorGraphMemberDefaultInt::RemoveDefault(const FGuid & InPageID)
```

AST · строки 1049–1053

```
1051 Объявляет — using namespace Metasound::Editor;
1052 Возвращает MemberDefaultsPrivate::RemoveDefault(InPageID, Defaults)
```

<a id="sym-677910"></a>

## UMetasoundEditorGraphMemberDefaultInt::ResetDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1055 · function

```
void UMetasoundEditorGraphMemberDefaultInt::ResetDefaults()
```

AST · строки 1055–1059

```
1057 Вызывает Defaults.Empty()
1058 Вызывает InitDefault(Metasound::Frontend::DefaultPageID)
```

<a id="sym-677911"></a>

## UMetasoundEditorGraphMemberDefaultInt::ResolvePageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1061 · function

```
void UMetasoundEditorGraphMemberDefaultInt::ResolvePageDefaults()
```

AST · строки 1061–1065

```
1063 Объявляет — using namespace Metasound::Editor;
1064 Вызывает MemberDefaultsPrivate::ResolvePageDefaults(Defaults)
```

<a id="sym-677912"></a>

## UMetasoundEditorGraphMemberDefaultInt::SetFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1067 · function

```
void UMetasoundEditorGraphMemberDefaultInt::SetFromLiteral(const FMetasoundFrontendLiteral & InLiteral,const FGuid & InPageID)
```

AST · строки 1067–1077

```
1069 Объявляет — using namespace Metasound::Editor;
1070 Объявляет — auto SetLiteral = [&InLiteral](FMetasoundEditorGraphMemberDefaultIntRef& OutRef) { int32 Value = 0; InLiteral.TryGet(Value); OutRef.Value = Value; };
1076 Вызывает MemberDefaultsPrivate::SetFromLiteral<FMetasoundEditorMemberPageDefaultInt, FMetasoundEditorGraphMemberDefaultIntRef>(SetLiteral, InPageID, Defaults)
```

<a id="sym-677913"></a>

## UMetasoundEditorGraphMemberDefaultInt::SetFromLiteral::__anon8d37ffa21f02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1071 · function

```
UMetasoundEditorGraphMemberDefaultInt::SetFromLiteral::__anon8d37ffa21f02(FMetasoundEditorGraphMemberDefaultIntRef& OutRef)
```

Лямбда AST · строки 1071–1075

```
1070 Захват лямбды — [&InLiteral]
1072 Объявляет — int32 Value = 0;
1073 Вызывает InLiteral.TryGet(Value)
1074 Записывает в OutRef.Value значение Value
```

<a id="sym-677914"></a>

## UMetasoundEditorGraphMemberDefaultInt::SortPageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1079 · function

```
void UMetasoundEditorGraphMemberDefaultInt::SortPageDefaults()
```

AST · строки 1079–1083

```
1081 Объявляет — using namespace Metasound::Editor;
1082 Вызывает MemberDefaultsPrivate::SortPageDefaults(Defaults)
```

<a id="sym-677915"></a>

## UMetasoundEditorGraphMemberDefaultInt::Synchronize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1085 · function

```
bool UMetasoundEditorGraphMemberDefaultInt::Synchronize()
```

AST · строки 1085–1105

```
1087 Объявляет — using namespace Metasound::Editor;
1088 Объявляет — auto LiteralToMember = [](int32 bValue) { FMetasoundEditorGraphMemberDefaultIntRef Ref; Ref.Value = bValue; return Ref; };
1095 Объявляет — auto MemberToLiteral = [](const FMetasoundEditorGraphMemberDefaultIntRef& Ref) { return Ref.Value; };
1100 Возвращает MemberDefaultsPrivate::SynchronizePageDefault<FMetasoundEditorMemberPageDefaultInt, FMetasoundEditorGraphMemberDefaultIntRef, int32>( FindMember(), LiteralToMember, MemberToLiteral, Defaults)
```

<a id="sym-677916"></a>

## UMetasoundEditorGraphMemberDefaultInt::Synchronize::__anon8d37ffa22002

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1089 · function

```
UMetasoundEditorGraphMemberDefaultInt::Synchronize::__anon8d37ffa22002(int32 bValue)
```

Лямбда AST · строки 1089–1093

```
1088 Захват лямбды — []
1090 Объявляет — FMetasoundEditorGraphMemberDefaultIntRef Ref;
1091 Записывает в Ref.Value значение bValue
1092 Возвращает Ref
```

<a id="sym-677917"></a>

## UMetasoundEditorGraphMemberDefaultInt::Synchronize::__anon8d37ffa22102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1096 · function

```
UMetasoundEditorGraphMemberDefaultInt::Synchronize::__anon8d37ffa22102(const FMetasoundEditorGraphMemberDefaultIntRef& Ref)
```

Лямбда AST · строки 1096–1098

```
1095 Захват лямбды — []
1097 Возвращает Ref.Value
```

<a id="sym-677918"></a>

## UMetasoundEditorGraphMemberDefaultInt::TryFindDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1107 · function

```
bool UMetasoundEditorGraphMemberDefaultInt::TryFindDefault(FMetasoundFrontendLiteral & OutLiteral,const FGuid * InPageID) const
```

AST · строки 1107–1116

```
1109 Объявляет — using namespace Metasound::Editor;
1110 Объявляет — auto MemberToLiteral = [](const FMetasoundEditorGraphMemberDefaultIntRef& Ref) { return Ref.Value; };
1111 Возвращает MemberDefaultsPrivate::TryFindDefault<FMetasoundEditorMemberPageDefaultInt, FMetasoundEditorGraphMemberDefaultIntRef, int32>( Defaults, InPageID, MemberToLiteral, OutLiteral)
```

<a id="sym-677919"></a>

## UMetasoundEditorGraphMemberDefaultInt::TryFindDefault::__anon8d37ffa22202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1110 · function

```
UMetasoundEditorGraphMemberDefaultInt::TryFindDefault::__anon8d37ffa22202(const FMetasoundEditorGraphMemberDefaultIntRef& Ref)
```

Лямбда AST · строки 1110–1110

```
1110 Захват лямбды — []
1110 Возвращает Ref.Value
```

<a id="sym-677920"></a>

## UMetasoundEditorGraphMemberDefaultInt::UpdatePreviewInstance

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1118 · function

```
void UMetasoundEditorGraphMemberDefaultInt::UpdatePreviewInstance(const Metasound::FVertexName & InParameterName,TScriptInterface<IAudioParameterControllerInterface> & InParameterInterface) const
```

AST · строки 1118–1125

```
1120 Объявляет — FGuid PageID;
1121 Если (TryGetPreviewPageID(PageID))
1123   Вызывает InParameterInterface->SetIntParameter(InParameterName, GetDefaultAs<int32>(PageID))
```

<a id="sym-677921"></a>

## UMetasoundEditorGraphMemberDefaultIntArray::GetLiteralType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1127 · function

```
EMetasoundFrontendLiteralType UMetasoundEditorGraphMemberDefaultIntArray::GetLiteralType() const
```

AST · строки 1127–1130

```
1129 Возвращает EMetasoundFrontendLiteralType::IntegerArray
```

<a id="sym-677922"></a>

## UMetasoundEditorGraphMemberDefaultIntArray::InitDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1132 · function

```
void UMetasoundEditorGraphMemberDefaultIntArray::InitDefault(const FGuid & InPageID)
```

AST · строки 1132–1136

```
1134 Объявляет — using namespace Metasound::Editor;
1135 Вызывает MemberDefaultsPrivate::InitDefault<TArray<int32>>(*this, InPageID)
```

<a id="sym-677923"></a>

## UMetasoundEditorGraphMemberDefaultIntArray::IterateDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1138 · function

```
void UMetasoundEditorGraphMemberDefaultIntArray::IterateDefaults(TFunctionRef<void (const FGuid &,FMetasoundFrontendLiteral)> Iter) const
```

AST · строки 1138–1148

```
1140 Объявляет — using namespace Metasound::Editor;
1141 Объявляет — auto MemberToLiteral = [](const TArray<FMetasoundEditorGraphMemberDefaultIntRef>& MemberValues) { TArray<int32> LiteralValues; Algo::Transform(MemberValues, LiteralValues, [](const FMetasoundEditorGraphMemberDefaultIntRef& Ref) { return Ref.Value; }); return LiteralValues; };
1147 Вызывает MemberDefaultsPrivate::IterateDefaults<FMetasoundEditorMemberPageDefaultIntArray, TArray<FMetasoundEditorGraphMemberDefaultIntRef>, TArray<int32>>(Iter, MemberToLiteral, Defaults)
```

<a id="sym-677924"></a>

## UMetasoundEditorGraphMemberDefaultIntArray::IterateDefaults::__anon8d37ffa22302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1142 · function

```
UMetasoundEditorGraphMemberDefaultIntArray::IterateDefaults::__anon8d37ffa22302(const TArray<FMetasoundEditorGraphMemberDefaultIntRef>& MemberValues)
```

Лямбда AST · строки 1142–1146

```
1141 Захват лямбды — []
1143 Объявляет — TArray<int32> LiteralValues;
1144 Вызывает Algo::Transform(MemberValues, LiteralValues, [](const FMetasoundEditorGraphMemberDefaultIntRef& Ref) { return Ref.Value; })
1145 Возвращает LiteralValues
```

<a id="sym-677925"></a>

## UMetasoundEditorGraphMemberDefaultIntArray::IterateDefaults::__anon8d37ffa22302::__anon8d37ffa22402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1144 · function

```
UMetasoundEditorGraphMemberDefaultIntArray::IterateDefaults::__anon8d37ffa22302::__anon8d37ffa22402(const FMetasoundEditorGraphMemberDefaultIntRef& Ref)
```

Лямбда AST · строки 1144–1144

```
1144 Захват лямбды — []
1144 Возвращает Ref.Value
```

<a id="sym-677926"></a>

## UMetasoundEditorGraphMemberDefaultIntArray::RemoveDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1150 · function

```
bool UMetasoundEditorGraphMemberDefaultIntArray::RemoveDefault(const FGuid & InPageID)
```

AST · строки 1150–1154

```
1152 Объявляет — using namespace Metasound::Editor;
1153 Возвращает MemberDefaultsPrivate::RemoveDefault(InPageID, Defaults)
```

<a id="sym-677927"></a>

## UMetasoundEditorGraphMemberDefaultIntArray::ResetDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1156 · function

```
void UMetasoundEditorGraphMemberDefaultIntArray::ResetDefaults()
```

AST · строки 1156–1160

```
1158 Вызывает Defaults.Empty()
1159 Вызывает InitDefault(Metasound::Frontend::DefaultPageID)
```

<a id="sym-677928"></a>

## UMetasoundEditorGraphMemberDefaultIntArray::ResolvePageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1162 · function

```
void UMetasoundEditorGraphMemberDefaultIntArray::ResolvePageDefaults()
```

AST · строки 1162–1166

```
1164 Объявляет — using namespace Metasound::Editor;
1165 Вызывает MemberDefaultsPrivate::ResolvePageDefaults(Defaults)
```

<a id="sym-677929"></a>

## UMetasoundEditorGraphMemberDefaultIntArray::SetFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1168 · function

```
void UMetasoundEditorGraphMemberDefaultIntArray::SetFromLiteral(const FMetasoundFrontendLiteral & InLiteral,const FGuid & InPageID)
```

AST · строки 1168–1185

```
1170 Объявляет — using namespace Metasound::Editor;
1172 Объявляет — auto SetLiteral = [&InLiteral](TArray<FMetasoundEditorGraphMemberDefaultIntRef>& OutRefs) { OutRefs.Reset(); TArray<int32> Values; InLiteral.TryGet(Values); Algo::Transform(Values, OutRefs, [](const int32& Value) { FMetasoundEditorGraphMemberDefaultIntRef Ref; Ref.Value = Value; return Ref; }); };
1184 Вызывает MemberDefaultsPrivate::SetFromLiteral<FMetasoundEditorMemberPageDefaultIntArray, TArray<FMetasoundEditorGraphMemberDefaultIntRef>>(SetLiteral, InPageID, Defaults)
```

<a id="sym-677930"></a>

## UMetasoundEditorGraphMemberDefaultIntArray::SetFromLiteral::__anon8d37ffa22502

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1173 · function

```
UMetasoundEditorGraphMemberDefaultIntArray::SetFromLiteral::__anon8d37ffa22502(TArray<FMetasoundEditorGraphMemberDefaultIntRef>& OutRefs)
```

Лямбда AST · строки 1173–1183

```
1172 Захват лямбды — [&InLiteral]
1174 Вызывает OutRefs.Reset()
1175 Объявляет — TArray<int32> Values;
1176 Вызывает InLiteral.TryGet(Values)
1177 Вызывает Algo::Transform(Values, OutRefs, [](const int32& Value) { FMetasoundEditorGraphMemberDefaultIntRef Ref; Ref.Value = Value; return Ref; })
```

<a id="sym-677931"></a>

## UMetasoundEditorGraphMemberDefaultIntArray::SetFromLiteral::__anon8d37ffa22502::__anon8d37ffa22602

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1178 · function

```
UMetasoundEditorGraphMemberDefaultIntArray::SetFromLiteral::__anon8d37ffa22502::__anon8d37ffa22602(const int32& Value)
```

Лямбда AST · строки 1178–1182

```
1177 Захват лямбды — []
1179 Объявляет — FMetasoundEditorGraphMemberDefaultIntRef Ref;
1180 Записывает в Ref.Value значение Value
1181 Возвращает Ref
```

<a id="sym-677932"></a>

## UMetasoundEditorGraphMemberDefaultIntArray::SortPageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1187 · function

```
void UMetasoundEditorGraphMemberDefaultIntArray::SortPageDefaults()
```

AST · строки 1187–1191

```
1189 Объявляет — using namespace Metasound::Editor;
1190 Вызывает MemberDefaultsPrivate::SortPageDefaults<FMetasoundEditorMemberPageDefaultIntArray>(Defaults)
```

<a id="sym-677933"></a>

## UMetasoundEditorGraphMemberDefaultIntArray::Synchronize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1193 · function

```
bool UMetasoundEditorGraphMemberDefaultIntArray::Synchronize()
```

AST · строки 1193–1216

```
1195 Объявляет — using namespace Metasound::Editor;
1197 Объявляет — auto LiteralToMember = [](const TArray<int32>& Values) { TArray<FMetasoundEditorGraphMemberDefaultIntRef> DefaultValues; Algo::Transform(Values, DefaultValues, [](const int32& Value) { FMetasoundEditorGraphMemberDefaultIntRef Ref; Ref.Value = Value; return Ref; }); return DefaultValues; };
1204 Объявляет — auto MemberToLiteral = [](const TArray<FMetasoundEditorGraphMemberDefaultIntRef>& Values) { TArray<int32> DefaultValues; Algo::Transform(Values, DefaultValues, [](const FMetasoundEditorGraphMemberDefaultIntRef& Ref) { return Ref.Value; }); return DefaultValues; };
1211 Возвращает MemberDefaultsPrivate::SynchronizePageDefault<FMetasoundEditorMemberPageDefaultIntArray, TArray<FMetasoundEditorGraphMemberDefaultIntRef>, TArray<int32>>( FindMember(), LiteralToMember, MemberToLiteral, Defaults)
```

<a id="sym-677934"></a>

## UMetasoundEditorGraphMemberDefaultIntArray::Synchronize::__anon8d37ffa22702

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1198 · function

```
UMetasoundEditorGraphMemberDefaultIntArray::Synchronize::__anon8d37ffa22702(const TArray<int32>& Values)
```

Лямбда AST · строки 1198–1202

```
1197 Захват лямбды — []
1199 Объявляет — TArray<FMetasoundEditorGraphMemberDefaultIntRef> DefaultValues;
1200 Вызывает Algo::Transform(Values, DefaultValues, [](const int32& Value) { FMetasoundEditorGraphMemberDefaultIntRef Ref; Ref.Value = Value; return Ref; })
1201 Возвращает DefaultValues
```

<a id="sym-677935"></a>

## UMetasoundEditorGraphMemberDefaultIntArray::Synchronize::__anon8d37ffa22702::__anon8d37ffa22802

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1200 · function

```
UMetasoundEditorGraphMemberDefaultIntArray::Synchronize::__anon8d37ffa22702::__anon8d37ffa22802(const int32& Value)
```

Лямбда AST · строки 1200–1200

```
1200 Захват лямбды — []
1200 Объявляет — FMetasoundEditorGraphMemberDefaultIntRef Ref;
1200 Записывает в Ref.Value значение Value
1200 Возвращает Ref
```

<a id="sym-677936"></a>

## UMetasoundEditorGraphMemberDefaultIntArray::Synchronize::__anon8d37ffa22902

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1205 · function

```
UMetasoundEditorGraphMemberDefaultIntArray::Synchronize::__anon8d37ffa22902(const TArray<FMetasoundEditorGraphMemberDefaultIntRef>& Values)
```

Лямбда AST · строки 1205–1209

```
1204 Захват лямбды — []
1206 Объявляет — TArray<int32> DefaultValues;
1207 Вызывает Algo::Transform(Values, DefaultValues, [](const FMetasoundEditorGraphMemberDefaultIntRef& Ref) { return Ref.Value; })
1208 Возвращает DefaultValues
```

<a id="sym-677937"></a>

## UMetasoundEditorGraphMemberDefaultIntArray::Synchronize::__anon8d37ffa22902::__anon8d37ffa22a02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1207 · function

```
UMetasoundEditorGraphMemberDefaultIntArray::Synchronize::__anon8d37ffa22902::__anon8d37ffa22a02(const FMetasoundEditorGraphMemberDefaultIntRef& Ref)
```

Лямбда AST · строки 1207–1207

```
1207 Захват лямбды — []
1207 Возвращает Ref.Value
```

<a id="sym-677938"></a>

## UMetasoundEditorGraphMemberDefaultIntArray::TryFindDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1218 · function

```
bool UMetasoundEditorGraphMemberDefaultIntArray::TryFindDefault(FMetasoundFrontendLiteral & OutLiteral,const FGuid * InPageID) const
```

AST · строки 1218–1228

```
1220 Объявляет — using namespace Metasound::Editor;
1221 Объявляет — auto MemberToLiteral = [](const TArray<FMetasoundEditorGraphMemberDefaultIntRef>& Refs) -> TArray<int32> { TArray<int32> Values; Algo::Transform(Refs, Values, [](const FMetasoundEditorGraphMemberDefaultIntRef& Ref) { return Ref.Value; }); return Values; };
1227 Возвращает MemberDefaultsPrivate::TryFindDefault<FMetasoundEditorMemberPageDefaultIntArray, TArray<FMetasoundEditorGraphMemberDefaultIntRef>, TArray<int32>>(Defaults, InPageID, MemberToLiteral, OutLiteral)
```

<a id="sym-677939"></a>

## UMetasoundEditorGraphMemberDefaultIntArray::TryFindDefault::__anon8d37ffa22b02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1222 · function

```
TArray<int32> UMetasoundEditorGraphMemberDefaultIntArray::TryFindDefault::__anon8d37ffa22b02(const TArray<FMetasoundEditorGraphMemberDefaultIntRef>& Refs)
```

Лямбда AST · строки 1222–1226

```
1221 Захват лямбды — []
1223 Объявляет — TArray<int32> Values;
1224 Вызывает Algo::Transform(Refs, Values, [](const FMetasoundEditorGraphMemberDefaultIntRef& Ref) { return Ref.Value; })
1225 Возвращает Values
```

<a id="sym-677940"></a>

## UMetasoundEditorGraphMemberDefaultIntArray::TryFindDefault::__anon8d37ffa22b02::__anon8d37ffa22c02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1224 · function

```
UMetasoundEditorGraphMemberDefaultIntArray::TryFindDefault::__anon8d37ffa22b02::__anon8d37ffa22c02(const FMetasoundEditorGraphMemberDefaultIntRef& Ref)
```

Лямбда AST · строки 1224–1224

```
1224 Захват лямбды — []
1224 Возвращает Ref.Value
```

<a id="sym-677941"></a>

## UMetasoundEditorGraphMemberDefaultIntArray::UpdatePreviewInstance

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1230 · function

```
void UMetasoundEditorGraphMemberDefaultIntArray::UpdatePreviewInstance(const Metasound::FVertexName & InParameterName,TScriptInterface<IAudioParameterControllerInterface> & InParameterInterface) const
```

AST · строки 1230–1237

```
1232 Объявляет — FGuid PageID;
1233 Если (TryGetPreviewPageID(PageID))
1235   Вызывает InParameterInterface->SetIntArrayParameter(InParameterName, GetDefaultAs<TArray<int32>>(PageID))
```

<a id="sym-677942"></a>

## FMetasoundEditorMemberPageDefault::GetNewEntryID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1239 · function

```
const FGuid & FMetasoundEditorMemberPageDefault::GetNewEntryID()
```

Границы Ctags · строки 1239–1243

```
1241 Объявляет — static const FGuid NewEntryID = FGuid::NewGuid();
1242 Возвращает NewEntryID
```

<a id="sym-677943"></a>

## UMetasoundEditorGraphMemberDefaultString::GetLiteralType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1245 · function

```
EMetasoundFrontendLiteralType UMetasoundEditorGraphMemberDefaultString::GetLiteralType() const
```

AST · строки 1245–1248

```
1247 Возвращает EMetasoundFrontendLiteralType::String
```

<a id="sym-677944"></a>

## UMetasoundEditorGraphMemberDefaultString::InitDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1250 · function

```
void UMetasoundEditorGraphMemberDefaultString::InitDefault(const FGuid & InPageID)
```

AST · строки 1250–1254

```
1252 Объявляет — using namespace Metasound::Editor;
1253 Вызывает MemberDefaultsPrivate::InitDefault<FString>(*this, InPageID)
```

<a id="sym-677945"></a>

## UMetasoundEditorGraphMemberDefaultString::IterateDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1256 · function

```
void UMetasoundEditorGraphMemberDefaultString::IterateDefaults(TFunctionRef<void (const FGuid &,FMetasoundFrontendLiteral)> Iter) const
```

AST · строки 1256–1260

```
1258 Объявляет — using namespace Metasound::Editor;
1259 Вызывает MemberDefaultsPrivate::IterateDefaults<FMetasoundEditorMemberPageDefaultString>(Iter, Defaults)
```

<a id="sym-677946"></a>

## UMetasoundEditorGraphMemberDefaultString::UpdatePreviewInstance

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1262 · function

```
void UMetasoundEditorGraphMemberDefaultString::UpdatePreviewInstance(const Metasound::FVertexName & InParameterName,TScriptInterface<IAudioParameterControllerInterface> & InParameterInterface) const
```

AST · строки 1262–1269

```
1264 Объявляет — FGuid PageID;
1265 Если (TryGetPreviewPageID(PageID))
1267   Вызывает InParameterInterface->SetStringParameter(InParameterName, GetDefaultAs<FString>(PageID))
```

<a id="sym-677947"></a>

## UMetasoundEditorGraphMemberDefaultString::RemoveDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1271 · function

```
bool UMetasoundEditorGraphMemberDefaultString::RemoveDefault(const FGuid & InPageID)
```

AST · строки 1271–1275

```
1273 Объявляет — using namespace Metasound::Editor;
1274 Возвращает MemberDefaultsPrivate::RemoveDefault(InPageID, Defaults)
```

<a id="sym-677948"></a>

## UMetasoundEditorGraphMemberDefaultString::ResetDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1277 · function

```
void UMetasoundEditorGraphMemberDefaultString::ResetDefaults()
```

AST · строки 1277–1281

```
1279 Вызывает Defaults.Empty()
1280 Вызывает InitDefault(Metasound::Frontend::DefaultPageID)
```

<a id="sym-677949"></a>

## UMetasoundEditorGraphMemberDefaultString::ResolvePageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1283 · function

```
void UMetasoundEditorGraphMemberDefaultString::ResolvePageDefaults()
```

AST · строки 1283–1287

```
1285 Объявляет — using namespace Metasound::Editor;
1286 Вызывает MemberDefaultsPrivate::ResolvePageDefaults(Defaults)
```

<a id="sym-677950"></a>

## UMetasoundEditorGraphMemberDefaultString::SetFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1289 · function

```
void UMetasoundEditorGraphMemberDefaultString::SetFromLiteral(const FMetasoundFrontendLiteral & InLiteral,const FGuid & InPageID)
```

AST · строки 1289–1293

```
1291 Объявляет — using namespace Metasound::Editor;
1292 Вызывает MemberDefaultsPrivate::SetFromLiteral<FMetasoundEditorMemberPageDefaultString, FString>(InLiteral, InPageID, Defaults)
```

<a id="sym-677951"></a>

## UMetasoundEditorGraphMemberDefaultString::SortPageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1295 · function

```
void UMetasoundEditorGraphMemberDefaultString::SortPageDefaults()
```

AST · строки 1295–1299

```
1297 Объявляет — using namespace Metasound::Editor;
1298 Вызывает MemberDefaultsPrivate::SortPageDefaults<FMetasoundEditorMemberPageDefaultString>(Defaults)
```

<a id="sym-677952"></a>

## UMetasoundEditorGraphMemberDefaultString::Synchronize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1301 · function

```
bool UMetasoundEditorGraphMemberDefaultString::Synchronize()
```

AST · строки 1301–1305

```
1303 Объявляет — using namespace Metasound::Editor;
1304 Возвращает MemberDefaultsPrivate::SynchronizePageDefault<FMetasoundEditorMemberPageDefaultString, FString>(FindMember(), Defaults)
```

<a id="sym-677953"></a>

## UMetasoundEditorGraphMemberDefaultString::TryFindDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1307 · function

```
bool UMetasoundEditorGraphMemberDefaultString::TryFindDefault(FMetasoundFrontendLiteral & OutLiteral,const FGuid * InPageID) const
```

AST · строки 1307–1311

```
1309 Объявляет — using namespace Metasound::Editor;
1310 Возвращает MemberDefaultsPrivate::TryFindDefault<FMetasoundEditorMemberPageDefaultString, FString>(Defaults, InPageID, OutLiteral)
```

<a id="sym-677954"></a>

## UMetasoundEditorGraphMemberDefaultStringArray::GetLiteralType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1313 · function

```
EMetasoundFrontendLiteralType UMetasoundEditorGraphMemberDefaultStringArray::GetLiteralType() const
```

AST · строки 1313–1316

```
1315 Возвращает EMetasoundFrontendLiteralType::StringArray
```

<a id="sym-677955"></a>

## UMetasoundEditorGraphMemberDefaultStringArray::InitDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1318 · function

```
void UMetasoundEditorGraphMemberDefaultStringArray::InitDefault(const FGuid & InPageID)
```

AST · строки 1318–1322

```
1320 Объявляет — using namespace Metasound::Editor;
1321 Вызывает MemberDefaultsPrivate::InitDefault<TArray<FString>>(*this, InPageID)
```

<a id="sym-677956"></a>

## UMetasoundEditorGraphMemberDefaultStringArray::IterateDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1324 · function

```
void UMetasoundEditorGraphMemberDefaultStringArray::IterateDefaults(TFunctionRef<void (const FGuid &,FMetasoundFrontendLiteral)> Iter) const
```

AST · строки 1324–1328

```
1326 Объявляет — using namespace Metasound::Editor;
1327 Вызывает MemberDefaultsPrivate::IterateDefaults(Iter, Defaults)
```

<a id="sym-677957"></a>

## UMetasoundEditorGraphMemberDefaultStringArray::RemoveDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1330 · function

```
bool UMetasoundEditorGraphMemberDefaultStringArray::RemoveDefault(const FGuid & InPageID)
```

AST · строки 1330–1334

```
1332 Объявляет — using namespace Metasound::Editor;
1333 Возвращает MemberDefaultsPrivate::RemoveDefault(InPageID, Defaults)
```

<a id="sym-677958"></a>

## UMetasoundEditorGraphMemberDefaultStringArray::ResetDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1336 · function

```
void UMetasoundEditorGraphMemberDefaultStringArray::ResetDefaults()
```

AST · строки 1336–1340

```
1338 Вызывает Defaults.Empty()
1339 Вызывает InitDefault(Metasound::Frontend::DefaultPageID)
```

<a id="sym-677959"></a>

## UMetasoundEditorGraphMemberDefaultStringArray::ResolvePageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1342 · function

```
void UMetasoundEditorGraphMemberDefaultStringArray::ResolvePageDefaults()
```

AST · строки 1342–1346

```
1344 Объявляет — using namespace Metasound::Editor;
1345 Вызывает MemberDefaultsPrivate::ResolvePageDefaults(Defaults)
```

<a id="sym-677960"></a>

## UMetasoundEditorGraphMemberDefaultStringArray::SetFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1348 · function

```
void UMetasoundEditorGraphMemberDefaultStringArray::SetFromLiteral(const FMetasoundFrontendLiteral & InLiteral,const FGuid & InPageID)
```

AST · строки 1348–1352

```
1350 Объявляет — using namespace Metasound::Editor;
1351 Вызывает MemberDefaultsPrivate::SetFromLiteral<FMetasoundEditorMemberPageDefaultStringArray, TArray<FString>>(InLiteral, InPageID, Defaults)
```

<a id="sym-677961"></a>

## UMetasoundEditorGraphMemberDefaultStringArray::SortPageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1354 · function

```
void UMetasoundEditorGraphMemberDefaultStringArray::SortPageDefaults()
```

AST · строки 1354–1358

```
1356 Объявляет — using namespace Metasound::Editor;
1357 Вызывает MemberDefaultsPrivate::SortPageDefaults<FMetasoundEditorMemberPageDefaultStringArray>(Defaults)
```

<a id="sym-677962"></a>

## UMetasoundEditorGraphMemberDefaultStringArray::Synchronize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1360 · function

```
bool UMetasoundEditorGraphMemberDefaultStringArray::Synchronize()
```

AST · строки 1360–1364

```
1362 Объявляет — using namespace Metasound::Editor;
1363 Возвращает MemberDefaultsPrivate::SynchronizePageDefault<FMetasoundEditorMemberPageDefaultStringArray, TArray<FString>>(FindMember(), Defaults)
```

<a id="sym-677963"></a>

## UMetasoundEditorGraphMemberDefaultStringArray::TryFindDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1366 · function

```
bool UMetasoundEditorGraphMemberDefaultStringArray::TryFindDefault(FMetasoundFrontendLiteral & OutLiteral,const FGuid * InPageID) const
```

AST · строки 1366–1370

```
1368 Объявляет — using namespace Metasound::Editor;
1369 Возвращает MemberDefaultsPrivate::TryFindDefault<FMetasoundEditorMemberPageDefaultStringArray, TArray<FString>>(Defaults, InPageID, OutLiteral)
```

<a id="sym-677964"></a>

## UMetasoundEditorGraphMemberDefaultStringArray::UpdatePreviewInstance

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1372 · function

```
void UMetasoundEditorGraphMemberDefaultStringArray::UpdatePreviewInstance(const Metasound::FVertexName & InParameterName,TScriptInterface<IAudioParameterControllerInterface> & InParameterInterface) const
```

AST · строки 1372–1379

```
1374 Объявляет — FGuid PageID;
1375 Если (TryGetPreviewPageID(PageID))
1377   Вызывает InParameterInterface->SetStringArrayParameter(InParameterName, GetDefaultAs<TArray<FString>>(PageID))
```

<a id="sym-677965"></a>

## UMetasoundEditorGraphMemberDefaultObject::GetLiteralType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1381 · function

```
EMetasoundFrontendLiteralType UMetasoundEditorGraphMemberDefaultObject::GetLiteralType() const
```

AST · строки 1381–1384

```
1383 Возвращает EMetasoundFrontendLiteralType::UObject
```

<a id="sym-677966"></a>

## UMetasoundEditorGraphMemberDefaultObject::InitDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1386 · function

```
void UMetasoundEditorGraphMemberDefaultObject::InitDefault(const FGuid & InPageID)
```

AST · строки 1386–1393

```
1389 Объявляет — FMetasoundFrontendLiteral DefaultLiteral;
1390 Объявляет — constexpr UObject* NullObject = nullptr;
1391 Вызывает DefaultLiteral.Set(NullObject)
1392 Вызывает SetFromLiteral(DefaultLiteral, InPageID)
```

<a id="sym-677967"></a>

## UMetasoundEditorGraphMemberDefaultObject::IterateDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1395 · function

```
void UMetasoundEditorGraphMemberDefaultObject::IterateDefaults(TFunctionRef<void (const FGuid &,FMetasoundFrontendLiteral)> Iter) const
```

AST · строки 1395–1400

```
1397 Объявляет — using namespace Metasound::Editor;
1398 Объявляет — auto MemberToLiteral = [](const FMetasoundEditorGraphMemberDefaultObjectRef& Ref) -> UObject* { return Ref.Object; };
1399 Вызывает MemberDefaultsPrivate::IterateDefaults<FMetasoundEditorMemberPageDefaultObjectRef, FMetasoundEditorGraphMemberDefaultObjectRef, UObject*>(Iter, MemberToLiteral, Defaults)
```

<a id="sym-677968"></a>

## UMetasoundEditorGraphMemberDefaultObject::IterateDefaults::__anon8d37ffa22d02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1398 · function

```
UObject * UMetasoundEditorGraphMemberDefaultObject::IterateDefaults::__anon8d37ffa22d02(const FMetasoundEditorGraphMemberDefaultObjectRef& Ref)
```

Лямбда AST · строки 1398–1398

```
1398 Захват лямбды — []
1398 Возвращает Ref.Object
```

<a id="sym-677969"></a>

## UMetasoundEditorGraphMemberDefaultObject::RemoveDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1402 · function

```
bool UMetasoundEditorGraphMemberDefaultObject::RemoveDefault(const FGuid & InPageID)
```

AST · строки 1402–1406

```
1404 Объявляет — using namespace Metasound::Editor;
1405 Возвращает MemberDefaultsPrivate::RemoveDefault(InPageID, Defaults)
```

<a id="sym-677970"></a>

## UMetasoundEditorGraphMemberDefaultObject::ResetDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1408 · function

```
void UMetasoundEditorGraphMemberDefaultObject::ResetDefaults()
```

AST · строки 1408–1412

```
1410 Вызывает Defaults.Empty()
1411 Вызывает InitDefault(Metasound::Frontend::DefaultPageID)
```

<a id="sym-677971"></a>

## UMetasoundEditorGraphMemberDefaultObject::ResolvePageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1414 · function

```
void UMetasoundEditorGraphMemberDefaultObject::ResolvePageDefaults()
```

AST · строки 1414–1418

```
1416 Объявляет — using namespace Metasound::Editor;
1417 Вызывает MemberDefaultsPrivate::ResolvePageDefaults(Defaults)
```

<a id="sym-677972"></a>

## UMetasoundEditorGraphMemberDefaultObject::SetFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1420 · function

```
void UMetasoundEditorGraphMemberDefaultObject::SetFromLiteral(const FMetasoundFrontendLiteral & InLiteral,const FGuid & InPageID)
```

AST · строки 1420–1430

```
1422 Объявляет — using namespace Metasound::Editor;
1423 Объявляет — auto SetLiteral = [&InLiteral](FMetasoundEditorGraphMemberDefaultObjectRef& OutRef) { UObject* Value = nullptr; InLiteral.TryGet(Value); OutRef.Object = Value; };
1429 Вызывает MemberDefaultsPrivate::SetFromLiteral<FMetasoundEditorMemberPageDefaultObjectRef, FMetasoundEditorGraphMemberDefaultObjectRef>(SetLiteral, InPageID, Defaults)
```

<a id="sym-677973"></a>

## UMetasoundEditorGraphMemberDefaultObject::SetFromLiteral::__anon8d37ffa22e02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1424 · function

```
UMetasoundEditorGraphMemberDefaultObject::SetFromLiteral::__anon8d37ffa22e02(FMetasoundEditorGraphMemberDefaultObjectRef& OutRef)
```

Лямбда AST · строки 1424–1428

```
1423 Захват лямбды — [&InLiteral]
1425 Объявляет — UObject* Value = nullptr;
1426 Вызывает InLiteral.TryGet(Value)
1427 Записывает в OutRef.Object значение Value
```

<a id="sym-677974"></a>

## UMetasoundEditorGraphMemberDefaultObject::SortPageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1432 · function

```
void UMetasoundEditorGraphMemberDefaultObject::SortPageDefaults()
```

AST · строки 1432–1436

```
1434 Объявляет — using namespace Metasound::Editor;
1435 Вызывает MemberDefaultsPrivate::SortPageDefaults(Defaults)
```

<a id="sym-677975"></a>

## UMetasoundEditorGraphMemberDefaultObject::Synchronize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1438 · function

```
bool UMetasoundEditorGraphMemberDefaultObject::Synchronize()
```

AST · строки 1438–1458

```
1440 Объявляет — using namespace Metasound::Editor;
1441 Объявляет — auto LiteralToMember = [](UObject* Value) { FMetasoundEditorGraphMemberDefaultObjectRef Ref; Ref.Object = Value; return Ref; };
1448 Объявляет — auto MemberToLiteral = [](const FMetasoundEditorGraphMemberDefaultObjectRef& Value) -> UObject* { return Value.Object; };
1453 Возвращает MemberDefaultsPrivate::SynchronizePageDefault<FMetasoundEditorMemberPageDefaultObjectRef, FMetasoundEditorGraphMemberDefaultObjectRef, UObject*>( FindMember(), LiteralToMember, MemberToLiteral, Defaults)
```

<a id="sym-677976"></a>

## UMetasoundEditorGraphMemberDefaultObject::Synchronize::__anon8d37ffa22f02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1442 · function

```
UMetasoundEditorGraphMemberDefaultObject::Synchronize::__anon8d37ffa22f02(UObject* Value)
```

Лямбда AST · строки 1442–1446

```
1441 Захват лямбды — []
1443 Объявляет — FMetasoundEditorGraphMemberDefaultObjectRef Ref;
1444 Записывает в Ref.Object значение Value
1445 Возвращает Ref
```

<a id="sym-677977"></a>

## UMetasoundEditorGraphMemberDefaultObject::Synchronize::__anon8d37ffa23002

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1449 · function

```
UObject * UMetasoundEditorGraphMemberDefaultObject::Synchronize::__anon8d37ffa23002(const FMetasoundEditorGraphMemberDefaultObjectRef& Value)
```

Лямбда AST · строки 1449–1451

```
1448 Захват лямбды — []
1450 Возвращает Value.Object
```

<a id="sym-677978"></a>

## UMetasoundEditorGraphMemberDefaultObject::TryFindDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1460 · function

```
bool UMetasoundEditorGraphMemberDefaultObject::TryFindDefault(FMetasoundFrontendLiteral & OutLiteral,const FGuid * InPageID) const
```

AST · строки 1460–1472

```
1462 Объявляет — using namespace Metasound::Editor;
1463 Объявляет — auto MemberToLiteral = [](const FMetasoundEditorGraphMemberDefaultObjectRef& Value) -> UObject* { return Value.Object; };
1467 Возвращает MemberDefaultsPrivate::TryFindDefault<FMetasoundEditorMemberPageDefaultObjectRef, FMetasoundEditorGraphMemberDefaultObjectRef, UObject*>( Defaults, InPageID, MemberToLiteral, OutLiteral)
```

<a id="sym-677979"></a>

## UMetasoundEditorGraphMemberDefaultObject::TryFindDefault::__anon8d37ffa23102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1464 · function

```
UObject * UMetasoundEditorGraphMemberDefaultObject::TryFindDefault::__anon8d37ffa23102(const FMetasoundEditorGraphMemberDefaultObjectRef& Value)
```

Лямбда AST · строки 1464–1466

```
1463 Захват лямбды — []
1465 Возвращает Value.Object
```

<a id="sym-677980"></a>

## UMetasoundEditorGraphMemberDefaultObject::UpdatePreviewInstance

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1474 · function

```
void UMetasoundEditorGraphMemberDefaultObject::UpdatePreviewInstance(const Metasound::FVertexName & InParameterName,TScriptInterface<IAudioParameterControllerInterface> & InParameterInterface) const
```

AST · строки 1474–1481

```
1476 Объявляет — FGuid PageID;
1477 Если (TryGetPreviewPageID(PageID))
1479   Вызывает InParameterInterface->SetObjectParameter(InParameterName, GetDefaultAs<UObject*>(PageID))
```

<a id="sym-677981"></a>

## UMetasoundEditorGraphMemberDefaultObjectArray::GetLiteralType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1483 · function

```
EMetasoundFrontendLiteralType UMetasoundEditorGraphMemberDefaultObjectArray::GetLiteralType() const
```

AST · строки 1483–1486

```
1485 Возвращает EMetasoundFrontendLiteralType::UObjectArray
```

<a id="sym-677982"></a>

## UMetasoundEditorGraphMemberDefaultObjectArray::InitDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1488 · function

```
void UMetasoundEditorGraphMemberDefaultObjectArray::InitDefault(const FGuid & InPageID)
```

AST · строки 1488–1494

```
1491 Объявляет — FMetasoundFrontendLiteral DefaultLiteral;
1492 Вызывает DefaultLiteral.Set(TArray<UObject*>())
1493 Вызывает SetFromLiteral(DefaultLiteral, InPageID)
```

<a id="sym-677983"></a>

## UMetasoundEditorGraphMemberDefaultObjectArray::IterateDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1496 · function

```
void UMetasoundEditorGraphMemberDefaultObjectArray::IterateDefaults(TFunctionRef<void (const FGuid &,FMetasoundFrontendLiteral)> Iter) const
```

AST · строки 1496–1506

```
1498 Объявляет — using namespace Metasound::Editor;
1499 Объявляет — auto MemberToLiteral = [](const TArray<FMetasoundEditorGraphMemberDefaultObjectRef>& MemberValues) { TArray<UObject*> LiteralValues; Algo::Transform(MemberValues, LiteralValues, [](const FMetasoundEditorGraphMemberDefaultObjectRef& Ref) { return Ref.Object; }); return LiteralValues; };
1505 Вызывает MemberDefaultsPrivate::IterateDefaults<FMetasoundEditorMemberPageDefaultObjectArray, TArray<FMetasoundEditorGraphMemberDefaultObjectRef>, TArray<UObject*>>(Iter, MemberToLiteral, Defaults)
```

<a id="sym-677984"></a>

## UMetasoundEditorGraphMemberDefaultObjectArray::IterateDefaults::__anon8d37ffa23202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1500 · function

```
UMetasoundEditorGraphMemberDefaultObjectArray::IterateDefaults::__anon8d37ffa23202(const TArray<FMetasoundEditorGraphMemberDefaultObjectRef>& MemberValues)
```

Лямбда AST · строки 1500–1504

```
1499 Захват лямбды — []
1501 Объявляет — TArray<UObject*> LiteralValues;
1502 Вызывает Algo::Transform(MemberValues, LiteralValues, [](const FMetasoundEditorGraphMemberDefaultObjectRef& Ref) { return Ref.Object; })
1503 Возвращает LiteralValues
```

<a id="sym-677985"></a>

## UMetasoundEditorGraphMemberDefaultObjectArray::IterateDefaults::__anon8d37ffa23202::__anon8d37ffa23302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1502 · function

```
UMetasoundEditorGraphMemberDefaultObjectArray::IterateDefaults::__anon8d37ffa23202::__anon8d37ffa23302(const FMetasoundEditorGraphMemberDefaultObjectRef& Ref)
```

Лямбда AST · строки 1502–1502

```
1502 Захват лямбды — []
1502 Возвращает Ref.Object
```

<a id="sym-677986"></a>

## UMetasoundEditorGraphMemberDefaultObjectArray::RemoveDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1508 · function

```
bool UMetasoundEditorGraphMemberDefaultObjectArray::RemoveDefault(const FGuid & InPageID)
```

AST · строки 1508–1512

```
1510 Объявляет — using namespace Metasound::Editor;
1511 Возвращает MemberDefaultsPrivate::RemoveDefault(InPageID, Defaults)
```

<a id="sym-677987"></a>

## UMetasoundEditorGraphMemberDefaultObjectArray::ResetDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1514 · function

```
void UMetasoundEditorGraphMemberDefaultObjectArray::ResetDefaults()
```

AST · строки 1514–1518

```
1516 Вызывает Defaults.Empty()
1517 Вызывает InitDefault(Metasound::Frontend::DefaultPageID)
```

<a id="sym-677988"></a>

## UMetasoundEditorGraphMemberDefaultObjectArray::ResolvePageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1520 · function

```
void UMetasoundEditorGraphMemberDefaultObjectArray::ResolvePageDefaults()
```

AST · строки 1520–1524

```
1522 Объявляет — using namespace Metasound::Editor;
1523 Вызывает MemberDefaultsPrivate::ResolvePageDefaults(Defaults)
```

<a id="sym-677989"></a>

## UMetasoundEditorGraphMemberDefaultObjectArray::SetFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1526 · function

```
void UMetasoundEditorGraphMemberDefaultObjectArray::SetFromLiteral(const FMetasoundFrontendLiteral & InLiteral,const FGuid & InPageID)
```

AST · строки 1526–1543

```
1528 Объявляет — using namespace Metasound::Editor;
1530 Объявляет — auto SetLiteral = [&InLiteral](TArray<FMetasoundEditorGraphMemberDefaultObjectRef>& OutRefs) { OutRefs.Reset(); TArray<UObject*> Values; InLiteral.TryGet(Values); Algo::Transform(Values, OutRefs, [](UObject* Value) { FMetasoundEditorGraphMemberDefaultObjectRef Ref; Ref.Object = Value; return Ref; }); };
1542 Вызывает MemberDefaultsPrivate::SetFromLiteral<FMetasoundEditorMemberPageDefaultObjectArray, TArray<FMetasoundEditorGraphMemberDefaultObjectRef>>(SetLiteral, InPageID, Defaults)
```

<a id="sym-677990"></a>

## UMetasoundEditorGraphMemberDefaultObjectArray::SetFromLiteral::__anon8d37ffa23402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1531 · function

```
UMetasoundEditorGraphMemberDefaultObjectArray::SetFromLiteral::__anon8d37ffa23402(TArray<FMetasoundEditorGraphMemberDefaultObjectRef>& OutRefs)
```

Лямбда AST · строки 1531–1541

```
1530 Захват лямбды — [&InLiteral]
1532 Вызывает OutRefs.Reset()
1533 Объявляет — TArray<UObject*> Values;
1534 Вызывает InLiteral.TryGet(Values)
1535 Вызывает Algo::Transform(Values, OutRefs, [](UObject* Value) { FMetasoundEditorGraphMemberDefaultObjectRef Ref; Ref.Object = Value; return Ref; })
```

<a id="sym-677991"></a>

## UMetasoundEditorGraphMemberDefaultObjectArray::SetFromLiteral::__anon8d37ffa23402::__anon8d37ffa23502

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1536 · function

```
UMetasoundEditorGraphMemberDefaultObjectArray::SetFromLiteral::__anon8d37ffa23402::__anon8d37ffa23502(UObject* Value)
```

Лямбда AST · строки 1536–1540

```
1535 Захват лямбды — []
1537 Объявляет — FMetasoundEditorGraphMemberDefaultObjectRef Ref;
1538 Записывает в Ref.Object значение Value
1539 Возвращает Ref
```

<a id="sym-677992"></a>

## UMetasoundEditorGraphMemberDefaultObjectArray::SortPageDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1545 · function

```
void UMetasoundEditorGraphMemberDefaultObjectArray::SortPageDefaults()
```

AST · строки 1545–1549

```
1547 Объявляет — using namespace Metasound::Editor;
1548 Вызывает MemberDefaultsPrivate::SortPageDefaults<FMetasoundEditorMemberPageDefaultObjectArray>(Defaults)
```

<a id="sym-677993"></a>

## UMetasoundEditorGraphMemberDefaultObjectArray::Synchronize

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1551 · function

```
bool UMetasoundEditorGraphMemberDefaultObjectArray::Synchronize()
```

AST · строки 1551–1574

```
1553 Объявляет — using namespace Metasound::Editor;
1555 Объявляет — auto LiteralToMember = [](const TArray<UObject*>& Values) { TArray<FMetasoundEditorGraphMemberDefaultObjectRef> DefaultValues; Algo::Transform(Values, DefaultValues, [](UObject* Value) { FMetasoundEditorGraphMemberDefaultObjectRef Ref; Ref.Object = Value; return Ref; }); return DefaultValues; };
1562 Объявляет — auto MemberToLiteral = [](const TArray<FMetasoundEditorGraphMemberDefaultObjectRef>& Values) { TArray<UObject*> DefaultValues; Algo::Transform(Values, DefaultValues, [](const FMetasoundEditorGraphMemberDefaultObjectRef& Ref) { return Ref.Object; }); return DefaultValues; };
1569 Возвращает MemberDefaultsPrivate::SynchronizePageDefault<FMetasoundEditorMemberPageDefaultObjectArray, TArray<FMetasoundEditorGraphMemberDefaultObjectRef>, TArray<UObject*>>( FindMember(), LiteralToMember, MemberToLiteral, Defaults)
```

<a id="sym-677994"></a>

## UMetasoundEditorGraphMemberDefaultObjectArray::Synchronize::__anon8d37ffa23602

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1556 · function

```
UMetasoundEditorGraphMemberDefaultObjectArray::Synchronize::__anon8d37ffa23602(const TArray<UObject*>& Values)
```

Лямбда AST · строки 1556–1560

```
1555 Захват лямбды — []
1557 Объявляет — TArray<FMetasoundEditorGraphMemberDefaultObjectRef> DefaultValues;
1558 Вызывает Algo::Transform(Values, DefaultValues, [](UObject* Value) { FMetasoundEditorGraphMemberDefaultObjectRef Ref; Ref.Object = Value; return Ref; })
1559 Возвращает DefaultValues
```

<a id="sym-677995"></a>

## UMetasoundEditorGraphMemberDefaultObjectArray::Synchronize::__anon8d37ffa23602::__anon8d37ffa23702

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1558 · function

```
UMetasoundEditorGraphMemberDefaultObjectArray::Synchronize::__anon8d37ffa23602::__anon8d37ffa23702(UObject* Value)
```

Лямбда AST · строки 1558–1558

```
1558 Захват лямбды — []
1558 Объявляет — FMetasoundEditorGraphMemberDefaultObjectRef Ref;
1558 Записывает в Ref.Object значение Value
1558 Возвращает Ref
```

<a id="sym-677996"></a>

## UMetasoundEditorGraphMemberDefaultObjectArray::Synchronize::__anon8d37ffa23802

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1563 · function

```
UMetasoundEditorGraphMemberDefaultObjectArray::Synchronize::__anon8d37ffa23802(const TArray<FMetasoundEditorGraphMemberDefaultObjectRef>& Values)
```

Лямбда AST · строки 1563–1567

```
1562 Захват лямбды — []
1564 Объявляет — TArray<UObject*> DefaultValues;
1565 Вызывает Algo::Transform(Values, DefaultValues, [](const FMetasoundEditorGraphMemberDefaultObjectRef& Ref) { return Ref.Object; })
1566 Возвращает DefaultValues
```

<a id="sym-677997"></a>

## UMetasoundEditorGraphMemberDefaultObjectArray::Synchronize::__anon8d37ffa23802::__anon8d37ffa23902

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1565 · function

```
UMetasoundEditorGraphMemberDefaultObjectArray::Synchronize::__anon8d37ffa23802::__anon8d37ffa23902(const FMetasoundEditorGraphMemberDefaultObjectRef& Ref)
```

Лямбда AST · строки 1565–1565

```
1565 Захват лямбды — []
1565 Возвращает Ref.Object
```

<a id="sym-677998"></a>

## UMetasoundEditorGraphMemberDefaultObjectArray::TryFindDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1576 · function

```
bool UMetasoundEditorGraphMemberDefaultObjectArray::TryFindDefault(FMetasoundFrontendLiteral & OutLiteral,const FGuid * InPageID) const
```

AST · строки 1576–1586

```
1578 Объявляет — using namespace Metasound::Editor;
1579 Объявляет — auto MemberToLiteral = [](const TArray<FMetasoundEditorGraphMemberDefaultObjectRef>& Refs) { TArray<UObject*> Values; Algo::Transform(Refs, Values, [](const FMetasoundEditorGraphMemberDefaultObjectRef& Ref) { return Ref.Object; }); return Values; };
1585 Возвращает MemberDefaultsPrivate::TryFindDefault<FMetasoundEditorMemberPageDefaultObjectArray, TArray<FMetasoundEditorGraphMemberDefaultObjectRef>, TArray<UObject*>>(Defaults, InPageID, MemberToLiteral, OutLiteral)
```

<a id="sym-677999"></a>

## UMetasoundEditorGraphMemberDefaultObjectArray::TryFindDefault::__anon8d37ffa23a02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1580 · function

```
UMetasoundEditorGraphMemberDefaultObjectArray::TryFindDefault::__anon8d37ffa23a02(const TArray<FMetasoundEditorGraphMemberDefaultObjectRef>& Refs)
```

Лямбда AST · строки 1580–1584

```
1579 Захват лямбды — []
1581 Объявляет — TArray<UObject*> Values;
1582 Вызывает Algo::Transform(Refs, Values, [](const FMetasoundEditorGraphMemberDefaultObjectRef& Ref) { return Ref.Object; })
1583 Возвращает Values
```

<a id="sym-678000"></a>

## UMetasoundEditorGraphMemberDefaultObjectArray::TryFindDefault::__anon8d37ffa23a02::__anon8d37ffa23b02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1582 · function

```
UMetasoundEditorGraphMemberDefaultObjectArray::TryFindDefault::__anon8d37ffa23a02::__anon8d37ffa23b02(const FMetasoundEditorGraphMemberDefaultObjectRef& Ref)
```

Лямбда AST · строки 1582–1582

```
1582 Захват лямбды — []
1582 Возвращает Ref.Object
```

