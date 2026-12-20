# Записи 160001–161000

[По модулям](README.md) · [Предыдущий том](symbols-0160.md) · [Следующий том](symbols-0162.md)

<a id="sym-160001"></a>

## SShaderCostTreeMap::OnFolderSelectionChanged

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 401 · function

```
void SShaderCostTreeMap::OnFolderSelectionChanged(TSharedPtr<FShaderFolderNode> Item,ESelectInfo::Type SelectInfo)
```

AST · строки 401–410

```
403 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SShaderCostTreeMap::OnFolderSelectionChanged)
404 Если (!Item.IsValid())
406   Завершает вызов без значения
409 Вызывает NavigateTo(Item->FullPath)
```

<a id="sym-160002"></a>

## SShaderCostTreeMap::RefreshDetailPanel

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 416 · function

```
void SShaderCostTreeMap::RefreshDetailPanel(const FString & CurrentPath)
```

AST · строки 416–430

```
418 Если (TSharedPtr<FShaderFolderNode>* Found = FolderNodeMap.Find(CurrentPath))
420   Объявляет — bool bIsFolderView = (*Found)->Children.Num() > 0;
421   Если (bIsFolderView)
423     Вызывает ShowFolderDetail((*Found)->FullPath)
425   Иначе
427     Вызывает ShowAssetDetail((*Found)->MaterialIndex)
```

<a id="sym-160003"></a>

## SShaderCostTreeMap::ShowFolderDetail

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 432 · function

```
void SShaderCostTreeMap::ShowFolderDetail(const FString & FolderPath)
```

AST · строки 432–515

```
434 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SShaderCostTreeMap::ShowFolderDetail)
435 Вызывает DetailRows.Empty()
437 Если (DetailSwitcher.IsValid())
439   Вызывает DetailSwitcher->SetActiveWidgetIndex(0)
442 Если (!Session.IsValid())
444   Записывает в DetailTitle значение LOCTEXT("NoData", "No data loaded")
445   Если (FolderDetailListWidget.IsValid())
447     Вызывает FolderDetailListWidget->RequestListRefresh()
449   Завершает вызов без значения
452 Записывает в DetailTitle значение FText::Format(LOCTEXT("TopAssets", "Top assets in {0}"), FText::FromString(FolderPath))
456 Объявляет — TSharedPtr<FShaderFolderNode> FolderNode = RootFolderData;
457 Если (TSharedPtr<FShaderFolderNode>* Found = FolderNodeMap.Find(FolderPath))
459   Записывает в FolderNode значение *Found
463 Объявляет — TArray<TSharedPtr<FShaderFolderNode>> AssetNodes;
464 Объявляет — TFunction<void(const TSharedPtr<FShaderFolderNode>&)> CollectAssets = [&CollectAssets, &AssetNodes](const TSharedPtr<FShaderFolderNode>& Node) { if ((Node->MaterialIndex != INDEX_NONE) && (Node->Cost > 0.f)) { AssetNodes.Add(Node); } for (const auto& Child : Node->Children) { CollectAssets(Child); } };
476 Вызывает CollectAssets(FolderNode)
479 Вызывает AssetNodes.Sort([](const TSharedPtr<FShaderFolderNode>& A, const TSharedPtr<FShaderFolderNode>& B) { return A->Cost > B->Cost; })
485 Объявляет — const int32 MaxRows = FMath::Min(AssetNodes.Num(), 50);
486 Цикл — for (int32 i = 0; i < MaxRows; i++)
488   Объявляет — const TSharedPtr<FShaderFolderNode>& AssetNode = AssetNodes[i];
490   Объявляет — TSharedPtr<FShaderDetailRow> Row = MakeShared<FShaderDetailRow>();
491   Записывает в Row->MaterialIndex значение AssetNode->MaterialIndex
492   Если (Session.IsValid() && Session->UniqueMaterials.IsValidIndex(AssetNode->MaterialIndex))
494     Объявляет — const FShaderAuditSession::FUniqueMaterial& Mat = Session->UniqueMaterials[AssetNode->MaterialIndex];
495     Записывает в Row->Label значение FPaths::GetPathLeaf(Mat.Path)
496     Записывает в Row->ClassName значение Mat.ClassName
497     Записывает в Row->AssetPath значение Mat.Path
499   Иначе
501     Записывает в Row->Label значение AssetNode->Name
502     Записывает в Row->ClassName значение AssetNode->ClassName
504   Записывает в Row->ShaderCount значение AssetNode->ShaderCount
505   Записывает в Row->Cost значение AssetNode->Cost
506   Записывает в Row->bSizeWeighted значение Session->BytecodeDatabase.IsValid()
508   Вызывает DetailRows.Add(Row)
511 Если (FolderDetailListWidget.IsValid())
513   Вызывает FolderDetailListWidget->RequestListRefresh()
```

<a id="sym-160004"></a>

## SShaderCostTreeMap::ShowFolderDetail::__anon4fc98d8f0402

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 466 · function

```
SShaderCostTreeMap::ShowFolderDetail::__anon4fc98d8f0402(const TSharedPtr<FShaderFolderNode>& Node)
```

Лямбда AST · строки 466–475

```
465 Захват лямбды — [&CollectAssets, &AssetNodes]
467 Если ((Node->MaterialIndex != INDEX_NONE) && (Node->Cost > 0.f))
469   Вызывает AssetNodes.Add(Node)
471 Перебор — for (const auto& Child : Node->Children)
473   Вызывает CollectAssets(Child)
```

<a id="sym-160005"></a>

## SShaderCostTreeMap::ShowFolderDetail::__anon4fc98d8f0502

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 480 · function

```
SShaderCostTreeMap::ShowFolderDetail::__anon4fc98d8f0502(const TSharedPtr<FShaderFolderNode>& A, const TSharedPtr<FShaderFolderNode>& B)
```

Лямбда AST · строки 480–482

```
479 Захват лямбды — []
481 Возвращает A->Cost > B->Cost
```

<a id="sym-160006"></a>

## BuildMaterialDetailRows

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 517 · function

```
TArray<TSharedPtr<FShaderDetailRow>> BuildMaterialDetailRows(const FShaderAuditSession & Session,int32 MaterialIndex,const TBitArray<> * VisibleShaders)
```

AST · строки 517–591

```
522 Объявляет — TArray<TSharedPtr<FShaderDetailRow>> Rows;
524 Если (!Session.UniqueMaterials.IsValidIndex(MaterialIndex))
526   Возвращает Rows
529 Объявляет — const FShaderAuditSession::FUniqueMaterial& Mat = Session.UniqueMaterials[MaterialIndex];
532 Объявляет — TArray<int32> FilteredIndices;
533 Перебор — for (int32 Idx : Mat.ShaderIndices)
535   Если (!VisibleShaders || (*VisibleShaders)[Idx])
537     Вызывает FilteredIndices.Add(Idx)
542 Вызывает FilteredIndices.Sort([&Session](int32 A, int32 B) { uint32 SizeA = 0, SizeB = 0; if (Session.BytecodeDatabase.IsValid()) { if (const FShaderBytecodeInfo* InfoA = Session.BytecodeDatabase->Find(Session.StableShaderKeyAndValueArray[A].OutputHash)) { SizeA = InfoA->CompressedSize; } if (const FShaderBytecodeInfo* InfoB = Session.BytecodeDatabase->Find(Session.StableShaderKeyAndValueArray[B].OutputHash)) { SizeB = InfoB->CompressedSize; } } if (SizeA != SizeB) { return SizeA > SizeB; } const int32 RCA = Session.GetHashRefCount(Session.StableShaderKeyAndValueArray[A].OutputHash); const int32 RCB = Session.GetHashRefCount(Session.StableShaderKeyAndValueArray[B].OutputHash); return RCA < RCB; })
565 Перебор — for (int32 Idx : FilteredIndices)
567   Объявляет — const FStableShaderKeyAndValue& Entry = Session.StableShaderKeyAndValueArray[Idx];
568   Объявляет — TSharedPtr<FShaderDetailRow> Row = MakeShared<FShaderDetailRow>();
569   Записывает в Row->ShaderType значение Entry.ShaderType
570   Записывает в Row->VFType значение Entry.VFType
571   Записывает в Row->PermutationId значение Entry.PermutationId
572   Записывает в Row->HashString значение Entry.OutputHash.ToString()
573   Записывает в Row->RefCount значение Session.GetHashRefCount(Entry.OutputHash)
575   Если (Session.BytecodeDatabase.IsValid())
577     Объявляет — uint8 Frequency = 0;
578     Объявляет — uint32 CompressedSize = 0;
579     Объявляет — uint32 UncompressedSize = 0;
580     Если (Session.GetShaderBytecodeInfo(Entry.OutputHash, Frequency, CompressedSize, UncompressedSize))
582       Записывает в Row->Size значение CompressedSize
584     Записывает в Row->bSizeWeighted значение true
587   Вызывает Rows.Add(Row)
590 Возвращает Rows
```

<a id="sym-160007"></a>

## BuildMaterialDetailRows::__anon4fc98d8f0602

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 543 · function

```
BuildMaterialDetailRows::__anon4fc98d8f0602(int32 A, int32 B)
```

Лямбда AST · строки 543–563

```
542 Захват лямбды — [&Session]
544 Объявляет — uint32 SizeA = 0, SizeB = 0;
545 Если (Session.BytecodeDatabase.IsValid())
547   Если (const FShaderBytecodeInfo* InfoA = Session.BytecodeDatabase->Find(Session.StableShaderKeyAndValueArray[A].OutputHash))
549     Записывает в SizeA значение InfoA->CompressedSize
551   Если (const FShaderBytecodeInfo* InfoB = Session.BytecodeDatabase->Find(Session.StableShaderKeyAndValueArray[B].OutputHash))
553     Записывает в SizeB значение InfoB->CompressedSize
556 Если (SizeA != SizeB)
558   Возвращает SizeA > SizeB
560 Объявляет — const int32 RCA = Session.GetHashRefCount(Session.StableShaderKeyAndValueArray[A].OutputHash);
561 Объявляет — const int32 RCB = Session.GetHashRefCount(Session.StableShaderKeyAndValueArray[B].OutputHash);
562 Возвращает RCA < RCB
```

<a id="sym-160008"></a>

## SShaderCostTreeMap::ShowAssetDetail

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 593 · function

```
void SShaderCostTreeMap::ShowAssetDetail(int32 MaterialIndex)
```

AST · строки 593–618

```
595 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SShaderCostTreeMap::ShowAssetDetail)
596 Вызывает DetailRows.Empty()
598 Если (DetailSwitcher.IsValid())
600   Вызывает DetailSwitcher->SetActiveWidgetIndex(1)
603 Если (!Session.IsValid() || !Session->UniqueMaterials.IsValidIndex(MaterialIndex))
605   Завершает вызов без значения
608 Записывает в DetailRows значение BuildMaterialDetailRows(*Session, MaterialIndex, &VisibleShaders)
610 Объявляет — const FShaderAuditSession::FUniqueMaterial& Mat = Session->UniqueMaterials[MaterialIndex];
611 Записывает в DetailTitle значение FText::Format(LOCTEXT("AssetDetail", "{0} ({1}) -- {2} shaders"), FText::FromString(Mat.Path), FText::FromString(Mat.ClassName), FText::AsNumber(DetailRows.Num()))
614 Если (ShaderDetailListWidget.IsValid())
616   Вызывает ShaderDetailListWidget->RequestListRefresh()
```

<a id="sym-160009"></a>

## SShaderCostTreeMap::OnGenerateFolderDetailRow

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 620 · function

```
TSharedRef<ITableRow> SShaderCostTreeMap::OnGenerateFolderDetailRow(TSharedPtr<FShaderDetailRow> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 620–661

```
622 Возвращает SNew(STableRow<TSharedPtr<FShaderDetailRow>>, OwnerTable) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.4f) .VAlign(VAlign_Center) .Padding(4.f, 1.f) [ SNew(STextBlock) .Text(FText::FromString(Item->Label)) .ToolTipText(FText::FromString(Item->AssetPath)) ] + SHorizontalBox::Slot() .FillWidth(0.25f) .VAlign(VAlign_Center) .Padding(4.f, 1.f) [ SNew(STextBlock) .Text(FText::FromString(Item->ClassName)) ] + SHorizontalBox::Slot() .FillWidth(0.15f) .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(4.f, 1.f) [ SNew(STextBlock) .Text(FText::AsNumber(Item->ShaderCount)) ] + SHorizontalBox::Slot() .FillWidth(0.2f) .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(4.f, 1.f) [ SNew(STextBlock) .Text(FText::FromString(UE::ShaderAudit::Utils::FormatCost(Item->Cost, Item->bSizeWeighted))) ] ]
```

<a id="sym-160010"></a>

## SShaderCostTreeMap::OnGenerateShaderDetailRow

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 663 · function

```
TSharedRef<ITableRow> SShaderCostTreeMap::OnGenerateShaderDetailRow(TSharedPtr<FShaderDetailRow> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 663–667

```
665 Возвращает SNew(SShaderDetailTableRow, OwnerTable) .Item(Item)
```

<a id="sym-160011"></a>

## SShaderCostTreeMap::OnDetailRowDoubleClicked

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 669 · function

```
void SShaderCostTreeMap::OnDetailRowDoubleClicked(TSharedPtr<FShaderDetailRow> Item)
```

AST · строки 669–678

```
671 Если (!Item.IsValid() || Item->MaterialIndex == INDEX_NONE)
673   Завершает вызов без значения
677 Вызывает NavigateTo(Item->AssetPath)
```

<a id="sym-160012"></a>

## SShaderCostTreeMap::BuildAssetContextMenu

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 680 · function

```
TSharedPtr<SWidget> SShaderCostTreeMap::BuildAssetContextMenu(const TSharedPtr<FShaderFolderNode> & Node)
```

AST · строки 680–716

```
682 Если (!Node.IsValid() || !Session.IsValid())
684   Возвращает TSharedPtr<SWidget>()
689 Объявляет — const bool bHasEditorPath = !Node->EditorPath.IsEmpty();
690 Объявляет — const bool bHasMaterial = Session->UniqueMaterials.IsValidIndex(Node->MaterialIndex);
691 Если (!bHasEditorPath && !bHasMaterial)
693   Возвращает TSharedPtr<SWidget>()
696 Объявляет — const FString AssetPath = bHasEditorPath ? Node->EditorPath : Session->UniqueMaterials[Node->MaterialIndex].Path;
700 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
702 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("BrowseToAsset", "Browse to Asset"), FText::FromString(AssetPath), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this, AssetPath]() { OpenAssetInContentBrowser(AssetPath); })) )
713 Вызывает OnExtendAssetContextMenuHook.ExecuteIfBound(MenuBuilder, AssetPath)
715 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-160013"></a>

## SShaderCostTreeMap::BuildAssetContextMenu::__anon4fc98d8f0702

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 707 · function

```
SShaderCostTreeMap::BuildAssetContextMenu::__anon4fc98d8f0702()
```

Лямбда AST · строки 707–709

```
706 Захват лямбды — [this, AssetPath]
708 Вызывает OpenAssetInContentBrowser(AssetPath)
```

<a id="sym-160014"></a>

## SShaderCostTreeMap::OpenAssetInContentBrowser

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 718 · function

```
void SShaderCostTreeMap::OpenAssetInContentBrowser(const FString & AssetPath)
```

AST · строки 718–728

```
720 Если (OnOpenAssetInContentBrowserHook.IsBound())
722   Вызывает OnOpenAssetInContentBrowserHook.Execute(AssetPath)
724 Иначе
726   Вызывает UE_LOGF(LogShaderAudit, Log, "Browse to asset: %ls (not available in standalone mode)", *AssetPath)
```

<a id="sym-160015"></a>

## SShaderCostTreeMap::NavigateTo

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 734 · function

```
void SShaderCostTreeMap::NavigateTo(const FString & Path)
```

AST · строки 734–794

```
736 Если (bIsNavigating)
736   Завершает вызов без значения
737 Объявляет — TGuardValue<bool> NavigationGuard(bIsNavigating, true);
738 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SShaderCostTreeMap::NavigateTo)
741 Объявляет — FString ResolvedPath;
742 Если (Path == TEXT(".."))
744   Объявляет — FStringView Current(GetCurrentPath());
745   Если (Current == TEXTVIEW("/"))
747     Завершает вызов без значения
750   Если (TSharedPtr<FShaderFolderNode>* CurrentNode = FolderNodeMap.Find(GetCurrentPath()))
752     Если (TSharedPtr<FShaderFolderNode> Parent = (*CurrentNode)->Parent.Pin())
754       Записывает в ResolvedPath значение Parent->FullPath
756     Иначе
758       Записывает в ResolvedPath значение TEXT("/")
761   Иначе
763     Завершает вызов без значения
766 Иначе
768   Записывает в ResolvedPath значение Path
772 Объявляет — TSharedPtr<FShaderFolderNode>* Found = FolderNodeMap.Find(ResolvedPath);
773 Если (!Found)
775   Завершает вызов без значения
779 Если (!bIsHistoryNavigation)
782   Вызывает NavigationHistory.SetNum(HistoryIndex + 1)
783   Вызывает NavigationHistory.Add(ResolvedPath)
784   Записывает в HistoryIndex значение NavigationHistory.Num() - 1
788 Объявляет — FString FolderPath = (*Found)->FullPath;
790 Вызывает RebuildTreeMap()
791 Вызывает RebuildBreadcrumb()
792 Вызывает ExpandFolderTreeTo(FolderPath)
793 Вызывает RefreshDetailPanel(FolderPath)
```

<a id="sym-160016"></a>

## SShaderCostTreeMap::ExpandFolderTreeTo

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 796 · function

```
void SShaderCostTreeMap::ExpandFolderTreeTo(const FString & FolderPath)
```

AST · строки 796–828

```
798 Если (!FolderTreeWidget.IsValid())
800   Завершает вызов без значения
804 Объявляет — TSharedPtr<FShaderFolderNode>* TargetPtr = FolderNodeMap.Find(FolderPath);
805 Если (!TargetPtr)
807   Завершает вызов без значения
811 Объявляет — TArray<TSharedPtr<FShaderFolderNode>> Ancestors;
812 Объявляет — TSharedPtr<FShaderFolderNode> Walk = (*TargetPtr)->Parent.Pin();
813 Цикл с условием — while (Walk.IsValid())
815   Вызывает Ancestors.Add(Walk)
816   Записывает в Walk значение Walk->Parent.Pin()
820 Цикл — for (int32 i = Ancestors.Num() - 1; i >= 0; --i)
822   Вызывает FolderTreeWidget->SetItemExpansion(Ancestors[i], true)
826 Вызывает FolderTreeWidget->SetSelection(*TargetPtr, ESelectInfo::Direct)
827 Вызывает FolderTreeWidget->RequestScrollIntoView(*TargetPtr)
```

<a id="sym-160017"></a>

## SShaderCostTreeMap::RebuildBreadcrumb

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 834 · function

```
void SShaderCostTreeMap::RebuildBreadcrumb()
```

AST · строки 834–863

```
836 Если (!BreadcrumbTrail.IsValid())
838   Завершает вызов без значения
841 Вызывает BreadcrumbTrail->ClearCrumbs()
845 Объявляет — TSharedPtr<FShaderFolderNode>* CurrentNode = FolderNodeMap.Find(GetCurrentPath());
846 Если (CurrentNode && CurrentNode->IsValid())
849   Объявляет — TArray<TSharedPtr<FShaderFolderNode>> Ancestors;
850   Объявляет — TSharedPtr<FShaderFolderNode> Walk = *CurrentNode;
851   Цикл с условием — while (Walk.IsValid() && Walk->FullPath != TEXT("/"))
853     Вызывает Ancestors.Add(Walk)
854     Записывает в Walk значение Walk->Parent.Pin()
858   Цикл — for (int32 i = Ancestors.Num() - 1; i >= 0; --i)
860     Вызывает BreadcrumbTrail->PushCrumb(FText::FromString(Ancestors[i]->Name), Ancestors[i]->FullPath)
```

<a id="sym-160018"></a>

## SShaderCostTreeMap::OnBreadcrumbClicked

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 865 · function

```
void SShaderCostTreeMap::OnBreadcrumbClicked(const FString & Path)
```

Передаёт управление NavigateTo с аргументами Path. Сам вызов записан как отдельная инструкция.

AST · строки 865–868

```
867 Вызывает NavigateTo(Path)
```

<a id="sym-160019"></a>

## SShaderCostTreeMap::StartPathEdit

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 870 · function

```
void SShaderCostTreeMap::StartPathEdit()
```

AST · строки 870–878

```
872 Если (PathSwitcher.IsValid() && PathEditBox.IsValid())
874   Вызывает PathEditBox->SetText(FText::FromString(GetCurrentPath()))
875   Вызывает PathSwitcher->SetActiveWidgetIndex(1)
876   Вызывает FSlateApplication::Get().SetKeyboardFocus(PathEditBox)
```

<a id="sym-160020"></a>

## SShaderCostTreeMap::OnPathEditCommitted

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 880 · function

```
void SShaderCostTreeMap::OnPathEditCommitted(const FText & NewText,ETextCommit::Type CommitType)
```

AST · строки 880–900

```
883 Если (PathSwitcher.IsValid())
885   Вызывает PathSwitcher->SetActiveWidgetIndex(0)
888 Если (CommitType != ETextCommit::OnEnter)
890   Завершает вызов без значения
893 Объявляет — FString Path = NewText.ToString().TrimStartAndEnd();
894 Если (Path.IsEmpty())
896   Записывает в Path значение TEXT("/")
899 Вызывает NavigateTo(Path)
```

<a id="sym-160021"></a>

## SShaderCostTreeMap::OnRefCountCommitted

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 906 · function

```
void SShaderCostTreeMap::OnRefCountCommitted(int32 NewValue,ETextCommit::Type CommitType)
```

AST · строки 906–910

```
908 Записывает в MaxRefCount значение FMath::Max(0, NewValue)
909 Вызывает ApplyFilters()
```

<a id="sym-160022"></a>

## SShaderCostTreeMap::OnFilterCommitted

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 912 · function

```
void SShaderCostTreeMap::OnFilterCommitted(const FText & Text,ETextCommit::Type CommitType)
```

AST · строки 912–938

```
914 Если (CommitType != ETextCommit::OnEnter || !Session.IsValid())
916   Завершает вызов без значения
919 Объявляет — const FString Expression = Text.ToString().TrimStartAndEnd();
920 Если (Expression.IsEmpty())
922   Завершает вызов без значения
925 Объявляет — FShaderFilterNode Root;
926 Объявляет — FString Error;
927 Если (!FShaderFilterNode::Parse(Expression, Root, Error))
929   Вызывает UE_LOGF(LogShaderAudit, Warning, "Filter parse error: %ls", *Error)
931   Завершает вызов без значения
934 Вызывает ActiveFilters.Add(MoveTemp(Root))
935 Вызывает ActiveFilterStrings.Add(Expression)
936 Вызывает RebuildFilterTags()
937 Вызывает ApplyFilters()
```

<a id="sym-160023"></a>

## SShaderCostTreeMap::RemoveFilter

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 940 · function

```
void SShaderCostTreeMap::RemoveFilter(int32 Index)
```

AST · строки 940–949

```
942 Если (ActiveFilters.IsValidIndex(Index))
944   Вызывает ActiveFilters.RemoveAt(Index)
945   Вызывает ActiveFilterStrings.RemoveAt(Index)
946   Вызывает RebuildFilterTags()
947   Вызывает ApplyFilters()
```

<a id="sym-160024"></a>

## SShaderCostTreeMap::ApplyFilters

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 951 · function

```
void SShaderCostTreeMap::ApplyFilters()
```

AST · строки 951–960

```
953 Если (!Session.IsValid())
955   Завершает вызов без значения
958 Вызывает BuildVisibleShaders(*Session, ActiveFilters, MaxRefCount, VisibleShaders)
959 Вызывает RebuildFromFilters()
```

<a id="sym-160025"></a>

## SShaderCostTreeMap::RebuildFilterTags

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 962 · function

```
void SShaderCostTreeMap::RebuildFilterTags()
```

AST · строки 962–1016

```
964 Если (!FilterTagBox.IsValid())
966   Завершает вызов без значения
969 Вызывает FilterTagBox->ClearChildren()
971 Цикл — for (int32 Idx = 0; Idx < ActiveFilterStrings.Num(); ++Idx)
973   Объявляет — const int32 FilterIndex = Idx;
975   Операция — FilterTagBox->AddSlot() .Padding(2.f) [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(6.f, 2.f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(ActiveFilterStrings[Idx])) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.f, 0.f, 0.f, 0.f) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FCoreStyle::Get(), "NoBorder") .ContentPadding(0) .OnClicked_Lambda([this, FilterIndex]() -> FReply { RemoveFilter(FilterIndex); return FReply::Handled(); }) [ SNew(STextBlock) .Text(FText::FromString(TEXT("x"))) .Font(FCoreStyle::Get().GetFontStyle("SmallFont")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] ] ] ]
```

<a id="sym-160026"></a>

## SShaderCostTreeMap::RebuildFilterTags::__anon4fc98d8f0802

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 1002 · function

```
FReply SShaderCostTreeMap::RebuildFilterTags::__anon4fc98d8f0802()
```

Лямбда AST · строки 1002–1005

```
1001 Захват лямбды — [this, FilterIndex]
1003 Вызывает RemoveFilter(FilterIndex)
1004 Возвращает FReply::Handled()
```

<a id="sym-160027"></a>

## SShaderCostTreeMap::GetFilterSuggestions

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 1018 · function

```
void SShaderCostTreeMap::GetFilterSuggestions(const FString & Text,TArray<FString> & OutSuggestions)
```

AST · строки 1018–1021

```
1020 Вызывает GetShaderFilterSuggestions(Text, Session.Get(), OutSuggestions)
```

<a id="sym-160028"></a>

## SShaderCostTreeMap::GetRefCountLabel

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 1023 · function

```
FText SShaderCostTreeMap::GetRefCountLabel() const
```

AST · строки 1023–1030

```
1025 Если (MaxRefCount <= 0)
1027   Возвращает LOCTEXT("AllRefCounts", "All")
1029 Возвращает FText::Format(LOCTEXT("MaxRC", "<={0}"), FText::AsNumber(MaxRefCount))
```

<a id="sym-160029"></a>

## SShaderCostTreeMap::GetStatsLabel

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 1032 · function

```
FText SShaderCostTreeMap::GetStatsLabel() const
```

AST · строки 1032–1035

```
1034 Возвращает CachedStatsLabel
```

<a id="sym-160030"></a>

## SShaderCostTreeMap::UpdateCachedStats

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 1037 · function

```
void SShaderCostTreeMap::UpdateCachedStats()
```

AST · строки 1037–1075

```
1039 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SShaderCostTreeMap::UpdateCachedStats)
1040 Если (!Session.IsValid())
1042   Записывает в CachedStatsLabel значение LOCTEXT("NoDataStats", "No data")
1043   Завершает вызов без значения
1047 Объявляет — int32 TotalShaders = RootFolderData.IsValid() ? RootFolderData->ShaderCount : 0;
1048 Объявляет — int32 TotalAssets = 0;
1049 Объявляет — int32 UniqueHashes = 0;
1052 Перебор — for (const auto& Pair : FolderNodeMap)
1054   Если (Pair.Value->bIsAsset && Pair.Value->ShaderCount > 0)
1056     Операция — TotalAssets++
1061 Объявляет — TSet<FShaderHash> VisibleHashes;
1062 Цикл — for (int32 Idx = 0; Idx < VisibleShaders.Num(); ++Idx)
1064   Если (VisibleShaders[Idx])
1066     Вызывает VisibleHashes.Add(Session->StableShaderKeyAndValueArray[Idx].OutputHash)
1069 Записывает в UniqueHashes значение VisibleHashes.Num()
1071 Записывает в CachedStatsLabel значение FText::Format(LOCTEXT("Stats", "Shaders: {0} | Assets: {1} | Unique hashes: {2}"), FText::AsNumber(TotalShaders), FText::AsNumber(TotalAssets), FText::AsNumber(UniqueHashes))
```

<a id="sym-160031"></a>

## SShaderCostTreeMap::OnDepthCommitted

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 1077 · function

```
void SShaderCostTreeMap::OnDepthCommitted(int32 NewValue,ETextCommit::Type CommitType)
```

AST · строки 1077–1084

```
1079 Записывает в MaxTreeDepth значение FMath::Max(1, NewValue)
1081 Вызывает RebuildTreeMap()
1083 Вызывает RefreshDetailPanel(GetCurrentPath())
```

<a id="sym-160032"></a>

## SShaderCostTreeMap::GetDepthLabel

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap.cpp, строка 1086 · function

```
FText SShaderCostTreeMap::GetDepthLabel() const
```

AST · строки 1086–1093

```
1088 Если (MaxTreeDepth <= 0)
1090   Возвращает LOCTEXT("DepthAll", "All")
1092 Возвращает FText::AsNumber(MaxTreeDepth)
```

<a id="sym-160033"></a>

## SShaderCostSTreeMap::DECLARE_DELEGATE_OneParam

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap_Construct.cpp, строка 64 · prototype

```
SShaderCostSTreeMap::DECLARE_DELEGATE_OneParam(FOnWheelNavigate,const FString &)
```

Явное объявление · строки 64–64

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnWheelNavigate,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-160034"></a>

## SShaderCostSTreeMap::SLATE_BEGIN_ARGS

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap_Construct.cpp, строка 66 · function

```
SShaderCostSTreeMap::SLATE_BEGIN_ARGS(SShaderCostSTreeMap)
```

AST · строки 66–68

```
67 Инициализирует — : _AllowEditing(false)
68 Пустое тело функции.
```

<a id="sym-160035"></a>

## SShaderCostSTreeMap::SLATE_ATTRIBUTE

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap_Construct.cpp, строка 69 · function

```
SShaderCostSTreeMap::SLATE_ATTRIBUTE(bool,AllowEditing)
```

Границы Ctags · строки 69–85

```
77 Записывает в OnWheelNavigate значение InArgs._OnWheelNavigate
79 Объявляет — STreeMap::FArguments ParentArgs;
80 Записывает в ParentArgs._AllowEditing значение InArgs._AllowEditing
81 Записывает в ParentArgs._OnTreeMapNodeDoubleClicked значение InArgs._OnTreeMapNodeDoubleClicked
82 Записывает в ParentArgs._OnTreeMapNodeRightClicked значение InArgs._OnTreeMapNodeRightClicked
84 Вызывает STreeMap::Construct(ParentArgs, InTreeMapNodeData, InCustomization)
```

<a id="sym-160036"></a>

## SShaderCostSTreeMap::OnMouseWheel

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap_Construct.cpp, строка 87 · function

```
FReply SShaderCostSTreeMap::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 87–135

```
89 Если (IsNavigationTransitionActive() || !OnWheelNavigate.IsBound())
91   Возвращает FReply::Unhandled()
94 Если (MouseEvent.GetWheelDelta() > 0)
96   Объявляет — const FTreeMapNodeVisualInfo* NodeVisualUnderCursor = FindNodeVisualUnderCursor(MyGeometry, MouseEvent.GetScreenSpacePosition());
97   Если (NodeVisualUnderCursor != nullptr)
99     Объявляет — FTreeMapNodeDataPtr CurrentRoot = GetTreeRoot();
100     Объявляет — FTreeMapNodeDataPtr NextNode = NodeVisualUnderCursor->NodeData->AsShared();
101     Тело цикла — do
103       Объявляет — FTreeMapNodeDataPtr NodeParent;
104       Если (NextNode->Parent != nullptr)
106         Записывает в NodeParent значение NextNode->Parent->AsShared()
109       Если (NodeParent == CurrentRoot)
111         Выходит из ближайшего цикла или switch — break;
113       Записывает в NextNode значение NodeParent
101     Условие продолжения — (NextNode.IsValid())
117     Если (NextNode.IsValid() && !NextNode->LogicalName.IsEmpty())
119       Вызывает OnWheelNavigate.Execute(NextNode->LogicalName)
120       Возвращает FReply::Handled()
124 Иначе
124   Если (MouseEvent.GetWheelDelta() < 0)
126     Объявляет — FTreeMapNodeDataPtr CurrentRoot = GetTreeRoot();
127     Если (CurrentRoot.IsValid())
129       Вызывает OnWheelNavigate.Execute(TEXT(".."))
130       Возвращает FReply::Handled()
134 Возвращает FReply::Unhandled()
```

<a id="sym-160037"></a>

## SShaderCostSTreeMap::OnMouseButtonUp

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap_Construct.cpp, строка 137 · function

```
FReply SShaderCostSTreeMap::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 137–146

```
139 Если (MouseEvent.GetEffectingButton() == EKeys::ThumbMouseButton || MouseEvent.GetEffectingButton() == EKeys::ThumbMouseButton2)
142   Возвращает FReply::Unhandled()
145 Возвращает STreeMap::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-160038"></a>

## SShaderCostSTreeMap::OnMouseMove

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap_Construct.cpp, строка 150 · function

```
FReply SShaderCostSTreeMap::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 150–155

```
152 Объявляет — FReply Reply = STreeMap::OnMouseMove(MyGeometry, MouseEvent);
153 Вызывает Invalidate(EInvalidateWidgetReason::Paint)
154 Возвращает Reply
```

<a id="sym-160039"></a>

## SShaderCostSTreeMap::OnMouseLeave

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap_Construct.cpp, строка 157 · function

```
void SShaderCostSTreeMap::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 157–161

```
159 Вызывает STreeMap::OnMouseLeave(MouseEvent)
160 Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-160040"></a>

## SShaderCostSTreeMap::Tick

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap_Construct.cpp, строка 172 · function

```
void SShaderCostSTreeMap::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 172–190

```
174 Вызывает STreeMap::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
176 Объявляет — const FVector2D LocalSize = AllottedGeometry.GetLocalSize();
177 Объявляет — const FTreeMapNodeDataPtr Root = GetTreeRoot();
178 Если (!Root.IsValid() || LocalSize.X <= 0.f || LocalSize.Y <= 0.f)
180   Завершает вызов без значения
188 Объявляет — const float TotalArea = LocalSize.X * LocalSize.Y;
189 Вызывает TrimSmallCellLabels(*Root, TotalArea, Root->Size)
```

<a id="sym-160041"></a>

## SShaderCostSTreeMap::TruncateToFit

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap_Construct.cpp, строка 203 · function

```
void SShaderCostSTreeMap::TruncateToFit(FString & InOut,float CellWidthPx)
```

AST · строки 203–220

```
205 Если (InOut.IsEmpty())
207   Завершает вызов без значения
209 Объявляет — const float CharWidth = FMath::Max(0.5f, UE::ShaderAudit::TreeMapCVars::ApproxCharWidthPx);
210 Объявляет — const float UsableWidth = FMath::Max(0.f, CellWidthPx - UE::ShaderAudit::TreeMapCVars::CellTextPaddingPx);
211 Объявляет — const int32 MaxChars = FMath::FloorToInt(UsableWidth / CharWidth);
212 Если (MaxChars <= 0)
214   Вызывает InOut.Empty()
216 Иначе
216   Если (InOut.Len() > MaxChars)
218     Вызывает InOut.LeftInline(MaxChars, EAllowShrinking::No)
```

<a id="sym-160042"></a>

## SShaderCostSTreeMap::TrimSmallCellLabels

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap_Construct.cpp, строка 223 · function

```
void SShaderCostSTreeMap::TrimSmallCellLabels(FTreeMapNodeData & Node,float ParentArea,float ParentSize)
```

AST · строки 223–255

```
225 Объявляет — float CellArea = ParentArea;
226 Если (ParentSize > 0.f && Node.Size > 0.f)
228   Записывает в CellArea значение (Node.Size / ParentSize) * ParentArea
229   Объявляет — const float ApproxWidth = FMath::Sqrt(CellArea);
230   Объявляет — const float MinLabelWidthPx = UE::ShaderAudit::TreeMapCVars::MinLabelWidthPx;
231   Если (MinLabelWidthPx > 0.f && ApproxWidth < MinLabelWidthPx)
233     Вызывает Node.Name.Empty()
234     Вызывает Node.Name2.Empty()
235     Вызывает Node.CenterText.Empty()
237   Иначе
242     Вызывает TruncateToFit(Node.Name, ApproxWidth)
243     Вызывает TruncateToFit(Node.Name2, ApproxWidth)
244     Вызывает TruncateToFit(Node.CenterText, ApproxWidth)
248 Перебор — for (const TSharedPtr<FTreeMapNodeData>& Child : Node.Children)
250   Если (Child.IsValid())
252     Вызывает TrimSmallCellLabels(*Child, CellArea, Node.Size)
```

<a id="sym-160043"></a>

## SShaderCostTreeMap::Construct

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap_Construct.cpp, строка 264 · function

```
void SShaderCostTreeMap::Construct(const FArguments & InArgs)
```

AST · строки 264–295

```
266 Записывает в OnExtendAssetContextMenuHook значение InArgs._OnExtendAssetContextMenu
267 Записывает в OnOpenAssetInContentBrowserHook значение InArgs._OnOpenAssetInContentBrowser
269 Записывает в RootTreeMapNode значение MakeShared<FTreeMapNodeData>()
270 Записывает в RootTreeMapNode->Name значение TEXT("/")
272 Записывает в FolderDetailHeaderRow значение SNew(SHeaderRow) + SHeaderRow::Column("Name").DefaultLabel(LOCTEXT("FDName", "Name")).FillWidth(0.4f) + SHeaderRow::Column("Class").DefaultLabel(LOCTEXT("FDClass", "Class")).FillWidth(0.25f) + SHeaderRow::Column("Shaders").DefaultLabel(LOCTEXT("FDShaders", "Shaders")).FillWidth(0.15f).HAlignCell(HAlign_Right) + SHeaderRow::Column("Cost").DefaultLabel(LOCTEXT("FDCost", "Cost")).FillWidth(0.2f).HAlignCell(HAlign_Right)
278 Записывает в ShaderDetailHeaderRow значение SNew(SHeaderRow) + SHeaderRow::Column("ShaderType").DefaultLabel(LOCTEXT("SDShaderType", "ShaderType")).FillWidth(0.2f) + SHeaderRow::Column("VFType").DefaultLabel(LOCTEXT("SDVFType", "VFType")).FillWidth(0.15f) + SHeaderRow::Column("Perm").DefaultLabel(LOCTEXT("SDPerm", "Perm")).FillWidth(0.15f) + SHeaderRow::Column("Hash").DefaultLabel(LOCTEXT("SDHash", "Hash")).FillWidth(0.25f) + SHeaderRow::Column("RefCount").DefaultLabel(LOCTEXT("SDRefCount", "RefCount")).FillWidth(0.1f).HAlignCell(HAlign_Right) + SHeaderRow::Column("Size").DefaultLabel(LOCTEXT("SDSize", "Size")).FillWidth(0.15f).HAlignCell(HAlign_Right)
286 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight().Padding(4.f) [ MakeToolbar() ] + SVerticalBox::Slot().AutoHeight().Padding(4.f, 2.f, 4.f, 0.f) [ MakeFilterBar() ] + SVerticalBox::Slot().AutoHeight().Padding(4.f, 2.f, 4.f, 2.f) [ MakeFilterTagBar() ] + SVerticalBox::Slot().AutoHeight().Padding(4.f, 2.f, 4.f, 2.f) [ MakePathBar() ] + SVerticalBox::Slot().FillHeight(1.f) [ MakeContentArea() ] ]
```

<a id="sym-160044"></a>

## SShaderCostTreeMap::MakeToolbar

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap_Construct.cpp, строка 297 · function

```
TSharedRef<SWidget> SShaderCostTreeMap::MakeToolbar()
```

AST · строки 297–384

```
299 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 0.f) [ SNew(STextBlock) .Text(LOCTEXT("MaxRefCount", "Max Refcount:")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 0.f) [ SNew(SNumericEntryBox<int32>) .AllowSpin(true) .MinValue(0) .MaxValue(100) .Value(this, &SShaderCostTreeMap::GetRefCountValue) .OnValueCommitted(this, &SShaderCostTreeMap::OnRefCountCommitted) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 0.f) [ SNew(STextBlock) .Text(this, &SShaderCostTreeMap::GetRefCountLabel) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(16.f, 0.f, 4.f, 0.f) [ SNew(STextBlock) .Text(LOCTEXT("TreeDepth", "Tree Depth:")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 0.f) [ SNew(SNumericEntryBox<int32>) .AllowSpin(true) .MinValue(1) .MaxValue(20) .Value(this, &SShaderCostTreeMap::GetDepthValue) .OnValueCommitted(this, &SShaderCostTreeMap::OnDepthCommitted) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(16.f, 0.f, 4.f, 0.f) [ SNew(SCheckBox) .Style(FCoreStyle::Get(), "ToggleButtonCheckbox") .IsChecked_Lambda([this]() { return TreeMapMode == ETreeMapMode::MaterialHierarchy ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { TreeMapMode = (NewState == ECheckBoxState::Checked) ? ETreeMapMode::MaterialHierarchy : ETreeMapMode::FolderTree; RebuildFromFilters(); NavigateTo(TEXT("/")); }) .ToolTipText(LOCTEXT("HierarchyToggleTip", "Toggle between folder view and material hierarchy view")) [ SNew(STextBlock) .Text(LOCTEXT("HierarchyToggle", "Material Hierarchy")) ] ] + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(8.f, 0.f) [ SNew(STextBlock) .Text(this, &SShaderCostTreeMap::GetStatsLabel) ]
```

<a id="sym-160045"></a>

## SShaderCostTreeMap::MakeToolbar::__anon0971d0f30102

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap_Construct.cpp, строка 361 · function

```
SShaderCostTreeMap::MakeToolbar::__anon0971d0f30102()
```

Лямбда AST · строки 361–361

```
361 Захват лямбды — [this]
361 Возвращает TreeMapMode == ETreeMapMode::MaterialHierarchy ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-160046"></a>

## SShaderCostTreeMap::MakeToolbar::__anon0971d0f30202

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap_Construct.cpp, строка 363 · function

```
SShaderCostTreeMap::MakeToolbar::__anon0971d0f30202(ECheckBoxState NewState)
```

Лямбда AST · строки 363–367

```
362 Захват лямбды — [this]
364 Записывает в TreeMapMode значение (NewState == ECheckBoxState::Checked) ? ETreeMapMode::MaterialHierarchy : ETreeMapMode::FolderTree
365 Вызывает RebuildFromFilters()
366 Вызывает NavigateTo(TEXT("/"))
```

<a id="sym-160047"></a>

## SShaderCostTreeMap::MakeFilterBar

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap_Construct.cpp, строка 386 · function

```
TSharedRef<SWidget> SShaderCostTreeMap::MakeFilterBar()
```

AST · строки 386–425

```
388 Возвращает SNew(SHorizontalBox) // Hash search (convenience shortcut) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 4.f, 0.f) [ SNew(SBox) .WidthOverride(220.f) [ SAssignNew(HashSearchBox, SSearchBox) .HintText(LOCTEXT("HashSearchHint", "Hash contains...")) .OnTextCommitted_Lambda([this](const FText& Text, ETextCommit::Type CommitType) { if (CommitType != ETextCommit::OnEnter) { return; } const FString Hash = Text.ToString().TrimStartAndEnd(); if (Hash.IsEmpty()) { return; } const FText Expression = FText::FromString(FString::Printf(TEXT("shader.hash contains %s"), *Hash)); OnFilterCommitted(Expression, ETextCommit::OnEnter); HashSearchBox->SetText(FText::GetEmpty()); }) ] ] // Full expression filter + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SSuggestionTextBox) .HintText(LOCTEXT("FilterHint", "Filter: asset.class == Material && shader.size < 1MB")) .OnTextCommitted(this, &SShaderCostTreeMap::OnFilterCommitted) .OnShowingSuggestions_Lambda([this](const FString& Text, TArray<FString>& OutSuggestions) { GetFilterSuggestions(Text, OutSuggestions); }) .ClearKeyboardFocusOnCommit(false) ]
```

<a id="sym-160048"></a>

## SShaderCostTreeMap::MakeFilterBar::__anon0971d0f30302

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap_Construct.cpp, строка 401 · function

```
SShaderCostTreeMap::MakeFilterBar::__anon0971d0f30302(const FText& Text, ETextCommit::Type CommitType)
```

Лямбда AST · строки 401–408

```
400 Захват лямбды — [this]
402 Если (CommitType != ETextCommit::OnEnter)
402   Завершает вызов без значения
403 Объявляет — const FString Hash = Text.ToString().TrimStartAndEnd();
404 Если (Hash.IsEmpty())
404   Завершает вызов без значения
405 Объявляет — const FText Expression = FText::FromString(FString::Printf(TEXT("shader.hash contains %s"), *Hash));
406 Вызывает OnFilterCommitted(Expression, ETextCommit::OnEnter)
407 Вызывает HashSearchBox->SetText(FText::GetEmpty())
```

<a id="sym-160049"></a>

## SShaderCostTreeMap::MakeFilterBar::__anon0971d0f30402

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap_Construct.cpp, строка 420 · function

```
SShaderCostTreeMap::MakeFilterBar::__anon0971d0f30402(const FString& Text, TArray<FString>& OutSuggestions)
```

Лямбда AST · строки 420–422

```
419 Захват лямбды — [this]
421 Вызывает GetFilterSuggestions(Text, OutSuggestions)
```

<a id="sym-160050"></a>

## SShaderCostTreeMap::MakeFilterTagBar

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap_Construct.cpp, строка 427 · function

```
TSharedRef<SWidget> SShaderCostTreeMap::MakeFilterTagBar()
```

AST · строки 427–431

```
429 Возвращает SAssignNew(FilterTagBox, SWrapBox) .UseAllottedSize(true)
```

<a id="sym-160051"></a>

## SShaderCostTreeMap::MakePathBar

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap_Construct.cpp, строка 433 · function

```
TSharedRef<SWidget> SShaderCostTreeMap::MakePathBar()
```

AST · строки 433–461

```
435 Возвращает SAssignNew(PathSwitcher, SWidgetSwitcher) .WidgetIndex(0) // Slot 0: Breadcrumb (default) + SWidgetSwitcher::Slot() [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("NoBorder")) .OnMouseDoubleClick_Lambda([this](const FGeometry&, const FPointerEvent&) -> FReply { StartPathEdit(); return FReply::Handled(); }) [ SAssignNew(BreadcrumbTrail, SBreadcrumbTrail<FString>) .OnCrumbClicked(this, &SShaderCostTreeMap::OnBreadcrumbClicked) ] ] // Slot 1: Editable text box + SWidgetSwitcher::Slot() [ SAssignNew(PathEditBox, SEditableTextBox) .HintText(LOCTEXT("PathHint", "Type a path...")) .OnTextCommitted(this, &SShaderCostTreeMap::OnPathEditCommitted) ]
```

<a id="sym-160052"></a>

## SShaderCostTreeMap::MakePathBar::__anon0971d0f30502

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap_Construct.cpp, строка 444 · function

```
FReply SShaderCostTreeMap::MakePathBar::__anon0971d0f30502(const FGeometry&, const FPointerEvent&)
```

Лямбда AST · строки 444–447

```
443 Захват лямбды — [this]
445 Вызывает StartPathEdit()
446 Возвращает FReply::Handled()
```

<a id="sym-160053"></a>

## SShaderCostTreeMap::MakeContentArea

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap_Construct.cpp, строка 463 · function

```
TSharedRef<SWidget> SShaderCostTreeMap::MakeContentArea()
```

AST · строки 463–565

```
465 Возвращает SNew(SSplitter) .Orientation(Orient_Horizontal) // Left: Folder tree + SSplitter::Slot() .Value(0.25f) [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder")) .Padding(2.f) [ SNew(SInvalidationPanel) [ SAssignNew(FolderTreeWidget, STreeView<TSharedPtr<FShaderFolderNode>>) .TreeItemsSource(&SidebarRootNodes) .OnGenerateRow(this, &SShaderCostTreeMap::OnGenerateFolderRow) .OnGetChildren(this, &SShaderCostTreeMap::OnGetFolderChildren) .OnSelectionChanged(this, &SShaderCostTreeMap::OnFolderSelectionChanged) .OnContextMenuOpening_Lambda([this]() -> TSharedPtr<SWidget> { if (!FolderTreeWidget.IsValid()) { return TSharedPtr<SWidget>(); } TArray<TSharedPtr<FShaderFolderNode>> Selected = FolderTreeWidget->GetSelectedItems(); if (Selected.Num() == 0 || !Selected[0].IsValid()) { return TSharedPtr<SWidget>(); } return BuildAssetContextMenu(Selected[0]); }) .SelectionMode(ESelectionMode::Single) ] ] ] // Right: Detail panel + Treemap + SSplitter::Slot() .Value(0.75f) [ SNew(SSplitter) .Orientation(Orient_Vertical) // Top-right: Detail panel + SSplitter::Slot() .Value(0.35f) [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder")) .Padding(4.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 0.f, 0.f, 4.f) [ SNew(STextBlock) .Text(this, &SShaderCostTreeMap::GetDetailTitle) .Font(FCoreStyle::Get().GetFontStyle("DetailsView.CategoryFontStyle")) ] + SVerticalBox::Slot() .FillHeight(1.f) [ SAssignNew(DetailSwitcher, SWidgetSwitcher) .WidgetIndex(0) // Slot 0: Folder detail (plain STextBlock rows) + SWidgetSwitcher::Slot() [ SNew(SInvalidationPanel) [ SAssignNew(FolderDetailListWidget, SListView<TSharedPtr<FShaderDetailRow>>) .ListItemsSource(&DetailRows) .OnGenerateRow(this, &SShaderCostTreeMap::OnGenerateFolderDetailRow) .OnMouseButtonDoubleClick(this, &SShaderCostTreeMap::OnDetailRowDoubleClicked) .HeaderRow(FolderDetailHeaderRow.ToSharedRef()) ] ] // Slot 1: Shader detail (selectable SEditableText rows) + SWidgetSwitcher::Slot() [ SNew(SInvalidationPanel) [ SAssignNew(ShaderDetailListWidget, SListView<TSharedPtr<FShaderDetailRow>>) .ListItemsSource(&DetailRows) .OnGenerateRow(this, &SShaderCostTreeMap::OnGenerateShaderDetailRow) .HeaderRow(ShaderDetailHeaderRow.ToSharedRef()) ] ] ] ] ] // Bottom-right: Treemap + SSplitter::Slot() .Value(0.65f) [ SNew(SInvalidationPanel) [ SAssignNew(TreeMapWidget, SShaderCostSTreeMap, RootTreeMapNode.ToSharedRef(), nullptr) .OnTreeMapNodeDoubleClicked(this, &SShaderCostTreeMap::OnTreeMapNodeDoubleClicked) .OnTreeMapNodeRightClicked(this, &SShaderCostTreeMap::OnTreeMapNodeRightClicked) .OnWheelNavigate(this, &SShaderCostTreeMap::OnTreeMapWheelNavigate) ] ] ]
```

<a id="sym-160054"></a>

## SShaderCostTreeMap::MakeContentArea::__anon0971d0f30602

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderCostTreeMap_Construct.cpp, строка 484 · function

```
TSharedPtr<SWidget> SShaderCostTreeMap::MakeContentArea::__anon0971d0f30602()
```

Лямбда AST · строки 484–489

```
483 Захват лямбды — [this]
485 Если (!FolderTreeWidget.IsValid())
485   Возвращает TSharedPtr<SWidget>()
486 Объявляет — TArray<TSharedPtr<FShaderFolderNode>> Selected = FolderTreeWidget->GetSelectedItems();
487 Если (Selected.Num() == 0 || !Selected[0].IsValid())
487   Возвращает TSharedPtr<SWidget>()
488 Возвращает BuildAssetContextMenu(Selected[0])
```

<a id="sym-160055"></a>

## SShaderSessionView::Construct

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderSessionView.cpp, строка 21 · function

```
void SShaderSessionView::Construct(const FArguments & InArgs)
```

AST · строки 21–166

```
23 Записывает в Session значение InArgs._Session
24 Записывает в OnFetchMaterialHierarchyHook значение InArgs._OnFetchMaterialHierarchy
25 Операция — ChildSlot [ SNew(SVerticalBox) // Toolbar: view toggle + SVerticalBox::Slot() .AutoHeight() .Padding(4.f) [ SAssignNew(ToolbarBox, SHorizontalBox) // View toggle buttons + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SButton) .Text(LOCTEXT("SpreadsheetView", "Spreadsheets")) .OnClicked_Lambda([this]() { if (ViewSwitcher.IsValid()) { ViewSwitcher->SetActiveWidgetIndex(0); } return FReply::Handled(); }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SButton) .Text(LOCTEXT("RawSHKView", "Raw SHK")) .OnClicked_Lambda([this]() { if (ViewSwitcher.IsValid()) { ViewSwitcher->SetActiveWidgetIndex(1); } return FReply::Handled(); }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SButton) .Text(LOCTEXT("TreemapView", "Cost Treemap")) .OnClicked_Lambda([this]() { if (ViewSwitcher.IsValid()) { ViewSwitcher->SetActiveWidgetIndex(2); } return FReply::Handled(); }) ] // "Fetch Material Hierarchy" button -- visible only when the caller bound a hook // (typically: editor module that walks the Asset Registry). + SHorizontalBox::Slot() .AutoWidth() .Padding(16.f, 0.f, 2.f, 0.f) [ SNew(SButton) .Visibility_Lambda([this]() { return OnFetchMaterialHierarchyHook.IsBound() ? EVisibility::Visible : EVisibility::Collapsed; }) .Text_Lambda([this]() { return Session.IsValid() && Session->HasMaterialHierarchy() ? LOCTEXT("HierarchyLoaded", "Material Hierarchy Loaded") : LOCTEXT("FetchHierarchy", "Fetch Material Hierarchy"); }) .ToolTipText(LOCTEXT("FetchHierarchyTip", "Fetch material parent hierarchy from the editor's Asset Registry.")) .OnClicked_Lambda([this]() { if (!Session.IsValid()) { return FReply::Handled(); } OnFetchMaterialHierarchyHook.ExecuteIfBound(Session); if (Session->HasMaterialHierarchy() && CostTreeMapWidget.IsValid()) { CostTreeMapWidget->RebuildFromFilters(); } return FReply::Handled(); }) ] ] // Content area + SVerticalBox::Slot() .FillHeight(1.f) [ SAssignNew(ViewSwitcher, SWidgetSwitcher) .WidgetIndex(0) // Index 0: Spreadsheet view + SWidgetSwitcher::Slot() [ SAssignNew(InspectWidget, SInspectShaderSessionWidget) ] // Index 1: Raw SHK entry list + SWidgetSwitcher::Slot() [ SAssignNew(RawSHKWidget, SSHKEntryListWidget) ] // Index 2: Cost Treemap view + SWidgetSwitcher::Slot() [ SAssignNew(CostTreeMapWidget, SShaderCostTreeMap) .OnExtendAssetContextMenu(InArgs._OnExtendAssetContextMenu) .OnOpenAssetInContentBrowser(InArgs._OnOpenAssetInContentBrowser) ] ] ]
140 Если (Session.IsValid())
142   Если (InspectWidget.IsValid())
144     Вызывает InspectWidget->SetSession(Session)
146   Если (CostTreeMapWidget.IsValid())
148     Вызывает CostTreeMapWidget->SetSession(Session)
150   Если (RawSHKWidget.IsValid())
152     Вызывает RawSHKWidget->SetSession(Session)
157 Объявляет — TArray<IShaderAuditExtension*> Extensions = IModularFeatures::Get().GetModularFeatureImplementations<IShaderAuditExtension>(IShaderAuditExtension::FeatureName);
158 Перебор — for (IShaderAuditExtension* Extension : Extensions)
160   Вызывает AddExtensionContributions(*Extension)
164 Вызывает IModularFeatures::Get().OnModularFeatureRegistered().AddRaw(this, &SShaderSessionView::OnModularFeatureRegistered)
165 Вызывает IModularFeatures::Get().OnModularFeatureUnregistered().AddRaw(this, &SShaderSessionView::OnModularFeatureUnregistered)
```

<a id="sym-160056"></a>

## SShaderSessionView::Construct::__anon9cfc69e70102

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderSessionView.cpp, строка 44 · function

```
SShaderSessionView::Construct::__anon9cfc69e70102()
```

Лямбда AST · строки 44–47

```
43 Захват лямбды — [this]
45 Если (ViewSwitcher.IsValid())
45   Вызывает ViewSwitcher->SetActiveWidgetIndex(0)
46 Возвращает FReply::Handled()
```

<a id="sym-160057"></a>

## SShaderSessionView::Construct::__anon9cfc69e70202

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderSessionView.cpp, строка 56 · function

```
SShaderSessionView::Construct::__anon9cfc69e70202()
```

Лямбда AST · строки 56–59

```
55 Захват лямбды — [this]
57 Если (ViewSwitcher.IsValid())
57   Вызывает ViewSwitcher->SetActiveWidgetIndex(1)
58 Возвращает FReply::Handled()
```

<a id="sym-160058"></a>

## SShaderSessionView::Construct::__anon9cfc69e70302

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderSessionView.cpp, строка 68 · function

```
SShaderSessionView::Construct::__anon9cfc69e70302()
```

Лямбда AST · строки 68–71

```
67 Захват лямбды — [this]
69 Если (ViewSwitcher.IsValid())
69   Вызывает ViewSwitcher->SetActiveWidgetIndex(2)
70 Возвращает FReply::Handled()
```

<a id="sym-160059"></a>

## SShaderSessionView::Construct::__anon9cfc69e70402

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderSessionView.cpp, строка 81 · function

```
SShaderSessionView::Construct::__anon9cfc69e70402()
```

Лямбда AST · строки 81–83

```
80 Захват лямбды — [this]
82 Возвращает OnFetchMaterialHierarchyHook.IsBound() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-160060"></a>

## SShaderSessionView::Construct::__anon9cfc69e70502

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderSessionView.cpp, строка 85 · function

```
SShaderSessionView::Construct::__anon9cfc69e70502()
```

Лямбда AST · строки 85–89

```
84 Захват лямбды — [this]
86 Возвращает Session.IsValid() && Session->HasMaterialHierarchy() ? LOCTEXT("HierarchyLoaded", "Material Hierarchy Loaded") : LOCTEXT("FetchHierarchy", "Fetch Material Hierarchy")
```

<a id="sym-160061"></a>

## SShaderSessionView::Construct::__anon9cfc69e70602

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderSessionView.cpp, строка 92 · function

```
SShaderSessionView::Construct::__anon9cfc69e70602()
```

Лямбда AST · строки 92–106

```
91 Захват лямбды — [this]
93 Если (!Session.IsValid())
95   Возвращает FReply::Handled()
98 Вызывает OnFetchMaterialHierarchyHook.ExecuteIfBound(Session)
100 Если (Session->HasMaterialHierarchy() && CostTreeMapWidget.IsValid())
102   Вызывает CostTreeMapWidget->RebuildFromFilters()
105 Возвращает FReply::Handled()
```

<a id="sym-160062"></a>

## SShaderSessionView::~SShaderSessionView

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderSessionView.cpp, строка 168 · function

```
SShaderSessionView::~SShaderSessionView()
```

AST · строки 168–172

```
170 Вызывает IModularFeatures::Get().OnModularFeatureRegistered().RemoveAll(this)
171 Вызывает IModularFeatures::Get().OnModularFeatureUnregistered().RemoveAll(this)
```

<a id="sym-160063"></a>

## SShaderSessionView::AddExtensionContributions

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderSessionView.cpp, строка 174 · function

```
void SShaderSessionView::AddExtensionContributions(IShaderAuditExtension & Extension)
```

AST · строки 174–218

```
176 Если (!ToolbarBox.IsValid() || !ViewSwitcher.IsValid())
178   Завершает вызов без значения
181 Объявляет — TArray<FShaderAuditExtensionContribution> Contributions = Extension.GetContributions();
182 Перебор — for (const FShaderAuditExtensionContribution& Contribution : Contributions)
185   Если (!Contribution.ViewTabLabel.IsEmpty() && Contribution.CreateViewWidget)
187     Объявляет — const int32 ViewIndex = NextExtensionViewIndex++;
188     Объявляет — TSharedRef<SWidget> ViewWidget = Contribution.CreateViewWidget(Session);
189     Операция — ViewSwitcher->AddSlot()[ViewWidget]
191     Объявляет — FText Label = Contribution.ViewTabLabel;
192     Операция — ToolbarBox->AddSlot() .AutoWidth() .Padding(2.f) [ SNew(SButton) .Text(Label) .OnClicked_Lambda([this, ViewIndex]() { if (ViewSwitcher.IsValid()) { ViewSwitcher->SetActiveWidgetIndex(ViewIndex); } return FReply::Handled(); }) ]
207   Если (Contribution.CreateToolbarWidget)
209     Объявляет — TSharedRef<SWidget> ToolbarWidget = Contribution.CreateToolbarWidget(Session);
210     Операция — ToolbarBox->AddSlot() .AutoWidth() .Padding(2.f) [ ToolbarWidget ]
```

<a id="sym-160064"></a>

## SShaderSessionView::AddExtensionContributions::__anon9cfc69e70702

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderSessionView.cpp, строка 199 · function

```
SShaderSessionView::AddExtensionContributions::__anon9cfc69e70702()
```

Лямбда AST · строки 199–202

```
198 Захват лямбды — [this, ViewIndex]
200 Если (ViewSwitcher.IsValid())
200   Вызывает ViewSwitcher->SetActiveWidgetIndex(ViewIndex)
201 Возвращает FReply::Handled()
```

<a id="sym-160065"></a>

## SShaderSessionView::OnModularFeatureRegistered

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderSessionView.cpp, строка 220 · function

```
void SShaderSessionView::OnModularFeatureRegistered(const FName & Type,IModularFeature * Feature)
```

AST · строки 220–226

```
222 Если (Type == IShaderAuditExtension::FeatureName)
224   Вызывает AddExtensionContributions(*static_cast<IShaderAuditExtension*>(Feature))
```

<a id="sym-160066"></a>

## SShaderSessionView::OnModularFeatureUnregistered

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderSessionView.cpp, строка 228 · function

```
void SShaderSessionView::OnModularFeatureUnregistered(const FName & Type,IModularFeature * Feature)
```

AST · строки 228–232

```
229 Пустое тело функции.
```

<a id="sym-160067"></a>

## SNumberTableRow::SLATE_BEGIN_ARGS

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderStatSpreadsheet.cpp, строка 14 · function

```
SNumberTableRow::SLATE_BEGIN_ARGS(SNumberTableRow)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-160068"></a>

## SNumberTableRow::SLATE_ARGUMENT

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderStatSpreadsheet.cpp, строка 15 · function

```
SNumberTableRow::SLATE_ARGUMENT(TSharedPtr<FName>,Name)
```

Границы Ctags · строки 15–29

```
21 Записывает в Name значение InArgs._Name
22 Записывает в Model значение InArgs._Model
24 Вызывает SMultiColumnTableRow<TSharedPtr<FName>>::Construct( SMultiColumnTableRow<TSharedPtr<FName>>::FArguments() .Padding(FMargin(2.0f)), InOwnerTableView )
```

<a id="sym-160069"></a>

## SNumberTableRow::GenerateWidgetForColumn

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderStatSpreadsheet.cpp, строка 31 · function

```
TSharedRef<SWidget> SNumberTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

Возвращает результат Model->GetCellWidget с аргументами *Name, ColumnName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает Model->GetCellWidget(*Name, ColumnName)
```

<a id="sym-160070"></a>

## SShaderStatSpreadsheet::Construct

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderStatSpreadsheet.cpp, строка 41 · function

```
void SShaderStatSpreadsheet::Construct(const FArguments & InArgs)
```

AST · строки 41–65

```
43 Записывает в Model значение InArgs._Model
45 Перебор — for (const FName& RowName : Model->GetRows())
47   Вызывает Items.Add(MakeShared<FName>(RowName))
50 Объявляет — TSharedRef<SHeaderRow> Header = SNew(SHeaderRow);
52 Перебор — for (const FName& ColumnName : Model->GetColumns())
54   Вызывает Header->AddColumn(SHeaderRow::Column(ColumnName).DefaultLabel(FText::FromName(ColumnName)))
57 Операция — ChildSlot [ SNew(SListView<TSharedPtr<FName>>) .ListItemsSource(&Items) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SShaderStatSpreadsheet::OnGenerateRow) .HeaderRow(Header) ]
```

<a id="sym-160071"></a>

## SShaderStatSpreadsheet::OnGenerateRow

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderStatSpreadsheet.cpp, строка 67 · function

```
TSharedRef<ITableRow> SShaderStatSpreadsheet::OnGenerateRow(TSharedPtr<FName> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 67–70

```
69 Возвращает SNew(SNumberTableRow, OwnerTable).Name(InItem).Model(Model)
```

<a id="sym-160072"></a>

## SShaderStatSpreadsheet::SLATE_BEGIN_ARGS

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderStatSpreadsheet.h, строка 15 · function

```
SShaderStatSpreadsheet::SLATE_BEGIN_ARGS(SShaderStatSpreadsheet)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-160073"></a>

## SShaderStatSpreadsheet::SLATE_ARGUMENT

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderStatSpreadsheet.h, строка 16 · prototype

```
SShaderStatSpreadsheet::SLATE_ARGUMENT(TSharedPtr<IShaderTableModel>,Model)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-160074"></a>

## SShaderStatSpreadsheet::OnGenerateRow

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Private/Widgets/SShaderStatSpreadsheet.h, строка 26 · prototype

```
TSharedRef<ITableRow> SShaderStatSpreadsheet::OnGenerateRow(TSharedPtr<FName> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0161.md#sym-160071)

<a id="sym-160075"></a>

## IShaderAuditExtension::~IShaderAuditExtension

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/IShaderAuditExtension.h, строка 47 · prototype

```
IShaderAuditExtension::~IShaderAuditExtension()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-160076"></a>

## IShaderAuditExtension::GetExtensionId

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/IShaderAuditExtension.h, строка 50 · prototype

```
FName IShaderAuditExtension::GetExtensionId() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160077"></a>

## IShaderAuditExtension::GetDisplayName

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/IShaderAuditExtension.h, строка 53 · prototype

```
FText IShaderAuditExtension::GetDisplayName() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160078"></a>

## IShaderAuditExtension::GetContributions

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/IShaderAuditExtension.h, строка 56 · prototype

```
TArray<FShaderAuditExtensionContribution> IShaderAuditExtension::GetContributions() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160079"></a>

## IShaderAuditExtension::OnSessionLoaded

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/IShaderAuditExtension.h, строка 59 · function

```
void IShaderAuditExtension::OnSessionLoaded(TSharedPtr<FShaderAuditSession> Session)
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-160080"></a>

## IShaderAuditExtension::OnSessionClosed

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/IShaderAuditExtension.h, строка 62 · function

```
void IShaderAuditExtension::OnSessionClosed(int32 SessionId)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-160081"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditCore.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogShaderAudit,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-160082"></a>

## FScopedProgressTask::FScopedProgressTask

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditProgress.h, строка 22 · function

```
FScopedProgressTask::FScopedProgressTask(float InTotalWork,const FText & InDescription,bool bInSilent=false)
```

AST · строки 22–85

```
23 Инициализирует — : TotalWork(FMath::Max(InTotalWork, 1.f)) , CompletedWork(0.f) , Description(InDescription) , bCancelRequested(false) , bSilent(bInSilent)
29 Если (bSilent)
31   Завершает вызов без значения
34 Если (GIsEditor)
36   Записывает в SlowTask значение MakeUnique<FScopedSlowTask>(TotalWork, InDescription)
37   Вызывает SlowTask->MakeDialog(true)
39 Иначе
39   Если (FSlateApplication::IsInitialized())
41     Записывает в ProgressWindow значение SNew(SWindow) .Title(InDescription) .ClientSize(FVector2D(400, 110)) .IsTopmostWindow(true) .SupportsMinimize(false) .SupportsMaximize(false) .SizingRule(ESizingRule::FixedSize) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(12.f, 12.f, 12.f, 4.f) [ SAssignNew(StatusText, STextBlock) .Text(InDescription) ] + SVerticalBox::Slot() .AutoHeight() .Padding(12.f, 4.f, 12.f, 4.f) [ SAssignNew(ProgressBar, SProgressBar) .Percent(0.f) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(12.f, 4.f, 12.f, 8.f) [ static_cast<TSharedRef<SWidget>>( SNew(SButton) .Text(NSLOCTEXT("ShaderAuditProgress", "Cancel", "Cancel")) .OnClicked_Lambda([this]() { bCancelRequested = true; return FReply::Handled(); })) ] ]
83     Вызывает FSlateApplication::Get().AddWindow(ProgressWindow.ToSharedRef())
```

<a id="sym-160083"></a>

## FScopedProgressTask::FScopedProgressTask::__anon68dff9e40102

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditProgress.h, строка 76 · function

```
FScopedProgressTask::FScopedProgressTask::__anon68dff9e40102()
```

Лямбда AST · строки 76–79

```
75 Захват лямбды — [this]
77 Записывает в bCancelRequested значение true
78 Возвращает FReply::Handled()
```

<a id="sym-160084"></a>

## FScopedProgressTask::~FScopedProgressTask

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditProgress.h, строка 87 · function

```
FScopedProgressTask::~FScopedProgressTask()
```

AST · строки 87–94

```
89 Если (ProgressWindow.IsValid())
91   Вызывает ProgressWindow->RequestDestroyWindow()
92   Вызывает ProgressWindow.Reset()
```

<a id="sym-160085"></a>

## FScopedProgressTask::EnterProgressFrame

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditProgress.h, строка 96 · function

```
void FScopedProgressTask::EnterProgressFrame(float Work=1.f,const FText & Text=FText ())
```

AST · строки 96–114

```
98 Обновляет CompletedWork операцией += с Work
100 Если (SlowTask)
102   Вызывает SlowTask->EnterProgressFrame(Work, Text)
104 Иначе
104   Если (ProgressWindow.IsValid())
106     Объявляет — float Fraction = FMath::Clamp(CompletedWork / TotalWork, 0.f, 1.f);
107     Вызывает ProgressBar->SetPercent(Fraction)
108     Если (!Text.IsEmpty())
110       Вызывает StatusText->SetText(Text)
112     Вызывает FSlateApplication::Get().Tick()
```

<a id="sym-160086"></a>

## FScopedProgressTask::ShouldCancel

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditProgress.h, строка 116 · function

```
bool FScopedProgressTask::ShouldCancel() const
```

AST · строки 116–123

```
118 Если (SlowTask)
120   Возвращает SlowTask->ShouldCancel()
122 Возвращает bCancelRequested
```

<a id="sym-160087"></a>

## FShaderFilterNode::Parse

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditSession.h, строка 68 · prototype

```
bool FShaderFilterNode::Parse(const FString & Expression,FShaderFilterNode & OutRoot,FString & OutError)
```

[Разбор связанной реализации](symbols-0160.md#sym-159686)

Комментарий исходника

```
Parse a filter expression string. Returns false on syntax error.
```

<a id="sym-160088"></a>

## FShaderFilterNode::Evaluate

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditSession.h, строка 71 · prototype

```
bool FShaderFilterNode::Evaluate(int32 Idx,const struct FShaderAuditSession & Session) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159687)

Комментарий исходника

```
Evaluate this node against a single shader entry.
```

<a id="sym-160089"></a>

## TokenizeFilterExpression

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditSession.h, строка 77 · prototype

```
TArray<FStringView> TokenizeFilterExpression(const FString & Input)
```

[Разбор связанной реализации](symbols-0160.md#sym-159675)

Комментарий исходника

```
Tokenize a filter expression into individual tokens (views into the input string).
```

<a id="sym-160090"></a>

## ParseFilterFieldName

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditSession.h, строка 80 · prototype

```
bool ParseFilterFieldName(FStringView Name,EShaderFilterField & OutField)
```

[Разбор связанной реализации](symbols-0160.md#sym-159672)

Комментарий исходника

```
Map a field name string (e.g. "asset.class") to its enum value.
```

<a id="sym-160091"></a>

## ParseFilterOp

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditSession.h, строка 83 · prototype

```
bool ParseFilterOp(FStringView OpStr,EShaderFilterOp & OutOp)
```

[Разбор связанной реализации](symbols-0160.md#sym-159673)

Комментарий исходника

```
Map an operator string (e.g. "==") to its enum value.
```

<a id="sym-160092"></a>

## BuildVisibleShaders

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditSession.h, строка 89 · prototype

```
void BuildVisibleShaders(const FShaderAuditSession & Session,const TArray<FShaderFilterNode> & Filters,int32 MaxRefCount,TBitArray<> & OutVisible)
```

[Разбор связанной реализации](symbols-0160.md#sym-159695)

Комментарий исходника

```
Build a TBitArray from a list of filter nodes (AND'd together) plus a refcount cap.
Entries passing all filters have their bit set to true.
```

<a id="sym-160093"></a>

## GetShaderFilterSuggestions

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditSession.h, строка 100 · prototype

```
void GetShaderFilterSuggestions(const FString & Text,const FShaderAuditSession * Session,TArray<FString> & OutSuggestions)
```

[Разбор связанной реализации](symbols-0160.md#sym-159692)

Комментарий исходника

```
Populate filter autocompletion suggestions for a filter expression text box.
Suggests field names, operators, values from session data, and logic operators.
Session may be null (only field/operator suggestions will be offered).
```

<a id="sym-160094"></a>

## FShaderAuditSession::GetSessions

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditSession.h, строка 122 · prototype

```
TArray<TSharedPtr<FShaderAuditSession>> & FShaderAuditSession::GetSessions()
```

[Разбор связанной реализации](symbols-0160.md#sym-159698)

Комментарий исходника

```
The global session list. Both editor subsystem and standalone viewer use this.
```

<a id="sym-160095"></a>

## FShaderAuditSession::FindSession

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditSession.h, строка 125 · prototype

```
TSharedPtr<FShaderAuditSession> FShaderAuditSession::FindSession(int32 Id)
```

[Разбор связанной реализации](symbols-0160.md#sym-159699)

Комментарий исходника

```
Find a session by its unique ID. Returns null if not found.
```

<a id="sym-160096"></a>

## FShaderAuditSession::CloseSession

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditSession.h, строка 128 · prototype

```
bool FShaderAuditSession::CloseSession(int32 Id)
```

[Разбор связанной реализации](symbols-0160.md#sym-159700)

Комментарий исходника

```
Remove a session by ID. Returns true if found and removed.
```

<a id="sym-160097"></a>

## FShaderAuditSession::AllocateSessionId

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditSession.h, строка 131 · prototype

```
int32 FShaderAuditSession::AllocateSessionId()
```

[Разбор связанной реализации](symbols-0160.md#sym-159697)

<a id="sym-160098"></a>

## FShaderAuditSession::HasBytecodeDatabase

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditSession.h, строка 149 · prototype

```
bool FShaderAuditSession::HasBytecodeDatabase() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159703)

Комментарий исходника

```
Returns true if a bytecode database is loaded for this session.
```

<a id="sym-160099"></a>

## FShaderAuditSession::GetBytecodeArchiveCount

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditSession.h, строка 152 · prototype

```
int32 FShaderAuditSession::GetBytecodeArchiveCount() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159704)

Комментарий исходника

```
Number of .ushaderbytecode archive files loaded.
```

<a id="sym-160100"></a>

## FShaderAuditSession::GetBytecodeArchiveDirectory

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditSession.h, строка 155 · prototype

```
FString FShaderAuditSession::GetBytecodeArchiveDirectory() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159705)

Комментарий исходника

```
Directory containing the first loaded bytecode archive, or empty.
```

<a id="sym-160101"></a>

## FShaderAuditSession::GetShaderBytecodeInfo

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditSession.h, строка 161 · prototype

```
bool FShaderAuditSession::GetShaderBytecodeInfo(const FShaderHash & Hash,uint8 & OutFrequency,uint32 & OutCompressedSize,uint32 & OutUncompressedSize) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159706)

Комментарий исходника

```
Look up per-shader bytecode metadata by OutputHash.
Returns false if no bytecode database is loaded or the hash is unknown.
```

<a id="sym-160102"></a>

## FShaderAuditSession::ReadAllCompressedShaderBlobs

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditSession.h, строка 168 · prototype

```
int32 FShaderAuditSession::ReadAllCompressedShaderBlobs(TMap<FShaderHash,TArray<uint8>> & OutBlobs,std::atomic<int32> * OutArchivesDone=nullptr) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159707)

Комментарий исходника

```
Read all compressed shader blobs from disk in archive-sequential order.
Returns the number of blobs read. OutBlobs maps OutputHash -> compressed bytes.
Optional OutArchivesDone atomic is incremented as each archive file completes (for progress).
```

<a id="sym-160103"></a>

## FShaderAuditSession::FExtensionData::~FExtensionData

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditSession.h, строка 175 · prototype

```
FShaderAuditSession::FExtensionData::~FExtensionData()
```

Явное объявление · строки 175–175

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-160104"></a>

## FShaderAuditSession::GetExtensionData

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditSession.h, строка 183 · function

```
T * FShaderAuditSession::GetExtensionData(FName Key) const
```

AST · строки 183–187

```
185 Объявляет — const TSharedPtr<FExtensionData>* Found = ExtensionData.Find(Key);
186 Возвращает Found ? static_cast<T*>(Found->Get()) : nullptr
```

<a id="sym-160105"></a>

## FShaderAuditSession::SetExtensionData

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditSession.h, строка 191 · function

```
void FShaderAuditSession::SetExtensionData(FName Key,TSharedPtr<T> Data)
```

AST · строки 191–194

```
193 Вызывает ExtensionData.Add(Key, StaticCastSharedPtr<FExtensionData>(Data))
```

<a id="sym-160106"></a>

## FShaderAuditSession::InitFromFullName

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditSession.h, строка 204 · prototype

```
void FShaderAuditSession::InitFromFullName(const FString & FullName,FString & OutPath,FString & OutClassName)
```

[Разбор связанной реализации](symbols-0160.md#sym-159701)

<a id="sym-160107"></a>

## FShaderAuditSession::GetShaderEntry

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditSession.h, строка 244 · function

```
const FStableShaderKeyAndValue & FShaderAuditSession::GetShaderEntry(int32 UniqueShaderID) const
```

Границы Ctags · строки 244–249

```
246 Вызывает check(UniqueShaders.IsValidIndex(UniqueShaderID))
247 Вызывает check(StableShaderKeyAndValueArray.IsValidIndex(UniqueShaders[UniqueShaderID].FirstEntryIdx))
248 Возвращает StableShaderKeyAndValueArray[UniqueShaders[UniqueShaderID].FirstEntryIdx]
```

<a id="sym-160108"></a>

## FShaderAuditSession::GetHashRefCount

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditSession.h, строка 252 · function

```
int32 FShaderAuditSession::GetHashRefCount(const FShaderHash & Hash) const
```

AST · строки 252–258

```
254 Объявляет — const int32* Id = ShaderHashToIndex.Find(Hash);
255 Если (!Id)
255   Возвращает 0
256 Вызывает check(UniqueShaders.IsValidIndex(*Id))
257 Возвращает UniqueShaders[*Id].MaterialIndices.Num()
```

<a id="sym-160109"></a>

## FShaderAuditSession::BuildIndex

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditSession.h, строка 261 · prototype

```
void FShaderAuditSession::BuildIndex()
```

[Разбор связанной реализации](symbols-0160.md#sym-159702)

Комментарий исходника

```
Build the indexes from StableShaderKeyAndValueArray. Called once after loading.
```

<a id="sym-160110"></a>

## FShaderAuditSession::HasMaterialHierarchy

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditSession.h, строка 264 · function

```
bool FShaderAuditSession::HasMaterialHierarchy() const
```

Результат определяет оператор > для левого операнда NumMaterialParents и правого операнда 0.

AST · строки 264–264

```
264 Возвращает NumMaterialParents > 0
```

<a id="sym-160111"></a>

## FShaderAuditSession::SetupMaterialParents

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditSession.h, строка 266 · prototype

```
void FShaderAuditSession::SetupMaterialParents(const TMap<FString,FString> & ParentMap)
```

[Разбор связанной реализации](symbols-0160.md#sym-159667)

<a id="sym-160112"></a>

## FShaderAuditSession::DetectSubObject

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditSession.h, строка 277 · prototype

```
bool FShaderAuditSession::DetectSubObject(const FString & Path,FString & OutOuterPackage,FString & OutOuterLeafName,FString & OutSubObjectLeaf)
```

[Разбор связанной реализации](symbols-0160.md#sym-159666)

Комментарий исходника

```
Detect sub-object materials produced by FCompactFullName::AppendString flattening.
Returns true if Path has consecutive duplicate path components (e.g. MI_Name/MI_Name/),
which indicates the Package/Object boundary with sub-objects after it.

@param OutOuterPackage   The outer asset's package path (e.g. "/Game/Wraps/MI_Wrap_Denim")
@param OutOuterLeafName  The outer asset's leaf name (e.g. "MI_Wrap_Denim")
@param OutSubObjectLeaf  The sub-object leaf name after the last '.' (e.g. "CharacterOpaque")
```

<a id="sym-160113"></a>

## FShaderAuditSession::BuildHierarchyPath

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditSession.h, строка 280 · prototype

```
FString FShaderAuditSession::BuildHierarchyPath(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159668)

Комментарий исходника

```
Build a hierarchy path string for a material by walking its parent chain.
```

<a id="sym-160114"></a>

## FShaderAuditSession::LoadFromInventory

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditSession.h, строка 288 · prototype

```
TArray<TSharedPtr<FShaderAuditSession>> FShaderAuditSession::LoadFromInventory(const struct FSessionFileInventory & Inventory)
```

[Разбор связанной реализации](symbols-0160.md#sym-159730)

Комментарий исходника

```
Load from a pre-gathered inventory -- the primary loading entry point.
Handles everything: caching (if network paths), parallel SHK loading,
shader archive import (from Inventory.BytecodeFiles), index building.
No directory scanning is performed -- all file paths come from the inventory.
```

<a id="sym-160115"></a>

## IsNetworkPath

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditSession.h, строка 296 · prototype

```
bool IsNetworkPath(const FString & Path)
```

[Разбор связанной реализации](symbols-0160.md#sym-159710)

Комментарий исходника

```
Returns true if the given path resides on a network/remote drive.
```

<a id="sym-160116"></a>

## FSessionFileInventory::GetMostRecentTime

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditSession.h, строка 335 · function

```
FDateTime FSessionFileInventory::GetMostRecentTime() const
```

AST · строки 335–343

```
337 Объявляет — FDateTime Best;
338 Перебор — for (const auto& Pair : FileStats)
340   Если (Pair.Value.ModificationTime > Best)
340     Записывает в Best значение Pair.Value.ModificationTime
342 Возвращает Best
```

<a id="sym-160117"></a>

## FSessionFileInventory::Gather

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditSession.h, строка 360 · prototype

```
FSessionFileInventory FSessionFileInventory::Gather(const TArrayView<const FString> & FilesToLoad,bool bShowProgress=true,const TMap<FString,FFileStatData> * PrecomputedStats=nullptr)
```

[Разбор связанной реализации](symbols-0160.md#sym-159714)

Комментарий исходника

```
Discover all session-related files from a list of SHK paths.
The first path is used to derive the session name and directory.
All paths are used as the SHK file list (stat'd for sizes unless pre-computed).
Bytecode files are discovered relative to the derived build metadata
directory (BuildRoot + CacheSubDir for manifest paths, or by walking
up the directory hierarchy for non-manifest paths).

For manifest paths (NAS naming convention), resolves to real build
paths when the build directory exists, or uses them directly otherwise.

@param FilesToLoad       SHK file paths (full sibling list).
@param bShowProgress     If true, show a progress dialog.
@param PrecomputedStats Optional map of path->stat data. Skips stat for paths found here.
```

<a id="sym-160118"></a>

## FSessionFileInventory::FindSHKSiblings

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditSession.h, строка 374 · prototype

```
TArray<FString> FSessionFileInventory::FindSHKSiblings(const FString & SHKPath,bool bShowProgress=false)
```

[Разбор связанной реализации](symbols-0160.md#sym-159713)

Комментарий исходника

```
Find all SHK siblings of a given SHK file.
Enumerates the directory for files matching the same session name suffix.
E.g. for ShaderStableInfo-Game-PCD3D_SM6.shk, finds all *-PCD3D_SM6.shk siblings.
Returns the full list including the input file itself.
If the session name cannot be parsed, returns just the input path.

@param bShowProgress  If true, show a progress dialog during directory enumeration (useful for NAS paths).
```

<a id="sym-160119"></a>

## CacheSessionFiles

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditSession.h, строка 394 · prototype

```
FSessionFileInventory CacheSessionFiles(const FSessionFileInventory & Inventory,const FString & DestDir,const FSessionCacheOptions & Options)
```

[Разбор связанной реализации](symbols-0160.md#sym-159715)

Комментарий исходника

```
Copy selected session files from the inventory to a local directory.
Shows progress via FScopedProgressTask. Files already present with matching
size are skipped.

@param Inventory       Gathered file inventory
@param DestDir         Local directory to copy into (preserves subfolder structure)
@param Options         Which categories to copy
@return Paths to the local copies (same structure as inventory, but local)
```

<a id="sym-160120"></a>

## ShowCacheSessionDialog

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditSession.h, строка 407 · prototype

```
bool ShowCacheSessionDialog(const FSessionFileInventory & Inventory,FSessionCacheOptions & OutOptions,FString & OutCacheDir)
```

[Разбор связанной реализации](symbols-0160.md#sym-159721)

Комментарий исходника

```
Show a modal dialog letting the user choose which file categories to cache
and where to cache them. Returns true if the user clicked Cache, false on Cancel.

@param Inventory       Gathered file inventory (displayed to the user)
@param OutOptions      Populated with the user's category selections
@param OutCacheDir     Populated with the chosen cache directory
```

<a id="sym-160121"></a>

## ClearCachedSessionDir

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditSession.h, строка 418 · prototype

```
bool ClearCachedSessionDir(const FString & DirToDelete)
```

[Разбор связанной реализации](symbols-0160.md#sym-159726)

Комментарий исходника

```
Delete cached shader files (.shk, .ushaderbytecode) under the given directory.
Removes only known file types, then prunes empty directories bottom-up.
Can be used to clear a specific CL dir or the entire cache root.
@return true if any files were deleted.
```

<a id="sym-160122"></a>

## FShaderFolderNode::operator ==

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditTypes.h, строка 34 · function

```
bool FShaderFolderNode::operator ==(const FShaderFolderNode & Other) const
```

Результат определяет оператор == для левого операнда FullPath и правого операнда Other.FullPath.

AST · строки 34–34

```
34 Возвращает FullPath == Other.FullPath
```

<a id="sym-160123"></a>

## BuildMaterialDetailRows

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditTypes.h, строка 58 · prototype

```
TArray<TSharedPtr<FShaderDetailRow>> BuildMaterialDetailRows(const FShaderAuditSession & Session,int32 MaterialIndex,const TBitArray<> * VisibleShaders)
```

[Разбор связанной реализации](symbols-0161.md#sym-160006)

Комментарий исходника

```
Build detail rows for a material's shaders. Shared between Slate detail panel and MCP.
 Filters by VisibleShaders bitarray, sorts by size descending then refcount ascending.
```

<a id="sym-160124"></a>

## UE::ShaderAudit::Utils::FormatBytes

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditTypes.h, строка 66 · function

```
FString UE::ShaderAudit::Utils::FormatBytes(uint64 Bytes)
```

AST · строки 66–81

```
68 Если (Bytes < 1024)
70   Возвращает FString::Printf(TEXT("%llu B"), Bytes)
72 Если (Bytes < 1024 * 1024)
74   Возвращает FString::Printf(TEXT("%.1f KB"), Bytes / 1024.0)
76 Если (Bytes < 1024ull * 1024 * 1024)
78   Возвращает FString::Printf(TEXT("%.1f MB"), Bytes / (1024.0 * 1024.0))
80 Возвращает FString::Printf(TEXT("%.2f GB"), Bytes / (1024.0 * 1024.0 * 1024.0))
```

<a id="sym-160125"></a>

## UE::ShaderAudit::Utils::FormatCost

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditTypes.h, строка 88 · function

```
FString UE::ShaderAudit::Utils::FormatCost(float Cost,bool bSizeWeighted)
```

AST · строки 88–95

```
90 Если (bSizeWeighted)
92   Возвращает FormatBytes(static_cast<uint64>(Cost))
94 Возвращает FString::Printf(TEXT("%.0f"), Cost)
```

<a id="sym-160126"></a>

## UE::ShaderAudit::BuildFolderTree

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditViews.h, строка 24 · prototype

```
TSharedRef<FShaderFolderNode> UE::ShaderAudit::BuildFolderTree(const FShaderAuditSession & Session,const TBitArray<> * VisibleShaders,TMap<FString,TSharedPtr<FShaderFolderNode>> & OutNodeMap)
```

[Разбор связанной реализации](symbols-0160.md#sym-159738)

Комментарий исходника

```
Build a FShaderFolderNode hierarchy from the session, optionally filtered by a bit array.
Assets with no visible shaders are excluded. Cost/ShaderCount reflect only visible shaders.
@param Session			The session to build from
@param VisibleShaders	Optional: one bit per entry, null = all visible
@param OutNodeMap		Output: maps FullPath -> node for fast lookup
@return Root folder node
```

<a id="sym-160127"></a>

## UE::ShaderAudit::BuildMaterialHierarchyTree

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditViews.h, строка 39 · prototype

```
TSharedRef<FShaderFolderNode> UE::ShaderAudit::BuildMaterialHierarchyTree(const FShaderAuditSession & Session,const TBitArray<> * VisibleShaders,TMap<FString,TSharedPtr<FShaderFolderNode>> & OutNodeMap)
```

[Разбор связанной реализации](symbols-0160.md#sym-159739)

Комментарий исходника

```
Build a FShaderFolderNode hierarchy based on the material parent chain.
Base Materials are roots, MIC children nest underneath. Assets without
a parent chain (NiagaraScript, etc.) go under an "Other" root, grouped
by folder path. Requires MaterialPackages to be populated.
@param Session			The session to build from
@param VisibleShaders	Optional: one bit per entry, null = all visible
@param OutNodeMap		Output: maps FullPath -> node for fast lookup
@return Root node (virtual root containing hierarchy roots + Other)
```

<a id="sym-160128"></a>

## UE::ShaderAudit::BuildTreeMapView

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderAuditViews.h, строка 48 · prototype

```
TSharedRef<FTreeMapNodeData> UE::ShaderAudit::BuildTreeMapView(const TSharedRef<FShaderFolderNode> & Root,int32 MaxDepth,bool bSizeWeighted=false)
```

[Разбор связанной реализации](symbols-0160.md#sym-159741)

Комментарий исходника

```
Build a throwaway FTreeMapNodeData tree from a FShaderFolderNode subtree.
Reads Cost directly from FShaderFolderNode.
```

<a id="sym-160129"></a>

## FShaderBytecodeDatabase::ImportDirectory

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderBytecodeDatabase.h, строка 55 · prototype

```
int32 FShaderBytecodeDatabase::ImportDirectory(const FString & DirectoryPath)
```

[Разбор связанной реализации](symbols-0160.md#sym-159744)

Комментарий исходника

```
Load headers from all .ushaderbytecode files in a directory. Returns number of files loaded.
```

<a id="sym-160130"></a>

## FShaderBytecodeDatabase::ImportShaderArchive

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderBytecodeDatabase.h, строка 58 · prototype

```
int32 FShaderBytecodeDatabase::ImportShaderArchive(const FString & FilePath)
```

[Разбор связанной реализации](symbols-0160.md#sym-159745)

Комментарий исходника

```
Load a single .ushaderbytecode file's header. Returns number of new shaders added.
```

<a id="sym-160131"></a>

## FShaderBytecodeDatabase::Find

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderBytecodeDatabase.h, строка 61 · prototype

```
const FShaderBytecodeInfo * FShaderBytecodeDatabase::Find(const FShaderHash & Hash) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159746)

Комментарий исходника

```
Look up a shader by OutputHash. Returns nullptr if not found.
```

<a id="sym-160132"></a>

## FShaderBytecodeDatabase::Num

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderBytecodeDatabase.h, строка 64 · function

```
int32 FShaderBytecodeDatabase::Num() const
```

Возвращает результат Entries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает Entries.Num()
```

<a id="sym-160133"></a>

## FShaderBytecodeDatabase::NumArchives

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderBytecodeDatabase.h, строка 67 · function

```
int32 FShaderBytecodeDatabase::NumArchives() const
```

Возвращает результат Archives.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает Archives.Num()
```

<a id="sym-160134"></a>

## FShaderBytecodeDatabase::Reset

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderBytecodeDatabase.h, строка 70 · prototype

```
void FShaderBytecodeDatabase::Reset()
```

[Разбор связанной реализации](symbols-0160.md#sym-159747)

Комментарий исходника

```
Clear all data.
```

<a id="sym-160135"></a>

## FShaderBytecodeDatabase::ReadAllCompressedBlobs

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderBytecodeDatabase.h, строка 77 · prototype

```
int32 FShaderBytecodeDatabase::ReadAllCompressedBlobs(TMap<FShaderHash,TArray<uint8>> & OutBlobs,std::atomic<int32> * OutArchivesDone=nullptr) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159748)

Комментарий исходника

```
Read all compressed shader blobs from disk in archive-sequential order.
Opens each archive file exactly once, reads entries sorted by offset for optimal I/O.
The returned blobs are still compressed.
```

<a id="sym-160136"></a>

## FShaderBytecodeDatabase::GetArchives

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/ShaderBytecodeDatabase.h, строка 80 · function

```
const TArray<FShaderArchiveSource> & FShaderBytecodeDatabase::GetArchives() const
```

Границы Ctags · строки 80–80

```
80 Возвращает Archives
```

<a id="sym-160137"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SMaterialDiffTable.h, строка 18 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnNavigateToShaderAsset,const FString &,bool)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNavigateToShaderAsset,const FString &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-160138"></a>

## SMaterialDiffTable::SLATE_BEGIN_ARGS

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SMaterialDiffTable.h, строка 23 · function

```
SMaterialDiffTable::SLATE_BEGIN_ARGS(SMaterialDiffTable)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-160139"></a>

## SMaterialDiffTable::SLATE_ARGUMENT

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SMaterialDiffTable.h, строка 24 · prototype

```
SMaterialDiffTable::SLATE_ARGUMENT(TSharedPtr<FShaderAuditSession>,SessionA)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-160140"></a>

## SMaterialDiffTable::DiffSessions

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SMaterialDiffTable.h, строка 32 · prototype

```
void SMaterialDiffTable::DiffSessions(TSharedPtr<FShaderAuditSession> InSessionA,TSharedPtr<FShaderAuditSession> InSessionB)
```

[Разбор связанной реализации](symbols-0160.md#sym-159828)

<a id="sym-160141"></a>

## SMaterialDiffTable::OnSortColumnHeader

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SMaterialDiffTable.h, строка 55 · prototype

```
void SMaterialDiffTable::OnSortColumnHeader(EColumnSortPriority::Type Priority,const FName & Column,EColumnSortMode::Type NewSortMode)
```

[Разбор связанной реализации](symbols-0160.md#sym-159833)

<a id="sym-160142"></a>

## SMaterialDiffTable::GetSortModeForColumn

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SMaterialDiffTable.h, строка 56 · prototype

```
EColumnSortMode::Type SMaterialDiffTable::GetSortModeForColumn(FName Column) const
```

[Разбор связанной реализации](symbols-0160.md#sym-159834)

<a id="sym-160143"></a>

## SMaterialDiffTable::OnGenerateRow

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SMaterialDiffTable.h, строка 63 · prototype

```
TSharedRef<ITableRow> SMaterialDiffTable::OnGenerateRow(FMaterialDiffNodePtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0160.md#sym-159829)

<a id="sym-160144"></a>

## SMaterialDiffTable::OnFilterTextChanged

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SMaterialDiffTable.h, строка 64 · prototype

```
void SMaterialDiffTable::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0160.md#sym-159830)

<a id="sym-160145"></a>

## SMaterialDiffTable::RefreshFilteredItems

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SMaterialDiffTable.h, строка 65 · prototype

```
void SMaterialDiffTable::RefreshFilteredItems()
```

[Разбор связанной реализации](symbols-0160.md#sym-159831)

<a id="sym-160146"></a>

## SMaterialDiffTable::ExportFilteredItemsToCSV

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SMaterialDiffTable.h, строка 66 · prototype

```
void SMaterialDiffTable::ExportFilteredItemsToCSV()
```

[Разбор связанной реализации](symbols-0160.md#sym-159836)

<a id="sym-160147"></a>

## SMaterialDiffTable::ApplyRegressionPreset

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SMaterialDiffTable.h, строка 67 · prototype

```
void SMaterialDiffTable::ApplyRegressionPreset()
```

[Разбор связанной реализации](symbols-0160.md#sym-159835)

<a id="sym-160148"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderAuditWidget.h, строка 16 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnSessionsChanged)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSessionsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-160149"></a>

## SShaderAuditWidget::SLATE_BEGIN_ARGS

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderAuditWidget.h, строка 27 · function

```
SShaderAuditWidget::SLATE_BEGIN_ARGS(SShaderAuditWidget)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-160150"></a>

## SShaderAuditWidget::SLATE_ARGUMENT

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderAuditWidget.h, строка 29 · prototype

```
SShaderAuditWidget::SLATE_ARGUMENT(TSharedPtr<FOnSessionsChanged>,OnSessionsChangedEvent)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Optional: subscribe to this delegate to auto-refresh when sessions change.
```

<a id="sym-160151"></a>

## SShaderAuditWidget::SpawnSessionTab

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderAuditWidget.h, строка 46 · prototype

```
void SShaderAuditWidget::SpawnSessionTab(TSharedPtr<FShaderAuditSession> Session)
```

[Разбор связанной реализации](symbols-0160.md#sym-159969)

Комментарий исходника

```
Spawn a session inspect tab (deduplicates by full SHK path).
```

<a id="sym-160152"></a>

## SShaderAuditWidget::SpawnDiffTab

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderAuditWidget.h, строка 49 · prototype

```
void SShaderAuditWidget::SpawnDiffTab(TSharedPtr<FShaderAuditSession> SessionA,TSharedPtr<FShaderAuditSession> SessionB)
```

[Разбор связанной реализации](symbols-0160.md#sym-159971)

Комментарий исходника

```
Spawn a diff tab comparing two sessions.
```

<a id="sym-160153"></a>

## SShaderAuditWidget::ShowDiffPicker

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderAuditWidget.h, строка 52 · prototype

```
void SShaderAuditWidget::ShowDiffPicker()
```

[Разбор связанной реализации](symbols-0160.md#sym-159972)

Комментарий исходника

```
Show a popup to pick two sessions and diff them.
```

<a id="sym-160154"></a>

## SShaderAuditWidget::ShowBrowserTab

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderAuditWidget.h, строка 55 · prototype

```
void SShaderAuditWidget::ShowBrowserTab()
```

[Разбор связанной реализации](symbols-0160.md#sym-159967)

Комментарий исходника

```
Show (or focus) the embedded SHK browser tab.
```

<a id="sym-160155"></a>

## SShaderAuditWidget::SpawnBrowserTab

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderAuditWidget.h, строка 74 · prototype

```
void SShaderAuditWidget::SpawnBrowserTab()
```

[Разбор связанной реализации](symbols-0160.md#sym-159965)

<a id="sym-160156"></a>

## SShaderAuditWidget::HandleSessionsChanged

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderAuditWidget.h, строка 77 · prototype

```
void SShaderAuditWidget::HandleSessionsChanged()
```

[Разбор связанной реализации](symbols-0160.md#sym-159968)

<a id="sym-160157"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 20 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnExtendShaderAssetContextMenu,FMenuBuilder &,const FString &)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnExtendShaderAssetContextMenu,FMenuBuilder &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-160158"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 24 · prototype

```
DECLARE_DELEGATE_OneParam(FOnOpenShaderAssetInContentBrowser,const FString &)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnOpenShaderAssetInContentBrowser,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-160159"></a>

## SShaderCostTreeMap::SLATE_BEGIN_ARGS

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 36 · function

```
SShaderCostTreeMap::SLATE_BEGIN_ARGS(SShaderCostTreeMap)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-160160"></a>

## SShaderCostTreeMap::SLATE_EVENT

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 40 · prototype

```
SShaderCostTreeMap::SLATE_EVENT(FOnExtendShaderAssetContextMenu,OnExtendAssetContextMenu)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Optional hook: invoked when building the right-click context menu for a material asset.
 Lets the editor add entries (e.g., "Find Similar Instances") without the widget
 itself depending on editor-only modules.
```

<a id="sym-160161"></a>

## SShaderCostTreeMap::SetSession

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 50 · prototype

```
void SShaderCostTreeMap::SetSession(TSharedPtr<FShaderAuditSession> InSession)
```

[Разбор связанной реализации](symbols-0160.md#sym-159987)

Комментарий исходника

```
Set the session to visualize. Call after loading an SHK file.
```

<a id="sym-160162"></a>

## SShaderCostTreeMap::ClearData

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 53 · prototype

```
void SShaderCostTreeMap::ClearData()
```

[Разбор связанной реализации](symbols-0160.md#sym-159988)

Комментарий исходника

```
Clear all data
```

<a id="sym-160163"></a>

## SShaderCostTreeMap::GetCurrentPath

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 56 · function

```
const FString & SShaderCostTreeMap::GetCurrentPath() const
```

Возвращает результат индексирования NavigationHistory значением HistoryIndex. Проверка допустимости индекса внутри оператора [] зависит от типа NavigationHistory.

Границы Ctags · строки 56–56

```
56 Возвращает NavigationHistory[HistoryIndex]
```

<a id="sym-160164"></a>

## SShaderCostTreeMap::GetVisibleShaders

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 59 · function

```
const TBitArray<> & SShaderCostTreeMap::GetVisibleShaders() const
```

Границы Ctags · строки 59–59

```
59 Возвращает VisibleShaders
```

<a id="sym-160165"></a>

## SShaderCostTreeMap::OnMouseButtonUp

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 62 · prototype

```
FReply SShaderCostTreeMap::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0160.md#sym-159995)

Комментарий исходника

```
SWidget overrides
```

<a id="sym-160166"></a>

## SShaderCostTreeMap::RebuildFromFilters

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 65 · prototype

```
void SShaderCostTreeMap::RebuildFromFilters()
```

[Разбор связанной реализации](symbols-0160.md#sym-159990)

Комментарий исходника

```
Rebuild the folder/hierarchy tree from current filters.
```

<a id="sym-160167"></a>

## SShaderCostTreeMap::IsMaterialHierarchyMode

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 67 · prototype

```
bool SShaderCostTreeMap::IsMaterialHierarchyMode() const
```

[Разбор связанной реализации](symbols-0160.md#sym-159989)

<a id="sym-160168"></a>

## SShaderCostTreeMap::MakeToolbar

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 71 · prototype

```
TSharedRef<SWidget> SShaderCostTreeMap::MakeToolbar()
```

[Разбор связанной реализации](symbols-0161.md#sym-160044)

Комментарий исходника

```
Layout builders (in SShaderCostTreeMap_Construct.cpp)
```

<a id="sym-160169"></a>

## SShaderCostTreeMap::MakeFilterBar

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 72 · prototype

```
TSharedRef<SWidget> SShaderCostTreeMap::MakeFilterBar()
```

[Разбор связанной реализации](symbols-0161.md#sym-160047)

<a id="sym-160170"></a>

## SShaderCostTreeMap::MakeFilterTagBar

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 73 · prototype

```
TSharedRef<SWidget> SShaderCostTreeMap::MakeFilterTagBar()
```

[Разбор связанной реализации](symbols-0161.md#sym-160050)

<a id="sym-160171"></a>

## SShaderCostTreeMap::MakePathBar

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 74 · prototype

```
TSharedRef<SWidget> SShaderCostTreeMap::MakePathBar()
```

[Разбор связанной реализации](symbols-0161.md#sym-160051)

<a id="sym-160172"></a>

## SShaderCostTreeMap::MakeContentArea

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 75 · prototype

```
TSharedRef<SWidget> SShaderCostTreeMap::MakeContentArea()
```

[Разбор связанной реализации](symbols-0161.md#sym-160053)

<a id="sym-160173"></a>

## SShaderCostTreeMap::RebuildFolderTree

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 105 · prototype

```
void SShaderCostTreeMap::RebuildFolderTree()
```

[Разбор связанной реализации](symbols-0160.md#sym-159996)

<a id="sym-160174"></a>

## SShaderCostTreeMap::OnGenerateFolderRow

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 106 · prototype

```
TSharedRef<class ITableRow> SShaderCostTreeMap::OnGenerateFolderRow(TSharedPtr<FShaderFolderNode> Item,const TSharedRef<class STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0160.md#sym-159998)

<a id="sym-160175"></a>

## SShaderCostTreeMap::OnGetFolderChildren

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 107 · prototype

```
void SShaderCostTreeMap::OnGetFolderChildren(TSharedPtr<FShaderFolderNode> Item,TArray<TSharedPtr<FShaderFolderNode>> & OutChildren)
```

[Разбор связанной реализации](symbols-0160.md#sym-159999)

<a id="sym-160176"></a>

## SShaderCostTreeMap::OnFolderSelectionChanged

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 108 · prototype

```
void SShaderCostTreeMap::OnFolderSelectionChanged(TSharedPtr<FShaderFolderNode> Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0161.md#sym-160001)

<a id="sym-160177"></a>

## SShaderCostTreeMap::RebuildTreeMap

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 113 · prototype

```
void SShaderCostTreeMap::RebuildTreeMap()
```

[Разбор связанной реализации](symbols-0160.md#sym-159991)

<a id="sym-160178"></a>

## SShaderCostTreeMap::OnTreeMapNodeDoubleClicked

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 114 · prototype

```
void SShaderCostTreeMap::OnTreeMapNodeDoubleClicked(FTreeMapNodeData & NodeData,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0160.md#sym-159992)

<a id="sym-160179"></a>

## SShaderCostTreeMap::OnTreeMapNodeRightClicked

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 115 · prototype

```
void SShaderCostTreeMap::OnTreeMapNodeRightClicked(FTreeMapNodeData & NodeData,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0160.md#sym-159993)

<a id="sym-160180"></a>

## SShaderCostTreeMap::OnTreeMapWheelNavigate

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 116 · prototype

```
void SShaderCostTreeMap::OnTreeMapWheelNavigate(const FString & TargetPath)
```

[Разбор связанной реализации](symbols-0160.md#sym-159994)

<a id="sym-160181"></a>

## SShaderCostTreeMap::GetDetailTitle

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 121 · function

```
FText SShaderCostTreeMap::GetDetailTitle() const
```

AST · строки 121–121

```
121 Возвращает DetailTitle
```

<a id="sym-160182"></a>

## SShaderCostTreeMap::OnGenerateFolderDetailRow

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 127 · prototype

```
TSharedRef<class ITableRow> SShaderCostTreeMap::OnGenerateFolderDetailRow(TSharedPtr<FShaderDetailRow> Item,const TSharedRef<class STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0161.md#sym-160009)

<a id="sym-160183"></a>

## SShaderCostTreeMap::OnGenerateShaderDetailRow

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 132 · prototype

```
TSharedRef<class ITableRow> SShaderCostTreeMap::OnGenerateShaderDetailRow(TSharedPtr<FShaderDetailRow> Item,const TSharedRef<class STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0161.md#sym-160010)

<a id="sym-160184"></a>

## SShaderCostTreeMap::RefreshDetailPanel

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 134 · prototype

```
void SShaderCostTreeMap::RefreshDetailPanel(const FString & CurrentPath)
```

[Разбор связанной реализации](symbols-0161.md#sym-160002)

<a id="sym-160185"></a>

## SShaderCostTreeMap::ShowFolderDetail

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 135 · prototype

```
void SShaderCostTreeMap::ShowFolderDetail(const FString & FolderPath)
```

[Разбор связанной реализации](symbols-0161.md#sym-160003)

<a id="sym-160186"></a>

## SShaderCostTreeMap::ShowAssetDetail

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 136 · prototype

```
void SShaderCostTreeMap::ShowAssetDetail(int32 MaterialIndex)
```

[Разбор связанной реализации](symbols-0161.md#sym-160008)

<a id="sym-160187"></a>

## SShaderCostTreeMap::OnDetailRowDoubleClicked

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 137 · prototype

```
void SShaderCostTreeMap::OnDetailRowDoubleClicked(TSharedPtr<FShaderDetailRow> Item)
```

[Разбор связанной реализации](symbols-0161.md#sym-160011)

<a id="sym-160188"></a>

## SShaderCostTreeMap::OpenAssetInContentBrowser

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 138 · prototype

```
void SShaderCostTreeMap::OpenAssetInContentBrowser(const FString & AssetPath)
```

[Разбор связанной реализации](symbols-0161.md#sym-160014)

<a id="sym-160189"></a>

## SShaderCostTreeMap::BuildAssetContextMenu

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 147 · prototype

```
TSharedPtr<SWidget> SShaderCostTreeMap::BuildAssetContextMenu(const TSharedPtr<FShaderFolderNode> & Node)
```

[Разбор связанной реализации](symbols-0161.md#sym-160012)

Комментарий исходника

```
Build the right-click context menu for a material asset node. Used by both the
 treemap right-click handler and the folder tree context menu.
 Returns null if the node has neither a valid MaterialIndex nor an EditorPath.
```

<a id="sym-160190"></a>

## SShaderCostTreeMap::NavigateTo

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 150 · prototype

```
void SShaderCostTreeMap::NavigateTo(const FString & Path)
```

[Разбор связанной реализации](symbols-0161.md#sym-160015)

Комментарий исходника

```
--- Navigation ---
```

<a id="sym-160191"></a>

## SShaderCostTreeMap::ExpandFolderTreeTo

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 151 · prototype

```
void SShaderCostTreeMap::ExpandFolderTreeTo(const FString & FolderPath)
```

[Разбор связанной реализации](symbols-0161.md#sym-160016)

<a id="sym-160192"></a>

## SShaderCostTreeMap::RebuildBreadcrumb

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 157 · prototype

```
void SShaderCostTreeMap::RebuildBreadcrumb()
```

[Разбор связанной реализации](symbols-0161.md#sym-160017)

<a id="sym-160193"></a>

## SShaderCostTreeMap::OnBreadcrumbClicked

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 158 · prototype

```
void SShaderCostTreeMap::OnBreadcrumbClicked(const FString & Path)
```

[Разбор связанной реализации](symbols-0161.md#sym-160018)

<a id="sym-160194"></a>

## SShaderCostTreeMap::StartPathEdit

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 159 · prototype

```
void SShaderCostTreeMap::StartPathEdit()
```

[Разбор связанной реализации](symbols-0161.md#sym-160019)

<a id="sym-160195"></a>

## SShaderCostTreeMap::OnPathEditCommitted

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 160 · prototype

```
void SShaderCostTreeMap::OnPathEditCommitted(const FText & NewText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0161.md#sym-160020)

<a id="sym-160196"></a>

## SShaderCostTreeMap::OnFilterCommitted

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 167 · prototype

```
void SShaderCostTreeMap::OnFilterCommitted(const FText & Text,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0161.md#sym-160022)

<a id="sym-160197"></a>

## SShaderCostTreeMap::RemoveFilter

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 168 · prototype

```
void SShaderCostTreeMap::RemoveFilter(int32 Index)
```

[Разбор связанной реализации](symbols-0161.md#sym-160023)

<a id="sym-160198"></a>

## SShaderCostTreeMap::ApplyFilters

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 169 · prototype

```
void SShaderCostTreeMap::ApplyFilters()
```

[Разбор связанной реализации](symbols-0161.md#sym-160024)

<a id="sym-160199"></a>

## SShaderCostTreeMap::RebuildFilterTags

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 170 · prototype

```
void SShaderCostTreeMap::RebuildFilterTags()
```

[Разбор связанной реализации](symbols-0161.md#sym-160025)

<a id="sym-160200"></a>

## SShaderCostTreeMap::GetFilterSuggestions

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 171 · prototype

```
void SShaderCostTreeMap::GetFilterSuggestions(const FString & Text,TArray<FString> & OutSuggestions)
```

[Разбор связанной реализации](symbols-0161.md#sym-160027)

<a id="sym-160201"></a>

## SShaderCostTreeMap::GetRefCountValue

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 174 · function

```
TOptional<int32> SShaderCostTreeMap::GetRefCountValue() const
```

AST · строки 174–174

```
174 Возвращает MaxRefCount
```

<a id="sym-160202"></a>

## SShaderCostTreeMap::OnRefCountCommitted

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 175 · prototype

```
void SShaderCostTreeMap::OnRefCountCommitted(int32 NewValue,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0161.md#sym-160021)

<a id="sym-160203"></a>

## SShaderCostTreeMap::GetRefCountLabel

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 176 · prototype

```
FText SShaderCostTreeMap::GetRefCountLabel() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160028)

<a id="sym-160204"></a>

## SShaderCostTreeMap::GetStatsLabel

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 177 · prototype

```
FText SShaderCostTreeMap::GetStatsLabel() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160029)

<a id="sym-160205"></a>

## SShaderCostTreeMap::UpdateCachedStats

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 179 · prototype

```
void SShaderCostTreeMap::UpdateCachedStats()
```

[Разбор связанной реализации](symbols-0161.md#sym-160030)

<a id="sym-160206"></a>

## SShaderCostTreeMap::GetDepthValue

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 182 · function

```
TOptional<int32> SShaderCostTreeMap::GetDepthValue() const
```

AST · строки 182–182

```
182 Возвращает MaxTreeDepth
```

<a id="sym-160207"></a>

## SShaderCostTreeMap::OnDepthCommitted

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 183 · prototype

```
void SShaderCostTreeMap::OnDepthCommitted(int32 NewValue,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0161.md#sym-160031)

<a id="sym-160208"></a>

## SShaderCostTreeMap::GetDepthLabel

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderCostTreeMap.h, строка 184 · prototype

```
FText SShaderCostTreeMap::GetDepthLabel() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160032)

<a id="sym-160209"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderSessionView.h, строка 13 · prototype

```
DECLARE_DELEGATE_OneParam(FOnFetchMaterialHierarchy,TSharedPtr<FShaderAuditSession>)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFetchMaterialHierarchy,TSharedPtr<FShaderAuditSession>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-160210"></a>

## SShaderSessionView::SLATE_BEGIN_ARGS

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderSessionView.h, строка 22 · function

```
SShaderSessionView::SLATE_BEGIN_ARGS(SShaderSessionView)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-160211"></a>

## SShaderSessionView::SLATE_ARGUMENT

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderSessionView.h, строка 23 · prototype

```
SShaderSessionView::SLATE_ARGUMENT(TSharedPtr<FShaderAuditSession>,Session)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-160212"></a>

## SShaderSessionView::AddExtensionContributions

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderSessionView.h, строка 47 · prototype

```
void SShaderSessionView::AddExtensionContributions(class IShaderAuditExtension & Extension)
```

[Разбор связанной реализации](symbols-0161.md#sym-160063)

<a id="sym-160213"></a>

## SShaderSessionView::OnModularFeatureRegistered

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderSessionView.h, строка 48 · prototype

```
void SShaderSessionView::OnModularFeatureRegistered(const FName & Type,class IModularFeature * Feature)
```

[Разбор связанной реализации](symbols-0161.md#sym-160065)

<a id="sym-160214"></a>

## SShaderSessionView::OnModularFeatureUnregistered

Plugins/Developer/ShaderToolkit/Source/ShaderAuditCore/Public/Widgets/SShaderSessionView.h, строка 49 · prototype

```
void SShaderSessionView::OnModularFeatureUnregistered(const FName & Type,class IModularFeature * Feature)
```

[Разбор связанной реализации](symbols-0161.md#sym-160066)

<a id="sym-160215"></a>

## ISubversionSourceControlWorker::GetName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/ISubversionSourceControlWorker.h, строка 13 · prototype

```
FName ISubversionSourceControlWorker::GetName() const
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160216"></a>

## ISubversionSourceControlWorker::Execute

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/ISubversionSourceControlWorker.h, строка 18 · prototype

```
bool ISubversionSourceControlWorker::Execute(class FSubversionSourceControlCommand & InCommand)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160217"></a>

## ISubversionSourceControlWorker::UpdateStates

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/ISubversionSourceControlWorker.h, строка 24 · prototype

```
bool ISubversionSourceControlWorker::UpdateStates() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160218"></a>

## SSubversionSourceControlSettings::Construct

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SSubversionSourceControlSettings.cpp, строка 14 · function

```
void SSubversionSourceControlSettings::Construct(const FArguments & InArgs)
```

AST · строки 14–109

```
16 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0f) .Padding(2.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("RepositoryLabel", "Repository")) .ToolTipText(LOCTEXT("RepositoryLabel_Tooltip", "Address of SVN repository")) ] +SVerticalBox::Slot() .FillHeight(1.0f) .Padding(2.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("UserNameLabel", "User Name")) .ToolTipText(LOCTEXT("UserNameLabel_Tooltip", "SVN username")) ] +SVerticalBox::Slot() .FillHeight(1.0f) .Padding(2.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("LabelsDirectoryLabel", "Labels Directory")) .ToolTipText(LOCTEXT("LabelsDirectoryLabel_Tooltip", "Relative path to repository root where labels/tags are stored. For example, if the labels/tags were to be stored in 'http://repo-name/tags/', then the path here would be 'tags/'")) ] +SVerticalBox::Slot() .FillHeight(1.0f) .Padding(2.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("PasswordLabel", "Password")) .ToolTipText(LOCTEXT("Password_Tooltip", "Enter your password here if your repository requires it.\nYour credentials will be stored by Subversion once you have successfully logged on, so you won't have to enter it again.")) ] ] +SHorizontalBox::Slot() .FillWidth(2.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0f) .Padding(2.0f) [ SNew(SEditableTextBox) .Text(this, &SSubversionSourceControlSettings::GetRepositoryText) .ToolTipText(LOCTEXT("RepositoryLabel_Tooltip", "Address of SVN repository")) .OnTextCommitted(this, &SSubversionSourceControlSettings::OnRepositoryTextCommited) .OnTextChanged(this, &SSubversionSourceControlSettings::OnRepositoryTextCommited, ETextCommit::Default) ] +SVerticalBox::Slot() .FillHeight(1.0f) .Padding(2.0f) [ SNew(SEditableTextBox) .Text(this, &SSubversionSourceControlSettings::GetUserNameText) .ToolTipText(LOCTEXT("UserNameLabel_Tooltip", "SVN username")) .OnTextCommitted(this, &SSubversionSourceControlSettings::OnUserNameTextCommited) .OnTextChanged(this, &SSubversionSourceControlSettings::OnUserNameTextCommited, ETextCommit::Default) ] +SVerticalBox::Slot() .FillHeight(1.0f) .Padding(2.0f) [ SNew(SEditableTextBox) .Text(this, &SSubversionSourceControlSettings::GetLabelsRootText) .ToolTipText(LOCTEXT("LabelsDirectoryLabel_Tooltip", "Relative path to repository root where labels/tags are stored. For example, if the labels/tags were to be stored in 'http://repo-name/tags/', then the path here would be 'tags/'")) .OnTextCommitted(this, &SSubversionSourceControlSettings::OnLabelsRootTextCommited) .OnTextChanged(this, &SSubversionSourceControlSettings::OnLabelsRootTextCommited, ETextCommit::Default) ] +SVerticalBox::Slot() .FillHeight(1.0f) .Padding(2.0f) [ SAssignNew(PasswordTextBox, SEditableTextBox) .IsPassword(true) .HintText(LOCTEXT("PasswordHint", "Enter password here if required")) .ToolTipText(LOCTEXT("Password_Tooltip", "Enter your password here if your repository requires it.\nYour credentials will be stored by Subversion once you have successfully logged on, so you won't have to enter it again.")) ] ] ]
```

<a id="sym-160219"></a>

## SSubversionSourceControlSettings::GetRepositoryText

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SSubversionSourceControlSettings.cpp, строка 111 · function

```
FText SSubversionSourceControlSettings::GetRepositoryText() const
```

AST · строки 111–115

```
113 Объявляет — FSubversionSourceControlModule& SubversionSourceControl = FModuleManager::LoadModuleChecked<FSubversionSourceControlModule>( "SubversionSourceControl" );
114 Возвращает FText::FromString(SubversionSourceControl.AccessSettings().GetRepository())
```

<a id="sym-160220"></a>

## SSubversionSourceControlSettings::OnRepositoryTextCommited

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SSubversionSourceControlSettings.cpp, строка 117 · function

```
void SSubversionSourceControlSettings::OnRepositoryTextCommited(const FText & InText,ETextCommit::Type InCommitType) const
```

AST · строки 117–122

```
119 Объявляет — FSubversionSourceControlModule& SubversionSourceControl = FModuleManager::LoadModuleChecked<FSubversionSourceControlModule>( "SubversionSourceControl" );
120 Вызывает SubversionSourceControl.AccessSettings().SetRepository(InText.ToString())
121 Вызывает SubversionSourceControl.SaveSettings()
```

<a id="sym-160221"></a>

## SSubversionSourceControlSettings::GetUserNameText

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SSubversionSourceControlSettings.cpp, строка 124 · function

```
FText SSubversionSourceControlSettings::GetUserNameText() const
```

AST · строки 124–128

```
126 Объявляет — FSubversionSourceControlModule& SubversionSourceControl = FModuleManager::LoadModuleChecked<FSubversionSourceControlModule>( "SubversionSourceControl" );
127 Возвращает FText::FromString(SubversionSourceControl.AccessSettings().GetUserName())
```

<a id="sym-160222"></a>

## SSubversionSourceControlSettings::OnUserNameTextCommited

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SSubversionSourceControlSettings.cpp, строка 130 · function

```
void SSubversionSourceControlSettings::OnUserNameTextCommited(const FText & InText,ETextCommit::Type InCommitType) const
```

AST · строки 130–135

```
132 Объявляет — FSubversionSourceControlModule& SubversionSourceControl = FModuleManager::LoadModuleChecked<FSubversionSourceControlModule>( "SubversionSourceControl" );
133 Вызывает SubversionSourceControl.AccessSettings().SetUserName(InText.ToString())
134 Вызывает SubversionSourceControl.SaveSettings()
```

<a id="sym-160223"></a>

## SSubversionSourceControlSettings::GetLabelsRootText

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SSubversionSourceControlSettings.cpp, строка 137 · function

```
FText SSubversionSourceControlSettings::GetLabelsRootText() const
```

AST · строки 137–141

```
139 Объявляет — FSubversionSourceControlModule& SubversionSourceControl = FModuleManager::LoadModuleChecked<FSubversionSourceControlModule>( "SubversionSourceControl" );
140 Возвращает FText::FromString(SubversionSourceControl.AccessSettings().GetLabelsRoot())
```

<a id="sym-160224"></a>

## SSubversionSourceControlSettings::OnLabelsRootTextCommited

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SSubversionSourceControlSettings.cpp, строка 143 · function

```
void SSubversionSourceControlSettings::OnLabelsRootTextCommited(const FText & InText,ETextCommit::Type InCommitType) const
```

AST · строки 143–148

```
145 Объявляет — FSubversionSourceControlModule& SubversionSourceControl = FModuleManager::LoadModuleChecked<FSubversionSourceControlModule>( "SubversionSourceControl" );
146 Вызывает SubversionSourceControl.AccessSettings().SetLabelsRoot(InText.ToString())
147 Вызывает SubversionSourceControl.SaveSettings()
```

<a id="sym-160225"></a>

## SSubversionSourceControlSettings::GetPassword

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SSubversionSourceControlSettings.cpp, строка 150 · function

```
FString SSubversionSourceControlSettings::GetPassword()
```

AST · строки 150–157

```
152 Если (PasswordTextBox.IsValid())
154   Возвращает PasswordTextBox.Pin()->GetText().ToString()
156 Возвращает FString()
```

<a id="sym-160226"></a>

## SSubversionSourceControlSettings::SLATE_BEGIN_ARGS

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SSubversionSourceControlSettings.h, строка 13 · function

```
SSubversionSourceControlSettings::SLATE_BEGIN_ARGS(SSubversionSourceControlSettings)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-160227"></a>

## SSubversionSourceControlSettings::Construct

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SSubversionSourceControlSettings.h, строка 19 · prototype

```
void SSubversionSourceControlSettings::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0161.md#sym-160218)

<a id="sym-160228"></a>

## SSubversionSourceControlSettings::GetPassword

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SSubversionSourceControlSettings.h, строка 22 · prototype

```
FString SSubversionSourceControlSettings::GetPassword()
```

[Разбор связанной реализации](symbols-0161.md#sym-160225)

Комментарий исходника

```
Get the currently entered password
```

<a id="sym-160229"></a>

## SSubversionSourceControlSettings::GetRepositoryText

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SSubversionSourceControlSettings.h, строка 27 · prototype

```
FText SSubversionSourceControlSettings::GetRepositoryText() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160219)

Комментарий исходника

```
Delegate to get repository text from settings
```

<a id="sym-160230"></a>

## SSubversionSourceControlSettings::OnRepositoryTextCommited

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SSubversionSourceControlSettings.h, строка 30 · prototype

```
void SSubversionSourceControlSettings::OnRepositoryTextCommited(const FText & InText,ETextCommit::Type InCommitType) const
```

[Разбор связанной реализации](symbols-0161.md#sym-160220)

Комментарий исходника

```
Delegate to commit repository text to settings
```

<a id="sym-160231"></a>

## SSubversionSourceControlSettings::GetUserNameText

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SSubversionSourceControlSettings.h, строка 33 · prototype

```
FText SSubversionSourceControlSettings::GetUserNameText() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160221)

Комментарий исходника

```
Delegate to get user name text from settings
```

<a id="sym-160232"></a>

## SSubversionSourceControlSettings::OnUserNameTextCommited

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SSubversionSourceControlSettings.h, строка 36 · prototype

```
void SSubversionSourceControlSettings::OnUserNameTextCommited(const FText & InText,ETextCommit::Type InCommitType) const
```

[Разбор связанной реализации](symbols-0161.md#sym-160222)

Комментарий исходника

```
Delegate to commit user name text to settings
```

<a id="sym-160233"></a>

## SSubversionSourceControlSettings::GetLabelsRootText

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SSubversionSourceControlSettings.h, строка 39 · prototype

```
FText SSubversionSourceControlSettings::GetLabelsRootText() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160223)

Комментарий исходника

```
Delegate to get labels root text from settings
```

<a id="sym-160234"></a>

## SSubversionSourceControlSettings::OnLabelsRootTextCommited

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SSubversionSourceControlSettings.h, строка 42 · prototype

```
void SSubversionSourceControlSettings::OnLabelsRootTextCommited(const FText & InText,ETextCommit::Type InCommitType) const
```

[Разбор связанной реализации](symbols-0161.md#sym-160224)

Комментарий исходника

```
Delegate to commit labels root text to settings
```

<a id="sym-160235"></a>

## FSubversionSourceControlCommand::FSubversionSourceControlCommand

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlCommand.cpp, строка 8 · function

```
FSubversionSourceControlCommand::FSubversionSourceControlCommand(const TSharedRef<class ISourceControlOperation,ESPMode::ThreadSafe> & InOperation,const TSharedRef<class ISubversionSourceControlWorker,ESPMode::ThreadSafe> & InWorker,const FSourceControlOperationComplete & InOperationCompleteDelegate)
```

AST · строки 8–31

```
9 Инициализирует — : Operation(InOperation) , Worker(InWorker) , OperationCompleteDelegate(InOperationCompleteDelegate) , bExecuteProcessed(0) , bCommandSuccessful(false) , bAutoDelete(true) , Concurrency(EConcurrency::Synchronous)
18 Вызывает check(IsInGameThread())
19 Объявляет — FSubversionSourceControlModule& SubversionSourceControl = FModuleManager::LoadModuleChecked<FSubversionSourceControlModule>( "SubversionSourceControl" );
20 Объявляет — FSubversionSourceControlProvider& Provider = SubversionSourceControl.GetProvider();
21 Записывает в RepositoryName значение Provider.GetRepositoryName()
22 Записывает в UserName значение Provider.GetUserName()
23 Записывает в WorkingCopyRoot значение Provider.GetWorkingCopyRoot()
24 Записывает в RepositoryRoot значение Provider.GetRepositoryRoot()
27 Если (SSubversionSourceControlSettings::GetPassword().Len() > 0)
29   Записывает в Password значение SSubversionSourceControlSettings::GetPassword()
```

<a id="sym-160236"></a>

## FSubversionSourceControlCommand::DoWork

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlCommand.cpp, строка 33 · function

```
bool FSubversionSourceControlCommand::DoWork()
```

AST · строки 33–39

```
35 Записывает в bCommandSuccessful значение Worker->Execute(*this)
36 Вызывает FPlatformAtomics::InterlockedExchange(&bExecuteProcessed, 1)
38 Возвращает bCommandSuccessful
```

<a id="sym-160237"></a>

## FSubversionSourceControlCommand::Abandon

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlCommand.cpp, строка 41 · function

```
void FSubversionSourceControlCommand::Abandon()
```

Передаёт управление FPlatformAtomics::InterlockedExchange с аргументами &bExecuteProcessed, 1. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает FPlatformAtomics::InterlockedExchange(&bExecuteProcessed, 1)
```

<a id="sym-160238"></a>

## FSubversionSourceControlCommand::DoThreadedWork

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlCommand.cpp, строка 46 · function

```
void FSubversionSourceControlCommand::DoThreadedWork()
```

AST · строки 46–50

```
48 Записывает в Concurrency значение EConcurrency::Asynchronous
49 Вызывает DoWork()
```

<a id="sym-160239"></a>

## FSubversionSourceControlCommand::ReturnResults

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlCommand.cpp, строка 52 · function

```
ECommandResult::Type FSubversionSourceControlCommand::ReturnResults()
```

AST · строки 52–69

```
55 Перебор — for (FString& String : InfoMessages)
57   Вызывает Operation->AddInfoMessge(FText::FromString(String))
59 Перебор — for (FString& String : ErrorMessages)
61   Вызывает Operation->AddErrorMessge(FText::FromString(String))
65 Объявляет — ECommandResult::Type Result = bCommandSuccessful ? ECommandResult::Succeeded : ECommandResult::Failed;
66 Вызывает OperationCompleteDelegate.ExecuteIfBound(Operation, Result)
68 Возвращает Result
```

<a id="sym-160240"></a>

## FSubversionSourceControlCommand::FSubversionSourceControlCommand

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlCommand.h, строка 15 · prototype

```
FSubversionSourceControlCommand::FSubversionSourceControlCommand(const TSharedRef<class ISourceControlOperation,ESPMode::ThreadSafe> & InOperation,const TSharedRef<class ISubversionSourceControlWorker,ESPMode::ThreadSafe> & InWorker,const FSourceControlOperationComplete & InOperationCompleteDelegate=FSourceControlOperationComplete ())
```

[Разбор связанной реализации](symbols-0161.md#sym-160235)

<a id="sym-160241"></a>

## FSubversionSourceControlCommand::DoWork

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlCommand.h, строка 21 · prototype

```
bool FSubversionSourceControlCommand::DoWork()
```

[Разбор связанной реализации](symbols-0161.md#sym-160236)

Комментарий исходника

```
This is where the real thread work is done. All work that is done for
this queued object should be done from within the call to this function.
```

<a id="sym-160242"></a>

## FSubversionSourceControlCommand::Abandon

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlCommand.h, строка 29 · prototype

```
void FSubversionSourceControlCommand::Abandon()
```

[Разбор связанной реализации](symbols-0161.md#sym-160237)

Комментарий исходника

```
Tells the queued work that it is being abandoned so that it can do
per object clean up as needed. This will only be called if it is being
abandoned before completion. NOTE: This requires the object to delete
itself using whatever heap it was allocated in.
```

<a id="sym-160243"></a>

## FSubversionSourceControlCommand::DoThreadedWork

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlCommand.h, строка 35 · prototype

```
void FSubversionSourceControlCommand::DoThreadedWork()
```

[Разбор связанной реализации](symbols-0161.md#sym-160238)

Комментарий исходника

```
This method is also used to tell the object to cleanup but not before
the object has finished it's work.
```

<a id="sym-160244"></a>

## FSubversionSourceControlCommand::ReturnResults

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlCommand.h, строка 38 · prototype

```
ECommandResult::Type FSubversionSourceControlCommand::ReturnResults()
```

[Разбор связанной реализации](symbols-0161.md#sym-160239)

Комментарий исходника

```
Save any results and call any registered callbacks.
```

<a id="sym-160245"></a>

## FSubversionSourceControlLabel::GetName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlLabel.cpp, строка 11 · function

```
const FString & FSubversionSourceControlLabel::GetName() const
```

Границы Ctags · строки 11–14

```
13 Возвращает Name
```

<a id="sym-160246"></a>

## FSubversionSourceControlLabel::GetFileRevisions

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlLabel.cpp, строка 16 · function

```
bool FSubversionSourceControlLabel::GetFileRevisions(const TArray<FString> & InFiles,TArray<TSharedRef<ISourceControlRevision,ESPMode::ThreadSafe>> & OutRevisions) const
```

AST · строки 16–60

```
18 Вызывает SubversionSourceControlUtils::CheckFilenames(InFiles)
20 Объявляет — FSubversionSourceControlModule& SubversionSourceControl = FModuleManager::LoadModuleChecked<FSubversionSourceControlModule>( "SubversionSourceControl" );
21 Объявляет — FSubversionSourceControlProvider& Provider = SubversionSourceControl.GetProvider();
23 Объявляет — bool bCommandOK = true;
24 Цикл — for(auto Iter(InFiles.CreateConstIterator()); Iter; Iter++)
26   Объявляет — TArray<FString> Files;
27   Вызывает Files.Add(*Iter)
29   Объявляет — TArray<FXmlFile> ResultsXml;
30   Объявляет — TArray<FString> Parameters;
31   Объявляет — TArray<FString> ErrorMessages;
32   Объявляет — SubversionSourceControlUtils::FHistoryOutput History;
35   Вызывает Parameters.Add(TEXT("--limit 1"))
37   Вызывает Parameters.Add(TEXT("--with-all-revprops"))
39   Вызывает Parameters.Add(TEXT("--use-merge-history"))
41   Вызывает Parameters.Add(TEXT("--verbose"))
43   Вызывает Parameters.Add(FString::Printf(TEXT("--revision %i:0"), Revision))
45   Обновляет bCommandOK операцией &= с SubversionSourceControlUtils::RunCommand(TEXT("log"), Files, Parameters, ResultsXml, ErrorMessages, Provider.GetUserName())
46   Вызывает SubversionSourceControlUtils::ParseLogResults(*Iter, ResultsXml, Provider.GetUserName(), History)
49   Если (History.Num() > 0)
51     Вызывает check(History.Num() == 1)
52     Цикл — for(auto RevisionIter(History.CreateIterator().Value().CreateIterator()); RevisionIter; RevisionIter++)
54       Вызывает OutRevisions.Add(*RevisionIter)
59 Возвращает bCommandOK
```

<a id="sym-160247"></a>

## FSubversionSourceControlLabel::Sync

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlLabel.cpp, строка 62 · function

```
bool FSubversionSourceControlLabel::Sync(const TArray<FString> & InFilenames) const
```

AST · строки 62–90

```
64 Вызывает SubversionSourceControlUtils::CheckFilenames(InFilenames)
66 Объявляет — FSubversionSourceControlModule& SubversionSourceControl = FModuleManager::LoadModuleChecked<FSubversionSourceControlModule>( "SubversionSourceControl" );
67 Объявляет — FSubversionSourceControlProvider& Provider = SubversionSourceControl.GetProvider();
69 Объявляет — TArray<FString> Results;
70 Объявляет — TArray<FString> Parameters;
71 Объявляет — TArray<FString> ErrorMessages;
72 Вызывает Parameters.Add(FString::Printf(TEXT("--revision %i"), Revision))
74 Объявляет — bool bCommandOK = SubversionSourceControlUtils::RunCommand(TEXT("update"), InFilenames, Parameters, Results, ErrorMessages, Provider.GetUserName());
78 Объявляет — TArray<FXmlFile> ResultsXml;
79 Объявляет — TArray<FString> StatusParameters;
80 Объявляет — TArray<FSubversionSourceControlState> OutStates;
81 Вызывает StatusParameters.Add(TEXT("--verbose"))
82 Вызывает StatusParameters.Add(TEXT("--show-updates"))
84 Обновляет bCommandOK операцией &= с SubversionSourceControlUtils::RunCommand(TEXT("status"), InFilenames, StatusParameters, ResultsXml, ErrorMessages, Provider.GetUserName())
85 Вызывает SubversionSourceControlUtils::ParseStatusResults(ResultsXml, ErrorMessages, Provider.GetUserName(), Provider.GetWorkingCopyRoot(), OutStates)
86 Вызывает SubversionSourceControlUtils::UpdateCachedStates(OutStates)
89 Возвращает bCommandOK
```

<a id="sym-160248"></a>

## FSubversionSourceControlLabel::FSubversionSourceControlLabel

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlLabel.h, строка 31 · function

```
FSubversionSourceControlLabel::FSubversionSourceControlLabel(const FString & InName,const FString & InDirectory,int32 InRevision)
```

AST · строки 31–36

```
32 Инициализирует — : Name(InName) , Directory(InDirectory) , Revision(InRevision)
35 Пустое тело функции.
```

<a id="sym-160249"></a>

## FSubversionSourceControlLabel::GetName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlLabel.h, строка 39 · prototype

```
const FString & FSubversionSourceControlLabel::GetName() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160245)

Комментарий исходника

```
ISourceControlLabel implementation
```

<a id="sym-160250"></a>

## FSubversionSourceControlLabel::GetFileRevisions

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlLabel.h, строка 40 · prototype

```
bool FSubversionSourceControlLabel::GetFileRevisions(const TArray<FString> & InFiles,TArray<TSharedRef<ISourceControlRevision,ESPMode::ThreadSafe>> & OutRevisions) const
```

[Разбор связанной реализации](symbols-0161.md#sym-160246)

<a id="sym-160251"></a>

## FSubversionSourceControlLabel::Sync

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlLabel.h, строка 41 · prototype

```
bool FSubversionSourceControlLabel::Sync(const TArray<FString> & InFilenames) const
```

[Разбор связанной реализации](symbols-0161.md#sym-160247)

<a id="sym-160252"></a>

## CreateWorker

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlModule.cpp, строка 12 · function

```
TSharedRef<ISubversionSourceControlWorker,ESPMode::ThreadSafe> CreateWorker()
```

AST · строки 12–15

```
14 Возвращает MakeShareable( new Type() )
```

<a id="sym-160253"></a>

## FSubversionSourceControlModule::StartupModule

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlModule.cpp, строка 17 · function

```
void FSubversionSourceControlModule::StartupModule()
```

AST · строки 17–36

```
20 Вызывает SubversionSourceControlProvider.RegisterWorker( "Connect", FGetSubversionSourceControlWorker::CreateStatic( &CreateWorker<FSubversionConnectWorker> ) )
21 Вызывает SubversionSourceControlProvider.RegisterWorker( "CheckOut", FGetSubversionSourceControlWorker::CreateStatic( &CreateWorker<FSubversionCheckOutWorker> ) )
22 Вызывает SubversionSourceControlProvider.RegisterWorker( "UpdateStatus", FGetSubversionSourceControlWorker::CreateStatic( &CreateWorker<FSubversionUpdateStatusWorker> ) )
23 Вызывает SubversionSourceControlProvider.RegisterWorker( "MarkForAdd", FGetSubversionSourceControlWorker::CreateStatic( &CreateWorker<FSubversionMarkForAddWorker> ) )
24 Вызывает SubversionSourceControlProvider.RegisterWorker( "Delete", FGetSubversionSourceControlWorker::CreateStatic( &CreateWorker<FSubversionDeleteWorker> ) )
25 Вызывает SubversionSourceControlProvider.RegisterWorker( "Revert", FGetSubversionSourceControlWorker::CreateStatic( &CreateWorker<FSubversionRevertWorker> ) )
26 Вызывает SubversionSourceControlProvider.RegisterWorker( "Sync", FGetSubversionSourceControlWorker::CreateStatic( &CreateWorker<FSubversionSyncWorker> ) )
27 Вызывает SubversionSourceControlProvider.RegisterWorker( "CheckIn", FGetSubversionSourceControlWorker::CreateStatic( &CreateWorker<FSubversionCheckInWorker> ) )
28 Вызывает SubversionSourceControlProvider.RegisterWorker( "Copy", FGetSubversionSourceControlWorker::CreateStatic( &CreateWorker<FSubversionCopyWorker> ) )
29 Вызывает SubversionSourceControlProvider.RegisterWorker( "Resolve", FGetSubversionSourceControlWorker::CreateStatic( &CreateWorker<FSubversionResolveWorker> ) )
32 Вызывает SubversionSourceControlSettings.LoadSettings()
35 Вызывает IModularFeatures::Get().RegisterModularFeature( "SourceControl", &SubversionSourceControlProvider )
```

<a id="sym-160254"></a>

## FSubversionSourceControlModule::ShutdownModule

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlModule.cpp, строка 38 · function

```
void FSubversionSourceControlModule::ShutdownModule()
```

AST · строки 38–45

```
41 Вызывает SubversionSourceControlProvider.Close()
44 Вызывает IModularFeatures::Get().UnregisterModularFeature("SourceControl", &SubversionSourceControlProvider)
```

<a id="sym-160255"></a>

## FSubversionSourceControlModule::AccessSettings

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlModule.cpp, строка 47 · function

```
FSubversionSourceControlSettings & FSubversionSourceControlModule::AccessSettings()
```

Границы Ctags · строки 47–50

```
49 Возвращает SubversionSourceControlSettings
```

<a id="sym-160256"></a>

## FSubversionSourceControlModule::SaveSettings

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlModule.cpp, строка 52 · function

```
void FSubversionSourceControlModule::SaveSettings()
```

AST · строки 52–60

```
54 Если (FApp::IsUnattended() || IsRunningCommandlet())
56   Завершает вызов без значения
59 Вызывает SubversionSourceControlSettings.SaveSettings()
```

<a id="sym-160257"></a>

## IMPLEMENT_MODULE

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlModule.cpp, строка 62 · prototype

```
IMPLEMENT_MODULE(FSubversionSourceControlModule,SubversionSourceControl)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-160258"></a>

## FSubversionSourceControlModule::StartupModule

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlModule.h, строка 13 · prototype

```
void FSubversionSourceControlModule::StartupModule()
```

[Разбор связанной реализации](symbols-0161.md#sym-160253)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-160259"></a>

## FSubversionSourceControlModule::ShutdownModule

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlModule.h, строка 14 · prototype

```
void FSubversionSourceControlModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0161.md#sym-160254)

<a id="sym-160260"></a>

## FSubversionSourceControlModule::AccessSettings

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlModule.h, строка 17 · prototype

```
FSubversionSourceControlSettings & FSubversionSourceControlModule::AccessSettings()
```

[Разбор связанной реализации](symbols-0161.md#sym-160255)

Комментарий исходника

```
Access the Subversion source control settings
```

<a id="sym-160261"></a>

## FSubversionSourceControlModule::SaveSettings

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlModule.h, строка 20 · prototype

```
void FSubversionSourceControlModule::SaveSettings()
```

[Разбор связанной реализации](symbols-0161.md#sym-160256)

Комментарий исходника

```
Save the Subversion source control settings
```

<a id="sym-160262"></a>

## FSubversionSourceControlModule::GetProvider

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlModule.h, строка 23 · function

```
FSubversionSourceControlProvider & FSubversionSourceControlModule::GetProvider()
```

Границы Ctags · строки 23–26

```
25 Возвращает SubversionSourceControlProvider
```

<a id="sym-160263"></a>

## FSubversionConnectWorker::GetName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.cpp, строка 17 · function

```
FName FSubversionConnectWorker::GetName() const
```

AST · строки 17–20

```
19 Возвращает "Connect"
```

<a id="sym-160264"></a>

## FSubversionConnectWorker::Execute

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.cpp, строка 22 · function

```
bool FSubversionConnectWorker::Execute(FSubversionSourceControlCommand & InCommand)
```

AST · строки 22–85

```
24 Вызывает check(InCommand.Operation->GetName() == GetName())
25 Объявляет — TSharedRef<FConnect, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FConnect>(InCommand.Operation);
26 Объявляет — FString Password = InCommand.Password;
28 Если (Operation->GetPassword().Len() > 0)
30   Записывает в Password значение Operation->GetPassword()
34 Объявляет — TArray<FXmlFile> ResultsXml;
35 Объявляет — TArray<FString> Parameters;
36 Объявляет — FString GameRoot = FPaths::ConvertRelativePathToFull(FPaths::ProjectDir());
38 Вызывает SubversionSourceControlUtils::QuoteFilename(GameRoot)
39 Вызывает Parameters.Add(GameRoot)
41 Записывает в InCommand.bCommandSuccessful значение SubversionSourceControlUtils::RunCommand(TEXT("info"), TArray<FString>(), Parameters, ResultsXml, InCommand.ErrorMessages, InCommand.UserName, Password)
42 Если (InCommand.bCommandSuccessful)
44   Вызывает SubversionSourceControlUtils::ParseInfoResults(ResultsXml, WorkingCopyRoot, RepositoryRoot)
48 Если (InCommand.bCommandSuccessful)
50   Объявляет — TArray<FXmlFile> ResultsXml;
51   Объявляет — TArray<FString> Files;
52   Объявляет — FString GameRoot = FPaths::ConvertRelativePathToFull(FPaths::ProjectDir());
53   Вызывает Files.Add(GameRoot)
55   Объявляет — TArray<FString> StatusParameters;
56   Вызывает StatusParameters.Add(TEXT("--show-updates"))
57   Вызывает StatusParameters.Add(TEXT("--verbose"))
59   Записывает в InCommand.bCommandSuccessful значение SubversionSourceControlUtils::RunCommand(TEXT("status"), Files, StatusParameters, ResultsXml, InCommand.ErrorMessages, InCommand.UserName, Password)
61   Если (InCommand.bCommandSuccessful)
64     Объявляет — TArray<FSubversionSourceControlState> States;
65     Вызывает SubversionSourceControlUtils::ParseStatusResults(ResultsXml, InCommand.ErrorMessages, InCommand.UserName, InCommand.WorkingCopyRoot, States)
66     Если (InCommand.ErrorMessages.Num() > 0)
68       Цикл — for (int32 MessageIndex = 0; MessageIndex < InCommand.ErrorMessages.Num(); ++MessageIndex)
70         Объявляет — const FString& Error = InCommand.ErrorMessages[MessageIndex];
71         Объявляет — int32 Pattern = Error.Find(TEXT("' is not a working copy"), ESearchCase::IgnoreCase, ESearchDir::FromStart);
72         Если (Pattern != INDEX_NONE)
74           Вызывает StaticCastSharedRef<FConnect>(InCommand.Operation)->SetErrorText(LOCTEXT("NotAWorkingCopyError", "Project is not part of an SVN working copy."))
75           Вызывает InCommand.ErrorMessages.Add(LOCTEXT("NotAWorkingCopyErrorHelp", "You should check out a working copy into your project directory.").ToString())
76           Записывает в InCommand.bCommandSuccessful значение false
77           Выходит из ближайшего цикла или switch — break;
84 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-160265"></a>

## FSubversionConnectWorker::UpdateStates

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.cpp, строка 87 · function

```
bool FSubversionConnectWorker::UpdateStates() const
```

AST · строки 87–94

```
89 Объявляет — FSubversionSourceControlModule& SubversionSourceControl = FModuleManager::GetModuleChecked<FSubversionSourceControlModule>( "SubversionSourceControl" );
90 Объявляет — FSubversionSourceControlProvider& Provider = SubversionSourceControl.GetProvider();
91 Вызывает Provider.SetWorkingCopyRoot(WorkingCopyRoot)
92 Вызывает Provider.SetRepositoryRoot(RepositoryRoot)
93 Возвращает true
```

<a id="sym-160266"></a>

## FSubversionCheckOutWorker::GetName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.cpp, строка 96 · function

```
FName FSubversionCheckOutWorker::GetName() const
```

AST · строки 96–99

```
98 Возвращает "CheckOut"
```

<a id="sym-160267"></a>

## FSubversionCheckOutWorker::Execute

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.cpp, строка 101 · function

```
bool FSubversionCheckOutWorker::Execute(FSubversionSourceControlCommand & InCommand)
```

AST · строки 101–128

```
105 Записывает в InCommand.bCommandSuccessful значение SubversionSourceControlUtils::RunCommand(TEXT("lock"), InCommand.Files, TArray<FString>(), InCommand.InfoMessages, InCommand.ErrorMessages, InCommand.UserName)
107 Если (InCommand.bCommandSuccessful)
110   Цикл — for(auto Iter(InCommand.Files.CreateConstIterator()); Iter; Iter++)
112     Вызывает FPlatformFileManager::Get().GetPlatformFile().SetReadOnly(**Iter, false)
118 Объявляет — TArray<FXmlFile> ResultsXml;
119 Объявляет — TArray<FString> StatusParameters;
120 Вызывает StatusParameters.Add(TEXT("--show-updates"))
121 Вызывает StatusParameters.Add(TEXT("--verbose"))
123 Записывает в InCommand.bCommandSuccessful значение SubversionSourceControlUtils::RunCommand(TEXT("status"), InCommand.Files, StatusParameters, ResultsXml, InCommand.ErrorMessages, InCommand.UserName)
124 Вызывает SubversionSourceControlUtils::ParseStatusResults(ResultsXml, InCommand.ErrorMessages, InCommand.UserName, InCommand.WorkingCopyRoot, OutStates)
127 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-160268"></a>

## FSubversionCheckOutWorker::UpdateStates

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.cpp, строка 130 · function

```
bool FSubversionCheckOutWorker::UpdateStates() const
```

Возвращает результат SubversionSourceControlUtils::UpdateCachedStates с аргументами OutStates. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает SubversionSourceControlUtils::UpdateCachedStates(OutStates)
```

<a id="sym-160269"></a>

## FSubversionCheckInWorker::GetName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.cpp, строка 135 · function

```
FName FSubversionCheckInWorker::GetName() const
```

AST · строки 135–138

```
137 Возвращает "CheckIn"
```

<a id="sym-160270"></a>

## IsDirectoryAdded

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.cpp, строка 141 · function

```
bool IsDirectoryAdded(const FSubversionSourceControlCommand & InCommand,const FString & InDirectory)
```

AST · строки 141–168

```
143 Объявляет — TArray<FXmlFile> ResultsXml;
144 Объявляет — TArray<FString> ErrorMessages;
145 Объявляет — TArray<FString> StatusParameters;
146 Вызывает StatusParameters.Add(TEXT("--verbose"))
147 Вызывает StatusParameters.Add(TEXT("--show-updates"))
149 Объявляет — TArray<FString> Files;
150 Вызывает Files.Add(InDirectory)
152 Если (SubversionSourceControlUtils::RunCommand(TEXT("status"), Files, StatusParameters, ResultsXml, ErrorMessages, InCommand.UserName))
154   Объявляет — TArray<FSubversionSourceControlState> OutStates;
155   Вызывает SubversionSourceControlUtils::ParseStatusResults(ResultsXml, ErrorMessages, InCommand.UserName, InCommand.WorkingCopyRoot, OutStates)
157   Цикл — for(auto It(OutStates.CreateConstIterator()); It; It++)
159     Объявляет — const FSubversionSourceControlState& State = *It;
160     Если (State.GetFilename() == InDirectory)
162       Возвращает State.IsAdded()
167 Возвращает false
```

<a id="sym-160271"></a>

## AddDirectoriesToCommit

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.cpp, строка 175 · function

```
void AddDirectoriesToCommit(const FSubversionSourceControlCommand & InCommand,TArray<FString> & InOutFiles)
```

AST · строки 175–217

```
180 Объявляет — TArray<FString> Directories;
182 Объявляет — FString WorkingCopyRoot = InCommand.WorkingCopyRoot;
183 Вызывает FPaths::NormalizeDirectoryName(WorkingCopyRoot)
185 Перебор — for(const auto& Filename : InOutFiles)
187   Объявляет — FString Directory = FPaths::GetPath(Filename);
188   Вызывает FPaths::NormalizeDirectoryName(Directory)
191   Цикл с условием — while(Directory.StartsWith(WorkingCopyRoot))
194     Если (Directories.Contains(Directory) || !IsDirectoryAdded(InCommand, Directory))
196       Выходит из ближайшего цикла или switch — break;
199     Вызывает Directories.Add(Directory)
203     Объявляет — int32 ChopPoint = INDEX_NONE;
204     Если (Directory.FindLastChar('/', ChopPoint))
206       Вызывает Directory.LeftInline(ChopPoint)
208     Иначе
211       Выходит из ближайшего цикла или switch — break;
216 Вызывает InOutFiles.Append(MoveTemp(Directories))
```

<a id="sym-160272"></a>

## ParseCommitResults

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.cpp, строка 219 · function

```
FText ParseCommitResults(const TArray<FString> & InResults)
```

AST · строки 219–233

```
221 Перебор — for(const auto& Result : InResults)
224   Объявляет — const FString ExpectedText(TEXT("Committed revision"));
225   Если (Result.Contains(ExpectedText))
227     Объявляет — const FString RevisionNumberString = Result.RightChop(ExpectedText.Len());
228     Возвращает FText::Format(LOCTEXT("CommitMessage", "Submitted revision {0}."), FText::AsNumber(FCString::Atoi(*RevisionNumberString)))
232 Возвращает LOCTEXT("CommitMessageUnknown", "Submitted revision.")
```

<a id="sym-160273"></a>

## FindSourceRepoFileForCopy

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.cpp, строка 236 · function

```
bool FindSourceRepoFileForCopy(const FString & InOrigFile,const FString & InUserName,FString & OutSourceFile)
```

AST · строки 236–274

```
239 Объявляет — TArray<FXmlFile> ResultsXml;
240 Объявляет — TArray<FString> Parameters;
241 Объявляет — TArray<FString> ErrorMessages;
244 Вызывает Parameters.Add(TEXT("--limit 10"))
246 Вызывает Parameters.Add(TEXT("--with-all-revprops"))
248 Вызывает Parameters.Add(TEXT("--verbose"))
250 Объявляет — TArray<FString> Files;
251 Вызывает Files.Add(InOrigFile)
253 Объявляет — SubversionSourceControlUtils::FHistoryOutput History;
255 Если (SubversionSourceControlUtils::RunCommand(TEXT("log"), Files, Parameters, ResultsXml, ErrorMessages, InUserName))
257   Вызывает SubversionSourceControlUtils::ParseLogResults(InOrigFile, ResultsXml, InUserName, History)
260   Перебор — for(const auto& HistoryEntry : History)
262     Если (HistoryEntry.Key == InOrigFile)
264       Если (HistoryEntry.Value.Num() > 0)
266         Записывает в OutSourceFile значение HistoryEntry.Value[0]->RepoFilename
267         Возвращает true
273 Возвращает false
```

<a id="sym-160274"></a>

## ReleaseAnyLocksForCopies

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.cpp, строка 282 · function

```
void ReleaseAnyLocksForCopies(const TArray<FString> & InFilesToCommit,const FString & InWorkingCopyRoot,const FString & InRepoRoot,const FString & InUserName)
```

AST · строки 282–324

```
285 Объявляет — TArray<FSubversionSourceControlState> States;
287 Объявляет — TArray<FXmlFile> ResultsXml;
288 Объявляет — TArray<FString> ErrorMessages;
290 Объявляет — TArray<FString> StatusParameters;
291 Вызывает StatusParameters.Add(TEXT("--verbose"))
292 Вызывает StatusParameters.Add(TEXT("--show-updates"))
294 Вызывает SubversionSourceControlUtils::RunCommand(TEXT("status"), InFilesToCommit, StatusParameters, ResultsXml, ErrorMessages, InUserName)
295 Вызывает SubversionSourceControlUtils::ParseStatusResults(ResultsXml, ErrorMessages, InUserName, InWorkingCopyRoot, States)
300 Объявляет — TArray<FString> FilesToUnlock;
301 Перебор — for(const auto& State : States)
303   Если (State.bCopied)
305     Объявляет — FString SourceRepoFileForCopy;
306     Если (FindSourceRepoFileForCopy(State.GetFilename(), InUserName, SourceRepoFileForCopy))
308       Записывает в SourceRepoFileForCopy значение InRepoRoot / SourceRepoFileForCopy
309       Вызывает FilesToUnlock.Add(SourceRepoFileForCopy)
314 Если (FilesToUnlock.Num() > 0)
316   Вызывает UE_LOGF(LogSourceControl, Log, "Unlocking %d files that were copied before commit", FilesToUnlock.Num())
318   Объявляет — TArray<FString> Results;
319   Объявляет — TArray<FString> ErrorMessages;
321   Вызывает SubversionSourceControlUtils::RunCommand(TEXT("unlock"), FilesToUnlock, TArray<FString>(), Results, ErrorMessages, InUserName)
```

<a id="sym-160275"></a>

## FSubversionCheckInWorker::Execute

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.cpp, строка 326 · function

```
bool FSubversionCheckInWorker::Execute(FSubversionSourceControlCommand & InCommand)
```

AST · строки 326–399

```
328 Вызывает check(InCommand.Operation->GetName() == GetName())
329 Объявляет — TSharedRef<FCheckIn, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FCheckIn>(InCommand.Operation);
332 Объявляет — FSVNScopedTempFile DescriptionFile(Operation->GetDescription());
333 Если (DescriptionFile.GetFilename().Len() > 0)
335   Объявляет — TArray<FString> Parameters;
336   Объявляет — FString DescriptionFilename = DescriptionFile.GetFilename();
338   Вызывает SubversionSourceControlUtils::QuoteFilename(DescriptionFilename)
339   Вызывает Parameters.Add(FString(TEXT("--file ")) + DescriptionFilename)
340   Вызывает Parameters.Add(TEXT("--encoding utf-8"))
343   Объявляет — TArray<FString> FilesToCommit = InCommand.Files;
344   Вызывает AddDirectoriesToCommit(InCommand, FilesToCommit)
347   Объявляет — FString Targets;
348   Цикл — for(auto It(FilesToCommit.CreateConstIterator()); It; It++)
350     Обновляет Targets операцией += с *It + LINE_TERMINATOR
353   Объявляет — FSVNScopedTempFile TargetsFile(Targets);
354   Если (TargetsFile.GetFilename().Len() > 0)
357     Вызывает ReleaseAnyLocksForCopies(InCommand.Files, InCommand.WorkingCopyRoot, InCommand.RepositoryRoot, InCommand.UserName)
359     Объявляет — FString TargetsFilename = TargetsFile.GetFilename();
361     Вызывает SubversionSourceControlUtils::QuoteFilename(TargetsFilename)
362     Вызывает Parameters.Add(FString(TEXT("--targets ")) + TargetsFilename)
364     Записывает в InCommand.bCommandSuccessful значение SubversionSourceControlUtils::RunAtomicCommand(TEXT("commit"), TArray<FString>(), Parameters, InCommand.InfoMessages, InCommand.ErrorMessages, InCommand.UserName)
365     Если (InCommand.bCommandSuccessful)
368       Объявляет — FSubversionSourceControlModule& SubversionSourceControl = FModuleManager::GetModuleChecked<FSubversionSourceControlModule>("SubversionSourceControl");
369       Объявляет — FSubversionSourceControlProvider& Provider = SubversionSourceControl.GetProvider();
371       Объявляет — TArray<TSharedRef<ISourceControlState, ESPMode::ThreadSafe>> States;
372       Вызывает Provider.GetState(InCommand.Files, States, EStateCacheUsage::Use)
373       Перебор — for (const auto& State : States)
375         Если (State->IsDeleted())
377           Вызывает Provider.RemoveFileFromCache(State->GetFilename())
381       Вызывает StaticCastSharedRef<FCheckIn>(InCommand.Operation)->SetSuccessMessage(ParseCommitResults(InCommand.InfoMessages))
389 Объявляет — TArray<FXmlFile> ResultsXml;
390 Объявляет — TArray<FString> StatusParameters;
391 Вызывает StatusParameters.Add(TEXT("--verbose"))
392 Вызывает StatusParameters.Add(TEXT("--show-updates"))
394 Обновляет InCommand.bCommandSuccessful операцией &= с SubversionSourceControlUtils::RunCommand(TEXT("status"), InCommand.Files, StatusParameters, ResultsXml, InCommand.ErrorMessages, InCommand.UserName)
395 Вызывает SubversionSourceControlUtils::ParseStatusResults(ResultsXml, InCommand.ErrorMessages, InCommand.UserName, InCommand.WorkingCopyRoot, OutStates)
398 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-160276"></a>

## FSubversionCheckInWorker::UpdateStates

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.cpp, строка 401 · function

```
bool FSubversionCheckInWorker::UpdateStates() const
```

Возвращает результат SubversionSourceControlUtils::UpdateCachedStates с аргументами OutStates. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 401–404

```
403 Возвращает SubversionSourceControlUtils::UpdateCachedStates(OutStates)
```

<a id="sym-160277"></a>

## FSubversionMarkForAddWorker::GetName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.cpp, строка 406 · function

```
FName FSubversionMarkForAddWorker::GetName() const
```

AST · строки 406–409

```
408 Возвращает "MarkForAdd"
```

<a id="sym-160278"></a>

## FSubversionMarkForAddWorker::Execute

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.cpp, строка 411 · function

```
bool FSubversionMarkForAddWorker::Execute(FSubversionSourceControlCommand & InCommand)
```

AST · строки 411–432

```
413 Объявляет — TArray<FString> Parameters;
415 Вызывает Parameters.Add(TEXT("--force"))
417 Вызывает Parameters.Add(TEXT("--parents"))
419 Записывает в InCommand.bCommandSuccessful значение SubversionSourceControlUtils::RunCommand(TEXT("add"), InCommand.Files, Parameters, InCommand.InfoMessages, InCommand.ErrorMessages, InCommand.UserName)
423 Объявляет — TArray<FXmlFile> ResultsXml;
424 Объявляет — TArray<FString> StatusParameters;
425 Вызывает StatusParameters.Add(TEXT("--verbose"))
427 Обновляет InCommand.bCommandSuccessful операцией &= с SubversionSourceControlUtils::RunCommand(TEXT("status"), InCommand.Files, StatusParameters, ResultsXml, InCommand.ErrorMessages, InCommand.UserName)
428 Вызывает SubversionSourceControlUtils::ParseStatusResults(ResultsXml, InCommand.ErrorMessages, InCommand.UserName, InCommand.WorkingCopyRoot, OutStates)
431 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-160279"></a>

## FSubversionMarkForAddWorker::UpdateStates

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.cpp, строка 434 · function

```
bool FSubversionMarkForAddWorker::UpdateStates() const
```

Возвращает результат SubversionSourceControlUtils::UpdateCachedStates с аргументами OutStates. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 434–437

```
436 Возвращает SubversionSourceControlUtils::UpdateCachedStates(OutStates)
```

<a id="sym-160280"></a>

## FSubversionDeleteWorker::GetName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.cpp, строка 439 · function

```
FName FSubversionDeleteWorker::GetName() const
```

AST · строки 439–442

```
441 Возвращает "Delete"
```

<a id="sym-160281"></a>

## FSubversionDeleteWorker::Execute

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.cpp, строка 444 · function

```
bool FSubversionDeleteWorker::Execute(FSubversionSourceControlCommand & InCommand)
```

AST · строки 444–461

```
446 Объявляет — TArray<FString> Parameters;
448 Записывает в InCommand.bCommandSuccessful значение SubversionSourceControlUtils::RunCommand(TEXT("delete"), InCommand.Files, Parameters, InCommand.InfoMessages, InCommand.ErrorMessages, InCommand.UserName)
452 Объявляет — TArray<FXmlFile> ResultsXml;
453 Объявляет — TArray<FString> StatusParameters;
454 Вызывает StatusParameters.Add(TEXT("--verbose"))
456 Обновляет InCommand.bCommandSuccessful операцией &= с SubversionSourceControlUtils::RunCommand(TEXT("status"), InCommand.Files, StatusParameters, ResultsXml, InCommand.ErrorMessages, InCommand.UserName)
457 Вызывает SubversionSourceControlUtils::ParseStatusResults(ResultsXml, InCommand.ErrorMessages, InCommand.UserName, InCommand.WorkingCopyRoot, OutStates)
460 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-160282"></a>

## FSubversionDeleteWorker::UpdateStates

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.cpp, строка 463 · function

```
bool FSubversionDeleteWorker::UpdateStates() const
```

Возвращает результат SubversionSourceControlUtils::UpdateCachedStates с аргументами OutStates. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 463–466

```
465 Возвращает SubversionSourceControlUtils::UpdateCachedStates(OutStates)
```

<a id="sym-160283"></a>

## FSubversionRevertWorker::GetName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.cpp, строка 468 · function

```
FName FSubversionRevertWorker::GetName() const
```

AST · строки 468–471

```
470 Возвращает "Revert"
```

<a id="sym-160284"></a>

## FSubversionRevertWorker::Execute

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.cpp, строка 473 · function

```
bool FSubversionRevertWorker::Execute(FSubversionSourceControlCommand & InCommand)
```

AST · строки 473–499

```
477 Объявляет — TArray<FString> Parameters;
478 Записывает в InCommand.bCommandSuccessful значение SubversionSourceControlUtils::RunCommand(TEXT("revert"), InCommand.Files, Parameters, InCommand.InfoMessages, InCommand.ErrorMessages, InCommand.UserName)
483 Объявляет — TArray<FString> Parameters;
484 Обновляет InCommand.bCommandSuccessful операцией &= с SubversionSourceControlUtils::RunCommand(TEXT("unlock"), InCommand.Files, Parameters, InCommand.InfoMessages, InCommand.ErrorMessages, InCommand.UserName)
489 Объявляет — TArray<FXmlFile> ResultsXml;
490 Объявляет — TArray<FString> StatusParameters;
491 Вызывает StatusParameters.Add(TEXT("--verbose"))
492 Вызывает StatusParameters.Add(TEXT("--show-updates"))
494 Обновляет InCommand.bCommandSuccessful операцией &= с SubversionSourceControlUtils::RunCommand(TEXT("status"), InCommand.Files, StatusParameters, ResultsXml, InCommand.ErrorMessages, InCommand.UserName)
495 Вызывает SubversionSourceControlUtils::ParseStatusResults(ResultsXml, InCommand.ErrorMessages, InCommand.UserName, InCommand.WorkingCopyRoot, OutStates)
498 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-160285"></a>

## FSubversionRevertWorker::UpdateStates

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.cpp, строка 501 · function

```
bool FSubversionRevertWorker::UpdateStates() const
```

Возвращает результат SubversionSourceControlUtils::UpdateCachedStates с аргументами OutStates. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 501–504

```
503 Возвращает SubversionSourceControlUtils::UpdateCachedStates(OutStates)
```

<a id="sym-160286"></a>

## FSubversionSyncWorker::GetName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.cpp, строка 506 · function

```
FName FSubversionSyncWorker::GetName() const
```

AST · строки 506–509

```
508 Возвращает "Sync"
```

<a id="sym-160287"></a>

## FSubversionSyncWorker::Execute

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.cpp, строка 511 · function

```
bool FSubversionSyncWorker::Execute(FSubversionSourceControlCommand & InCommand)
```

AST · строки 511–536

```
513 Объявляет — TSharedRef<FSync, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FSync>(InCommand.Operation);
515 Объявляет — FString Command = TEXT("update");
517 Если (!Operation->GetRevision().IsEmpty())
519   Обновляет Command операцией += с FString::Printf(TEXT(" -r %s"), *Operation->GetRevision())
522 Записывает в InCommand.bCommandSuccessful значение SubversionSourceControlUtils::RunCommand(TEXT("update"), InCommand.Files, TArray<FString>(), InCommand.InfoMessages, InCommand.ErrorMessages, InCommand.UserName)
526 Объявляет — TArray<FXmlFile> ResultsXml;
527 Объявляет — TArray<FString> StatusParameters;
528 Вызывает StatusParameters.Add(TEXT("--verbose"))
529 Вызывает StatusParameters.Add(TEXT("--show-updates"))
531 Обновляет InCommand.bCommandSuccessful операцией &= с SubversionSourceControlUtils::RunCommand(TEXT("status"), InCommand.Files, StatusParameters, ResultsXml, InCommand.ErrorMessages, InCommand.UserName)
532 Вызывает SubversionSourceControlUtils::ParseStatusResults(ResultsXml, InCommand.ErrorMessages, InCommand.UserName, InCommand.WorkingCopyRoot, OutStates)
535 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-160288"></a>

## FSubversionSyncWorker::UpdateStates

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.cpp, строка 538 · function

```
bool FSubversionSyncWorker::UpdateStates() const
```

Возвращает результат SubversionSourceControlUtils::UpdateCachedStates с аргументами OutStates. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 538–541

```
540 Возвращает SubversionSourceControlUtils::UpdateCachedStates(OutStates)
```

<a id="sym-160289"></a>

## FSubversionUpdateStatusWorker::GetName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.cpp, строка 543 · function

```
FName FSubversionUpdateStatusWorker::GetName() const
```

AST · строки 543–546

```
545 Возвращает "UpdateStatus"
```

<a id="sym-160290"></a>

## FSubversionUpdateStatusWorker::Execute

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.cpp, строка 548 · function

```
bool FSubversionUpdateStatusWorker::Execute(FSubversionSourceControlCommand & InCommand)
```

AST · строки 548–641

```
551 Вызывает check(InCommand.Operation->GetName() == GetName())
552 Объявляет — TSharedRef<FUpdateStatus, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FUpdateStatus>(InCommand.Operation);
554 Если (InCommand.Files.Num() > 0)
556   Объявляет — TArray<FXmlFile> ResultsXml;
557   Объявляет — TArray<FString> Parameters;
558   Вызывает Parameters.Add(TEXT("--show-updates"))
559   Вызывает Parameters.Add(TEXT("--verbose"))
561   Объявляет — TArray<FString> Files;
562   Если (Operation->ShouldCheckAllFiles() && InCommand.Files.Num() > 1)
570     Вызывает Files.Add(InCommand.WorkingCopyRoot)
572     Цикл — for(auto Iter(InCommand.Files.CreateConstIterator()); Iter; ++Iter)
574       Объявляет — FSubversionSourceControlState State(*Iter);
576       Если (State.GetFilename().StartsWith(InCommand.WorkingCopyRoot))
578         Записывает в State.WorkingCopyState значение EWorkingCopyState::NotControlled
580       Иначе
582         Записывает в State.WorkingCopyState значение EWorkingCopyState::NotAWorkingCopy
585       Вызывает OutStates.Add(State)
588   Иначе
590     Вызывает Files.Append(InCommand.Files)
593   Записывает в InCommand.bCommandSuccessful значение SubversionSourceControlUtils::RunCommand(TEXT("status"), Files, Parameters, ResultsXml, InCommand.ErrorMessages, InCommand.UserName)
594   Вызывает SubversionSourceControlUtils::ParseStatusResults(ResultsXml, InCommand.ErrorMessages, InCommand.UserName, InCommand.WorkingCopyRoot, OutStates)
595   Вызывает SubversionSourceControlUtils::RemoveRedundantErrors(InCommand, TEXT("' is not a working copy"))
597 Иначе
599   Записывает в InCommand.bCommandSuccessful значение true
602 Если (Operation->ShouldUpdateHistory())
604   Цикл — for(auto Iter(InCommand.Files.CreateConstIterator()); Iter; Iter++)
606     Объявляет — TArray<FXmlFile> ResultsXml;
607     Объявляет — TArray<FString> Parameters;
610     Вызывает Parameters.Add(TEXT("--limit 100"))
612     Вызывает Parameters.Add(TEXT("--with-all-revprops"))
614     Вызывает Parameters.Add(TEXT("--verbose"))
616     Объявляет — TArray<FString> Files;
617     Вызывает Files.Add(*Iter)
619     Обновляет InCommand.bCommandSuccessful операцией &= с SubversionSourceControlUtils::RunCommand(TEXT("log"), Files, Parameters, ResultsXml, InCommand.ErrorMessages, InCommand.UserName)
620     Вызывает SubversionSourceControlUtils::ParseLogResults(Iter->TrimQuotes(), ResultsXml, InCommand.UserName, OutHistory)
624 Если (Operation->ShouldGetOpenedOnly())
626   Объявляет — TArray<FXmlFile> ResultsXml;
627   Объявляет — TArray<FString> Parameters;
628   Вызывает Parameters.Add(TEXT("--show-updates"))
629   Вызывает Parameters.Add(TEXT("--verbose"))
631   Объявляет — TArray<FString> Files;
632   Вызывает Files.Add(FPaths::ProjectDir())
634   Обновляет InCommand.bCommandSuccessful операцией &= с SubversionSourceControlUtils::RunCommand(TEXT("status"), Files, Parameters, ResultsXml, InCommand.ErrorMessages, InCommand.UserName)
635   Вызывает SubversionSourceControlUtils::ParseStatusResults(ResultsXml, InCommand.ErrorMessages, InCommand.UserName, InCommand.WorkingCopyRoot, OutStates)
640 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-160291"></a>

## FSubversionUpdateStatusWorker::UpdateStates

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.cpp, строка 643 · function

```
bool FSubversionUpdateStatusWorker::UpdateStates() const
```

AST · строки 643–662

```
645 Объявляет — bool bUpdated = false;
647 Объявляет — FSubversionSourceControlModule& SubversionSourceControl = FModuleManager::GetModuleChecked<FSubversionSourceControlModule>( "SubversionSourceControl" );
648 Объявляет — FSubversionSourceControlProvider& Provider = SubversionSourceControl.GetProvider();
650 Обновляет bUpdated операцией |= с SubversionSourceControlUtils::UpdateCachedStates(OutStates)
653 Цикл — for(SubversionSourceControlUtils::FHistoryOutput::TConstIterator It(OutHistory); It; ++It)
655   Объявляет — TSharedRef<FSubversionSourceControlState, ESPMode::ThreadSafe> State = Provider.GetStateInternal(It.Key());
656   Записывает в State->History значение It.Value()
657   Записывает в State->TimeStamp значение FDateTime::Now()
658   Записывает в bUpdated значение true
661 Возвращает bUpdated
```

<a id="sym-160292"></a>

## FSubversionCopyWorker::GetName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.cpp, строка 664 · function

```
FName FSubversionCopyWorker::GetName() const
```

AST · строки 664–667

```
666 Возвращает "Copy"
```

<a id="sym-160293"></a>

## FSubversionCopyWorker::Execute

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.cpp, строка 669 · function

```
bool FSubversionCopyWorker::Execute(FSubversionSourceControlCommand & InCommand)
```

AST · строки 669–735

```
671 Вызывает check(InCommand.Operation->GetName() == GetName())
672 Объявляет — TSharedRef<FCopy, ESPMode::ThreadSafe> Operation = StaticCastSharedRef<FCopy>(InCommand.Operation);
674 Объявляет — FString Destination = FPaths::ConvertRelativePathToFull(Operation->GetDestination());
680 Объявляет — TArray<FString> Files;
681 Вызывает Files.Add(Destination)
683 Записывает в InCommand.bCommandSuccessful значение SubversionSourceControlUtils::RunCommand(TEXT("revert"), Files, TArray<FString>(), InCommand.InfoMessages, InCommand.ErrorMessages, InCommand.UserName)
689 Объявляет — const FString TempFileName = FPaths::CreateTempFilename(*FPaths::ProjectLogDir(), TEXT("SVN-CopyTemp"), TEXT(".uasset"));
690 Объявляет — const bool bReplace = true;
691 Объявляет — const bool bEvenIfReadOnly = true;
693 Если (InCommand.bCommandSuccessful)
695   Записывает в InCommand.bCommandSuccessful значение IFileManager::Get().Move(*TempFileName, *Destination, bReplace, bEvenIfReadOnly)
699 Если (InCommand.bCommandSuccessful)
701   Объявляет — TArray<FString> Files;
702   Вызывает Files.Append(InCommand.Files)
703   Вызывает Files.Add(Destination)
705   Объявляет — TArray<FString> Parameters;
707   Вызывает Parameters.Add(TEXT("--parents"))
709   Записывает в InCommand.bCommandSuccessful значение SubversionSourceControlUtils::RunCommand(TEXT("copy"), Files, Parameters, InCommand.InfoMessages, InCommand.ErrorMessages, InCommand.UserName)
713 Если (InCommand.bCommandSuccessful)
715   Записывает в InCommand.bCommandSuccessful значение IFileManager::Get().Move(*Destination, *TempFileName, bReplace, bEvenIfReadOnly)
720 Объявляет — TArray<FXmlFile> ResultsXml;
721 Объявляет — TArray<FString> StatusParameters;
722 Вызывает StatusParameters.Add(TEXT("--verbose"))
723 Вызывает StatusParameters.Add(TEXT("--show-updates"))
726 Объявляет — TArray<FString> StatusFiles;
727 Вызывает StatusFiles.Append(InCommand.Files)
728 Вызывает StatusFiles.Add(Destination)
730 Обновляет InCommand.bCommandSuccessful операцией &= с SubversionSourceControlUtils::RunCommand(TEXT("status"), StatusFiles, StatusParameters, ResultsXml, InCommand.ErrorMessages, InCommand.UserName)
731 Вызывает SubversionSourceControlUtils::ParseStatusResults(ResultsXml, InCommand.ErrorMessages, InCommand.UserName, InCommand.WorkingCopyRoot, OutStates)
734 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-160294"></a>

## FSubversionCopyWorker::UpdateStates

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.cpp, строка 737 · function

```
bool FSubversionCopyWorker::UpdateStates() const
```

Возвращает результат SubversionSourceControlUtils::UpdateCachedStates с аргументами OutStates. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 737–740

```
739 Возвращает SubversionSourceControlUtils::UpdateCachedStates(OutStates)
```

<a id="sym-160295"></a>

## FSubversionResolveWorker::GetName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.cpp, строка 742 · function

```
FName FSubversionResolveWorker::GetName() const
```

AST · строки 742–745

```
744 Возвращает "Resolve"
```

<a id="sym-160296"></a>

## FSubversionResolveWorker::Execute

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.cpp, строка 747 · function

```
bool FSubversionResolveWorker::Execute(class FSubversionSourceControlCommand & InCommand)
```

AST · строки 747–769

```
751 Объявляет — TArray<FString> Results;
752 Объявляет — TArray<FString> ResolveParameters;
753 Вызывает ResolveParameters.Add(TEXT("--accept mine-full"))
754 Записывает в InCommand.bCommandSuccessful значение SubversionSourceControlUtils::RunCommand(TEXT("resolve"), InCommand.Files, ResolveParameters, Results, InCommand.ErrorMessages, InCommand.UserName)
759 Объявляет — TArray<FXmlFile> ResultsXml;
760 Объявляет — TArray<FString> StatusParameters;
761 Вызывает StatusParameters.Add(TEXT("--verbose"))
762 Вызывает StatusParameters.Add(TEXT("--show-updates"))
764 Обновляет InCommand.bCommandSuccessful операцией &= с SubversionSourceControlUtils::RunCommand(TEXT("status"), InCommand.Files, StatusParameters, ResultsXml, InCommand.ErrorMessages, InCommand.UserName)
765 Вызывает SubversionSourceControlUtils::ParseStatusResults(ResultsXml, InCommand.ErrorMessages, InCommand.UserName, InCommand.WorkingCopyRoot, OutStates)
768 Возвращает InCommand.bCommandSuccessful
```

<a id="sym-160297"></a>

## FSubversionResolveWorker::UpdateStates

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.cpp, строка 771 · function

```
bool FSubversionResolveWorker::UpdateStates() const
```

Возвращает результат SubversionSourceControlUtils::UpdateCachedStates с аргументами OutStates. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 771–774

```
773 Возвращает SubversionSourceControlUtils::UpdateCachedStates(OutStates)
```

<a id="sym-160298"></a>

## FSubversionConnectWorker::~FSubversionConnectWorker

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 12 · function

```
FSubversionConnectWorker::~FSubversionConnectWorker()
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-160299"></a>

## FSubversionConnectWorker::GetName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 14 · prototype

```
FName FSubversionConnectWorker::GetName() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160263)

Комментарий исходника

```
ISubversionSourceControlWorker interface
```

<a id="sym-160300"></a>

## FSubversionConnectWorker::Execute

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 15 · prototype

```
bool FSubversionConnectWorker::Execute(class FSubversionSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0161.md#sym-160264)

<a id="sym-160301"></a>

## FSubversionConnectWorker::UpdateStates

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 16 · prototype

```
bool FSubversionConnectWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160265)

<a id="sym-160302"></a>

## FSubversionCheckOutWorker::~FSubversionCheckOutWorker

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 29 · function

```
FSubversionCheckOutWorker::~FSubversionCheckOutWorker()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-160303"></a>

## FSubversionCheckOutWorker::GetName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 31 · prototype

```
FName FSubversionCheckOutWorker::GetName() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160266)

Комментарий исходника

```
ISubversionSourceControlWorker interface
```

<a id="sym-160304"></a>

## FSubversionCheckOutWorker::Execute

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 32 · prototype

```
bool FSubversionCheckOutWorker::Execute(class FSubversionSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0161.md#sym-160267)

<a id="sym-160305"></a>

## FSubversionCheckOutWorker::UpdateStates

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 33 · prototype

```
bool FSubversionCheckOutWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160268)

<a id="sym-160306"></a>

## FSubversionCheckInWorker::~FSubversionCheckInWorker

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 43 · function

```
FSubversionCheckInWorker::~FSubversionCheckInWorker()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-160307"></a>

## FSubversionCheckInWorker::GetName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 45 · prototype

```
FName FSubversionCheckInWorker::GetName() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160269)

Комментарий исходника

```
ISubversionSourceControlWorker interface
```

<a id="sym-160308"></a>

## FSubversionCheckInWorker::Execute

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 46 · prototype

```
bool FSubversionCheckInWorker::Execute(class FSubversionSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0161.md#sym-160275)

<a id="sym-160309"></a>

## FSubversionCheckInWorker::UpdateStates

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 47 · prototype

```
bool FSubversionCheckInWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160276)

<a id="sym-160310"></a>

## FSubversionMarkForAddWorker::~FSubversionMarkForAddWorker

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 57 · function

```
FSubversionMarkForAddWorker::~FSubversionMarkForAddWorker()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-160311"></a>

## FSubversionMarkForAddWorker::GetName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 59 · prototype

```
FName FSubversionMarkForAddWorker::GetName() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160277)

Комментарий исходника

```
ISubversionSourceControlWorker interface
```

<a id="sym-160312"></a>

## FSubversionMarkForAddWorker::Execute

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 60 · prototype

```
bool FSubversionMarkForAddWorker::Execute(class FSubversionSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0161.md#sym-160278)

<a id="sym-160313"></a>

## FSubversionMarkForAddWorker::UpdateStates

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 61 · prototype

```
bool FSubversionMarkForAddWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160279)

<a id="sym-160314"></a>

## FSubversionDeleteWorker::~FSubversionDeleteWorker

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 71 · function

```
FSubversionDeleteWorker::~FSubversionDeleteWorker()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-160315"></a>

## FSubversionDeleteWorker::GetName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 73 · prototype

```
FName FSubversionDeleteWorker::GetName() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160280)

Комментарий исходника

```
ISubversionSourceControlWorker interface
```

<a id="sym-160316"></a>

## FSubversionDeleteWorker::Execute

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 74 · prototype

```
bool FSubversionDeleteWorker::Execute(class FSubversionSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0161.md#sym-160281)

<a id="sym-160317"></a>

## FSubversionDeleteWorker::UpdateStates

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 75 · prototype

```
bool FSubversionDeleteWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160282)

<a id="sym-160318"></a>

## FSubversionRevertWorker::~FSubversionRevertWorker

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 85 · function

```
FSubversionRevertWorker::~FSubversionRevertWorker()
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-160319"></a>

## FSubversionRevertWorker::GetName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 87 · prototype

```
FName FSubversionRevertWorker::GetName() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160283)

Комментарий исходника

```
ISubversionSourceControlWorker interface
```

<a id="sym-160320"></a>

## FSubversionRevertWorker::Execute

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 88 · prototype

```
bool FSubversionRevertWorker::Execute(class FSubversionSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0161.md#sym-160284)

<a id="sym-160321"></a>

## FSubversionRevertWorker::UpdateStates

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 89 · prototype

```
bool FSubversionRevertWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160285)

<a id="sym-160322"></a>

## FSubversionSyncWorker::~FSubversionSyncWorker

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 99 · function

```
FSubversionSyncWorker::~FSubversionSyncWorker()
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-160323"></a>

## FSubversionSyncWorker::GetName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 101 · prototype

```
FName FSubversionSyncWorker::GetName() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160286)

Комментарий исходника

```
ISubversionSourceControlWorker interface
```

<a id="sym-160324"></a>

## FSubversionSyncWorker::Execute

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 102 · prototype

```
bool FSubversionSyncWorker::Execute(class FSubversionSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0161.md#sym-160287)

<a id="sym-160325"></a>

## FSubversionSyncWorker::UpdateStates

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 103 · prototype

```
bool FSubversionSyncWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160288)

<a id="sym-160326"></a>

## FSubversionUpdateStatusWorker::~FSubversionUpdateStatusWorker

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 113 · function

```
FSubversionUpdateStatusWorker::~FSubversionUpdateStatusWorker()
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-160327"></a>

## FSubversionUpdateStatusWorker::GetName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 115 · prototype

```
FName FSubversionUpdateStatusWorker::GetName() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160289)

Комментарий исходника

```
ISubversionSourceControlWorker interface
```

<a id="sym-160328"></a>

## FSubversionUpdateStatusWorker::Execute

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 116 · prototype

```
bool FSubversionUpdateStatusWorker::Execute(class FSubversionSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0161.md#sym-160290)

<a id="sym-160329"></a>

## FSubversionUpdateStatusWorker::UpdateStates

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 117 · prototype

```
bool FSubversionUpdateStatusWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160291)

<a id="sym-160330"></a>

## FSubversionCopyWorker::~FSubversionCopyWorker

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 130 · function

```
FSubversionCopyWorker::~FSubversionCopyWorker()
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-160331"></a>

## FSubversionCopyWorker::GetName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 132 · prototype

```
FName FSubversionCopyWorker::GetName() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160292)

Комментарий исходника

```
ISubversionSourceControlWorker interface
```

<a id="sym-160332"></a>

## FSubversionCopyWorker::Execute

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 133 · prototype

```
bool FSubversionCopyWorker::Execute(class FSubversionSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0161.md#sym-160293)

<a id="sym-160333"></a>

## FSubversionCopyWorker::UpdateStates

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 134 · prototype

```
bool FSubversionCopyWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160294)

<a id="sym-160334"></a>

## FSubversionResolveWorker::~FSubversionResolveWorker

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 144 · function

```
FSubversionResolveWorker::~FSubversionResolveWorker()
```

AST · строки 144–144

```
144 Пустое тело функции.
```

<a id="sym-160335"></a>

## FSubversionResolveWorker::GetName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 145 · prototype

```
FName FSubversionResolveWorker::GetName() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160295)

<a id="sym-160336"></a>

## FSubversionResolveWorker::Execute

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 146 · prototype

```
bool FSubversionResolveWorker::Execute(class FSubversionSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0161.md#sym-160296)

<a id="sym-160337"></a>

## FSubversionResolveWorker::UpdateStates

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlOperations.h, строка 147 · prototype

```
bool FSubversionResolveWorker::UpdateStates() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160297)

<a id="sym-160338"></a>

## FSubversionSourceControlProvider::Init

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 26 · function

```
void FSubversionSourceControlProvider::Init(bool bForceConnection)
```

Передаёт управление ParseCommandLineSettings с аргументами bForceConnection. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает ParseCommandLineSettings(bForceConnection)
```

<a id="sym-160339"></a>

## FSubversionSourceControlProvider::Close

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 31 · function

```
void FSubversionSourceControlProvider::Close()
```

Передаёт управление StateCache.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–35

```
34 Вызывает StateCache.Empty()
```

<a id="sym-160340"></a>

## FSubversionSourceControlProvider::GetStateInternal

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 37 · function

```
TSharedRef<FSubversionSourceControlState,ESPMode::ThreadSafe> FSubversionSourceControlProvider::GetStateInternal(const FString & Filename)
```

AST · строки 37–52

```
39 Объявляет — TSharedRef<FSubversionSourceControlState, ESPMode::ThreadSafe>* State = StateCache.Find(Filename);
40 Если (State != NULL)
43   Возвращает (*State)
45 Иначе
48   Объявляет — TSharedRef<FSubversionSourceControlState, ESPMode::ThreadSafe> NewState = MakeShareable( new FSubversionSourceControlState(Filename) );
49   Вызывает StateCache.Add(Filename, NewState)
50   Возвращает NewState
```

<a id="sym-160341"></a>

## FSubversionSourceControlProvider::RemoveFileFromCache

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 54 · function

```
bool FSubversionSourceControlProvider::RemoveFileFromCache(const FString & Filename)
```

AST · строки 54–57

```
56 Возвращает StateCache.Remove(Filename) > 0
```

<a id="sym-160342"></a>

## FSubversionSourceControlProvider::GetStatusText

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 59 · function

```
FText FSubversionSourceControlProvider::GetStatusText() const
```

AST · строки 59–67

```
61 Объявляет — FFormatNamedArguments Args;
62 Вызывает Args.Add( TEXT("IsEnabled"), IsEnabled() ? LOCTEXT("Yes", "Yes") : LOCTEXT("No", "No") )
63 Вызывает Args.Add( TEXT("RepositoryName"), FText::FromString( GetRepositoryName() ) )
64 Вызывает Args.Add( TEXT("UserName"), FText::FromString( GetUserName() ) )
66 Возвращает FText::Format( NSLOCTEXT("Status", "Provider: Subversion\nEnabledLabel", "Enabled: {IsEnabled}\nRepository: {RepositoryName}\nUser name: {UserName}"), Args )
```

<a id="sym-160343"></a>

## FSubversionSourceControlProvider::GetStatus

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 69 · function

```
TMap<ISourceControlProvider::EStatus,FString> FSubversionSourceControlProvider::GetStatus() const
```

AST · строки 69–77

```
71 Объявляет — TMap<EStatus, FString> Result;
72 Вызывает Result.Add(EStatus::Enabled, IsEnabled() ? TEXT("Yes") : TEXT("No") )
73 Вызывает Result.Add(EStatus::Connected, (IsEnabled() && IsAvailable()) ? TEXT("Yes") : TEXT("No") )
74 Вызывает Result.Add(EStatus::Repository, GetRepositoryName())
75 Вызывает Result.Add(EStatus::User, GetUserName())
76 Возвращает Result
```

<a id="sym-160344"></a>

## FSubversionSourceControlProvider::IsEnabled

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 79 · function

```
bool FSubversionSourceControlProvider::IsEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 79–82

```
81 Возвращает true
```

<a id="sym-160345"></a>

## FSubversionSourceControlProvider::IsAvailable

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 84 · function

```
bool FSubversionSourceControlProvider::IsAvailable() const
```

Возвращает результат применения оператора ! к bWorkingOffline.

AST · строки 84–88

```
87 Возвращает !bWorkingOffline
```

<a id="sym-160346"></a>

## FSubversionSourceControlProvider::GetName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 90 · function

```
const FName & FSubversionSourceControlProvider::GetName(void) const
```

Границы Ctags · строки 90–93

```
92 Возвращает ProviderName
```

<a id="sym-160347"></a>

## FSubversionSourceControlProvider::GetState

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 95 · function

```
ECommandResult::Type FSubversionSourceControlProvider::GetState(const TArray<FString> & InFiles,TArray<TSharedRef<ISourceControlState,ESPMode::ThreadSafe>> & OutState,EStateCacheUsage::Type InStateCacheUsage)
```

AST · строки 95–127

```
97 Если (!IsEnabled())
99   Возвращает ECommandResult::Failed
102 Объявляет — TArray<FString> AbsoluteFiles = SourceControlHelpers::AbsoluteFilenames(InFiles);
104 Если (InStateCacheUsage == EStateCacheUsage::ForceUpdate)
106   Вызывает Execute(ISourceControlOperation::Create<FUpdateStatus>(), AbsoluteFiles)
109 Цикл — for( TArray<FString>::TConstIterator It(AbsoluteFiles); It; It++)
111   Объявляет — TSharedRef<FSubversionSourceControlState, ESPMode::ThreadSafe>* State = StateCache.Find(*It);
112   Если (State != NULL)
115     Вызывает OutState.Add(*State)
117   Иначе
120     Объявляет — TSharedRef<FSubversionSourceControlState, ESPMode::ThreadSafe> NewState = MakeShareable( new FSubversionSourceControlState(*It) );
121     Вызывает StateCache.Add(*It, NewState)
122     Вызывает OutState.Add(NewState)
126 Возвращает ECommandResult::Succeeded
```

<a id="sym-160348"></a>

## FSubversionSourceControlProvider::GetState

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 129 · function

```
ECommandResult::Type FSubversionSourceControlProvider::GetState(const TArray<FSourceControlChangelistRef> & InChangelists,TArray<FSourceControlChangelistStateRef> & OutState,EStateCacheUsage::Type InStateCacheUsage)
```

AST · строки 129–132

```
131 Возвращает ECommandResult::Failed
```

<a id="sym-160349"></a>

## FSubversionSourceControlProvider::GetCachedStateByPredicate

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 134 · function

```
TArray<FSourceControlStateRef> FSubversionSourceControlProvider::GetCachedStateByPredicate(TFunctionRef<bool (const FSourceControlStateRef &)> Predicate) const
```

AST · строки 134–146

```
136 Объявляет — TArray<FSourceControlStateRef> Result;
137 Перебор — for (const auto& CacheItem : StateCache)
139   Объявляет — FSourceControlStateRef State = CacheItem.Value;
140   Если (Predicate(State))
142     Вызывает Result.Add(State)
145 Возвращает Result
```

<a id="sym-160350"></a>

## FSubversionSourceControlProvider::RegisterSourceControlStateChanged_Handle

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 148 · function

```
FDelegateHandle FSubversionSourceControlProvider::RegisterSourceControlStateChanged_Handle(const FSourceControlStateChanged::FDelegate & SourceControlStateChanged)
```

Возвращает результат OnSourceControlStateChanged.Add с аргументами  SourceControlStateChanged . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает OnSourceControlStateChanged.Add( SourceControlStateChanged )
```

<a id="sym-160351"></a>

## FSubversionSourceControlProvider::UnregisterSourceControlStateChanged_Handle

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 153 · function

```
void FSubversionSourceControlProvider::UnregisterSourceControlStateChanged_Handle(FDelegateHandle Handle)
```

Передаёт управление OnSourceControlStateChanged.Remove с аргументами  Handle . Сам вызов записан как отдельная инструкция.

AST · строки 153–156

```
155 Вызывает OnSourceControlStateChanged.Remove( Handle )
```

<a id="sym-160352"></a>

## FSubversionSourceControlProvider::Execute

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 158 · function

```
ECommandResult::Type FSubversionSourceControlProvider::Execute(const FSourceControlOperationRef & InOperation,FSourceControlChangelistPtr InChangelist,const TArray<FString> & InFiles,EConcurrency::Type InConcurrency,const FSourceControlOperationComplete & InOperationCompleteDelegate)
```

AST · строки 158–208

```
160 Если (!IsEnabled())
163   Вызывает InOperationCompleteDelegate.ExecuteIfBound(InOperation, ECommandResult::Failed)
164   Возвращает ECommandResult::Failed
167 Если (!SubversionSourceControlUtils::CheckFilenames(InFiles))
169   Вызывает InOperation->AddErrorMessge(LOCTEXT("UnsupportedSubvFile", "Filename with wildcards is not supported by Subversion"))
170   Вызывает InOperationCompleteDelegate.ExecuteIfBound(InOperation, ECommandResult::Failed)
171   Возвращает ECommandResult::Failed
174 Объявляет — TArray<FString> AbsoluteFiles = SourceControlHelpers::AbsoluteFilenames(InFiles);
177 Объявляет — TSharedPtr<ISubversionSourceControlWorker, ESPMode::ThreadSafe> Worker = CreateWorker(InOperation->GetName());
178 Если (!Worker.IsValid())
181   Объявляет — FFormatNamedArguments Arguments;
182   Вызывает Arguments.Add( TEXT("OperationName"), FText::FromName(InOperation->GetName()) )
183   Вызывает Arguments.Add( TEXT("ProviderName"), FText::FromName(GetName()) )
184   Объявляет — FText Message(FText::Format(LOCTEXT("UnsupportedOperation", "Operation '{OperationName}' not supported by revision control provider '{ProviderName}'"), Arguments));
185   Вызывает FMessageLog("SourceControl").Error(Message)
186   Вызывает InOperation->AddErrorMessge(Message)
187   Вызывает InOperationCompleteDelegate.ExecuteIfBound(InOperation, ECommandResult::Failed)
188   Возвращает ECommandResult::Failed
192 Если (InConcurrency == EConcurrency::Synchronous)
194   Объявляет — FSubversionSourceControlCommand* Command = new FSubversionSourceControlCommand(InOperation, Worker.ToSharedRef());
195   Записывает в Command->bAutoDelete значение false
196   Записывает в Command->Files значение AbsoluteFiles
197   Записывает в Command->OperationCompleteDelegate значение InOperationCompleteDelegate
198   Возвращает ExecuteSynchronousCommand(*Command, InOperation->GetInProgressString(), true)
200 Иначе
202   Объявляет — FSubversionSourceControlCommand* Command = new FSubversionSourceControlCommand(InOperation, Worker.ToSharedRef());
203   Записывает в Command->bAutoDelete значение true
204   Записывает в Command->Files значение AbsoluteFiles
205   Записывает в Command->OperationCompleteDelegate значение InOperationCompleteDelegate
206   Возвращает IssueCommand(*Command, false)
```

<a id="sym-160353"></a>

## FSubversionSourceControlProvider::CanExecuteOperation

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 210 · function

```
bool FSubversionSourceControlProvider::CanExecuteOperation(const FSourceControlOperationRef & InOperation) const
```

AST · строки 210–213

```
212 Возвращает WorkersMap.Find(InOperation->GetName()) != nullptr
```

<a id="sym-160354"></a>

## FSubversionSourceControlProvider::CanCancelOperation

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 215 · function

```
bool FSubversionSourceControlProvider::CanCancelOperation(const FSourceControlOperationRef & InOperation) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 215–218

```
217 Возвращает false
```

<a id="sym-160355"></a>

## FSubversionSourceControlProvider::CancelOperation

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 220 · function

```
void FSubversionSourceControlProvider::CancelOperation(const FSourceControlOperationRef & InOperation)
```

AST · строки 220–222

```
221 Пустое тело функции.
```

<a id="sym-160356"></a>

## FSubversionSourceControlProvider::UsesLocalReadOnlyState

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 224 · function

```
bool FSubversionSourceControlProvider::UsesLocalReadOnlyState() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 224–227

```
226 Возвращает false
```

<a id="sym-160357"></a>

## FSubversionSourceControlProvider::UsesChangelists

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 229 · function

```
bool FSubversionSourceControlProvider::UsesChangelists() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 229–232

```
231 Возвращает false
```

<a id="sym-160358"></a>

## FSubversionSourceControlProvider::UsesUncontrolledChangelists

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 234 · function

```
bool FSubversionSourceControlProvider::UsesUncontrolledChangelists() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 234–237

```
236 Возвращает true
```

<a id="sym-160359"></a>

## FSubversionSourceControlProvider::UsesCheckout

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 239 · function

```
bool FSubversionSourceControlProvider::UsesCheckout() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 239–242

```
241 Возвращает true
```

<a id="sym-160360"></a>

## FSubversionSourceControlProvider::UsesFileRevisions

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 244 · function

```
bool FSubversionSourceControlProvider::UsesFileRevisions() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 244–247

```
246 Возвращает true
```

<a id="sym-160361"></a>

## FSubversionSourceControlProvider::UsesSnapshots

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 249 · function

```
bool FSubversionSourceControlProvider::UsesSnapshots() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 249–252

```
251 Возвращает false
```

<a id="sym-160362"></a>

## FSubversionSourceControlProvider::UsesSoftRevertOnDelete

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 254 · function

```
bool FSubversionSourceControlProvider::UsesSoftRevertOnDelete() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 254–257

```
256 Возвращает false
```

<a id="sym-160363"></a>

## FSubversionSourceControlProvider::AllowsDiffAgainstDepot

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 259 · function

```
bool FSubversionSourceControlProvider::AllowsDiffAgainstDepot() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 259–262

```
261 Возвращает true
```

<a id="sym-160364"></a>

## FSubversionSourceControlProvider::HasChangesToSync

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 264 · function

```
TOptional<bool> FSubversionSourceControlProvider::HasChangesToSync() const
```

AST · строки 264–267

```
266 Возвращает TOptional<bool>()
```

<a id="sym-160365"></a>

## FSubversionSourceControlProvider::HasChangesToCheckIn

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 269 · function

```
TOptional<bool> FSubversionSourceControlProvider::HasChangesToCheckIn() const
```

AST · строки 269–272

```
271 Возвращает TOptional<bool>()
```

<a id="sym-160366"></a>

## FSubversionSourceControlProvider::CreateWorker

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 274 · function

```
TSharedPtr<ISubversionSourceControlWorker,ESPMode::ThreadSafe> FSubversionSourceControlProvider::CreateWorker(const FName & InOperationName) const
```

AST · строки 274–283

```
276 Объявляет — const FGetSubversionSourceControlWorker* Operation = WorkersMap.Find(InOperationName);
277 Если (Operation != NULL)
279   Возвращает Operation->Execute()
282 Возвращает NULL
```

<a id="sym-160367"></a>

## FSubversionSourceControlProvider::RegisterWorker

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 285 · function

```
void FSubversionSourceControlProvider::RegisterWorker(const FName & InName,const FGetSubversionSourceControlWorker & InDelegate)
```

Передаёт управление WorkersMap.Add с аргументами  InName, InDelegate . Сам вызов записан как отдельная инструкция.

AST · строки 285–288

```
287 Вызывает WorkersMap.Add( InName, InDelegate )
```

<a id="sym-160368"></a>

## FSubversionSourceControlProvider::ParseCommandLineSettings

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 293 · function

```
void FSubversionSourceControlProvider::ParseCommandLineSettings(bool bForceConnection)
```

AST · строки 293–323

```
295 Объявляет — ISourceControlModule& SourceControlModule = FModuleManager::LoadModuleChecked<ISourceControlModule>( "SourceControl" );
296 Объявляет — FSubversionSourceControlModule& SubversionSourceControl = FModuleManager::GetModuleChecked<FSubversionSourceControlModule>( "SubversionSourceControl" );
298 Объявляет — bool bFoundCmdLineSettings = false;
301 Объявляет — FString RepositoryName = SubversionSourceControl.AccessSettings().GetRepository();
302 Объявляет — FString UserName = SubversionSourceControl.AccessSettings().GetUserName();
303 Объявляет — FString Password;
304 Записывает в bFoundCmdLineSettings значение FParse::Value(FCommandLine::Get(), TEXT("SVNRepo="), RepositoryName)
305 Обновляет bFoundCmdLineSettings операцией |= с FParse::Value(FCommandLine::Get(), TEXT("SVNUser="), UserName)
306 Обновляет bFoundCmdLineSettings операцией |= с FParse::Value(FCommandLine::Get(), TEXT("SVNPass="), Password)
310 Если (bFoundCmdLineSettings)
312   Вызывает SubversionSourceControl.AccessSettings().SetRepository(RepositoryName)
313   Вызывает SubversionSourceControl.AccessSettings().SetUserName(UserName)
316 Если (bForceConnection && TestConnection(RepositoryName, UserName, Password))
318   Записывает в bWorkingOffline значение false
322 Вызывает SubversionSourceControl.SaveSettings()
```

<a id="sym-160369"></a>

## FSubversionSourceControlProvider::GetRepositoryName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 325 · function

```
const FString & FSubversionSourceControlProvider::GetRepositoryName() const
```

Границы Ctags · строки 325–329

```
327 Объявляет — FSubversionSourceControlModule& SubversionSourceControl = FModuleManager::GetModuleChecked<FSubversionSourceControlModule>( "SubversionSourceControl" );
328 Возвращает SubversionSourceControl.AccessSettings().GetRepository()
```

<a id="sym-160370"></a>

## FSubversionSourceControlProvider::GetUserName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 331 · function

```
const FString & FSubversionSourceControlProvider::GetUserName() const
```

Границы Ctags · строки 331–335

```
333 Объявляет — FSubversionSourceControlModule& SubversionSourceControl = FModuleManager::GetModuleChecked<FSubversionSourceControlModule>( "SubversionSourceControl" );
334 Возвращает SubversionSourceControl.AccessSettings().GetUserName()
```

<a id="sym-160371"></a>

## FSubversionSourceControlProvider::GetWorkingCopyRoot

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 337 · function

```
const FString & FSubversionSourceControlProvider::GetWorkingCopyRoot() const
```

Границы Ctags · строки 337–340

```
339 Возвращает WorkingCopyRoot
```

<a id="sym-160372"></a>

## FSubversionSourceControlProvider::SetWorkingCopyRoot

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 342 · function

```
void FSubversionSourceControlProvider::SetWorkingCopyRoot(const FString & InWorkingCopyRoot)
```

Выполняет присваивание WorkingCopyRoot из InWorkingCopyRoot. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 342–345

```
344 Записывает в WorkingCopyRoot значение InWorkingCopyRoot
```

<a id="sym-160373"></a>

## FSubversionSourceControlProvider::GetRepositoryRoot

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 347 · function

```
const FString & FSubversionSourceControlProvider::GetRepositoryRoot() const
```

Границы Ctags · строки 347–350

```
349 Возвращает RepositoryRoot
```

<a id="sym-160374"></a>

## FSubversionSourceControlProvider::SetRepositoryRoot

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 352 · function

```
void FSubversionSourceControlProvider::SetRepositoryRoot(const FString & InRepositoryRoot)
```

Выполняет присваивание RepositoryRoot из InRepositoryRoot. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 352–355

```
354 Записывает в RepositoryRoot значение InRepositoryRoot
```

<a id="sym-160375"></a>

## FSubversionSourceControlProvider::TestConnection

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 357 · function

```
bool FSubversionSourceControlProvider::TestConnection(const FString & RepositoryName,const FString & UserName,const FString & Password)
```

AST · строки 357–394

```
359 Объявляет — FMessageLog SourceControlLog("SourceControl");
363 Объявляет — TArray<FString> Files;
364 Вызывает Files.Add(FPaths::ProjectDir())
365 Объявляет — TArray<class FXmlFile> ResultsXml;
366 Объявляет — TArray<FString> Errors;
368 Объявляет — bool bResult = SubversionSourceControlUtils::RunCommand(TEXT("info"), Files, TArray<FString>(), ResultsXml, Errors, UserName, Password);
369 Если (bResult)
371   Вызывает SubversionSourceControlUtils::ParseInfoResults(ResultsXml, WorkingCopyRoot, RepositoryRoot)
375 Цикл — for(TArray<FString>::TConstIterator It = Errors.CreateConstIterator(); It; It++)
377   Вызывает SourceControlLog.Warning(FText::FromString(*It))
380 Если (bResult)
382   Объявляет — FFormatNamedArguments Arguments;
383   Вызывает Arguments.Add( TEXT("RepositoryName"), FText::FromString(RepositoryName) )
384   Вызывает SourceControlLog.Info(FText::Format(LOCTEXT("ConnectionSuccess", "Successfully connected to repository {RepositoryName}"), Arguments))
386 Иначе
388   Объявляет — FFormatNamedArguments Arguments;
389   Вызывает Arguments.Add( TEXT("RepositoryName"), FText::FromString(RepositoryName) )
390   Вызывает SourceControlLog.Warning(FText::Format(LOCTEXT("ConnectionFailed", "Failed to connect to repository {RepositoryName}"), Arguments))
393 Возвращает bResult
```

<a id="sym-160376"></a>

## FSubversionSourceControlProvider::OutputCommandMessages

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 396 · function

```
void FSubversionSourceControlProvider::OutputCommandMessages(const FSubversionSourceControlCommand & InCommand) const
```

AST · строки 396–409

```
398 Объявляет — FMessageLog SourceControlLog("SourceControl");
400 Цикл — for (int32 ErrorIndex = 0; ErrorIndex < InCommand.ErrorMessages.Num(); ++ErrorIndex)
402   Вызывает SourceControlLog.Error(FText::FromString(InCommand.ErrorMessages[ErrorIndex]))
405 Цикл — for (int32 InfoIndex = 0; InfoIndex < InCommand.InfoMessages.Num(); ++InfoIndex)
407   Вызывает SourceControlLog.Info(FText::FromString(InCommand.InfoMessages[InfoIndex]))
```

<a id="sym-160377"></a>

## FSubversionSourceControlProvider::Tick

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 411 · function

```
void FSubversionSourceControlProvider::Tick()
```

AST · строки 411–450

```
413 Объявляет — bool bStatesUpdated = false;
414 Цикл — for (int32 CommandIndex = 0; CommandIndex < CommandQueue.Num(); ++CommandIndex)
416   Объявляет — FSubversionSourceControlCommand& Command = *CommandQueue[CommandIndex];
417   Если (Command.bExecuteProcessed)
420     Вызывает CommandQueue.RemoveAt(CommandIndex)
423     Обновляет bStatesUpdated операцией |= с Command.Worker->UpdateStates()
426     Вызывает UpdateConnectionState(Command)
429     Вызывает OutputCommandMessages(Command)
431     Вызывает Command.ReturnResults()
434     Если (Command.bAutoDelete)
437       Операция — delete &Command
442     Выходит из ближайшего цикла или switch — break;
446 Если (bStatesUpdated)
448   Вызывает OnSourceControlStateChanged.Broadcast()
```

<a id="sym-160378"></a>

## ParseListResults

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 452 · function

```
void ParseListResults(const TArray<FXmlFile> & ResultsXml,TArray<TSharedRef<FSubversionSourceControlLabel>> & OutLabels)
```

AST · строки 452–515

```
454 Объявляет — static const FString Lists(TEXT("lists"));
455 Объявляет — static const FString List(TEXT("list"));
456 Объявляет — static const FString Path(TEXT("path"));
457 Объявляет — static const FString Entry(TEXT("entry"));
458 Объявляет — static const FString Kind(TEXT("kind"));
459 Объявляет — static const FString Dir(TEXT("dir"));
460 Объявляет — static const FString Name(TEXT("name"));
461 Объявляет — static const FString Commit(TEXT("commit"));
462 Объявляет — static const FString Revision(TEXT("revision"));
464 Цикл — for(auto ResultIt(ResultsXml.CreateConstIterator()); ResultIt; ResultIt++)
466   Объявляет — const FXmlNode* ListsNode = ResultIt->GetRootNode();
467   Если (ListsNode != NULL && ListsNode->GetTag() == Lists)
469     Объявляет — const TArray<FXmlNode*> ListsChildren = ListsNode->GetChildrenNodes();
470     Цикл — for(auto ListIter(ListsChildren.CreateConstIterator()); ListIter; ListIter++)
472       Объявляет — const FXmlNode* ListNode = *ListIter;
473       Если (ListNode == NULL || ListNode->GetTag() != List)
475         Переходит к следующей итерации — continue;
478       Объявляет — FString DirectoryPath = ListNode->GetAttribute(Path);
480       Объявляет — const TArray<FXmlNode*> ListChildren = ListNode->GetChildrenNodes();
481       Цикл — for(auto EntryIter(ListChildren.CreateConstIterator()); EntryIter; EntryIter++)
483         Объявляет — const FXmlNode* EntryNode = *EntryIter;
484         Если (EntryNode == NULL || EntryNode->GetTag() != Entry)
486           Переходит к следующей итерации — continue;
489         Если (EntryNode->GetAttribute(Kind) == Dir)
492           Объявляет — const FXmlNode* NameNode = EntryNode->FindChildNode(Name);
493           Если (NameNode != NULL)
495             Объявляет — FString LabelName = NameNode->GetContent();
496             Если (LabelName.Len() > 0)
498               Объявляет — const FXmlNode* CommitNode = EntryNode->FindChildNode(Commit);
499               Если (CommitNode != NULL)
501                 Объявляет — FString RevisionString = CommitNode->GetAttribute(Revision);
502                 Если (RevisionString.Len() > 0)
504                   Объявляет — int RevisionNum = FCString::Atoi(*RevisionString);
505                   Вызывает OutLabels.Add(MakeShareable(new FSubversionSourceControlLabel(LabelName, DirectoryPath / LabelName, RevisionNum)))
```

<a id="sym-160379"></a>

## FSubversionSourceControlProvider::GetLabels

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 517 · function

```
TArray<TSharedRef<ISourceControlLabel>> FSubversionSourceControlProvider::GetLabels(const FString & InMatchingSpec) const
```

AST · строки 517–552

```
519 Объявляет — TArray< TSharedRef<ISourceControlLabel> > Labels;
522 Объявляет — FSubversionSourceControlModule& SubversionSourceControl = FModuleManager::LoadModuleChecked<FSubversionSourceControlModule>( "SubversionSourceControl" );
524 Объявляет — TArray<FXmlFile> ResultsXml;
525 Объявляет — TArray<FString> Files;
526 Объявляет — TArray<FString> ErrorMessages;
527 Вызывает Files.Add(GetRepositoryName() / SubversionSourceControl.AccessSettings().GetLabelsRoot())
529 Если (SubversionSourceControlUtils::RunCommand(TEXT("list"), Files, TArray<FString>(), ResultsXml, ErrorMessages, GetUserName()))
531   Объявляет — TArray< TSharedRef<FSubversionSourceControlLabel> > AllLabels;
532   Вызывает ParseListResults(ResultsXml, AllLabels)
534   Цикл — for(auto Iter(AllLabels.CreateConstIterator()); Iter; Iter++)
536     Если ((*Iter)->GetName().Contains(InMatchingSpec))
538       Вызывает Labels.Add(*Iter)
542 Иначе
545   Цикл — for (int32 ErrorIndex = 0; ErrorIndex < ErrorMessages.Num(); ++ErrorIndex)
547     Вызывает FMessageLog("SourceControl").Warning(FText::FromString(ErrorMessages[ErrorIndex]))
551 Возвращает Labels
```

<a id="sym-160380"></a>

## FSubversionSourceControlProvider::GetChangelists

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 554 · function

```
TArray<FSourceControlChangelistRef> FSubversionSourceControlProvider::GetChangelists(EStateCacheUsage::Type InStateCacheUsage)
```

AST · строки 554–557

```
556 Возвращает TArray<FSourceControlChangelistRef>()
```

<a id="sym-160381"></a>

## FSubversionSourceControlProvider::MakeSettingsWidget

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 560 · function

```
TSharedRef<class SWidget> FSubversionSourceControlProvider::MakeSettingsWidget() const
```

Возвращает результат SNew с аргументами SSubversionSourceControlSettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 560–563

```
562 Возвращает SNew(SSubversionSourceControlSettings)
```

<a id="sym-160382"></a>

## FSubversionSourceControlProvider::ExecuteSynchronousCommand

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 566 · function

```
ECommandResult::Type FSubversionSourceControlProvider::ExecuteSynchronousCommand(FSubversionSourceControlCommand & InCommand,const FText & Task,bool bSuppressResponseMsg)
```

AST · строки 566–616

```
568 Объявляет — ECommandResult::Type Result = ECommandResult::Failed;
572 Объявляет — FScopedSourceControlProgress Progress(Task);
575 Вызывает IssueCommand( InCommand, false )
577 Цикл с условием — while(!InCommand.bExecuteProcessed)
580   Вызывает Tick()
582   Вызывает Progress.Tick()
585   Вызывает FPlatformProcess::Sleep(0.01f)
589 Вызывает Tick()
591 Если (InCommand.bCommandSuccessful)
593   Записывает в Result значение ECommandResult::Succeeded
599 Если ( Result != ECommandResult::Succeeded && !bSuppressResponseMsg )
601   Вызывает FMessageDialog::Open( EAppMsgType::Ok, LOCTEXT("Subversion_ServerUnresponsive", "Subversion repository is unresponsive. Please check your connection and try again.") )
605 Вызывает check(!InCommand.bAutoDelete)
608 Если ( CommandQueue.Contains( &InCommand ) )
610   Вызывает CommandQueue.Remove( &InCommand )
613 Операция — delete &InCommand
615 Возвращает Result
```

<a id="sym-160383"></a>

## FSubversionSourceControlProvider::IssueCommand

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 618 · function

```
ECommandResult::Type FSubversionSourceControlProvider::IssueCommand(FSubversionSourceControlCommand & InCommand,const bool bSynchronous)
```

AST · строки 618–640

```
620 Если ( !bSynchronous && GThreadPool != NULL )
624   Вызывает GThreadPool->AddQueuedWork(&InCommand)
625   Вызывает CommandQueue.Add(&InCommand)
626   Возвращает ECommandResult::Succeeded
628 Иначе
630   Записывает в InCommand.bCommandSuccessful значение InCommand.DoWork()
632   Вызывает UpdateConnectionState(InCommand)
634   Вызывает InCommand.Worker->UpdateStates()
636   Вызывает OutputCommandMessages(InCommand)
638   Возвращает InCommand.ReturnResults()
```

<a id="sym-160384"></a>

## FSubversionSourceControlProvider::UpdateConnectionState

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.cpp, строка 642 · function

```
void FSubversionSourceControlProvider::UpdateConnectionState(FSubversionSourceControlCommand & InCommand)
```

AST · строки 642–652

```
644 Если (InCommand.Operation->GetName() == "Connect" && !InCommand.bCommandSuccessful)
646   Записывает в bWorkingOffline значение true
648 Иначе
648   Если (InCommand.bCommandSuccessful)
650     Записывает в bWorkingOffline значение false
```

<a id="sym-160385"></a>

## FSubversionSourceControlProvider::FSubversionSourceControlProvider

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 18 · function

```
FSubversionSourceControlProvider::FSubversionSourceControlProvider()
```

AST · строки 18–21

```
19 Инициализирует — : bWorkingOffline(true)
20 Пустое тело функции.
```

<a id="sym-160386"></a>

## FSubversionSourceControlProvider::Init

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 24 · prototype

```
void FSubversionSourceControlProvider::Init(bool bForceConnection=true)
```

[Разбор связанной реализации](symbols-0161.md#sym-160338)

Комментарий исходника

```
ISourceControlProvider implementation
```

<a id="sym-160387"></a>

## FSubversionSourceControlProvider::Close

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 25 · prototype

```
void FSubversionSourceControlProvider::Close()
```

[Разбор связанной реализации](symbols-0161.md#sym-160339)

<a id="sym-160388"></a>

## FSubversionSourceControlProvider::GetStatusText

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 26 · prototype

```
FText FSubversionSourceControlProvider::GetStatusText() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160342)

<a id="sym-160389"></a>

## FSubversionSourceControlProvider::GetStatus

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 27 · prototype

```
TMap<EStatus,FString> FSubversionSourceControlProvider::GetStatus() const
```

Реализация для этой записи пока не установлена.

<a id="sym-160390"></a>

## FSubversionSourceControlProvider::IsEnabled

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 28 · prototype

```
bool FSubversionSourceControlProvider::IsEnabled() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160344)

<a id="sym-160391"></a>

## FSubversionSourceControlProvider::IsAvailable

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 29 · prototype

```
bool FSubversionSourceControlProvider::IsAvailable() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160345)

<a id="sym-160392"></a>

## FSubversionSourceControlProvider::GetName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 30 · prototype

```
const FName & FSubversionSourceControlProvider::GetName(void) const
```

[Разбор связанной реализации](symbols-0161.md#sym-160346)

<a id="sym-160393"></a>

## FSubversionSourceControlProvider::QueryStateBranchConfig

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 31 · function

```
bool FSubversionSourceControlProvider::QueryStateBranchConfig(const FString & ConfigSrc,const FString & ConfigDest)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-160394"></a>

## FSubversionSourceControlProvider::RegisterStateBranches

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 32 · function

```
void FSubversionSourceControlProvider::RegisterStateBranches(const TArray<FString> & BranchNames,const FString & ContentRoot)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-160395"></a>

## FSubversionSourceControlProvider::GetStateBranchIndex

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 33 · function

```
int32 FSubversionSourceControlProvider::GetStateBranchIndex(const FString & BranchName) const
```

AST · строки 33–33

```
33 Возвращает INDEX_NONE
```

<a id="sym-160396"></a>

## FSubversionSourceControlProvider::GetStateBranchAtIndex

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 34 · function

```
bool FSubversionSourceControlProvider::GetStateBranchAtIndex(int32 BranchIndex,FString & OutBranchName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-160397"></a>

## FSubversionSourceControlProvider::GetState

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 35 · prototype

```
ECommandResult::Type FSubversionSourceControlProvider::GetState(const TArray<FString> & InFiles,TArray<FSourceControlStateRef> & OutState,EStateCacheUsage::Type InStateCacheUsage)
```

Реализация для этой записи пока не установлена.

<a id="sym-160398"></a>

## FSubversionSourceControlProvider::GetState

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 36 · prototype

```
ECommandResult::Type FSubversionSourceControlProvider::GetState(const TArray<FSourceControlChangelistRef> & InChangelists,TArray<FSourceControlChangelistStateRef> & OutState,EStateCacheUsage::Type InStateCacheUsage)
```

[Разбор связанной реализации](symbols-0161.md#sym-160348)

<a id="sym-160399"></a>

## FSubversionSourceControlProvider::GetCachedStateByPredicate

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 37 · prototype

```
TArray<FSourceControlStateRef> FSubversionSourceControlProvider::GetCachedStateByPredicate(TFunctionRef<bool (const FSourceControlStateRef &)> Predicate) const
```

[Разбор связанной реализации](symbols-0161.md#sym-160349)

<a id="sym-160400"></a>

## FSubversionSourceControlProvider::RegisterSourceControlStateChanged_Handle

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 38 · prototype

```
FDelegateHandle FSubversionSourceControlProvider::RegisterSourceControlStateChanged_Handle(const FSourceControlStateChanged::FDelegate & SourceControlStateChanged)
```

[Разбор связанной реализации](symbols-0161.md#sym-160350)

<a id="sym-160401"></a>

## FSubversionSourceControlProvider::UnregisterSourceControlStateChanged_Handle

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 39 · prototype

```
void FSubversionSourceControlProvider::UnregisterSourceControlStateChanged_Handle(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-0161.md#sym-160351)

<a id="sym-160402"></a>

## FSubversionSourceControlProvider::Execute

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 40 · prototype

```
ECommandResult::Type FSubversionSourceControlProvider::Execute(const FSourceControlOperationRef & InOperation,FSourceControlChangelistPtr InChangelist,const TArray<FString> & InFiles,EConcurrency::Type InConcurrency=EConcurrency::Synchronous,const FSourceControlOperationComplete & InOperationCompleteDelegate=FSourceControlOperationComplete ())
```

[Разбор связанной реализации](symbols-0161.md#sym-160352)

<a id="sym-160403"></a>

## FSubversionSourceControlProvider::CanExecuteOperation

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 41 · prototype

```
bool FSubversionSourceControlProvider::CanExecuteOperation(const FSourceControlOperationRef & InOperation) const
```

[Разбор связанной реализации](symbols-0161.md#sym-160353)

<a id="sym-160404"></a>

## FSubversionSourceControlProvider::CanCancelOperation

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 42 · prototype

```
bool FSubversionSourceControlProvider::CanCancelOperation(const FSourceControlOperationRef & InOperation) const
```

[Разбор связанной реализации](symbols-0161.md#sym-160354)

<a id="sym-160405"></a>

## FSubversionSourceControlProvider::CancelOperation

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 43 · prototype

```
void FSubversionSourceControlProvider::CancelOperation(const FSourceControlOperationRef & InOperation)
```

[Разбор связанной реализации](symbols-0161.md#sym-160355)

<a id="sym-160406"></a>

## FSubversionSourceControlProvider::UsesLocalReadOnlyState

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 44 · prototype

```
bool FSubversionSourceControlProvider::UsesLocalReadOnlyState() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160356)

<a id="sym-160407"></a>

## FSubversionSourceControlProvider::UsesChangelists

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 45 · prototype

```
bool FSubversionSourceControlProvider::UsesChangelists() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160357)

<a id="sym-160408"></a>

## FSubversionSourceControlProvider::UsesUncontrolledChangelists

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 46 · prototype

```
bool FSubversionSourceControlProvider::UsesUncontrolledChangelists() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160358)

<a id="sym-160409"></a>

## FSubversionSourceControlProvider::UsesCheckout

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 47 · prototype

```
bool FSubversionSourceControlProvider::UsesCheckout() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160359)

<a id="sym-160410"></a>

## FSubversionSourceControlProvider::UsesFileRevisions

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 48 · prototype

```
bool FSubversionSourceControlProvider::UsesFileRevisions() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160360)

<a id="sym-160411"></a>

## FSubversionSourceControlProvider::UsesSnapshots

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 49 · prototype

```
bool FSubversionSourceControlProvider::UsesSnapshots() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160361)

<a id="sym-160412"></a>

## FSubversionSourceControlProvider::UsesSoftRevertOnDelete

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 50 · prototype

```
bool FSubversionSourceControlProvider::UsesSoftRevertOnDelete() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160362)

<a id="sym-160413"></a>

## FSubversionSourceControlProvider::AllowsDiffAgainstDepot

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 51 · prototype

```
bool FSubversionSourceControlProvider::AllowsDiffAgainstDepot() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160363)

<a id="sym-160414"></a>

## FSubversionSourceControlProvider::HasChangesToSync

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 52 · prototype

```
TOptional<bool> FSubversionSourceControlProvider::HasChangesToSync() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160364)

<a id="sym-160415"></a>

## FSubversionSourceControlProvider::HasChangesToCheckIn

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 53 · prototype

```
TOptional<bool> FSubversionSourceControlProvider::HasChangesToCheckIn() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160365)

<a id="sym-160416"></a>

## FSubversionSourceControlProvider::Tick

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 54 · prototype

```
void FSubversionSourceControlProvider::Tick()
```

[Разбор связанной реализации](symbols-0161.md#sym-160377)

<a id="sym-160417"></a>

## FSubversionSourceControlProvider::GetLabels

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 55 · prototype

```
TArray<TSharedRef<class ISourceControlLabel>> FSubversionSourceControlProvider::GetLabels(const FString & InMatchingSpec) const
```

[Разбор связанной реализации](symbols-0161.md#sym-160379)

<a id="sym-160418"></a>

## FSubversionSourceControlProvider::GetChangelists

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 56 · prototype

```
TArray<FSourceControlChangelistRef> FSubversionSourceControlProvider::GetChangelists(EStateCacheUsage::Type InStateCacheUsage)
```

[Разбор связанной реализации](symbols-0161.md#sym-160380)

<a id="sym-160419"></a>

## FSubversionSourceControlProvider::MakeSettingsWidget

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 58 · prototype

```
TSharedRef<class SWidget> FSubversionSourceControlProvider::MakeSettingsWidget() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160381)

<a id="sym-160420"></a>

## FSubversionSourceControlProvider::GetRepositoryName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 64 · prototype

```
const FString & FSubversionSourceControlProvider::GetRepositoryName() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160369)

Комментарий исходника

```
Get the address of the repository
```

<a id="sym-160421"></a>

## FSubversionSourceControlProvider::GetUserName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 67 · prototype

```
const FString & FSubversionSourceControlProvider::GetUserName() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160370)

Комментарий исходника

```
Get the username we use to access the repository
```

<a id="sym-160422"></a>

## FSubversionSourceControlProvider::GetWorkingCopyRoot

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 70 · prototype

```
const FString & FSubversionSourceControlProvider::GetWorkingCopyRoot() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160371)

Комментарий исходника

```
Get the root of our working copy
```

<a id="sym-160423"></a>

## FSubversionSourceControlProvider::SetWorkingCopyRoot

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 73 · prototype

```
void FSubversionSourceControlProvider::SetWorkingCopyRoot(const FString & InWorkingCopyRoot)
```

[Разбор связанной реализации](symbols-0161.md#sym-160372)

Комментарий исходника

```
Set the root of our working copy
```

<a id="sym-160424"></a>

## FSubversionSourceControlProvider::GetRepositoryRoot

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 76 · prototype

```
const FString & FSubversionSourceControlProvider::GetRepositoryRoot() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160373)

Комментарий исходника

```
Get the root of our repository
```

<a id="sym-160425"></a>

## FSubversionSourceControlProvider::SetRepositoryRoot

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 79 · prototype

```
void FSubversionSourceControlProvider::SetRepositoryRoot(const FString & InRepositoryRoot)
```

[Разбор связанной реализации](symbols-0161.md#sym-160374)

Комментарий исходника

```
Set the root of our repository
```

<a id="sym-160426"></a>

## FSubversionSourceControlProvider::GetStateInternal

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 82 · prototype

```
TSharedRef<FSubversionSourceControlState,ESPMode::ThreadSafe> FSubversionSourceControlProvider::GetStateInternal(const FString & Filename)
```

[Разбор связанной реализации](symbols-0161.md#sym-160340)

Комментарий исходника

```
Helper function used to update state cache
```

<a id="sym-160427"></a>

## FSubversionSourceControlProvider::RemoveFileFromCache

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 85 · prototype

```
bool FSubversionSourceControlProvider::RemoveFileFromCache(const FString & Filename)
```

[Разбор связанной реализации](symbols-0161.md#sym-160341)

Комментарий исходника

```
Remove a named file from the state cache
```

<a id="sym-160428"></a>

## FSubversionSourceControlProvider::RegisterWorker

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 91 · prototype

```
void FSubversionSourceControlProvider::RegisterWorker(const FName & InName,const FGetSubversionSourceControlWorker & InDelegate)
```

[Разбор связанной реализации](symbols-0161.md#sym-160367)

Комментарий исходника

```
Register a worker with the provider.
This is used internally so the provider can maintain a map of all available operations.
```

<a id="sym-160429"></a>

## FSubversionSourceControlProvider::CreateWorker

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 96 · prototype

```
TSharedPtr<class ISubversionSourceControlWorker,ESPMode::ThreadSafe> FSubversionSourceControlProvider::CreateWorker(const FName & InOperationName) const
```

[Разбор связанной реализации](symbols-0161.md#sym-160366)

Комментарий исходника

```
Helper function for Execute()
```

<a id="sym-160430"></a>

## FSubversionSourceControlProvider::AutoAcceptNonTrustedSSL

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 105 · prototype

```
void FSubversionSourceControlProvider::AutoAcceptNonTrustedSSL(const FString & Password)
```

Комментарий исходника

```
In the case that a non-trusted SSL certificate came from a hostname other than the issuing server
(say you are accessing the server via its IP rather than its DNS entry), we need to do some 
command-line trickery to auto-accept the SSL certificate.

@param	Password	The password to use when attempting to auto-accept the SSL certificate
```

<a id="sym-160431"></a>

## FSubversionSourceControlProvider::ParseCommandLineSettings

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 110 · prototype

```
void FSubversionSourceControlProvider::ParseCommandLineSettings(bool bForceConnection)
```

[Разбор связанной реализации](symbols-0161.md#sym-160368)

Комментарий исходника

```
Loads user/SCC information from the INI file.
```

<a id="sym-160432"></a>

## FSubversionSourceControlProvider::ExecuteSynchronousCommand

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 115 · prototype

```
ECommandResult::Type FSubversionSourceControlProvider::ExecuteSynchronousCommand(class FSubversionSourceControlCommand & InCommand,const FText & Task,bool bSuppressResponseMsg)
```

[Разбор связанной реализации](symbols-0161.md#sym-160382)

Комментарий исходника

```
Helper function for running command synchronously.
```

<a id="sym-160433"></a>

## FSubversionSourceControlProvider::IssueCommand

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 120 · prototype

```
ECommandResult::Type FSubversionSourceControlProvider::IssueCommand(class FSubversionSourceControlCommand & InCommand,const bool bSynchronous)
```

[Разбор связанной реализации](symbols-0161.md#sym-160383)

Комментарий исходника

```
Run a command synchronously or asynchronously.
```

<a id="sym-160434"></a>

## FSubversionSourceControlProvider::TestConnection

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 125 · prototype

```
bool FSubversionSourceControlProvider::TestConnection(const FString & RepositoryName,const FString & UserName,const FString & Password=FString ())
```

[Разбор связанной реализации](symbols-0161.md#sym-160375)

Комментарий исходника

```
Test the connection to the repository.
```

<a id="sym-160435"></a>

## FSubversionSourceControlProvider::OutputCommandMessages

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 130 · prototype

```
void FSubversionSourceControlProvider::OutputCommandMessages(const class FSubversionSourceControlCommand & InCommand) const
```

[Разбор связанной реализации](symbols-0161.md#sym-160376)

Комментарий исходника

```
Output any messages this command holds
```

<a id="sym-160436"></a>

## FSubversionSourceControlProvider::UpdateConnectionState

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlProvider.h, строка 135 · prototype

```
void FSubversionSourceControlProvider::UpdateConnectionState(class FSubversionSourceControlCommand & InCommand)
```

[Разбор связанной реализации](symbols-0161.md#sym-160384)

Комментарий исходника

```
Update the connection state according to the results of this command.
```

<a id="sym-160437"></a>

## FSubversionSourceControlRevision::Get

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlRevision.cpp, строка 15 · function

```
bool FSubversionSourceControlRevision::Get(FString & InOutFilename,EConcurrency::Type InConcurrency) const
```

AST · строки 15–68

```
17 Если (InConcurrency != EConcurrency::Synchronous)
19   Вызывает UE_LOGF(LogSourceControl, Warning, "Only EConcurrency::Synchronous is tested/supported for this operation.")
22 Вызывает SubversionSourceControlUtils::CheckFilename(Filename)
24 Объявляет — FSubversionSourceControlModule& SubversionSourceControl = FModuleManager::LoadModuleChecked<FSubversionSourceControlModule>( "SubversionSourceControl" );
25 Объявляет — FSubversionSourceControlProvider& Provider = SubversionSourceControl.GetProvider();
27 Объявляет — TArray<FString> Results;
28 Объявляет — TArray<FString> Parameters;
29 Объявляет — TArray<FString> ErrorMessages;
32 Объявляет — FString RevString = (RevisionNumber < 0) ? TEXT("HEAD") : FString::Printf(TEXT("%d"), RevisionNumber);
33 Объявляет — FString AbsoluteFileName;
34 Если (InOutFilename.Len() > 0)
36   Записывает в AbsoluteFileName значение InOutFilename
38 Иначе
41   Вызывает IFileManager::Get().MakeDirectory(*FPaths::DiffDir(), true)
43   Объявляет — static int32 TempFileCount = 0;
44   Объявляет — FString TempFileName = FString::Printf(TEXT("%sTemp-%d-Rev-%s-%s"), *FPaths::DiffDir(), TempFileCount++, *RevString, *FPaths::GetCleanFilename(Filename));
45   Записывает в AbsoluteFileName значение FPaths::ConvertRelativePathToFull(TempFileName)
48 Вызывает Parameters.Add(FString(TEXT("--revision ")) + RevString)
49 Вызывает Parameters.Add(TEXT("--force"))
51 Объявляет — TArray<FString> Files;
52 Вызывает Files.Add(Filename)
53 Вызывает Files.Add(AbsoluteFileName)
55 Если (SubversionSourceControlUtils::RunCommand(TEXT("export"), Files, Parameters, Results, ErrorMessages, Provider.GetUserName()))
57   Записывает в InOutFilename значение AbsoluteFileName
58   Возвращает true
60 Иначе
62   Цикл — for(auto Iter(ErrorMessages.CreateConstIterator()); Iter; Iter++)
64     Вызывает FMessageLog("SourceControl").Error(FText::FromString(*Iter))
67 Возвращает false
```

<a id="sym-160438"></a>

## IsWhiteSpace

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlRevision.cpp, строка 70 · function

```
bool IsWhiteSpace(TCHAR InChar)
```

AST · строки 70–73

```
72 Возвращает InChar == TCHAR(' ') || InChar == TCHAR('\t')
```

<a id="sym-160439"></a>

## NextToken

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlRevision.cpp, строка 75 · function

```
FString NextToken(const FString & InString,int32 & InIndex,bool bIncludeWhiteSpace)
```

AST · строки 75–93

```
77 Объявляет — FString Result;
80 Цикл с условием — while(InIndex < InString.Len() && !bIncludeWhiteSpace && IsWhiteSpace(InString[InIndex]))
82   Операция — InIndex++
86 Цикл с условием — while(InIndex < InString.Len() && ((!IsWhiteSpace(InString[InIndex]) || bIncludeWhiteSpace)))
88   Обновляет Result операцией += с InString[InIndex]
89   Операция — InIndex++
92 Возвращает Result
```

<a id="sym-160440"></a>

## ParseBlameResults

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlRevision.cpp, строка 95 · function

```
void ParseBlameResults(const TArray<FString> & InResults,TArray<FAnnotationLine> & OutLines)
```

AST · строки 95–111

```
98 Цикл — for(int32 ResultIndex = 0; ResultIndex < InResults.Num(); ResultIndex++)
100   Объявляет — const FString& Result = InResults[ResultIndex];
102   Объявляет — int32 Index = 0;
103   Объявляет — FString RevisionString = NextToken(Result, Index, false);
104   Объявляет — FString UserString = NextToken(Result, Index, false);
107   Объявляет — FString TextString = NextToken(Result, ++Index, true);
109   Вызывает OutLines.Add(FAnnotationLine(FCString::Atoi(*RevisionString), UserString, TextString))
```

<a id="sym-160441"></a>

## FSubversionSourceControlRevision::GetAnnotated

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlRevision.cpp, строка 113 · function

```
bool FSubversionSourceControlRevision::GetAnnotated(TArray<FAnnotationLine> & OutLines) const
```

AST · строки 113–146

```
115 Вызывает SubversionSourceControlUtils::CheckFilename(Filename)
117 Объявляет — FSubversionSourceControlModule& SubversionSourceControl = FModuleManager::LoadModuleChecked<FSubversionSourceControlModule>( "SubversionSourceControl" );
118 Объявляет — FSubversionSourceControlProvider& Provider = SubversionSourceControl.GetProvider();
120 Объявляет — TArray<FString> Results;
121 Объявляет — TArray<FString> Parameters;
122 Объявляет — TArray<FString> ErrorMessages;
125 Объявляет — FString RevString = (RevisionNumber < 0) ? TEXT("HEAD") : FString::Printf(TEXT("%d"), RevisionNumber);
126 Вызывает Parameters.Add(FString(TEXT("--revision ")) + RevString)
127 Вызывает Parameters.Add(TEXT("--use-merge-history"))
129 Объявляет — TArray<FString> Files;
130 Вызывает Files.Add(Filename)
132 Если (SubversionSourceControlUtils::RunCommand(TEXT("blame"), Files, Parameters, Results, ErrorMessages, Provider.GetUserName()))
134   Вызывает ParseBlameResults(Results, OutLines)
135   Возвращает true
137 Иначе
139   Цикл — for(auto Iter(ErrorMessages.CreateConstIterator()); Iter; Iter++)
141     Вызывает FMessageLog("SourceControl").Error(FText::FromString(*Iter))
145 Возвращает false
```

<a id="sym-160442"></a>

## FSubversionSourceControlRevision::GetAnnotated

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlRevision.cpp, строка 148 · function

```
bool FSubversionSourceControlRevision::GetAnnotated(FString & InOutFilename) const
```

AST · строки 148–186

```
150 Объявляет — TArray<FAnnotationLine> Lines;
151 Если (GetAnnotated(Lines))
153   Объявляет — FString FileBuffer;
154   Цикл — for(auto Iter(Lines.CreateConstIterator()); Iter; Iter++)
156     Обновляет FileBuffer операцией += с FString::Printf( TEXT( "%8d %20s:\t%s\r\n" ), Iter->ChangeNumber, *Iter->UserName, *Iter->Line )
160   Объявляет — FString AbsoluteFileName;
161   Если (InOutFilename.Len() > 0)
163     Записывает в AbsoluteFileName значение InOutFilename
165   Иначе
167     Объявляет — FString RevString = (RevisionNumber < 0) ? TEXT("head") : FString::Printf(TEXT("%d"), RevisionNumber);
168     Объявляет — static int32 TempFileCount = 0;
169     Объявляет — FString TempFileName = FString::Printf(TEXT("%sAnnotated-%d-Rev-%s-%s"), *FPaths::DiffDir(), TempFileCount++, *RevString, *FPaths::GetCleanFilename(Filename));
170     Записывает в AbsoluteFileName значение FPaths::ConvertRelativePathToFull(TempFileName)
173   Если (!FFileHelper::SaveStringToFile(FileBuffer, *AbsoluteFileName, FFileHelper::EEncodingOptions::ForceAnsi))
175     Объявляет — FFormatNamedArguments Arguments;
176     Вызывает Arguments.Add( TEXT("Filename"), FText::FromString(AbsoluteFileName) )
177     Вызывает FMessageLog("SourceControl").Error(FText::Format(LOCTEXT("FailedToWrite", "Failed to write to file: {Filename}"), Arguments))
178     Возвращает false
181   Записывает в InOutFilename значение AbsoluteFileName
182   Возвращает true
185 Возвращает false
```

<a id="sym-160443"></a>

## FSubversionSourceControlRevision::GetFilename

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlRevision.cpp, строка 188 · function

```
const FString & FSubversionSourceControlRevision::GetFilename() const
```

Границы Ctags · строки 188–191

```
190 Возвращает Filename
```

<a id="sym-160444"></a>

## FSubversionSourceControlRevision::GetRevisionNumber

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlRevision.cpp, строка 193 · function

```
int32 FSubversionSourceControlRevision::GetRevisionNumber() const
```

AST · строки 193–196

```
195 Возвращает RevisionNumber
```

<a id="sym-160445"></a>

## FSubversionSourceControlRevision::GetRevision

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlRevision.cpp, строка 198 · function

```
const FString & FSubversionSourceControlRevision::GetRevision() const
```

Границы Ctags · строки 198–201

```
200 Возвращает Revision
```

<a id="sym-160446"></a>

## FSubversionSourceControlRevision::GetDescription

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlRevision.cpp, строка 203 · function

```
const FString & FSubversionSourceControlRevision::GetDescription() const
```

Границы Ctags · строки 203–206

```
205 Возвращает Description
```

<a id="sym-160447"></a>

## FSubversionSourceControlRevision::GetUserName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlRevision.cpp, строка 208 · function

```
const FString & FSubversionSourceControlRevision::GetUserName() const
```

Границы Ctags · строки 208–211

```
210 Возвращает UserName
```

<a id="sym-160448"></a>

## FSubversionSourceControlRevision::GetClientSpec

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlRevision.cpp, строка 213 · function

```
const FString & FSubversionSourceControlRevision::GetClientSpec() const
```

Границы Ctags · строки 213–217

```
215 Объявляет — static FString EmptyString(TEXT(""));
216 Возвращает EmptyString
```

<a id="sym-160449"></a>

## FSubversionSourceControlRevision::GetAction

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlRevision.cpp, строка 219 · function

```
const FString & FSubversionSourceControlRevision::GetAction() const
```

Границы Ctags · строки 219–222

```
221 Возвращает Action
```

<a id="sym-160450"></a>

## FSubversionSourceControlRevision::GetBranchSource

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlRevision.cpp, строка 224 · function

```
TSharedPtr<ISourceControlRevision,ESPMode::ThreadSafe> FSubversionSourceControlRevision::GetBranchSource() const
```

AST · строки 224–227

```
226 Возвращает BranchSource
```

<a id="sym-160451"></a>

## FSubversionSourceControlRevision::GetDate

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlRevision.cpp, строка 229 · function

```
const FDateTime & FSubversionSourceControlRevision::GetDate() const
```

Границы Ctags · строки 229–232

```
231 Возвращает Date
```

<a id="sym-160452"></a>

## FSubversionSourceControlRevision::GetCheckInIdentifier

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlRevision.cpp, строка 234 · function

```
int32 FSubversionSourceControlRevision::GetCheckInIdentifier() const
```

AST · строки 234–238

```
237 Возвращает RevisionNumber
```

<a id="sym-160453"></a>

## FSubversionSourceControlRevision::GetFileSize

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlRevision.cpp, строка 240 · function

```
int32 FSubversionSourceControlRevision::GetFileSize() const
```

AST · строки 240–243

```
242 Возвращает 0
```

<a id="sym-160454"></a>

## FSubversionSourceControlRevision::FSubversionSourceControlRevision

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlRevision.h, строка 11 · function

```
FSubversionSourceControlRevision::FSubversionSourceControlRevision()
```

AST · строки 11–15

```
12 Инициализирует — : RevisionNumber(0) , Date(0)
14 Пустое тело функции.
```

<a id="sym-160455"></a>

## FSubversionSourceControlRevision::Get

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlRevision.h, строка 18 · prototype

```
bool FSubversionSourceControlRevision::Get(FString & InOutFilename,EConcurrency::Type InConcurrency=EConcurrency::Synchronous) const
```

[Разбор связанной реализации](symbols-0161.md#sym-160437)

Комментарий исходника

```
ISourceControlRevision interface
```

<a id="sym-160456"></a>

## FSubversionSourceControlRevision::GetAnnotated

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlRevision.h, строка 19 · prototype

```
bool FSubversionSourceControlRevision::GetAnnotated(TArray<FAnnotationLine> & OutLines) const
```

[Разбор связанной реализации](symbols-0161.md#sym-160441)

<a id="sym-160457"></a>

## FSubversionSourceControlRevision::GetAnnotated

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlRevision.h, строка 20 · prototype

```
bool FSubversionSourceControlRevision::GetAnnotated(FString & InOutFilename) const
```

[Разбор связанной реализации](symbols-0161.md#sym-160442)

<a id="sym-160458"></a>

## FSubversionSourceControlRevision::GetFilename

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlRevision.h, строка 21 · prototype

```
const FString & FSubversionSourceControlRevision::GetFilename() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160443)

<a id="sym-160459"></a>

## FSubversionSourceControlRevision::GetRevisionNumber

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlRevision.h, строка 22 · prototype

```
int32 FSubversionSourceControlRevision::GetRevisionNumber() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160444)

<a id="sym-160460"></a>

## FSubversionSourceControlRevision::GetRevision

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlRevision.h, строка 23 · prototype

```
const FString & FSubversionSourceControlRevision::GetRevision() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160445)

<a id="sym-160461"></a>

## FSubversionSourceControlRevision::GetDescription

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlRevision.h, строка 24 · prototype

```
const FString & FSubversionSourceControlRevision::GetDescription() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160446)

<a id="sym-160462"></a>

## FSubversionSourceControlRevision::GetUserName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlRevision.h, строка 25 · prototype

```
const FString & FSubversionSourceControlRevision::GetUserName() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160447)

<a id="sym-160463"></a>

## FSubversionSourceControlRevision::GetClientSpec

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlRevision.h, строка 26 · prototype

```
const FString & FSubversionSourceControlRevision::GetClientSpec() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160448)

<a id="sym-160464"></a>

## FSubversionSourceControlRevision::GetAction

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlRevision.h, строка 27 · prototype

```
const FString & FSubversionSourceControlRevision::GetAction() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160449)

<a id="sym-160465"></a>

## FSubversionSourceControlRevision::GetBranchSource

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlRevision.h, строка 28 · prototype

```
TSharedPtr<ISourceControlRevision,ESPMode::ThreadSafe> FSubversionSourceControlRevision::GetBranchSource() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160450)

<a id="sym-160466"></a>

## FSubversionSourceControlRevision::GetDate

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlRevision.h, строка 29 · prototype

```
const FDateTime & FSubversionSourceControlRevision::GetDate() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160451)

<a id="sym-160467"></a>

## FSubversionSourceControlRevision::GetCheckInIdentifier

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlRevision.h, строка 30 · prototype

```
int32 FSubversionSourceControlRevision::GetCheckInIdentifier() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160452)

<a id="sym-160468"></a>

## FSubversionSourceControlRevision::GetFileSize

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlRevision.h, строка 31 · prototype

```
int32 FSubversionSourceControlRevision::GetFileSize() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160453)

<a id="sym-160469"></a>

## FSubversionSourceControlSettings::GetRepository

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlSettings.cpp, строка 15 · function

```
const FString & FSubversionSourceControlSettings::GetRepository() const
```

Границы Ctags · строки 15–19

```
17 Объявляет — FScopeLock ScopeLock(&CriticalSection);
18 Возвращает Repository
```

<a id="sym-160470"></a>

## FSubversionSourceControlSettings::SetRepository

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlSettings.cpp, строка 21 · function

```
void FSubversionSourceControlSettings::SetRepository(const FString & InString)
```

AST · строки 21–25

```
23 Объявляет — FScopeLock ScopeLock(&CriticalSection);
24 Записывает в Repository значение InString
```

<a id="sym-160471"></a>

## FSubversionSourceControlSettings::GetUserName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlSettings.cpp, строка 27 · function

```
const FString & FSubversionSourceControlSettings::GetUserName() const
```

Границы Ctags · строки 27–31

```
29 Объявляет — FScopeLock ScopeLock(&CriticalSection);
30 Возвращает UserName
```

<a id="sym-160472"></a>

## FSubversionSourceControlSettings::SetUserName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlSettings.cpp, строка 33 · function

```
void FSubversionSourceControlSettings::SetUserName(const FString & InString)
```

AST · строки 33–37

```
35 Объявляет — FScopeLock ScopeLock(&CriticalSection);
36 Записывает в UserName значение InString
```

<a id="sym-160473"></a>

## FSubversionSourceControlSettings::GetLabelsRoot

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlSettings.cpp, строка 39 · function

```
const FString & FSubversionSourceControlSettings::GetLabelsRoot() const
```

Границы Ctags · строки 39–43

```
41 Объявляет — FScopeLock ScopeLock(&CriticalSection);
42 Возвращает LabelsRoot
```

<a id="sym-160474"></a>

## FSubversionSourceControlSettings::SetLabelsRoot

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlSettings.cpp, строка 45 · function

```
void FSubversionSourceControlSettings::SetLabelsRoot(const FString & InString)
```

AST · строки 45–49

```
47 Объявляет — FScopeLock ScopeLock(&CriticalSection);
48 Записывает в LabelsRoot значение InString
```

<a id="sym-160475"></a>

## FSubversionSourceControlSettings::GetExecutableOverride

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlSettings.cpp, строка 51 · function

```
FString FSubversionSourceControlSettings::GetExecutableOverride() const
```

AST · строки 51–55

```
53 Объявляет — FScopeLock ScopeLock(&CriticalSection);
54 Возвращает ExecutableLocation
```

<a id="sym-160476"></a>

## FSubversionSourceControlSettings::LoadSettings

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlSettings.cpp, строка 57 · function

```
void FSubversionSourceControlSettings::LoadSettings()
```

AST · строки 57–65

```
59 Объявляет — FScopeLock ScopeLock(&CriticalSection);
60 Объявляет — const FString& IniFile = SourceControlHelpers::GetSettingsIni();
61 Вызывает GConfig->GetString(*SubversionSettingsConstants::SettingsSection, TEXT("Repository"), Repository, IniFile)
62 Вызывает GConfig->GetString(*SubversionSettingsConstants::SettingsSection, TEXT("UserName"), UserName, IniFile)
63 Вызывает GConfig->GetString(*SubversionSettingsConstants::SettingsSection, TEXT("LabelsRoot"), LabelsRoot, IniFile)
64 Вызывает GConfig->GetString(*SubversionSettingsConstants::SettingsSection, TEXT("ExecutableLocation"), ExecutableLocation, IniFile)
```

<a id="sym-160477"></a>

## FSubversionSourceControlSettings::SaveSettings

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlSettings.cpp, строка 67 · function

```
void FSubversionSourceControlSettings::SaveSettings() const
```

AST · строки 67–75

```
69 Объявляет — FScopeLock ScopeLock(&CriticalSection);
70 Объявляет — const FString& IniFile = SourceControlHelpers::GetSettingsIni();
71 Вызывает GConfig->SetString(*SubversionSettingsConstants::SettingsSection, TEXT("Repository"), *Repository, IniFile)
72 Вызывает GConfig->SetString(*SubversionSettingsConstants::SettingsSection, TEXT("UserName"), *UserName, IniFile)
73 Вызывает GConfig->SetString(*SubversionSettingsConstants::SettingsSection, TEXT("LabelsRoot"), *LabelsRoot, IniFile)
74 Вызывает GConfig->SetString(*SubversionSettingsConstants::SettingsSection, TEXT("ExecutableLocation"), *ExecutableLocation, IniFile)
```

<a id="sym-160478"></a>

## FSubversionSourceControlSettings::GetRepository

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlSettings.h, строка 14 · prototype

```
const FString & FSubversionSourceControlSettings::GetRepository() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160469)

Комментарий исходника

```
Get the Subversion Repository
```

<a id="sym-160479"></a>

## FSubversionSourceControlSettings::SetRepository

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlSettings.h, строка 17 · prototype

```
void FSubversionSourceControlSettings::SetRepository(const FString & InString)
```

[Разбор связанной реализации](symbols-0161.md#sym-160470)

Комментарий исходника

```
Set the Subversion host
```

<a id="sym-160480"></a>

## FSubversionSourceControlSettings::GetUserName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlSettings.h, строка 20 · prototype

```
const FString & FSubversionSourceControlSettings::GetUserName() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160471)

Комментарий исходника

```
Get the Subversion username
```

<a id="sym-160481"></a>

## FSubversionSourceControlSettings::SetUserName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlSettings.h, строка 23 · prototype

```
void FSubversionSourceControlSettings::SetUserName(const FString & InString)
```

[Разбор связанной реализации](symbols-0161.md#sym-160472)

Комментарий исходника

```
Set the Subversion username
```

<a id="sym-160482"></a>

## FSubversionSourceControlSettings::GetLabelsRoot

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlSettings.h, строка 26 · prototype

```
const FString & FSubversionSourceControlSettings::GetLabelsRoot() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160473)

Комментарий исходника

```
Get the Subversion labels root
```

<a id="sym-160483"></a>

## FSubversionSourceControlSettings::SetLabelsRoot

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlSettings.h, строка 29 · prototype

```
void FSubversionSourceControlSettings::SetLabelsRoot(const FString & InString)
```

[Разбор связанной реализации](symbols-0161.md#sym-160474)

Комментарий исходника

```
Set the Subversion labels root
```

<a id="sym-160484"></a>

## FSubversionSourceControlSettings::GetExecutableOverride

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlSettings.h, строка 32 · prototype

```
FString FSubversionSourceControlSettings::GetExecutableOverride() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160475)

Комментарий исходника

```
Get the svn executable location override
```

<a id="sym-160485"></a>

## FSubversionSourceControlSettings::LoadSettings

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlSettings.h, строка 35 · prototype

```
void FSubversionSourceControlSettings::LoadSettings()
```

[Разбор связанной реализации](symbols-0161.md#sym-160476)

Комментарий исходника

```
Load settings from ini file
```

<a id="sym-160486"></a>

## FSubversionSourceControlSettings::SaveSettings

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlSettings.h, строка 38 · prototype

```
void FSubversionSourceControlSettings::SaveSettings() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160477)

Комментарий исходника

```
Save settings to ini file
```

<a id="sym-160487"></a>

## FSubversionSourceControlState::FSubversionSourceControlState

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.cpp, строка 11 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FSubversionSourceControlState::FSubversionSourceControlState()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-160488"></a>

## FSubversionSourceControlState::FSubversionSourceControlState

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.cpp, строка 12 · prototype

```
FSubversionSourceControlState::FSubversionSourceControlState(const FSubversionSourceControlState & Other)
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-160489"></a>

## FSubversionSourceControlState::FSubversionSourceControlState

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.cpp, строка 13 · prototype

```
FSubversionSourceControlState::FSubversionSourceControlState(FSubversionSourceControlState && Other)
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-160490"></a>

## FSubversionSourceControlState::operator =

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.cpp, строка 14 · prototype

```
FSubversionSourceControlState & FSubversionSourceControlState::operator =(const FSubversionSourceControlState & Other)
```

Явное объявление · строки 14–14

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-160491"></a>

## FSubversionSourceControlState::operator =

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.cpp, строка 15 · prototype

```
FSubversionSourceControlState & FSubversionSourceControlState::operator =(FSubversionSourceControlState && Other)
```

Явное объявление · строки 15–15

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-160492"></a>

## FSubversionSourceControlState::GetHistorySize

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.cpp, строка 18 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS int32 FSubversionSourceControlState::GetHistorySize() const
```

Возвращает результат History.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает History.Num()
```

<a id="sym-160493"></a>

## FSubversionSourceControlState::GetHistoryItem

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.cpp, строка 23 · function

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FSubversionSourceControlState::GetHistoryItem(int32 HistoryIndex) const
```

AST · строки 23–27

```
25 Вызывает check(History.IsValidIndex(HistoryIndex))
26 Возвращает History[HistoryIndex]
```

<a id="sym-160494"></a>

## FSubversionSourceControlState::FindHistoryRevision

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.cpp, строка 29 · function

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FSubversionSourceControlState::FindHistoryRevision(int32 RevisionNumber) const
```

AST · строки 29–40

```
31 Цикл — for(auto Iter(History.CreateConstIterator()); Iter; Iter++)
33   Если ((*Iter)->GetRevisionNumber() == RevisionNumber)
35     Возвращает *Iter
39 Возвращает NULL
```

<a id="sym-160495"></a>

## FSubversionSourceControlState::FindHistoryRevision

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.cpp, строка 42 · function

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FSubversionSourceControlState::FindHistoryRevision(const FString & InRevision) const
```

AST · строки 42–53

```
44 Перебор — for(const auto& Revision : History)
46   Если (Revision->GetRevision() == InRevision)
48     Возвращает Revision
52 Возвращает NULL
```

<a id="sym-160496"></a>

## FSubversionSourceControlState::GetCurrentRevision

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.cpp, строка 55 · function

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FSubversionSourceControlState::GetCurrentRevision() const
```

Возвращает результат FindHistoryRevision с аргументами LocalRevNumber. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает FindHistoryRevision(LocalRevNumber)
```

<a id="sym-160497"></a>

## FSubversionSourceControlState::GetResolveInfo

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.cpp, строка 60 · function

```
ISourceControlState::FResolveInfo FSubversionSourceControlState::GetResolveInfo() const
```

AST · строки 60–63

```
62 Возвращает PendingResolveInfo
```

<a id="sym-160498"></a>

## FSubversionSourceControlState::GetIcon

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.cpp, строка 67 · function

```
FSlateIcon FSubversionSourceControlState::GetIcon() const
```

AST · строки 67–100

```
69 Если (LockState == ELockState::Locked)
71   Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.CheckedOut")
73 Иначе
73   Если (LockState == ELockState::LockedOther)
75     Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.CheckedOutByOtherUser", NAME_None, "RevisionControl.CheckedOutByOtherUserBadge")
77   Иначе
77     Если (!IsCurrent())
79       Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.NotAtHeadRevision")
82 Выбор ветви — switch (WorkingCopyState)
84   Ветка EWorkingCopyState::Added
85     Если (bCopied)
87       Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Branched")
89     Иначе
91       Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.OpenForAdd")
93   Ветка EWorkingCopyState::NotControlled
94     Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.NotInDepot")
95   Ветка EWorkingCopyState::Deleted
96     Возвращает FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.MarkedForDelete")
99 Возвращает FSlateIcon()
```

<a id="sym-160499"></a>

## FSubversionSourceControlState::GetDisplayName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.cpp, строка 104 · function

```
FText FSubversionSourceControlState::GetDisplayName() const
```

AST · строки 104–155

```
106 Если (LockState == ELockState::Locked)
108   Возвращает LOCTEXT("Locked", "Locked For Editing")
110 Иначе
110   Если (LockState == ELockState::LockedOther)
112     Возвращает FText::Format( LOCTEXT("LockedOther", "Locked by "), FText::FromString(LockUser) )
115 Выбор ветви — switch(WorkingCopyState)
117   Ветка EWorkingCopyState::Unknown
118     Возвращает LOCTEXT("Unknown", "Unknown")
119   Ветка EWorkingCopyState::Pristine
120     Возвращает LOCTEXT("Pristine", "Pristine")
121   Ветка EWorkingCopyState::Added
122     Если (bCopied)
124       Возвращает LOCTEXT("AddedWithHistory", "Added With History")
126     Иначе
128       Возвращает LOCTEXT("Added", "Added")
130   Ветка EWorkingCopyState::Deleted
131     Возвращает LOCTEXT("Deleted", "Deleted")
132   Ветка EWorkingCopyState::Modified
133     Возвращает LOCTEXT("Modified", "Modified")
134   Ветка EWorkingCopyState::Replaced
135     Возвращает LOCTEXT("Replaced", "Replaced")
136   Ветка EWorkingCopyState::Conflicted
137     Возвращает LOCTEXT("ContentsConflict", "Contents Conflict")
138   Ветка EWorkingCopyState::External
139     Возвращает LOCTEXT("External", "External")
140   Ветка EWorkingCopyState::Ignored
141     Возвращает LOCTEXT("Ignored", "Ignored")
142   Ветка EWorkingCopyState::Incomplete
143     Возвращает LOCTEXT("Incomplete", "Incomplete")
144   Ветка EWorkingCopyState::Merged
145     Возвращает LOCTEXT("Merged", "Merged")
146   Ветка EWorkingCopyState::NotControlled
147     Возвращает LOCTEXT("NotControlled", "Not Under Revision Control")
148   Ветка EWorkingCopyState::Obstructed
149     Возвращает LOCTEXT("Obstructed", "Obstructed By Other Type")
150   Ветка EWorkingCopyState::Missing
151     Возвращает LOCTEXT("Missing", "Missing")
154 Возвращает FText()
```

<a id="sym-160500"></a>

## FSubversionSourceControlState::GetDisplayTooltip

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.cpp, строка 157 · function

```
FText FSubversionSourceControlState::GetDisplayTooltip() const
```

AST · строки 157–206

```
159 Если (LockState == ELockState::Locked)
161   Возвращает LOCTEXT("Locked_Tooltip", "Locked for editing by current user")
163 Иначе
163   Если (LockState == ELockState::LockedOther)
165     Возвращает FText::Format( LOCTEXT("LockedOther_Tooltip", "Locked for editing by: {0}"), FText::FromString(LockUser) )
168 Выбор ветви — switch(WorkingCopyState)
170   Ветка EWorkingCopyState::Unknown
171     Возвращает LOCTEXT("Unknown_Tooltip", "Unknown revision control state")
172   Ветка EWorkingCopyState::Pristine
173     Возвращает LOCTEXT("Pristine_Tooltip", "There are no modifications")
174   Ветка EWorkingCopyState::Added
175     Если (bCopied)
177       Возвращает LOCTEXT("AddedWithHistory_Tooltip", "Item is scheduled for addition with history")
179     Иначе
181       Возвращает LOCTEXT("Added_Tooltip", "Item is scheduled for addition")
183   Ветка EWorkingCopyState::Deleted
184     Возвращает LOCTEXT("Deleted_Tooltip", "Item is scheduled for deletion")
185   Ветка EWorkingCopyState::Modified
186     Возвращает LOCTEXT("Modified_Tooltip", "Item has been modified")
187   Ветка EWorkingCopyState::Replaced
188     Возвращает LOCTEXT("Replaced_Tooltip", "Item has been replaced in this working copy. This means the file was scheduled for deletion, and then a new file with the same name was scheduled for addition in its place.")
189   Ветка EWorkingCopyState::Conflicted
190     Возвращает LOCTEXT("ContentsConflict_Tooltip", "The contents (as opposed to the properties) of the item conflict with updates received from the repository.")
191   Ветка EWorkingCopyState::External
192     Возвращает LOCTEXT("External_Tooltip", "Item is present because of an externals definition.")
193   Ветка EWorkingCopyState::Ignored
194     Возвращает LOCTEXT("Ignored_Tooltip", "Item is being ignored.")
195   Ветка EWorkingCopyState::Merged
196     Возвращает LOCTEXT("Merged_Tooltip", "Item has been merged.")
197   Ветка EWorkingCopyState::NotControlled
198     Возвращает LOCTEXT("NotControlled_Tooltip", "Item is not under version control.")
199   Ветка EWorkingCopyState::Obstructed
200     Возвращает LOCTEXT("ReplacedOther_Tooltip", "Item is versioned as one kind of object (file, directory, link), but has been replaced by a different kind of object.")
201   Ветка EWorkingCopyState::Missing
202     Возвращает LOCTEXT("Missing_Tooltip", "Item is missing (e.g., you moved or deleted it without using svn). This also indicates that a directory is incomplete (a checkout or update was interrupted).")
205 Возвращает FText()
```

<a id="sym-160501"></a>

## FSubversionSourceControlState::GetFilename

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.cpp, строка 208 · function

```
const FString & FSubversionSourceControlState::GetFilename() const
```

Границы Ctags · строки 208–211

```
210 Возвращает LocalFilename
```

<a id="sym-160502"></a>

## FSubversionSourceControlState::GetTimeStamp

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.cpp, строка 213 · function

```
const FDateTime & FSubversionSourceControlState::GetTimeStamp() const
```

Границы Ctags · строки 213–216

```
215 Возвращает TimeStamp
```

<a id="sym-160503"></a>

## FSubversionSourceControlState::CanCheckIn

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.cpp, строка 218 · function

```
bool FSubversionSourceControlState::CanCheckIn() const
```

AST · строки 218–221

```
220 Возвращает ( (LockState == ELockState::Locked) || (WorkingCopyState == EWorkingCopyState::Added) ) && !IsConflicted() && IsCurrent()
```

<a id="sym-160504"></a>

## FSubversionSourceControlState::CanCheckout

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.cpp, строка 223 · function

```
bool FSubversionSourceControlState::CanCheckout() const
```

AST · строки 223–226

```
225 Возвращает (WorkingCopyState == EWorkingCopyState::Pristine || WorkingCopyState == EWorkingCopyState::Modified) && LockState == ELockState::NotLocked
```

<a id="sym-160505"></a>

## FSubversionSourceControlState::IsCheckedOut

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.cpp, строка 228 · function

```
bool FSubversionSourceControlState::IsCheckedOut() const
```

Результат определяет оператор == для левого операнда LockState и правого операнда ELockState::Locked.

AST · строки 228–231

```
230 Возвращает LockState == ELockState::Locked
```

<a id="sym-160506"></a>

## FSubversionSourceControlState::IsCheckedOutOther

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.cpp, строка 233 · function

```
bool FSubversionSourceControlState::IsCheckedOutOther(FString * Who) const
```

AST · строки 233–240

```
235 Если (Who != NULL)
237   Записывает в *Who значение LockUser
239 Возвращает LockState == ELockState::LockedOther
```

<a id="sym-160507"></a>

## FSubversionSourceControlState::IsCurrent

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.cpp, строка 242 · function

```
bool FSubversionSourceControlState::IsCurrent() const
```

Возвращает результат применения оператора ! к bNewerVersionOnServer.

AST · строки 242–245

```
244 Возвращает !bNewerVersionOnServer
```

<a id="sym-160508"></a>

## FSubversionSourceControlState::IsSourceControlled

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.cpp, строка 247 · function

```
bool FSubversionSourceControlState::IsSourceControlled() const
```

AST · строки 247–250

```
249 Возвращает WorkingCopyState != EWorkingCopyState::NotControlled && WorkingCopyState != EWorkingCopyState::Unknown && WorkingCopyState != EWorkingCopyState::NotAWorkingCopy
```

<a id="sym-160509"></a>

## FSubversionSourceControlState::IsAdded

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.cpp, строка 252 · function

```
bool FSubversionSourceControlState::IsAdded() const
```

Результат определяет оператор == для левого операнда WorkingCopyState и правого операнда EWorkingCopyState::Added.

AST · строки 252–255

```
254 Возвращает WorkingCopyState == EWorkingCopyState::Added
```

<a id="sym-160510"></a>

## FSubversionSourceControlState::IsDeleted

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.cpp, строка 257 · function

```
bool FSubversionSourceControlState::IsDeleted() const
```

Результат определяет оператор == для левого операнда WorkingCopyState и правого операнда EWorkingCopyState::Deleted.

AST · строки 257–260

```
259 Возвращает WorkingCopyState == EWorkingCopyState::Deleted
```

<a id="sym-160511"></a>

## FSubversionSourceControlState::IsIgnored

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.cpp, строка 262 · function

```
bool FSubversionSourceControlState::IsIgnored() const
```

Результат определяет оператор == для левого операнда WorkingCopyState и правого операнда EWorkingCopyState::Ignored.

AST · строки 262–265

```
264 Возвращает WorkingCopyState == EWorkingCopyState::Ignored
```

<a id="sym-160512"></a>

## FSubversionSourceControlState::CanEdit

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.cpp, строка 267 · function

```
bool FSubversionSourceControlState::CanEdit() const
```

AST · строки 267–270

```
269 Возвращает LockState == ELockState::Locked || WorkingCopyState == EWorkingCopyState::Added
```

<a id="sym-160513"></a>

## FSubversionSourceControlState::CanDelete

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.cpp, строка 272 · function

```
bool FSubversionSourceControlState::CanDelete() const
```

AST · строки 272–275

```
274 Возвращает !IsCheckedOutOther() && IsSourceControlled() && IsCurrent()
```

<a id="sym-160514"></a>

## FSubversionSourceControlState::IsUnknown

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.cpp, строка 277 · function

```
bool FSubversionSourceControlState::IsUnknown() const
```

Результат определяет оператор == для левого операнда WorkingCopyState и правого операнда EWorkingCopyState::Unknown.

AST · строки 277–280

```
279 Возвращает WorkingCopyState == EWorkingCopyState::Unknown
```

<a id="sym-160515"></a>

## FSubversionSourceControlState::IsModified

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.cpp, строка 282 · function

```
bool FSubversionSourceControlState::IsModified() const
```

AST · строки 282–285

```
284 Возвращает WorkingCopyState == EWorkingCopyState::Modified || WorkingCopyState == EWorkingCopyState::Merged || WorkingCopyState == EWorkingCopyState::Obstructed || WorkingCopyState == EWorkingCopyState::Conflicted
```

<a id="sym-160516"></a>

## FSubversionSourceControlState::CanAdd

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.cpp, строка 287 · function

```
bool FSubversionSourceControlState::CanAdd() const
```

Результат определяет оператор == для левого операнда WorkingCopyState и правого операнда EWorkingCopyState::NotControlled.

AST · строки 287–290

```
289 Возвращает WorkingCopyState == EWorkingCopyState::NotControlled
```

<a id="sym-160517"></a>

## FSubversionSourceControlState::CanRevert

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.cpp, строка 292 · function

```
bool FSubversionSourceControlState::CanRevert() const
```

Возвращает результат CanCheckIn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–295

```
294 Возвращает CanCheckIn()
```

<a id="sym-160518"></a>

## FSubversionSourceControlState::FSubversionSourceControlState

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 46 · function

```
FSubversionSourceControlState::FSubversionSourceControlState(const FString & InLocalFilename)
```

AST · строки 46–56

```
47 Инициализирует — : LocalFilename(InLocalFilename) , LocalRevNumber(INVALID_REVISION) , PendingMergeBaseFileRevNumber(INVALID_REVISION) , bNewerVersionOnServer(false) , WorkingCopyState(EWorkingCopyState::Unknown) , LockState(ELockState::Unknown) , TimeStamp(0) , bCopied(false)
55 Пустое тело функции.
```

<a id="sym-160519"></a>

## FSubversionSourceControlState::FSubversionSourceControlState

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 58 · prototype

```
FSubversionSourceControlState::FSubversionSourceControlState()
```

[Разбор связанной реализации](symbols-0161.md#sym-160487)

<a id="sym-160520"></a>

## FSubversionSourceControlState::FSubversionSourceControlState

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 59 · prototype

```
FSubversionSourceControlState::FSubversionSourceControlState(const FSubversionSourceControlState & Other)
```

[Разбор связанной реализации](symbols-0161.md#sym-160488)

<a id="sym-160521"></a>

## FSubversionSourceControlState::FSubversionSourceControlState

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 60 · prototype

```
FSubversionSourceControlState::FSubversionSourceControlState(FSubversionSourceControlState && Other)
```

[Разбор связанной реализации](symbols-0161.md#sym-160489)

<a id="sym-160522"></a>

## FSubversionSourceControlState::operator =

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 61 · prototype

```
FSubversionSourceControlState & FSubversionSourceControlState::operator =(const FSubversionSourceControlState & Other)
```

[Разбор связанной реализации](symbols-0161.md#sym-160490)

<a id="sym-160523"></a>

## FSubversionSourceControlState::operator =

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 62 · prototype

```
FSubversionSourceControlState & FSubversionSourceControlState::operator =(FSubversionSourceControlState && Other)
```

[Разбор связанной реализации](symbols-0161.md#sym-160491)

<a id="sym-160524"></a>

## FSubversionSourceControlState::GetHistorySize

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 65 · prototype

```
int32 FSubversionSourceControlState::GetHistorySize() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160492)

Комментарий исходника

```
ISourceControlState interface
```

<a id="sym-160525"></a>

## FSubversionSourceControlState::GetHistoryItem

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 66 · prototype

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FSubversionSourceControlState::GetHistoryItem(int32 HistoryIndex) const
```

[Разбор связанной реализации](symbols-0161.md#sym-160493)

<a id="sym-160526"></a>

## FSubversionSourceControlState::FindHistoryRevision

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 67 · prototype

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FSubversionSourceControlState::FindHistoryRevision(int32 RevisionNumber) const
```

[Разбор связанной реализации](symbols-0161.md#sym-160494)

<a id="sym-160527"></a>

## FSubversionSourceControlState::FindHistoryRevision

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 68 · prototype

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FSubversionSourceControlState::FindHistoryRevision(const FString & InRevision) const
```

[Разбор связанной реализации](symbols-0161.md#sym-160495)

<a id="sym-160528"></a>

## FSubversionSourceControlState::GetCurrentRevision

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 69 · prototype

```
TSharedPtr<class ISourceControlRevision,ESPMode::ThreadSafe> FSubversionSourceControlState::GetCurrentRevision() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160496)

<a id="sym-160529"></a>

## FSubversionSourceControlState::GetResolveInfo

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 70 · prototype

```
FResolveInfo FSubversionSourceControlState::GetResolveInfo() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160497)

<a id="sym-160530"></a>

## FSubversionSourceControlState::GetIcon

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 72 · prototype

```
FSlateIcon FSubversionSourceControlState::GetIcon() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160498)

<a id="sym-160531"></a>

## FSubversionSourceControlState::GetDisplayName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 74 · prototype

```
FText FSubversionSourceControlState::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160499)

<a id="sym-160532"></a>

## FSubversionSourceControlState::GetDisplayTooltip

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 75 · prototype

```
FText FSubversionSourceControlState::GetDisplayTooltip() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160500)

<a id="sym-160533"></a>

## FSubversionSourceControlState::GetFilename

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 76 · prototype

```
const FString & FSubversionSourceControlState::GetFilename() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160501)

<a id="sym-160534"></a>

## FSubversionSourceControlState::GetTimeStamp

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 77 · prototype

```
const FDateTime & FSubversionSourceControlState::GetTimeStamp() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160502)

<a id="sym-160535"></a>

## FSubversionSourceControlState::CanCheckIn

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 78 · prototype

```
bool FSubversionSourceControlState::CanCheckIn() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160503)

<a id="sym-160536"></a>

## FSubversionSourceControlState::CanCheckout

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 79 · prototype

```
bool FSubversionSourceControlState::CanCheckout() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160504)

<a id="sym-160537"></a>

## FSubversionSourceControlState::IsCheckedOut

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 80 · prototype

```
bool FSubversionSourceControlState::IsCheckedOut() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160505)

<a id="sym-160538"></a>

## FSubversionSourceControlState::IsCheckedOutOther

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 81 · prototype

```
bool FSubversionSourceControlState::IsCheckedOutOther(FString * Who=NULL) const
```

[Разбор связанной реализации](symbols-0161.md#sym-160506)

<a id="sym-160539"></a>

## FSubversionSourceControlState::IsCheckedOutInOtherBranch

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 82 · function

```
bool FSubversionSourceControlState::IsCheckedOutInOtherBranch(const FString & CurrentBranch=FString ()) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 82–82

```
82 Возвращает false
```

<a id="sym-160540"></a>

## FSubversionSourceControlState::IsModifiedInOtherBranch

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 83 · function

```
bool FSubversionSourceControlState::IsModifiedInOtherBranch(const FString & CurrentBranch=FString ()) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 83–83

```
83 Возвращает false
```

<a id="sym-160541"></a>

## FSubversionSourceControlState::IsCheckedOutOrModifiedInOtherBranch

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 84 · function

```
bool FSubversionSourceControlState::IsCheckedOutOrModifiedInOtherBranch(const FString & CurrentBranch=FString ()) const
```

AST · строки 84–84

```
84 Возвращает IsCheckedOutInOtherBranch(CurrentBranch) || IsModifiedInOtherBranch(CurrentBranch)
```

<a id="sym-160542"></a>

## FSubversionSourceControlState::GetCheckedOutBranches

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 85 · function

```
TArray<FString> FSubversionSourceControlState::GetCheckedOutBranches() const
```

AST · строки 85–85

```
85 Возвращает TArray<FString>()
```

<a id="sym-160543"></a>

## FSubversionSourceControlState::GetOtherUserBranchCheckedOuts

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 86 · function

```
FString FSubversionSourceControlState::GetOtherUserBranchCheckedOuts() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает FString()
```

<a id="sym-160544"></a>

## FSubversionSourceControlState::GetOtherBranchHeadModification

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 87 · function

```
bool FSubversionSourceControlState::GetOtherBranchHeadModification(FString & HeadBranchOut,FString & ActionOut,int32 & HeadChangeListOut) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 87–87

```
87 Возвращает false
```

<a id="sym-160545"></a>

## FSubversionSourceControlState::IsCurrent

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 88 · prototype

```
bool FSubversionSourceControlState::IsCurrent() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160507)

<a id="sym-160546"></a>

## FSubversionSourceControlState::IsSourceControlled

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 89 · prototype

```
bool FSubversionSourceControlState::IsSourceControlled() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160508)

<a id="sym-160547"></a>

## FSubversionSourceControlState::IsAdded

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 90 · prototype

```
bool FSubversionSourceControlState::IsAdded() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160509)

<a id="sym-160548"></a>

## FSubversionSourceControlState::IsDeleted

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 91 · prototype

```
bool FSubversionSourceControlState::IsDeleted() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160510)

<a id="sym-160549"></a>

## FSubversionSourceControlState::IsIgnored

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 92 · prototype

```
bool FSubversionSourceControlState::IsIgnored() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160511)

<a id="sym-160550"></a>

## FSubversionSourceControlState::CanEdit

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 93 · prototype

```
bool FSubversionSourceControlState::CanEdit() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160512)

<a id="sym-160551"></a>

## FSubversionSourceControlState::IsUnknown

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 94 · prototype

```
bool FSubversionSourceControlState::IsUnknown() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160514)

<a id="sym-160552"></a>

## FSubversionSourceControlState::IsModified

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 95 · prototype

```
bool FSubversionSourceControlState::IsModified() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160515)

<a id="sym-160553"></a>

## FSubversionSourceControlState::CanAdd

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 96 · prototype

```
bool FSubversionSourceControlState::CanAdd() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160516)

<a id="sym-160554"></a>

## FSubversionSourceControlState::CanDelete

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 97 · prototype

```
bool FSubversionSourceControlState::CanDelete() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160513)

<a id="sym-160555"></a>

## FSubversionSourceControlState::CanRevert

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlState.h, строка 98 · prototype

```
bool FSubversionSourceControlState::CanRevert() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160517)

<a id="sym-160556"></a>

## FSVNScopedTempFile::FSVNScopedTempFile

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.cpp, строка 23 · function

```
FSVNScopedTempFile::FSVNScopedTempFile(const FText & InText)
```

AST · строки 23–30

```
25 Записывает в Filename значение FPaths::CreateTempFilename(*FPaths::ProjectLogDir(), TEXT("SVN-Temp"), TEXT(".txt"))
26 Если (!FFileHelper::SaveStringToFile(InText.ToString(), *Filename, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM))
28   Вызывает UE_LOGF(LogSourceControl, Error, "Failed to write to temp file: %ls", *Filename)
```

<a id="sym-160557"></a>

## FSVNScopedTempFile::FSVNScopedTempFile

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.cpp, строка 32 · function

```
FSVNScopedTempFile::FSVNScopedTempFile(const FString & InText)
```

AST · строки 32–39

```
34 Записывает в Filename значение FPaths::CreateTempFilename( *FPaths::ProjectLogDir(), TEXT("SVN-Temp"), TEXT( ".txt" ) )
35 Если (!FFileHelper::SaveStringToFile(InText, *Filename, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM))
37   Вызывает UE_LOGF(LogSourceControl, Error, "Failed to write to temp file: %ls", *Filename)
```

<a id="sym-160558"></a>

## FSVNScopedTempFile::~FSVNScopedTempFile

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.cpp, строка 41 · function

```
FSVNScopedTempFile::~FSVNScopedTempFile()
```

AST · строки 41–50

```
43 Если (FPaths::FileExists(Filename))
45   Если (!FPlatformFileManager::Get().GetPlatformFile().DeleteFile(*Filename))
47     Вызывает UE_LOGF(LogSourceControl, Error, "Failed to delete temp file: %ls", *Filename)
```

<a id="sym-160559"></a>

## FSVNScopedTempFile::GetFilename

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.cpp, строка 52 · function

```
const FString & FSVNScopedTempFile::GetFilename() const
```

Границы Ctags · строки 52–55

```
54 Возвращает Filename
```

<a id="sym-160560"></a>

## SubversionSourceControlUtils::DetectSubversionPath

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.cpp, строка 60 · function

```
FString SubversionSourceControlUtils::DetectSubversionPath()
```

AST · строки 60–165

```
62 Ветка препроцессора — #if PLATFORM_WINDOWS
63   Объявляет — const TCHAR* SVNExecutableName = TEXT("svn.exe");
64   Ветка препроцессора — #else
65     Объявляет — const TCHAR* SVNExecutableName = TEXT("svn");
68 Объявляет — const FSubversionSourceControlSettings& Settings = FModuleManager::GetModulePtr<FSubversionSourceControlModule>("SubversionSourceControl")->AccessSettings();
70 Объявляет — FString SVNPath = Settings.GetExecutableOverride();
71 Если (!SVNPath.IsEmpty())
74   Вызывает FPaths::NormalizeFilename(SVNPath)
75   Записывает в SVNPath значение FPaths::Combine(FPaths::GetPath(SVNPath), SVNExecutableName)
77   Если (FPaths::FileExists(SVNPath))
79     Вызывает UE_LOGF(LogSourceControl, Log, "Using user-supplied path %ls for svn operations", *FPaths::ConvertRelativePathToFull(SVNPath))
80     Возвращает SVNPath
83   Вызывает UE_LOGF(LogSourceControl, Log, "Specified svn executable (%ls) does not exist. Falling back to default behaviour.", *SVNPath)
86 Объявляет — const bool bLaunchDetached = false;
87 Объявляет — const bool bLaunchHidden = true;
89 Ветка препроцессора — #if PLATFORM_WINDOWS
90   Объявляет — const TCHAR* Command[] = { TEXT("where"), SVNExecutableName };
91   Объявляет — const FString DefaultPath = FPaths::EngineDir() / TEXT("Binaries/ThirdParty/svn") / FPlatformProcess::GetBinariesSubdirectory() / SVNExecutableName;
92   Ветка препроцессора — #elif PLATFORM_MAC
93     Объявляет — const TCHAR* Command[] = { TEXT("/usr/bin/which"), SVNExecutableName };
94     Объявляет — const FString DefaultPath = FPaths::EngineDir() / TEXT("Binaries/ThirdParty/svn") / FPlatformProcess::GetBinariesSubdirectory() / TEXT("bin") / SVNExecutableName;
95     Объявляет — const FString UsrLocalPath = FString(TEXT("/usr/local/bin")) / SVNExecutableName;
96     Ветка препроцессора — #else
97       Объявляет — const TCHAR* Command[] = { TEXT("/usr/bin/which"), SVNExecutableName };
98       Объявляет — const FString DefaultPath = FString(TEXT("/usr/bin")) / SVNExecutableName;
103 Объявляет — void* ReadPipe = nullptr, *WritePipe = nullptr;
104 Вызывает FPlatformProcess::CreatePipe(ReadPipe, WritePipe)
106 Объявляет — FProcHandle ProcHandle = FPlatformProcess::CreateProc(Command[0], Command[1], bLaunchDetached, bLaunchHidden, bLaunchHidden, NULL, 0, NULL, WritePipe);
107 Если (ProcHandle.IsValid())
109   Вызывает FPlatformProcess::WaitForProc(ProcHandle)
110   Записывает в SVNPath значение FPlatformProcess::ReadPipe(ReadPipe)
113   Объявляет — int32 NewLine = INDEX_NONE;
114   Если (SVNPath.FindChar('\n', NewLine))
116     Вызывает SVNPath.LeftInline(NewLine)
119 Вызывает FPlatformProcess::ClosePipe(ReadPipe, WritePipe)
120 Вызывает FPlatformProcess::CloseProc(ProcHandle)
123 Объявляет — bool bPathIsValid = !SVNPath.IsEmpty() && FPaths::FileExists(SVNPath);
125 Ветка препроцессора — #if PLATFORM_MAC
128   Если (!bPathIsValid && (FPaths::FileExists(UsrLocalPath)))
130     Записывает в SVNPath значение UsrLocalPath
131     Записывает в bPathIsValid значение true
135   Если (SVNPath == TEXT("/usr/bin/svn"))
137     Объявляет — void* ReadPipe = nullptr, *WritePipe = nullptr;
138     Вызывает FPlatformProcess::CreatePipe(ReadPipe, WritePipe)
141     Объявляет — FProcHandle DevToolsProc = FPlatformProcess::CreateProc(TEXT("/usr/bin/svn"), TEXT("--version"), bLaunchDetached, bLaunchHidden, bLaunchHidden, NULL, 0, NULL, WritePipe);
142     Если (DevToolsProc.IsValid())
144       Вызывает FPlatformProcess::WaitForProc(DevToolsProc)
146       Объявляет — int32 ReturnCode = 0;
147       Если (!FPlatformProcess::GetProcReturnCode(DevToolsProc, &ReturnCode) || ReturnCode != 0)
149         Записывает в bPathIsValid значение false
152     Вызывает FPlatformProcess::ClosePipe(ReadPipe, WritePipe)
153     Вызывает FPlatformProcess::CloseProc(DevToolsProc)
157 Если (!bPathIsValid)
159   Вызывает UE_LOGF(LogSourceControl, Log, "Unable to detect system-level svn binary.")
160   Записывает в SVNPath значение DefaultPath
163 Вызывает UE_LOGF(LogSourceControl, Log, "Using path %ls for svn operations", *FPaths::ConvertRelativePathToFull(SVNPath))
164 Возвращает SVNPath
```

<a id="sym-160561"></a>

## SubversionSourceControlUtils::RunCommandInternal

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.cpp, строка 167 · function

```
bool SubversionSourceControlUtils::RunCommandInternal(const FString & InCommand,const TArray<FString> & InFiles,const TArray<FString> & InParameters,FString & OutResults,TArray<FString> & OutErrorMessages,const FString & UserName,const FString & Password)
```

AST · строки 167–212

```
169 Объявляет — int32 ReturnCode = 0;
170 Объявляет — FString StdError;
171 Объявляет — FString FullCommand = InCommand;
173 Цикл — for (int32 Index = 0; Index < InParameters.Num(); Index++)
175   Обновляет FullCommand операцией += с TEXT(" ")
176   Обновляет FullCommand операцией += с InParameters[Index]
179 Цикл — for (int32 Index = 0; Index < InFiles.Num(); Index++)
181   Обновляет FullCommand операцией += с TEXT(" \"") + InFiles[Index] + TEXT("\"")
185 Обновляет FullCommand операцией += с TEXT(" --non-interactive")
188 Обновляет FullCommand операцией += с TEXT(" --trust-server-cert")
190 Если (UserName.Len() > 0)
192   Обновляет FullCommand операцией += с FString::Printf(TEXT(" --username %s"), *UserName)
196 Вызывает UE_LOGF(LogSourceControl, Log, "Attempting \"svn %ls --password ********\"", *FullCommand)
198 Если (Password.Len() > 0)
200   Обновляет FullCommand операцией += с FString::Printf(TEXT(" --password \"%s\""), *Password)
203 Объявляет — static const FString SVNBinaryPath = DetectSubversionPath();
204 Вызывает FPlatformProcess::ExecProcess(*SVNBinaryPath, *FullCommand, &ReturnCode, &OutResults, &StdError)
207 Объявляет — TArray<FString> Errors;
208 Вызывает StdError.ParseIntoArray(Errors, LINE_TERMINATOR, true)
209 Вызывает OutErrorMessages.Append(MoveTemp(Errors))
211 Возвращает ReturnCode == 0
```

<a id="sym-160562"></a>

## SubversionSourceControlUtils::RunCommand

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.cpp, строка 214 · function

```
bool SubversionSourceControlUtils::RunCommand(const FString & InCommand,const TArray<FString> & InFiles,const TArray<FString> & InParameters,TArray<FXmlFile> & OutXmlResults,TArray<FString> & OutErrorMessages,const FString & UserName,const FString & Password)
```

AST · строки 214–256

```
216 Объявляет — bool bResult = true;
218 Объявляет — TArray<FString> Parameters = InParameters;
219 Вызывает Parameters.Add(TEXT("--xml"))
221 Если (InFiles.Num() > 0)
224   Объявляет — int32 FileCount = 0;
225   Цикл с условием — while(FileCount < InFiles.Num())
227     Объявляет — TArray<FString> FilesInBatch;
228     Цикл — for(int32 FileIndex = 0; FileCount < InFiles.Num() && FileIndex < SubversionSourceControlConstants::MaxFilesPerBatch; FileIndex++, FileCount++)
230       Вызывает FilesInBatch.Add(InFiles[FileCount])
233     Объявляет — FString Results;
234     Объявляет — const bool bThisResult = RunCommandInternal(InCommand, FilesInBatch, Parameters, Results, OutErrorMessages, UserName, Password);
235     Обновляет bResult операцией &= с bThisResult
236     Если (bThisResult)
238       Объявляет — FXmlFile* XmlFile = new (OutXmlResults) FXmlFile();
239       Обновляет bResult операцией &= с XmlFile->LoadFile(Results, EConstructMethod::ConstructFromBuffer)
243 Иначе
245   Объявляет — FString Results;
246   Объявляет — const bool bThisResult = RunCommandInternal(InCommand, InFiles, Parameters, Results, OutErrorMessages, UserName, Password);
247   Обновляет bResult операцией &= с bThisResult
248   Если (bThisResult)
250     Объявляет — FXmlFile* XmlFile = new (OutXmlResults) FXmlFile();
251     Обновляет bResult операцией &= с XmlFile->LoadFile(Results, EConstructMethod::ConstructFromBuffer)
255 Возвращает bResult
```

<a id="sym-160563"></a>

## SubversionSourceControlUtils::RunAtomicCommand

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.cpp, строка 258 · function

```
bool SubversionSourceControlUtils::RunAtomicCommand(const FString & InCommand,const TArray<FString> & InFiles,const TArray<FString> & InParameters,TArray<FString> & OutResults,TArray<FString> & OutErrorMessages,const FString & UserName,const FString & Password)
```

AST · строки 258–269

```
260 Вызывает check(InFiles.Num() < SubversionSourceControlConstants::MaxFilesPerBatch)
262 Объявляет — FString Results;
263 Если ( RunCommandInternal(InCommand, InFiles, InParameters, Results, OutErrorMessages, UserName, Password) )
265   Вызывает Results.ParseIntoArray(OutResults, LINE_TERMINATOR, true)
266   Возвращает true
268 Возвращает false
```

<a id="sym-160564"></a>

## SubversionSourceControlUtils::RunCommand

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.cpp, строка 271 · function

```
bool SubversionSourceControlUtils::RunCommand(const FString & InCommand,const TArray<FString> & InFiles,const TArray<FString> & InParameters,TArray<FString> & OutResults,TArray<FString> & OutErrorMessages,const FString & UserName,const FString & Password)
```

AST · строки 271–300

```
273 Объявляет — bool bResult = true;
275 Если (InFiles.Num() > 0)
278   Объявляет — int32 FileCount = 0;
279   Цикл с условием — while(FileCount < InFiles.Num())
281     Объявляет — TArray<FString> FilesInBatch;
282     Цикл — for(int32 FileIndex = 0; FileCount < InFiles.Num() && FileIndex < SubversionSourceControlConstants::MaxFilesPerBatch; FileIndex++, FileCount++)
284       Вызывает FilesInBatch.Add(InFiles[FileCount])
287     Объявляет — FString Results;
288     Обновляет bResult операцией &= с RunCommandInternal(InCommand, FilesInBatch, InParameters, Results, OutErrorMessages, UserName, Password)
289     Вызывает Results.ParseIntoArray(OutResults, LINE_TERMINATOR, true)
292 Иначе
294   Объявляет — FString Results;
295   Обновляет bResult операцией &= с RunCommandInternal(InCommand, InFiles, InParameters, Results, OutErrorMessages, UserName, Password)
296   Вызывает Results.ParseIntoArray(OutResults, LINE_TERMINATOR, true)
299 Возвращает bResult
```

<a id="sym-160565"></a>

## SubversionSourceControlUtils::GetWorkingCopyState

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.cpp, строка 303 · function

```
EWorkingCopyState::Type SubversionSourceControlUtils::GetWorkingCopyState(const FString & InValue)
```

AST · строки 303–324

```
305 Объявляет — static TMap<FString, EWorkingCopyState::Type> ValueStateMap;
306 Если (ValueStateMap.Num() == 0)
308   Вызывает ValueStateMap.Add(TEXT("none"), EWorkingCopyState::Unknown)
309   Вызывает ValueStateMap.Add(TEXT("normal"), EWorkingCopyState::Pristine)
310   Вызывает ValueStateMap.Add(TEXT("added"), EWorkingCopyState::Added)
311   Вызывает ValueStateMap.Add(TEXT("conflicted"), EWorkingCopyState::Conflicted)
312   Вызывает ValueStateMap.Add(TEXT("deleted"), EWorkingCopyState::Deleted)
313   Вызывает ValueStateMap.Add(TEXT("external"), EWorkingCopyState::External)
314   Вызывает ValueStateMap.Add(TEXT("ignored"), EWorkingCopyState::Ignored)
315   Вызывает ValueStateMap.Add(TEXT("incomplete"), EWorkingCopyState::Incomplete)
316   Вызывает ValueStateMap.Add(TEXT("merged"), EWorkingCopyState::Merged)
317   Вызывает ValueStateMap.Add(TEXT("missing"), EWorkingCopyState::Missing)
318   Вызывает ValueStateMap.Add(TEXT("modified"), EWorkingCopyState::Modified)
319   Вызывает ValueStateMap.Add(TEXT("obstructed"), EWorkingCopyState::Obstructed)
320   Вызывает ValueStateMap.Add(TEXT("unversioned"), EWorkingCopyState::NotControlled)
323 Возвращает ValueStateMap.FindRef(InValue)
```

<a id="sym-160566"></a>

## SubversionSourceControlUtils::GetLockState

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.cpp, строка 327 · function

```
ELockState::Type SubversionSourceControlUtils::GetLockState(const FString & InOwner,const FString & InUserName)
```

AST · строки 327–341

```
329 Если (InOwner.Len() == 0)
331   Возвращает ELockState::NotLocked
333 Иначе
333   Если (InOwner == InUserName)
335     Возвращает ELockState::Locked
337   Иначе
339     Возвращает ELockState::LockedOther
```

<a id="sym-160567"></a>

## SubversionSourceControlUtils::TranslateAction

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.cpp, строка 343 · function

```
FString SubversionSourceControlUtils::TranslateAction(const FString & InAction)
```

AST · строки 343–355

```
345 Объявляет — static TMap<FString, FString> ActionActionMap;
346 Если (ActionActionMap.Num() == 0)
348   Вызывает ActionActionMap.Add(TEXT("A"), TEXT("add"))
349   Вызывает ActionActionMap.Add(TEXT("D"), TEXT("delete"))
350   Вызывает ActionActionMap.Add(TEXT("R"), TEXT("replace"))
351   Вызывает ActionActionMap.Add(TEXT("M"), TEXT("edit"))
354 Возвращает ActionActionMap.FindRef(InAction)
```

<a id="sym-160568"></a>

## SubversionSourceControlUtils::GetDate

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.cpp, строка 357 · function

```
FDateTime SubversionSourceControlUtils::GetDate(const FString & InDateString)
```

AST · строки 357–378

```
360 Объявляет — FString TrimmedDate = InDateString.Replace(TEXT("T"), TEXT(" "));
361 Записывает в TrimmedDate значение TrimmedDate.Replace(TEXT("Z"), TEXT(" "))
362 Записывает в TrimmedDate значение TrimmedDate.Replace(TEXT("-"), TEXT(" "))
363 Записывает в TrimmedDate значение TrimmedDate.Replace(TEXT(":"), TEXT(" "))
364 Записывает в TrimmedDate значение TrimmedDate.Replace(TEXT("."), TEXT(" "))
366 Объявляет — TArray<FString> Tokens;
367 Вызывает TrimmedDate.ParseIntoArray(Tokens, TEXT(" "), true)
369 Объявляет — int32 Year = FMath::Clamp(Tokens.Num() > 0 ? FCString::Atoi(*Tokens[0]) : 0, 0, 9999);
370 Объявляет — int32 Month = FMath::Clamp(Tokens.Num() > 1 ? FCString::Atoi(*Tokens[1]) : 0, 1, 12);
371 Объявляет — int32 Day = FMath::Clamp(Tokens.Num() > 2 ? FCString::Atoi(*Tokens[2]) : 0, 1, FDateTime::DaysInMonth(Year, Month));
372 Объявляет — int32 Hour = FMath::Clamp(Tokens.Num() > 3 ? FCString::Atoi(*Tokens[3]) : 0, 0, 23);
373 Объявляет — int32 Minute = FMath::Clamp(Tokens.Num() > 4 ? FCString::Atoi(*Tokens[4]) : 0, 0, 59);
374 Объявляет — int32 Second = FMath::Clamp(Tokens.Num() > 5 ? FCString::Atoi(*Tokens[5]) : 0, 0, 59);
375 Объявляет — int32 Millisecond = FMath::Clamp(Tokens.Num() > 6 ? (int32)((1.0f / (float)FCString::Atof(*Tokens[6])) * 1000.0f) : 0, 0, 1000);
377 Возвращает FDateTime( Year, Month, Day, Hour, Minute, Second, Millisecond )
```

<a id="sym-160569"></a>

## SubversionSourceControlUtils::GetRepoName

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.cpp, строка 381 · function

```
FString SubversionSourceControlUtils::GetRepoName(const FString & InFilename,const FString & UserName)
```

AST · строки 381–443

```
383 Объявляет — FString Result;
384 Объявляет — TArray<FXmlFile> ResultsXml;
385 Объявляет — TArray<FString> ErrorMessages;
387 Объявляет — TArray<FString> Files;
388 Вызывает Files.Add(InFilename)
390 Если (RunCommand(TEXT("info"), Files, TArray<FString>(), ResultsXml, ErrorMessages, UserName))
392   Объявляет — static const FString Info(TEXT("info"));
393   Объявляет — static const FString Entry(TEXT("entry"));
394   Объявляет — static const FString Url(TEXT("url"));
395   Объявляет — static const FString Repository(TEXT("repository"));
396   Объявляет — static const FString Root(TEXT("root"));
398   Цикл — for(auto ResultIt(ResultsXml.CreateConstIterator()); ResultIt; ResultIt++)
400     Объявляет — const FXmlNode* InfoNode = ResultIt->GetRootNode();
401     Если (InfoNode == NULL || InfoNode->GetTag() != Info)
403       Переходит к следующей итерации — continue;
406     Объявляет — const FXmlNode* EntryNode = InfoNode->FindChildNode(Entry);
407     Если (EntryNode == NULL)
409       Переходит к следующей итерации — continue;
412     Объявляет — const FXmlNode* URLNode = EntryNode->FindChildNode(Url);
413     Если (URLNode == NULL)
415       Переходит к следующей итерации — continue;
418     Объявляет — FString URL = URLNode->GetContent();
420     Объявляет — const FXmlNode* RepositoryNode = EntryNode->FindChildNode(Repository);
421     Если (RepositoryNode == NULL)
423       Переходит к следующей итерации — continue;
426     Объявляет — const FXmlNode* RootNode = RepositoryNode->FindChildNode(Root);
427     Если (RootNode == NULL)
429       Переходит к следующей итерации — continue;
432     Объявляет — FString RootStr = RootNode->GetContent();
433     Объявляет — const int32 RootLength = RootStr.Len();
434     Если (URL.Left(RootLength) == RootStr)
436       Записывает в Result значение URL.Right(URL.Len() - RootLength)
437       Выходит из ближайшего цикла или switch — break;
442 Возвращает Result
```

<a id="sym-160570"></a>

## SubversionSourceControlUtils::ParseLogResults

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.cpp, строка 445 · function

```
void SubversionSourceControlUtils::ParseLogResults(const FString & InFilename,const TArray<FXmlFile> & ResultsXml,const FString & UserName,FHistoryOutput & OutHistory)
```

AST · строки 445–550

```
447 Объявляет — static const FString Log(TEXT("log"));
448 Объявляет — static const FString LogEntry(TEXT("logentry"));
449 Объявляет — static const FString Revision(TEXT("revision"));
450 Объявляет — static const FString Msg(TEXT("msg"));
451 Объявляет — static const FString Author(TEXT("author"));
452 Объявляет — static const FString Date(TEXT("date"));
453 Объявляет — static const FString Paths(TEXT("paths"));
454 Объявляет — static const FString Path(TEXT("path"));
455 Объявляет — static const FString Kind(TEXT("kind"));
456 Объявляет — static const FString File(TEXT("file"));
457 Объявляет — static const FString Action(TEXT("action"));
458 Объявляет — static const FString CopyFrom_Path(TEXT("copyfrom-path"));
459 Объявляет — static const FString CopyFrom_Rev(TEXT("copyfrom-rev"));
461 Цикл — for(auto ResultIt(ResultsXml.CreateConstIterator()); ResultIt; ResultIt++)
463   Объявляет — const FXmlNode* LogNode = ResultIt->GetRootNode();
464   Если (LogNode != NULL && LogNode->GetTag() == Log)
466     Объявляет — TArray< TSharedRef<FSubversionSourceControlRevision, ESPMode::ThreadSafe> > Revisions;
469     Объявляет — FString RepoName = GetRepoName(InFilename, UserName);
471     Объявляет — const TArray<FXmlNode*> LogChildren = LogNode->GetChildrenNodes();
472     Цикл — for(auto LogEntryIter(LogChildren.CreateConstIterator()); LogEntryIter; LogEntryIter++)
474       Объявляет — const FXmlNode* LogEntryNode = *LogEntryIter;
475       Если (LogEntryNode == NULL || LogEntryNode->GetTag() != LogEntry)
477         Переходит к следующей итерации — continue;
480       Объявляет — TSharedRef<FSubversionSourceControlRevision, ESPMode::ThreadSafe> SourceControlRevision = MakeShareable(new FSubversionSourceControlRevision);
481       Вызывает Revisions.Add(SourceControlRevision)
483       Записывает в SourceControlRevision->Filename значение InFilename
484       Записывает в SourceControlRevision->Revision значение LogEntryNode->GetAttribute(Revision)
485       Записывает в SourceControlRevision->RevisionNumber значение FCString::Atoi(*SourceControlRevision->Revision)
487       Объявляет — const FXmlNode* MsgNode = LogEntryNode->FindChildNode(Msg);
488       Если (MsgNode != NULL)
490         Записывает в SourceControlRevision->Description значение MsgNode->GetContent()
493       Объявляет — const FXmlNode* AuthorNode = LogEntryNode->FindChildNode(Author);
494       Если (AuthorNode != NULL)
496         Записывает в SourceControlRevision->UserName значение AuthorNode->GetContent()
499       Объявляет — const FXmlNode* DateNode = LogEntryNode->FindChildNode(Date);
500       Если (DateNode != NULL)
502         Записывает в SourceControlRevision->Date значение GetDate(DateNode->GetContent())
506       Объявляет — const FXmlNode* PathsNode = LogEntryNode->FindChildNode(Paths);
507       Если (PathsNode != NULL)
509         Объявляет — const TArray<FXmlNode*> PathsChildren = PathsNode->GetChildrenNodes();
510         Цикл — for(auto PathIter(PathsChildren.CreateConstIterator()); PathIter; PathIter++)
512           Объявляет — const FXmlNode* PathNode = *PathIter;
513           Если (PathNode == NULL || PathNode->GetTag() != Path)
515             Переходит к следующей итерации — continue;
518           Если (PathNode->GetAttribute(Kind) == File)
521             Записывает в SourceControlRevision->RepoFilename значение PathNode->GetContent()
522             Если (SourceControlRevision->RepoFilename == RepoName)
524               Записывает в SourceControlRevision->Action значение TranslateAction(PathNode->GetAttribute(Action))
526               Объявляет — const FString CopyFromPath = PathNode->GetAttribute(CopyFrom_Path);
527               Объявляет — const FString CopyFromRev = PathNode->GetAttribute(CopyFrom_Rev);
528               Если (CopyFromPath.Len() > 0 && CopyFromRev.Len() > 0)
530                 Объявляет — TSharedRef<FSubversionSourceControlRevision, ESPMode::ThreadSafe> CopyFromRevision = MakeShareable(new FSubversionSourceControlRevision);
531                 Записывает в CopyFromRevision->Filename значение CopyFromPath
532                 Записывает в CopyFromRevision->RevisionNumber значение FCString::Atoi(*CopyFromRev)
534                 Записывает в SourceControlRevision->BranchSource значение CopyFromRevision
537               Выходит из ближайшего цикла или switch — break;
544     Если (Revisions.Num() > 0)
546       Вызывает OutHistory.Add(InFilename, Revisions)
```

<a id="sym-160571"></a>

## SubversionSourceControlUtils::ParseInfoResults

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.cpp, строка 552 · function

```
void SubversionSourceControlUtils::ParseInfoResults(const TArray<FXmlFile> & ResultsXml,FString & OutWorkingCopyRoot,FString & OutRepoRoot)
```

AST · строки 552–606

```
554 Объявляет — static const FString Info(TEXT("info"));
555 Объявляет — static const FString Entry(TEXT("entry"));
556 Объявляет — static const FString Wc_Info(TEXT("wc-info"));
557 Объявляет — static const FString WcRoot_AbsPath(TEXT("wcroot-abspath"));
558 Объявляет — static const FString Repository(TEXT("repository"));
559 Объявляет — static const FString Root(TEXT("root"));
561 Цикл — for(auto ResultIt(ResultsXml.CreateConstIterator()); ResultIt; ResultIt++)
563   Объявляет — const FXmlNode* InfoNode = ResultIt->GetRootNode();
564   Если (InfoNode == NULL || InfoNode->GetTag() != Info)
566     Переходит к следующей итерации — continue;
569   Объявляет — const FXmlNode* EntryNode = InfoNode->FindChildNode(Entry);
570   Если (EntryNode == NULL)
572     Переходит к следующей итерации — continue;
575   Объявляет — const FXmlNode* RepositoryNode = EntryNode->FindChildNode(Repository);
576   Если (RepositoryNode == NULL)
578     Переходит к следующей итерации — continue;
581   Объявляет — const FXmlNode* RootNode = RepositoryNode->FindChildNode(Root);
582   Если (RootNode == NULL)
584     Переходит к следующей итерации — continue;
587   Записывает в OutRepoRoot значение RootNode->GetContent()
589   Объявляет — const FXmlNode* WcInfoNode = EntryNode->FindChildNode(Wc_Info);
590   Если (WcInfoNode == NULL)
592     Переходит к следующей итерации — continue;
595   Объявляет — const FXmlNode* WcRootAbsPathNode = WcInfoNode->FindChildNode(WcRoot_AbsPath);
596   Если (WcRootAbsPathNode == NULL)
598     Переходит к следующей итерации — continue;
601   Объявляет — FString WcRootAbsPath = WcRootAbsPathNode->GetContent();
602   Вызывает FPaths::NormalizeDirectoryName(WcRootAbsPath)
603   Записывает в OutWorkingCopyRoot значение WcRootAbsPath
604   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-160572"></a>

## SubversionSourceControlUtils::ParseStatusResults

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.cpp, строка 608 · function

```
void SubversionSourceControlUtils::ParseStatusResults(const TArray<FXmlFile> & ResultsXml,const TArray<FString> & InErrorMessages,const FString & InUserName,const FString & InWorkingCopyRoot,TArray<FSubversionSourceControlState> & OutStates)
```

AST · строки 608–799

```
610 Объявляет — static const FString Status(TEXT("status"));
611 Объявляет — static const FString Target(TEXT("target"));
612 Объявляет — static const FString Changelist(TEXT("changelist"));
613 Объявляет — static const FString Entry(TEXT("entry"));
614 Объявляет — static const FString Path(TEXT("path"));
615 Объявляет — static const FString Wc_Status(TEXT("wc-status"));
616 Объявляет — static const FString Item(TEXT("item"));
617 Объявляет — static const FString Revision(TEXT("revision"));
618 Объявляет — static const FString Lock(TEXT("lock"));
619 Объявляет — static const FString Owner(TEXT("owner"));
620 Объявляет — static const FString Repos_Status(TEXT("repos-status"));
621 Объявляет — static const FString None(TEXT("none"));
622 Объявляет — static const FString Copied(TEXT("copied"));
624 Цикл — for(auto ResultIt(ResultsXml.CreateConstIterator()); ResultIt; ResultIt++)
626   Объявляет — const FXmlNode* StatusNode = ResultIt->GetRootNode();
627   Если (StatusNode != NULL && StatusNode->GetTag() == Status)
629     Объявляет — const TArray<FXmlNode*> StatusChildren = StatusNode->GetChildrenNodes();
630     Цикл — for(auto TargetIter(StatusChildren.CreateConstIterator()); TargetIter; TargetIter++)
632       Объявляет — FXmlNode* TargetNode = *TargetIter;
633       Если (TargetNode == NULL || !(TargetNode->GetTag() == Target || TargetNode->GetTag() == Changelist))
636         Переходит к следующей итерации — continue;
639       Объявляет — const TArray<FXmlNode*> TargetChildren = TargetNode->GetChildrenNodes();
640       Цикл — for(auto EntryIter(TargetChildren.CreateConstIterator()); EntryIter; EntryIter++)
642         Объявляет — FXmlNode* EntryNode = *EntryIter;
643         Если (EntryNode == NULL || EntryNode->GetTag() != Entry)
645           Переходит к следующей итерации — continue;
648         Объявляет — FString PathAttrib = EntryNode->GetAttribute(Path);
649         Если (PathAttrib.Len() == 0)
651           Переходит к следующей итерации — continue;
655         Записывает в PathAttrib значение FPaths::ConvertRelativePathToFull(PathAttrib)
656         Вызывает FPaths::NormalizeFilename(PathAttrib)
657         Объявляет — FSubversionSourceControlState State(PathAttrib);
660         Записывает в State.LockState значение ELockState::NotLocked
662         Объявляет — const FXmlNode* WcStatusNode = EntryNode->FindChildNode(Wc_Status);
663         Если (WcStatusNode != NULL)
665           Если (PathAttrib.StartsWith(InWorkingCopyRoot))
667             Записывает в State.WorkingCopyState значение GetWorkingCopyState(WcStatusNode->GetAttribute(Item))
668             Если (State.WorkingCopyState == EWorkingCopyState::Added)
670               Объявляет — const FString CopiedAttrib = WcStatusNode->GetAttribute(Copied);
671               Если (CopiedAttrib == TEXT("true"))
673                 Записывает в State.bCopied значение true
676             Иначе
676               Если ( State.WorkingCopyState == EWorkingCopyState::Conflicted )
681                 Объявляет — TArray<FString> Filenames;
683                 Объявляет — FString WildCard = PathAttrib + ".r*";
684                 Вызывает IFileManager::Get().FindFiles( Filenames, *WildCard, true /*=Files*/, false /*=Directories*/ )
685                 Если ( Filenames.Num() == 2 )
690                   Записывает в State.PendingResolveInfo.BaseFile значение Filenames[0]
691                   Записывает в State.PendingResolveInfo.RemoteFile значение Filenames[1]
694                   Объявляет — const auto SplitFileAndRev = [](FString& InOutFilename, FString& OutRevision) { int32 Idx = -1; const bool found = InOutFilename.FindLastChar('r', Idx); check(found); // regex failed, Filenames should only contain files that end in .r* OutRevision = InOutFilename.RightChop(Idx + 1); InOutFilename.LeftInline(Idx - 1); };
703                   Вызывает SplitFileAndRev(State.PendingResolveInfo.BaseFile, State.PendingResolveInfo.BaseRevision)
704                   Вызывает SplitFileAndRev(State.PendingResolveInfo.RemoteFile, State.PendingResolveInfo.RemoteRevision)
706                   Вызывает check(State.PendingResolveInfo.BaseRevision != State.PendingResolveInfo.RemoteRevision)
707                   Если (State.PendingResolveInfo.BaseRevision > State.PendingResolveInfo.RemoteRevision)
710                     Вызывает Swap(State.PendingResolveInfo.BaseFile, State.PendingResolveInfo.RemoteFile)
711                     Вызывает Swap(State.PendingResolveInfo.BaseRevision, State.PendingResolveInfo.RemoteRevision)
717                   Записывает в State.LockState значение ELockState::Locked
721           Иначе
723             Записывает в State.WorkingCopyState значение EWorkingCopyState::NotAWorkingCopy
726           Записывает в State.LocalRevNumber значение FCString::Atoi(*WcStatusNode->GetAttribute(Revision))
727           Если (State.LocalRevNumber == 0)
729             Записывает в State.LocalRevNumber значение ISourceControlState::INVALID_REVISION
733           Объявляет — const FXmlNode* LockNode = WcStatusNode->FindChildNode(Lock);
734           Если (LockNode != NULL)
736             Объявляет — const FXmlNode* OwnerNode = LockNode->FindChildNode(Owner);
737             Если (OwnerNode != NULL)
739               Записывает в State.LockUser значение OwnerNode->GetContent()
740               Записывает в State.LockState значение GetLockState(State.LockUser, InUserName)
746         Объявляет — const FXmlNode* RepoStatusNode = EntryNode->FindChildNode(Repos_Status);
747         Если (RepoStatusNode != NULL)
750           Объявляет — const FXmlNode* LockNode = RepoStatusNode->FindChildNode(Lock);
751           Если (LockNode != NULL)
753             Объявляет — const FXmlNode* OwnerNode = LockNode->FindChildNode(Owner);
754             Если (OwnerNode != NULL)
756               Записывает в State.LockUser значение OwnerNode->GetContent()
757               Записывает в State.LockState значение GetLockState(State.LockUser, InUserName)
761           Записывает в State.bNewerVersionOnServer значение (RepoStatusNode->GetAttribute(Item) != None)
764         Вызывает OutStates.Add(State)
771 Цикл — for (int32 Index = 0; Index < InErrorMessages.Num(); ++Index)
773   Объявляет — const FString& Error = InErrorMessages[Index];
774   Объявляет — int32 TruncatePos = Error.Find(TEXT("' is not a working copy"), ESearchCase::IgnoreCase, ESearchDir::FromStart);
775   Если (TruncatePos != INDEX_NONE)
778     Объявляет — FString LeftString(Error.Left(TruncatePos));
779     Объявляет — int32 QuotePos;
780     Если (LeftString.FindChar(TEXT('\''), QuotePos))
782       Объявляет — FString Filename(LeftString.Right(LeftString.Len() - (QuotePos + 1)));
783       Записывает в Filename значение FPaths::ConvertRelativePathToFull(Filename)
784       Вызывает FPaths::NormalizeFilename(Filename)
785       Вызывает OutStates.Add(FSubversionSourceControlState(Filename))
786       Объявляет — FSubversionSourceControlState& State = OutStates.Last();
788       Если (Filename.StartsWith(InWorkingCopyRoot))
790         Записывает в State.WorkingCopyState значение EWorkingCopyState::NotControlled
792       Иначе
794         Записывает в State.WorkingCopyState значение EWorkingCopyState::NotAWorkingCopy
```

<a id="sym-160573"></a>

## SubversionSourceControlUtils::ParseStatusResults::__anon22d2ccbb0102

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.cpp, строка 695 · function

```
SubversionSourceControlUtils::ParseStatusResults::__anon22d2ccbb0102(FString& InOutFilename, FString& OutRevision)
```

Лямбда AST · строки 695–701

```
694 Захват лямбды — []
696 Объявляет — int32 Idx = -1;
697 Объявляет — const bool found = InOutFilename.FindLastChar('r', Idx);
698 Вызывает check(found)
699 Записывает в OutRevision значение InOutFilename.RightChop(Idx + 1)
700 Вызывает InOutFilename.LeftInline(Idx - 1)
```

<a id="sym-160574"></a>

## SubversionSourceControlUtils::UpdateCachedStates

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.cpp, строка 801 · function

```
bool SubversionSourceControlUtils::UpdateCachedStates(const TArray<FSubversionSourceControlState> & InStates)
```

AST · строки 801–817

```
803 Объявляет — FSubversionSourceControlModule& SubversionSourceControl = FModuleManager::LoadModuleChecked<FSubversionSourceControlModule>( "SubversionSourceControl" );
804 Объявляет — FSubversionSourceControlProvider& Provider = SubversionSourceControl.GetProvider();
806 Цикл — for(int StatusIndex = 0; StatusIndex < InStates.Num(); StatusIndex++)
808   Объявляет — const FSubversionSourceControlState& InState = InStates[StatusIndex];
809   Объявляет — TSharedRef<FSubversionSourceControlState, ESPMode::ThreadSafe> State = Provider.GetStateInternal(InState.LocalFilename);
810   Объявляет — auto History = MoveTemp(State->History);
811   Записывает в *State значение InState
812   Записывает в State->TimeStamp значение FDateTime::Now()
813   Записывает в State->History значение MoveTemp(History)
816 Возвращает InStates.Num() > 0
```

<a id="sym-160575"></a>

## SubversionSourceControlUtils::CheckFilename

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.cpp, строка 819 · function

```
bool SubversionSourceControlUtils::CheckFilename(const FString & InString)
```

AST · строки 819–830

```
821 Если ( InString.Contains(TEXT("...")) || InString.Contains(TEXT("*")) || InString.Contains(TEXT("?")))
825   Вызывает UE_LOGF(LogSourceControl, Warning, "Filename '%ls' with wildcards is not supported by Subversion", *InString)
826   Возвращает false
829 Возвращает true
```

<a id="sym-160576"></a>

## SubversionSourceControlUtils::CheckFilenames

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.cpp, строка 832 · function

```
bool SubversionSourceControlUtils::CheckFilenames(const TArray<FString> & InStrings)
```

AST · строки 832–842

```
834 Объявляет — bool bResult = true;
836 Цикл — for(auto Iter(InStrings.CreateConstIterator()); Iter; Iter++)
838   Обновляет bResult операцией &= с CheckFilename(*Iter)
841 Возвращает bResult
```

<a id="sym-160577"></a>

## SubversionSourceControlUtils::FRemoveRedundantErrors::FRemoveRedundantErrors

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.cpp, строка 850 · function

```
SubversionSourceControlUtils::FRemoveRedundantErrors::FRemoveRedundantErrors(const FString & InFilter)
```

AST · строки 850–853

```
851 Инициализирует — : Filter(InFilter)
852 Пустое тело функции.
```

<a id="sym-160578"></a>

## SubversionSourceControlUtils::FRemoveRedundantErrors::operator ()

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.cpp, строка 855 · function

```
bool SubversionSourceControlUtils::FRemoveRedundantErrors::operator ()(const FString & String) const
```

AST · строки 855–863

```
857 Если (String.Contains(Filter))
859   Возвращает true
862 Возвращает false
```

<a id="sym-160579"></a>

## SubversionSourceControlUtils::RemoveRedundantErrors

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.cpp, строка 869 · function

```
void SubversionSourceControlUtils::RemoveRedundantErrors(FSubversionSourceControlCommand & InCommand,const FString & InFilter)
```

AST · строки 869–890

```
871 Объявляет — bool bFoundRedundantError = false;
872 Цикл — for(auto Iter(InCommand.ErrorMessages.CreateConstIterator()); Iter; Iter++)
876   Если (Iter->Contains(InFilter))
878     Вызывает InCommand.InfoMessages.Add(*Iter)
879     Записывает в bFoundRedundantError значение true
883 Вызывает InCommand.ErrorMessages.RemoveAll( FRemoveRedundantErrors(InFilter) )
886 Если (bFoundRedundantError && InCommand.ErrorMessages.Num() == 0 && !InCommand.bCommandSuccessful)
888   Записывает в InCommand.bCommandSuccessful значение true
```

<a id="sym-160580"></a>

## SubversionSourceControlUtils::QuoteFilename

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.cpp, строка 892 · function

```
void SubversionSourceControlUtils::QuoteFilename(FString & InString)
```

AST · строки 892–896

```
894 Объявляет — const FString Quote(TEXT("\""));
895 Записывает в InString значение Quote + InString + Quote
```

<a id="sym-160581"></a>

## SubversionSourceControlUtils::QuoteFilenames

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.cpp, строка 898 · function

```
void SubversionSourceControlUtils::QuoteFilenames(TArray<FString> & InStrings)
```

AST · строки 898–904

```
900 Цикл — for(auto Iter(InStrings.CreateIterator()); Iter; Iter++)
902   Вызывает QuoteFilename(*Iter)
```

<a id="sym-160582"></a>

## FSVNScopedTempFile::FSVNScopedTempFile

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.h, строка 21 · prototype

```
FSVNScopedTempFile::FSVNScopedTempFile(const FString & InText)
```

[Разбор связанной реализации](symbols-0161.md#sym-160557)

Комментарий исходника

```
Constructor - open & write string to temp file
```

<a id="sym-160583"></a>

## FSVNScopedTempFile::FSVNScopedTempFile

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.h, строка 23 · prototype

```
FSVNScopedTempFile::FSVNScopedTempFile(const FText & InText)
```

[Разбор связанной реализации](symbols-0161.md#sym-160556)

<a id="sym-160584"></a>

## FSVNScopedTempFile::~FSVNScopedTempFile

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.h, строка 26 · prototype

```
FSVNScopedTempFile::~FSVNScopedTempFile()
```

[Разбор связанной реализации](symbols-0161.md#sym-160558)

Комментарий исходника

```
Destructor - delete temp file
```

<a id="sym-160585"></a>

## FSVNScopedTempFile::GetFilename

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.h, строка 29 · prototype

```
const FString & FSVNScopedTempFile::GetFilename() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160559)

Комментарий исходника

```
Get the filename of this temp file - empty if it failed to be created
```

<a id="sym-160586"></a>

## SubversionSourceControlUtils::RunCommand

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.h, строка 57 · prototype

```
bool SubversionSourceControlUtils::RunCommand(const FString & InCommand,const TArray<FString> & InFiles,const TArray<FString> & InParameters,TArray<class FXmlFile> & OutXmlResults,TArray<FString> & OutErrorMessages,const FString & UserName,const FString & Password=FString ())
```

[Разбор связанной реализации](symbols-0161.md#sym-160562)

Комментарий исходника

```
Run an svn command - output is either a string or an FXmlFile.

@param	InCommand			The svn command - e.g. info
@param	InFiles				The files to be operated on
@param	InParameters		The parameters to the svn command
@param	OutResults			The results (from StdOut) as an array per-line
@param	OutXmlResults		The results output as XML, potentially from multiple commands
@param	OutErrorMessages	Any errors (from StdErr)
@param	UserName			The username too use with this command
@param	Password			The password (if any) we should use when accessing svn. Note that 
							the password is stored by the system after the first successful use.
@returns true if the command succeeded and returned no errors - note some svn commands return 0 but output errors anyway!
```

<a id="sym-160587"></a>

## SubversionSourceControlUtils::RunCommand

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.h, строка 58 · prototype

```
bool SubversionSourceControlUtils::RunCommand(const FString & InCommand,const TArray<FString> & InFiles,const TArray<FString> & InParameters,TArray<FString> & OutResults,TArray<FString> & OutErrorMessages,const FString & UserName,const FString & Password=FString ())
```

[Разбор связанной реализации](symbols-0161.md#sym-160564)

<a id="sym-160588"></a>

## SubversionSourceControlUtils::RunAtomicCommand

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.h, строка 73 · prototype

```
bool SubversionSourceControlUtils::RunAtomicCommand(const FString & InCommand,const TArray<FString> & InFiles,const TArray<FString> & InParameters,TArray<FString> & OutResults,TArray<FString> & OutErrorMessages,const FString & UserName,const FString & Password=FString ())
```

[Разбор связанной реализации](symbols-0161.md#sym-160563)

Комментарий исходника

```
Run an atomic svn command - don't split it into multiple commands if there are too many files, assert instead.

@param	InCommand			The svn command - e.g. info
@param	InFiles				The files to be operated on
@param	InParameters		The parameters to the svn command
@param	OutResults			The results (from StdOut) as an array per-line
@param	OutErrorMessages	Any errors (from StdErr)
@param	UserName			The username too use with this command
@param	Password			The password (if any) we should use when accessing svn. Note that 
							the password is stored by the system after the first successful use.
@returns true if the command succeeded and returned no errors - note some svn commands return 0 but output errors anyway!
```

<a id="sym-160589"></a>

## SubversionSourceControlUtils::TranslateAction

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.h, строка 80 · prototype

```
FString SubversionSourceControlUtils::TranslateAction(const FString & InAction)
```

[Разбор связанной реализации](symbols-0161.md#sym-160567)

Комментарий исходника

```
Translate SVN action strings into actions that more closely resemble old-style Perforce actions.
```

<a id="sym-160590"></a>

## SubversionSourceControlUtils::GetDate

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.h, строка 85 · prototype

```
FDateTime SubversionSourceControlUtils::GetDate(const FString & InDateString)
```

[Разбор связанной реализации](symbols-0161.md#sym-160568)

Комментарий исходника

```
Parse a date string as output from SVN commands.
```

<a id="sym-160591"></a>

## SubversionSourceControlUtils::ParseLogResults

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.h, строка 90 · prototype

```
void SubversionSourceControlUtils::ParseLogResults(const FString & InFilename,const TArray<FXmlFile> & ResultsXml,const FString & UserName,SubversionSourceControlUtils::FHistoryOutput & OutHistory)
```

Комментарий исходника

```
Parse the xml results of an 'svn log' command
```

<a id="sym-160592"></a>

## SubversionSourceControlUtils::ParseInfoResults

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.h, строка 95 · prototype

```
void SubversionSourceControlUtils::ParseInfoResults(const TArray<FXmlFile> & ResultsXml,FString & OutWorkingCopyRoot,FString & OutRepoRoot)
```

[Разбор связанной реализации](symbols-0161.md#sym-160571)

Комментарий исходника

```
Parse the xml results of an 'svn info' command
```

<a id="sym-160593"></a>

## SubversionSourceControlUtils::ParseStatusResults

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.h, строка 100 · prototype

```
void SubversionSourceControlUtils::ParseStatusResults(const TArray<FXmlFile> & ResultsXml,const TArray<FString> & InErrorMessages,const FString & InUserName,const FString & InWorkingCopyRoot,TArray<FSubversionSourceControlState> & OutStates)
```

[Разбор связанной реализации](symbols-0161.md#sym-160572)

Комментарий исходника

```
Parse the xml results of an 'svn status' command
```

<a id="sym-160594"></a>

## SubversionSourceControlUtils::UpdateCachedStates

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.h, строка 106 · prototype

```
bool SubversionSourceControlUtils::UpdateCachedStates(const TArray<FSubversionSourceControlState> & InStates)
```

[Разбор связанной реализации](symbols-0161.md#sym-160574)

Комментарий исходника

```
Helper function for various commands to update cached states.
@returns true if any states were updated
```

<a id="sym-160595"></a>

## SubversionSourceControlUtils::CheckFilename

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.h, строка 111 · prototype

```
bool SubversionSourceControlUtils::CheckFilename(const FString & InString)
```

[Разбор связанной реализации](symbols-0161.md#sym-160575)

Комментарий исходника

```
Checks a filename for 'Perforce-style' wildcards, as SVN does not support this.
```

<a id="sym-160596"></a>

## SubversionSourceControlUtils::CheckFilenames

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.h, строка 116 · prototype

```
bool SubversionSourceControlUtils::CheckFilenames(const TArray<FString> & InStrings)
```

[Разбор связанной реализации](symbols-0161.md#sym-160576)

Комментарий исходника

```
Checks filenames for 'Perforce-style' wildcards, as SVN does not support this.
```

<a id="sym-160597"></a>

## SubversionSourceControlUtils::RemoveRedundantErrors

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.h, строка 122 · prototype

```
void SubversionSourceControlUtils::RemoveRedundantErrors(FSubversionSourceControlCommand & InCommand,const FString & InFilter)
```

[Разбор связанной реализации](symbols-0161.md#sym-160579)

Комментарий исходника

```
Remove redundant errors (that contain a particular string) and also
update the commands success status if all errors were removed.
```

<a id="sym-160598"></a>

## SubversionSourceControlUtils::QuoteFilename

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.h, строка 127 · prototype

```
void SubversionSourceControlUtils::QuoteFilename(FString & InString)
```

[Разбор связанной реализации](symbols-0161.md#sym-160580)

Комментарий исходника

```
Surround input filename with quotes, for sending to a command-line.
```

<a id="sym-160599"></a>

## SubversionSourceControlUtils::QuoteFilenames

Plugins/Developer/SubversionSourceControl/Source/SubversionSourceControl/Private/SubversionSourceControlUtils.h, строка 132 · prototype

```
void SubversionSourceControlUtils::QuoteFilenames(TArray<FString> & InStrings)
```

[Разбор связанной реализации](symbols-0161.md#sym-160581)

Комментарий исходника

```
Surround input filenames with quotes, for sending to a command-line.
```

<a id="sym-160600"></a>

## IMPLEMENT_MODULE

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringCore/Private/DataSourceFiltering.cpp, строка 8 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,SourceFilteringCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-160601"></a>

## operator ==

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringCore/Private/DataSourceFiltering.cpp, строка 11 · function

```
bool operator ==(const FActorClassFilter & LHS,const FActorClassFilter & RHS)
```

Результат определяет оператор == для левого операнда LHS.ActorClass и правого операнда RHS.ActorClass.

AST · строки 11–14

```
13 Возвращает LHS.ActorClass == RHS.ActorClass
```

<a id="sym-160602"></a>

## ENUM_RANGE_BY_COUNT

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringCore/Public/DataSourceFiltering.h, строка 19 · prototype

```
ENUM_RANGE_BY_COUNT(EFilterSetMode,EFilterSetMode::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-160603"></a>

## FActorClassFilter::operator ==

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringCore/Public/DataSourceFiltering.h, строка 55 · function

```
bool FActorClassFilter::operator ==(const FActorClassFilter Rhs)
```

Результат определяет оператор == для левого операнда ActorClass и правого операнда Rhs.ActorClass.

AST · строки 55–58

```
57 Возвращает ActorClass == Rhs.ActorClass
```

<a id="sym-160604"></a>

## FDataSourceFilterConfiguration::FDataSourceFilterConfiguration

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringCore/Public/IDataSourceFilterInterface.h, строка 15 · function

```
FDataSourceFilterConfiguration::FDataSourceFilterConfiguration()
```

AST · строки 15–15

```
15 Инициализирует — : bOnlyApplyDuringActorSpawn(false), bCanRunAsynchronously(false), FilterApplyingTickInterval(1)
15 Пустое тело функции.
```

<a id="sym-160605"></a>

## IDataSourceFilterInterface::GetDisplayText

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringCore/Public/IDataSourceFilterInterface.h, строка 43 · prototype

```
UE_API void IDataSourceFilterInterface::GetDisplayText(FText & OutDisplayText) const
```

Явное объявление · строки 43–43

```
43 Событие IDataSourceFilterInterface::GetDisplayText допускает переопределение в Blueprint. Нативная точка реализации — GetDisplayText_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0161.md#sym-160606)

<a id="sym-160606"></a>

## IDataSourceFilterInterface::GetDisplayText_Implementation

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringCore/Public/IDataSourceFilterInterface.h, строка 44 · function

```
void IDataSourceFilterInterface::GetDisplayText_Implementation(FText & OutDisplayText) const
```

Возвращает результат GetDisplayText_Internal с аргументами OutDisplayText. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает GetDisplayText_Internal(OutDisplayText)
```

<a id="sym-160607"></a>

## IDataSourceFilterInterface::GetToolTipText

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringCore/Public/IDataSourceFilterInterface.h, строка 50 · prototype

```
UE_API void IDataSourceFilterInterface::GetToolTipText(FText & OutDisplayText) const
```

Явное объявление · строки 50–50

```
50 Событие IDataSourceFilterInterface::GetToolTipText допускает переопределение в Blueprint. Нативная точка реализации — GetToolTipText_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0161.md#sym-160608)

<a id="sym-160608"></a>

## IDataSourceFilterInterface::GetToolTipText_Implementation

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringCore/Public/IDataSourceFilterInterface.h, строка 51 · function

```
void IDataSourceFilterInterface::GetToolTipText_Implementation(FText & OutDisplayText) const
```

Возвращает результат GetToolTipText_Internal с аргументами OutDisplayText. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает GetToolTipText_Internal(OutDisplayText)
```

<a id="sym-160609"></a>

## IDataSourceFilterInterface::GetConfiguration

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringCore/Public/IDataSourceFilterInterface.h, строка 56 · prototype

```
const FDataSourceFilterConfiguration & IDataSourceFilterInterface::GetConfiguration() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160610"></a>

## IDataSourceFilterInterface::SetEnabled

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringCore/Public/IDataSourceFilterInterface.h, строка 57 · prototype

```
void IDataSourceFilterInterface::SetEnabled(bool bState)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160611"></a>

## IDataSourceFilterInterface::IsEnabled

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringCore/Public/IDataSourceFilterInterface.h, строка 58 · prototype

```
bool IDataSourceFilterInterface::IsEnabled() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160612"></a>

## IDataSourceFilterInterface::GetDisplayText_Internal

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringCore/Public/IDataSourceFilterInterface.h, строка 60 · function

```
void IDataSourceFilterInterface::GetDisplayText_Internal(FText & OutDisplayText) const
```

AST · строки 60–60

```
60 Записывает в OutDisplayText значение NSLOCTEXT("IDataSourceFilterInterface", "GetDisplayTextNotImplementedText", "IDataSourceFilterInterface::GetDisplayText_Internal not overidden (missing implementation)")
```

<a id="sym-160613"></a>

## IDataSourceFilterInterface::GetToolTipText_Internal

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringCore/Public/IDataSourceFilterInterface.h, строка 61 · function

```
void IDataSourceFilterInterface::GetToolTipText_Internal(FText & OutDisplayText) const
```

Передаёт управление GetDisplayText_Internal с аргументами OutDisplayText. Сам вызов записан как отдельная инструкция.

AST · строки 61–61

```
61 Вызывает GetDisplayText_Internal(OutDisplayText)
```

<a id="sym-160614"></a>

## IDataSourceFilterSetInterface::GetFilterSetMode

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringCore/Public/IDataSourceFilterSetInterface.h, строка 23 · prototype

```
EFilterSetMode IDataSourceFilterSetInterface::GetFilterSetMode() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160615"></a>

## UTraceSourceFilteringSettings::UTraceSourceFilteringSettings

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringCore/Public/TraceSourceFilteringSettings.h, строка 14 · function

```
UTraceSourceFilteringSettings::UTraceSourceFilteringSettings()
```

AST · строки 14–14

```
14 Инициализирует — : bDrawFilteringStates(false), bDrawOnlyPassingActors(false), bDrawFilterDescriptionForRejectedActors(false)
14 Пустое тело функции.
```

<a id="sym-160616"></a>

## UTraceSourceFilteringSettings::PostEditChangeProperty

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringCore/Public/TraceSourceFilteringSettings.h, строка 17 · function

```
void UTraceSourceFilteringSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление OnSourceFilteringSettingsChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает OnSourceFilteringSettingsChanged.Broadcast()
```

<a id="sym-160617"></a>

## UTraceSourceFilteringSettings::GetOnSourceFilteringSettingsChanged

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringCore/Public/TraceSourceFilteringSettings.h, строка 23 · function

```
FSimpleMulticastDelegate & UTraceSourceFilteringSettings::GetOnSourceFilteringSettingsChanged()
```

Границы Ctags · строки 23–26

```
25 Возвращает OnSourceFilteringSettingsChanged
```

<a id="sym-160618"></a>

## FClassFilterObject::FClassFilterObject

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ClassFilterObject.h, строка 10 · function

```
FClassFilterObject::FClassFilterObject(UClass * InClass,bool bDerivedClasses)
```

AST · строки 10–10

```
10 Инициализирует — : Class(InClass), bIncludeDerived(bDerivedClasses)
10 Пустое тело функции.
```

<a id="sym-160619"></a>

## FClassFilterObject::GetDisplayText

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ClassFilterObject.h, строка 12 · function

```
const FText FClassFilterObject::GetDisplayText() const
```

AST · строки 12–20

```
14 Возвращает FText::FromString( FString::Printf(TEXT("%s%s"), bIncludeDerived ? TEXT("Is Child Of ") : TEXT("Is a "), *Class->GetName() ) )
```

<a id="sym-160620"></a>

## FClassFilterObject::GetClass

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ClassFilterObject.h, строка 22 · function

```
UClass * FClassFilterObject::GetClass() const
```

AST · строки 22–22

```
22 Возвращает Class
```

<a id="sym-160621"></a>

## FClassFilterObject::IncludesDerivedClasses

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ClassFilterObject.h, строка 24 · function

```
bool FClassFilterObject::IncludesDerivedClasses() const
```

AST · строки 24–24

```
24 Возвращает bIncludeDerived
```

<a id="sym-160622"></a>

## FEditorSessionSourceFilterService::FEditorSessionSourceFilterService

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 45 · function

```
FEditorSessionSourceFilterService::FEditorSessionSourceFilterService()
```

AST · строки 45–56

```
47 Записывает в FilterCollection значение FTraceSourceFiltering::Get().GetFilterCollection()
48 Вызывает FilterCollection->GetSourceFiltersUpdated().AddRaw(this, &FEditorSessionSourceFilterService::StateChanged)
50 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddRaw(this, &FEditorSessionSourceFilterService::OnObjectsReplaced)
53 Вызывает FTraceWorldFiltering::OnFilterStateChanged().AddRaw(this, &FEditorSessionSourceFilterService::StateChanged)
54 Вызывает SetupWorldFilters()
55 Вызывает FEditorDelegates::OnAssetsPreDelete.AddRaw(this, &FEditorSessionSourceFilterService::OnAssetsPendingDelete)
```

<a id="sym-160623"></a>

## FEditorSessionSourceFilterService::~FEditorSessionSourceFilterService

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 58 · function

```
FEditorSessionSourceFilterService::~FEditorSessionSourceFilterService()
```

AST · строки 58–65

```
60 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
62 Вызывает FilterCollection->GetSourceFiltersUpdated().RemoveAll(this)
63 Вызывает FTraceWorldFiltering::OnFilterStateChanged().RemoveAll(this)
64 Вызывает FEditorDelegates::OnAssetsPreDelete.RemoveAll(this)
```

<a id="sym-160624"></a>

## FEditorSessionSourceFilterService::AddFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 67 · function

```
void FEditorSessionSourceFilterService::AddFilter(const FString & FilterClassName)
```

AST · строки 67–77

```
69 Объявляет — FSoftClassPath ClassPath(FilterClassName);
70 Если (UClass* Class = ClassPath.TryLoadClass<UDataSourceFilter>())
72   Объявляет — const FScopedTransaction Transaction(*FEditorSessionSourceFilterService::TransactionContext, LOCTEXT("AddFilter", "Add Filter"), FilterCollection);
73   Вызывает FilterCollection->Modify()
75   Вызывает FilterCollection->AddFilterOfClass(Class)
```

<a id="sym-160625"></a>

## FEditorSessionSourceFilterService::AddFilterToSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 79 · function

```
void FEditorSessionSourceFilterService::AddFilterToSet(TSharedRef<const IFilterObject> FilterSet,const FString & FilterClassName)
```

AST · строки 79–89

```
81 Объявляет — FSoftClassPath ClassPath(FilterClassName);
82 Если (UClass* Class = ClassPath.TryLoadClass<UDataSourceFilter>())
84   Объявляет — const FScopedTransaction Transaction(*FEditorSessionSourceFilterService::TransactionContext, LOCTEXT("AddFilterToSet", "Add Filter to Filter Set"), FilterCollection);
85   Вызывает FilterCollection->Modify()
87   Вызывает FilterCollection->AddFilterOfClassToSet(Class, CastChecked<UDataSourceFilterSet>(FilterSet->GetFilter()))
```

<a id="sym-160626"></a>

## FEditorSessionSourceFilterService::AddFilterToSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 91 · function

```
void FEditorSessionSourceFilterService::AddFilterToSet(TSharedRef<const IFilterObject> FilterSet,TSharedRef<const IFilterObject> ExistingFilter)
```

AST · строки 91–99

```
93 Объявляет — const FScopedTransaction Transaction(*FEditorSessionSourceFilterService::TransactionContext, LOCTEXT("MoveFilter", "Moving Filter"), FilterCollection);
94 Вызывает FilterCollection->Modify()
96 Объявляет — UDataSourceFilter* Filter = CastChecked<UDataSourceFilter>(ExistingFilter->GetFilter());
97 Объявляет — UDataSourceFilterSet* Set = CastChecked<UDataSourceFilterSet>(FilterSet->GetFilter());
98 Вызывает FilterCollection->MoveFilter(Filter, Set)
```

<a id="sym-160627"></a>

## FEditorSessionSourceFilterService::RemoveFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 101 · function

```
void FEditorSessionSourceFilterService::RemoveFilter(TSharedRef<const IFilterObject> InFilter)
```

AST · строки 101–107

```
103 Объявляет — const FScopedTransaction Transaction(*FEditorSessionSourceFilterService::TransactionContext, LOCTEXT("RemoveFilter", "Removing Filter"), InFilter->GetFilter());
104 Вызывает FilterCollection->Modify()
106 Вызывает FilterCollection->RemoveFilter(CastChecked<UDataSourceFilter>(InFilter->GetFilter()))
```

<a id="sym-160628"></a>

## FEditorSessionSourceFilterService::SetFilterSetMode

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 109 · function

```
void FEditorSessionSourceFilterService::SetFilterSetMode(TSharedRef<const IFilterObject> InFilter,EFilterSetMode Mode)
```

AST · строки 109–117

```
111 Если (UDataSourceFilterSet* FilterSet = CastChecked<UDataSourceFilterSet>(InFilter->GetFilter()))
113   Объявляет — const FScopedTransaction Transaction(*FEditorSessionSourceFilterService::TransactionContext, LOCTEXT("SetFilterSetMode", "Set Filter Set Mode"), FilterSet);
115   Вызывает FilterCollection->SetFilterSetMode(FilterSet, Mode)
```

<a id="sym-160629"></a>

## FEditorSessionSourceFilterService::SetFilterState

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 119 · function

```
void FEditorSessionSourceFilterService::SetFilterState(TSharedRef<const IFilterObject> InFilter,bool bState)
```

AST · строки 119–127

```
121 Если (UDataSourceFilter* Filter = CastChecked<UDataSourceFilter>(InFilter->GetFilter()))
123   Объявляет — const FScopedTransaction Transaction(*FEditorSessionSourceFilterService::TransactionContext, LOCTEXT("SetFilterState", "Set Filter State"), Filter);
125   Вызывает FilterCollection->SetFilterState(Filter, bState)
```

<a id="sym-160630"></a>

## FEditorSessionSourceFilterService::ResetFilters

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 129 · function

```
void FEditorSessionSourceFilterService::ResetFilters()
```

AST · строки 129–135

```
131 Объявляет — const FScopedTransaction Transaction(*FEditorSessionSourceFilterService::TransactionContext, LOCTEXT("ResetFilters", "Reset Filters"), FilterCollection);
132 Вызывает FilterCollection->Modify()
134 Вызывает FilterCollection->Reset()
```

<a id="sym-160631"></a>

## FEditorSessionSourceFilterService::StateChanged

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 137 · function

```
void FEditorSessionSourceFilterService::StateChanged()
```

AST · строки 137–140

```
139 Вызывает GetOnSessionStateChanged().Broadcast()
```

<a id="sym-160632"></a>

## FEditorSessionSourceFilterService::UpdateFilterSettings

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 142 · function

```
void FEditorSessionSourceFilterService::UpdateFilterSettings(UTraceSourceFilteringSettings * InSettings)
```

Передаёт управление InSettings->PostEditChange без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает InSettings->PostEditChange()
```

<a id="sym-160633"></a>

## FEditorSessionSourceFilterService::GetFilterSettings

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 147 · function

```
UTraceSourceFilteringSettings * FEditorSessionSourceFilterService::GetFilterSettings()
```

AST · строки 147–150

```
149 Возвращает FTraceSourceFiltering::Get().GetSettings()
```

<a id="sym-160634"></a>

## FEditorSessionSourceFilterService::IsActionPending

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 152 · function

```
bool FEditorSessionSourceFilterService::IsActionPending() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 152–155

```
154 Возвращает false
```

<a id="sym-160635"></a>

## FEditorSessionSourceFilterService::GetFilterPickerWidget

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 157 · function

```
TSharedRef<SWidget> FEditorSessionSourceFilterService::GetFilterPickerWidget(FOnFilterClassPicked InFilterClassPicked)
```

AST · строки 157–201

```
160 Операция — class FFilterClassFilter : public IClassViewerFilter { public: bool IsClassAllowed(const FClassViewerInitializationOptions& InInitOptions, const UClass* InClass, TSharedRef< FClassViewerFilterFuncs > InFilterFuncs) override { if (InClass->HasAnyClassFlags(CLASS_Abstract | CLASS_HideDropDown | CLASS_Deprecated)) { return false; } return InClass->IsChildOf(UDataSourceFilter::StaticClass()) && InClass != UDataSourceFilter::StaticClass() && InClass != UDataSourceFilterSet::StaticClass(); } virtual bool IsUnloadedClassAllowed(const FClassViewerInitializationOptions& InInitOptions, const TSharedRef< const IUnloadedBlueprintData > InClass, TSharedRef< FClassViewerFilterFuncs > InFilterFuncs) override { return InClass->IsChildOf(UDataSourceFilter::StaticClass()); } }
179 Объявляет — FClassViewerInitializationOptions Options;
180 Записывает в Options.bShowUnloadedBlueprints значение true
181 Записывает в Options.bShowNoneOption значение false
182 Объявляет — TSharedPtr<FFilterClassFilter> ClassFilter = MakeShareable(new FFilterClassFilter);
183 Вызывает Options.ClassFilters.Add(ClassFilter.ToSharedRef())
185 Объявляет — FOnClassPicked ClassPicked = FOnClassPicked::CreateLambda([InFilterClassPicked](UClass* Class) { InFilterClassPicked.ExecuteIfBound(Class->GetPathName()); });
190 Возвращает SNew(SBox) .WidthOverride(280) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .MaxHeight(500) [ FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer").CreateClassViewer(Options, ClassPicked) ] ]
```

<a id="sym-160636"></a>

## FEditorSessionSourceFilterService::GetFilterPickerWidget::FFilterClassFilter::IsClassAllowed

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 163 · function

```
bool FEditorSessionSourceFilterService::GetFilterPickerWidget::FFilterClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 163–171

```
165 Если (InClass->HasAnyClassFlags(CLASS_Abstract | CLASS_HideDropDown | CLASS_Deprecated))
167   Возвращает false
170 Возвращает InClass->IsChildOf(UDataSourceFilter::StaticClass()) && InClass != UDataSourceFilter::StaticClass() && InClass != UDataSourceFilterSet::StaticClass()
```

<a id="sym-160637"></a>

## FEditorSessionSourceFilterService::GetFilterPickerWidget::FFilterClassFilter::IsUnloadedClassAllowed

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 173 · function

```
bool FEditorSessionSourceFilterService::GetFilterPickerWidget::FFilterClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 173–176

```
175 Возвращает InClass->IsChildOf(UDataSourceFilter::StaticClass())
```

<a id="sym-160638"></a>

## FEditorSessionSourceFilterService::GetFilterPickerWidget::__anonc98c43f70102

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 186 · function

```
FEditorSessionSourceFilterService::GetFilterPickerWidget::__anonc98c43f70102(UClass* Class)
```

Лямбда AST · строки 186–188

```
185 Захват лямбды — [InFilterClassPicked]
187 Вызывает InFilterClassPicked.ExecuteIfBound(Class->GetPathName())
```

<a id="sym-160639"></a>

## FEditorSessionSourceFilterService::GetClassFilterPickerWidget

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 203 · function

```
TSharedRef<SWidget> FEditorSessionSourceFilterService::GetClassFilterPickerWidget(FOnFilterClassPicked InFilterClassPicked)
```

AST · строки 203–264

```
206 Операция — class FFilterClassFilter : public IClassViewerFilter { public: FFilterClassFilter(const TArray<TSharedPtr<FClassFilterObject>>& InExistingClasses) : ExistingClasses(InExistingClasses) {} bool IsClassAllowed(const FClassViewerInitializationOptions& InInitOptions, const UClass* InClass, TSharedRef< FClassViewerFilterFuncs > InFilterFuncs) override { if (InClass->HasAnyClassFlags(CLASS_Abstract | CLASS_HideDropDown | CLASS_Deprecated)) { return false; } if (ExistingClasses.ContainsByPredicate([InClass](TSharedPtr<FClassFilterObject> Object) { return Object->GetClass() == InClass; })) { return false; } return InClass->IsChildOf(AActor::StaticClass()); } virtual bool IsUnloadedClassAllowed(const FClassViewerInitializationOptions& InInitOptions, const TSharedRef< const IUnloadedBlueprintData > InClass, TSharedRef< FClassViewerFilterFuncs > InFilterFuncs) override { return InClass->IsChildOf(AActor::StaticClass()); } protected: const TArray<TSharedPtr<FClassFilterObject>> ExistingClasses; }
238 Объявляет — FClassViewerInitializationOptions Options;
239 Записывает в Options.bShowUnloadedBlueprints значение true
240 Записывает в Options.bShowNoneOption значение false
242 Объявляет — TArray<TSharedPtr<FClassFilterObject>> ExistingClasses;
243 Вызывает GetClassFilters(ExistingClasses)
245 Объявляет — TSharedPtr<FFilterClassFilter> ClassFilter = MakeShared<FFilterClassFilter>(ExistingClasses);
246 Вызывает Options.ClassFilters.Add(ClassFilter.ToSharedRef())
248 Объявляет — FOnClassPicked ClassPicked = FOnClassPicked::CreateLambda([InFilterClassPicked](UClass* Class) { InFilterClassPicked.ExecuteIfBound(Class->GetPathName()); });
253 Возвращает SNew(SBox) .WidthOverride(280) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .MaxHeight(500) [ FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer").CreateClassViewer(Options, ClassPicked) ] ]
```

<a id="sym-160640"></a>

## FEditorSessionSourceFilterService::GetClassFilterPickerWidget::FFilterClassFilter::FFilterClassFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 209 · function

```
FEditorSessionSourceFilterService::GetClassFilterPickerWidget::FFilterClassFilter::FFilterClassFilter(const TArray<TSharedPtr<FClassFilterObject>> & InExistingClasses)
```

AST · строки 209–209

```
209 Инициализирует — : ExistingClasses(InExistingClasses)
209 Пустое тело функции.
```

<a id="sym-160641"></a>

## FEditorSessionSourceFilterService::GetClassFilterPickerWidget::FFilterClassFilter::IsClassAllowed

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 211 · function

```
bool FEditorSessionSourceFilterService::GetClassFilterPickerWidget::FFilterClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 211–227

```
213 Если (InClass->HasAnyClassFlags(CLASS_Abstract | CLASS_HideDropDown | CLASS_Deprecated))
215   Возвращает false
218 Если (ExistingClasses.ContainsByPredicate([InClass](TSharedPtr<FClassFilterObject> Object) { return Object->GetClass() == InClass; }))
223   Возвращает false
226 Возвращает InClass->IsChildOf(AActor::StaticClass())
```

<a id="sym-160642"></a>

## FEditorSessionSourceFilterService::GetClassFilterPickerWidget::FFilterClassFilter::IsClassAllowed::__anonc98c43f70202

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 219 · function

```
FEditorSessionSourceFilterService::GetClassFilterPickerWidget::FFilterClassFilter::IsClassAllowed::__anonc98c43f70202(TSharedPtr<FClassFilterObject> Object)
```

Лямбда AST · строки 219–221

```
218 Захват лямбды — [InClass]
220 Возвращает Object->GetClass() == InClass
```

<a id="sym-160643"></a>

## FEditorSessionSourceFilterService::GetClassFilterPickerWidget::FFilterClassFilter::IsUnloadedClassAllowed

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 229 · function

```
bool FEditorSessionSourceFilterService::GetClassFilterPickerWidget::FFilterClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 229–232

```
231 Возвращает InClass->IsChildOf(AActor::StaticClass())
```

<a id="sym-160644"></a>

## FEditorSessionSourceFilterService::GetClassFilterPickerWidget::__anonc98c43f70302

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 249 · function

```
FEditorSessionSourceFilterService::GetClassFilterPickerWidget::__anonc98c43f70302(UClass* Class)
```

Лямбда AST · строки 249–251

```
248 Захват лямбды — [InFilterClassPicked]
250 Вызывает InFilterClassPicked.ExecuteIfBound(Class->GetPathName())
```

<a id="sym-160645"></a>

## GetSavePresetPackageName

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 267 · function

```
bool GetSavePresetPackageName(FString & OutPackageName)
```

AST · строки 267–299

```
269 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
271 Объявляет — const FString DefaultName = LOCTEXT("NewFilterPreset", "NewFilterPreset").ToString();
272 Объявляет — const FString DefaultPath = TEXT("/TraceSourceFilters/");
274 Объявляет — FString UniqueAssetName;
275 Объявляет — FString UniquePackageName;
276 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(DefaultPath / DefaultName, TEXT(""), UniquePackageName, UniqueAssetName)
278 Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
280 Записывает в SaveAssetDialogConfig.DefaultPath значение DefaultPath
281 Записывает в SaveAssetDialogConfig.DefaultAssetName значение FPaths::GetCleanFilename(UniqueAssetName)
282 Вызывает SaveAssetDialogConfig.AssetClassNames.Add(USourceFilterCollection::StaticClass()->GetClassPathName())
283 Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::AllowButWarn
284 Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SaveSourceFilterPresetDialogTitle", "Save Filter Preset")
287 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
288 Объявляет — FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
290 Если (!SaveObjectPath.IsEmpty())
292   Записывает в OutPackageName значение FPackageName::ObjectPathToPackageName(SaveObjectPath)
294   Объявляет — FText OutError;
295   Возвращает FFileHelper::IsFilenameValidForSaving(OutPackageName, OutError)
298 Возвращает false
```

<a id="sym-160646"></a>

## FEditorSessionSourceFilterService::OnSaveAsPreset

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 301 · function

```
void FEditorSessionSourceFilterService::OnSaveAsPreset()
```

AST · строки 301–329

```
303 Объявляет — FString PackageName;
304 Если (!GetSavePresetPackageName(PackageName))
306   Завершает вызов без значения
309 Объявляет — FScopedTransaction Transaction(*FEditorSessionSourceFilterService::TransactionContext, LOCTEXT("SaveAsPreset", "Save As Preset"), nullptr);
312 Объявляет — const FString NewAssetName = FPackageName::GetLongPackageAssetName(PackageName);
313 Объявляет — UPackage* NewPackage = CreatePackage(*PackageName);
314 Объявляет — USourceFilterCollection* NewPreset = NewObject<USourceFilterCollection>(NewPackage, *NewAssetName, RF_Public | RF_Standalone | RF_Transactional);
316 Если (NewPreset)
318   Вызывает NewPreset->CopyData(FilterCollection)
319   Вызывает NewPreset->MarkPackageDirty()
320   Вызывает FAssetRegistryModule::AssetCreated(NewPreset)
323   Объявляет — FString PackageFilename;
324   Если (FPackageName::TryConvertLongPackageNameToFilename(NewPackage->GetName(), PackageFilename, FPackageName::GetAssetPackageExtension()))
326     Вызывает SavePackageHelper(NewPackage, PackageFilename)
```

<a id="sym-160647"></a>

## FEditorSessionSourceFilterService::GetExtender

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 331 · function

```
TSharedPtr<FExtender> FEditorSessionSourceFilterService::GetExtender()
```

AST · строки 331–461

```
333 Если (!Extender.IsValid())
335   Записывает в Extender значение MakeShared<FExtender>()
337   Объявляет — const FName FilterSectionName = TEXT("FilterOptionsMenu");
338   Вызывает Extender->AddMenuExtension(FilterSectionName, EExtensionHook::After, TSharedPtr<FUICommandList>(), FMenuExtensionDelegate::CreateLambda([this](FMenuBuilder& MenuBuilder) -> void { MenuBuilder.AddSubMenu(LOCTEXT("FilterPresetsLabel", "Filter Presets"), LOCTEXT("FilterPresetsTooltip", "Saves currently set of Filters as the default setup."), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& SubMenuBuilder) { SubMenuBuilder.BeginSection(NAME_None, LOCTEXT("FiltersPresetLabel", "Filter Preset(s)")); SubMenuBuilder.AddMenuEntry( LOCTEXT("SaveFiltersPresetLabel", "Save As"), LOCTEXT("SaveFiltersPresetTooltip", "Saves the currently set of Filters as a preset."), FSlateIcon(FSourceFilterStyle::Get().GetStyleSetName(), "SourceFilter.SavePreset"), FUIAction( FExecuteAction::CreateLambda([this]() { OnSaveAsPreset(); }), FCanExecuteAction::CreateLambda([this]() { return FilterCollection->GetFilters().Num() > 0; }) ) ); SubMenuBuilder.AddMenuSeparator(); FAssetPickerConfig AssetPickerConfig; { AssetPickerConfig.SelectionMode = ESelectionMode::Single; AssetPickerConfig.InitialAssetViewType = EAssetViewType::Column; AssetPickerConfig.bFocusSearchBoxWhenOpened = true; AssetPickerConfig.bAllowNullSelection = false; AssetPickerConfig.bShowBottomToolbar = true; AssetPickerConfig.bAutohideSearchBar = false; AssetPickerConfig.bAllowDragging = false; AssetPickerConfig.bCanShowClasses = false; AssetPickerConfig.bShowPathInColumnView = true; AssetPickerConfig.bShowTypeInColumnView = false; AssetPickerConfig.bSortByPathInColumnView = false; AssetPickerConfig.AssetShowWarningText = LOCTEXT("NoPresets_Warning", "No Presets Found"); AssetPickerConfig.Filter.ClassPaths.Add(USourceFilterCollection::StaticClass()->GetClassPathName()); AssetPickerConfig.OnAssetDoubleClicked = FOnAssetDoubleClicked::CreateLambda([this](const FAssetData& InAssetData) { if (UObject* Asset = InAssetData.GetAsset()) { if (USourceFilterCollection* PresetCollection = Cast<USourceFilterCollection>(Asset)) { FilterCollection->CopyData(PresetCollection); } } }); } IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get(); SubMenuBuilder.AddWidget(SNew(SBox) .MinDesiredWidth(250.f) .MinDesiredHeight(400.f) [ ContentBrowser.CreateAssetPicker(AssetPickerConfig) ], FText::GetEmpty() ); SubMenuBuilder.EndSection(); } ) ); }) )
409   Вызывает Extender->AddMenuExtension(FName("FilterPicker"), EExtensionHook::After, TSharedPtr<FUICommandList>(), FMenuExtensionDelegate::CreateLambda([this](FMenuBuilder& MenuBuilder) -> void { MenuBuilder.AddMenuEntry(LOCTEXT("NewSourceFilterBPLabel", "Create new Filter Blueprint"), LOCTEXT("NewSourceFilterBPLabel", "Create new Filter Blueprint"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { FString AssetPath; const FString DefaultFilesystemDirectory = FEditorDirectories::Get().GetLastDirectory(ELastDirectory::NEW_ASSET); if (DefaultFilesystemDirectory.IsEmpty() || !FPackageName::TryConvertFilenameToLongPackageName(DefaultFilesystemDirectory, AssetPath)) { // No saved path, just use the game content root AssetPath = TEXT("/Game"); } // Let user determine new path for Blueprint asset FSaveAssetDialogConfig SaveAssetDialogConfig; SaveAssetDialogConfig.DialogTitleOverride = LOCTEXT("SaveAssetDialogTitle", "Save Asset As"); SaveAssetDialogConfig.DefaultPath = AssetPath; SaveAssetDialogConfig.ExistingAssetPolicy = ESaveAssetDialogExistingAssetPolicy::AllowButWarn; FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser"); FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig); // Check that we have a valid object path to create the blueprint if (!SaveObjectPath.IsEmpty()) { const FString SavePackageName = FPackageName::ObjectPathToPackageName(SaveObjectPath); const FString SavePackagePath = FPaths::GetPath(SavePackageName); const FString SaveAssetName = FPaths::GetBaseFilename(SavePackageName); FEditorDirectories::Get().SetLastDirectory(ELastDirectory::NEW_ASSET, SavePackagePath); IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get(); UBlueprintFactory* Factory = NewObject<UBlueprintFactory>(); Factory->ParentClass = UDataSourceFilter::StaticClass(); // Generate blueprint with DataSourceFilter as its parent class if (UBlueprint* NewFilterBlueprint = Cast<UBlueprint>(AssetTools.CreateAsset(SaveAssetName, SavePackagePath, UBlueprint::StaticClass(), Factory))) { if (GEditor) { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(NewFilterBlueprint); AddFilter(NewFilterBlueprint->GeneratedClass.Get()->GetPathName()); } } } })) ); }))
460 Возвращает Extender
```

<a id="sym-160648"></a>

## FEditorSessionSourceFilterService::GetExtender::__anonc98c43f70402

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 340 · function

```
void FEditorSessionSourceFilterService::GetExtender::__anonc98c43f70402(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 340–406

```
339 Захват лямбды — [this]
341 Вызывает MenuBuilder.AddSubMenu(LOCTEXT("FilterPresetsLabel", "Filter Presets"), LOCTEXT("FilterPresetsTooltip", "Saves currently set of Filters as the default setup."), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& SubMenuBuilder) { SubMenuBuilder.BeginSection(NAME_None, LOCTEXT("FiltersPresetLabel", "Filter Preset(s)")); SubMenuBuilder.AddMenuEntry( LOCTEXT("SaveFiltersPresetLabel", "Save As"), LOCTEXT("SaveFiltersPresetTooltip", "Saves the currently set of Filters as a preset."), FSlateIcon(FSourceFilterStyle::Get().GetStyleSetName(), "SourceFilter.SavePreset"), FUIAction( FExecuteAction::CreateLambda([this]() { OnSaveAsPreset(); }), FCanExecuteAction::CreateLambda([this]() { return FilterCollection->GetFilters().Num() > 0; }) ) ); SubMenuBuilder.AddMenuSeparator(); FAssetPickerConfig AssetPickerConfig; { AssetPickerConfig.SelectionMode = ESelectionMode::Single; AssetPickerConfig.InitialAssetViewType = EAssetViewType::Column; AssetPickerConfig.bFocusSearchBoxWhenOpened = true; AssetPickerConfig.bAllowNullSelection = false; AssetPickerConfig.bShowBottomToolbar = true; AssetPickerConfig.bAutohideSearchBar = false; AssetPickerConfig.bAllowDragging = false; AssetPickerConfig.bCanShowClasses = false; AssetPickerConfig.bShowPathInColumnView = true; AssetPickerConfig.bShowTypeInColumnView = false; AssetPickerConfig.bSortByPathInColumnView = false; AssetPickerConfig.AssetShowWarningText = LOCTEXT("NoPresets_Warning", "No Presets Found"); AssetPickerConfig.Filter.ClassPaths.Add(USourceFilterCollection::StaticClass()->GetClassPathName()); AssetPickerConfig.OnAssetDoubleClicked = FOnAssetDoubleClicked::CreateLambda([this](const FAssetData& InAssetData) { if (UObject* Asset = InAssetData.GetAsset()) { if (USourceFilterCollection* PresetCollection = Cast<USourceFilterCollection>(Asset)) { FilterCollection->CopyData(PresetCollection); } } }); } IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get(); SubMenuBuilder.AddWidget(SNew(SBox) .MinDesiredWidth(250.f) .MinDesiredHeight(400.f) [ ContentBrowser.CreateAssetPicker(AssetPickerConfig) ], FText::GetEmpty() ); SubMenuBuilder.EndSection(); } ) )
```

<a id="sym-160649"></a>

## FEditorSessionSourceFilterService::GetExtender::__anonc98c43f70402::__anonc98c43f70502

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 344 · function

```
FEditorSessionSourceFilterService::GetExtender::__anonc98c43f70402::__anonc98c43f70502(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 344–403

```
343 Захват лямбды — [this]
345 Вызывает SubMenuBuilder.BeginSection(NAME_None, LOCTEXT("FiltersPresetLabel", "Filter Preset(s)"))
347 Вызывает SubMenuBuilder.AddMenuEntry( LOCTEXT("SaveFiltersPresetLabel", "Save As"), LOCTEXT("SaveFiltersPresetTooltip", "Saves the currently set of Filters as a preset."), FSlateIcon(FSourceFilterStyle::Get().GetStyleSetName(), "SourceFilter.SavePreset"), FUIAction( FExecuteAction::CreateLambda([this]() { OnSaveAsPreset(); }), FCanExecuteAction::CreateLambda([this]() { return FilterCollection->GetFilters().Num() > 0; }) ) )
363 Вызывает SubMenuBuilder.AddMenuSeparator()
365 Объявляет — FAssetPickerConfig AssetPickerConfig;
367 Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::Single
368 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::Column
369 Записывает в AssetPickerConfig.bFocusSearchBoxWhenOpened значение true
370 Записывает в AssetPickerConfig.bAllowNullSelection значение false
371 Записывает в AssetPickerConfig.bShowBottomToolbar значение true
372 Записывает в AssetPickerConfig.bAutohideSearchBar значение false
373 Записывает в AssetPickerConfig.bAllowDragging значение false
374 Записывает в AssetPickerConfig.bCanShowClasses значение false
375 Записывает в AssetPickerConfig.bShowPathInColumnView значение true
376 Записывает в AssetPickerConfig.bShowTypeInColumnView значение false
377 Записывает в AssetPickerConfig.bSortByPathInColumnView значение false
379 Записывает в AssetPickerConfig.AssetShowWarningText значение LOCTEXT("NoPresets_Warning", "No Presets Found")
380 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(USourceFilterCollection::StaticClass()->GetClassPathName())
381 Записывает в AssetPickerConfig.OnAssetDoubleClicked значение FOnAssetDoubleClicked::CreateLambda([this](const FAssetData& InAssetData) { if (UObject* Asset = InAssetData.GetAsset()) { if (USourceFilterCollection* PresetCollection = Cast<USourceFilterCollection>(Asset)) { FilterCollection->CopyData(PresetCollection); } } })
393 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
394 Вызывает SubMenuBuilder.AddWidget(SNew(SBox) .MinDesiredWidth(250.f) .MinDesiredHeight(400.f) [ ContentBrowser.CreateAssetPicker(AssetPickerConfig) ], FText::GetEmpty() )
402 Вызывает SubMenuBuilder.EndSection()
```

<a id="sym-160650"></a>

## FEditorSessionSourceFilterService::GetExtender::__anonc98c43f70402::__anonc98c43f70502::__anonc98c43f70602

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 353 · function

```
FEditorSessionSourceFilterService::GetExtender::__anonc98c43f70402::__anonc98c43f70502::__anonc98c43f70602()
```

Лямбда AST · строки 353–355

```
352 Захват лямбды — [this]
354 Вызывает OnSaveAsPreset()
```

<a id="sym-160651"></a>

## FEditorSessionSourceFilterService::GetExtender::__anonc98c43f70402::__anonc98c43f70502::__anonc98c43f70702

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 357 · function

```
FEditorSessionSourceFilterService::GetExtender::__anonc98c43f70402::__anonc98c43f70502::__anonc98c43f70702()
```

Лямбда AST · строки 357–359

```
356 Захват лямбды — [this]
358 Возвращает FilterCollection->GetFilters().Num() > 0
```

<a id="sym-160652"></a>

## FEditorSessionSourceFilterService::GetExtender::__anonc98c43f70402::__anonc98c43f70502::__anonc98c43f70802

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 382 · function

```
FEditorSessionSourceFilterService::GetExtender::__anonc98c43f70402::__anonc98c43f70502::__anonc98c43f70802(const FAssetData& InAssetData)
```

Лямбда AST · строки 382–390

```
381 Захват лямбды — [this]
383 Если (UObject* Asset = InAssetData.GetAsset())
385   Если (USourceFilterCollection* PresetCollection = Cast<USourceFilterCollection>(Asset))
387     Вызывает FilterCollection->CopyData(PresetCollection)
```

<a id="sym-160653"></a>

## FEditorSessionSourceFilterService::GetExtender::__anonc98c43f70902

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 410 · function

```
void FEditorSessionSourceFilterService::GetExtender::__anonc98c43f70902(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 410–457

```
409 Захват лямбды — [this]
411 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("NewSourceFilterBPLabel", "Create new Filter Blueprint"), LOCTEXT("NewSourceFilterBPLabel", "Create new Filter Blueprint"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { FString AssetPath; const FString DefaultFilesystemDirectory = FEditorDirectories::Get().GetLastDirectory(ELastDirectory::NEW_ASSET); if (DefaultFilesystemDirectory.IsEmpty() || !FPackageName::TryConvertFilenameToLongPackageName(DefaultFilesystemDirectory, AssetPath)) { // No saved path, just use the game content root AssetPath = TEXT("/Game"); } // Let user determine new path for Blueprint asset FSaveAssetDialogConfig SaveAssetDialogConfig; SaveAssetDialogConfig.DialogTitleOverride = LOCTEXT("SaveAssetDialogTitle", "Save Asset As"); SaveAssetDialogConfig.DefaultPath = AssetPath; SaveAssetDialogConfig.ExistingAssetPolicy = ESaveAssetDialogExistingAssetPolicy::AllowButWarn; FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser"); FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig); // Check that we have a valid object path to create the blueprint if (!SaveObjectPath.IsEmpty()) { const FString SavePackageName = FPackageName::ObjectPathToPackageName(SaveObjectPath); const FString SavePackagePath = FPaths::GetPath(SavePackageName); const FString SaveAssetName = FPaths::GetBaseFilename(SavePackageName); FEditorDirectories::Get().SetLastDirectory(ELastDirectory::NEW_ASSET, SavePackagePath); IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get(); UBlueprintFactory* Factory = NewObject<UBlueprintFactory>(); Factory->ParentClass = UDataSourceFilter::StaticClass(); // Generate blueprint with DataSourceFilter as its parent class if (UBlueprint* NewFilterBlueprint = Cast<UBlueprint>(AssetTools.CreateAsset(SaveAssetName, SavePackagePath, UBlueprint::StaticClass(), Factory))) { if (GEditor) { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(NewFilterBlueprint); AddFilter(NewFilterBlueprint->GeneratedClass.Get()->GetPathName()); } } } })) )
```

<a id="sym-160654"></a>

## FEditorSessionSourceFilterService::GetExtender::__anonc98c43f70902::__anonc98c43f70a02

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 415 · function

```
FEditorSessionSourceFilterService::GetExtender::__anonc98c43f70902::__anonc98c43f70a02()
```

Лямбда AST · строки 415–455

```
414 Захват лямбды — [this]
416 Объявляет — FString AssetPath;
417 Объявляет — const FString DefaultFilesystemDirectory = FEditorDirectories::Get().GetLastDirectory(ELastDirectory::NEW_ASSET);
418 Если (DefaultFilesystemDirectory.IsEmpty() || !FPackageName::TryConvertFilenameToLongPackageName(DefaultFilesystemDirectory, AssetPath))
421   Записывает в AssetPath значение TEXT("/Game")
425 Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
426 Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SaveAssetDialogTitle", "Save Asset As")
427 Записывает в SaveAssetDialogConfig.DefaultPath значение AssetPath
428 Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::AllowButWarn
430 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
431 Объявляет — FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
434 Если (!SaveObjectPath.IsEmpty())
436   Объявляет — const FString SavePackageName = FPackageName::ObjectPathToPackageName(SaveObjectPath);
437   Объявляет — const FString SavePackagePath = FPaths::GetPath(SavePackageName);
438   Объявляет — const FString SaveAssetName = FPaths::GetBaseFilename(SavePackageName);
439   Вызывает FEditorDirectories::Get().SetLastDirectory(ELastDirectory::NEW_ASSET, SavePackagePath)
441   Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
442   Объявляет — UBlueprintFactory* Factory = NewObject<UBlueprintFactory>();
443   Записывает в Factory->ParentClass значение UDataSourceFilter::StaticClass()
446   Если (UBlueprint* NewFilterBlueprint = Cast<UBlueprint>(AssetTools.CreateAsset(SaveAssetName, SavePackagePath, UBlueprint::StaticClass(), Factory)))
448     Если (GEditor)
450       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(NewFilterBlueprint)
451       Вызывает AddFilter(NewFilterBlueprint->GeneratedClass.Get()->GetPathName())
```

<a id="sym-160655"></a>

## FEditorSessionSourceFilterService::GetWorldObjects

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 463 · function

```
void FEditorSessionSourceFilterService::GetWorldObjects(TArray<TSharedPtr<FWorldObject>> & OutWorldObjects)
```

AST · строки 463–478

```
465 Вызывает HashToWorld.Empty()
467 Объявляет — const TArray<const UWorld*> Worlds = FTraceWorldFiltering::GetWorlds();
468 Перебор — for (const UWorld* World : Worlds)
470   Объявляет — FString WorldName;
471   Вызывает FTraceWorldFiltering::GetWorldDisplayString(World, WorldName)
472   Объявляет — const uint32 WorldHash = GetTypeHash(World);
474   Объявляет — TSharedPtr<FWorldObject> WorldObject = MakeShared<FWorldObject>(WorldName, (uint8)World->WorldType, CAN_TRACE_OBJECT(World), WorldHash);
475   Вызывает OutWorldObjects.Add(WorldObject)
476   Вызывает HashToWorld.Add(WorldHash, World)
```

<a id="sym-160656"></a>

## FEditorSessionSourceFilterService::SetWorldTraceability

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 480 · function

```
void FEditorSessionSourceFilterService::SetWorldTraceability(TSharedRef<FWorldObject> InWorldObject,bool bState)
```

AST · строки 480–486

```
482 Если (const UWorld** WorldPtr = HashToWorld.Find(InWorldObject->GetHash()))
484   Вызывает FTraceWorldFiltering::SetWorldState(*WorldPtr, bState)
```

<a id="sym-160657"></a>

## FEditorSessionSourceFilterService::GetWorldFilters

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 488 · function

```
const TArray<TSharedPtr<IWorldTraceFilter>> & FEditorSessionSourceFilterService::GetWorldFilters()
```

Границы Ctags · строки 488–491

```
490 Возвращает WorldFilters
```

<a id="sym-160658"></a>

## FEditorSessionSourceFilterService::AddClassFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 493 · function

```
void FEditorSessionSourceFilterService::AddClassFilter(const FString & ActorClassName)
```

AST · строки 493–502

```
495 Объявляет — FSoftClassPath ClassPath(ActorClassName);
496 Если (UClass* Class = ClassPath.TryLoadClass<AActor>())
498   Объявляет — const FScopedTransaction Transaction(*FEditorSessionSourceFilterService::TransactionContext, LOCTEXT("AddClassFilter", "Adding Class Filter"), FilterCollection);
500   Вызывает FilterCollection->AddClassFilter(Class)
```

<a id="sym-160659"></a>

## FEditorSessionSourceFilterService::RemoveClassFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 504 · function

```
void FEditorSessionSourceFilterService::RemoveClassFilter(TSharedRef<FClassFilterObject> ClassFilterObject)
```

AST · строки 504–509

```
506 Объявляет — const FScopedTransaction Transaction(*FEditorSessionSourceFilterService::TransactionContext, LOCTEXT("RemoveClassFilter", "Removing Class Filter"), FilterCollection);
508 Вызывает FilterCollection->RemoveClassFilter(ClassFilterObject->GetClass())
```

<a id="sym-160660"></a>

## FEditorSessionSourceFilterService::GetClassFilters

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 511 · function

```
void FEditorSessionSourceFilterService::GetClassFilters(TArray<TSharedPtr<FClassFilterObject>> & OutClasses) const
```

AST · строки 511–517

```
513 Перебор — for (const FActorClassFilter& FilterClass : FilterCollection->GetClassFilters())
515   Вызывает OutClasses.Add(MakeShared<FClassFilterObject>(FilterClass.ActorClass.TryLoadClass<AActor>(), FilterClass.bIncludeDerivedClasses))
```

<a id="sym-160661"></a>

## FEditorSessionSourceFilterService::SetIncludeDerivedClasses

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 519 · function

```
void FEditorSessionSourceFilterService::SetIncludeDerivedClasses(TSharedRef<FClassFilterObject> ClassFilterObject,bool bIncluded)
```

AST · строки 519–524

```
521 Объявляет — const FScopedTransaction Transaction(*FEditorSessionSourceFilterService::TransactionContext, LOCTEXT("AddClassFilter", "Adding Class Filter"), FilterCollection);
523 Вызывает FilterCollection->UpdateClassFilter(ClassFilterObject->GetClass(), bIncluded)
```

<a id="sym-160662"></a>

## FEditorSessionSourceFilterService::PostUndo

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 526 · function

```
void FEditorSessionSourceFilterService::PostUndo(bool bSuccess)
```

Передаёт управление StateChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 526–529

```
528 Вызывает StateChanged()
```

<a id="sym-160663"></a>

## FEditorSessionSourceFilterService::PostRedo

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 531 · function

```
void FEditorSessionSourceFilterService::PostRedo(bool bSuccess)
```

Передаёт управление StateChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 531–534

```
533 Вызывает StateChanged()
```

<a id="sym-160664"></a>

## FEditorSessionSourceFilterService::MatchesContext

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 536 · function

```
bool FEditorSessionSourceFilterService::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

AST · строки 536–547

```
538 Объявляет — TArray<UClass*> MatchingClasses = { UDataSourceFilter::StaticClass(), UDataSourceFilterSet::StaticClass(), USourceFilterCollection::StaticClass() };
540 Возвращает TransactionObjectContexts.ContainsByPredicate([&MatchingClasses](TPair<UObject*, FTransactionObjectEvent>& Pair) { return MatchingClasses.ContainsByPredicate([Pair](UClass* InClass) { return Pair.Key->GetClass()->IsChildOf(InClass); }); })
```

<a id="sym-160665"></a>

## FEditorSessionSourceFilterService::MatchesContext::__anonc98c43f70b02

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 541 · function

```
FEditorSessionSourceFilterService::MatchesContext::__anonc98c43f70b02(TPair<UObject*, FTransactionObjectEvent>& Pair)
```

Лямбда AST · строки 541–546

```
540 Захват лямбды — [&MatchingClasses]
542 Возвращает MatchingClasses.ContainsByPredicate([Pair](UClass* InClass) { return Pair.Key->GetClass()->IsChildOf(InClass); })
```

<a id="sym-160666"></a>

## FEditorSessionSourceFilterService::MatchesContext::__anonc98c43f70b02::__anonc98c43f70c02

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 543 · function

```
FEditorSessionSourceFilterService::MatchesContext::__anonc98c43f70b02::__anonc98c43f70c02(UClass* InClass)
```

Лямбда AST · строки 543–545

```
542 Захват лямбды — [Pair]
544 Возвращает Pair.Key->GetClass()->IsChildOf(InClass)
```

<a id="sym-160667"></a>

## FEditorSessionSourceFilterService::MakeFilterSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 549 · function

```
void FEditorSessionSourceFilterService::MakeFilterSet(TSharedRef<const IFilterObject> ExistingFilter,TSharedRef<const IFilterObject> ExistingFilterOther)
```

AST · строки 549–555

```
551 Объявляет — const FScopedTransaction Transaction(*FEditorSessionSourceFilterService::TransactionContext, LOCTEXT("CreateFilterSet", "Creating Filter Set"), FilterCollection);
552 Вызывает FilterCollection->Modify()
554 Вызывает FilterCollection->MakeFilterSet(CastChecked<UDataSourceFilter>(ExistingFilter->GetFilter()), CastChecked<UDataSourceFilter>(ExistingFilterOther->GetFilter()), EFilterSetMode::AND)
```

<a id="sym-160668"></a>

## FEditorSessionSourceFilterService::MakeFilterSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 557 · function

```
void FEditorSessionSourceFilterService::MakeFilterSet(TSharedRef<const IFilterObject> ExistingFilter,EFilterSetMode Mode)
```

AST · строки 557–563

```
559 Объявляет — const FScopedTransaction Transaction(*FEditorSessionSourceFilterService::TransactionContext, LOCTEXT("CreateFilterSet", "Creating Filter Set"), FilterCollection);
560 Вызывает FilterCollection->Modify()
562 Вызывает FilterCollection->ConvertFilterToSet(CastChecked<UDataSourceFilter>(ExistingFilter->GetFilter()), Mode)
```

<a id="sym-160669"></a>

## FEditorSessionSourceFilterService::MakeTopLevelFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 565 · function

```
void FEditorSessionSourceFilterService::MakeTopLevelFilter(TSharedRef<const IFilterObject> Filter)
```

AST · строки 565–571

```
567 Объявляет — const FScopedTransaction Transaction(*FEditorSessionSourceFilterService::TransactionContext, LOCTEXT("MakeTopLevelFilter", "Make Top Level Filter"), FilterCollection);
568 Вызывает FilterCollection->Modify()
570 Вызывает FilterCollection->MoveFilter(CastChecked<UDataSourceFilter>(Filter->GetFilter()), nullptr)
```

<a id="sym-160670"></a>

## FEditorSessionSourceFilterService::PopulateTreeView

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 573 · function

```
void FEditorSessionSourceFilterService::PopulateTreeView(FTreeViewDataBuilder & InBuilder)
```

AST · строки 573–584

```
575 Объявляет — const TArray<UDataSourceFilter*>& Filters = FilterCollection->GetFilters();
576 Перебор — for (UDataSourceFilter* Filter : Filters)
578   Если (Filter)
580     Объявляет — TSharedRef<IFilterObject> FilterObject = AddFilterObjectToDataBuilder(Filter, InBuilder);
581     Вызывает InBuilder.AddFilterObject(FilterObject)
```

<a id="sym-160671"></a>

## FEditorSessionSourceFilterService::AddReferencedObjects

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 586 · function

```
void FEditorSessionSourceFilterService::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 586–592

```
588 Перебор — for (auto& Blueprint : DelegateRegisteredBlueprints)
590   Вызывает Collector.AddReferencedObject(Blueprint)
```

<a id="sym-160672"></a>

## FEditorSessionSourceFilterService::AddFilterObjectToDataBuilder

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 594 · function

```
TSharedRef<IFilterObject> FEditorSessionSourceFilterService::AddFilterObjectToDataBuilder(UDataSourceFilter * Filter,FTreeViewDataBuilder & InBuilder)
```

AST · строки 594–628

```
596 Если (UDataSourceFilterSet* FilterSet = Cast<UDataSourceFilterSet>(Filter))
599   Объявляет — TArray<TSharedPtr<IFilterObject>> ChildObjects;
600   Перебор — for (UDataSourceFilter* ChildFilter : FilterSet->GetFilters())
602     Если (ChildFilter)
604       Объявляет — TSharedRef<IFilterObject> ChildFilterObject = AddFilterObjectToDataBuilder(ChildFilter, InBuilder);
605       Вызывает ChildObjects.Add(ChildFilterObject)
609   Объявляет — TSharedRef<IFilterObject> FilterSetObject = MakeShared<FFilterSetObject>(*Cast<IDataSourceFilterSetInterface>(FilterSet), *Cast<IDataSourceFilterInterface>(Filter), ChildObjects, AsShared());
611   Вызывает InBuilder.AddChildFilterObject(ChildObjects, FilterSetObject)
613   Возвращает FilterSetObject
615 Иначе
617   Объявляет — TSharedRef<IFilterObject> FilterObject = MakeShared<FFilterObject>(*Cast<IDataSourceFilterInterface>(Filter), AsShared());
619   Если (Filter->GetClass()->ClassGeneratedBy)
621     Объявляет — UBlueprint* Blueprint = CastChecked<UBlueprint>(Filter->GetClass()->ClassGeneratedBy);
622     Вызывает Blueprint->OnCompiled().AddSP(this, &FEditorSessionSourceFilterService::OnBlueprintCompiled)
623     Вызывает DelegateRegisteredBlueprints.Add(Blueprint)
626   Возвращает FilterObject
```

<a id="sym-160673"></a>

## FEditorSessionSourceFilterService::SetupWorldFilters

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 630 · function

```
void FEditorSessionSourceFilterService::SetupWorldFilters()
```

AST · строки 630–653

```
632 Вызывает WorldFilters.Add( MakeShared<FWorldTypeTraceFilter>([this](uint8 TypeValue, bool bState) -> void { FTraceWorldFiltering::SetStateByWorldType((EWorldType::Type)TypeValue, bState); }, [this](uint8 TypeValue) -> bool { return FTraceWorldFiltering::IsWorldTypeTraceable((EWorldType::Type)TypeValue); }) )
643 Вызывает WorldFilters.Add( MakeShared<FWorldNetModeTraceFilter>([this](uint8 TypeValue, bool bState) -> void { FTraceWorldFiltering::SetStateByWorldNetMode((ENetMode)TypeValue, bState); }, [this](uint8 TypeValue) -> bool { return FTraceWorldFiltering::IsWorldNetModeTraceable((ENetMode)TypeValue); }) )
```

<a id="sym-160674"></a>

## FEditorSessionSourceFilterService::SetupWorldFilters::__anonc98c43f70d02

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 634 · function

```
void FEditorSessionSourceFilterService::SetupWorldFilters::__anonc98c43f70d02(uint8 TypeValue, bool bState)
```

Лямбда AST · строки 634–636

```
633 Захват лямбды — [this]
635 Вызывает FTraceWorldFiltering::SetStateByWorldType((EWorldType::Type)TypeValue, bState)
```

<a id="sym-160675"></a>

## FEditorSessionSourceFilterService::SetupWorldFilters::__anonc98c43f70e02

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 638 · function

```
bool FEditorSessionSourceFilterService::SetupWorldFilters::__anonc98c43f70e02(uint8 TypeValue)
```

Лямбда AST · строки 638–640

```
637 Захват лямбды — [this]
639 Возвращает FTraceWorldFiltering::IsWorldTypeTraceable((EWorldType::Type)TypeValue)
```

<a id="sym-160676"></a>

## FEditorSessionSourceFilterService::SetupWorldFilters::__anonc98c43f70f02

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 645 · function

```
void FEditorSessionSourceFilterService::SetupWorldFilters::__anonc98c43f70f02(uint8 TypeValue, bool bState)
```

Лямбда AST · строки 645–647

```
644 Захват лямбды — [this]
646 Вызывает FTraceWorldFiltering::SetStateByWorldNetMode((ENetMode)TypeValue, bState)
```

<a id="sym-160677"></a>

## FEditorSessionSourceFilterService::SetupWorldFilters::__anonc98c43f71002

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 649 · function

```
bool FEditorSessionSourceFilterService::SetupWorldFilters::__anonc98c43f71002(uint8 TypeValue)
```

Лямбда AST · строки 649–651

```
648 Захват лямбды — [this]
650 Возвращает FTraceWorldFiltering::IsWorldNetModeTraceable((ENetMode)TypeValue)
```

<a id="sym-160678"></a>

## FEditorSessionSourceFilterService::OnAssetsPendingDelete

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 655 · function

```
void FEditorSessionSourceFilterService::OnAssetsPendingDelete(TArray<UObject * > const & ObjectsForDelete)
```

AST · строки 655–661

```
657 Вызывает DelegateRegisteredBlueprints.RemoveAll([&ObjectsForDelete](UBlueprint* Blueprint) { return ObjectsForDelete.Contains(Blueprint); })
```

<a id="sym-160679"></a>

## FEditorSessionSourceFilterService::OnAssetsPendingDelete::__anonc98c43f71102

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 658 · function

```
FEditorSessionSourceFilterService::OnAssetsPendingDelete::__anonc98c43f71102(UBlueprint* Blueprint)
```

Лямбда AST · строки 658–660

```
657 Захват лямбды — [&ObjectsForDelete]
659 Возвращает ObjectsForDelete.Contains(Blueprint)
```

<a id="sym-160680"></a>

## FEditorSessionSourceFilterService::OnBlueprintCompiled

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 663 · function

```
void FEditorSessionSourceFilterService::OnBlueprintCompiled(UBlueprint * InBlueprint)
```

AST · строки 663–673

```
665 Если (InBlueprint)
667   Перебор — for (UBlueprint* Blueprint : DelegateRegisteredBlueprints)
669     Вызывает Blueprint->OnCompiled().RemoveAll(this)
671   Вызывает DelegateRegisteredBlueprints.Empty()
```

<a id="sym-160681"></a>

## FEditorSessionSourceFilterService::OnObjectsReplaced

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.cpp, строка 675 · function

```
void FEditorSessionSourceFilterService::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementsMap)
```

AST · строки 675–681

```
677 Если (FilterCollection)
679   Вызывает FilterCollection->OnObjectsReplaced(ReplacementsMap)
```

<a id="sym-160682"></a>

## FEditorSessionSourceFilterService::FEditorSessionSourceFilterService

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 23 · prototype

```
FEditorSessionSourceFilterService::FEditorSessionSourceFilterService()
```

[Разбор связанной реализации](symbols-0161.md#sym-160622)

<a id="sym-160683"></a>

## FEditorSessionSourceFilterService::~FEditorSessionSourceFilterService

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 24 · prototype

```
FEditorSessionSourceFilterService::~FEditorSessionSourceFilterService()
```

[Разбор связанной реализации](symbols-0161.md#sym-160623)

<a id="sym-160684"></a>

## FEditorSessionSourceFilterService::PopulateTreeView

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 27 · prototype

```
void FEditorSessionSourceFilterService::PopulateTreeView(FTreeViewDataBuilder & InBuilder)
```

[Разбор связанной реализации](symbols-0161.md#sym-160670)

Комментарий исходника

```
Begin ISessionSourceFilterService overrides
```

<a id="sym-160685"></a>

## FEditorSessionSourceFilterService::AddFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 28 · prototype

```
void FEditorSessionSourceFilterService::AddFilter(const FString & FilterClassName)
```

[Разбор связанной реализации](symbols-0161.md#sym-160624)

<a id="sym-160686"></a>

## FEditorSessionSourceFilterService::AddFilterToSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 29 · prototype

```
void FEditorSessionSourceFilterService::AddFilterToSet(TSharedRef<const IFilterObject> FilterSet,const FString & FilterClassName)
```

[Разбор связанной реализации](symbols-0161.md#sym-160625)

<a id="sym-160687"></a>

## FEditorSessionSourceFilterService::AddFilterToSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 30 · prototype

```
void FEditorSessionSourceFilterService::AddFilterToSet(TSharedRef<const IFilterObject> FilterSet,TSharedRef<const IFilterObject> ExistingFilter)
```

[Разбор связанной реализации](symbols-0161.md#sym-160626)

<a id="sym-160688"></a>

## FEditorSessionSourceFilterService::MakeFilterSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 31 · prototype

```
void FEditorSessionSourceFilterService::MakeFilterSet(TSharedRef<const IFilterObject> ExistingFilter,EFilterSetMode Mode)
```

[Разбор связанной реализации](symbols-0161.md#sym-160668)

<a id="sym-160689"></a>

## FEditorSessionSourceFilterService::MakeFilterSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 32 · prototype

```
void FEditorSessionSourceFilterService::MakeFilterSet(TSharedRef<const IFilterObject> ExistingFilter,TSharedRef<const IFilterObject> ExistingFilterOther)
```

[Разбор связанной реализации](symbols-0161.md#sym-160667)

<a id="sym-160690"></a>

## FEditorSessionSourceFilterService::MakeTopLevelFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 33 · prototype

```
void FEditorSessionSourceFilterService::MakeTopLevelFilter(TSharedRef<const IFilterObject> Filter)
```

[Разбор связанной реализации](symbols-0161.md#sym-160669)

<a id="sym-160691"></a>

## FEditorSessionSourceFilterService::RemoveFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 34 · prototype

```
void FEditorSessionSourceFilterService::RemoveFilter(TSharedRef<const IFilterObject> InFilter)
```

[Разбор связанной реализации](symbols-0161.md#sym-160627)

<a id="sym-160692"></a>

## FEditorSessionSourceFilterService::SetFilterSetMode

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 35 · prototype

```
void FEditorSessionSourceFilterService::SetFilterSetMode(TSharedRef<const IFilterObject> InFilter,EFilterSetMode Mode)
```

[Разбор связанной реализации](symbols-0161.md#sym-160628)

<a id="sym-160693"></a>

## FEditorSessionSourceFilterService::SetFilterState

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 36 · prototype

```
void FEditorSessionSourceFilterService::SetFilterState(TSharedRef<const IFilterObject> InFilter,bool bState)
```

[Разбор связанной реализации](symbols-0161.md#sym-160629)

<a id="sym-160694"></a>

## FEditorSessionSourceFilterService::ResetFilters

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 37 · prototype

```
void FEditorSessionSourceFilterService::ResetFilters()
```

[Разбор связанной реализации](symbols-0161.md#sym-160630)

<a id="sym-160695"></a>

## FEditorSessionSourceFilterService::GetOnSessionStateChanged

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 38 · function

```
FOnSessionStateChanged & FEditorSessionSourceFilterService::GetOnSessionStateChanged()
```

Границы Ctags · строки 38–38

```
38 Возвращает OnSessionStateChanged
```

<a id="sym-160696"></a>

## FEditorSessionSourceFilterService::UpdateFilterSettings

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 39 · prototype

```
void FEditorSessionSourceFilterService::UpdateFilterSettings(UTraceSourceFilteringSettings * InSettings)
```

[Разбор связанной реализации](symbols-0161.md#sym-160632)

<a id="sym-160697"></a>

## FEditorSessionSourceFilterService::GetFilterSettings

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 40 · prototype

```
UTraceSourceFilteringSettings * FEditorSessionSourceFilterService::GetFilterSettings()
```

[Разбор связанной реализации](symbols-0161.md#sym-160633)

<a id="sym-160698"></a>

## FEditorSessionSourceFilterService::IsActionPending

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 41 · prototype

```
bool FEditorSessionSourceFilterService::IsActionPending() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160634)

<a id="sym-160699"></a>

## FEditorSessionSourceFilterService::GetFilterPickerWidget

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 42 · prototype

```
TSharedRef<SWidget> FEditorSessionSourceFilterService::GetFilterPickerWidget(FOnFilterClassPicked InFilterClassPicked)
```

[Разбор связанной реализации](symbols-0161.md#sym-160635)

<a id="sym-160700"></a>

## FEditorSessionSourceFilterService::GetClassFilterPickerWidget

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 43 · prototype

```
TSharedRef<SWidget> FEditorSessionSourceFilterService::GetClassFilterPickerWidget(FOnFilterClassPicked InFilterClassPicked)
```

[Разбор связанной реализации](symbols-0161.md#sym-160639)

<a id="sym-160701"></a>

## FEditorSessionSourceFilterService::GetExtender

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 44 · prototype

```
TSharedPtr<FExtender> FEditorSessionSourceFilterService::GetExtender()
```

[Разбор связанной реализации](symbols-0161.md#sym-160647)

<a id="sym-160702"></a>

## FEditorSessionSourceFilterService::GetWorldObjects

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 45 · prototype

```
void FEditorSessionSourceFilterService::GetWorldObjects(TArray<TSharedPtr<FWorldObject>> & OutWorldObjects)
```

[Разбор связанной реализации](symbols-0161.md#sym-160655)

<a id="sym-160703"></a>

## FEditorSessionSourceFilterService::SetWorldTraceability

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 46 · prototype

```
void FEditorSessionSourceFilterService::SetWorldTraceability(TSharedRef<FWorldObject> InWorldObject,bool bState)
```

[Разбор связанной реализации](symbols-0161.md#sym-160656)

<a id="sym-160704"></a>

## FEditorSessionSourceFilterService::GetWorldFilters

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 47 · prototype

```
const TArray<TSharedPtr<IWorldTraceFilter>> & FEditorSessionSourceFilterService::GetWorldFilters()
```

[Разбор связанной реализации](symbols-0161.md#sym-160657)

<a id="sym-160705"></a>

## FEditorSessionSourceFilterService::AddClassFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 48 · prototype

```
void FEditorSessionSourceFilterService::AddClassFilter(const FString & ActorClassName)
```

[Разбор связанной реализации](symbols-0161.md#sym-160658)

<a id="sym-160706"></a>

## FEditorSessionSourceFilterService::RemoveClassFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 49 · prototype

```
void FEditorSessionSourceFilterService::RemoveClassFilter(TSharedRef<FClassFilterObject> ClassFilterObject)
```

[Разбор связанной реализации](symbols-0161.md#sym-160659)

<a id="sym-160707"></a>

## FEditorSessionSourceFilterService::GetClassFilters

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 50 · prototype

```
void FEditorSessionSourceFilterService::GetClassFilters(TArray<TSharedPtr<FClassFilterObject>> & OutClasses) const
```

[Разбор связанной реализации](symbols-0161.md#sym-160660)

<a id="sym-160708"></a>

## FEditorSessionSourceFilterService::SetIncludeDerivedClasses

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 51 · prototype

```
void FEditorSessionSourceFilterService::SetIncludeDerivedClasses(TSharedRef<FClassFilterObject> ClassFilterObject,bool bIncluded)
```

[Разбор связанной реализации](symbols-0161.md#sym-160661)

<a id="sym-160709"></a>

## FEditorSessionSourceFilterService::PostUndo

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 55 · prototype

```
void FEditorSessionSourceFilterService::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0161.md#sym-160662)

Комментарий исходника

```
Begin FEditorUndoClient overrides
```

<a id="sym-160710"></a>

## FEditorSessionSourceFilterService::PostRedo

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 56 · prototype

```
void FEditorSessionSourceFilterService::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0161.md#sym-160663)

<a id="sym-160711"></a>

## FEditorSessionSourceFilterService::MatchesContext

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 57 · prototype

```
bool FEditorSessionSourceFilterService::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

[Разбор связанной реализации](symbols-0161.md#sym-160664)

<a id="sym-160712"></a>

## FEditorSessionSourceFilterService::AddReferencedObjects

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 61 · prototype

```
void FEditorSessionSourceFilterService::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0161.md#sym-160671)

Комментарий исходника

```
Begin FGCObject overrides
```

<a id="sym-160713"></a>

## FEditorSessionSourceFilterService::GetReferencerName

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 62 · function

```
FString FEditorSessionSourceFilterService::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FEditorSessionSourceFilterService". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает TEXT("FEditorSessionSourceFilterService")
```

<a id="sym-160714"></a>

## FEditorSessionSourceFilterService::StateChanged

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 70 · prototype

```
void FEditorSessionSourceFilterService::StateChanged()
```

[Разбор связанной реализации](symbols-0161.md#sym-160631)

Комментарий исходника

```
Fires the OnSessionStateChanged delegate, indicating that the contained data has changed
```

<a id="sym-160715"></a>

## FEditorSessionSourceFilterService::OnSaveAsPreset

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 73 · prototype

```
void FEditorSessionSourceFilterService::OnSaveAsPreset()
```

[Разбор связанной реализации](symbols-0161.md#sym-160646)

Комментарий исходника

```
Callback for whenever the user opts to save the current filtering state as a preset
```

<a id="sym-160716"></a>

## FEditorSessionSourceFilterService::OnBlueprintCompiled

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 76 · prototype

```
void FEditorSessionSourceFilterService::OnBlueprintCompiled(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-0161.md#sym-160680)

Комментарий исходника

```
Callback for whenever any Filter instance blueprint class gets (re)compiled
```

<a id="sym-160717"></a>

## FEditorSessionSourceFilterService::OnObjectsReplaced

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 79 · prototype

```
void FEditorSessionSourceFilterService::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementsMap)
```

[Разбор связанной реализации](symbols-0161.md#sym-160681)

Комментарий исходника

```
Callback for whenever any Filter blueprint instances are reinstanced
```

<a id="sym-160718"></a>

## FEditorSessionSourceFilterService::AddFilterObjectToDataBuilder

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 82 · prototype

```
TSharedRef<IFilterObject> FEditorSessionSourceFilterService::AddFilterObjectToDataBuilder(UDataSourceFilter * Filter,FTreeViewDataBuilder & InBuilder)
```

[Разбор связанной реализации](symbols-0161.md#sym-160672)

Комментарий исходника

```
Helper function to populate FTreeViewDataBuilder with a specific FilterObject
```

<a id="sym-160719"></a>

## FEditorSessionSourceFilterService::SetupWorldFilters

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 84 · prototype

```
void FEditorSessionSourceFilterService::SetupWorldFilters()
```

[Разбор связанной реализации](symbols-0161.md#sym-160673)

<a id="sym-160720"></a>

## FEditorSessionSourceFilterService::OnAssetsPendingDelete

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/EditorSessionSourceFilterService.h, строка 87 · prototype

```
void FEditorSessionSourceFilterService::OnAssetsPendingDelete(TArray<UObject * > const & ObjectsForDelete)
```

[Разбор связанной реализации](symbols-0161.md#sym-160678)

Комментарий исходника

```
Callback for whenever any Filter instance blueprint class gets deleted
```

<a id="sym-160721"></a>

## FFilterDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterDragDropOperation.h, строка 15 · prototype

```
FFilterDragDropOp::DRAG_DROP_OPERATOR_TYPE(FFilterDragDropOp,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-160722"></a>

## FFilterDragDropOp::GetDefaultDecorator

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterDragDropOperation.h, строка 20 · function

```
TSharedPtr<SWidget> FFilterDragDropOp::GetDefaultDecorator() const
```

AST · строки 20–46

```
22 Возвращает SNew(SBorder) .BorderImage(FSourceFilterStyle::GetBrush("SourceFilter.DragDrop.Border")) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(2, 1, 0, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FSourceFilterStyle::Get(), "SourceFilter.TextStyle") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.12")) .Text(this, &FFilterDragDropOp::GetIconText) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 0, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &FFilterDragDropOp::GetHoverText) ] ]
```

<a id="sym-160723"></a>

## FFilterDragDropOp::GetHoverText

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterDragDropOperation.h, строка 48 · function

```
FText FFilterDragDropOp::GetHoverText() const
```

AST · строки 48–51

```
50 Возвращает Text
```

<a id="sym-160724"></a>

## FFilterDragDropOp::GetIconText

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterDragDropOperation.h, строка 53 · function

```
FText FFilterDragDropOp::GetIconText() const
```

AST · строки 53–56

```
55 Возвращает IconText
```

<a id="sym-160725"></a>

## FFilterDragDropOp::SetIconText

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterDragDropOperation.h, строка 58 · function

```
void FFilterDragDropOp::SetIconText(FText InText)
```

Выполняет присваивание IconText из InText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–61

```
60 Записывает в IconText значение InText
```

<a id="sym-160726"></a>

## FFilterDragDropOp::SetText

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterDragDropOperation.h, строка 63 · function

```
void FFilterDragDropOp::SetText(FText InText)
```

Выполняет присваивание Text из InText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–66

```
65 Записывает в Text значение InText
```

<a id="sym-160727"></a>

## FFilterDragDropOp::Reset

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterDragDropOperation.h, строка 68 · function

```
void FFilterDragDropOp::Reset()
```

AST · строки 68–72

```
70 Записывает в Text значение FText::FromString(TEXT("Invalid Operation"))
71 Записывает в IconText значение FText::FromString(FString(TEXT("\xf05e")))
```

<a id="sym-160728"></a>

## FFilterDragDropOp::New

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterDragDropOperation.h, строка 74 · function

```
TSharedRef<FFilterDragDropOp> FFilterDragDropOp::New(TSharedRef<class IFilterObject> InFilterObject)
```

AST · строки 74–81

```
76 Объявляет — TSharedRef<FFilterDragDropOp> Operation = MakeShareable(new FFilterDragDropOp);
77 Записывает в Operation->FilterObject значение InFilterObject
78 Вызывает Operation->Reset()
79 Вызывает Operation->Construct()
80 Возвращает Operation
```

<a id="sym-160729"></a>

## FFilterObject::FFilterObject

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterObject.cpp, строка 16 · function

```
FFilterObject::FFilterObject(IDataSourceFilterInterface & InFilter,TSharedRef<ISessionSourceFilterService> InSessionFilterService)
```

AST · строки 16–19

```
16 Инициализирует — : SessionFilterService(InSessionFilterService)
18 Записывает в WeakInterface значение &InFilter
```

<a id="sym-160730"></a>

## FFilterObject::GetDisplayText

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterObject.cpp, строка 21 · function

```
FText FFilterObject::GetDisplayText() const
```

AST · строки 21–49

```
23 Объявляет — FText Text;
24 Если (GetFilter())
26   Вызывает WeakInterface->Execute_GetDisplayText(WeakInterface.GetObject(), Text)
28   Объявляет — const FDataSourceFilterConfiguration& Configuration = WeakInterface->GetConfiguration();
29   Объявляет — FText PrefixText;
30   Объявляет — FText PostFixText;
32   Если (Configuration.bOnlyApplyDuringActorSpawn)
34     Записывает в PrefixText значение LOCTEXT("OnSpawnLabel", "OnSpawn: ")
36   Иначе
36     Если (Configuration.bCanRunAsynchronously)
38       Записывает в PrefixText значение LOCTEXT("AsyncLabel", "Asynchronously: ")
41   Если (Configuration.FilterApplyingTickInterval != 1)
43     Записывает в PostFixText значение FText::Format(LOCTEXT("PostFixConfigurationTextFormat", " [Applied every {0} frames]"), { FText::FromString(FString::FromInt(Configuration.FilterApplyingTickInterval)) })
46   Записывает в Text значение FText::Format(LOCTEXT("DisplayTextFormat", "{0}{1}{2}"), { PrefixText, Text, PostFixText } )
48 Возвращает Text
```

<a id="sym-160731"></a>

## FFilterObject::GetToolTipText

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterObject.cpp, строка 51 · function

```
FText FFilterObject::GetToolTipText() const
```

AST · строки 51–59

```
53 Объявляет — FText Text;
54 Если (GetFilter())
56   Вызывает WeakInterface->Execute_GetToolTipText(WeakInterface.GetObject(), Text)
58 Возвращает Text
```

<a id="sym-160732"></a>

## FFilterObject::GetFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterObject.cpp, строка 61 · function

```
UObject * FFilterObject::GetFilter() const
```

Возвращает результат WeakInterface.GetObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает WeakInterface.GetObject()
```

<a id="sym-160733"></a>

## FFilterObject::IsFilterEnabled

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterObject.cpp, строка 66 · function

```
bool FFilterObject::IsFilterEnabled() const
```

AST · строки 66–74

```
68 Если (GetFilter())
70   Возвращает WeakInterface->IsEnabled()
73 Возвращает false
```

<a id="sym-160734"></a>

## FFilterObject::MakeWidget

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterObject.cpp, строка 76 · function

```
TSharedRef<SWidget> FFilterObject::MakeWidget(TSharedRef<SWrapBox> ParentWrapBox) const
```

AST · строки 76–105

```
78 Объявляет — TSharedPtr<SHorizontalBox> WidgetBox;
80 Операция — ParentWrapBox->AddSlot() [ SAssignNew(WidgetBox, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 2, 0) [ SNew(SBorder) .BorderImage(FSourceFilterStyle::GetBrush("SourceFilter.FilterBrush")) .BorderBackgroundColor(FLinearColor(0.25f, 0.25f, 0.25f, 0.9f)) .ForegroundColor(FLinearColor::White) .Padding(FMargin(4.f)) [ SNew(STextBlock) .TextStyle(FSourceFilterStyle::Get(), "SourceFilter.TextStyle") .Text_Lambda([this]() { return GetDisplayText(); }) .ToolTipText_Lambda([this]() { return GetToolTipText(); }) ] ] ]
101 Объявляет — TAttribute<bool> FilterEnabled = TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &FFilterObject::IsFilterEnabled));
102 Вызывает WidgetBox->SetEnabled(FilterEnabled)
104 Возвращает ParentWrapBox
```

<a id="sym-160735"></a>

## FFilterObject::MakeWidget::__anond14965810102

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterObject.cpp, строка 95 · function

```
FFilterObject::MakeWidget::__anond14965810102()
```

Лямбда AST · строки 95–95

```
95 Захват лямбды — [this]
95 Возвращает GetDisplayText()
```

<a id="sym-160736"></a>

## FFilterObject::MakeWidget::__anond14965810202

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterObject.cpp, строка 96 · function

```
FFilterObject::MakeWidget::__anond14965810202()
```

Лямбда AST · строки 96–96

```
96 Захват лямбды — [this]
96 Возвращает GetToolTipText()
```

<a id="sym-160737"></a>

## FFilterObject::HandleDragEnter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterObject.cpp, строка 107 · function

```
FReply FFilterObject::HandleDragEnter(const FDragDropEvent & DragDropEvent)
```

AST · строки 107–132

```
109 Объявляет — TSharedPtr<FFilterDragDropOp> FilterDragOp = DragDropEvent.GetOperationAs<FFilterDragDropOp>();
111 Если (FilterDragOp.IsValid())
114   Если (FilterDragOp->FilterObject.Pin()->GetFilter()->Implements<UDataSourceFilterInterface>())
117     Если (FilterDragOp->FilterObject.Pin() != AsShared())
119       Вызывает FilterDragOp->SetIconText(FText::FromString(TEXT("\xf0fe")))
120       Вызывает FilterDragOp->SetText(LOCTEXT("CreateFilterToSetDragOpLabel", "Create Filter Set"))
122     Иначе
124       Вызывает FilterDragOp->Reset()
127     Возвращает FReply::Handled()
131 Возвращает FReply::Unhandled()
```

<a id="sym-160738"></a>

## FFilterObject::HandleDragLeave

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterObject.cpp, строка 134 · function

```
void FFilterObject::HandleDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 134–141

```
136 Объявляет — TSharedPtr<FFilterDragDropOp> FilterDragOp = DragDropEvent.GetOperationAs<FFilterDragDropOp>();
137 Если (FilterDragOp.IsValid())
139   Вызывает FilterDragOp->Reset()
```

<a id="sym-160739"></a>

## FFilterObject::HandleDrop

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterObject.cpp, строка 143 · function

```
FReply FFilterObject::HandleDrop(const FDragDropEvent & DragDropEvent)
```

AST · строки 143–160

```
145 Объявляет — TSharedPtr<FFilterDragDropOp> FilterDragOp = DragDropEvent.GetOperationAs<FFilterDragDropOp>();
147 Если (FilterDragOp.IsValid())
149   Если (FilterDragOp->FilterObject.Pin()->GetFilter()->Implements<UDataSourceFilterInterface>() && FilterDragOp->FilterObject.Pin() != AsShared())
152     Вызывает SessionFilterService->MakeFilterSet(AsShared(), FilterDragOp->FilterObject.Pin()->AsShared())
153     Возвращает FReply::Handled()
156   Возвращает FReply::Handled()
159 Возвращает FReply::Unhandled()
```

<a id="sym-160740"></a>

## FFilterObject::FFilterObject

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterObject.h, строка 14 · prototype

```
FFilterObject::FFilterObject(IDataSourceFilterInterface & InFilter,TSharedRef<ISessionSourceFilterService> InSessionFilterService)
```

[Разбор связанной реализации](symbols-0161.md#sym-160729)

<a id="sym-160741"></a>

## FFilterObject::GetDisplayText

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterObject.h, строка 17 · prototype

```
FText FFilterObject::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160730)

Комментарий исходника

```
Begin IFilterObject overrides
```

<a id="sym-160742"></a>

## FFilterObject::GetToolTipText

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterObject.h, строка 18 · prototype

```
FText FFilterObject::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160731)

<a id="sym-160743"></a>

## FFilterObject::GetFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterObject.h, строка 19 · prototype

```
UObject * FFilterObject::GetFilter() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160732)

<a id="sym-160744"></a>

## FFilterObject::IsFilterEnabled

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterObject.h, строка 20 · prototype

```
bool FFilterObject::IsFilterEnabled() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160733)

<a id="sym-160745"></a>

## FFilterObject::MakeWidget

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterObject.h, строка 21 · prototype

```
TSharedRef<SWidget> FFilterObject::MakeWidget(TSharedRef<SWrapBox> ParentWrapBox) const
```

[Разбор связанной реализации](symbols-0161.md#sym-160734)

<a id="sym-160746"></a>

## FFilterObject::HandleDragEnter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterObject.h, строка 22 · prototype

```
FReply FFilterObject::HandleDragEnter(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0161.md#sym-160737)

<a id="sym-160747"></a>

## FFilterObject::HandleDragLeave

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterObject.h, строка 23 · prototype

```
void FFilterObject::HandleDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0161.md#sym-160738)

<a id="sym-160748"></a>

## FFilterObject::HandleDrop

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterObject.h, строка 24 · prototype

```
FReply FFilterObject::HandleDrop(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0161.md#sym-160739)

<a id="sym-160749"></a>

## FFilterSetObject::FFilterSetObject

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterSetObject.cpp, строка 18 · function

```
FFilterSetObject::FFilterSetObject(IDataSourceFilterSetInterface & InFilterSet,IDataSourceFilterInterface & InFilter,const TArray<TSharedPtr<IFilterObject>> & InChildFilters,TSharedRef<ISessionSourceFilterService> InSessionFilterService)
```

AST · строки 18–22

```
18 Инициализирует — : ChildFilters(InChildFilters), SessionFilterService(InSessionFilterService), FilterSetModeEnumPtr(FindObject<UEnum>(nullptr, TEXT("/Script/SourceFilteringCore.EFilterSetMode"), EFindObjectFlags::ExactClass))
20 Записывает в WeakFilter значение &InFilter
21 Записывает в WeakFilterSet значение &InFilterSet
```

<a id="sym-160750"></a>

## FFilterSetObject::GetDisplayText

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterSetObject.cpp, строка 24 · function

```
FText FFilterSetObject::GetDisplayText() const
```

AST · строки 24–32

```
26 Объявляет — FText Text;
27 Если (GetFilter())
29   Вызывает WeakFilter->GetDisplayText_Implementation(Text)
31 Возвращает Text
```

<a id="sym-160751"></a>

## FFilterSetObject::GetToolTipText

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterSetObject.cpp, строка 34 · function

```
FText FFilterSetObject::GetToolTipText() const
```

AST · строки 34–42

```
36 Объявляет — FText Text;
37 Если (GetFilter())
39   Вызывает WeakFilter->GetToolTipText_Implementation(Text)
41 Возвращает Text
```

<a id="sym-160752"></a>

## FFilterSetObject::GetFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterSetObject.cpp, строка 44 · function

```
UObject * FFilterSetObject::GetFilter() const
```

Возвращает результат WeakFilter.GetObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает WeakFilter.GetObject()
```

<a id="sym-160753"></a>

## FFilterSetObject::IsFilterEnabled

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterSetObject.cpp, строка 49 · function

```
bool FFilterSetObject::IsFilterEnabled() const
```

AST · строки 49–57

```
51 Если (GetFilter())
53   Возвращает WeakFilter->IsEnabled()
56 Возвращает false
```

<a id="sym-160754"></a>

## FFilterSetObject::AddFilterSetModeWidget

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterSetObject.cpp, строка 59 · function

```
void FFilterSetObject::AddFilterSetModeWidget(TSharedRef<SWrapBox> ParentWrapBox) const
```

AST · строки 59–126

```
61 Операция — ParentWrapBox->AddSlot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 2, 0) .VAlign(VAlign_Center) [ SNew(SComboButton) .ComboButtonStyle(FSourceFilterStyle::Get(), "SourceFilter.ComboButton") .ButtonStyle(FSourceFilterStyle::Get(), FName(*("SourceFilter.FilterSetOperation." + FilterSetModeEnumPtr->GetNameStringByValue((int64)WeakFilterSet->GetFilterSetMode())))) .ForegroundColor(FLinearColor::White) .ContentPadding(2.0f) .HasDownArrow(false) .VAlign(VAlign_Center) .ToolTipText_Lambda([this]() -> FText { return FText::Format(LOCTEXT("FilterSetModeTooltip", "{0} operator is used for this Filter Set."), FilterSetModeEnumPtr->GetDisplayNameTextByValue((int64)WeakFilterSet->GetFilterSetMode())); }) .OnGetMenuContent(FOnGetContent::CreateLambda([this]() { FMenuBuilder MenuBuilder(true, TSharedPtr<FUICommandList>()); const FText LabelTextFormat = LOCTEXT("ChangeFilterSetModeLabel", "{0}"); const FText ToolTipTextFormat = LOCTEXT("ChangeFilterSetModeTooltip", "Set Filtering Mode to {0} operator."); MenuBuilder.BeginSection(NAME_None, LOCTEXT("FilterModeSectionLabel", "Filter Modes")); // Add an entry for each Filter Set Mode, except for the one currently set for this Filter Set for (EFilterSetMode Mode : TEnumRange<EFilterSetMode>()) { if (Mode != WeakFilterSet->GetFilterSetMode()) { const FText ModeText = FilterSetModeEnumPtr->GetDisplayNameTextByValue((int64)Mode); MenuBuilder.AddMenuEntry( FText::Format(LabelTextFormat, ModeText), FText::Format(ToolTipTextFormat, ModeText), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, Mode]() { // Request a change of this Filter Set's mode through the session service SessionFilterService->SetFilterSetMode(AsShared(), Mode); }) ) ); } } MenuBuilder.EndSection(); return MenuBuilder.MakeWidget(); })) .ButtonContent() [ SNew(STextBlock) .TextStyle(FSourceFilterStyle::Get(), "SourceFilter.TextStyle") .Text_Lambda([this]() { return FilterSetModeEnumPtr->GetDisplayNameTextByValue((int64)WeakFilterSet->GetFilterSetMode()); }) ] ] ]
```

<a id="sym-160755"></a>

## FFilterSetObject::AddFilterSetModeWidget::__anonf8390c6d0102

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterSetObject.cpp, строка 77 · function

```
FText FFilterSetObject::AddFilterSetModeWidget::__anonf8390c6d0102()
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — [this]
78 Возвращает FText::Format(LOCTEXT("FilterSetModeTooltip", "{0} operator is used for this Filter Set."), FilterSetModeEnumPtr->GetDisplayNameTextByValue((int64)WeakFilterSet->GetFilterSetMode()))
```

<a id="sym-160756"></a>

## FFilterSetObject::AddFilterSetModeWidget::__anonf8390c6d0202

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterSetObject.cpp, строка 81 · function

```
FFilterSetObject::AddFilterSetModeWidget::__anonf8390c6d0202()
```

Лямбда AST · строки 81–114

```
80 Захват лямбды — [this]
82 Объявляет — FMenuBuilder MenuBuilder(true, TSharedPtr<FUICommandList>());
84 Объявляет — const FText LabelTextFormat = LOCTEXT("ChangeFilterSetModeLabel", "{0}");
85 Объявляет — const FText ToolTipTextFormat = LOCTEXT("ChangeFilterSetModeTooltip", "Set Filtering Mode to {0} operator.");
87 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("FilterModeSectionLabel", "Filter Modes"))
90 Перебор — for (EFilterSetMode Mode : TEnumRange<EFilterSetMode>())
92   Если (Mode != WeakFilterSet->GetFilterSetMode())
94     Объявляет — const FText ModeText = FilterSetModeEnumPtr->GetDisplayNameTextByValue((int64)Mode);
96     Вызывает MenuBuilder.AddMenuEntry( FText::Format(LabelTextFormat, ModeText), FText::Format(ToolTipTextFormat, ModeText), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, Mode]() { // Request a change of this Filter Set's mode through the session service SessionFilterService->SetFilterSetMode(AsShared(), Mode); }) ) )
111 Вызывает MenuBuilder.EndSection()
113 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-160757"></a>

## FFilterSetObject::AddFilterSetModeWidget::__anonf8390c6d0202::__anonf8390c6d0302

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterSetObject.cpp, строка 102 · function

```
FFilterSetObject::AddFilterSetModeWidget::__anonf8390c6d0202::__anonf8390c6d0302()
```

Лямбда AST · строки 102–105

```
101 Захват лямбды — [this, Mode]
104 Вызывает SessionFilterService->SetFilterSetMode(AsShared(), Mode)
```

<a id="sym-160758"></a>

## FFilterSetObject::AddFilterSetModeWidget::__anonf8390c6d0402

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterSetObject.cpp, строка 120 · function

```
FFilterSetObject::AddFilterSetModeWidget::__anonf8390c6d0402()
```

Лямбда AST · строки 120–122

```
119 Захват лямбды — [this]
121 Возвращает FilterSetModeEnumPtr->GetDisplayNameTextByValue((int64)WeakFilterSet->GetFilterSetMode())
```

<a id="sym-160759"></a>

## FFilterSetObject::MakeWidget

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterSetObject.cpp, строка 128 · function

```
TSharedRef<SWidget> FFilterSetObject::MakeWidget(TSharedRef<SWrapBox> ParentWrapBox) const
```

AST · строки 128–177

```
130 Объявляет — auto AddEncapsulatingWidget = [ParentWrapBox](FText InText) { ParentWrapBox->AddSlot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 2, 0) [ SNew(SBorder) .BorderImage(FSourceFilterStyle::GetBrush("SourceFilter.FilterSetBrush")) .ForegroundColor(FLinearColor::White) .Padding(FMargin(4.f)) [ SNew(STextBlock) .TextStyle(FSourceFilterStyle::Get(), "SourceFilter.TextStyle") .Text(InText) ] ] ]; };
152 Вызывает AddEncapsulatingWidget(LOCTEXT("OpenBracket", "("))
155 Объявляет — const bool bIsNOTFilterSet = WeakFilterSet->GetFilterSetMode() == EFilterSetMode::NOT;
156 Если (bIsNOTFilterSet)
158   Вызывает AddFilterSetModeWidget(ParentWrapBox)
161 Перебор — for (const TSharedPtr<IFilterObject>& ChildFilter : ChildFilters)
163   Вызывает ChildFilter->MakeWidget(ParentWrapBox)
166   Объявляет — const bool bIsLastFilter = ChildFilter != ChildFilters.Last();
167   Объявляет — const bool bShouldAddFilterSetWidget = bIsLastFilter || (ChildFilters.Num() == 1 && !bIsNOTFilterSet);
168   Если (bShouldAddFilterSetWidget)
170     Вызывает AddFilterSetModeWidget(ParentWrapBox)
174 Вызывает AddEncapsulatingWidget(LOCTEXT("CloseBracket", ")"))
176 Возвращает ParentWrapBox
```

<a id="sym-160760"></a>

## FFilterSetObject::MakeWidget::__anonf8390c6d0502

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterSetObject.cpp, строка 131 · function

```
FFilterSetObject::MakeWidget::__anonf8390c6d0502(FText InText)
```

Лямбда AST · строки 131–150

```
130 Захват лямбды — [ParentWrapBox]
132 Операция — ParentWrapBox->AddSlot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 2, 0) [ SNew(SBorder) .BorderImage(FSourceFilterStyle::GetBrush("SourceFilter.FilterSetBrush")) .ForegroundColor(FLinearColor::White) .Padding(FMargin(4.f)) [ SNew(STextBlock) .TextStyle(FSourceFilterStyle::Get(), "SourceFilter.TextStyle") .Text(InText) ] ] ]
```

<a id="sym-160761"></a>

## FFilterSetObject::HandleDragEnter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterSetObject.cpp, строка 179 · function

```
FReply FFilterSetObject::HandleDragEnter(const FDragDropEvent & DragDropEvent)
```

AST · строки 179–213

```
181 Объявляет — TSharedPtr<FFilterDragDropOp> FilterDragOp = DragDropEvent.GetOperationAs<FFilterDragDropOp>();
183 Если (FilterDragOp.IsValid())
186   Если (FilterDragOp->FilterObject.Pin()->GetFilter()->Implements<UDataSourceFilterInterface>())
189     Если (FilterDragOp->FilterObject.Pin() != AsShared())
192       Если (!ChildFilters.Contains(FilterDragOp->FilterObject))
194         Вызывает FilterDragOp->SetIconText(FText::FromString(TEXT("\xf0fe")))
195         Вызывает FilterDragOp->SetText(LOCTEXT("AddFilterToSetDragOpLabel", "Add Filter to Filter Set"))
197       Иначе
199         Вызывает FilterDragOp->Reset()
200         Вызывает FilterDragOp->SetText(LOCTEXT("AlreadyChildFilterToSetDragOpLabel", "Filter is already part of Filter Set"))
203     Иначе
205       Вызывает FilterDragOp->Reset()
208     Возвращает FReply::Handled()
212 Возвращает FReply::Unhandled()
```

<a id="sym-160762"></a>

## FFilterSetObject::HandleDragLeave

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterSetObject.cpp, строка 215 · function

```
void FFilterSetObject::HandleDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 215–222

```
217 Объявляет — TSharedPtr<FFilterDragDropOp> FilterDragOp = DragDropEvent.GetOperationAs<FFilterDragDropOp>();
218 Если (FilterDragOp.IsValid())
220   Вызывает FilterDragOp->Reset()
```

<a id="sym-160763"></a>

## FFilterSetObject::HandleDrop

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterSetObject.cpp, строка 224 · function

```
FReply FFilterSetObject::HandleDrop(const FDragDropEvent & DragDropEvent)
```

AST · строки 224–241

```
226 Объявляет — TSharedPtr<FFilterDragDropOp> FilterDragOp = DragDropEvent.GetOperationAs<FFilterDragDropOp>();
228 Если (FilterDragOp.IsValid())
231   Если (FilterDragOp->FilterObject.Pin()->GetFilter()->Implements<UDataSourceFilterInterface>() && FilterDragOp->FilterObject.Pin() != AsShared() && !ChildFilters.Contains(FilterDragOp->FilterObject))
233     Вызывает SessionFilterService->AddFilterToSet(AsShared(), FilterDragOp->FilterObject.Pin()->AsShared())
234     Возвращает FReply::Handled()
237   Возвращает FReply::Handled()
240 Возвращает FReply::Unhandled()
```

<a id="sym-160764"></a>

## FFilterSetObject::FFilterSetObject

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterSetObject.h, строка 15 · prototype

```
FFilterSetObject::FFilterSetObject(IDataSourceFilterSetInterface & InFilterSet,IDataSourceFilterInterface & InFilter,const TArray<TSharedPtr<IFilterObject>> & InChildFilters,TSharedRef<ISessionSourceFilterService> InSessionFilterService)
```

[Разбор связанной реализации](symbols-0161.md#sym-160749)

<a id="sym-160765"></a>

## FFilterSetObject::GetDisplayText

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterSetObject.h, строка 18 · prototype

```
FText FFilterSetObject::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160750)

Комментарий исходника

```
Begin IFilterObject overrides
```

<a id="sym-160766"></a>

## FFilterSetObject::GetToolTipText

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterSetObject.h, строка 19 · prototype

```
FText FFilterSetObject::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160751)

<a id="sym-160767"></a>

## FFilterSetObject::GetFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterSetObject.h, строка 20 · prototype

```
UObject * FFilterSetObject::GetFilter() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160752)

<a id="sym-160768"></a>

## FFilterSetObject::IsFilterEnabled

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterSetObject.h, строка 21 · prototype

```
bool FFilterSetObject::IsFilterEnabled() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160753)

<a id="sym-160769"></a>

## FFilterSetObject::MakeWidget

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterSetObject.h, строка 22 · prototype

```
TSharedRef<SWidget> FFilterSetObject::MakeWidget(TSharedRef<SWrapBox> ParentWrapBox) const
```

[Разбор связанной реализации](symbols-0161.md#sym-160759)

<a id="sym-160770"></a>

## FFilterSetObject::HandleDragEnter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterSetObject.h, строка 23 · prototype

```
FReply FFilterSetObject::HandleDragEnter(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0161.md#sym-160761)

<a id="sym-160771"></a>

## FFilterSetObject::HandleDragLeave

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterSetObject.h, строка 24 · prototype

```
void FFilterSetObject::HandleDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0161.md#sym-160762)

<a id="sym-160772"></a>

## FFilterSetObject::HandleDrop

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterSetObject.h, строка 25 · prototype

```
FReply FFilterSetObject::HandleDrop(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0161.md#sym-160763)

<a id="sym-160773"></a>

## FFilterSetObject::AddFilterSetModeWidget

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/FilterSetObject.h, строка 30 · prototype

```
void FFilterSetObject::AddFilterSetModeWidget(TSharedRef<SWrapBox> ParentWrapBox) const
```

[Разбор связанной реализации](symbols-0161.md#sym-160754)

Комментарий исходника

```
Adds appropriate Filter Set operation widget to the provided SWrapBox
```

<a id="sym-160774"></a>

## IFilterObject::~IFilterObject

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/IFilterObject.h, строка 19 · prototype

```
IFilterObject::~IFilterObject()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-160775"></a>

## IFilterObject::GetDisplayText

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/IFilterObject.h, строка 22 · prototype

```
FText IFilterObject::GetDisplayText() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160776"></a>

## IFilterObject::GetToolTipText

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/IFilterObject.h, строка 25 · prototype

```
FText IFilterObject::GetToolTipText() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160777"></a>

## IFilterObject::GetFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/IFilterObject.h, строка 28 · prototype

```
UObject * IFilterObject::GetFilter() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160778"></a>

## IFilterObject::IsFilterEnabled

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/IFilterObject.h, строка 31 · prototype

```
bool IFilterObject::IsFilterEnabled() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160779"></a>

## IFilterObject::MakeWidget

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/IFilterObject.h, строка 34 · prototype

```
TSharedRef<SWidget> IFilterObject::MakeWidget(TSharedRef<SWrapBox> ParentWrapBox) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160780"></a>

## IFilterObject::HandleDragEnter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/IFilterObject.h, строка 37 · prototype

```
FReply IFilterObject::HandleDragEnter(const FDragDropEvent & DragDropEvent)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160781"></a>

## IFilterObject::HandleDragLeave

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/IFilterObject.h, строка 40 · prototype

```
void IFilterObject::HandleDragLeave(const FDragDropEvent & DragDropEvent)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160782"></a>

## IFilterObject::HandleDrop

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/IFilterObject.h, строка 43 · prototype

```
FReply IFilterObject::HandleDrop(const FDragDropEvent & DragDropEvent)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160783"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ISessionSourceFilterService.h, строка 20 · prototype

```
DECLARE_DELEGATE_OneParam(FOnFilterClassPicked,FString)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFilterClassPicked,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-160784"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ISessionSourceFilterService.h, строка 22 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnSessionStateChanged)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSessionStateChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-160785"></a>

## IWorldTraceFilter::~IWorldTraceFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ISessionSourceFilterService.h, строка 28 · prototype

```
IWorldTraceFilter::~IWorldTraceFilter()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-160786"></a>

## IWorldTraceFilter::GetDisplayText

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ISessionSourceFilterService.h, строка 29 · prototype

```
FText IWorldTraceFilter::GetDisplayText()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160787"></a>

## IWorldTraceFilter::GetToolTipText

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ISessionSourceFilterService.h, строка 30 · prototype

```
FText IWorldTraceFilter::GetToolTipText()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160788"></a>

## IWorldTraceFilter::GenerateWidget

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ISessionSourceFilterService.h, строка 31 · prototype

```
TSharedRef<SWidget> IWorldTraceFilter::GenerateWidget()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160789"></a>

## ISessionSourceFilterService::~ISessionSourceFilterService

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ISessionSourceFilterService.h, строка 38 · prototype

```
ISessionSourceFilterService::~ISessionSourceFilterService()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-160790"></a>

## ISessionSourceFilterService::GetOnSessionStateChanged

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ISessionSourceFilterService.h, строка 41 · prototype

```
FOnSessionStateChanged & ISessionSourceFilterService::GetOnSessionStateChanged()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160791"></a>

## ISessionSourceFilterService::IsActionPending

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ISessionSourceFilterService.h, строка 44 · prototype

```
bool ISessionSourceFilterService::IsActionPending() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160792"></a>

## ISessionSourceFilterService::AddFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ISessionSourceFilterService.h, строка 47 · prototype

```
void ISessionSourceFilterService::AddFilter(const FString & FilterClassName)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160793"></a>

## ISessionSourceFilterService::RemoveFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ISessionSourceFilterService.h, строка 50 · prototype

```
void ISessionSourceFilterService::RemoveFilter(TSharedRef<const IFilterObject> InFilter)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160794"></a>

## ISessionSourceFilterService::AddFilterToSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ISessionSourceFilterService.h, строка 53 · prototype

```
void ISessionSourceFilterService::AddFilterToSet(TSharedRef<const IFilterObject> FilterSet,const FString & FilterClassName)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160795"></a>

## ISessionSourceFilterService::AddFilterToSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ISessionSourceFilterService.h, строка 56 · prototype

```
void ISessionSourceFilterService::AddFilterToSet(TSharedRef<const IFilterObject> FilterSet,TSharedRef<const IFilterObject> ExistingFilter)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160796"></a>

## ISessionSourceFilterService::MakeTopLevelFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ISessionSourceFilterService.h, строка 59 · prototype

```
void ISessionSourceFilterService::MakeTopLevelFilter(TSharedRef<const IFilterObject> Filter)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160797"></a>

## ISessionSourceFilterService::MakeFilterSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ISessionSourceFilterService.h, строка 62 · prototype

```
void ISessionSourceFilterService::MakeFilterSet(TSharedRef<const IFilterObject> ExistingFilter,EFilterSetMode Mode)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160798"></a>

## ISessionSourceFilterService::MakeFilterSet

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ISessionSourceFilterService.h, строка 65 · prototype

```
void ISessionSourceFilterService::MakeFilterSet(TSharedRef<const IFilterObject> ExistingFilter,TSharedRef<const IFilterObject> ExistingFilterOther)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160799"></a>

## ISessionSourceFilterService::SetFilterState

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ISessionSourceFilterService.h, строка 68 · prototype

```
void ISessionSourceFilterService::SetFilterState(TSharedRef<const IFilterObject> InFilter,bool bState)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160800"></a>

## ISessionSourceFilterService::SetFilterSetMode

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ISessionSourceFilterService.h, строка 71 · prototype

```
void ISessionSourceFilterService::SetFilterSetMode(TSharedRef<const IFilterObject> InFilter,EFilterSetMode Mode)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160801"></a>

## ISessionSourceFilterService::ResetFilters

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ISessionSourceFilterService.h, строка 74 · prototype

```
void ISessionSourceFilterService::ResetFilters()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160802"></a>

## ISessionSourceFilterService::UpdateFilterSettings

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ISessionSourceFilterService.h, строка 77 · prototype

```
void ISessionSourceFilterService::UpdateFilterSettings(UTraceSourceFilteringSettings * InSettings)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160803"></a>

## ISessionSourceFilterService::GetFilterSettings

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ISessionSourceFilterService.h, строка 80 · prototype

```
UTraceSourceFilteringSettings * ISessionSourceFilterService::GetFilterSettings()
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160804"></a>

## ISessionSourceFilterService::PopulateTreeView

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ISessionSourceFilterService.h, строка 83 · prototype

```
void ISessionSourceFilterService::PopulateTreeView(FTreeViewDataBuilder & InBuilder)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160805"></a>

## ISessionSourceFilterService::GetFilterPickerWidget

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ISessionSourceFilterService.h, строка 86 · prototype

```
TSharedRef<SWidget> ISessionSourceFilterService::GetFilterPickerWidget(FOnFilterClassPicked InFilterClassPicked)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160806"></a>

## ISessionSourceFilterService::GetClassFilterPickerWidget

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ISessionSourceFilterService.h, строка 89 · prototype

```
TSharedRef<SWidget> ISessionSourceFilterService::GetClassFilterPickerWidget(FOnFilterClassPicked InFilterClassPicked)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160807"></a>

## ISessionSourceFilterService::GetExtender

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ISessionSourceFilterService.h, строка 92 · prototype

```
TSharedPtr<FExtender> ISessionSourceFilterService::GetExtender()
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160808"></a>

## ISessionSourceFilterService::GetWorldObjects

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ISessionSourceFilterService.h, строка 95 · prototype

```
void ISessionSourceFilterService::GetWorldObjects(TArray<TSharedPtr<FWorldObject>> & OutWorldObjects)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160809"></a>

## ISessionSourceFilterService::SetWorldTraceability

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ISessionSourceFilterService.h, строка 97 · prototype

```
void ISessionSourceFilterService::SetWorldTraceability(TSharedRef<FWorldObject> InWorldObject,bool bState)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160810"></a>

## ISessionSourceFilterService::GetWorldFilters

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ISessionSourceFilterService.h, строка 100 · prototype

```
const TArray<TSharedPtr<IWorldTraceFilter>> & ISessionSourceFilterService::GetWorldFilters()
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160811"></a>

## ISessionSourceFilterService::AddClassFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ISessionSourceFilterService.h, строка 103 · prototype

```
void ISessionSourceFilterService::AddClassFilter(const FString & ActorClassName)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160812"></a>

## ISessionSourceFilterService::RemoveClassFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ISessionSourceFilterService.h, строка 106 · prototype

```
void ISessionSourceFilterService::RemoveClassFilter(TSharedRef<FClassFilterObject> ClassFilterObject)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160813"></a>

## ISessionSourceFilterService::GetClassFilters

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ISessionSourceFilterService.h, строка 109 · prototype

```
void ISessionSourceFilterService::GetClassFilters(TArray<TSharedPtr<FClassFilterObject>> & OutClasses) const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160814"></a>

## ISessionSourceFilterService::SetIncludeDerivedClasses

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/ISessionSourceFilterService.h, строка 112 · prototype

```
void ISessionSourceFilterService::SetIncludeDerivedClasses(TSharedRef<FClassFilterObject> ClassFilterObject,bool bIncluded)
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-160815"></a>

## SClassTraceFilteringWidget::Construct

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SClassTraceFilteringWidget.cpp, строка 17 · function

```
void SClassTraceFilteringWidget::Construct(const FArguments & InArgs)
```

AST · строки 17–52

```
19 Вызывает ConstructClassFilterPickerButton()
21 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(10.0f, 0.f, 2.f, 0.f) [ SAssignNew(ClassFiltersWrapBox, SWrapBox) .UseAllottedSize(true) ] + SVerticalBox::Slot() .AutoHeight() .Padding(10.0f, 0.f, 2.f, 0.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 4.f, 0.f, 0.f) [ AddClassFilterButton->AsShared() ] ] ]
46 Объявляет — TAttribute<bool> EnabledAttribute = TAttribute<bool>::Create([this]() -> bool { return SessionFilterService.IsValid() && !SessionFilterService->IsActionPending(); });
51 Вызывает ClassFiltersWrapBox->SetEnabled(EnabledAttribute)
```

<a id="sym-160816"></a>

## SClassTraceFilteringWidget::Construct::__anon0db2d2040102

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SClassTraceFilteringWidget.cpp, строка 47 · function

```
bool SClassTraceFilteringWidget::Construct::__anon0db2d2040102()
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — [this]
48 Возвращает SessionFilterService.IsValid() && !SessionFilterService->IsActionPending()
```

<a id="sym-160817"></a>

## SClassTraceFilteringWidget::SetSessionFilterService

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SClassTraceFilteringWidget.cpp, строка 54 · function

```
void SClassTraceFilteringWidget::SetSessionFilterService(TSharedPtr<ISessionSourceFilterService> InSessionFilterService)
```

AST · строки 54–64

```
56 Если (SessionFilterService.IsValid())
58   Вызывает SessionFilterService->GetOnSessionStateChanged().RemoveAll(this)
60 Записывает в SessionFilterService значение InSessionFilterService
61 Вызывает SessionFilterService->GetOnSessionStateChanged().AddSP(this, &SClassTraceFilteringWidget::RefreshClassFilterData)
63 Вызывает RefreshClassFilterData()
```

<a id="sym-160818"></a>

## SClassTraceFilteringWidget::ConstructClassFilterPickerButton

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SClassTraceFilteringWidget.cpp, строка 66 · function

```
void SClassTraceFilteringWidget::ConstructClassFilterPickerButton()
```

AST · строки 66–119

```
69 Объявляет — auto OnClassFilterPicked = [this](FString PickedClassName) { if (SessionFilterService.Get()) { SessionFilterService->AddClassFilter(PickedClassName); AddClassFilterButton->SetIsOpen(false); } };
79 Операция — SAssignNew(AddClassFilterButton, SComboButton) .Visibility(EVisibility::Visible) .ComboButtonStyle(FSourceFilterStyle::Get(), "SourceFilter.ComboButton") .ForegroundColor(FLinearColor::White) .ContentPadding(FMargin(2.f, 2.0f)) .HasDownArrow(false) .OnGetMenuContent(FOnGetContent::CreateLambda([OnClassFilterPicked, this]() { FMenuBuilder MenuBuilder(true, TSharedPtr<FUICommandList>(), SessionFilterService->GetExtender()); MenuBuilder.BeginSection(FName("ClassFilterPicker")); { MenuBuilder.AddWidget(SessionFilterService->GetClassFilterPickerWidget(FOnFilterClassPicked::CreateLambda(OnClassFilterPicked)), FText::GetEmpty(), true, false); } MenuBuilder.EndSection(); return MenuBuilder.MakeWidget(); })) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FSourceFilterStyle::Get(), "SourceFilter.TextStyle") .Font(FSourceFilterStyle::Get().GetFontStyle("FontAwesome.12")) .Text(FText::FromString(FString(TEXT("\xf0fe"))) /*fa-filter*/) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 0, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FSourceFilterStyle::Get(), "SourceFilter.TextStyle") .Text(LOCTEXT("FilterMenuLabel", "Add Filter")) ] ]
```

<a id="sym-160819"></a>

## SClassTraceFilteringWidget::ConstructClassFilterPickerButton::__anon0db2d2040202

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SClassTraceFilteringWidget.cpp, строка 70 · function

```
SClassTraceFilteringWidget::ConstructClassFilterPickerButton::__anon0db2d2040202(FString PickedClassName)
```

Лямбда AST · строки 70–76

```
69 Захват лямбды — [this]
71 Если (SessionFilterService.Get())
73   Вызывает SessionFilterService->AddClassFilter(PickedClassName)
74   Вызывает AddClassFilterButton->SetIsOpen(false)
```

<a id="sym-160820"></a>

## SClassTraceFilteringWidget::ConstructClassFilterPickerButton::__anon0db2d2040302

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SClassTraceFilteringWidget.cpp, строка 86 · function

```
SClassTraceFilteringWidget::ConstructClassFilterPickerButton::__anon0db2d2040302()
```

Лямбда AST · строки 86–96

```
85 Захват лямбды — [OnClassFilterPicked, this]
87 Объявляет — FMenuBuilder MenuBuilder(true, TSharedPtr<FUICommandList>(), SessionFilterService->GetExtender());
89 Вызывает MenuBuilder.BeginSection(FName("ClassFilterPicker"))
91 Вызывает MenuBuilder.AddWidget(SessionFilterService->GetClassFilterPickerWidget(FOnFilterClassPicked::CreateLambda(OnClassFilterPicked)), FText::GetEmpty(), true, false)
93 Вызывает MenuBuilder.EndSection()
95 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-160821"></a>

## SClassTraceFilteringWidget::RefreshClassFilterData

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SClassTraceFilteringWidget.cpp, строка 121 · function

```
void SClassTraceFilteringWidget::RefreshClassFilterData()
```

AST · строки 121–226

```
123 Вызывает ClassFiltersWrapBox->ClearChildren()
124 Вызывает ClassFilterObjects.Reset()
125 Вызывает SessionFilterService->GetClassFilters(ClassFilterObjects)
127 Перебор — for (TSharedPtr<FClassFilterObject> Class : ClassFilterObjects)
129   Операция — ClassFiltersWrapBox->AddSlot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.f, 2.f, 2.f, 2.f)) .VAlign(VAlign_Center) [ SNew(SComboButton) .ComboButtonStyle(FSourceFilterStyle::Get(), "SourceFilter.ComboButton") .ButtonStyle(FSourceFilterStyle::Get(), FName(TEXT("SourceFilter.Filter"))) .ForegroundColor(FLinearColor::White) .ContentPadding(2.0f) .HasDownArrow(false) .VAlign(VAlign_Center) .ToolTipText_Lambda([Class]() -> FText { return Class->GetDisplayText(); }) .OnGetMenuContent(FOnGetContent::CreateLambda([this, Class]() { FMenuBuilder MenuBuilder(true, TSharedPtr<FUICommandList>()); MenuBuilder.AddMenuEntry( LOCTEXT("IncludeDerivedClassFilterLabel", "Include derived classes"), LOCTEXT("IncludeDerivedClassFilterTooltip", "Whether or not derived classes should also be accounted for when filtering."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, Class]() { SessionFilterService->SetIncludeDerivedClasses(Class.ToSharedRef(), !Class->IncludesDerivedClasses()); }), FCanExecuteAction::CreateLambda([this]() { return SessionFilterService.IsValid(); }), FGetActionCheckState::CreateLambda([Class]() { return Class->IncludesDerivedClasses() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::Check ); MenuBuilder.AddMenuEntry( LOCTEXT("RemoveClassFilterLabel", "Remove Filter"), LOCTEXT("RemoveClassFilterTooltip", "Removes the Class Filter from the Filtering State."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, Class]() { SessionFilterService->RemoveClassFilter(Class.ToSharedRef()); }), FCanExecuteAction::CreateLambda([this]() { return SessionFilterService.IsValid(); }) ), NAME_None ); return MenuBuilder.MakeWidget(); })) .ButtonContent() [ SNew(STextBlock) .TextStyle(FSourceFilterStyle::Get(), "SourceFilter.TextStyle") .Text(Class->GetDisplayText()) ] ] ]
202   Если (Class != ClassFilterObjects.Last())
204     Операция — ClassFiltersWrapBox->AddSlot() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.f, 2.f, 2.f, 2.f)) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage(FSourceFilterStyle::GetBrush("SourceFilter.FilterBrush")) .BorderBackgroundColor(FLinearColor(0.25f, 0.25f, 0.85f, 0.9f)) .ForegroundColor(FLinearColor::White) .Padding(FMargin(4.f)) [ SNew(STextBlock) .TextStyle(FSourceFilterStyle::Get(), "SourceFilter.TextStyle") .Text(FText::FromString(TEXT("OR"))) ] ] ]
```

<a id="sym-160822"></a>

## SClassTraceFilteringWidget::RefreshClassFilterData::__anon0db2d2040402

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SClassTraceFilteringWidget.cpp, строка 145 · function

```
FText SClassTraceFilteringWidget::RefreshClassFilterData::__anon0db2d2040402()
```

Лямбда AST · строки 145–147

```
144 Захват лямбды — [Class]
146 Возвращает Class->GetDisplayText()
```

<a id="sym-160823"></a>

## SClassTraceFilteringWidget::RefreshClassFilterData::__anon0db2d2040502

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SClassTraceFilteringWidget.cpp, строка 149 · function

```
SClassTraceFilteringWidget::RefreshClassFilterData::__anon0db2d2040502()
```

Лямбда AST · строки 149–192

```
148 Захват лямбды — [this, Class]
150 Объявляет — FMenuBuilder MenuBuilder(true, TSharedPtr<FUICommandList>());
152 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("IncludeDerivedClassFilterLabel", "Include derived classes"), LOCTEXT("IncludeDerivedClassFilterTooltip", "Whether or not derived classes should also be accounted for when filtering."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, Class]() { SessionFilterService->SetIncludeDerivedClasses(Class.ToSharedRef(), !Class->IncludesDerivedClasses()); }), FCanExecuteAction::CreateLambda([this]() { return SessionFilterService.IsValid(); }), FGetActionCheckState::CreateLambda([Class]() { return Class->IncludesDerivedClasses() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::Check )
174 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RemoveClassFilterLabel", "Remove Filter"), LOCTEXT("RemoveClassFilterTooltip", "Removes the Class Filter from the Filtering State."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, Class]() { SessionFilterService->RemoveClassFilter(Class.ToSharedRef()); }), FCanExecuteAction::CreateLambda([this]() { return SessionFilterService.IsValid(); }) ), NAME_None )
191 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-160824"></a>

## SClassTraceFilteringWidget::RefreshClassFilterData::__anon0db2d2040502::__anon0db2d2040602

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SClassTraceFilteringWidget.cpp, строка 158 · function

```
SClassTraceFilteringWidget::RefreshClassFilterData::__anon0db2d2040502::__anon0db2d2040602()
```

Лямбда AST · строки 158–160

```
157 Захват лямбды — [this, Class]
159 Вызывает SessionFilterService->SetIncludeDerivedClasses(Class.ToSharedRef(), !Class->IncludesDerivedClasses())
```

<a id="sym-160825"></a>

## SClassTraceFilteringWidget::RefreshClassFilterData::__anon0db2d2040502::__anon0db2d2040702

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SClassTraceFilteringWidget.cpp, строка 162 · function

```
SClassTraceFilteringWidget::RefreshClassFilterData::__anon0db2d2040502::__anon0db2d2040702()
```

Лямбда AST · строки 162–164

```
161 Захват лямбды — [this]
163 Возвращает SessionFilterService.IsValid()
```

<a id="sym-160826"></a>

## SClassTraceFilteringWidget::RefreshClassFilterData::__anon0db2d2040502::__anon0db2d2040802

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SClassTraceFilteringWidget.cpp, строка 166 · function

```
SClassTraceFilteringWidget::RefreshClassFilterData::__anon0db2d2040502::__anon0db2d2040802()
```

Лямбда AST · строки 166–168

```
165 Захват лямбды — [Class]
167 Возвращает Class->IncludesDerivedClasses() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-160827"></a>

## SClassTraceFilteringWidget::RefreshClassFilterData::__anon0db2d2040502::__anon0db2d2040902

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SClassTraceFilteringWidget.cpp, строка 180 · function

```
SClassTraceFilteringWidget::RefreshClassFilterData::__anon0db2d2040502::__anon0db2d2040902()
```

Лямбда AST · строки 180–182

```
179 Захват лямбды — [this, Class]
181 Вызывает SessionFilterService->RemoveClassFilter(Class.ToSharedRef())
```

<a id="sym-160828"></a>

## SClassTraceFilteringWidget::RefreshClassFilterData::__anon0db2d2040502::__anon0db2d2040a02

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SClassTraceFilteringWidget.cpp, строка 184 · function

```
SClassTraceFilteringWidget::RefreshClassFilterData::__anon0db2d2040502::__anon0db2d2040a02()
```

Лямбда AST · строки 184–186

```
183 Захват лямбды — [this]
185 Возвращает SessionFilterService.IsValid()
```

<a id="sym-160829"></a>

## SClassTraceFilteringWidget::SClassTraceFilteringWidget

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SClassTraceFilteringWidget.h, строка 16 · function

```
SClassTraceFilteringWidget::SClassTraceFilteringWidget()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-160830"></a>

## SClassTraceFilteringWidget::~SClassTraceFilteringWidget

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SClassTraceFilteringWidget.h, строка 17 · prototype

```
SClassTraceFilteringWidget::~SClassTraceFilteringWidget()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-160831"></a>

## SClassTraceFilteringWidget::SLATE_BEGIN_ARGS

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SClassTraceFilteringWidget.h, строка 19 · function

```
SClassTraceFilteringWidget::SLATE_BEGIN_ARGS(SClassTraceFilteringWidget)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-160832"></a>

## SClassTraceFilteringWidget::SLATE_END_ARGS

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SClassTraceFilteringWidget.h, строка 20 · prototype

```
SClassTraceFilteringWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-160833"></a>

## SClassTraceFilteringWidget::SetSessionFilterService

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SClassTraceFilteringWidget.h, строка 23 · prototype

```
void SClassTraceFilteringWidget::SetSessionFilterService(TSharedPtr<ISessionSourceFilterService> InSessionFilterService)
```

[Разбор связанной реализации](symbols-0161.md#sym-160817)

<a id="sym-160834"></a>

## SClassTraceFilteringWidget::ConstructClassFilterPickerButton

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SClassTraceFilteringWidget.h, строка 25 · prototype

```
void SClassTraceFilteringWidget::ConstructClassFilterPickerButton()
```

[Разбор связанной реализации](symbols-0161.md#sym-160818)

<a id="sym-160835"></a>

## SClassTraceFilteringWidget::RefreshClassFilterData

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SClassTraceFilteringWidget.h, строка 26 · prototype

```
void SClassTraceFilteringWidget::RefreshClassFilterData()
```

[Разбор связанной реализации](symbols-0161.md#sym-160821)

<a id="sym-160836"></a>

## SFilterObjectRowWidget::Construct

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SFilterObjectWidget.cpp, строка 8 · function

```
void SFilterObjectRowWidget::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,TSharedPtr<IFilterObject> InObject)
```

AST · строки 8–30

```
10 Записывает в Object значение InObject
12 Объявляет — TSharedRef<SWrapBox> WrapBox = SNew(SWrapBox) .UseAllottedSize(true);
15 Объявляет — TAttribute<bool> FilterEnabled = TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(Object.Get(), &IFilterObject::IsFilterEnabled));
16 Вызывает WrapBox->SetEnabled(FilterEnabled)
18 Вызывает Object->MakeWidget(WrapBox)
20 Вызывает STableRow<TSharedPtr<IFilterObject>>::Construct( STableRow<TSharedPtr<IFilterObject>>::FArguments() .Padding(FMargin(0.f, 2.f, 0.f, 2.f)) .Content() [ WrapBox ], InOwnerTableView)
28 Объявляет — TAttribute<FText> ToolTipText = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(Object.Get(), &IFilterObject::GetToolTipText));
29 Вызывает SetToolTipText(ToolTipText)
```

<a id="sym-160837"></a>

## SFilterObjectRowWidget::OnDragDetected

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SFilterObjectWidget.cpp, строка 32 · function

```
FReply SFilterObjectRowWidget::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 32–40

```
34 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
36   Возвращает FReply::Handled().BeginDragDrop(FFilterDragDropOp::New(Object->AsShared()))
39 Возвращает FReply::Unhandled()
```

<a id="sym-160838"></a>

## SFilterObjectRowWidget::OnDragEnter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SFilterObjectWidget.cpp, строка 42 · function

```
void SFilterObjectRowWidget::OnDragEnter(FGeometry const & MyGeometry,FDragDropEvent const & DragDropEvent)
```

Передаёт управление Object->HandleDragEnter с аргументами DragDropEvent. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает Object->HandleDragEnter(DragDropEvent)
```

<a id="sym-160839"></a>

## SFilterObjectRowWidget::OnDragLeave

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SFilterObjectWidget.cpp, строка 47 · function

```
void SFilterObjectRowWidget::OnDragLeave(FDragDropEvent const & DragDropEvent)
```

Передаёт управление Object->HandleDragLeave с аргументами DragDropEvent. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает Object->HandleDragLeave(DragDropEvent)
```

<a id="sym-160840"></a>

## SFilterObjectRowWidget::OnDrop

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SFilterObjectWidget.cpp, строка 52 · function

```
FReply SFilterObjectRowWidget::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Возвращает результат Object->HandleDrop с аргументами DragDropEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает Object->HandleDrop(DragDropEvent)
```

<a id="sym-160841"></a>

## SFilterObjectRowWidget::OnDragOver

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SFilterObjectWidget.cpp, строка 57 · function

```
FReply SFilterObjectRowWidget::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Возвращает результат Object->HandleDragEnter с аргументами DragDropEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает Object->HandleDragEnter(DragDropEvent)
```

<a id="sym-160842"></a>

## SFilterObjectRowWidget::SLATE_BEGIN_ARGS

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SFilterObjectWidget.h, строка 12 · function

```
SFilterObjectRowWidget::SLATE_BEGIN_ARGS(SFilterObjectRowWidget)
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-160843"></a>

## SFilterObjectRowWidget::SLATE_END_ARGS

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SFilterObjectWidget.h, строка 13 · prototype

```
SFilterObjectRowWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-160844"></a>

## SFilterObjectRowWidget::~SFilterObjectRowWidget

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SFilterObjectWidget.h, строка 16 · prototype

```
SFilterObjectRowWidget::~SFilterObjectRowWidget()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-160845"></a>

## SFilterObjectRowWidget::OnDragDetected

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SFilterObjectWidget.h, строка 19 · prototype

```
FReply SFilterObjectRowWidget::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0161.md#sym-160837)

Комментарий исходника

```
Begin STableRow<TSharedPtr<IFilterObject>> overrides
```

<a id="sym-160846"></a>

## SFilterObjectRowWidget::OnDragEnter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SFilterObjectWidget.h, строка 20 · prototype

```
void SFilterObjectRowWidget::OnDragEnter(FGeometry const & MyGeometry,FDragDropEvent const & DragDropEvent)
```

[Разбор связанной реализации](symbols-0161.md#sym-160838)

<a id="sym-160847"></a>

## SFilterObjectRowWidget::OnDragLeave

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SFilterObjectWidget.h, строка 21 · prototype

```
void SFilterObjectRowWidget::OnDragLeave(FDragDropEvent const & DragDropEvent)
```

[Разбор связанной реализации](symbols-0161.md#sym-160839)

<a id="sym-160848"></a>

## SFilterObjectRowWidget::OnDrop

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SFilterObjectWidget.h, строка 22 · prototype

```
FReply SFilterObjectRowWidget::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0161.md#sym-160840)

<a id="sym-160849"></a>

## SFilterObjectRowWidget::OnDragOver

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SFilterObjectWidget.h, строка 23 · prototype

```
FReply SFilterObjectRowWidget::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0161.md#sym-160841)

<a id="sym-160850"></a>

## SSourceFilteringTreeView::Construct

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SSourceFilteringTreeview.cpp, строка 13 · function

```
void SSourceFilteringTreeView::Construct(const FArguments & InArgs,TSharedRef<SUserTraceFilteringWidget> InOwner)
```

AST · строки 13–17

```
15 Записывает в Owner значение InOwner
16 Вызывает STreeView::Construct(InArgs)
```

<a id="sym-160851"></a>

## SSourceFilteringTreeView::GetNumItemsBeingObserved

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SSourceFilteringTreeview.cpp, строка 19 · function

```
int32 SSourceFilteringTreeView::GetNumItemsBeingObserved() const
```

AST · строки 19–22

```
21 Возвращает STreeView::GetNumItemsBeingObserved() + 1
```

<a id="sym-160852"></a>

## SSourceFilteringTreeView::OnDragOver

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SSourceFilteringTreeview.cpp, строка 24 · function

```
FReply SSourceFilteringTreeView::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 24–38

```
26 Объявляет — TSharedPtr<FFilterDragDropOp> FilterDragOp = DragDropEvent.GetOperationAs<FFilterDragDropOp>();
28 Если (FilterDragOp.IsValid())
30   Если (FilterDragOp->FilterObject.IsValid() && !Owner.Pin()->FilterObjects.Contains(FilterDragOp->FilterObject))
32     Вызывает FilterDragOp->SetIconText(FText::FromString(TEXT("\xf146")))
33     Вызывает FilterDragOp->SetText(LOCTEXT("RemoveFilterFromSetDragOpLabel", "Remove Filter from Filter Set"))
37 Возвращает FReply::Unhandled()
```

<a id="sym-160853"></a>

## SSourceFilteringTreeView::OnDragEnter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SSourceFilteringTreeview.cpp, строка 40 · function

```
void SSourceFilteringTreeView::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 40–52

```
42 Объявляет — TSharedPtr<FFilterDragDropOp> FilterDragOp = DragDropEvent.GetOperationAs<FFilterDragDropOp>();
44 Если (FilterDragOp.IsValid())
46   Если (FilterDragOp->FilterObject.IsValid() && !Owner.Pin()->FilterObjects.Contains(FilterDragOp->FilterObject))
48     Вызывает FilterDragOp->SetIconText(FText::FromString(TEXT("\xf146")))
49     Вызывает FilterDragOp->SetText(LOCTEXT("RemoveFilterFromSetDragOpLabel", "Remove Filter from Filter Set"))
```

<a id="sym-160854"></a>

## SSourceFilteringTreeView::OnDragLeave

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SSourceFilteringTreeview.cpp, строка 54 · function

```
void SSourceFilteringTreeView::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 54–61

```
56 Объявляет — TSharedPtr<FFilterDragDropOp> FilterDragOp = DragDropEvent.GetOperationAs<FFilterDragDropOp>();
57 Если (FilterDragOp.IsValid())
59   Вызывает FilterDragOp->Reset()
```

<a id="sym-160855"></a>

## SSourceFilteringTreeView::OnDrop

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SSourceFilteringTreeview.cpp, строка 63 · function

```
FReply SSourceFilteringTreeView::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 63–77

```
65 Объявляет — TSharedPtr<FFilterDragDropOp> FilterDragOp = DragDropEvent.GetOperationAs<FFilterDragDropOp>();
67 Если (FilterDragOp.IsValid())
69   Если (FilterDragOp->FilterObject.IsValid() && !Owner.Pin()->FilterObjects.Contains(FilterDragOp->FilterObject))
71     Вызывает Owner.Pin()->SessionFilterService->MakeTopLevelFilter(FilterDragOp->FilterObject.Pin()->AsShared())
72     Возвращает FReply::Handled()
76 Возвращает FReply::Unhandled()
```

<a id="sym-160856"></a>

## SSourceFilteringTreeView::Construct

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SSourceFilteringTreeview.h, строка 14 · prototype

```
void SSourceFilteringTreeView::Construct(const FArguments & InArgs,TSharedRef<SUserTraceFilteringWidget> InOwner)
```

[Разбор связанной реализации](symbols-0161.md#sym-160850)

<a id="sym-160857"></a>

## SSourceFilteringTreeView::OnDragOver

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SSourceFilteringTreeview.h, строка 18 · prototype

```
FReply SSourceFilteringTreeView::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0161.md#sym-160852)

Комментарий исходника

```
Begin STreeView<TSharedPtr<IFilterObject>> overrides
```

<a id="sym-160858"></a>

## SSourceFilteringTreeView::OnDragEnter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SSourceFilteringTreeview.h, строка 19 · prototype

```
void SSourceFilteringTreeView::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0161.md#sym-160853)

<a id="sym-160859"></a>

## SSourceFilteringTreeView::OnDragLeave

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SSourceFilteringTreeview.h, строка 20 · prototype

```
void SSourceFilteringTreeView::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0161.md#sym-160854)

<a id="sym-160860"></a>

## SSourceFilteringTreeView::OnDrop

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SSourceFilteringTreeview.h, строка 21 · prototype

```
FReply SSourceFilteringTreeView::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0161.md#sym-160855)

<a id="sym-160861"></a>

## SSourceFilteringTreeView::GetNumItemsBeingObserved

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SSourceFilteringTreeview.h, строка 22 · prototype

```
int32 SSourceFilteringTreeView::GetNumItemsBeingObserved() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160851)

<a id="sym-160862"></a>

## STraceSourceFilteringWidget::~STraceSourceFilteringWidget

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.cpp, строка 30 · function

```
STraceSourceFilteringWidget::~STraceSourceFilteringWidget()
```

Передаёт управление SaveFilteringSettings без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает SaveFilteringSettings()
```

<a id="sym-160863"></a>

## STraceSourceFilteringWidget::Construct

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.cpp, строка 35 · function

```
void STraceSourceFilteringWidget::Construct(const FArguments & InArgs)
```

AST · строки 35–84

```
37 Объявляет — ITraceServicesModule& TraceServicesModule = FModuleManager::LoadModuleChecked<ITraceServicesModule>("TraceServices");
39 Вызывает ConstructMenuBox()
41 Операция — ChildSlot [ SNew(SBorder) .Padding(4.0f) .BorderImage(FSourceFilterStyle::GetBrush("SourceFilter.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 0.0f, 0.0f, 2.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ MenuBox->AsShared() ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SThrobber) .Visibility(this, &STraceSourceFilteringWidget::GetThrobberVisibility) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SScrollBox) + SScrollBox::Slot() [ SAssignNew(ContentBox, SVerticalBox) ] ] ] ]
77 Вызывает AddExpandableArea(LOCTEXT("UserFilterHeaderText", "User Filters"), SAssignNew(UserFilterWidget, SUserTraceFilteringWidget))
78 Вызывает AddExpandableArea(LOCTEXT("ClassFilterHeaderText", "Class Filters"), SAssignNew(ClassFilterWidget, SClassTraceFilteringWidget))
79 Вызывает AddExpandableArea(LOCTEXT("WorldFilterHeaderText", "World Filters"), SAssignNew(WorldFilterWidget, SWorldTraceFilteringWidget))
81 Объявляет — TAttribute<bool> EnabledAttribute = TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &STraceSourceFilteringWidget::ShouldWidgetsBeEnabled));
82 Вызывает MenuBox->SetEnabled(EnabledAttribute)
83 Вызывает ContentBox->SetEnabled(EnabledAttribute)
```

<a id="sym-160864"></a>

## STraceSourceFilteringWidget::ConstructMenuBox

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.cpp, строка 86 · function

```
void STraceSourceFilteringWidget::ConstructMenuBox()
```

AST · строки 86–123

```
88 Операция — SAssignNew(MenuBox, SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f, 0.0f, 0.0f) [ SNew(SComboButton) .Visibility(EVisibility::Visible) .ComboButtonStyle(FSourceFilterStyle::Get(), "SourceFilter.ComboButton") .ForegroundColor(FLinearColor::White) .ContentPadding(0.0f) .OnGetMenuContent(this, &STraceSourceFilteringWidget::OnGetOptionsMenu) .ButtonContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FSourceFilterStyle::Get(), "SourceFilter.TextStyle") .Font(FSourceFilterStyle::Get().GetFontStyle("FontAwesome.9")) .Text(FText::FromString(FString(TEXT("\xf0b0"))) /*fa-filter*/) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 0, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FSourceFilterStyle::Get(), "SourceFilter.TextStyle") .Text(LOCTEXT("OptionMenuLabel", "Options")) ] ] ]
```

<a id="sym-160865"></a>

## STraceSourceFilteringWidget::SetCurrentAnalysisSession

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.cpp, строка 125 · function

```
void STraceSourceFilteringWidget::SetCurrentAnalysisSession(uint32 SessionHandle,TSharedRef<const TraceServices::IAnalysisSession> AnalysisSession)
```

AST · строки 125–141

```
127 Если (SessionFilterService.IsValid())
129   Вызывает SessionFilterService->GetOnSessionStateChanged().RemoveAll(this)
132 Записывает в SessionFilterService значение FSourceFilterService::GetFilterServiceForSession(SessionHandle, AnalysisSession)
134 Вызывает SessionFilterService->GetOnSessionStateChanged().AddSP(this, &STraceSourceFilteringWidget::RefreshFilteringData)
136 Вызывает WorldFilterWidget->SetSessionFilterService(SessionFilterService)
137 Вызывает ClassFilterWidget->SetSessionFilterService(SessionFilterService)
138 Вызывает UserFilterWidget->SetSessionFilterService(SessionFilterService)
140 Вызывает RefreshFilteringData()
```

<a id="sym-160866"></a>

## STraceSourceFilteringWidget::HasValidFilterSession

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.cpp, строка 143 · function

```
bool STraceSourceFilteringWidget::HasValidFilterSession() const
```

Возвращает результат SessionFilterService.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает SessionFilterService.IsValid()
```

<a id="sym-160867"></a>

## STraceSourceFilteringWidget::GetThrobberVisibility

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.cpp, строка 148 · function

```
EVisibility STraceSourceFilteringWidget::GetThrobberVisibility() const
```

AST · строки 148–156

```
150 Если (HasValidFilterSession())
152   Возвращает SessionFilterService->IsActionPending() ? EVisibility::Visible : EVisibility::Hidden
155 Возвращает EVisibility::Hidden
```

<a id="sym-160868"></a>

## STraceSourceFilteringWidget::ShouldWidgetsBeEnabled

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.cpp, строка 158 · function

```
bool STraceSourceFilteringWidget::ShouldWidgetsBeEnabled() const
```

AST · строки 158–166

```
160 Если (HasValidFilterSession())
162   Возвращает !SessionFilterService->IsActionPending()
165 Возвращает false
```

<a id="sym-160869"></a>

## STraceSourceFilteringWidget::RefreshFilteringData

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.cpp, строка 168 · function

```
void STraceSourceFilteringWidget::RefreshFilteringData()
```

AST · строки 168–171

```
170 Записывает в FilteringSettings значение SessionFilterService->GetFilterSettings()
```

<a id="sym-160870"></a>

## STraceSourceFilteringWidget::Tick

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.cpp, строка 173 · function

```
void STraceSourceFilteringWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 173–193

```
175 Если (!SessionFilterService.IsValid() )
177   Объявляет — IUnrealInsightsModule& InsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
178   Объявляет — TSharedPtr<const TraceServices::IAnalysisSession> AnalysisSession = InsightsModule.GetAnalysisSession();
179   Если (AnalysisSession.IsValid())
181     Объявляет — UE::Trace::FStoreClient* StoreClient = InsightsModule.GetStoreClient();
183     Если (StoreClient)
185       Объявляет — const UE::Trace::FStoreClient::FSessionInfo* SessionInfo = StoreClient->GetSessionInfoByTraceId(AnalysisSession->GetTraceId());
186       Если (SessionInfo && !AnalysisSession->IsAnalysisComplete())
188         Вызывает SetCurrentAnalysisSession(SessionInfo->GetTraceId(), AnalysisSession.ToSharedRef())
```

<a id="sym-160871"></a>

## STraceSourceFilteringWidget::OnGetOptionsMenu

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.cpp, строка 195 · function

```
TSharedRef<SWidget> STraceSourceFilteringWidget::OnGetOptionsMenu()
```

AST · строки 195–331

```
197 Объявляет — FMenuBuilder Builder(true, TSharedPtr<FUICommandList>(), SessionFilterService->GetExtender());
199 Если (FilteringSettings)
201   Вызывает Builder.BeginSection(NAME_None, LOCTEXT("VisualizationSectionLabel", "Visualization"))
203   Вызывает Builder.AddSubMenu(LOCTEXT("VisualizeLabel", "Visualize"), LOCTEXT("DebugDrawingTooltip", "Sub menu related to Debug Drawing"), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& InMenuBuilder) { InMenuBuilder.AddMenuEntry( LOCTEXT("DrawFilterStateLabel","Actor Filtering"), LOCTEXT("DrawFilteringStateTooltip", "Draws the bounding box for each filter processed Actor in the world."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() -> void { FilteringSettings->bDrawFilteringStates = !FilteringSettings->bDrawFilteringStates; SessionFilterService->UpdateFilterSettings(FilteringSettings); }), FCanExecuteAction::CreateLambda([this]() -> bool { return FilteringSettings != nullptr; }), FGetActionCheckState::CreateLambda([this]() -> ECheckBoxState { return FilteringSettings->bDrawFilteringStates ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::ToggleButton ); InMenuBuilder.AddMenuEntry( LOCTEXT("DrawFilterPassingOnlyLabel","Only Actor(s) Passing Filtering"), LOCTEXT("DrawFilterPassingOnlyTooltip", "Only draws the filtering state for Actors that passsed the filtering state."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { FilteringSettings->bDrawOnlyPassingActors = !FilteringSettings->bDrawOnlyPassingActors; SessionFilterService->UpdateFilterSettings(FilteringSettings); }), FCanExecuteAction::CreateLambda([this]() { return FilteringSettings && FilteringSettings->bDrawFilteringStates; }), FGetActionCheckState::CreateLambda([this]() { return FilteringSettings->bDrawOnlyPassingActors ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::ToggleButton ); InMenuBuilder.AddMenuEntry( LOCTEXT("DrawNonPassingFiltersLabel","Draw Non Passing Filters"), LOCTEXT("DrawNonPassingFiltersTooltip", "Draws the Filters that caused an Actor to be filtered out."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { FilteringSettings->bDrawFilterDescriptionForRejectedActors = !FilteringSettings->bDrawFilterDescriptionForRejectedActors; SessionFilterService->UpdateFilterSettings(FilteringSettings); }), FCanExecuteAction::CreateLambda([this]() { return FilteringSettings && FilteringSettings->bDrawFilteringStates; }), FGetActionCheckState::CreateLambda([this]() { return FilteringSettings->bDrawFilterDescriptionForRejectedActors ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::ToggleButton ); InMenuBuilder.AddMenuEntry( LOCTEXT("OutputFilteringStateLabel","Output (optimized) Filtering State"), LOCTEXT("OutputFilteringStateTooltip", "Whether or not to output the filtering state information, whenever it changes and the optimized data is rebuild."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { FilteringSettings->bOutputOptimizedFilterState = !FilteringSettings->bOutputOptimizedFilterState; SessionFilterService->UpdateFilterSettings(FilteringSettings); }), FCanExecuteAction::CreateLambda([this]() { return FilteringSettings != nullptr; }), FGetActionCheckState::CreateLambda([this]() { return FilteringSettings->bOutputOptimizedFilterState ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::ToggleButton ); } ), false, FSlateIcon(), false )
306   Вызывает Builder.EndSection()
309 Объявляет — const FName SectionName = TEXT("FilterOptionsMenu");
310 Вызывает Builder.BeginSection(SectionName, LOCTEXT("FiltersSectionLabel", "Filters"))
312 Вызывает Builder.AddMenuEntry( LOCTEXT("ResetFiltersLabel","Reset Filters"), LOCTEXT("ResetFiltersTooltip", "Removes all currently set filters."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { SessionFilterService->ResetFilters(); }), FCanExecuteAction::CreateLambda([this]() { return SessionFilterService.IsValid(); }) ) )
328 Вызывает Builder.EndSection()
330 Возвращает Builder.MakeWidget()
```

<a id="sym-160872"></a>

## STraceSourceFilteringWidget::OnGetOptionsMenu::__anon51a5185f0102

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.cpp, строка 206 · function

```
STraceSourceFilteringWidget::OnGetOptionsMenu::__anon51a5185f0102(FMenuBuilder& InMenuBuilder)
```

Лямбда AST · строки 206–299

```
205 Захват лямбды — [this]
207 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("DrawFilterStateLabel","Actor Filtering"), LOCTEXT("DrawFilteringStateTooltip", "Draws the bounding box for each filter processed Actor in the world."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() -> void { FilteringSettings->bDrawFilteringStates = !FilteringSettings->bDrawFilteringStates; SessionFilterService->UpdateFilterSettings(FilteringSettings); }), FCanExecuteAction::CreateLambda([this]() -> bool { return FilteringSettings != nullptr; }), FGetActionCheckState::CreateLambda([this]() -> ECheckBoxState { return FilteringSettings->bDrawFilteringStates ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
230 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("DrawFilterPassingOnlyLabel","Only Actor(s) Passing Filtering"), LOCTEXT("DrawFilterPassingOnlyTooltip", "Only draws the filtering state for Actors that passsed the filtering state."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { FilteringSettings->bDrawOnlyPassingActors = !FilteringSettings->bDrawOnlyPassingActors; SessionFilterService->UpdateFilterSettings(FilteringSettings); }), FCanExecuteAction::CreateLambda([this]() { return FilteringSettings && FilteringSettings->bDrawFilteringStates; }), FGetActionCheckState::CreateLambda([this]() { return FilteringSettings->bDrawOnlyPassingActors ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
253 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("DrawNonPassingFiltersLabel","Draw Non Passing Filters"), LOCTEXT("DrawNonPassingFiltersTooltip", "Draws the Filters that caused an Actor to be filtered out."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { FilteringSettings->bDrawFilterDescriptionForRejectedActors = !FilteringSettings->bDrawFilterDescriptionForRejectedActors; SessionFilterService->UpdateFilterSettings(FilteringSettings); }), FCanExecuteAction::CreateLambda([this]() { return FilteringSettings && FilteringSettings->bDrawFilteringStates; }), FGetActionCheckState::CreateLambda([this]() { return FilteringSettings->bDrawFilterDescriptionForRejectedActors ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
276 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("OutputFilteringStateLabel","Output (optimized) Filtering State"), LOCTEXT("OutputFilteringStateTooltip", "Whether or not to output the filtering state information, whenever it changes and the optimized data is rebuild."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { FilteringSettings->bOutputOptimizedFilterState = !FilteringSettings->bOutputOptimizedFilterState; SessionFilterService->UpdateFilterSettings(FilteringSettings); }), FCanExecuteAction::CreateLambda([this]() { return FilteringSettings != nullptr; }), FGetActionCheckState::CreateLambda([this]() { return FilteringSettings->bOutputOptimizedFilterState ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
```

<a id="sym-160873"></a>

## STraceSourceFilteringWidget::OnGetOptionsMenu::__anon51a5185f0102::__anon51a5185f0202

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.cpp, строка 213 · function

```
void STraceSourceFilteringWidget::OnGetOptionsMenu::__anon51a5185f0102::__anon51a5185f0202()
```

Лямбда AST · строки 213–216

```
212 Захват лямбды — [this]
214 Записывает в FilteringSettings->bDrawFilteringStates значение !FilteringSettings->bDrawFilteringStates
215 Вызывает SessionFilterService->UpdateFilterSettings(FilteringSettings)
```

<a id="sym-160874"></a>

## STraceSourceFilteringWidget::OnGetOptionsMenu::__anon51a5185f0102::__anon51a5185f0302

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.cpp, строка 218 · function

```
bool STraceSourceFilteringWidget::OnGetOptionsMenu::__anon51a5185f0102::__anon51a5185f0302()
```

Лямбда AST · строки 218–220

```
217 Захват лямбды — [this]
219 Возвращает FilteringSettings != nullptr
```

<a id="sym-160875"></a>

## STraceSourceFilteringWidget::OnGetOptionsMenu::__anon51a5185f0102::__anon51a5185f0402

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.cpp, строка 222 · function

```
ECheckBoxState STraceSourceFilteringWidget::OnGetOptionsMenu::__anon51a5185f0102::__anon51a5185f0402()
```

Лямбда AST · строки 222–224

```
221 Захват лямбды — [this]
223 Возвращает FilteringSettings->bDrawFilteringStates ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-160876"></a>

## STraceSourceFilteringWidget::OnGetOptionsMenu::__anon51a5185f0102::__anon51a5185f0502

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.cpp, строка 236 · function

```
STraceSourceFilteringWidget::OnGetOptionsMenu::__anon51a5185f0102::__anon51a5185f0502()
```

Лямбда AST · строки 236–239

```
235 Захват лямбды — [this]
237 Записывает в FilteringSettings->bDrawOnlyPassingActors значение !FilteringSettings->bDrawOnlyPassingActors
238 Вызывает SessionFilterService->UpdateFilterSettings(FilteringSettings)
```

<a id="sym-160877"></a>

## STraceSourceFilteringWidget::OnGetOptionsMenu::__anon51a5185f0102::__anon51a5185f0602

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.cpp, строка 241 · function

```
STraceSourceFilteringWidget::OnGetOptionsMenu::__anon51a5185f0102::__anon51a5185f0602()
```

Лямбда AST · строки 241–243

```
240 Захват лямбды — [this]
242 Возвращает FilteringSettings && FilteringSettings->bDrawFilteringStates
```

<a id="sym-160878"></a>

## STraceSourceFilteringWidget::OnGetOptionsMenu::__anon51a5185f0102::__anon51a5185f0702

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.cpp, строка 245 · function

```
STraceSourceFilteringWidget::OnGetOptionsMenu::__anon51a5185f0102::__anon51a5185f0702()
```

Лямбда AST · строки 245–247

```
244 Захват лямбды — [this]
246 Возвращает FilteringSettings->bDrawOnlyPassingActors ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-160879"></a>

## STraceSourceFilteringWidget::OnGetOptionsMenu::__anon51a5185f0102::__anon51a5185f0802

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.cpp, строка 259 · function

```
STraceSourceFilteringWidget::OnGetOptionsMenu::__anon51a5185f0102::__anon51a5185f0802()
```

Лямбда AST · строки 259–262

```
258 Захват лямбды — [this]
260 Записывает в FilteringSettings->bDrawFilterDescriptionForRejectedActors значение !FilteringSettings->bDrawFilterDescriptionForRejectedActors
261 Вызывает SessionFilterService->UpdateFilterSettings(FilteringSettings)
```

<a id="sym-160880"></a>

## STraceSourceFilteringWidget::OnGetOptionsMenu::__anon51a5185f0102::__anon51a5185f0902

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.cpp, строка 264 · function

```
STraceSourceFilteringWidget::OnGetOptionsMenu::__anon51a5185f0102::__anon51a5185f0902()
```

Лямбда AST · строки 264–266

```
263 Захват лямбды — [this]
265 Возвращает FilteringSettings && FilteringSettings->bDrawFilteringStates
```

<a id="sym-160881"></a>

## STraceSourceFilteringWidget::OnGetOptionsMenu::__anon51a5185f0102::__anon51a5185f0a02

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.cpp, строка 268 · function

```
STraceSourceFilteringWidget::OnGetOptionsMenu::__anon51a5185f0102::__anon51a5185f0a02()
```

Лямбда AST · строки 268–270

```
267 Захват лямбды — [this]
269 Возвращает FilteringSettings->bDrawFilterDescriptionForRejectedActors ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-160882"></a>

## STraceSourceFilteringWidget::OnGetOptionsMenu::__anon51a5185f0102::__anon51a5185f0b02

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.cpp, строка 282 · function

```
STraceSourceFilteringWidget::OnGetOptionsMenu::__anon51a5185f0102::__anon51a5185f0b02()
```

Лямбда AST · строки 282–285

```
281 Захват лямбды — [this]
283 Записывает в FilteringSettings->bOutputOptimizedFilterState значение !FilteringSettings->bOutputOptimizedFilterState
284 Вызывает SessionFilterService->UpdateFilterSettings(FilteringSettings)
```

<a id="sym-160883"></a>

## STraceSourceFilteringWidget::OnGetOptionsMenu::__anon51a5185f0102::__anon51a5185f0c02

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.cpp, строка 287 · function

```
STraceSourceFilteringWidget::OnGetOptionsMenu::__anon51a5185f0102::__anon51a5185f0c02()
```

Лямбда AST · строки 287–289

```
286 Захват лямбды — [this]
288 Возвращает FilteringSettings != nullptr
```

<a id="sym-160884"></a>

## STraceSourceFilteringWidget::OnGetOptionsMenu::__anon51a5185f0102::__anon51a5185f0d02

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.cpp, строка 291 · function

```
STraceSourceFilteringWidget::OnGetOptionsMenu::__anon51a5185f0102::__anon51a5185f0d02()
```

Лямбда AST · строки 291–293

```
290 Захват лямбды — [this]
292 Возвращает FilteringSettings->bOutputOptimizedFilterState ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-160885"></a>

## STraceSourceFilteringWidget::OnGetOptionsMenu::__anon51a5185f0e02

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.cpp, строка 318 · function

```
STraceSourceFilteringWidget::OnGetOptionsMenu::__anon51a5185f0e02()
```

Лямбда AST · строки 318–320

```
317 Захват лямбды — [this]
319 Вызывает SessionFilterService->ResetFilters()
```

<a id="sym-160886"></a>

## STraceSourceFilteringWidget::OnGetOptionsMenu::__anon51a5185f0f02

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.cpp, строка 322 · function

```
STraceSourceFilteringWidget::OnGetOptionsMenu::__anon51a5185f0f02()
```

Лямбда AST · строки 322–324

```
321 Захват лямбды — [this]
323 Возвращает SessionFilterService.IsValid()
```

<a id="sym-160887"></a>

## STraceSourceFilteringWidget::SaveFilteringSettings

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.cpp, строка 333 · function

```
void STraceSourceFilteringWidget::SaveFilteringSettings()
```

AST · строки 333–339

```
335 Если (FilteringSettings)
337   Вызывает FilteringSettings->SaveConfig()
```

<a id="sym-160888"></a>

## STraceSourceFilteringWidget::AddExpandableArea

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.cpp, строка 341 · function

```
void STraceSourceFilteringWidget::AddExpandableArea(const FText & AreaName,TSharedRef<SWidget> AreaWidget)
```

AST · строки 341–371

```
343 Операция — ContentBox->AddSlot() .AutoHeight() .Padding(2.0f) [ SNew(SExpandableArea) .HeaderPadding(FMargin(2.0f)) .Padding(FMargin(10.f)) .BorderImage(FSourceFilterStyle::Get().GetBrush("ExpandableAreaBrush")) .BorderBackgroundColor(FLinearColor(.6f, .6f, .6f, 1.0f)) .BodyBorderBackgroundColor(FLinearColor::Transparent) .BodyContent() [ AreaWidget ] .HeaderContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(AreaName) .Justification(ETextJustify::Left) .TextStyle(FSourceFilterStyle::Get(), "SourceFilter.TextStyle") ] ] ]
```

<a id="sym-160889"></a>

## STraceSourceFilteringWidget::STraceSourceFilteringWidget

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.h, строка 26 · function

```
STraceSourceFilteringWidget::STraceSourceFilteringWidget()
```

AST · строки 26–26

```
26 Инициализирует — : FilteringSettings(nullptr)
26 Пустое тело функции.
```

<a id="sym-160890"></a>

## STraceSourceFilteringWidget::~STraceSourceFilteringWidget

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.h, строка 29 · prototype

```
STraceSourceFilteringWidget::~STraceSourceFilteringWidget()
```

[Разбор связанной реализации](symbols-0161.md#sym-160862)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-160891"></a>

## STraceSourceFilteringWidget::SLATE_BEGIN_ARGS

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.h, строка 31 · function

```
STraceSourceFilteringWidget::SLATE_BEGIN_ARGS(STraceSourceFilteringWidget)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-160892"></a>

## STraceSourceFilteringWidget::SLATE_END_ARGS

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.h, строка 32 · prototype

```
STraceSourceFilteringWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-160893"></a>

## STraceSourceFilteringWidget::Tick

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.h, строка 38 · prototype

```
void STraceSourceFilteringWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0161.md#sym-160870)

Комментарий исходника

```
Begin SCompoundWidget overrides
```

<a id="sym-160894"></a>

## STraceSourceFilteringWidget::ConstructMenuBox

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.h, строка 42 · prototype

```
void STraceSourceFilteringWidget::ConstructMenuBox()
```

[Разбор связанной реализации](symbols-0161.md#sym-160864)

<a id="sym-160895"></a>

## STraceSourceFilteringWidget::OnGetOptionsMenu

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.h, строка 44 · prototype

```
TSharedRef<SWidget> STraceSourceFilteringWidget::OnGetOptionsMenu()
```

[Разбор связанной реализации](symbols-0161.md#sym-160871)

<a id="sym-160896"></a>

## STraceSourceFilteringWidget::SetCurrentAnalysisSession

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.h, строка 47 · prototype

```
void STraceSourceFilteringWidget::SetCurrentAnalysisSession(uint32 SessionHandle,TSharedRef<const TraceServices::IAnalysisSession> AnalysisSession)
```

[Разбор связанной реализации](symbols-0161.md#sym-160865)

Комментарий исходника

```
Callback for whenever a different analysis session (store) has been retrieved
```

<a id="sym-160897"></a>

## STraceSourceFilteringWidget::HasValidFilterSession

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.h, строка 50 · prototype

```
bool STraceSourceFilteringWidget::HasValidFilterSession() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160866)

Комментарий исходника

```
Returns whether or not a valid ISessionSourceFilterService is available / set
```

<a id="sym-160898"></a>

## STraceSourceFilteringWidget::GetThrobberVisibility

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.h, строка 53 · prototype

```
EVisibility STraceSourceFilteringWidget::GetThrobberVisibility() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160867)

Комментарий исходника

```
Returns visibility state for SThrobber, used to indicate pending filter session request
```

<a id="sym-160899"></a>

## STraceSourceFilteringWidget::ShouldWidgetsBeEnabled

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.h, строка 56 · prototype

```
bool STraceSourceFilteringWidget::ShouldWidgetsBeEnabled() const
```

[Разбор связанной реализации](symbols-0161.md#sym-160868)

Комментарий исходника

```
Returns whether or not the contained widgets should be enabled, determined by having a valid session and no pending request
```

<a id="sym-160900"></a>

## STraceSourceFilteringWidget::RefreshFilteringData

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.h, строка 59 · prototype

```
void STraceSourceFilteringWidget::RefreshFilteringData()
```

[Разбор связанной реализации](symbols-0161.md#sym-160869)

Комментарий исходника

```
Refreshes the filtering data and state, using SessionFilterService, represented by this widget
```

<a id="sym-160901"></a>

## STraceSourceFilteringWidget::SaveFilteringSettings

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.h, строка 62 · prototype

```
void STraceSourceFilteringWidget::SaveFilteringSettings()
```

[Разбор связанной реализации](symbols-0161.md#sym-160887)

Комментарий исходника

```
Save current UTraceSourceFilteringSettings state to INI files
```

<a id="sym-160902"></a>

## STraceSourceFilteringWidget::AddExpandableArea

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/STraceSourceFilteringWidget.h, строка 65 · prototype

```
void STraceSourceFilteringWidget::AddExpandableArea(const FText & AreaName,TSharedRef<SWidget> AreaWidget)
```

[Разбор связанной реализации](symbols-0161.md#sym-160888)

Комментарий исходника

```
Adds an expandable area widget to ContentBox
```

<a id="sym-160903"></a>

## SUserTraceFilteringWidget::Construct

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.cpp, строка 32 · function

```
void SUserTraceFilteringWidget::Construct(const FArguments & InArgs)
```

AST с фрагментами · строки 32–89

```
34 Ветка препроцессора — #if WITH_EDITOR
35   Вызывает ConstructInstanceDetailsView()
38 Вызывает ConstructTreeview()
39 Вызывает ConstructUserFilterPickerButton()
41 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.f, 0.f, 2.f) [ FilterTreeView->AsShared() ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) #if WITH_EDITOR .Padding(0.0f, 0.f, 0.f, 2.f) #endif // WITH_EDITOR [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(10.0f, 2.f, 0.f, 0.f) [ AddUserFilterButton->AsShared() ] ] #if WITH_EDITOR + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(10.0f, 0.f, 0.f, 0.f) [ FilterInstanceDetailsView->AsShared() ] ] #endif // WITH_EDITOR ]
80 Объявляет — TAttribute<bool> EnabledAttribute = TAttribute<bool>::Create([this]() -> bool { return SessionFilterService.IsValid() && !SessionFilterService->IsActionPending(); });
85 Вызывает FilterTreeView->SetEnabled(EnabledAttribute)
86 Ветка препроцессора — #if WITH_EDITOR
87   Вызывает FilterInstanceDetailsView->SetEnabled(EnabledAttribute)
```

<a id="sym-160904"></a>

## SUserTraceFilteringWidget::Construct::__anone084c48d0102

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.cpp, строка 81 · function

```
bool SUserTraceFilteringWidget::Construct::__anone084c48d0102()
```

Лямбда AST · строки 81–83

```
80 Захват лямбды — [this]
82 Возвращает SessionFilterService.IsValid() && !SessionFilterService->IsActionPending()
```

<a id="sym-160905"></a>

## SUserTraceFilteringWidget::SetSessionFilterService

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.cpp, строка 91 · function

```
void SUserTraceFilteringWidget::SetSessionFilterService(TSharedPtr<ISessionSourceFilterService> InSessionFilterService)
```

AST · строки 91–103

```
93 Если (SessionFilterService.IsValid())
95   Вызывает SessionFilterService->GetOnSessionStateChanged().RemoveAll(this)
98 Записывает в SessionFilterService значение InSessionFilterService
100 Вызывает SessionFilterService->GetOnSessionStateChanged().AddSP(this, &SUserTraceFilteringWidget::RefreshUserFilterData)
102 Вызывает RefreshUserFilterData()
```

<a id="sym-160906"></a>

## SUserTraceFilteringWidget::ConstructTreeview

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.cpp, строка 105 · function

```
void SUserTraceFilteringWidget::ConstructTreeview()
```

AST с фрагментами · строки 105–135

```
107 Вызывает SAssignNew(FilterTreeView, SSourceFilteringTreeView, StaticCastSharedRef<SUserTraceFilteringWidget>(AsShared())) .TreeItemsSource(&FilterObjects) .OnGetChildren_Lambda([this](TSharedPtr<IFilterObject> InObject, TArray<TSharedPtr<IFilterObject>>& OutChildren) { if (TArray<TSharedPtr<IFilterObject>> * ChildArray = ParentToChildren.Find(InObject)) { OutChildren.Append(*ChildArray); } }) .OnGenerateRow_Lambda([](TSharedPtr<IFilterObject> InItem, const TSharedRef<STableViewBase>& OwnerTable) { return SNew(SFilterObjectRowWidget, OwnerTable, InItem); })
120 Ветка препроцессора — #if WITH_EDITOR
121   Фрагмент с неоднозначным синтаксисом — .
121   Вызывает OnSelectionChanged_Lambda([this](TSharedPtr<IFilterObject> InItem, ESelectInfo::Type SelectInfo) -> void { if (InItem.IsValid()) { UObject* Filter = InItem->GetFilter(); FilterInstanceDetailsView->SetObject(Filter); } else { FilterInstanceDetailsView->SetObject(nullptr); } }) #endif // WITH_EDITOR .OnContextMenuOpening(this, &SUserTraceFilteringWidget::OnContextMenuOpening)
```

<a id="sym-160907"></a>

## SUserTraceFilteringWidget::ConstructTreeview::__anone084c48d0202

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.cpp, строка 110 · function

```
SUserTraceFilteringWidget::ConstructTreeview::__anone084c48d0202(TSharedPtr<IFilterObject> InObject, TArray<TSharedPtr<IFilterObject>>& OutChildren)
```

Лямбда AST · строки 110–115

```
109 Захват лямбды — [this]
111 Если (TArray<TSharedPtr<IFilterObject>> * ChildArray = ParentToChildren.Find(InObject))
113   Вызывает OutChildren.Append(*ChildArray)
```

<a id="sym-160908"></a>

## SUserTraceFilteringWidget::ConstructTreeview::__anone084c48d0302

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.cpp, строка 117 · function

```
SUserTraceFilteringWidget::ConstructTreeview::__anone084c48d0302(TSharedPtr<IFilterObject> InItem, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 117–119

```
116 Захват лямбды — []
118 Возвращает SNew(SFilterObjectRowWidget, OwnerTable, InItem)
```

<a id="sym-160909"></a>

## SUserTraceFilteringWidget::ConstructTreeview::__anone084c48d0402

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.cpp, строка 122 · function

```
void SUserTraceFilteringWidget::ConstructTreeview::__anone084c48d0402(TSharedPtr<IFilterObject> InItem, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 122–132

```
121 Захват лямбды — [this]
123 Если (InItem.IsValid())
125   Объявляет — UObject* Filter = InItem->GetFilter();
126   Вызывает FilterInstanceDetailsView->SetObject(Filter)
128 Иначе
130   Вызывает FilterInstanceDetailsView->SetObject(nullptr)
```

<a id="sym-160910"></a>

## SUserTraceFilteringWidget::ConstructInstanceDetailsView

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.cpp, строка 138 · function

```
void SUserTraceFilteringWidget::ConstructInstanceDetailsView()
```

AST · строки 138–151

```
141 Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
143 Объявляет — FDetailsViewArgs DetailsViewArgs;
144 Записывает в DetailsViewArgs.bAllowSearch значение false
145 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
146 Записывает в DetailsViewArgs.bHideSelectionTip значение true
147 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
148 Записывает в DetailsViewArgs.bShowOptions значение false
150 Записывает в FilterInstanceDetailsView значение EditModule.CreateDetailView(DetailsViewArgs)
```

<a id="sym-160911"></a>

## SUserTraceFilteringWidget::ConstructUserFilterPickerButton

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.cpp, строка 154 · function

```
void SUserTraceFilteringWidget::ConstructUserFilterPickerButton()
```

AST · строки 154–206

```
157 Объявляет — auto OnActorFilterClassPicked = [this](FString PickedFilterName) { if (SessionFilterService.Get()) { SessionFilterService->AddFilter(PickedFilterName); AddUserFilterButton->SetIsOpen(false); } };
166 Операция — SAssignNew(AddUserFilterButton, SComboButton) .Visibility(EVisibility::Visible) .ComboButtonStyle(FSourceFilterStyle::Get(), "SourceFilter.ComboButton") .ForegroundColor(FLinearColor::White) .ContentPadding(FMargin(2.f, 2.0f)) .HasDownArrow(false) .OnGetMenuContent(FOnGetContent::CreateLambda([OnActorFilterClassPicked, this]() { FMenuBuilder MenuBuilder(true, TSharedPtr<FUICommandList>(), SessionFilterService->GetExtender()); MenuBuilder.BeginSection(FName("FilterPicker")); { MenuBuilder.AddWidget(SessionFilterService->GetFilterPickerWidget(FOnFilterClassPicked::CreateLambda(OnActorFilterClassPicked)), FText::GetEmpty(), true, false); } MenuBuilder.EndSection(); return MenuBuilder.MakeWidget(); })) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FSourceFilterStyle::Get(), "SourceFilter.TextStyle") .Font(FSourceFilterStyle::Get().GetFontStyle("FontAwesome.12")) .Text(FText::FromString(FString(TEXT("\xf0fe"))) /*fa-filter*/) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 0, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FSourceFilterStyle::Get(), "SourceFilter.TextStyle") .Text(LOCTEXT("FilterMenuLabel", "Add Filter")) ] ]
```

<a id="sym-160912"></a>

## SUserTraceFilteringWidget::ConstructUserFilterPickerButton::__anone084c48d0502

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.cpp, строка 158 · function

```
SUserTraceFilteringWidget::ConstructUserFilterPickerButton::__anone084c48d0502(FString PickedFilterName)
```

Лямбда AST · строки 158–164

```
157 Захват лямбды — [this]
159 Если (SessionFilterService.Get())
161   Вызывает SessionFilterService->AddFilter(PickedFilterName)
162   Вызывает AddUserFilterButton->SetIsOpen(false)
```

<a id="sym-160913"></a>

## SUserTraceFilteringWidget::ConstructUserFilterPickerButton::__anone084c48d0602

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.cpp, строка 173 · function

```
SUserTraceFilteringWidget::ConstructUserFilterPickerButton::__anone084c48d0602()
```

Лямбда AST · строки 173–183

```
172 Захват лямбды — [OnActorFilterClassPicked, this]
174 Объявляет — FMenuBuilder MenuBuilder(true, TSharedPtr<FUICommandList>(), SessionFilterService->GetExtender());
176 Вызывает MenuBuilder.BeginSection(FName("FilterPicker"))
178 Вызывает MenuBuilder.AddWidget(SessionFilterService->GetFilterPickerWidget(FOnFilterClassPicked::CreateLambda(OnActorFilterClassPicked)), FText::GetEmpty(), true, false)
180 Вызывает MenuBuilder.EndSection()
182 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-160914"></a>

## SUserTraceFilteringWidget::OnContextMenuOpening

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.cpp, строка 208 · function

```
TSharedPtr<SWidget> SUserTraceFilteringWidget::OnContextMenuOpening()
```

AST · строки 208–418

```
211 Объявляет — TArray<TSharedPtr<IFilterObject>> FilterSelection;
212 Вызывает FilterTreeView->GetSelectedItems(FilterSelection)
214 Объявляет — FMenuBuilder MenuBuilder(true, TSharedPtr<const FUICommandList>(), SessionFilterService->GetExtender());
216 Если (FilterSelection.Num() > 0)
218   Объявляет — bool bSelectionContainsFilterSet = false;
219   Объявляет — bool bSelectionContainsBPFilter = false;
220   Объявляет — bool bSelectionContainsEmptyFilter = false;
221   Объявляет — bool bSelectionContainsNonEmptyFilter = false;
222   Объявляет — const bool bMultiSelection = FilterSelection.Num() > 1;
225   Перебор — for (const TSharedPtr<IFilterObject>& Filter : FilterSelection)
227     Объявляет — const UObject* FilterObject = Filter->GetFilter();
228     Если (ensure(FilterObject))
230       Если (const IDataSourceFilterSetInterface* SetInterface = Cast<IDataSourceFilterSetInterface>(FilterObject))
232         Записывает в bSelectionContainsFilterSet значение true
235       Ветка препроцессора — #if WITH_EDITOR
236         Если (const UEmptySourceFilter* EmptyFilter = Cast<UEmptySourceFilter>(FilterObject))
238           Записывает в bSelectionContainsEmptyFilter значение true
240         Иначе
242           Записывает в bSelectionContainsNonEmptyFilter значение true
246       Если (FilterObject->GetClass()->ClassGeneratedBy != nullptr)
248         Записывает в bSelectionContainsBPFilter значение true
253   Ветка препроцессора — #if WITH_EDITOR
254     Если (bSelectionContainsBPFilter)
256       Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("BlueprintFilterSectionLabel", "Blueprint Filter"))
258       Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenFilterLabel", "Open Filter Blueprint"), LOCTEXT("OpenFilterTooltip", "Opens this Filter's Blueprint."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Blueprint"), FUIAction( FExecuteAction::CreateLambda([FilterSelection]() { for (const TSharedPtr<IFilterObject>& FilterObject : FilterSelection) { const UObject* FilterUObject = FilterObject->GetFilter(); if (ensure(FilterUObject)) { if (UBlueprint* Blueprint = Cast<UBlueprint>(FilterUObject->GetClass()->ClassGeneratedBy)) { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Blueprint); } } } }) ) )
280       Вызывает MenuBuilder.EndSection()
286   Если (bSelectionContainsFilterSet && !bMultiSelection)
288     Объявляет — auto AddFilterToSet = [this, FilterSelection](FString ClassName) { if (SessionFilterService.Get()) { SessionFilterService->AddFilterToSet(FilterSelection[0]->AsShared(), ClassName); } FSlateApplication::Get().DismissAllMenus(); };
298     Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("FilterSetContextMenuLabel", "Filter Set"))
300     Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AddFilterToSetLabel", "Add Filter"), LOCTEXT("AddFilterToSetTooltip", "Adds a filter to this Filtering Set."), FNewMenuDelegate::CreateLambda([this, AddFilterToSet](FMenuBuilder& InSubMenuBuilder) { InSubMenuBuilder.AddWidget( SessionFilterService->GetFilterPickerWidget(FOnFilterClassPicked::CreateLambda(AddFilterToSet)), FText::GetEmpty(), true ); }) )
313     Вызывает MenuBuilder.EndSection()
316   Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("FiltersContextMenuLabel", "Filter"))
318   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("EnableFilterLabel", "Filter Enabled"), LOCTEXT("ToggleFilterTooltips", "Sets whether or not this Filter should be considered when applying the set of filters"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([FilterSelection, this]() { bool bEnabled = false; bool bDisabled = false; for (const TSharedPtr<IFilterObject>& FilterObject : FilterSelection) { bEnabled |= FilterObject->IsFilterEnabled(); bDisabled |= !FilterObject->IsFilterEnabled(); } for (const TSharedPtr<IFilterObject>& FilterObject : FilterSelection) { SessionFilterService->SetFilterState(FilterObject->AsShared(), (bEnabled && bDisabled) || bDisabled); } }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([FilterSelection]() { bool bEnabled = false; bool bDisabled = false; for (const TSharedPtr<IFilterObject>& Filter : FilterSelection) { bEnabled |= Filter->IsFilterEnabled(); bDisabled |= !Filter->IsFilterEnabled(); } return bEnabled ? (bDisabled ? ECheckBoxState::Undetermined : ECheckBoxState::Checked) : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::Check )
358   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RemoveFilterLabel", "Remove Filter"), LOCTEXT("RemoveFilterTooltip", "Removes this Filter from the filtering set."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, FilterSelection]() { for (const TSharedPtr<IFilterObject>& FilterObject : FilterSelection) { SessionFilterService->RemoveFilter(FilterObject->AsShared()); } }) ) )
373   Вызывает MenuBuilder.EndSection()
376   Если (!bMultiSelection && bSelectionContainsNonEmptyFilter)
378     Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("AddFilterSetSectionLabel", "Add Filter Set"))
380     Объявляет — FText LabelTextFormat = LOCTEXT("MakeFilterSetLabel", "{0}");
381     Объявляет — FText ToolTipTextFormat = LOCTEXT("MakeFilterSetTooltip", "Creates a new filter set, containing this filter, with the {0} operator");
383     Объявляет — const UEnum* EnumPtr = FindObject<UEnum>(nullptr, TEXT("/Script/SourceFilteringCore.EFilterSetMode"), EFindObjectFlags::ExactClass);
384     Перебор — for (EFilterSetMode Mode : TEnumRange<EFilterSetMode>())
386       Объявляет — FText ModeText = EnumPtr->GetDisplayNameTextByValue((int64)Mode);
387       Вызывает MenuBuilder.AddMenuEntry( FText::Format(LabelTextFormat, ModeText), FText::Format(ToolTipTextFormat, ModeText), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, Mode, FilterSelection]() { SessionFilterService->MakeFilterSet(FilterSelection[0]->AsShared(), Mode); }) ) )
400     Вызывает MenuBuilder.EndSection()
403 Иначе
405   Объявляет — auto OnFilterClassPicked = [this](FString PickedFilterName) { if (SessionFilterService.Get()) { SessionFilterService->AddFilter(PickedFilterName); AddUserFilterButton->SetIsOpen(false); } };
414   Вызывает MenuBuilder.AddWidget(SessionFilterService->GetFilterPickerWidget(FOnFilterClassPicked::CreateLambda(OnFilterClassPicked)), FText::GetEmpty(), true, false)
417 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-160915"></a>

## SUserTraceFilteringWidget::OnContextMenuOpening::__anone084c48d0702

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.cpp, строка 264 · function

```
SUserTraceFilteringWidget::OnContextMenuOpening::__anone084c48d0702()
```

Лямбда AST · строки 264–276

```
263 Захват лямбды — [FilterSelection]
265 Перебор — for (const TSharedPtr<IFilterObject>& FilterObject : FilterSelection)
267   Объявляет — const UObject* FilterUObject = FilterObject->GetFilter();
268   Если (ensure(FilterUObject))
270     Если (UBlueprint* Blueprint = Cast<UBlueprint>(FilterUObject->GetClass()->ClassGeneratedBy))
272       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Blueprint)
```

<a id="sym-160916"></a>

## SUserTraceFilteringWidget::OnContextMenuOpening::__anone084c48d0802

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.cpp, строка 289 · function

```
SUserTraceFilteringWidget::OnContextMenuOpening::__anone084c48d0802(FString ClassName)
```

Лямбда AST · строки 289–296

```
288 Захват лямбды — [this, FilterSelection]
290 Если (SessionFilterService.Get())
292   Вызывает SessionFilterService->AddFilterToSet(FilterSelection[0]->AsShared(), ClassName)
295 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-160917"></a>

## SUserTraceFilteringWidget::OnContextMenuOpening::__anone084c48d0902

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.cpp, строка 304 · function

```
SUserTraceFilteringWidget::OnContextMenuOpening::__anone084c48d0902(FMenuBuilder& InSubMenuBuilder)
```

Лямбда AST · строки 304–310

```
303 Захват лямбды — [this, AddFilterToSet]
305 Вызывает InSubMenuBuilder.AddWidget( SessionFilterService->GetFilterPickerWidget(FOnFilterClassPicked::CreateLambda(AddFilterToSet)), FText::GetEmpty(), true )
```

<a id="sym-160918"></a>

## SUserTraceFilteringWidget::OnContextMenuOpening::__anone084c48d0a02

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.cpp, строка 324 · function

```
SUserTraceFilteringWidget::OnContextMenuOpening::__anone084c48d0a02()
```

Лямбда AST · строки 324–338

```
323 Захват лямбды — [FilterSelection, this]
325 Объявляет — bool bEnabled = false;
326 Объявляет — bool bDisabled = false;
328 Перебор — for (const TSharedPtr<IFilterObject>& FilterObject : FilterSelection)
330   Обновляет bEnabled операцией |= с FilterObject->IsFilterEnabled()
331   Обновляет bDisabled операцией |= с !FilterObject->IsFilterEnabled()
334 Перебор — for (const TSharedPtr<IFilterObject>& FilterObject : FilterSelection)
336   Вызывает SessionFilterService->SetFilterState(FilterObject->AsShared(), (bEnabled && bDisabled) || bDisabled)
```

<a id="sym-160919"></a>

## SUserTraceFilteringWidget::OnContextMenuOpening::__anone084c48d0b02

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.cpp, строка 341 · function

```
SUserTraceFilteringWidget::OnContextMenuOpening::__anone084c48d0b02()
```

Лямбда AST · строки 341–352

```
340 Захват лямбды — [FilterSelection]
342 Объявляет — bool bEnabled = false;
343 Объявляет — bool bDisabled = false;
345 Перебор — for (const TSharedPtr<IFilterObject>& Filter : FilterSelection)
347   Обновляет bEnabled операцией |= с Filter->IsFilterEnabled()
348   Обновляет bDisabled операцией |= с !Filter->IsFilterEnabled()
351 Возвращает bEnabled ? (bDisabled ? ECheckBoxState::Undetermined : ECheckBoxState::Checked) : ECheckBoxState::Unchecked
```

<a id="sym-160920"></a>

## SUserTraceFilteringWidget::OnContextMenuOpening::__anone084c48d0c02

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.cpp, строка 364 · function

```
SUserTraceFilteringWidget::OnContextMenuOpening::__anone084c48d0c02()
```

Лямбда AST · строки 364–369

```
363 Захват лямбды — [this, FilterSelection]
365 Перебор — for (const TSharedPtr<IFilterObject>& FilterObject : FilterSelection)
367   Вызывает SessionFilterService->RemoveFilter(FilterObject->AsShared())
```

<a id="sym-160921"></a>

## SUserTraceFilteringWidget::OnContextMenuOpening::__anone084c48d0d02

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.cpp, строка 393 · function

```
SUserTraceFilteringWidget::OnContextMenuOpening::__anone084c48d0d02()
```

Лямбда AST · строки 393–395

```
392 Захват лямбды — [this, Mode, FilterSelection]
394 Вызывает SessionFilterService->MakeFilterSet(FilterSelection[0]->AsShared(), Mode)
```

<a id="sym-160922"></a>

## SUserTraceFilteringWidget::OnContextMenuOpening::__anone084c48d0e02

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.cpp, строка 406 · function

```
SUserTraceFilteringWidget::OnContextMenuOpening::__anone084c48d0e02(FString PickedFilterName)
```

Лямбда AST · строки 406–412

```
405 Захват лямбды — [this]
407 Если (SessionFilterService.Get())
409   Вызывает SessionFilterService->AddFilter(PickedFilterName)
410   Вызывает AddUserFilterButton->SetIsOpen(false)
```

<a id="sym-160923"></a>

## SUserTraceFilteringWidget::RefreshUserFilterData

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.cpp, строка 420 · function

```
void SUserTraceFilteringWidget::RefreshUserFilterData()
```

AST · строки 420–434

```
422 Вызывает SaveTreeviewState()
424 Вызывает FilterObjects.Empty()
425 Вызывает ParentToChildren.Empty()
426 Вызывает FlatFilterObjects.Empty()
428 Объявляет — FTreeViewDataBuilder Builder(FilterObjects, ParentToChildren, FlatFilterObjects);
429 Вызывает SessionFilterService->PopulateTreeView(Builder)
431 Вызывает FilterTreeView->RequestTreeRefresh()
433 Вызывает RestoreTreeviewState()
```

<a id="sym-160924"></a>

## SUserTraceFilteringWidget::SaveTreeviewState

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.cpp, строка 437 · function

```
void SUserTraceFilteringWidget::SaveTreeviewState()
```

AST · строки 437–458

```
439 Если (FilterTreeView)
441   Вызывает ensure(ExpandedFilters.Num() == 0)
442   Объявляет — TSet<TSharedPtr<IFilterObject>> TreeviewExpandedObjects;
443   Вызывает FilterTreeView->GetExpandedItems(TreeviewExpandedObjects)
444   Вызывает Algo::Transform(TreeviewExpandedObjects, ExpandedFilters, [](TSharedPtr<IFilterObject> Object) { return GetTypeHash(Object->GetFilter()); })
449   Вызывает ensure(SelectedFilters.Num() == 0)
450   Объявляет — TArray<TSharedPtr<IFilterObject>> TreeviewSelectedObjects;
451   Вызывает FilterTreeView->GetSelectedItems(TreeviewSelectedObjects)
452   Вызывает Algo::Transform(TreeviewSelectedObjects, SelectedFilters, [](TSharedPtr<IFilterObject> Object) { return GetTypeHash(Object->GetFilter()); })
```

<a id="sym-160925"></a>

## SUserTraceFilteringWidget::SaveTreeviewState::__anone084c48d0f02

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.cpp, строка 445 · function

```
SUserTraceFilteringWidget::SaveTreeviewState::__anone084c48d0f02(TSharedPtr<IFilterObject> Object)
```

Лямбда AST · строки 445–447

```
444 Захват лямбды — []
446 Возвращает GetTypeHash(Object->GetFilter())
```

<a id="sym-160926"></a>

## SUserTraceFilteringWidget::SaveTreeviewState::__anone084c48d1002

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.cpp, строка 453 · function

```
SUserTraceFilteringWidget::SaveTreeviewState::__anone084c48d1002(TSharedPtr<IFilterObject> Object)
```

Лямбда AST · строки 453–455

```
452 Захват лямбды — []
454 Возвращает GetTypeHash(Object->GetFilter())
```

<a id="sym-160927"></a>

## SUserTraceFilteringWidget::RestoreTreeviewState

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.cpp, строка 460 · function

```
void SUserTraceFilteringWidget::RestoreTreeviewState()
```

AST · строки 460–486

```
462 Если (FilterTreeView)
464   Вызывает FilterTreeView->ClearExpandedItems()
465   Перебор — for (TSharedPtr<IFilterObject> FilterObject : FlatFilterObjects)
467     Если (ExpandedFilters.Contains(GetTypeHash(FilterObject->GetFilter())))
469       Вызывает FilterTreeView->SetItemExpansion(FilterObject, true)
473   Вызывает ExpandedFilters.Empty()
475   Вызывает FilterTreeView->ClearSelection()
476   Перебор — for (TSharedPtr<IFilterObject> FilterObject : FlatFilterObjects)
478     Если (SelectedFilters.Contains(GetTypeHash(FilterObject->GetFilter())))
480       Вызывает FilterTreeView->SetItemSelection(FilterObject, true)
484   Вызывает SelectedFilters.Empty()
```

<a id="sym-160928"></a>

## SUserTraceFilteringWidget::SUserTraceFilteringWidget

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.h, строка 20 · function

```
SUserTraceFilteringWidget::SUserTraceFilteringWidget()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-160929"></a>

## SUserTraceFilteringWidget::~SUserTraceFilteringWidget

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.h, строка 21 · prototype

```
SUserTraceFilteringWidget::~SUserTraceFilteringWidget()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-160930"></a>

## SUserTraceFilteringWidget::SLATE_BEGIN_ARGS

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.h, строка 23 · function

```
SUserTraceFilteringWidget::SLATE_BEGIN_ARGS(SUserTraceFilteringWidget)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-160931"></a>

## SUserTraceFilteringWidget::SLATE_END_ARGS

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.h, строка 24 · prototype

```
SUserTraceFilteringWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-160932"></a>

## SUserTraceFilteringWidget::SetSessionFilterService

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.h, строка 28 · prototype

```
void SUserTraceFilteringWidget::SetSessionFilterService(TSharedPtr<ISessionSourceFilterService> InSessionFilterService)
```

[Разбор связанной реализации](symbols-0161.md#sym-160905)

<a id="sym-160933"></a>

## SUserTraceFilteringWidget::ConstructTreeview

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.h, строка 30 · prototype

```
void SUserTraceFilteringWidget::ConstructTreeview()
```

[Разбор связанной реализации](symbols-0161.md#sym-160906)

<a id="sym-160934"></a>

## SUserTraceFilteringWidget::ConstructInstanceDetailsView

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.h, строка 31 · prototype

```
void SUserTraceFilteringWidget::ConstructInstanceDetailsView()
```

[Разбор связанной реализации](symbols-0161.md#sym-160910)

<a id="sym-160935"></a>

## SUserTraceFilteringWidget::ConstructUserFilterPickerButton

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.h, строка 32 · prototype

```
void SUserTraceFilteringWidget::ConstructUserFilterPickerButton()
```

[Разбор связанной реализации](symbols-0161.md#sym-160911)

<a id="sym-160936"></a>

## SUserTraceFilteringWidget::OnContextMenuOpening

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.h, строка 34 · prototype

```
TSharedPtr<SWidget> SUserTraceFilteringWidget::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-0161.md#sym-160914)

<a id="sym-160937"></a>

## SUserTraceFilteringWidget::RefreshUserFilterData

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.h, строка 36 · prototype

```
void SUserTraceFilteringWidget::RefreshUserFilterData()
```

[Разбор связанной реализации](symbols-0161.md#sym-160923)

<a id="sym-160938"></a>

## SUserTraceFilteringWidget::SaveTreeviewState

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.h, строка 39 · prototype

```
void SUserTraceFilteringWidget::SaveTreeviewState()
```

[Разбор связанной реализации](symbols-0161.md#sym-160924)

Комментарий исходника

```
Saves and restores the current selection and expansion state of FilterTreeView
```

<a id="sym-160939"></a>

## SUserTraceFilteringWidget::RestoreTreeviewState

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SUserTraceFilteringWidget.h, строка 40 · prototype

```
void SUserTraceFilteringWidget::RestoreTreeviewState()
```

[Разбор связанной реализации](symbols-0161.md#sym-160927)

<a id="sym-160940"></a>

## SWorldObjectRowWidget::Construct

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SWorldObjectWidget.cpp, строка 9 · function

```
void SWorldObjectRowWidget::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,TSharedPtr<FWorldObject> InWorldObject,TSharedPtr<ISessionSourceFilterService> InFilterService)
```

AST · строки 9–49

```
11 Записывает в WorldObject значение InWorldObject
12 Записывает в FilterService значение InFilterService
14 Вызывает STableRow<TSharedPtr<FWorldObject>>::Construct( STableRow<TSharedPtr<FWorldObject>>::FArguments() .Padding(0.0f) .Content() [ SNew(SHorizontalBox) // Name + SHorizontalBox::Slot() .FillWidth(0.5f) .Padding(2, 0, 0, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(WorldObject->GetDisplayText()) ] // Traceability checkbox + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 2.f, 0) [ /** Called when the checked state has changed */ SNew(SCheckBox) .IsChecked_Lambda([this]() -> ECheckBoxState { return WorldObject->CanOutputData() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState State) { FilterService->SetWorldTraceability(WorldObject->AsShared(), State == ECheckBoxState::Checked); }) ] ], InOwnerTableView )
```

<a id="sym-160941"></a>

## SWorldObjectRowWidget::Construct::__anon9202173a0102

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SWorldObjectWidget.cpp, строка 38 · function

```
ECheckBoxState SWorldObjectRowWidget::Construct::__anon9202173a0102()
```

Лямбда AST · строки 38–40

```
37 Захват лямбды — [this]
39 Возвращает WorldObject->CanOutputData() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-160942"></a>

## SWorldObjectRowWidget::Construct::__anon9202173a0202

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SWorldObjectWidget.cpp, строка 42 · function

```
SWorldObjectRowWidget::Construct::__anon9202173a0202(ECheckBoxState State)
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — [this]
43 Вызывает FilterService->SetWorldTraceability(WorldObject->AsShared(), State == ECheckBoxState::Checked)
```

<a id="sym-160943"></a>

## SWorldObjectRowWidget::SLATE_BEGIN_ARGS

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SWorldObjectWidget.h, строка 15 · function

```
SWorldObjectRowWidget::SLATE_BEGIN_ARGS(SWorldObjectRowWidget)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-160944"></a>

## SWorldObjectRowWidget::SLATE_END_ARGS

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SWorldObjectWidget.h, строка 16 · prototype

```
SWorldObjectRowWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-160945"></a>

## SWorldObjectRowWidget::~SWorldObjectRowWidget

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SWorldObjectWidget.h, строка 19 · prototype

```
SWorldObjectRowWidget::~SWorldObjectRowWidget()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-160946"></a>

## SWorldTraceFilteringWidget::Construct

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SWorldTraceFilteringWidget.cpp, строка 13 · function

```
void SWorldTraceFilteringWidget::Construct(const FArguments & InArgs)
```

AST · строки 13–63

```
15 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(FiltersContainerBox, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.0f, 0.0f, 4.0f, 2.0f)) [ SAssignNew(FiltersLabelBox, SVerticalBox) ] + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(FiltersWidgetBox, SVerticalBox) ] ] + SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 2.0f)) .AutoHeight() [ SNew(STextBlock) .TextStyle(FSourceFilterStyle::Get(), "SourceFilter.TextStyle") .Text(LOCTEXT("WorldsTreeviewLabel", "Worlds:")) ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(WorldListView, SListView<TSharedPtr<FWorldObject>>) .ListItemsSource(&WorldObjects) .OnGenerateRow_Lambda([this](TSharedPtr<FWorldObject> InItem, const TSharedRef<STableViewBase>& OwnerTable) -> TSharedRef<ITableRow> { return SNew(SWorldObjectRowWidget, OwnerTable, InItem, SessionFilterService); }) ] ]
56 Объявляет — TAttribute<bool> EnabledAttribute = TAttribute<bool>::Create([this]() -> bool { return SessionFilterService.IsValid() && !SessionFilterService->IsActionPending(); });
61 Вызывает FiltersContainerBox->SetEnabled(EnabledAttribute)
62 Вызывает WorldListView->SetEnabled(EnabledAttribute)
```

<a id="sym-160947"></a>

## SWorldTraceFilteringWidget::Construct::__anon3b5ffe960102

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SWorldTraceFilteringWidget.cpp, строка 50 · function

```
TSharedRef<ITableRow> SWorldTraceFilteringWidget::Construct::__anon3b5ffe960102(TSharedPtr<FWorldObject> InItem, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 50–52

```
49 Захват лямбды — [this]
51 Возвращает SNew(SWorldObjectRowWidget, OwnerTable, InItem, SessionFilterService)
```

<a id="sym-160948"></a>

## SWorldTraceFilteringWidget::Construct::__anon3b5ffe960202

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SWorldTraceFilteringWidget.cpp, строка 57 · function

```
bool SWorldTraceFilteringWidget::Construct::__anon3b5ffe960202()
```

Лямбда AST · строки 57–59

```
56 Захват лямбды — [this]
58 Возвращает SessionFilterService.IsValid() && !SessionFilterService->IsActionPending()
```

<a id="sym-160949"></a>

## SWorldTraceFilteringWidget::SetSessionFilterService

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SWorldTraceFilteringWidget.cpp, строка 65 · function

```
void SWorldTraceFilteringWidget::SetSessionFilterService(TSharedPtr<ISessionSourceFilterService> InSessionFilterService)
```

AST · строки 65–74

```
67 Если (SessionFilterService.IsValid())
69   Вызывает SessionFilterService->GetOnSessionStateChanged().RemoveAll(this)
71 Записывает в SessionFilterService значение InSessionFilterService
72 Вызывает SessionFilterService->GetOnSessionStateChanged().AddSP(this, &SWorldTraceFilteringWidget::RefreshWorldData)
73 Вызывает RefreshWorldData()
```

<a id="sym-160950"></a>

## SWorldTraceFilteringWidget::RefreshWorldData

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SWorldTraceFilteringWidget.cpp, строка 76 · function

```
void SWorldTraceFilteringWidget::RefreshWorldData()
```

AST · строки 76–112

```
78 Вызывает WorldObjects.Empty()
79 Вызывает SessionFilterService->GetWorldObjects(WorldObjects)
80 Вызывает WorldListView->RequestListRefresh()
82 Вызывает FiltersLabelBox->ClearChildren()
83 Вызывает FiltersWidgetBox->ClearChildren()
85 Объявляет — const TArray<TSharedPtr<IWorldTraceFilter>>& WorldFilters = SessionFilterService->GetWorldFilters();
86 Если (WorldFilters.Num())
88   Перебор — for (TSharedPtr<IWorldTraceFilter> WorldFilter : WorldFilters)
90     Операция — FiltersLabelBox->AddSlot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 4.f, 0.f, 8.f) [ SNew(STextBlock) .TextStyle(FSourceFilterStyle::Get(), "SourceFilter.TextStyle") .Text(FText::Format(LOCTEXT("WorldFilterLabel", "{0}:"), WorldFilter->GetDisplayText())) ] ]
104     Операция — FiltersWidgetBox->AddSlot() .AutoHeight() .Padding(0.f, 0.f, 0.f, 4.f) [ WorldFilter->GenerateWidget() ]
```

<a id="sym-160951"></a>

## SWorldTraceFilteringWidget::SWorldTraceFilteringWidget

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SWorldTraceFilteringWidget.h, строка 19 · function

```
SWorldTraceFilteringWidget::SWorldTraceFilteringWidget()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-160952"></a>

## SWorldTraceFilteringWidget::~SWorldTraceFilteringWidget

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SWorldTraceFilteringWidget.h, строка 21 · prototype

```
SWorldTraceFilteringWidget::~SWorldTraceFilteringWidget()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-160953"></a>

## SWorldTraceFilteringWidget::SLATE_BEGIN_ARGS

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SWorldTraceFilteringWidget.h, строка 23 · function

```
SWorldTraceFilteringWidget::SLATE_BEGIN_ARGS(SWorldTraceFilteringWidget)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-160954"></a>

## SWorldTraceFilteringWidget::SLATE_END_ARGS

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SWorldTraceFilteringWidget.h, строка 24 · prototype

```
SWorldTraceFilteringWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-160955"></a>

## SWorldTraceFilteringWidget::SetSessionFilterService

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SWorldTraceFilteringWidget.h, строка 27 · prototype

```
void SWorldTraceFilteringWidget::SetSessionFilterService(TSharedPtr<ISessionSourceFilterService> InSessionFilterService)
```

[Разбор связанной реализации](symbols-0161.md#sym-160949)

<a id="sym-160956"></a>

## SWorldTraceFilteringWidget::RefreshWorldData

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SWorldTraceFilteringWidget.h, строка 29 · prototype

```
void SWorldTraceFilteringWidget::RefreshWorldData()
```

[Разбор связанной реализации](symbols-0161.md#sym-160950)

<a id="sym-160957"></a>

## FSourceFilterService::GetFilterServiceForSession

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SourceFilterService.cpp, строка 11 · function

```
TSharedRef<ISessionSourceFilterService> FSourceFilterService::GetFilterServiceForSession(uint32 InHandle,TSharedRef<const TraceServices::IAnalysisSession> AnalysisSession)
```

AST · строки 11–16

```
13 Объявляет — TSharedPtr<ISessionSourceFilterService> NewService = nullptr;
14 Записывает в NewService значение MakeShareable(new FEditorSessionSourceFilterService())
15 Возвращает NewService->AsShared()
```

<a id="sym-160958"></a>

## FSourceFilterService::GetFilterServiceForSession

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SourceFilterService.h, строка 18 · prototype

```
TSharedRef<ISessionSourceFilterService> FSourceFilterService::GetFilterServiceForSession(uint32 InHandle,TSharedRef<const TraceServices::IAnalysisSession> AnalysisSession)
```

[Разбор связанной реализации](symbols-0161.md#sym-160957)

Комментарий исходника

```
Retrieves the ISessionSourceFilterService for the provided Trace Session Handle
```

<a id="sym-160959"></a>

## FSourceFilterStyle::Initialize

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SourceFilterStyle.cpp, строка 44 · function

```
void FSourceFilterStyle::Initialize()
```

AST · строки 44–172

```
47 Если ( StyleSet.IsValid() )
49   Завершает вызов без значения
52 Записывает в StyleSet значение MakeShareable(new FSlateStyleSet("SourceFilter") )
54 Вызывает StyleSet->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
55 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
57 Вызывает StyleSet->Set("SourceFilter.GroupBorder", new BOX_BRUSH("Common/GroupBorder", FMargin(4.0f / 16.0f)))
60 Записывает в NormalText значение FTextBlockStyle() .SetFont(DEFAULT_FONT("Regular", FCoreStyle::RegularTextSize)) .SetColorAndOpacity(FSlateColor::UseForeground()) .SetShadowOffset(FVector2D::ZeroVector) .SetShadowColorAndOpacity(FLinearColor::Black) .SetHighlightColor(FLinearColor(0.02f, 0.3f, 0.0f)) .SetHighlightShape(BOX_BRUSH("Common/TextBlockHighlightShape", FMargin(3.f / 8.f)))
69 Записывает в FSourceFilterStyle::FilterBrush значение new BOX_BRUSH("Common/FlatButton", 2.0f / 8.0f, FLinearColor(0.9f, 0.9f, 0.9f, 0.9f))
70 Вызывает StyleSet->Set("SourceFilter.FilterBrush", FSourceFilterStyle::FilterBrush)
72 Записывает в FSourceFilterStyle::FilterSetBrush значение new BOX_BRUSH("Common/FlatButton", 2.0f / 8.0f, FLinearColor(0.125f, 0.125f, 0.125f, 0.9f))
73 Вызывает StyleSet->Set("SourceFilter.FilterSetBrush", FSourceFilterStyle::FilterSetBrush)
75 Вызывает StyleSet->Set("ExpandableAreaBrush", new BOX_BRUSH("PropertyView/DetailCategoryTop", FMargin(4 / 16.0f, 8.0f / 16.0f, 4 / 16.0f, 4 / 16.0f)))
78 Объявляет — FButtonStyle Button = FButtonStyle() .SetNormal(BOX_BRUSH("Common/Button", FVector2D(32, 32), 8.0f / 32.0f)) .SetHovered(BOX_BRUSH("Common/Button_Hovered", FVector2D(32, 32), 8.0f / 32.0f)) .SetPressed(BOX_BRUSH("Common/Button_Pressed", FVector2D(32, 32), 8.0f / 32.0f)) .SetNormalPadding(FMargin(2, 2, 2, 2)) .SetPressedPadding(FMargin(2, 3, 2, 1));
85 Операция — struct ButtonColor { public: FName Name; FLinearColor Normal; FLinearColor Hovered; FLinearColor Pressed; ButtonColor(const FName& InName, const FLinearColor& Color) : Name(InName) { Normal = Color * 0.8f; Normal.A = Color.A; Hovered = Color * 1.0f; Hovered.A = Color.A; Pressed = Color * 0.6f; Pressed.A = Color.A; } }
105 Объявляет — TArray< ButtonColor > FlatButtons;
106 Вызывает FlatButtons.Add(ButtonColor("SourceFilter.Filter", FLinearColor(0.25f, 0.25f, 0.25f, 0.9f)))
108 Вызывает FlatButtons.Add(ButtonColor("SourceFilter.FilterSetOperation.NOT", FLinearColor(0.85f, 0.25f, 0.25f, 0.9f)))
109 Объявляет — ButtonColor ANDButtonColors("SourceFilter.FilterSetOperation.AND", FLinearColor(0.25f, 0.85f, 0.25f, 0.9f));
110 Вызывает FlatButtons.Add(ANDButtonColors)
111 Вызывает FlatButtons.Add(ButtonColor("SourceFilter.FilterSetOperation.OR", FLinearColor(0.25f, 0.25f, 0.85f, 0.9f)))
113 Вызывает FlatButtons.Add(ButtonColor("SourceFilter.FilterSet", FLinearColor(0.125f, 0.125f, 0.125f, 0.9f)))
115 Вызывает StyleSet->Set("WorldFilterToggleButton", FCheckBoxStyle() .SetCheckBoxType(ESlateCheckBoxType::ToggleButton) .SetUncheckedImage(BOX_BRUSH("Common/FlatButton", 4.0f / 16.0f, FLinearColor(1, 1, 1, 0.1f))) .SetUncheckedHoveredImage(BOX_BRUSH("Common/FlatButton", 4.0f / 16.0f, ANDButtonColors.Hovered)) .SetUncheckedPressedImage(BOX_BRUSH("Common/FlatButton", 4.0f / 16.0f, ANDButtonColors.Pressed)) .SetCheckedImage(BOX_BRUSH("Common/FlatButton", 4.0f / 16.0f, ANDButtonColors.Normal)) .SetCheckedHoveredImage(BOX_BRUSH("Common/FlatButton", 4.0f / 16.0f, ANDButtonColors.Hovered)) .SetCheckedPressedImage(BOX_BRUSH("Common/FlatButton", 4.0f / 16.0f, ANDButtonColors.Pressed)) )
125 Перебор — for (const ButtonColor& Entry : FlatButtons)
127   Вызывает StyleSet->Set(Entry.Name, FButtonStyle(Button) .SetNormal(BOX_BRUSH("Common/FlatButton", 2.0f / 8.0f, Entry.Normal)) .SetHovered(BOX_BRUSH("Common/FlatButton", 2.0f / 8.0f, Entry.Hovered)) .SetPressed(BOX_BRUSH("Common/FlatButton", 2.0f / 8.0f, Entry.Pressed)) )
134 Вызывает StyleSet->Set("SourceFilter.Splitter", FSplitterStyle() .SetHandleNormalBrush(FSlateColorBrush(FLinearColor(FColor(32, 32, 32)))) .SetHandleHighlightBrush(FSlateColorBrush(FLinearColor(FColor(96, 96, 96)))) )
139 Вызывает StyleSet->Set("ToggleButton", FButtonStyle(Button) .SetNormal(FSlateNoResource()) .SetHovered(BOX_BRUSH("Common/RoundedSelection_16x", 4.0f / 16.0f, FLinearColor(0.701f, 0.225f, 0.003f))) .SetPressed(BOX_BRUSH("Common/RoundedSelection_16x", 4.0f / 16.0f, FLinearColor(0.701f, 0.225f, 0.003f))) )
145 Объявляет — FComboButtonStyle ToolbarComboButton = FComboButtonStyle() .SetButtonStyle(StyleSet->GetWidgetStyle<FButtonStyle>("ToggleButton")) .SetDownArrowImage(IMAGE_BRUSH("Common/ShadowComboArrow", Icon8x8)) .SetMenuBorderBrush(BOX_BRUSH("Old/Menu_Background", FMargin(8.0f / 64.0f))) .SetMenuBorderPadding(FMargin(0.0f));
150 Вызывает StyleSet->Set("SourceFilter.ComboButton", ToolbarComboButton)
152 Вызывает StyleSet->Set("SourceFilter.ToolBarIcon", new IMAGE_BRUSH_SVG("Starship/AssetIcons/Character_64", Icon32x32))
153 Вызывает StyleSet->Set("SourceFilter.TabIcon", new IMAGE_BRUSH_SVG("Starship/AssetIcons/Character_16", Icon16x16))
155 Вызывает StyleSet->Set("SourceFilter.NewPreset", new IMAGE_BRUSH("Icons/icon_file_saveas_16px", Icon16x16))
156 Вызывает StyleSet->Set("SourceFilter.LoadPreset", new IMAGE_BRUSH("Icons/icon_file_open_16px", Icon16x16))
157 Вызывает StyleSet->Set("SourceFilter.SavePreset", new IMAGE_BRUSH_SVG("Starship/Common/SaveCurrent", Icon16x16))
160 Вызывает StyleSet->Set("SourceFilter.TextStyle", FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Bold", 9)) .SetColorAndOpacity(FLinearColor(1.0f, 1.0f, 1.0f, 0.9f)) .SetShadowOffset(FVector2D(1, 1)) .SetShadowColorAndOpacity(FLinearColor(0, 0, 0, 0.9f)))
166 Вызывает StyleSet->Set("SourceFilter.DragDrop.Border", new BOX_BRUSH("Old/Menu_Background", FMargin(8.0f / 64.0f)))
168 Вызывает StyleSet->Set("FontAwesome.9", REGULAR_ICON_FONT(9))
169 Вызывает StyleSet->Set("FontAwesome.12", REGULAR_ICON_FONT(12))
171 Вызывает FSlateStyleRegistry::RegisterSlateStyle( *StyleSet.Get() )
```

<a id="sym-160960"></a>

## FSourceFilterStyle::Initialize::ButtonColor::ButtonColor

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SourceFilterStyle.cpp, строка 93 · function

```
FSourceFilterStyle::Initialize::ButtonColor::ButtonColor(const FName & InName,const FLinearColor & Color)
```

AST · строки 93–101

```
93 Инициализирует — : Name(InName)
95 Записывает в Normal значение Color * 0.8f
96 Записывает в Normal.A значение Color.A
97 Записывает в Hovered значение Color * 1.0f
98 Записывает в Hovered.A значение Color.A
99 Записывает в Pressed значение Color * 0.6f
100 Записывает в Pressed.A значение Color.A
```

<a id="sym-160961"></a>

## FSourceFilterStyle::Shutdown

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SourceFilterStyle.cpp, строка 176 · function

```
void FSourceFilterStyle::Shutdown()
```

AST · строки 176–184

```
178 Если ( StyleSet.IsValid() )
180   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle( *StyleSet.Get() )
181   Вызывает ensure( StyleSet.IsUnique() )
182   Вызывает StyleSet.Reset()
```

<a id="sym-160962"></a>

## FSourceFilterStyle::Get

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SourceFilterStyle.cpp, строка 186 · function

```
const ISlateStyle & FSourceFilterStyle::Get()
```

Границы Ctags · строки 186–189

```
188 Возвращает *( StyleSet.Get() )
```

<a id="sym-160963"></a>

## FSourceFilterStyle::GetStyleSetName

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SourceFilterStyle.cpp, строка 191 · function

```
const FName & FSourceFilterStyle::GetStyleSetName()
```

Возвращает результат StyleSet->GetStyleSetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 191–194

```
193 Возвращает StyleSet->GetStyleSetName()
```

<a id="sym-160964"></a>

## FSourceFilterStyle::Initialize

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SourceFilterStyle.h, строка 13 · prototype

```
void FSourceFilterStyle::Initialize()
```

[Разбор связанной реализации](symbols-0161.md#sym-160959)

<a id="sym-160965"></a>

## FSourceFilterStyle::Shutdown

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SourceFilterStyle.h, строка 14 · prototype

```
void FSourceFilterStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0161.md#sym-160961)

<a id="sym-160966"></a>

## FSourceFilterStyle::Get

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SourceFilterStyle.h, строка 16 · prototype

```
const ISlateStyle & FSourceFilterStyle::Get()
```

[Разбор связанной реализации](symbols-0161.md#sym-160962)

<a id="sym-160967"></a>

## FSourceFilterStyle::GetStyleSetName

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SourceFilterStyle.h, строка 17 · prototype

```
const FName & FSourceFilterStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0161.md#sym-160963)

<a id="sym-160968"></a>

## FSourceFilterStyle::GetBrush

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SourceFilterStyle.h, строка 18 · function

```
const FSlateBrush * FSourceFilterStyle::GetBrush(FName PropertyName,const ANSICHAR * Specifier=NULL)
```

Возвращает результат StyleSet->GetBrush с аргументами PropertyName, Specifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает StyleSet->GetBrush(PropertyName, Specifier)
```

<a id="sym-160969"></a>

## IMPLEMENT_MODULE

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SourceFilteringEditorModule.cpp, строка 26 · prototype

```
IMPLEMENT_MODULE(FSourceFilteringEditorModule,SourceFilteringEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-160970"></a>

## FSourceFilteringCommands::FSourceFilteringCommands

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SourceFilteringEditorModule.cpp, строка 36 · function

```
FSourceFilteringCommands::FSourceFilteringCommands()
```

AST · строки 36–38

```
37 Инициализирует — : TCommands<FSourceFilteringCommands>("TraceSourceFiltering", LOCTEXT("TraceSourceFiltering", "Trace Source Filtering"), NAME_None, "SourceFilter")
38 Пустое тело функции.
```

<a id="sym-160971"></a>

## FSourceFilteringCommands::RegisterCommands

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SourceFilteringEditorModule.cpp, строка 40 · function

```
void FSourceFilteringCommands::RegisterCommands()
```

AST · строки 40–46

```
42 Вызывает UI_COMMAND( ToggleSourceFilteringVisibility, "Source Filters", "Opens the Trace Source Filtering tab, allows for filtering UWorld and AActor instances to not output Trace data", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-160972"></a>

## FSourceFilteringEditorModule::StartupModule

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SourceFilteringEditorModule.cpp, строка 52 · function

```
void FSourceFilteringEditorModule::StartupModule()
```

AST · строки 52–71

```
54 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/SourceFilteringEditor"))
56 Вызывает FSourceFilterStyle::Initialize()
57 Вызывает FSourceFilteringCommands::Register()
60 Вызывает FConfigContext::ReadIntoGConfig().Load(TEXT("TraceSourceFilters"), SourceFiltersIni)
62 Объявляет — IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
63 Объявляет — FOnRegisterMajorTabExtensions& TimingProfilerLayoutExtension = UnrealInsightsModule.OnRegisterMajorTabExtension(FInsightsManagerTabs::TimingProfilerTabId);
64 Вызывает TimingProfilerLayoutExtension.AddRaw(this, &FSourceFilteringEditorModule::RegisterLayoutExtensions)
66 Ветка препроцессора — #if WITH_EDITOR
67   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
68   Вызывает AssetRegistryModule.Get().OnInMemoryAssetDeleted().AddRaw(this, &FSourceFilteringEditorModule::HandleAssetDeleted)
69   Вызывает FEditorDelegates::OnAssetsPreDelete.AddRaw(this, &FSourceFilteringEditorModule::OnAssetsPendingDelete)
```

<a id="sym-160973"></a>

## FSourceFilteringEditorModule::ShutdownModule

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SourceFilteringEditorModule.cpp, строка 73 · function

```
void FSourceFilteringEditorModule::ShutdownModule()
```

Передаёт управление FSourceFilterStyle::Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает FSourceFilterStyle::Shutdown()
```

<a id="sym-160974"></a>

## FSourceFilteringEditorModule::ToggleSourceFilteringVisibility

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SourceFilteringEditorModule.cpp, строка 80 · function

```
void FSourceFilteringEditorModule::ToggleSourceFilteringVisibility()
```

AST · строки 80–91

```
82 Объявляет — TSharedPtr<SDockTab> SourceFilterTab = InsightsTabManager->FindExistingLiveTab(InsightsSourceFilteringTabName);
83 Если (SourceFilterTab.IsValid())
85   Вызывает SourceFilterTab->RequestCloseTab()
87 Иначе
89   Вызывает InsightsTabManager->TryInvokeTab(InsightsSourceFilteringTabName)
```

<a id="sym-160975"></a>

## FSourceFilteringEditorModule::IsSourceFilteringVisibile

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SourceFilteringEditorModule.cpp, строка 93 · function

```
bool FSourceFilteringEditorModule::IsSourceFilteringVisibile()
```

AST · строки 93–96

```
95 Возвращает bIsSourceFilterTabOpen
```

<a id="sym-160976"></a>

## FSourceFilteringEditorModule::RegisterLayoutExtensions

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SourceFilteringEditorModule.cpp, строка 98 · function

```
void FSourceFilteringEditorModule::RegisterLayoutExtensions(FInsightsMajorTabExtender & InOutExtender)
```

AST · строки 98–147

```
100 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/SourceFilteringEditor"))
101 Ветка препроцессора — #if WITH_EDITOR
102   Объявляет — FTabId ExtendedTabId(GameplayInsightsTabs::DocumentTab);
103   Ветка препроцессора — #else
104     Объявляет — FTabId ExtendedTabId(FTimingProfilerTabs::TimersID);
107 Записывает в InsightsTabManager значение InOutExtender.GetTabManager()
108 Объявляет — TSharedPtr<FUICommandList> CommandList = MakeShared<FUICommandList>();
109 Объявляет — const FSourceFilteringCommands& Commands = FSourceFilteringCommands::Get();
111 Вызывает CommandList->MapAction(Commands.ToggleSourceFilteringVisibility, FExecuteAction::CreateRaw(this, &FSourceFilteringEditorModule::ToggleSourceFilteringVisibility), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FSourceFilteringEditorModule::IsSourceFilteringVisibile))
116 Вызывает InOutExtender.GetMenuExtender()->AddToolBarExtension( "MainToolbar", EExtensionHook::First, CommandList, FToolBarExtensionDelegate::CreateLambda([](FToolBarBuilder& ToolBarBuilder) { ToolBarBuilder.AddToolBarButton(FSourceFilteringCommands::Get().ToggleSourceFilteringVisibility, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FSourceFilterStyle::GetStyleSetName(), "SourceFilter.ToolBarIcon")); }))
124 Вызывает InOutExtender.GetLayoutExtender().ExtendLayout(ExtendedTabId, ELayoutExtensionPosition::Before, FTabManager::FTab(InsightsSourceFilteringTabName, ETabState::ClosedTab))
126 Объявляет — TSharedRef<FWorkspaceItem> Category = InOutExtender.GetTabManager()->AddLocalWorkspaceMenuCategory(NSLOCTEXT("FInsightsSourceFilteringModule", "SourceFilteringGroupName", "Filtering"));
128 Объявляет — FMinorTabConfig& MinorTabConfig = InOutExtender.AddMinorTabConfig();
129 Записывает в MinorTabConfig.TabId значение InsightsSourceFilteringTabName
130 Записывает в MinorTabConfig.TabLabel значение LOCTEXT("SourceFilteringTab", "Trace Source Filtering")
131 Записывает в MinorTabConfig.TabTooltip значение LOCTEXT("SourceFilteringTabTooltip", "Opens the Trace Source Filtering tab, allows for filtering UWorld and AActor instances to not output Trace data")
132 Записывает в MinorTabConfig.TabIcon значение FSlateIcon(FSourceFilterStyle::GetStyleSetName(), "SourceFilter.TabIcon")
133 Записывает в MinorTabConfig.WorkspaceGroup значение Category
134 Записывает в MinorTabConfig.OnSpawnTab значение FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs& Args) { bIsSourceFilterTabOpen = true; const TSharedRef<SDockTab> SourceFilterTab = SNew(SDockTab) .TabRole(ETabRole::PanelTab) .OnTabClosed_Lambda([this](TSharedRef<SDockTab>){ bIsSourceFilterTabOpen = false; }); TSharedRef<STraceSourceFilteringWidget> Window = SNew(STraceSourceFilteringWidget); SourceFilterTab->SetContent(Window); return SourceFilterTab; })
```

<a id="sym-160977"></a>

## FSourceFilteringEditorModule::RegisterLayoutExtensions::__anon249127060102

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SourceFilteringEditorModule.cpp, строка 118 · function

```
FSourceFilteringEditorModule::RegisterLayoutExtensions::__anon249127060102(FToolBarBuilder& ToolBarBuilder)
```

Лямбда AST · строки 118–122

```
117 Захват лямбды — []
119 Вызывает ToolBarBuilder.AddToolBarButton(FSourceFilteringCommands::Get().ToggleSourceFilteringVisibility, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FSourceFilterStyle::GetStyleSetName(), "SourceFilter.ToolBarIcon"))
```

<a id="sym-160978"></a>

## FSourceFilteringEditorModule::RegisterLayoutExtensions::__anon249127060202

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SourceFilteringEditorModule.cpp, строка 135 · function

```
FSourceFilteringEditorModule::RegisterLayoutExtensions::__anon249127060202(const FSpawnTabArgs& Args)
```

Лямбда AST · строки 135–146

```
134 Захват лямбды — [this]
136 Записывает в bIsSourceFilterTabOpen значение true
138 Объявляет — const TSharedRef<SDockTab> SourceFilterTab = SNew(SDockTab) .TabRole(ETabRole::PanelTab) .OnTabClosed_Lambda([this](TSharedRef<SDockTab>){ bIsSourceFilterTabOpen = false; });
142 Объявляет — TSharedRef<STraceSourceFilteringWidget> Window = SNew(STraceSourceFilteringWidget);
143 Вызывает SourceFilterTab->SetContent(Window)
145 Возвращает SourceFilterTab
```

<a id="sym-160979"></a>

## FSourceFilteringEditorModule::RegisterLayoutExtensions::__anon249127060202::__anon249127060302

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SourceFilteringEditorModule.cpp, строка 140 · function

```
FSourceFilteringEditorModule::RegisterLayoutExtensions::__anon249127060202::__anon249127060302(TSharedRef<SDockTab>)
```

Лямбда AST · строки 140–140

```
140 Захват лямбды — [this]
140 Записывает в bIsSourceFilterTabOpen значение false
```

<a id="sym-160980"></a>

## FSourceFilteringEditorModule::HandleAssetDeleted

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SourceFilteringEditorModule.cpp, строка 150 · function

```
void FSourceFilteringEditorModule::HandleAssetDeleted(UObject * DeletedObject)
```

AST · строки 150–157

```
153 Вызывает PendingDeletions.RemoveAll([&DeletedObject](FPendingFilterDeletion& PendingDelete) { return PendingDelete.ToDeleteFilterClassObject == DeletedObject; })
```

<a id="sym-160981"></a>

## FSourceFilteringEditorModule::HandleAssetDeleted::__anon249127060402

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SourceFilteringEditorModule.cpp, строка 154 · function

```
FSourceFilteringEditorModule::HandleAssetDeleted::__anon249127060402(FPendingFilterDeletion& PendingDelete)
```

Лямбда AST · строки 154–156

```
153 Захват лямбды — [&DeletedObject]
155 Возвращает PendingDelete.ToDeleteFilterClassObject == DeletedObject
```

<a id="sym-160982"></a>

## FSourceFilteringEditorModule::OnAssetsPendingDelete

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SourceFilteringEditorModule.cpp, строка 159 · function

```
void FSourceFilteringEditorModule::OnAssetsPendingDelete(TArray<UObject * > const & ObjectsForDelete)
```

AST · строки 159–207

```
161 Объявляет — USourceFilterCollection* FilterCollection = FTraceSourceFiltering::Get().GetFilterCollection();
163 Если (FilterCollection)
165   Объявляет — TArray<TObjectPtr<UDataSourceFilter>> Filters;
166   Вызывает FilterCollection->GetFlatFilters(Filters)
167   Перебор — for (UDataSourceFilter* Filter : Filters)
170     Объявляет — UObject* const* DeletedClassObjectPtr = ObjectsForDelete.FindByPredicate([Filter](UObject* Obj) -> bool { if (UBlueprint* Blueprint = Cast<UBlueprint>(Obj)) { return Blueprint->GeneratedClass.Get() == Filter->GetClass(); } return false; });
181     Если (DeletedClassObjectPtr)
183       Объявляет — UEmptySourceFilter* EmptyFilter = NewObject<UEmptySourceFilter>(FilterCollection);
184       Записывает в EmptyFilter->MissingClassName значение Filter->GetClass()->GetName()
186       Вызывает PendingDeletions.Add({ Filter, EmptyFilter, *DeletedClassObjectPtr })
188       Вызывает FilterCollection->ReplaceFilter(Filter, EmptyFilter)
192   Если (PendingDeletions.Num())
195     Вызывает GEditor->GetTimerManager()->SetTimerForNextTick([FilterCollection, this]() { for (FPendingFilterDeletion& PendingDeletion : PendingDeletions) { FilterCollection->ReplaceFilter(PendingDeletion.ReplacementFilter, PendingDeletion.FilterWithDeletedClass); } PendingDeletions.Empty(); })
```

<a id="sym-160983"></a>

## FSourceFilteringEditorModule::OnAssetsPendingDelete::__anon249127060502

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SourceFilteringEditorModule.cpp, строка 171 · function

```
bool FSourceFilteringEditorModule::OnAssetsPendingDelete::__anon249127060502(UObject* Obj)
```

Лямбда AST · строки 171–178

```
170 Захват лямбды — [Filter]
172 Если (UBlueprint* Blueprint = Cast<UBlueprint>(Obj))
174   Возвращает Blueprint->GeneratedClass.Get() == Filter->GetClass()
177 Возвращает false
```

<a id="sym-160984"></a>

## FSourceFilteringEditorModule::OnAssetsPendingDelete::__anon249127060602

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SourceFilteringEditorModule.cpp, строка 196 · function

```
FSourceFilteringEditorModule::OnAssetsPendingDelete::__anon249127060602()
```

Лямбда AST · строки 196–202

```
195 Захват лямбды — [FilterCollection, this]
197 Перебор — for (FPendingFilterDeletion& PendingDeletion : PendingDeletions)
199   Вызывает FilterCollection->ReplaceFilter(PendingDeletion.ReplacementFilter, PendingDeletion.FilterWithDeletedClass)
201 Вызывает PendingDeletions.Empty()
```

<a id="sym-160985"></a>

## FSourceFilteringEditorModule::StartupModule

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SourceFilteringEditorModule.h, строка 16 · prototype

```
void FSourceFilteringEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0161.md#sym-160972)

<a id="sym-160986"></a>

## FSourceFilteringEditorModule::ShutdownModule

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SourceFilteringEditorModule.h, строка 17 · prototype

```
void FSourceFilteringEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0161.md#sym-160973)

<a id="sym-160987"></a>

## FSourceFilteringEditorModule::RegisterLayoutExtensions

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SourceFilteringEditorModule.h, строка 22 · prototype

```
void FSourceFilteringEditorModule::RegisterLayoutExtensions(FInsightsMajorTabExtender & InOutExtender)
```

[Разбор связанной реализации](symbols-0161.md#sym-160976)

<a id="sym-160988"></a>

## FSourceFilteringEditorModule::ToggleSourceFilteringVisibility

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SourceFilteringEditorModule.h, строка 24 · prototype

```
void FSourceFilteringEditorModule::ToggleSourceFilteringVisibility()
```

[Разбор связанной реализации](symbols-0161.md#sym-160974)

<a id="sym-160989"></a>

## FSourceFilteringEditorModule::IsSourceFilteringVisibile

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SourceFilteringEditorModule.h, строка 25 · prototype

```
bool FSourceFilteringEditorModule::IsSourceFilteringVisibile()
```

[Разбор связанной реализации](symbols-0161.md#sym-160975)

<a id="sym-160990"></a>

## FSourceFilteringEditorModule::HandleAssetDeleted

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SourceFilteringEditorModule.h, строка 41 · prototype

```
void FSourceFilteringEditorModule::HandleAssetDeleted(UObject * DeletedObject)
```

[Разбор связанной реализации](symbols-0161.md#sym-160980)

Комментарий исходника

```
Callbacks to handle blueprint source filter class deletion
```

<a id="sym-160991"></a>

## FSourceFilteringEditorModule::OnAssetsPendingDelete

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/SourceFilteringEditorModule.h, строка 42 · prototype

```
void FSourceFilteringEditorModule::OnAssetsPendingDelete(TArray<UObject * > const & ObjectsForDelete)
```

[Разбор связанной реализации](symbols-0161.md#sym-160982)

<a id="sym-160992"></a>

## FTreeViewDataBuilder::AddFilterObject

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/TreeViewBuilder.cpp, строка 6 · function

```
void FTreeViewDataBuilder::AddFilterObject(TSharedRef<IFilterObject> FilterObject)
```

AST · строки 6–10

```
8 Вызывает FilterObjects.Add(FilterObject)
9 Вызывает FlatFilterObjects.Add(FilterObject)
```

<a id="sym-160993"></a>

## FTreeViewDataBuilder::AddChildFilterObject

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/TreeViewBuilder.cpp, строка 12 · function

```
void FTreeViewDataBuilder::AddChildFilterObject(TArray<TSharedPtr<IFilterObject>> InFilterObjects,TSharedRef<IFilterObject> ParentObject)
```

AST · строки 12–20

```
14 Перебор — for (TSharedPtr<IFilterObject> ChildFilter: InFilterObjects)
16   Вызывает FlatFilterObjects.Add(ChildFilter)
19 Вызывает ParentToChildren.FindOrAdd(ParentObject).Append(InFilterObjects)
```

<a id="sym-160994"></a>

## FTreeViewDataBuilder::FTreeViewDataBuilder

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/TreeViewBuilder.h, строка 12 · function

```
FTreeViewDataBuilder::FTreeViewDataBuilder(TArray<TSharedPtr<IFilterObject>> & InFilterObjects,TMap<TSharedPtr<IFilterObject>,TArray<TSharedPtr<IFilterObject>>> & InParentToChildren,TArray<TSharedPtr<IFilterObject>> & InFlatFilterObjects)
```

AST · строки 12–12

```
12 Инициализирует — : FilterObjects(InFilterObjects), ParentToChildren(InParentToChildren), FlatFilterObjects(InFlatFilterObjects)
12 Пустое тело функции.
```

<a id="sym-160995"></a>

## FTreeViewDataBuilder::AddFilterObject

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/TreeViewBuilder.h, строка 15 · prototype

```
void FTreeViewDataBuilder::AddFilterObject(TSharedRef<IFilterObject> FilterObject)
```

[Разбор связанной реализации](symbols-0161.md#sym-160992)

Комментарий исходника

```
Add a root-level filter
```

<a id="sym-160996"></a>

## FTreeViewDataBuilder::AddChildFilterObject

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/TreeViewBuilder.h, строка 17 · prototype

```
void FTreeViewDataBuilder::AddChildFilterObject(TArray<TSharedPtr<IFilterObject>> FilterObjects,TSharedRef<IFilterObject> ParentObject)
```

[Разбор связанной реализации](symbols-0161.md#sym-160993)

Комментарий исходника

```
Add a set of child-filters for a, previously added, parent filter
```

<a id="sym-160997"></a>

## FWorldTypeTraceFilter::FWorldTypeTraceFilter

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/WorldFilters.cpp, строка 19 · function

```
FWorldTypeTraceFilter::FWorldTypeTraceFilter(const TFunction<void (uint8,bool)> & InOnSetWorldTypeFilterState,const TFunction<bool (uint8)> & InOnGetWorldTypeFilterState)
```

AST · строки 19–36

```
19 Инициализирует — : OnSetWorldTypeFilterState(InOnSetWorldTypeFilterState), OnGetWorldTypeFilterState(InOnGetWorldTypeFilterState)
21 Записывает в WorldTypeFilterName значение LOCTEXT("WorldTypeFilterName", "By World Type")
22 Вызывает WorldTypeFilterValues.Add(TPair<FText, TArray<uint8>>(LOCTEXT("EditorWorldFilterName", "Editor"), TArray<uint8>({ 2 /*EWorldType::Editor*/, 4 /*EWorldType::EditorPreview*/ })))
23 Вызывает WorldTypeFilterValues.Add(TPair<FText, TArray<uint8>>(LOCTEXT("PIEWorldFilterName", "PIE"), TArray<uint8>({ 3 /*EWorldType::PIE*/ })))
24 Вызывает WorldTypeFilterValues.Add(TPair<FText, TArray<uint8>>(LOCTEXT("GameWorldFilterName", "Game"), TArray<uint8>({ 1 /*EWorldType::Game*/, 5 /*EWorldType::GamePreview*/, 6 /*EWorldType::GameRPC*/ })))
26 Ветка препроцессора — #if WITH_ENGINE
27   Операция — static_assert((uint8)EWorldType::Editor == 2, "EWorldType and WorldTypeFilterValues must be kept in sync");
28   Операция — static_assert((uint8)EWorldType::EditorPreview == 4, "EWorldType and WorldTypeFilterValues must be kept in sync");
29   Операция — static_assert((uint8)EWorldType::PIE == 3, "EWorldType and WorldTypeFilterValues must be kept in sync");
30   Операция — static_assert((uint8)EWorldType::Game == 1, "EWorldType and WorldTypeFilterValues must be kept in sync");
31   Операция — static_assert((uint8)EWorldType::GamePreview == 5, "EWorldType and WorldTypeFilterValues must be kept in sync");
32   Операция — static_assert((uint8)EWorldType::GameRPC == 6, "EWorldType and WorldTypeFilterValues must be kept in sync");
35 Вызывает LoadSettings()
```

<a id="sym-160998"></a>

## FWorldTypeTraceFilter::GetDisplayText

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/WorldFilters.cpp, строка 38 · function

```
FText FWorldTypeTraceFilter::GetDisplayText()
```

Возвращает результат LOCTEXT с аргументами "WorldTypeTraceFilterLabel", "Filter by World Type". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает LOCTEXT("WorldTypeTraceFilterLabel", "Filter by World Type")
```

<a id="sym-160999"></a>

## FWorldTypeTraceFilter::GetToolTipText

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/WorldFilters.cpp, строка 43 · function

```
FText FWorldTypeTraceFilter::GetToolTipText()
```

AST · строки 43–46

```
45 Возвращает LOCTEXT("WorldTypeTraceFilterToolTip", "Marks World's on the analyis session as Traceable if it is of (any) specified World Type(s)")
```

<a id="sym-161000"></a>

## FWorldTypeTraceFilter::GenerateWidget

Plugins/Developer/TraceSourceFiltering/Source/SourceFilteringEditor/Private/WorldFilters.cpp, строка 48 · function

```
TSharedRef<SWidget> FWorldTypeTraceFilter::GenerateWidget()
```

AST · строки 48–84

```
50 Объявляет — TSharedPtr<SHorizontalBox> ToggleButtonBox = SNew(SHorizontalBox);
52 Перебор — for (const TPair<FText, TArray<uint8>>& TypePair : WorldTypeFilterValues)
54   Операция — ToggleButtonBox->AddSlot() .AutoWidth() .Padding(0, 0, 2.f, 0.f) [ SNew(SCheckBox) .Style(FSourceFilterStyle::Get(), "WorldFilterToggleButton") .IsChecked_Lambda([this, TypePair]() -> ECheckBoxState { return OnGetWorldTypeFilterState(TypePair.Value[0]) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .Padding(4.f) .OnCheckStateChanged_Lambda([this, TypePair](ECheckBoxState State) { const bool bNewState = State == ECheckBoxState::Checked; for (const uint8& Type : TypePair.Value) { OnSetWorldTypeFilterState(Type, bNewState); } SaveSettings(); }) [ SNew(STextBlock) .TextStyle(FSourceFilterStyle::Get(), "SourceFilter.TextStyle") .Text(TypePair.Key) ] ]
83 Возвращает ToggleButtonBox.ToSharedRef()
```

