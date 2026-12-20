# Записи 190001–191000

[По модулям](README.md) · [Предыдущий том](symbols-0190.md) · [Следующий том](symbols-0192.md)

<a id="sym-190001"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::Sort

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 397 · function

```
void AssetPreviewWidget::SAssetsPreviewWidget::Sort(TArray<IAssetTreeItemPtr> & InItems) const
```

AST · строки 397–404

```
399 Если ( const TSharedRef<IAssetPreviewColumn>* ColumnPtr = Columns.Find( SortingColumn ) )
401   Объявляет — const TSharedRef<IAssetPreviewColumn>& Column = *ColumnPtr;
402   Вызывает Column->SortItems( InItems, SortingMode )
```

<a id="sym-190002"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::GetItemPath

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 406 · function

```
FString AssetPreviewWidget::SAssetsPreviewWidget::GetItemPath(const TWeakObjectPtr<UObject> & Asset) const
```

AST · строки 406–430

```
408 Объявляет — FString AssetSubPath = Asset->GetPathName();
411 Если ( IInterface_AssetUserData* AssetUserDataInterface = Cast< IInterface_AssetUserData >( Asset.Get() ) )
413   Если (UDataprepConsumerUserData* DataprepContentUserData = AssetUserDataInterface->GetAssetUserData< UDataprepConsumerUserData >())
415     Объявляет — FString RelativeOutput = DataprepContentUserData->GetMarker(UDataprepContentConsumer::RelativeOutput);
416     Если (!RelativeOutput.IsEmpty() && !SubstitutePath.IsEmpty())
418       Записывает в AssetSubPath значение FPaths::GetCleanFilename(AssetSubPath)
419       Возвращает SubstitutePath / RelativeOutput / AssetSubPath
424 Если ( AssetSubPath.RemoveFromStart( PathPrefixToRemove ) && !SubstitutePath.IsEmpty() )
426   Записывает в AssetSubPath значение SubstitutePath / AssetSubPath
429 Возвращает AssetSubPath
```

<a id="sym-190003"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::GetItemsName

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 432 · function

```
TArray<FString> AssetPreviewWidget::SAssetsPreviewWidget::GetItemsName(const TWeakObjectPtr<UObject> & Asset) const
```

AST · строки 432–437

```
434 Объявляет — TArray<FString> ItemsName;
435 Вызывает GetItemPath( Asset ).ParseIntoArray( ItemsName, TEXT("/"), true )
436 Возвращает ItemsName
```

<a id="sym-190004"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::MakeRowWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 439 · function

```
TSharedRef<ITableRow> AssetPreviewWidget::SAssetsPreviewWidget::MakeRowWidget(IAssetTreeItemPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 439–442

```
441 Возвращает SNew( SAssetPreviewTableRow, OwnerTable, InItem, SharedThis(this) )
```

<a id="sym-190005"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::OnGetChildren

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 444 · function

```
void AssetPreviewWidget::SAssetsPreviewWidget::OnGetChildren(IAssetTreeItemPtr InParent,TArray<IAssetTreeItemPtr> & OutChildren) const
```

AST · строки 444–465

```
446 Если ( InParent->IsFolder() )
448   Объявляет — FAssetTreeFolderItem& FolderItem = static_cast<FAssetTreeFolderItem&>( *InParent.Get() );
449   Вызывает OutChildren.Reserve( FolderItem.Folders.Num() + FolderItem.Assets.Num() )
451   Вызывает Sort( FolderItem.Folders )
453   Перебор — for ( IAssetTreeItemPtr& Folder : FolderItem.Folders )
455     Вызывает OutChildren.Add( Folder )
458   Вызывает Sort( FolderItem.Assets )
460   Перебор — for ( IAssetTreeItemPtr& Asset : FolderItem.Assets )
462     Вызывает OutChildren.Add( Asset )
```

<a id="sym-190006"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::OnSearchBoxChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 467 · function

```
void AssetPreviewWidget::SAssetsPreviewWidget::OnSearchBoxChanged(const FText & InSearchText)
```

AST · строки 467–473

```
469 Записывает в FilterText значение InSearchText
470 Вызывает FilterStrings.Reset()
471 Вызывает FilterText.ToString().ParseIntoArray( FilterStrings, TEXT(" "))
472 Вызывает Refresh()
```

<a id="sym-190007"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::OnSearchBoxCommitted

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 475 · function

```
void AssetPreviewWidget::SAssetsPreviewWidget::OnSearchBoxCommitted(const FText & InSearchText,ETextCommit::Type CommitInfo)
```

AST · строки 475–481

```
477 Записывает в FilterText значение InSearchText
478 Вызывает FilterStrings.Empty()
479 Вызывает FilterText.ToString().ParseIntoArray( FilterStrings, TEXT(" ") )
480 Вызывает Refresh()
```

<a id="sym-190008"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::OnGetHighlightText

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 483 · function

```
FText AssetPreviewWidget::SAssetsPreviewWidget::OnGetHighlightText() const
```

AST · строки 483–486

```
485 Возвращает FilterText
```

<a id="sym-190009"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::GetColumn

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 488 · function

```
TSharedPtr<IAssetPreviewColumn> AssetPreviewWidget::SAssetsPreviewWidget::GetColumn(FName ColumnID) const
```

AST · строки 488–496

```
490 Если ( const TSharedRef<IAssetPreviewColumn>* Column = Columns.Find(ColumnID))
492   Возвращает *Column
495 Возвращает {}
```

<a id="sym-190010"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::AddColumn

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 498 · function

```
void AssetPreviewWidget::SAssetsPreviewWidget::AddColumn(TSharedRef<IAssetPreviewColumn> Column)
```

AST · строки 498–504

```
500 Если ( !Columns.Contains( Column->GetColumnID() ) )
502   Вызывает PendingColumnsToAdd.Add( Column )
```

<a id="sym-190011"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::RemoveColumn

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 506 · function

```
void AssetPreviewWidget::SAssetsPreviewWidget::RemoveColumn(FName ColumnID)
```

AST · строки 506–512

```
508 Если ( Columns.Contains( ColumnID ) )
510   Вызывает PendingColumnsToRemove.Add( ColumnID )
```

<a id="sym-190012"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::OnSetExpansionRecursive

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 514 · function

```
void AssetPreviewWidget::SAssetsPreviewWidget::OnSetExpansionRecursive(IAssetTreeItemPtr InTreeNode,bool bInIsItemExpanded)
```

AST · строки 514–525

```
516 Если ( InTreeNode.IsValid() && InTreeNode->IsFolder() )
518   Вызывает TreeView->SetItemExpansion( InTreeNode, bInIsItemExpanded )
519   Объявляет — FAssetTreeFolderItem& Folder = static_cast<FAssetTreeFolderItem&>( *InTreeNode.Get() );
520   Перебор — for ( const IAssetTreeItemPtr& SubFolder : Folder.Folders )
522     Вызывает OnSetExpansionRecursive( SubFolder, bInIsItemExpanded )
```

<a id="sym-190013"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::OnContextMenuOpeningInternal

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 527 · function

```
TSharedPtr<SWidget> AssetPreviewWidget::SAssetsPreviewWidget::OnContextMenuOpeningInternal()
```

AST · строки 527–537

```
529 Объявляет — TSet< UObject* > Selection = GetSelectedAssets();
531 Если ( Selection.Num() > 0 && OnContextMenu().IsBound() )
533   Возвращает OnContextMenu().Execute( Selection )
536 Возвращает nullptr
```

<a id="sym-190014"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::OnSelectionChangedInternal

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 539 · function

```
void AssetPreviewWidget::SAssetsPreviewWidget::OnSelectionChangedInternal(IAssetTreeItemPtr ItemSelected,ESelectInfo::Type SelectionType)
```

AST · строки 539–550

```
541 Если ( SelectionType != ESelectInfo::Direct )
543   Объявляет — TSet< UObject* > Selection = GetSelectedAssets();
545   Если ( Selection.Num() > 0 )
547     Вызывает OnSelectionChanged().Broadcast( Selection )
```

<a id="sym-190015"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::GetColumnSortMode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 552 · function

```
EColumnSortMode::Type AssetPreviewWidget::SAssetsPreviewWidget::GetColumnSortMode(const FName ColumnId) const
```

AST · строки 552–560

```
554 Если ( SortingColumn == ColumnId )
556   Возвращает SortingMode
559 Возвращает EColumnSortMode::None
```

<a id="sym-190016"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::OnColumnSortModeChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 562 · function

```
void AssetPreviewWidget::SAssetsPreviewWidget::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 562–570

```
564 Если ( SortPriority == EColumnSortPriority::Primary )
566   Записывает в SortingColumn значение ColumnId
567   Записывает в SortingMode значение InSortMode
568   Вызывает RequestSort()
```

<a id="sym-190017"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::SetupColumns

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 572 · function

```
void AssetPreviewWidget::SAssetsPreviewWidget::SetupColumns()
```

AST · строки 572–591

```
574 Объявляет — SHeaderRow* HeaderRowPtr = HeaderRow.Get();
575 Вызывает check( HeaderRowPtr )
577 Вызывает Columns.Add( AssetPreviewWidget::FAssetPreviewDefaultColumn::ColumnID, MakeShared<AssetPreviewWidget::FAssetPreviewDefaultColumn>() )
579 Записывает в SortingColumn значение AssetPreviewWidget::FAssetPreviewDefaultColumn::ColumnID
580 Записывает в SortingMode значение EColumnSortMode::Ascending
582 Объявляет — TSharedRef<SAssetsPreviewWidget> AssetPreviewWidget = StaticCastSharedRef<SAssetsPreviewWidget>( AsShared() );
583 Перебор — for (const TPair<FName,TSharedRef<IAssetPreviewColumn>>& Pair : Columns )
585   Вызывает HeaderRowPtr->AddColumn( Pair.Value->ConstructHeaderRowColumn( AssetPreviewWidget ) .SortMode(this, &SAssetsPreviewWidget::GetColumnSortMode, AssetPreviewWidget::FAssetPreviewDefaultColumn::ColumnID) .OnSort(this, &SAssetsPreviewWidget::OnColumnSortModeChanged) )
```

<a id="sym-190018"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::UpdateColumns

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 593 · function

```
void AssetPreviewWidget::SAssetsPreviewWidget::UpdateColumns()
```

AST · строки 593–680

```
595 Объявляет — SHeaderRow* HeaderRowPtr = HeaderRow.Get();
596 Вызывает check( HeaderRowPtr )
598 Если ( PendingColumnsToRemove.Num() > 0 )
600   Перебор — for ( const FName& ColumnToRemove : PendingColumnsToRemove )
602     Вызывает HeaderRowPtr->RemoveColumn( ColumnToRemove )
603     Вызывает Columns.Remove( ColumnToRemove )
605   Вызывает PendingColumnsToRemove.Empty()
608 Если ( PendingColumnsToAdd.Num() > 0 )
610   Вызывает PendingColumnsToAdd.StableSort([](const TSharedRef<IAssetPreviewColumn>& First, const TSharedRef<IAssetPreviewColumn>& Second) -> bool { return First->GetCulumnPositionPriorityIndex() >= Second->GetCulumnPositionPriorityIndex(); })
615   Объявляет — TSharedRef<SAssetsPreviewWidget> AssetPreviewWidget = StaticCastSharedRef<SAssetsPreviewWidget>( AsShared() );
617   Объявляет — int32 CurrentElementToAddIndex = 0;
618   Объявляет — int32 CurrentPriority = PendingColumnsToAdd[CurrentElementToAddIndex]->GetCulumnPositionPriorityIndex();
619   Объявляет — int32 CurrentColumnIndex = 0;
620   Объявляет — TArray<int32> InsertionIndex;
621   Вызывает InsertionIndex.Reserve( PendingColumnsToAdd.Num() )
624   Перебор — for (const TPair<FName, TSharedRef<IAssetPreviewColumn>>& Pair : Columns)
626     Цикл с условием — while ( Pair.Value->GetCulumnPositionPriorityIndex() < CurrentPriority )
628       Вызывает InsertionIndex.Add( CurrentElementToAddIndex + CurrentColumnIndex )
629       Операция — ++CurrentElementToAddIndex
630       Если ( CurrentElementToAddIndex == PendingColumnsToAdd.Num() )
632         Выходит из ближайшего цикла или switch — break;
635       Записывает в CurrentPriority значение PendingColumnsToAdd[CurrentElementToAddIndex]->GetCulumnPositionPriorityIndex()
638     Если ( CurrentElementToAddIndex == PendingColumnsToAdd.Num() )
640       Выходит из ближайшего цикла или switch — break;
643     Операция — ++CurrentColumnIndex
646   Вызывает Columns.Reserve( PendingColumnsToAdd.Num() )
647   Перебор — for ( TSharedRef<IAssetPreviewColumn>& NewColumn : PendingColumnsToAdd )
649     Вызывает Columns.Add( NewColumn->GetColumnID(), NewColumn )
652   Цикл — for (int32 Index = 0; Index < InsertionIndex.Num(); ++Index)
654     Вызывает HeaderRowPtr->InsertColumn( PendingColumnsToAdd[Index]->ConstructHeaderRowColumn( AssetPreviewWidget ) .SortMode( this, &SAssetsPreviewWidget::GetColumnSortMode, PendingColumnsToAdd[CurrentElementToAddIndex]->GetColumnID() ) .OnSort( this, &SAssetsPreviewWidget::OnColumnSortModeChanged ) , InsertionIndex[Index] )
662   Цикл с условием — while (CurrentElementToAddIndex < PendingColumnsToAdd.Num())
664     Вызывает HeaderRowPtr->AddColumn( PendingColumnsToAdd[CurrentElementToAddIndex]->ConstructHeaderRowColumn( AssetPreviewWidget ) .SortMode( this, &SAssetsPreviewWidget::GetColumnSortMode, PendingColumnsToAdd[CurrentElementToAddIndex]->GetColumnID() ) .OnSort( this, &SAssetsPreviewWidget::OnColumnSortModeChanged ) )
669     Операция — ++CurrentElementToAddIndex
672   Вызывает PendingColumnsToAdd.Empty()
674   Вызывает Columns.ValueSort([](const TSharedRef<IAssetPreviewColumn>& First, const TSharedRef<IAssetPreviewColumn>& Second) -> bool { return First->GetCulumnPositionPriorityIndex() >= Second->GetCulumnPositionPriorityIndex(); } )
```

<a id="sym-190019"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::UpdateColumns::__anon34be64810302

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 611 · function

```
bool AssetPreviewWidget::SAssetsPreviewWidget::UpdateColumns::__anon34be64810302(const TSharedRef<IAssetPreviewColumn>& First, const TSharedRef<IAssetPreviewColumn>& Second)
```

Лямбда AST · строки 611–613

```
610 Захват лямбды — []
612 Возвращает First->GetCulumnPositionPriorityIndex() >= Second->GetCulumnPositionPriorityIndex()
```

<a id="sym-190020"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::UpdateColumns::__anon34be64810402

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 675 · function

```
bool AssetPreviewWidget::SAssetsPreviewWidget::UpdateColumns::__anon34be64810402(const TSharedRef<IAssetPreviewColumn>& First, const TSharedRef<IAssetPreviewColumn>& Second)
```

Лямбда AST · строки 675–677

```
674 Захват лямбды — []
676 Возвращает First->GetCulumnPositionPriorityIndex() >= Second->GetCulumnPositionPriorityIndex()
```

<a id="sym-190021"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::Refresh

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 682 · function

```
void AssetPreviewWidget::SAssetsPreviewWidget::Refresh()
```

Выполняет присваивание bRequestedRefresh из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 682–685

```
684 Записывает в bRequestedRefresh значение true
```

<a id="sym-190022"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::FindOrCreateParentsItem

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 687 · function

```
FAssetTreeFolderItemPtr AssetPreviewWidget::SAssetsPreviewWidget::FindOrCreateParentsItem(const TArrayView<FString> & ParentNames)
```

AST · строки 687–734

```
689 Если ( ParentNames.Num() > 0 )
691   Объявляет — FAssetTreeFolderItemPtr LastParent = nullptr;
692   Объявляет — FString* CurrentParentName = &ParentNames[0];
693   Объявляет — uint32 CurrentHash = GetTypeHash( *CurrentParentName );
696   Если ( FAssetTreeFolderItemPtr* RootPtr = NameToRootFolder.FindByHash( CurrentHash, *CurrentParentName ) )
698     Записывает в LastParent значение *RootPtr
700   Иначе
702     Объявляет — FAssetTreeFolderItemPtr Root = MakeShared<FAssetTreeFolderItem>();
703     Записывает в Root->Name значение *CurrentParentName
704     Записывает в LastParent значение Root
705     Вызывает RootItems.Add( Root )
706     Вызывает NameToRootFolder.AddByHash( CurrentHash, *CurrentParentName, MoveTemp( Root ) )
709   Вызывает check( LastParent )
711   Цикл — for ( int32 Index = 1; Index < ParentNames.Num(); ++Index )
713     Записывает в CurrentParentName значение &ParentNames[Index]
714     Записывает в CurrentHash значение GetTypeHash( *CurrentParentName )
715     Если ( FAssetTreeFolderItemPtr* CurrentPtr = LastParent->NameToFolder.FindByHash( CurrentHash, *CurrentParentName ) )
717       Записывает в LastParent значение *CurrentPtr
719     Иначе
721       Объявляет — FAssetTreeFolderItemPtr CurrentParent = MakeShared<FAssetTreeFolderItem>();
722       Записывает в CurrentParent->Name значение *CurrentParentName
723       Вызывает LastParent->Folders.Add( CurrentParent )
724       Вызывает LastParent->NameToFolder.AddByHash( CurrentHash, *CurrentParentName, CurrentParent )
725       Записывает в LastParent значение MoveTemp( CurrentParent )
729   Вызывает check( LastParent )
730   Возвращает LastParent
733 Возвращает {}
```

<a id="sym-190023"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::DoesPassFilter

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 736 · function

```
bool AssetPreviewWidget::SAssetsPreviewWidget::DoesPassFilter(const FAssetTreeAssetItemPtr & AssetItem) const
```

AST · строки 736–770

```
738 Если ( FilterStrings.Num() == 0 )
740   Возвращает true
743 Объявляет — TArray<FString> SearchableStrings;
744 Перебор — for ( const TPair<FName, TSharedRef<IAssetPreviewColumn>>& Pair : Columns )
746   Вызывает Pair.Value->PopulateSearchStrings( AssetItem, SearchableStrings, *this )
750 Объявляет — bool bPassKeyWord = false;
751 Перебор — for ( const FString& KeyWord : FilterStrings )
753   Записывает в bPassKeyWord значение false
754   Перебор — for (const FString& String : SearchableStrings)
756     Если ( String.Contains(KeyWord) )
758       Записывает в bPassKeyWord значение true
759       Выходит из ближайшего цикла или switch — break;
763   Если ( !bPassKeyWord )
765     Выходит из ближайшего цикла или switch — break;
769 Возвращает bPassKeyWord
```

<a id="sym-190024"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::SelectMatchingItems

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 772 · function

```
void AssetPreviewWidget::SAssetsPreviewWidget::SelectMatchingItems(const TSet<UObject * > & InAssets)
```

AST · строки 772–827

```
774 Объявляет — TFunction<void(TArray<IAssetTreeItemPtr>&, const TArray<IAssetTreeItemPtr>&, const TArray<IAssetTreeItemPtr>&)> SelectMatchingItemsInternal = [this, &SelectMatchingItemsInternal, &InAssets](TArray<IAssetTreeItemPtr>& FolderPath, const TArray<IAssetTreeItemPtr>& Folders, const TArray<IAssetTreeItemPtr>& Assets) { for ( const IAssetTreeItemPtr& AssetItemPtr : Assets ) { FAssetTreeAssetItem& AssetItem = static_cast<FAssetTreeAssetItem&>( *AssetItemPtr.Get() ); UObject* Asset = AssetItem.AssetPtr.Get(); if ( Asset && InAssets.Contains(Asset) ) { // Expand folder path first for (IAssetTreeItemPtr& FolderPtr : FolderPath) { TreeView->SetItemExpansion(FolderPtr, true); } TreeView->SetItemSelection(AssetItemPtr, true, ESelectInfo::Direct); } } // Recurse into child folders for ( const IAssetTreeItemPtr& Folder : Folders ) { FolderPath.Add(Folder); FAssetTreeFolderItem* FolderItem = static_cast<FAssetTreeFolderItem*>( Folder.Get() ); SelectMatchingItemsInternal(FolderPath, FolderItem->Folders, FolderItem->Assets); FolderPath.Pop(); } };
802 Вызывает TreeView->ClearSelection()
804 Если (InAssets.Num() == 0)
806   Завершает вызов без значения
809 Объявляет — TArray<IAssetTreeItemPtr> RootAssets;
810 Объявляет — TArray<IAssetTreeItemPtr> RootFolders;
812 Перебор — for ( const IAssetTreeItemPtr& AssetItemPtr : RootItems )
814   Если (AssetItemPtr->IsFolder())
816     Вызывает RootFolders.Add(AssetItemPtr)
818   Иначе
820     Вызывает RootAssets.Add(AssetItemPtr)
824 Объявляет — TArray<IAssetTreeItemPtr> FolderPath;
826 Вызывает SelectMatchingItemsInternal(FolderPath, RootFolders, RootAssets)
```

<a id="sym-190025"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::SelectMatchingItems::__anon34be64810502

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 776 · function

```
AssetPreviewWidget::SAssetsPreviewWidget::SelectMatchingItems::__anon34be64810502(TArray<IAssetTreeItemPtr>& FolderPath, const TArray<IAssetTreeItemPtr>& Folders, const TArray<IAssetTreeItemPtr>& Assets)
```

Лямбда AST · строки 776–800

```
775 Захват лямбды — [this, &SelectMatchingItemsInternal, &InAssets]
777 Перебор — for ( const IAssetTreeItemPtr& AssetItemPtr : Assets )
779   Объявляет — FAssetTreeAssetItem& AssetItem = static_cast<FAssetTreeAssetItem&>( *AssetItemPtr.Get() );
780   Объявляет — UObject* Asset = AssetItem.AssetPtr.Get();
781   Если ( Asset && InAssets.Contains(Asset) )
784     Перебор — for (IAssetTreeItemPtr& FolderPtr : FolderPath)
786       Вызывает TreeView->SetItemExpansion(FolderPtr, true)
788     Вызывает TreeView->SetItemSelection(AssetItemPtr, true, ESelectInfo::Direct)
793 Перебор — for ( const IAssetTreeItemPtr& Folder : Folders )
795   Вызывает FolderPath.Add(Folder)
796   Объявляет — FAssetTreeFolderItem* FolderItem = static_cast<FAssetTreeFolderItem*>( Folder.Get() );
797   Вызывает SelectMatchingItemsInternal(FolderPath, FolderItem->Folders, FolderItem->Assets)
798   Вызывает FolderPath.Pop()
```

<a id="sym-190026"></a>

## AssetPreviewWidget::IAssetPreviewColumn::~IAssetPreviewColumn

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 36 · prototype

```
AssetPreviewWidget::IAssetPreviewColumn::~IAssetPreviewColumn()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-190027"></a>

## AssetPreviewWidget::IAssetPreviewColumn::GetCulumnPositionPriorityIndex

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 39 · prototype

```
uint8 AssetPreviewWidget::IAssetPreviewColumn::GetCulumnPositionPriorityIndex() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-190028"></a>

## AssetPreviewWidget::IAssetPreviewColumn::GetColumnID

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 41 · prototype

```
FName AssetPreviewWidget::IAssetPreviewColumn::GetColumnID() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-190029"></a>

## AssetPreviewWidget::IAssetPreviewColumn::ConstructHeaderRowColumn

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 43 · prototype

```
SHeaderRow::FColumn::FArguments AssetPreviewWidget::IAssetPreviewColumn::ConstructHeaderRowColumn(const TSharedRef<SAssetsPreviewWidget> & PreviewWidget)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-190030"></a>

## AssetPreviewWidget::IAssetPreviewColumn::ConstructRowWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 45 · prototype

```
const TSharedRef<SWidget> AssetPreviewWidget::IAssetPreviewColumn::ConstructRowWidget(const IAssetTreeItemPtr & TreeItem,const STableRow<IAssetTreeItemPtr> & Row,const TSharedRef<SAssetsPreviewWidget> & PreviewWidget)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-190031"></a>

## AssetPreviewWidget::IAssetPreviewColumn::PopulateSearchStrings

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 49 · function

```
void AssetPreviewWidget::IAssetPreviewColumn::PopulateSearchStrings(const IAssetTreeItemPtr & Item,TArray<FString> & OutSearchStrings,const SAssetsPreviewWidget & AssetPreview) const
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-190032"></a>

## AssetPreviewWidget::IAssetPreviewColumn::SortItems

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 51 · function

```
void AssetPreviewWidget::IAssetPreviewColumn::SortItems(TArray<IAssetTreeItemPtr> & OutItems,const EColumnSortMode::Type SortMode) const
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-190033"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 62 · function

```
AssetPreviewWidget::SAssetsPreviewWidget::SLATE_BEGIN_ARGS(SAssetsPreviewWidget)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-190034"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 66 · prototype

```
void AssetPreviewWidget::SAssetsPreviewWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0190.md#sym-189993)

<a id="sym-190035"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::SetAssetsList

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 68 · prototype

```
void AssetPreviewWidget::SAssetsPreviewWidget::SetAssetsList(const TArray<TWeakObjectPtr<UObject>> & InAssetsList,const FString & InPathToReplace,const FString & InSubstitutePath)
```

[Разбор связанной реализации](symbols-0190.md#sym-189996)

<a id="sym-190036"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::ClearAssetList

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 69 · prototype

```
void AssetPreviewWidget::SAssetsPreviewWidget::ClearAssetList()
```

[Разбор связанной реализации](symbols-0190.md#sym-189997)

<a id="sym-190037"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::RequestSort

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 71 · prototype

```
void AssetPreviewWidget::SAssetsPreviewWidget::RequestSort()
```

[Разбор связанной реализации](symbols-0190.md#sym-189998)

<a id="sym-190038"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::OnSelectionChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 73 · function

```
FOnSelectionChanged & AssetPreviewWidget::SAssetsPreviewWidget::OnSelectionChanged()
```

Границы Ctags · строки 73–73

```
73 Возвращает OnSelectionChangedDelegate
```

<a id="sym-190039"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::OnContextMenu

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 74 · function

```
FOnContextMenu & AssetPreviewWidget::SAssetsPreviewWidget::OnContextMenu()
```

Границы Ctags · строки 74–74

```
74 Возвращает OnContextMenuDelegate
```

<a id="sym-190040"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::OnKeyDown

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 75 · function

```
FDataprepEditorUtils::FOnKeyDown & AssetPreviewWidget::SAssetsPreviewWidget::OnKeyDown()
```

Границы Ctags · строки 75–75

```
75 Возвращает OnKeyDownDelegate
```

<a id="sym-190041"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::OnGetHighlightText

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 77 · prototype

```
FText AssetPreviewWidget::SAssetsPreviewWidget::OnGetHighlightText() const
```

[Разбор связанной реализации](symbols-0191.md#sym-190008)

<a id="sym-190042"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::GetTreeView

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 79 · function

```
const TSharedPtr<STreeView<IAssetTreeItemPtr>> AssetPreviewWidget::SAssetsPreviewWidget::GetTreeView() const
```

AST · строки 79–82

```
81 Возвращает TreeView
```

<a id="sym-190043"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::GetColumn

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 84 · prototype

```
TSharedPtr<IAssetPreviewColumn> AssetPreviewWidget::SAssetsPreviewWidget::GetColumn(FName ColumnID) const
```

[Разбор связанной реализации](symbols-0191.md#sym-190009)

<a id="sym-190044"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::AddColumn

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 86 · prototype

```
void AssetPreviewWidget::SAssetsPreviewWidget::AddColumn(TSharedRef<IAssetPreviewColumn> Column)
```

[Разбор связанной реализации](symbols-0191.md#sym-190010)

<a id="sym-190045"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::RemoveColumn

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 88 · prototype

```
void AssetPreviewWidget::SAssetsPreviewWidget::RemoveColumn(FName ColumnID)
```

[Разбор связанной реализации](symbols-0191.md#sym-190011)

<a id="sym-190046"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::Tick

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 91 · prototype

```
void AssetPreviewWidget::SAssetsPreviewWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0190.md#sym-189999)

Комментарий исходника

```
Begin of SWidgetInterface
```

<a id="sym-190047"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::GetItemsName

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 94 · prototype

```
TArray<FString> AssetPreviewWidget::SAssetsPreviewWidget::GetItemsName(const TWeakObjectPtr<UObject> & Asset) const
```

[Разбор связанной реализации](symbols-0191.md#sym-190003)

<a id="sym-190048"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::GetColumnSortMode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 96 · prototype

```
EColumnSortMode::Type AssetPreviewWidget::SAssetsPreviewWidget::GetColumnSortMode(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0191.md#sym-190015)

<a id="sym-190049"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::SelectMatchingItems

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 98 · prototype

```
void AssetPreviewWidget::SAssetsPreviewWidget::SelectMatchingItems(const TSet<UObject * > & InAssets)
```

[Разбор связанной реализации](symbols-0191.md#sym-190024)

<a id="sym-190050"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::GetSelectedAssets

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 100 · prototype

```
TSet<UObject * > AssetPreviewWidget::SAssetsPreviewWidget::GetSelectedAssets() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189994)

<a id="sym-190051"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::SetSelectedAssets

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 102 · prototype

```
void AssetPreviewWidget::SAssetsPreviewWidget::SetSelectedAssets(TSet<UObject * > InSelectionSet,ESelectInfo::Type SelectionInfo)
```

[Разбор связанной реализации](symbols-0190.md#sym-189995)

<a id="sym-190052"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::OnKeyDown

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 104 · function

```
FReply AssetPreviewWidget::SAssetsPreviewWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 104–111

```
106 Если ( OnKeyDownDelegate.IsBound() )
108   Возвращает OnKeyDownDelegate.Execute( MyGeometry, InKeyEvent )
110 Возвращает FReply::Unhandled()
```

<a id="sym-190053"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::ExpandAllFolders

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 117 · prototype

```
void AssetPreviewWidget::SAssetsPreviewWidget::ExpandAllFolders()
```

[Разбор связанной реализации](symbols-0190.md#sym-190000)

<a id="sym-190054"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::Sort

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 119 · prototype

```
void AssetPreviewWidget::SAssetsPreviewWidget::Sort(TArray<IAssetTreeItemPtr> & InItems) const
```

[Разбор связанной реализации](symbols-0191.md#sym-190001)

<a id="sym-190055"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::GetItemPath

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 121 · prototype

```
FString AssetPreviewWidget::SAssetsPreviewWidget::GetItemPath(const TWeakObjectPtr<UObject> & Asset) const
```

[Разбор связанной реализации](symbols-0191.md#sym-190002)

<a id="sym-190056"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::MakeRowWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 123 · prototype

```
TSharedRef<class ITableRow> AssetPreviewWidget::SAssetsPreviewWidget::MakeRowWidget(IAssetTreeItemPtr InItem,const TSharedRef<class STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0191.md#sym-190004)

<a id="sym-190057"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::OnGetChildren

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 124 · prototype

```
void AssetPreviewWidget::SAssetsPreviewWidget::OnGetChildren(IAssetTreeItemPtr InParent,TArray<IAssetTreeItemPtr> & OutChildren) const
```

[Разбор связанной реализации](symbols-0191.md#sym-190005)

<a id="sym-190058"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::OnSearchBoxChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 126 · prototype

```
void AssetPreviewWidget::SAssetsPreviewWidget::OnSearchBoxChanged(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-0191.md#sym-190006)

<a id="sym-190059"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::OnSearchBoxCommitted

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 127 · prototype

```
void AssetPreviewWidget::SAssetsPreviewWidget::OnSearchBoxCommitted(const FText & InSearchText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0191.md#sym-190007)

<a id="sym-190060"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::OnSetExpansionRecursive

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 129 · prototype

```
void AssetPreviewWidget::SAssetsPreviewWidget::OnSetExpansionRecursive(const IAssetTreeItemPtr InTreeNode,bool bInIsItemExpanded)
```

[Разбор связанной реализации](symbols-0191.md#sym-190012)

<a id="sym-190061"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::OnSelectionChangedInternal

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 131 · prototype

```
void AssetPreviewWidget::SAssetsPreviewWidget::OnSelectionChangedInternal(IAssetTreeItemPtr ItemSelected,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-0191.md#sym-190014)

<a id="sym-190062"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::OnColumnSortModeChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 133 · prototype

```
void AssetPreviewWidget::SAssetsPreviewWidget::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0191.md#sym-190016)

<a id="sym-190063"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::OnContextMenuOpeningInternal

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 135 · prototype

```
TSharedPtr<SWidget> AssetPreviewWidget::SAssetsPreviewWidget::OnContextMenuOpeningInternal()
```

[Разбор связанной реализации](symbols-0191.md#sym-190013)

<a id="sym-190064"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::SetupColumns

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 137 · prototype

```
void AssetPreviewWidget::SAssetsPreviewWidget::SetupColumns()
```

[Разбор связанной реализации](symbols-0191.md#sym-190017)

<a id="sym-190065"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::UpdateColumns

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 139 · prototype

```
void AssetPreviewWidget::SAssetsPreviewWidget::UpdateColumns()
```

[Разбор связанной реализации](symbols-0191.md#sym-190018)

<a id="sym-190066"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::Refresh

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 141 · prototype

```
void AssetPreviewWidget::SAssetsPreviewWidget::Refresh()
```

[Разбор связанной реализации](symbols-0191.md#sym-190021)

<a id="sym-190067"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::FindOrCreateParentsItem

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 148 · prototype

```
FAssetTreeFolderItemPtr AssetPreviewWidget::SAssetsPreviewWidget::FindOrCreateParentsItem(const TArrayView<FString> & ParentNames)
```

[Разбор связанной реализации](symbols-0191.md#sym-190022)

Комментарий исходника

```
Find or create the parents chain
@param ParentNames the names of the parents for the top to bottom
@return the immediate parent
```

<a id="sym-190068"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::DoesPassFilter

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 151 · prototype

```
bool AssetPreviewWidget::SAssetsPreviewWidget::DoesPassFilter(const FAssetTreeAssetItemPtr & AssetItem) const
```

[Разбор связанной реализации](symbols-0191.md#sym-190023)

Комментарий исходника

```
For now we only filter the assets items
```

<a id="sym-190069"></a>

## AssetPreviewWidget::IAssetTreeItem::~IAssetTreeItem

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 189 · prototype

```
AssetPreviewWidget::IAssetTreeItem::~IAssetTreeItem()
```

Явное объявление · строки 189–189

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-190070"></a>

## AssetPreviewWidget::IAssetTreeItem::IsFolder

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 192 · prototype

```
bool AssetPreviewWidget::IAssetTreeItem::IsFolder() const
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-190071"></a>

## AssetPreviewWidget::FAssetTreeAssetItem::IsFolder

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 197 · function

```
bool AssetPreviewWidget::FAssetTreeAssetItem::IsFolder() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 197–200

```
199 Возвращает false
```

<a id="sym-190072"></a>

## AssetPreviewWidget::FAssetTreeFolderItem::IsFolder

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.h, строка 207 · function

```
bool AssetPreviewWidget::FAssetTreeFolderItem::IsFolder() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 207–210

```
209 Возвращает true
```

<a id="sym-190073"></a>

## SDataprepActionMenu::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepActionMenu.cpp, строка 16 · function

```
void SDataprepActionMenu::Construct(const FArguments & InArgs,TUniquePtr<IDataprepMenuActionCollector> InMenuActionCollector)
```

AST · строки 16–47

```
18 Записывает в MenuActionCollector значение MoveTemp( InMenuActionCollector )
20 Записывает в Context значение InArgs._DataprepActionContext
21 Записывает в TransactionTextGetter значение InArgs._TransactionText
22 Записывает в GraphObj значение InArgs._GraphObj
23 Записывает в NewNodePosition значение InArgs._NewNodePosition
24 Записывает в DraggedFromPins значение InArgs._DraggedFromPins
25 Записывает в OnClosedCallback значение InArgs._OnClosedCallback
26 Записывает в OnCollectCustomActions значение InArgs._OnCollectCustomActions
28 Операция — ChildSlot [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush("Menu.Background") ) .Padding( 5 ) [ SNew( SBox ) .WidthOverride( 300 ) .HeightOverride( 400 ) [ SAssignNew( ActionMenu, SGraphActionMenu ) .OnActionSelected( this, &SDataprepActionMenu::OnActionSelected ) .OnCollectAllActions( this, &SDataprepActionMenu::CollectActions ) .OnCreateCustomRowExpander( this, &SDataprepActionMenu::OnCreateCustomRowExpander ) .AutoExpandActionMenu( MenuActionCollector->ShouldAutoExpand() ) .ShowFilterTextBox( true ) ] ] ]
```

<a id="sym-190074"></a>

## SDataprepActionMenu::GetFilterTextBox

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepActionMenu.cpp, строка 49 · function

```
TSharedPtr<class SEditableTextBox> SDataprepActionMenu::GetFilterTextBox()
```

Возвращает результат ActionMenu->GetFilterTextBox без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает ActionMenu->GetFilterTextBox()
```

<a id="sym-190075"></a>

## SDataprepActionMenu::~SDataprepActionMenu

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepActionMenu.cpp, строка 54 · function

```
SDataprepActionMenu::~SDataprepActionMenu()
```

Передаёт управление OnClosedCallback.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает OnClosedCallback.ExecuteIfBound()
```

<a id="sym-190076"></a>

## SDataprepActionMenu::CollectActions

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepActionMenu.cpp, строка 59 · function

```
void SDataprepActionMenu::CollectActions(FGraphActionListBuilderBase & OutActions)
```

AST · строки 59–76

```
61 Если ( OnCollectCustomActions.IsBound() )
63   Объявляет — TArray< TSharedPtr<FDataprepSchemaAction> > CustomActions;
64   Вызывает OnCollectCustomActions.Execute( CustomActions )
66   Перебор — for ( TSharedPtr<FDataprepSchemaAction> Action : CustomActions )
68     Вызывает OutActions.AddAction( StaticCastSharedPtr<FEdGraphSchemaAction>( Action ) )
72 Перебор — for ( TSharedPtr<FDataprepSchemaAction> Action : MenuActionCollector->CollectActions() )
74   Вызывает OutActions.AddAction( StaticCastSharedPtr<FEdGraphSchemaAction>( Action ) )
```

<a id="sym-190077"></a>

## SDataprepActionMenu::OnActionSelected

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepActionMenu.cpp, строка 78 · function

```
void SDataprepActionMenu::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedActions,ESelectInfo::Type InSelectionType)
```

AST · строки 78–121

```
80 Объявляет — auto ExecuteAction = [this](FDataprepSchemaAction& DataprepAction, UDataprepGraph* DataprepGraph) -> bool { UDataprepAsset* DataprepAsset = DataprepGraph ? DataprepGraph->GetDataprepAsset() : nullptr; if ( DataprepAsset ) { int32 Index = DataprepAsset->AddAction(nullptr); Context.DataprepActionPtr = MakeWeakObjectPtr<UDataprepActionAsset>( DataprepAsset->GetAction(Index) ); } return DataprepAction.ExecuteAction( Context ) ? true : false; };
93 Перебор — for ( const TSharedPtr<FEdGraphSchemaAction>& Action : SelectedActions )
95   Объявляет — FDataprepSchemaAction* DataprepAction = static_cast< FDataprepSchemaAction* >( Action.Get() );
96   Если ( DataprepAction )
98     Если ( TransactionTextGetter.IsSet() )
100       Объявляет — FScopedTransaction Transaction( TransactionTextGetter.Get() );
102       Если (UDataprepGraph* DataprepGraph = Cast<UDataprepGraph>(GraphObj))
104         Если ( !ExecuteAction( *DataprepAction, DataprepGraph ) )
106           Вызывает Transaction.Cancel()
110     Иначе
110       Если (UDataprepGraph* DataprepGraph = Cast<UDataprepGraph>(GraphObj))
112         Вызывает ExecuteAction( *DataprepAction, DataprepGraph )
117 Если ( SelectedActions.Num() > 0 )
119   Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-190078"></a>

## SDataprepActionMenu::OnActionSelected::__anonb4c013cc0102

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepActionMenu.cpp, строка 81 · function

```
bool SDataprepActionMenu::OnActionSelected::__anonb4c013cc0102(FDataprepSchemaAction& DataprepAction, UDataprepGraph* DataprepGraph)
```

Лямбда AST · строки 81–91

```
80 Захват лямбды — [this]
82 Объявляет — UDataprepAsset* DataprepAsset = DataprepGraph ? DataprepGraph->GetDataprepAsset() : nullptr;
84 Если ( DataprepAsset )
86   Объявляет — int32 Index = DataprepAsset->AddAction(nullptr);
87   Записывает в Context.DataprepActionPtr значение MakeWeakObjectPtr<UDataprepActionAsset>( DataprepAsset->GetAction(Index) )
90 Возвращает DataprepAction.ExecuteAction( Context ) ? true : false
```

<a id="sym-190079"></a>

## SDataprepActionMenu::OnCreateCustomRowExpander

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepActionMenu.cpp, строка 123 · function

```
TSharedRef<SExpanderArrow> SDataprepActionMenu::OnCreateCustomRowExpander(const FCustomExpanderData & InCustomExpanderData) const
```

Возвращает результат SNew с аргументами  SExpanderArrow, InCustomExpanderData.TableRow . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает SNew( SExpanderArrow, InCustomExpanderData.TableRow )
```

<a id="sym-190080"></a>

## SDataprepActionMenu::ShouldCreateNewNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepActionMenu.cpp, строка 128 · function

```
bool SDataprepActionMenu::ShouldCreateNewNode() const
```

AST · строки 128–136

```
130 Если ( GraphObj && !Context.DataprepActionPtr.Get() )
132   Возвращает true
135 Возвращает false
```

<a id="sym-190081"></a>

## SDataprepActionMenu::DECLARE_DELEGATE_OneParam

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepActionMenu.h, строка 28 · function

```
SDataprepActionMenu::DECLARE_DELEGATE_OneParam(FOnCollectCustomActions,TArray<TSharedPtr<FDataprepSchemaAction>> &)
```

Границы Ctags · строки 28–37

```
37 Пустое тело функции.
```

<a id="sym-190082"></a>

## SDataprepActionMenu::SLATE_ATTRIBUTE

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepActionMenu.h, строка 38 · prototype

```
SDataprepActionMenu::SLATE_ATTRIBUTE(FText,TransactionText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-190083"></a>

## SDataprepActionMenu::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepActionMenu.h, строка 47 · prototype

```
void SDataprepActionMenu::Construct(const FArguments & InArgs,TUniquePtr<IDataprepMenuActionCollector> InMenuActionCollector)
```

[Разбор связанной реализации](symbols-0191.md#sym-190073)

<a id="sym-190084"></a>

## SDataprepActionMenu::GetFilterTextBox

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepActionMenu.h, строка 49 · prototype

```
TSharedPtr<class SEditableTextBox> SDataprepActionMenu::GetFilterTextBox()
```

[Разбор связанной реализации](symbols-0191.md#sym-190074)

<a id="sym-190085"></a>

## SDataprepActionMenu::~SDataprepActionMenu

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepActionMenu.h, строка 51 · prototype

```
SDataprepActionMenu::~SDataprepActionMenu()
```

[Разбор связанной реализации](symbols-0191.md#sym-190075)

<a id="sym-190086"></a>

## SDataprepActionMenu::CollectActions

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepActionMenu.h, строка 55 · prototype

```
void SDataprepActionMenu::CollectActions(FGraphActionListBuilderBase & OutActions)
```

[Разбор связанной реализации](symbols-0191.md#sym-190076)

<a id="sym-190087"></a>

## SDataprepActionMenu::OnActionSelected

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepActionMenu.h, строка 57 · prototype

```
void SDataprepActionMenu::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedActions,ESelectInfo::Type InSelectionType)
```

[Разбор связанной реализации](symbols-0191.md#sym-190077)

<a id="sym-190088"></a>

## SDataprepActionMenu::OnCreateCustomRowExpander

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepActionMenu.h, строка 59 · prototype

```
TSharedRef<SExpanderArrow> SDataprepActionMenu::OnCreateCustomRowExpander(const FCustomExpanderData & InCustomExpanderData) const
```

[Разбор связанной реализации](symbols-0191.md#sym-190079)

<a id="sym-190089"></a>

## SDataprepActionMenu::ShouldCreateNewNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepActionMenu.h, строка 64 · prototype

```
bool SDataprepActionMenu::ShouldCreateNewNode() const
```

[Разбор связанной реализации](symbols-0191.md#sym-190080)

Комментарий исходника

```
Should this action menu create a new node before executing the user selected action
```

<a id="sym-190090"></a>

## ViewportDebug::FTimeLogger::FTimeLogger

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 84 · function

```
ViewportDebug::FTimeLogger::FTimeLogger(const FString & InText)
```

AST · строки 84–92

```
85 Инициализирует — : StartTime( FPlatformTime::Cycles64() ) , Text( InText )
88 Если ( bLogTiming )
90   Вызывает UE_LOGF( LogDataprepEditor, Log, "%ls ...", *Text )
```

<a id="sym-190091"></a>

## ViewportDebug::FTimeLogger::~FTimeLogger

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 94 · function

```
ViewportDebug::FTimeLogger::~FTimeLogger()
```

AST · строки 94–105

```
96 Если ( bLogTiming )
99   Объявляет — double ElapsedSeconds = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartTime);
101   Объявляет — int ElapsedMin = int(ElapsedSeconds / 60.0);
102   Обновляет ElapsedSeconds операцией -= с 60.0 * (double)ElapsedMin
103   Вызывает UE_LOGF( LogDataprepEditor, Log, "%ls took [%d min %.3f s]", *Text, ElapsedMin, ElapsedSeconds )
```

<a id="sym-190092"></a>

## FStaticMeshSceneProxyExt::FStaticMeshSceneProxyExt

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 118 · function

```
FStaticMeshSceneProxyExt::FStaticMeshSceneProxyExt(UStaticMeshComponent * Component,bool bForceLODsShareStaticLighting)
```

AST · строки 118–123

```
119 Инициализирует — : FStaticMeshSceneProxy( Component, bForceLODsShareStaticLighting )
121 Записывает в CustomComponent значение Cast<UCustomStaticMeshComponent>(Component)
122 Вызывает check( CustomComponent )
```

<a id="sym-190093"></a>

## FStaticMeshSceneProxyExt::GetMeshElement

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 125 · function

```
bool FStaticMeshSceneProxyExt::GetMeshElement(int32 LODIndex,int32 BatchIndex,int32 ElementIndex,uint8 InDepthPriorityGroup,bool bUseSelectionOutline,bool bAllowPreCulledIndices,FMeshBatch & OutMeshBatch) const
```

AST · строки 125–143

```
134 Если (FStaticMeshSceneProxy::GetMeshElement(LODIndex, BatchIndex, ElementIndex, InDepthPriorityGroup, bUseSelectionOutline, bAllowPreCulledIndices, OutMeshBatch))
136   Записывает в OutMeshBatch.bWireframe значение CustomComponent->bForceWireframe
137   Записывает в OutMeshBatch.bUseWireframeSelectionColoring значение 0
139   Возвращает true
142 Возвращает false
```

<a id="sym-190094"></a>

## FStaticMeshSceneProxyExt::GetWireframeMeshElement

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 145 · function

```
bool FStaticMeshSceneProxyExt::GetWireframeMeshElement(int32 LODIndex,int32 BatchIndex,const FMaterialRenderProxy * WireframeRenderProxy,uint8 InDepthPriorityGroup,bool bAllowPreCulledIndices,FMeshBatch & OutMeshBatch) const
```

AST · строки 145–156

```
147 Если (FStaticMeshSceneProxy::GetWireframeMeshElement(LODIndex, BatchIndex, WireframeRenderProxy, InDepthPriorityGroup, bAllowPreCulledIndices, OutMeshBatch))
149   Записывает в OutMeshBatch.bWireframe значение CustomComponent->bForceWireframe
150   Записывает в OutMeshBatch.bUseWireframeSelectionColoring значение 0
152   Возвращает true
155 Возвращает false
```

<a id="sym-190095"></a>

## DataprepEditor3DPreviewUtils::BuildStaticMeshes

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 165 · prototype

```
void DataprepEditor3DPreviewUtils::BuildStaticMeshes(TSet<UStaticMesh * > & StaticMeshes,TArray<UStaticMesh * > & BuiltMeshes)
```

[Разбор связанной реализации](symbols-0191.md#sym-190153)

Комментарий исходника

```
Build the render data based on the current geometry available in the static mesh
```

<a id="sym-190096"></a>

## DataprepEditor3DPreviewUtils::FindMeshComponents

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 167 · prototype

```
void DataprepEditor3DPreviewUtils::FindMeshComponents(const AActor * InActor,TArray<UStaticMeshComponent * > & MeshComponents,bool bRecursive)
```

[Разбор связанной реализации](symbols-0191.md#sym-190156)

<a id="sym-190097"></a>

## DataprepEditor3DPreviewUtils::GetComponentsFromWorld

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 171 · function

```
TArray<T * > DataprepEditor3DPreviewUtils::GetComponentsFromWorld(UWorld * World)
```

AST · строки 171–203

```
173 Операция — static_assert(TPointerIsConvertibleFromTo<T, const UMeshComponent>::Value, "'T' template parameter to FindComponentByClass must be derived from UActorComponent");
175 Объявляет — TArray< T* > Result;
177 Объявляет — const EActorIteratorFlags Flags = EActorIteratorFlags::SkipPendingKill;
178 Цикл — for (TActorIterator<AActor> It( World, AActor::StaticClass(), Flags ); It; ++It)
180   Объявляет — AActor* Actor = *It;
185   Объявляет — const bool bIsValid = Actor != nullptr && Actor->IsEditable() && !Actor->IsTemplate() /*&& !Actor->HasAnyFlags(RF_Transient) */&& !FActorEditorUtils::IsABuilderBrush(Actor) && !Actor->IsA(AWorldSettings::StaticClass());
187   Если ( bIsValid )
189     Объявляет — TArray< T* > Components;
190     Вызывает Actor->GetComponents<T>( Components )
191     Перебор — for( T* Component : Components )
194       Если ( Component->GetNumMaterials() > 0 )
196         Вызывает Result.Add( Component )
202 Возвращает Result
```

<a id="sym-190098"></a>

## SDataprepEditorViewport::SDataprepEditorViewport

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 210 · function

```
SDataprepEditorViewport::SDataprepEditorViewport()
```

AST · строки 210–221

```
211 Инициализирует — : PreviewScene( MakeShareable( new FAdvancedPreviewScene( FPreviewScene::ConstructionValues() ) ) ) , Extender( MakeShareable( new FExtender ) ) , WorldToPreview( nullptr ) , RenderingMaterialType( ERenderingMaterialType::OriginalRenderingMaterial ) , CurrentSelectionMode( ESelectionModeType::OutlineSelectionMode ) , bWireframeRenderingMode( false ) #ifdef VIEWPORT_EXPERIMENTAL , bShowOrientedBox( false )
220 Пустое тело функции.
```

<a id="sym-190099"></a>

## SDataprepEditorViewport::~SDataprepEditorViewport

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 223 · function

```
SDataprepEditorViewport::~SDataprepEditorViewport()
```

AST · строки 223–227

```
225 Вызывает CastChecked<UEditorEngine>(GEngine)->OnPreviewShaderPlatformChanged().Remove(PreviewFeatureLevelChangedHandle)
226 Вызывает ClearScene()
```

<a id="sym-190100"></a>

## SDataprepEditorViewport::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 229 · function

```
void SDataprepEditorViewport::Construct(const FArguments & InArgs,TSharedPtr<FDataprepEditor> InDataprepEditor)
```

AST · строки 229–257

```
231 Записывает в DataprepEditor значение InDataprepEditor
233 Вызывает FDataprepEditorViewportCommands::Register()
236 Объявляет — UWorld* PreviewSceneWorld = PreviewScene->GetWorld();
237 Если (ensure(PreviewSceneWorld) && GWorld != nullptr && GWorld->Scene != nullptr)
239   Вызывает PreviewSceneWorld->ShaderPlatformChanged(GWorld->Scene->GetShaderPlatform())
243 Объявляет — UEditorEngine* Editor = CastChecked<UEditorEngine>(GEngine);
244 Записывает в PreviewFeatureLevelChangedHandle значение Editor->OnPreviewShaderPlatformChanged().AddLambda([&PreviewSceneWorld](EShaderPlatform NewShaderPlatform) { PreviewSceneWorld->ShaderPlatformChanged(NewShaderPlatform); })
250 Объявляет — AActor* RootActor = CreateActor(nullptr, TEXT("RootPreviewActor"));
251 Записывает в RootActorComponent значение RootActor->GetRootComponent()
253 Записывает в WorldToPreview значение InArgs._WorldToPreview
254 Вызывает ensure(WorldToPreview)
256 Вызывает SEditorViewport::Construct( SEditorViewport::FArguments() )
```

<a id="sym-190101"></a>

## SDataprepEditorViewport::Construct::__anon9dd102000102

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 245 · function

```
SDataprepEditorViewport::Construct::__anon9dd102000102(EShaderPlatform NewShaderPlatform)
```

Лямбда AST · строки 245–247

```
244 Захват лямбды — [&PreviewSceneWorld]
246 Вызывает PreviewSceneWorld->ShaderPlatformChanged(NewShaderPlatform)
```

<a id="sym-190102"></a>

## SDataprepEditorViewport::ClearScene

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 259 · function

```
void SDataprepEditorViewport::ClearScene()
```

AST · строки 259–295

```
261 Если (!StaticActor.IsValid())
263   Вызывает ensure(PreviewMeshComponents.IsEmpty() && MeshComponentsMapping.IsEmpty() && MeshComponentsReverseMapping.IsEmpty() && SelectedPreviewComponents.IsEmpty())
264   Завершает вызов без значения
267 Объявляет — UWorld* PreviewSceneWorld = PreviewScene->GetWorld();
269 Объявляет — TFunction<void(AActor*)> DeleteActor = [PreviewSceneWorld](AActor* ActorToDelete) { if (IsValid(ActorToDelete)) { PreviewSceneWorld->EditorDestroyActor(ActorToDelete, true); // Since deletion can be delayed, rename to avoid future name collision // Call UObject::Rename directly on actor to avoid AActor::Rename which unnecessarily sunregister and re-register components ActorToDelete->UObject::Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors); } };
281 Вызывает DeleteActor(StaticActor.Get())
282 Вызывает DeleteActor(MovableActor.Get())
284 Записывает в StaticActor значение nullptr
285 Записывает в MovableActor значение nullptr
287 Объявляет — const int32 PreviousCount = PreviewMeshComponents.Num();
289 Вызывает PreviewMeshComponents.Empty(PreviousCount)
290 Вызывает MeshComponentsMapping.Empty(PreviousCount)
291 Вызывает MeshComponentsReverseMapping.Empty(PreviousCount)
292 Вызывает SelectedPreviewComponents.Empty(SelectedPreviewComponents.Num())
294 Вызывает OverlayTextVerticalBox->ClearChildren()
```

<a id="sym-190103"></a>

## SDataprepEditorViewport::ClearScene::__anon9dd102000202

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 270 · function

```
SDataprepEditorViewport::ClearScene::__anon9dd102000202(AActor* ActorToDelete)
```

Лямбда AST · строки 270–279

```
269 Захват лямбды — [PreviewSceneWorld]
271 Если (IsValid(ActorToDelete))
273   Вызывает PreviewSceneWorld->EditorDestroyActor(ActorToDelete, true)
277   Вызывает ActorToDelete->UObject::Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
```

<a id="sym-190104"></a>

## SDataprepEditorViewport::UpdateScene

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 297 · function

```
void SDataprepEditorViewport::UpdateScene()
```

AST · строки 297–529

```
299 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SDataprepEditorViewport::UpdateScene)
301 Вызывает ClearScene()
304 Записывает в StaticActor значение CreateActor(RootActorComponent.Get(), TEXT("StaticPreviewActor"))
305 Вызывает StaticActor->GetRootComponent()->SetMobility(EComponentMobility::Static)
306 Вызывает ensure(StaticActor.IsValid())
309 Если (GEditor->PreviewPlatform.GetEffectivePreviewFeatureLevel() > ERHIFeatureLevel::ES3_1)
311   Записывает в MovableActor значение CreateActor(RootActorComponent.Get(), TEXT("MovablePreviewActor"))
312   Вызывает MovableActor->GetRootComponent()->SetMobility(EComponentMobility::Movable)
315 Объявляет — ViewportDebug::FTimeLogger TimeLogger( TEXT("Updating viewport") );
317 Записывает в SceneBounds значение FBox( FVector::ZeroVector, FVector(100.0f) )
318 Записывает в SceneUniformScale значение 1.0f
321 Объявляет — TArray< UStaticMeshComponent* > SceneMeshComponents = DataprepEditor3DPreviewUtils::GetComponentsFromWorld<UStaticMeshComponent>( WorldToPreview );
323 Записывает в bCanShowNaniteFallbackMenu значение false
325 Если (SceneMeshComponents.Num() > 0)
327   Объявляет — int32 InvalidStaticMeshesCount = 0;
329   Перебор — for( UStaticMeshComponent*& MeshComponent : SceneMeshComponents )
331     Если ( UStaticMesh* StaticMesh = MeshComponent->GetStaticMesh() )
333       Если ( !StaticMesh->GetRenderData() || !StaticMesh->GetRenderData()->IsInitialized())
335         Операция — ++InvalidStaticMeshesCount
336         Записывает в MeshComponent значение nullptr
339     Иначе
341       Операция — ++InvalidStaticMeshesCount
342       Записывает в MeshComponent значение nullptr
346   Если ( SceneMeshComponents.Num() > InvalidStaticMeshesCount )
348     Объявляет — FScopedSlowTask SlowTask( 100.0f, LOCTEXT("UpdateMeshes_Title", "Updating 3D viewport ...") );
349     Вызывает SlowTask.MakeDialog(false)
352     Цикл — for (TObjectIterator<AActor> ActorIterator; ActorIterator; ++ActorIterator)
354       Если (ActorIterator->GetWorld())
356         Вызывает ActorIterator->UnregisterAllComponents( /* bForReregister = */true)
360     Вызывает InitializeDefaultMaterials()
363     Цикл — for (TObjectIterator<AActor> ActorIterator; ActorIterator; ++ActorIterator)
365       Если (ActorIterator->GetWorld())
367         Вызывает ActorIterator->RegisterAllComponents()
371     Вызывает PreviewMeshComponents.Empty( SceneMeshComponents.Num() )
374     Вызывает SlowTask.EnterProgressFrame( 10.0f, LOCTEXT("UpdateMeshes_Prepare", "Computing scene's bounding box ...") )
375     Вызывает SceneBounds.Init()
376     Перебор — for( UStaticMeshComponent* SceneMeshComponent : SceneMeshComponents )
378       Если (SceneMeshComponent != nullptr)
380         Объявляет — const UStaticMesh* StaticMesh = SceneMeshComponent->GetStaticMesh();
381         Объявляет — const FTransform& ComponentToWorldTransform = SceneMeshComponent->GetComponentTransform();
382         Обновляет SceneBounds операцией += с StaticMesh->GetExtendedBounds().GetBox().TransformBy( ComponentToWorldTransform )
384         Обновляет bCanShowNaniteFallbackMenu операцией |= с StaticMesh->IsNaniteEnabled()
389     Объявляет — FVector Extents = SceneBounds.GetExtent();
390     Если (Extents.GetMax() < 100.0f)
392       Записывает в SceneUniformScale значение 100.0f / ( Extents.GetMax() * 1.1f )
394     Обновляет SceneBounds.Max операцией *= с SceneUniformScale
395     Обновляет SceneBounds.Min операцией *= с SceneUniformScale
398     Вызывает RootActorComponent->SetRelativeTransform( FTransform( FRotator::ZeroRotator, FVector::ZeroVector, FVector( SceneUniformScale ) ) )
400     Объявляет — const int32 PerMeshColorsCount = sizeof(PerMeshColor);
401     Объявляет — int32 PerMeshColorIndex = 0;
403     Вызывает SlowTask.EnterProgressFrame( 90.0f, LOCTEXT("UpdateMeshes_Components", "Adding meshes to viewport ...") )
405     Объявляет — FScopedSlowTask SubSlowTask( float(SceneMeshComponents.Num() - InvalidStaticMeshesCount), LOCTEXT("UpdateMeshes_Components", "Adding meshes to viewport ...") );
407     Перебор — for( UStaticMeshComponent* SceneMeshComponent : SceneMeshComponents )
409       Если (SceneMeshComponent != nullptr)
411         Объявляет — const FText Message = FText::Format( LOCTEXT("UpdateMeshes_AddOneComponent", "Adding {0} ..."), FText::FromString( SceneMeshComponent->GetOwner()->GetActorLabel() ) );
412         Вызывает SubSlowTask.EnterProgressFrame( 1.0f, Message )
414         Объявляет — EComponentMobility::Type Mobility = EComponentMobility::Static;
415         Если (MovableActor.IsValid())
417           Записывает в Mobility значение SceneMeshComponent->Mobility
420         Объявляет — AActor* PreviewActor = Mobility == EComponentMobility::Movable && MovableActor.IsValid() ? MovableActor.Get() : StaticActor.Get();
422         Объявляет — UCustomStaticMeshComponent* PreviewMeshComponent = NewObject< UCustomStaticMeshComponent >( PreviewActor, NAME_None, RF_Transient );
423         Вызывает PreviewMeshComponent->SetMobility( Mobility )
425         Записывает в PreviewMeshComponent->bOverrideLightMapRes значение SceneMeshComponent->bOverrideLightMapRes
426         Записывает в PreviewMeshComponent->OverriddenLightMapRes значение SceneMeshComponent->OverriddenLightMapRes
427         Записывает в PreviewMeshComponent->bForceWireframe значение bWireframeRenderingMode
428         Записывает в PreviewMeshComponent->MeshColorIndex значение PerMeshColorIndex % PerMeshColorsCount
429         Операция — ++PerMeshColorIndex
431         Объявляет — UStaticMesh* StaticMesh = SceneMeshComponent->GetStaticMesh();
433         Объявляет — FComponentReregisterContext ReregisterContext( PreviewMeshComponent );
434         Вызывает PreviewMeshComponent->SetStaticMesh( StaticMesh )
436         Записывает в PreviewMeshComponent->bDisplayNaniteFallbackMesh значение bShowNaniteFallbackMenuChecked && StaticMesh->IsNaniteEnabled()
438         Объявляет — FTransform ComponentToWorldTransform = SceneMeshComponent->GetComponentTransform();
440         Вызывает PreviewMeshComponent->AttachToComponent( PreviewActor->GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform )
441         Вызывает PreviewMeshComponent->SetRelativeTransform( ComponentToWorldTransform )
444         Цикл — for(int32 Index = 0; Index < StaticMesh->GetStaticMaterials().Num(); ++Index)
446           Объявляет — UMaterialInterface* MaterialInterface = SceneMeshComponent->GetMaterial(Index);
448           Если (MaterialInterface == nullptr)
450             Записывает в MaterialInterface значение StaticMesh->GetStaticMaterials()[Index].MaterialInterface
453           Вызывает PreviewMeshComponent->SetMaterial( Index, MaterialInterface )
456         Записывает в PreviewMeshComponent->SelectionOverrideDelegate значение UPrimitiveComponent::FSelectionOverride::CreateRaw( this, &SDataprepEditorViewport::IsComponentSelected )
458         Вызывает PreviewMeshComponent->RegisterComponentWithWorld( PreviewScene->GetWorld() )
460         Вызывает PreviewMeshComponents.Emplace( PreviewMeshComponent )
462         Вызывает MeshComponentsMapping.Add( SceneMeshComponent, PreviewMeshComponent )
463         Вызывает MeshComponentsReverseMapping.Add( PreviewMeshComponent, SceneMeshComponent )
468     Ветка препроцессора — #ifdef VIEWPORT_EXPERIMENTAL
470       Объявляет — ViewportDebug::FTimeLogger LapTimeLogger( TEXT("Building mesh properties") );
472       Объявляет — TSet<UStaticMesh*> StaticMeshes;
473       Перебор — for( const TWeakObjectPtr< UStaticMeshComponent >& PreviewMeshComponentPtr : PreviewMeshComponents )
475         Если (UCustomStaticMeshComponent* PreviewMeshComponent = Cast<UCustomStaticMeshComponent>(PreviewMeshComponentPtr.Get()))
477           Вызывает StaticMeshes.Add( PreviewMeshComponent->GetStaticMesh() )
481       Объявляет — TMap<UStaticMesh*, FPrototypeOrientedBox> MeshPropertiesMap;
482       Объявляет — TArray<UStaticMesh*> StaticMeshesToBuild = StaticMeshes.Array();
484       Если ( StaticMeshes.Num() > 1 )
486         Объявляет — TArray<FPrototypeOrientedBox> MeshProperties;
487         Вызывает MeshProperties.AddDefaulted( StaticMeshes.Num() )
489         Вызывает ParallelFor( StaticMeshesToBuild.Num(), [&]( int32 Index ) { MeshProperties[Index] = MeshDescriptionPrototype::GenerateOrientedBox( StaticMeshesToBuild[Index] ); })
493         Цикл — for(int32 Index = 0; Index < StaticMeshesToBuild.Num(); ++Index)
495           Вызывает MeshPropertiesMap.Add( StaticMeshesToBuild[Index], MeshProperties[Index])
498       Иначе
500         Вызывает MeshPropertiesMap.Add( StaticMeshesToBuild[0], MeshDescriptionPrototype::GenerateOrientedBox( StaticMeshesToBuild[0] ) )
503       Объявляет — TSet<UStaticMesh*> ShouldBeInstanced;
504       Вызывает MeshDescriptionPrototype::IdentifyInstances( MeshPropertiesMap, ShouldBeInstanced)
506       Перебор — for( const TWeakObjectPtr< UStaticMeshComponent >& PreviewMeshComponentPtr : PreviewMeshComponents )
508         Если (UCustomStaticMeshComponent* PreviewMeshComponent = Cast<UCustomStaticMeshComponent>(PreviewMeshComponentPtr.Get()))
510           Записывает в PreviewMeshComponent->bShouldBeInstanced значение ShouldBeInstanced.Contains(PreviewMeshComponent->GetStaticMesh())
511           Записывает в PreviewMeshComponent->MeshProperties значение MeshPropertiesMap[PreviewMeshComponent->GetStaticMesh()]
519 Вызывает PreviewScene->SetFloorOffset(-SceneBounds.Min.Z )
521 Вызывает UpdateOverlayText()
523 Если (RenderingMaterialType != ERenderingMaterialType::OriginalRenderingMaterial)
525   Вызывает ApplyRenderingMaterial()
528 Вызывает SceneViewport->Invalidate()
```

<a id="sym-190105"></a>

## SDataprepEditorViewport::UpdateScene::__anon9dd102000302

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 489 · function

```
SDataprepEditorViewport::UpdateScene::__anon9dd102000302( int32 Index )
```

Лямбда AST · строки 489–491

```
489 Захват лямбды — [&]
490 Записывает в MeshProperties[Index] значение MeshDescriptionPrototype::GenerateOrientedBox( StaticMeshesToBuild[Index] )
```

<a id="sym-190106"></a>

## SDataprepEditorViewport::FocusViewportOnScene

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 531 · function

```
void SDataprepEditorViewport::FocusViewportOnScene()
```

Передаёт управление EditorViewportClient->FocusViewportOnBox с аргументами  SceneBounds . Сам вызов записан как отдельная инструкция.

AST · строки 531–534

```
533 Вызывает EditorViewportClient->FocusViewportOnBox( SceneBounds )
```

<a id="sym-190107"></a>

## SDataprepEditorViewport::GetViewportWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 536 · function

```
TSharedRef<SEditorViewport> SDataprepEditorViewport::GetViewportWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 536–539

```
538 Возвращает SharedThis(this)
```

<a id="sym-190108"></a>

## SDataprepEditorViewport::GetExtenders

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 541 · function

```
TSharedPtr<FExtender> SDataprepEditorViewport::GetExtenders() const
```

AST · строки 541–544

```
543 Возвращает Extender
```

<a id="sym-190109"></a>

## SDataprepEditorViewport::OnFloatingButtonClicked

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 546 · function

```
void SDataprepEditorViewport::OnFloatingButtonClicked()
```

AST · строки 546–548

```
547 Пустое тело функции.
```

<a id="sym-190110"></a>

## SDataprepEditorViewport::MakeEditorViewportClient

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 550 · function

```
TSharedRef<FEditorViewportClient> SDataprepEditorViewport::MakeEditorViewportClient()
```

AST · строки 550–561

```
552 Записывает в EditorViewportClient значение MakeShareable( new FDataprepEditorViewportClient( SharedThis(this), PreviewScene.ToSharedRef() ) )
554 Записывает в EditorViewportClient->ViewportType значение LVT_Perspective
555 Записывает в EditorViewportClient->bSetListenerPosition значение false
556 Вызывает EditorViewportClient->SetViewLocation( EditorViewportDefs::DefaultPerspectiveViewLocation )
557 Вызывает EditorViewportClient->SetViewRotation( EditorViewportDefs::DefaultPerspectiveViewRotation )
558 Вызывает EditorViewportClient->SetRealtime( true )
560 Возвращает EditorViewportClient.ToSharedRef()
```

<a id="sym-190111"></a>

## SDataprepEditorViewport::BuildViewportToolbar

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 563 · function

```
TSharedPtr<SWidget> SDataprepEditorViewport::BuildViewportToolbar()
```

AST · строки 563–566

```
565 Возвращает SNew(SDataprepEditorViewportToolbar, SharedThis(this))
```

<a id="sym-190112"></a>

## SDataprepEditorViewport::PopulateViewportOverlays

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 568 · function

```
void SDataprepEditorViewport::PopulateViewportOverlays(TSharedRef<SOverlay> Overlay)
```

AST · строки 568–594

```
570 Вызывает SEditorViewport::PopulateViewportOverlays(Overlay)
572 Записывает в FPSText значение SNew(STextBlock) .TextStyle(FAppStyle::Get(), "TextBlock.ShadowedText")
575 Записывает в DrawCallsText значение SNew(STextBlock) .TextStyle(FAppStyle::Get(), "TextBlock.ShadowedText")
578 Операция — Overlay->AddSlot() .VAlign(VAlign_Top) .HAlign(HAlign_Left) .Padding(FMargin(10.0f, 40.0f, 10.0f, 10.0f)) [ SAssignNew(OverlayTextVerticalBox, SVerticalBox) ]
587 Операция — Overlay->AddSlot() .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) .Padding(5.0f) [ BuildShaderPlatformWidget() ]
```

<a id="sym-190113"></a>

## SDataprepEditorViewport::UpdateOverlayText

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 596 · function

```
void SDataprepEditorViewport::UpdateOverlayText()
```

AST · строки 596–691

```
598 Объявляет — TArray<FOverlayTextItem> TextItems;
600 Объявляет — TSet<UStaticMesh*> StaticMeshes;
602 Объявляет — int32 NaniteTrianglesCount = 0;
603 Объявляет — int32 NaniteVerticesCount = 0;
604 Объявляет — int32 TrianglesCount = 0;
605 Объявляет — int32 VerticesCount = 0;
606 Перебор — for( const TWeakObjectPtr< UStaticMeshComponent >& PreviewMeshComponent : PreviewMeshComponents )
608   Если (UStaticMeshComponent* MeshComponent = PreviewMeshComponent.Get())
610     Объявляет — UStaticMesh* StaticMesh = MeshComponent->GetStaticMesh();
612     Объявляет — FStaticMeshLODResources& LODResource = StaticMesh->GetRenderData()->LODResources[0];
614     Если (StaticMesh->IsNaniteEnabled() && StaticMesh->HasValidNaniteData())
616       Объявляет — const Nanite::FResources& Resources = *StaticMesh->GetRenderData()->NaniteResourcesPtr.Get();
617       Если (Resources.RootData.Num() > 0)
619         Обновляет NaniteTrianglesCount операцией += с bShowNaniteFallbackMenuChecked ? LODResource.GetNumTriangles() : Resources.NumInputTriangles
620         Обновляет NaniteVerticesCount операцией += с bShowNaniteFallbackMenuChecked ? LODResource.GetNumVertices() : Resources.NumInputVertices
623     Иначе
625       Обновляет TrianglesCount операцией += с LODResource.GetNumTriangles()
626       Обновляет VerticesCount операцией += с LODResource.GetNumVertices()
628     Вызывает StaticMeshes.Add(StaticMesh)
632 Если (NaniteTrianglesCount > 0)
634   Объявляет — static FText ShowingNaniteFallback = LOCTEXT("ShowingNaniteFallback", "(Showing Fallback)");
636   Вызывает TextItems.Add(FOverlayTextItem( FText::Format(LOCTEXT("NaniteEnabled", "Nanite Enabled {0}"), bShowNaniteFallbackMenuChecked ? ShowingNaniteFallback : FText::GetEmpty())))
639   Если (bShowNaniteFallbackMenuChecked)
641     Вызывает TextItems.Add(FOverlayTextItem( FText::Format(LOCTEXT("Fallback_Triangles", "#Fallback_Triangles: {0}"), FText::AsNumber(NaniteTrianglesCount))))
644     Вызывает TextItems.Add(FOverlayTextItem( FText::Format(LOCTEXT("Fallback_Vertices", "#Fallback_Vertices: {0}"), FText::AsNumber(NaniteVerticesCount))))
647   Иначе
649     Вызывает TextItems.Add(FOverlayTextItem( FText::Format(LOCTEXT("Nanite_Triangles", "#Nanite_Triangles: {0}"), FText::AsNumber(NaniteTrianglesCount))))
652     Вызывает TextItems.Add(FOverlayTextItem( FText::Format(LOCTEXT("Nanite_Vertices", "#Nanite_Vertices: {0}"), FText::AsNumber(NaniteVerticesCount))))
657 Вызывает TextItems.Add(FOverlayTextItem( FText::Format(LOCTEXT("Triangles_F", "#Triangles: {0}"), FText::AsNumber(TrianglesCount))))
660 Вызывает TextItems.Add(FOverlayTextItem( FText::Format(LOCTEXT("Vertices_F", "#Vertices: {0}"), FText::AsNumber(VerticesCount))))
663 Объявляет — FVector SceneExtents = SceneBounds.GetExtent();
664 Вызывает TextItems.Add(FOverlayTextItem( FText::Format(LOCTEXT( "ApproxSize_F", "Approx Size: {0}x{1}x{2}"), FText::AsNumber(int32(SceneExtents.X * 2.0f)), // x2 as artists wanted length not radius FText::AsNumber(int32(SceneExtents.Y * 2.0f)), FText::AsNumber(int32(SceneExtents.Z * 2.0f)))))
670 Вызывает OverlayTextVerticalBox->ClearChildren()
672 Операция — OverlayTextVerticalBox->AddSlot() [ FPSText.ToSharedRef() ]
677 Операция — OverlayTextVerticalBox->AddSlot() [ DrawCallsText.ToSharedRef() ]
682 Перебор — for (const auto& TextItem : TextItems)
684   Операция — OverlayTextVerticalBox->AddSlot() [ SNew(STextBlock) .Text(TextItem.Text) .TextStyle(FAppStyle::Get(), TextItem.Style) ]
```

<a id="sym-190114"></a>

## SDataprepEditorViewport::UpdatePerfStats

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 693 · function

```
void SDataprepEditorViewport::UpdatePerfStats()
```

AST с фрагментами · строки 693–713

```
695 Объявляет — FNumberFormattingOptions FormatOptions;
696 Записывает в FormatOptions.MinimumFractionalDigits значение 0
697 Записывает в FormatOptions.MaximumFractionalDigits значение 0
699 Объявляет — extern ENGINE_API float GAverageFPS;
701 Обновляет DrawCallsAccumulator операцией += с GNumDrawCallsRHI[0]
702 Операция — ++CurrentDrawCalls
704 Если (CurrentDrawCalls >= DrawCallsUpdateInterval)
706   Записывает в AverageDrawCalls значение DrawCallsAccumulator / CurrentDrawCalls
707   Записывает в CurrentDrawCalls значение 0
708   Записывает в DrawCallsAccumulator значение 0
711 Вызывает FPSText->SetText(FText::Format(LOCTEXT( "FPS_F", "FPS:  {0}"), FText::AsNumber(GAverageFPS, &FormatOptions)))
712 Вызывает DrawCallsText->SetText(FText::Format(LOCTEXT( "DrawCalls_F", "Num Draw Calls:  {0}"), AverageDrawCalls))
```

<a id="sym-190115"></a>

## SDataprepEditorViewport::BindCommands

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 715 · function

```
void SDataprepEditorViewport::BindCommands()
```

AST · строки 715–797

```
717 Вызывает SEditorViewport::BindCommands()
719 Объявляет — const FDataprepEditorViewportCommands& Commands = FDataprepEditorViewportCommands::Get();
721 Объявляет — TSharedRef<FDataprepEditorViewportClient> EditorViewportClientRef = EditorViewportClient.ToSharedRef();
723 Вызывает CommandList->MapAction( Commands.SetShowGrid, FExecuteAction::CreateSP( EditorViewportClientRef, &FEditorViewportClient::SetShowGrid ), FCanExecuteAction(), FIsActionChecked::CreateSP( EditorViewportClientRef, &FEditorViewportClient::IsSetShowGridChecked ) )
729 Вызывает CommandList->MapAction( Commands.SetShowBounds, FExecuteAction::CreateSP( EditorViewportClientRef, &FEditorViewportClient::ToggleShowBounds ), FCanExecuteAction(), FIsActionChecked::CreateSP(EditorViewportClientRef, &FEditorViewportClient::IsSetShowBoundsChecked ) )
735 Вызывает CommandList->MapAction( Commands.SetShowNaniteFallback, FExecuteAction::CreateSP(this, &SDataprepEditorViewport::ToggleShowNaniteFallback), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDataprepEditorViewport::IsSetShowNaniteFallbackChecked), FIsActionButtonVisible::CreateSP(this, &SDataprepEditorViewport::IsShowNaniteFallbackVisible))
742 Вызывает CommandList->MapAction( Commands.ApplyOriginalMaterial, FExecuteAction::CreateSP( this, &SDataprepEditorViewport::SetRenderingMaterial, ERenderingMaterialType::OriginalRenderingMaterial ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SDataprepEditorViewport::IsRenderingMaterialApplied, ERenderingMaterialType::OriginalRenderingMaterial ) )
748 Вызывает CommandList->MapAction( Commands.ApplyBackFaceMaterial, FExecuteAction::CreateSP( this, &SDataprepEditorViewport::SetRenderingMaterial, ERenderingMaterialType::BackFaceRenderingMaterial ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SDataprepEditorViewport::IsRenderingMaterialApplied, ERenderingMaterialType::BackFaceRenderingMaterial ) )
754 Вызывает CommandList->MapAction( Commands.ApplyXRayMaterial, FExecuteAction::CreateSP( this, &SDataprepEditorViewport::SetRenderingMaterial, ERenderingMaterialType::XRayRenderingMaterial ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SDataprepEditorViewport::IsRenderingMaterialApplied, ERenderingMaterialType::XRayRenderingMaterial ) )
760 Вызывает CommandList->MapAction( Commands.ApplyPerMeshMaterial, FExecuteAction::CreateSP( this, &SDataprepEditorViewport::SetRenderingMaterial, ERenderingMaterialType::PerMeshRenderingMaterial ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SDataprepEditorViewport::IsRenderingMaterialApplied, ERenderingMaterialType::PerMeshRenderingMaterial ) )
766 Вызывает CommandList->MapAction( Commands.ApplyReflectionMaterial, FExecuteAction::CreateSP( this, &SDataprepEditorViewport::SetRenderingMaterial, ERenderingMaterialType::ReflectionRenderingMaterial ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SDataprepEditorViewport::IsRenderingMaterialApplied, ERenderingMaterialType::ReflectionRenderingMaterial ) )
772 Вызывает CommandList->MapAction( Commands.ApplyOutlineSelection, FExecuteAction::CreateSP( this, &SDataprepEditorViewport::SetSelectionMode, ESelectionModeType::OutlineSelectionMode ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SDataprepEditorViewport::IsSetSelectionModeApplied, ESelectionModeType::OutlineSelectionMode ) )
778 Вызывает CommandList->MapAction( Commands.ApplyXRaySelection, FExecuteAction::CreateSP( this, &SDataprepEditorViewport::SetSelectionMode, ESelectionModeType::XRaySelectionMode ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SDataprepEditorViewport::IsSetSelectionModeApplied, ESelectionModeType::XRaySelectionMode ) )
784 Вызывает CommandList->MapAction( Commands.ApplyWireframeMode, FExecuteAction::CreateSP( this, &SDataprepEditorViewport::ToggleWireframeRenderingMode ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SDataprepEditorViewport::IsWireframeRenderingModeOn ) )
790 Ветка препроцессора — #ifdef VIEWPORT_EXPERIMENTAL
791   Вызывает CommandList->MapAction( Commands.ShowOOBs, FExecuteAction::CreateSP( this, &SDataprepEditorViewport::ToggleShowOrientedBox ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SDataprepEditorViewport::IsShowOrientedBoxOn ) )
```

<a id="sym-190116"></a>

## SDataprepEditorViewport::OnGetViewportContentVisibility

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 799 · function

```
EVisibility SDataprepEditorViewport::OnGetViewportContentVisibility() const
```

AST · строки 799–802

```
801 Возвращает EVisibility::Visible/*IsVisible() ? EVisibility::Visible : EVisibility::Collapsed*/
```

<a id="sym-190117"></a>

## SDataprepEditorViewport::OnFocusViewportToSelection

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 804 · function

```
void SDataprepEditorViewport::OnFocusViewportToSelection()
```

AST · строки 804–831

```
806 Если (SelectedPreviewComponents.Num() == 0)
808   Вызывает EditorViewportClient->FocusViewportOnBox( SceneBounds )
809   Завершает вызов без значения
812 Объявляет — FBox SelectionBounds;
813 Вызывает SelectionBounds.Init()
816 Перебор — for( UStaticMeshComponent* SelectedComponent : SelectedPreviewComponents )
818   Если (SelectedComponent != nullptr)
820     Объявляет — const UStaticMesh* StaticMesh = SelectedComponent->GetStaticMesh();
821     Объявляет — const FTransform& ComponentToWorldTransform = SelectedComponent->GetComponentTransform();
822     Обновляет SelectionBounds операцией += с StaticMesh->GetExtendedBounds().GetBox().TransformBy( ComponentToWorldTransform )
826 Объявляет — FVector Center = SelectionBounds.GetCenter();
827 Объявляет — FVector Extents = SelectionBounds.GetExtent() * 1.1f;
828 Вызывает EditorViewportClient->FocusViewportOnBox( FBox(Center - Extents, Center + Extents) )
830 Вызывает SceneViewport->Invalidate()
```

<a id="sym-190118"></a>

## SDataprepEditorViewport::InitializeDefaultMaterials

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 833 · function

```
void SDataprepEditorViewport::InitializeDefaultMaterials()
```

AST · строки 833–935

```
835 Объявляет — auto CreateMaterialFunc = [](FString MaterialName) -> UMaterial* { FSoftObjectPath MaterialSoftPath = FSoftObjectPath(FString("/DataprepEditor/") + MaterialName + "." + MaterialName); if(UMaterial* BaseMaterial = Cast< UMaterial >( MaterialSoftPath.TryLoad() )) { // Temporary solution to fix UE-170536: Duplicate material asset // TODO: Proper solution is to use material instances for the get go. Will be done in future release. UMaterial* Material = DuplicateObject< UMaterial >(BaseMaterial, nullptr); Material->ClearFlags(RF_AllFlags); Material->SetFlags(RF_Transient); return Material; } check(false); return nullptr; };
853 Если (!PreviewMaterial.IsValid())
855   Вызывает TransparentMaterial.Reset()
857   Записывает в PreviewMaterial значение TStrongObjectPtr<UMaterial>( CreateMaterialFunc("PreviewMaterial") )
858   Вызывает check( PreviewMaterial.IsValid() )
860   Вызывает DataprepCorePrivateUtils::CompileMaterial(PreviewMaterial.Get())
863 Если (!TransparentMaterial.IsValid())
865   Записывает в TransparentMaterial значение TStrongObjectPtr<UMaterialInstanceConstant>( NewObject<UMaterialInstanceConstant>( GetTransientPackage(), NAME_None, EObjectFlags::RF_Transient) )
866   Вызывает check( TransparentMaterial.IsValid() )
868   Записывает в TransparentMaterial->Parent значение PreviewMaterial.Get()
870   Записывает в TransparentMaterial->BasePropertyOverrides.bOverride_BlendMode значение true
871   Записывает в TransparentMaterial->BasePropertyOverrides.BlendMode значение BLEND_Translucent
873   Вызывает TransparentMaterial->SetScalarParameterValueEditorOnly( TEXT("Transparency"), 0.75f )
874   Вызывает TransparentMaterial->SetVectorParameterValueEditorOnly( TEXT( "DiffuseColor" ), FLinearColor::Gray )
876   Вызывает DataprepCorePrivateUtils::CompileMaterial(TransparentMaterial.Get())
879 Если (!XRayMaterial.IsValid())
881   Записывает в XRayMaterial значение TStrongObjectPtr<UMaterial>( CreateMaterialFunc("xray_material") )
882   Вызывает check( XRayMaterial.IsValid() )
884   Вызывает DataprepCorePrivateUtils::CompileMaterial(XRayMaterial.Get())
887 Если (!BackFaceMaterial.IsValid())
889   Записывает в BackFaceMaterial значение TStrongObjectPtr<UMaterial>( CreateMaterialFunc("BackFaceMaterial") )
891   Вызывает DataprepCorePrivateUtils::CompileMaterial(BackFaceMaterial.Get())
894 Если (!PerMeshMaterial.IsValid())
896   Вызывает PerMeshMaterialInstances.Empty()
898   Записывает в PerMeshMaterial значение TStrongObjectPtr<UMaterial>( CreateMaterialFunc("PerMeshMaterial") )
899   Вызывает check( PerMeshMaterial.IsValid() )
901   Вызывает DataprepCorePrivateUtils::CompileMaterial(PerMeshMaterial.Get())
904 Если (PerMeshMaterialInstances.Num() == 0)
906   Вызывает PerMeshMaterialInstances.AddDefaulted( sizeof(PerMeshColor) )
909 Цикл — for(int32 Index = 0; Index < PerMeshMaterialInstances.Num(); ++Index)
911   Объявляет — TStrongObjectPtr<UMaterialInstanceConstant>& PerMeshMaterialInstance = PerMeshMaterialInstances[Index];
913   Если (!PerMeshMaterialInstance.IsValid())
915     Записывает в PerMeshMaterialInstance значение TStrongObjectPtr<UMaterialInstanceConstant>( NewObject<UMaterialInstanceConstant>( GetTransientPackage(), NAME_None, EObjectFlags::RF_Transient) )
916     Вызывает check( PerMeshMaterialInstance.IsValid() )
918     Записывает в PerMeshMaterialInstance->Parent значение PerMeshMaterial.Get()
920     Вызывает check( PerMeshMaterialInstance.IsValid() )
922     Вызывает PerMeshMaterialInstance->SetVectorParameterValueEditorOnly( TEXT( "Color" ), FLinearColor( PerMeshColor[Index] ) )
924     Вызывает DataprepCorePrivateUtils::CompileMaterial(PerMeshMaterialInstance.Get())
928 Если (!ReflectionMaterial.IsValid())
930   Записывает в ReflectionMaterial значение TStrongObjectPtr<UMaterial>( CreateMaterialFunc("ReflectionMaterial") )
931   Вызывает check( ReflectionMaterial.IsValid() )
933   Вызывает DataprepCorePrivateUtils::CompileMaterial(ReflectionMaterial.Get())
```

<a id="sym-190119"></a>

## SDataprepEditorViewport::InitializeDefaultMaterials::__anon9dd102000402

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 836 · function

```
UMaterial * SDataprepEditorViewport::InitializeDefaultMaterials::__anon9dd102000402(FString MaterialName)
```

Лямбда AST · строки 836–851

```
835 Захват лямбды — []
837 Объявляет — FSoftObjectPath MaterialSoftPath = FSoftObjectPath(FString("/DataprepEditor/") + MaterialName + "." + MaterialName);
838 Если (UMaterial* BaseMaterial = Cast< UMaterial >( MaterialSoftPath.TryLoad() ))
842   Объявляет — UMaterial* Material = DuplicateObject< UMaterial >(BaseMaterial, nullptr);
843   Вызывает Material->ClearFlags(RF_AllFlags)
844   Вызывает Material->SetFlags(RF_Transient)
846   Возвращает Material
849 Вызывает check(false)
850 Возвращает nullptr
```

<a id="sym-190120"></a>

## SDataprepEditorViewport::ReleaseDefaultMaterials

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 937 · function

```
void SDataprepEditorViewport::ReleaseDefaultMaterials()
```

AST · строки 937–946

```
939 Вызывает PreviewMaterial.Reset()
940 Вызывает XRayMaterial.Reset()
941 Вызывает BackFaceMaterial.Reset()
942 Вызывает ReflectionMaterial.Reset()
943 Вызывает TransparentMaterial.Reset()
944 Вызывает PerMeshMaterialInstances.Empty()
945 Вызывает PerMeshMaterial.Reset()
```

<a id="sym-190121"></a>

## SDataprepEditorViewport::SetSelection

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 948 · function

```
void SDataprepEditorViewport::SetSelection(UStaticMeshComponent * Component)
```

AST · строки 948–953

```
950 Вызывает SelectedPreviewComponents.Empty( 1 )
951 Вызывает SelectedPreviewComponents.Add( Component )
952 Вызывает UpdateSelection()
```

<a id="sym-190122"></a>

## SDataprepEditorViewport::AddToSelection

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 955 · function

```
void SDataprepEditorViewport::AddToSelection(UStaticMeshComponent * Component)
```

AST · строки 955–965

```
957 Объявляет — int32 PrevSelectedCount = SelectedPreviewComponents.Num();
959 Вызывает SelectedPreviewComponents.Add( Component )
961 Если (PrevSelectedCount != SelectedPreviewComponents.Num())
963   Вызывает UpdateSelection()
```

<a id="sym-190123"></a>

## SDataprepEditorViewport::RemoveFromSelection

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 967 · function

```
void SDataprepEditorViewport::RemoveFromSelection(UStaticMeshComponent * Component)
```

AST · строки 967–977

```
969 Объявляет — int32 PrevSelectedCount = SelectedPreviewComponents.Num();
971 Вызывает SelectedPreviewComponents.Remove( Component )
973 Если (PrevSelectedCount != SelectedPreviewComponents.Num())
975   Вызывает UpdateSelection()
```

<a id="sym-190124"></a>

## SDataprepEditorViewport::ClearSelection

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 980 · function

```
void SDataprepEditorViewport::ClearSelection(bool bNotify)
```

AST · строки 980–997

```
982 Если (SelectedPreviewComponents.Num() > 0)
984   Вызывает SelectedPreviewComponents.Empty()
985   Вызывает ApplyRenderingMaterial()
987   Если (bNotify)
989     Объявляет — TSharedPtr<FDataprepEditor> DataprepEditorPtr = DataprepEditor.Pin();
991     Если (DataprepEditorPtr.IsValid())
993       Вызывает DataprepEditorPtr->SetWorldObjectsSelection( TSet<TWeakObjectPtr<UObject>>(), FDataprepEditor::EWorldSelectionFrom::Viewport )
```

<a id="sym-190125"></a>

## SDataprepEditorViewport::SelectActors

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 999 · function

```
void SDataprepEditorViewport::SelectActors(const TArray<AActor * > & SelectedActors)
```

AST · строки 999–1040

```
1002 Если (SelectedActors.Num() == 0)
1004   Вызывает ClearSelection()
1005   Завершает вызов без значения
1008 Объявляет — TArray<UStaticMeshComponent*> NewSelectedPreviewComponents;
1009 Вызывает NewSelectedPreviewComponents.Reserve( SelectedActors.Num() )
1011 Перебор — for(const AActor* SelectedActor : SelectedActors)
1013   Объявляет — TArray<UStaticMeshComponent*> Components;
1014   Вызывает SelectedActor->GetComponents( Components )
1015   Перебор — for( UStaticMeshComponent* SelectedComponent : Components )
1018     Если (SelectedComponent->GetStaticMesh())
1021       Если (UStaticMeshComponent** PreviewComponentPtr = MeshComponentsMapping.Find(SelectedComponent))
1023         Вызывает NewSelectedPreviewComponents.Add( *PreviewComponentPtr )
1029 Если (NewSelectedPreviewComponents.Num() == 0)
1031   Вызывает ClearSelection()
1032   Завершает вызов без значения
1035 Вызывает SelectedPreviewComponents.Empty( NewSelectedPreviewComponents.Num() )
1037 Вызывает SelectedPreviewComponents.Append( MoveTemp( NewSelectedPreviewComponents ) )
1039 Вызывает UpdateSelection(false)
```

<a id="sym-190126"></a>

## SDataprepEditorViewport::SetActorVisibility

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 1042 · function

```
void SDataprepEditorViewport::SetActorVisibility(AActor * SceneActor,bool bInVisibility)
```

AST · строки 1042–1054

```
1044 Объявляет — TArray<UStaticMeshComponent*> SceneComponents;
1045 Вызывает SceneActor->GetComponents(SceneComponents)
1046 Перебор — for (UStaticMeshComponent* SceneComponent : SceneComponents)
1048   Объявляет — UStaticMeshComponent** PreviewComponent = MeshComponentsMapping.Find(SceneComponent);
1049   Если (PreviewComponent)
1051     Вызывает (*PreviewComponent)->SetVisibility(bInVisibility)
```

<a id="sym-190127"></a>

## SDataprepEditorViewport::UpdateSelection

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 1056 · function

```
void SDataprepEditorViewport::UpdateSelection(bool bNotify)
```

AST · строки 1056–1090

```
1058 Объявляет — TSharedPtr<FDataprepEditor> DataprepEditorPtr = DataprepEditor.Pin();
1060 Если (SelectedPreviewComponents.Num() == 0)
1062   Если (DataprepEditorPtr.IsValid())
1064     Вызывает DataprepEditorPtr->SetWorldObjectsSelection( TSet<TWeakObjectPtr<UObject>>(), FDataprepEditor::EWorldSelectionFrom::Viewport )
1067   Вызывает ClearSelection()
1068   Завершает вызов без значения
1072 Вызывает ApplyRenderingMaterial()
1075 Объявляет — TSet<TWeakObjectPtr<UObject>> SelectedActors;
1076 Вызывает SelectedActors.Empty(SelectedPreviewComponents.Num())
1078 Перебор — for(UStaticMeshComponent* SelectedComponent : SelectedPreviewComponents)
1080   Объявляет — UStaticMeshComponent* SceneMeshComponent = MeshComponentsReverseMapping[SelectedComponent];
1081   Вызывает SelectedActors.Emplace(SceneMeshComponent->GetOwner())
1084 Если (DataprepEditorPtr.IsValid() && bNotify)
1086   Вызывает DataprepEditorPtr->SetWorldObjectsSelection( MoveTemp(SelectedActors), FDataprepEditor::EWorldSelectionFrom::Viewport )
1089 Вызывает SceneViewport->Invalidate()
```

<a id="sym-190128"></a>

## SDataprepEditorViewport::IsComponentSelected

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 1092 · function

```
bool SDataprepEditorViewport::IsComponentSelected(const UPrimitiveComponent * InPrimitiveComponent)
```

AST · строки 1092–1096

```
1094 Объявляет — UPrimitiveComponent* PrimitiveComponent = const_cast<UPrimitiveComponent*>(InPrimitiveComponent);
1095 Возвращает SelectedPreviewComponents.Contains( Cast<UCustomStaticMeshComponent>(PrimitiveComponent) ) && CurrentSelectionMode == ESelectionModeType::OutlineSelectionMode
```

<a id="sym-190129"></a>

## SDataprepEditorViewport::SetRenderingMaterial

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 1098 · function

```
void SDataprepEditorViewport::SetRenderingMaterial(ERenderingMaterialType InRenderingMaterialType)
```

AST · строки 1098–1105

```
1100 Если (RenderingMaterialType != InRenderingMaterialType)
1102   Записывает в RenderingMaterialType значение InRenderingMaterialType
1103   Вызывает ApplyRenderingMaterial()
```

<a id="sym-190130"></a>

## SDataprepEditorViewport::ToggleWireframeRenderingMode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 1107 · function

```
void SDataprepEditorViewport::ToggleWireframeRenderingMode()
```

AST · строки 1107–1121

```
1109 Записывает в bWireframeRenderingMode значение !bWireframeRenderingMode
1111 Перебор — for( const TWeakObjectPtr< UStaticMeshComponent >& PreviewMeshComponent : PreviewMeshComponents )
1113   Если (UCustomStaticMeshComponent* CustomComponent = Cast<UCustomStaticMeshComponent>(PreviewMeshComponent))
1115     Записывает в CustomComponent->bForceWireframe значение bWireframeRenderingMode
1116     Вызывает PreviewMeshComponent->MarkRenderStateDirty()
1120 Вызывает SceneViewport->Invalidate()
```

<a id="sym-190131"></a>

## SDataprepEditorViewport::SetSelectionMode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 1123 · function

```
void SDataprepEditorViewport::SetSelectionMode(ESelectionModeType InSelectionMode)
```

AST · строки 1123–1131

```
1125 Если (CurrentSelectionMode != InSelectionMode)
1127   Записывает в CurrentSelectionMode значение InSelectionMode
1129   Вызывает ApplyRenderingMaterial()
```

<a id="sym-190132"></a>

## SDataprepEditorViewport::GetRenderingMaterial

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 1133 · function

```
UMaterialInterface * SDataprepEditorViewport::GetRenderingMaterial(UStaticMeshComponent * PreviewMeshComponent)
```

AST · строки 1133–1168

```
1135 Выбор ветви — switch(RenderingMaterialType)
1137   Ветка ERenderingMaterialType::XRayRenderingMaterial
1139     Возвращает XRayMaterial.Get()
1142   Ветка ERenderingMaterialType::BackFaceRenderingMaterial
1144     Возвращает BackFaceMaterial.Get()
1147   Ветка ERenderingMaterialType::PerMeshRenderingMaterial
1149     Если (UCustomStaticMeshComponent* CustomComponent = Cast<UCustomStaticMeshComponent>(PreviewMeshComponent))
1151       Возвращает PerMeshMaterialInstances[CustomComponent->MeshColorIndex].Get()
1155   Ветка ERenderingMaterialType::ReflectionRenderingMaterial
1157     Возвращает ReflectionMaterial.Get()
1160   Ветка ERenderingMaterialType::OriginalRenderingMaterial
1161   Ветка default
1163     Выходит из ближайшего цикла или switch — break;
1167 Возвращает nullptr
```

<a id="sym-190133"></a>

## SDataprepEditorViewport::ApplyRenderingMaterial

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 1170 · function

```
void SDataprepEditorViewport::ApplyRenderingMaterial()
```

AST · строки 1170–1251

```
1172 Объявляет — auto ApplyMaterial = [&](UStaticMeshComponent* PreviewMeshComponent) { UMaterialInterface* RenderingMaterial = GetRenderingMaterial( PreviewMeshComponent ); UStaticMeshComponent* SceneMeshComponent = MeshComponentsReverseMapping[PreviewMeshComponent]; UStaticMesh* StaticMesh = SceneMeshComponent->GetStaticMesh(); for(int32 Index = 0; Index < StaticMesh->GetStaticMaterials().Num(); ++Index) { UMaterialInterface* MaterialInterface = SceneMeshComponent->GetMaterial(Index); if(MaterialInterface == nullptr) { MaterialInterface = StaticMesh->GetStaticMaterials()[Index].MaterialInterface; } PreviewMeshComponent->SetMaterial( Index, RenderingMaterial ? RenderingMaterial : MaterialInterface ); } PreviewMeshComponent->MarkRenderStateDirty(); };
1195 Если (SelectedPreviewComponents.Num() > 0)
1197   Выбор ветви — switch(CurrentSelectionMode)
1199     Ветка ESelectionModeType::XRaySelectionMode
1202       Перебор — for( const TWeakObjectPtr< UStaticMeshComponent >& PreviewMeshComponentPtr : PreviewMeshComponents )
1204         Если (UStaticMeshComponent* PreviewMeshComponent = PreviewMeshComponentPtr.Get())
1206           Объявляет — UStaticMesh* StaticMesh = PreviewMeshComponent->GetStaticMesh();
1208           Цикл — for(int32 Index = 0; Index < StaticMesh->GetStaticMaterials().Num(); ++Index)
1210             Вызывает PreviewMeshComponent->SetMaterial( Index, TransparentMaterial.Get() )
1213           Вызывает PreviewMeshComponent->MarkRenderStateDirty()
1218       Перебор — for( UStaticMeshComponent* PreviewMeshComponent : SelectedPreviewComponents )
1220         Вызывает ApplyMaterial( PreviewMeshComponent )
1223       Выходит из ближайшего цикла или switch — break;
1225     Ветка default
1226     Ветка ESelectionModeType::OutlineSelectionMode
1228       Перебор — for( const TWeakObjectPtr< UStaticMeshComponent >& PreviewMeshComponentPtr : PreviewMeshComponents )
1230         Если (UStaticMeshComponent* PreviewMeshComponent = PreviewMeshComponentPtr.Get())
1232           Вызывает ApplyMaterial( PreviewMeshComponent )
1236       Выходит из ближайшего цикла или switch — break;
1239 Иначе
1241   Перебор — for( const TWeakObjectPtr< UStaticMeshComponent >& PreviewMeshComponentPtr : PreviewMeshComponents )
1243     Если (UStaticMeshComponent* PreviewMeshComponent = PreviewMeshComponentPtr.Get())
1245       Вызывает ApplyMaterial( PreviewMeshComponent )
1250 Вызывает SceneViewport->Invalidate()
```

<a id="sym-190134"></a>

## SDataprepEditorViewport::ApplyRenderingMaterial::__anon9dd102000502

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 1173 · function

```
SDataprepEditorViewport::ApplyRenderingMaterial::__anon9dd102000502(UStaticMeshComponent* PreviewMeshComponent)
```

Лямбда AST · строки 1173–1193

```
1172 Захват лямбды — [&]
1174 Объявляет — UMaterialInterface* RenderingMaterial = GetRenderingMaterial( PreviewMeshComponent );
1176 Объявляет — UStaticMeshComponent* SceneMeshComponent = MeshComponentsReverseMapping[PreviewMeshComponent];
1178 Объявляет — UStaticMesh* StaticMesh = SceneMeshComponent->GetStaticMesh();
1180 Цикл — for(int32 Index = 0; Index < StaticMesh->GetStaticMaterials().Num(); ++Index)
1182   Объявляет — UMaterialInterface* MaterialInterface = SceneMeshComponent->GetMaterial(Index);
1184   Если (MaterialInterface == nullptr)
1186     Записывает в MaterialInterface значение StaticMesh->GetStaticMaterials()[Index].MaterialInterface
1189   Вызывает PreviewMeshComponent->SetMaterial( Index, RenderingMaterial ? RenderingMaterial : MaterialInterface )
1192 Вызывает PreviewMeshComponent->MarkRenderStateDirty()
```

<a id="sym-190135"></a>

## SDataprepEditorViewport::LoadDefaultSettings

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 1253 · function

```
void SDataprepEditorViewport::LoadDefaultSettings()
```

AST · строки 1253–1314

```
1256 Объявляет — const TCHAR* DataprepViewportSettingProfileName = TEXT("DataprepViewportSetting");
1258 Объявляет — UAssetViewerSettings* DefaultSettings = UAssetViewerSettings::Get();
1259 Вызывает check(DefaultSettings)
1261 Цикл — for(int32 Index = 0; Index < DefaultSettings->Profiles.Num(); ++Index)
1263   Если (DefaultSettings->Profiles[Index].ProfileName == DataprepViewportSettingProfileName)
1265     Записывает в AssetViewerProfileIndex значение Index
1266     Выходит из ближайшего цикла или switch — break;
1271 Если (AssetViewerProfileIndex == INDEX_NONE)
1273   Объявляет — FPreviewSceneProfile Profile = DefaultSettings->Profiles[0];
1275   Записывает в Profile.bSharedProfile значение false
1276   Записывает в Profile.ProfileName значение DataprepViewportSettingProfileName
1277   Записывает в AssetViewerProfileIndex значение DefaultSettings->Profiles.Num()
1279   Вызывает DefaultSettings->Profiles.Add( Profile )
1280   Объявляет — const bool bWarnIfFail = false;
1281   Вызывает DefaultSettings->Save(bWarnIfFail)
1285 Объявляет — FPreviewSceneProfile& DataprepViewportSettingProfile = DefaultSettings->Profiles[AssetViewerProfileIndex];
1288 Объявляет — const FString DataprepEditorIni = FConfigCacheIni::NormalizeConfigIniPath(FString::Printf(TEXT("%s%s/%s.ini"), *FPaths::GeneratedConfigDir(), ANSI_TO_TCHAR(FPlatformProperties::PlatformName()), TEXT("DataprepEditor")));
1290 Объявляет — const TCHAR* ViewportSectionName = TEXT("ViewportSettings");
1291 Если (GConfig->DoesSectionExist( ViewportSectionName, DataprepEditorIni ))
1293   Объявляет — FString EnvironmentCubeMapPath = GConfig->GetStr( ViewportSectionName, TEXT("EnvironmentCubeMap"), DataprepEditorIni);
1295   Если (EnvironmentCubeMapPath != DataprepViewportSettingProfile.EnvironmentCubeMapPath)
1298     Объявляет — FSoftObjectPath EnvironmentCubeMap( EnvironmentCubeMapPath );
1299     Объявляет — UObject* LoadedObject = EnvironmentCubeMap.TryLoad();
1301     Цикл с условием — while (UObjectRedirector* Redirector = Cast<UObjectRedirector>( LoadedObject ))
1303       Записывает в LoadedObject значение Redirector->DestinationObject
1307     Если ( UTextureCube* LoadedTextureCube = Cast<UTextureCube>( LoadedObject ) )
1309       Записывает в DataprepViewportSettingProfile.EnvironmentCubeMapPath значение EnvironmentCubeMapPath
1310       Записывает в DataprepViewportSettingProfile.EnvironmentCubeMap значение LoadedTextureCube
```

<a id="sym-190136"></a>

## SDataprepEditorViewport::SetShowNaniteFallback

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 1316 · function

```
void SDataprepEditorViewport::SetShowNaniteFallback(bool bShow)
```

AST · строки 1316–1334

```
1318 Записывает в bShowNaniteFallbackMenuChecked значение bShow
1320 Перебор — for (const TWeakObjectPtr< UStaticMeshComponent >& PreviewMeshComponentPtr : PreviewMeshComponents)
1322   Если (UCustomStaticMeshComponent* PreviewMeshComponent = Cast<UCustomStaticMeshComponent>(PreviewMeshComponentPtr.Get()))
1324     Объявляет — const UStaticMesh* StaticMesh = PreviewMeshComponent->GetStaticMesh();
1325     Если (StaticMesh && StaticMesh->IsNaniteEnabled())
1327       Записывает в PreviewMeshComponent->bDisplayNaniteFallbackMesh значение bShowNaniteFallbackMenuChecked
1328       Вызывает PreviewMeshComponent->MarkRenderStateDirty()
1333 Вызывает UpdateOverlayText()
```

<a id="sym-190137"></a>

## FDataprepEditorViewportClient::FDataprepEditorViewportClient

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 1340 · function

```
FDataprepEditorViewportClient::FDataprepEditorViewportClient(const TSharedRef<SEditorViewport> & InDataprepEditorViewport,const TSharedRef<FAdvancedPreviewScene> & InPreviewScene)
```

AST · строки 1340–1356

```
1341 Инициализирует — : FEditorViewportClient( nullptr, &InPreviewScene.Get(), InDataprepEditorViewport ) , AdvancedPreviewScene( nullptr ) , DataprepEditorViewport( nullptr )
1345 Вызывает EngineShowFlags.SetSelectionOutline( true )
1347 Если (EditorViewportWidget.IsValid())
1349   Записывает в DataprepEditorViewport значение static_cast<SDataprepEditorViewport*>( EditorViewportWidget.Pin().Get() )
1352 Записывает в AdvancedPreviewScene значение static_cast<FAdvancedPreviewScene*>(PreviewScene)
1353 Вызывает check(AdvancedPreviewScene)
1355 Вызывает AdvancedPreviewScene->SetProfileIndex( SDataprepEditorViewport::AssetViewerProfileIndex )
```

<a id="sym-190138"></a>

## FDataprepEditorViewportClient::InputKey

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 1358 · function

```
bool FDataprepEditorViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

AST · строки 1358–1365

```
1360 Объявляет — bool bHandled = false;
1364 Возвращает bHandled ? true : FEditorViewportClient::InputKey(EventArgs)
```

<a id="sym-190139"></a>

## FDataprepEditorViewportClient::ProcessClick

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 1367 · function

```
void FDataprepEditorViewportClient::ProcessClick(FSceneView & View,HHitProxy * HitProxy,FKey Key,EInputEvent Event,uint32 HitX,uint32 HitY)
```

AST · строки 1367–1419

```
1369 Если (DataprepEditorViewport != nullptr)
1371   Если (HitProxy != nullptr)
1373     Если ( HitProxy->IsA( HActor::StaticGetType() ) )
1376       Если ( UStaticMeshComponent* Component = const_cast<UStaticMeshComponent*>(Cast<UStaticMeshComponent>( ((HActor*)HitProxy)->PrimComponent )))
1379         Если ( DataprepEditorViewport->IsAPreviewComponent(Component) )
1382           Если (Key == EKeys::LeftMouseButton)
1384             Если ( DataprepEditorViewport->IsSelected(Component) )
1386               Если ( IsCtrlPressed() || IsShiftPressed() )
1388                 Вызывает DataprepEditorViewport->RemoveFromSelection(Component)
1391             Иначе
1393               Если ( IsCtrlPressed() || IsShiftPressed() )
1395                 Вызывает DataprepEditorViewport->AddToSelection(Component)
1397               Иначе
1399                 Вызывает DataprepEditorViewport->SetSelection(Component)
1403             Завершает вызов без значения
1410   Иначе
1410     Если (Key == EKeys::LeftMouseButton)
1412       Вызывает DataprepEditorViewport->ClearSelection(true)
1413       Завершает вызов без значения
1418 Вызывает FEditorViewportClient::ProcessClick(View, HitProxy, Key, Event, HitX, HitY )
```

<a id="sym-190140"></a>

## FDataprepEditorViewportClient::DrawCanvas

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 1421 · function

```
void FDataprepEditorViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

AST · строки 1421–1425

```
1423 Вызывает DataprepEditorViewport->UpdatePerfStats()
1424 Вызывает FEditorViewportClient::DrawCanvas(InViewport, View, Canvas)
```

<a id="sym-190141"></a>

## FDataprepEditorViewportClient::Draw

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 1427 · function

```
void FDataprepEditorViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 1427–1467

```
1429 Вызывает FEditorViewportClient::Draw(View, PDI)
1431 Ветка препроцессора — #ifdef VIEWPORT_EXPERIMENTAL
1432   Если (DataprepEditorViewport->IsShowOrientedBoxOn())
1434     Перебор — for(TWeakObjectPtr< UStaticMeshComponent >& ComponentPtr : DataprepEditorViewport->PreviewMeshComponents)
1436       Если (UCustomStaticMeshComponent* MeshComponent = Cast<UCustomStaticMeshComponent>(ComponentPtr.Get()))
1438         Объявляет — FPrototypeOrientedBox& Box = MeshComponent->MeshProperties;
1439         Объявляет — FTransform Transform = MeshComponent->GetComponentToWorld();
1441         Объявляет — FVector Positions[8];
1443         Записывает в Positions[0] значение Transform.TransformPosition(Box.Center + (Box.HalfExtents.X * Box.LocalXAxis) + (Box.HalfExtents.Y * Box.LocalYAxis) + (Box.HalfExtents.Z * Box.LocalZAxis))
1444         Записывает в Positions[1] значение Transform.TransformPosition(Box.Center - (Box.HalfExtents.X * Box.LocalXAxis) + (Box.HalfExtents.Y * Box.LocalYAxis) + (Box.HalfExtents.Z * Box.LocalZAxis))
1445         Записывает в Positions[2] значение Transform.TransformPosition(Box.Center - (Box.HalfExtents.X * Box.LocalXAxis) - (Box.HalfExtents.Y * Box.LocalYAxis) + (Box.HalfExtents.Z * Box.LocalZAxis))
1446         Записывает в Positions[3] значение Transform.TransformPosition(Box.Center + (Box.HalfExtents.X * Box.LocalXAxis) - (Box.HalfExtents.Y * Box.LocalYAxis) + (Box.HalfExtents.Z * Box.LocalZAxis))
1447         Записывает в Positions[4] значение Transform.TransformPosition(Box.Center + (Box.HalfExtents.X * Box.LocalXAxis) + (Box.HalfExtents.Y * Box.LocalYAxis) - (Box.HalfExtents.Z * Box.LocalZAxis))
1448         Записывает в Positions[5] значение Transform.TransformPosition(Box.Center - (Box.HalfExtents.X * Box.LocalXAxis) + (Box.HalfExtents.Y * Box.LocalYAxis) - (Box.HalfExtents.Z * Box.LocalZAxis))
1449         Записывает в Positions[6] значение Transform.TransformPosition(Box.Center - (Box.HalfExtents.X * Box.LocalXAxis) - (Box.HalfExtents.Y * Box.LocalYAxis) - (Box.HalfExtents.Z * Box.LocalZAxis))
1450         Записывает в Positions[7] значение Transform.TransformPosition(Box.Center + (Box.HalfExtents.X * Box.LocalXAxis) - (Box.HalfExtents.Y * Box.LocalYAxis) - (Box.HalfExtents.Z * Box.LocalZAxis))
1452         Объявляет — int32 Indices[24] = { 0, 1, 1, 2, 2, 3, 3, 0, 4, 5, 5, 6, 6, 7, 7, 4, 0, 4, 1, 5, 2, 6, 3, 7 };
1454         Цикл — for(int32 Index = 0; Index < 24; Index += 2)
1456           Вызывает PDI->DrawLine( Positions[Indices[Index + 0]], Positions[Indices[Index + 1]], MeshComponent->bShouldBeInstanced ? FColor( 255, 0, 0 ) : FColor( 255, 255, 0 ), SDPG_World )
1459         Объявляет — FVector TransformedCenter = Transform.TransformPosition(Box.Center);
1460         Вызывает PDI->DrawLine( TransformedCenter, Transform.TransformPosition(Box.Center + /*Box.Moments.X*/10.0f * Box.LocalXAxis), FColor( 0, 0, 255 ), SDPG_World )
1461         Вызывает PDI->DrawLine( TransformedCenter, Transform.TransformPosition(Box.Center + /*Box.Moments.Y*/10.0f * Box.LocalYAxis), FColor( 0, 0, 255 ), SDPG_World )
1462         Вызывает PDI->DrawLine( TransformedCenter, Transform.TransformPosition(Box.Center + /*Box.Moments.Z*/10.0f * Box.LocalZAxis), FColor( 0, 0, 255 ), SDPG_World )
```

<a id="sym-190142"></a>

## FDataprepEditorViewportClient::Draw

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 1469 · function

```
void FDataprepEditorViewportClient::Draw(FViewport * InViewport,FCanvas * InCanvas)
```

Передаёт управление FEditorViewportClient::Draw с аргументами InViewport, InCanvas. Сам вызов записан как отдельная инструкция.

AST · строки 1469–1472

```
1471 Вызывает FEditorViewportClient::Draw(InViewport, InCanvas)
```

<a id="sym-190143"></a>

## SDataprepEditorViewportToolbar::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 1477 · function

```
void SDataprepEditorViewportToolbar::Construct(const FArguments & InArgs,TSharedPtr<class ICommonEditorViewportToolbarInfoProvider> InInfoProvider)
```

AST · строки 1477–1481

```
1480 Вызывает SCommonEditorViewportToolbarBase::Construct(SCommonEditorViewportToolbarBase::FArguments(), InInfoProvider)
```

<a id="sym-190144"></a>

## SDataprepEditorViewportToolbar::GenerateShowMenu

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 1483 · function

```
TSharedRef<SWidget> SDataprepEditorViewportToolbar::GenerateShowMenu() const
```

AST · строки 1483–1500

```
1485 Вызывает GetInfoProvider().OnFloatingButtonClicked()
1487 Объявляет — TSharedRef<SEditorViewport> ViewportRef = GetInfoProvider().GetViewportWidget();
1489 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
1490 Объявляет — FMenuBuilder ShowMenuBuilder(bInShouldCloseWindowAfterMenuSelection, ViewportRef->GetCommandList());
1492 Вызывает ShowMenuBuilder.AddMenuEntry(FDataprepEditorViewportCommands::Get().SetShowGrid)
1493 Вызывает ShowMenuBuilder.AddMenuEntry(FDataprepEditorViewportCommands::Get().SetShowBounds)
1494 Вызывает ShowMenuBuilder.AddMenuEntry(FDataprepEditorViewportCommands::Get().SetShowNaniteFallback)
1499 Возвращает ShowMenuBuilder.MakeWidget()
```

<a id="sym-190145"></a>

## SDataprepEditorViewportToolbar::ExtendLeftAlignedToolbarSlots

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 1502 · function

```
void SDataprepEditorViewportToolbar::ExtendLeftAlignedToolbarSlots(TSharedPtr<SHorizontalBox> MainBoxPtr,TSharedPtr<SViewportToolBar> ParentToolBarPtr) const
```

AST · строки 1502–1540

```
1504 Объявляет — const FMargin ToolbarSlotPadding(2.0f, 2.0f);
1505 Объявляет — const FMargin ToolbarButtonPadding(2.0f, 0.0f);
1506 Объявляет — static const FName DefaultForegroundName("DefaultForeground");
1508 Если (!MainBoxPtr.IsValid())
1510   Завершает вызов без значения
1513 Операция — MainBoxPtr->AddSlot() .AutoWidth() .Padding(ToolbarSlotPadding) [ SNew(SEditorViewportToolbarMenu) .Label( LOCTEXT("DataprepEditor_Rendering", "Rendering") ) .ToolTipText(LOCTEXT("DataprepEditor_RenderingTooltip", "Rendering Options. Use this enable/disable the rendering of types of meshes.")) .ParentToolBar( ParentToolBarPtr ) .Cursor(EMouseCursor::Default) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("RenderingMenuButton"))) .OnGetMenuContent( this, &SDataprepEditorViewportToolbar::GenerateRenderingMenu) ]
1526 Ветка препроцессора — #ifdef VIEWPORT_EXPERIMENTAL
1527   Операция — MainBoxPtr->AddSlot() .AutoWidth() .Padding(ToolbarSlotPadding) [ SNew(SEditorViewportToolbarMenu) .Label( LOCTEXT("DataprepEditor_Experimental", "Experimental") ) .ToolTipText(LOCTEXT("DataprepEditor_ExperimentalTooltip", "Experimental viewing modes or actions.")) .ParentToolBar( ParentToolBarPtr ) .Cursor(EMouseCursor::Default) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ExperimentalMenuButton"))) .OnGetMenuContent( this, &SDataprepEditorViewportToolbar::GenerateExperimentalMenu) ]
```

<a id="sym-190146"></a>

## SDataprepEditorViewportToolbar::IsViewModeSupported

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 1542 · function

```
bool SDataprepEditorViewportToolbar::IsViewModeSupported(EViewModeIndex ViewModeIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1542–1546

```
1545 Возвращает true
```

<a id="sym-190147"></a>

## SDataprepEditorViewportToolbar::GenerateRenderingMenu

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 1548 · function

```
TSharedRef<SWidget> SDataprepEditorViewportToolbar::GenerateRenderingMenu() const
```

AST · строки 1548–1584

```
1550 Объявляет — TSharedPtr<FExtender> MenuExtender = GetInfoProvider().GetExtenders();
1551 Объявляет — TSharedPtr<SEditorViewport> Viewport = GetInfoProvider().GetViewportWidget();
1552 Объявляет — TSharedPtr<FUICommandList> CommandList = Viewport->GetCommandList();
1554 Объявляет — const FDataprepEditorViewportCommands& Commands = FDataprepEditorViewportCommands::Get();
1556 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
1557 Объявляет — FMenuBuilder MenuBuilder(bInShouldCloseWindowAfterMenuSelection, CommandList, MenuExtender);
1559 Вызывает MenuBuilder.PushCommandList( CommandList.ToSharedRef() )
1560 Вызывает MenuBuilder.PushExtender( MenuExtender.ToSharedRef() )
1562 Вызывает MenuBuilder.BeginSection("DataprepEditorViewportRenderingMenu", LOCTEXT("DataprepEditor_RenderingMaterial", "Materials"))
1563 Вызывает MenuBuilder.AddMenuEntry(Commands.ApplyOriginalMaterial)
1564 Вызывает MenuBuilder.AddMenuEntry(Commands.ApplyBackFaceMaterial)
1565 Ветка препроцессора — #ifdef VIEWPORT_EXPERIMENTAL
1566   Вызывает MenuBuilder.AddMenuEntry(Commands.ApplyXRayMaterial)
1568 Вызывает MenuBuilder.AddMenuEntry(Commands.ApplyPerMeshMaterial)
1569 Вызывает MenuBuilder.AddMenuEntry(Commands.ApplyReflectionMaterial)
1570 Вызывает MenuBuilder.EndSection()
1571 Вызывает MenuBuilder.BeginSection("DataprepEditorViewportRenderingMenu", LOCTEXT("DataprepEditor_SelectionMode", "Selection"))
1572 Вызывает MenuBuilder.AddMenuEntry(Commands.ApplyOutlineSelection)
1573 Вызывает MenuBuilder.AddMenuEntry(Commands.ApplyXRaySelection)
1574 Вызывает MenuBuilder.EndSection()
1575 Вызывает MenuBuilder.BeginSection("DataprepEditorViewportRenderingMenu", LOCTEXT("DataprepEditor_RenderingMode", "Modes"))
1576 Вызывает MenuBuilder.AddMenuEntry(Commands.ApplyWireframeMode)
1577 Вызывает MenuBuilder.EndSection()
1580 Вызывает MenuBuilder.PopCommandList()
1581 Вызывает MenuBuilder.PopExtender()
1583 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-190148"></a>

## SDataprepEditorViewport::CreateActor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 1586 · function

```
AActor * SDataprepEditorViewport::CreateActor(USceneComponent * ParentComponent,const TCHAR * ActorName)
```

AST · строки 1586–1606

```
1588 Объявляет — UWorld* PreviewSceneWorld = PreviewScene->GetWorld();
1590 Объявляет — AActor* Actor = PreviewSceneWorld->SpawnActor<AActor>(AActor::StaticClass(), FTransform::Identity);
1592 Если (Actor->GetRootComponent() == nullptr)
1594   Объявляет — USceneComponent* RootComponent = NewObject< USceneComponent >(Actor, USceneComponent::StaticClass(), ActorName, RF_NoFlags);
1595   Вызывает Actor->SetRootComponent(RootComponent)
1598 Если (ParentComponent)
1600   Вызывает Actor->GetRootComponent()->AttachToComponent(ParentComponent, FAttachmentTransformRules::KeepRelativeTransform)
1603 Вызывает Actor->RegisterAllComponents()
1605 Возвращает Actor
```

<a id="sym-190149"></a>

## SDataprepEditorViewportToolbar::GenerateExperimentalMenu

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 1609 · function

```
TSharedRef<SWidget> SDataprepEditorViewportToolbar::GenerateExperimentalMenu() const
```

AST · строки 1609–1634

```
1611 Объявляет — TSharedPtr<FExtender> MenuExtender = GetInfoProvider().GetExtenders();
1612 Объявляет — TSharedPtr<SEditorViewport> Viewport = GetInfoProvider().GetViewportWidget();
1613 Объявляет — TSharedPtr<FUICommandList> CommandList = Viewport->GetCommandList();
1615 Объявляет — const FDataprepEditorViewportCommands& Commands = FDataprepEditorViewportCommands::Get();
1617 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
1618 Объявляет — FMenuBuilder MenuBuilder(bInShouldCloseWindowAfterMenuSelection, CommandList, MenuExtender);
1620 Вызывает MenuBuilder.PushCommandList( CommandList.ToSharedRef() )
1621 Вызывает MenuBuilder.PushExtender( MenuExtender.ToSharedRef() )
1623 Вызывает MenuBuilder.BeginSection("DataprepEditorViewportExperimentalMenu", LOCTEXT("DataprepEditor_Experimental_Viewing", "Viewing"))
1624 Вызывает MenuBuilder.AddMenuEntry(Commands.ShowOOBs)
1625 Вызывает MenuBuilder.EndSection()
1626 Вызывает MenuBuilder.BeginSection("DataprepEditorViewportExperimentalMenu", LOCTEXT("DataprepEditor_Experimental_Actions", "Actions"))
1627 Вызывает MenuBuilder.EndSection()
1630 Вызывает MenuBuilder.PopCommandList()
1631 Вызывает MenuBuilder.PopExtender()
1633 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-190150"></a>

## SDataprepEditorViewport::ToggleShowOrientedBox

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 1636 · function

```
void SDataprepEditorViewport::ToggleShowOrientedBox()
```

AST · строки 1636–1641

```
1638 Записывает в bShowOrientedBox значение !bShowOrientedBox
1640 Вызывает SceneViewport->Invalidate()
```

<a id="sym-190151"></a>

## FDataprepEditorViewportCommands::RegisterCommands

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 1647 · function

```
void FDataprepEditorViewportCommands::RegisterCommands()
```

AST · строки 1647–1672

```
1650 Вызывает UI_COMMAND(SetShowGrid, "Grid", "Displays the viewport grid.", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Control, EKeys::G))
1651 Вызывает UI_COMMAND(SetShowBounds, "Bounds", "Toggles display of the bounds of the selected component.", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Control, EKeys::B))
1652 Вызывает UI_COMMAND(SetShowNaniteFallback, "Nanite Fallback", "Toggles the display of the Nanite fallback mesh.", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Control, EKeys::N))
1655 Вызывает UI_COMMAND(ApplyOriginalMaterial, "None", "Display all meshes with original materials.", EUserInterfaceActionType::RadioButton, FInputChord())
1656 Вызывает UI_COMMAND(ApplyBackFaceMaterial, "BackFace", "Display front face and back face of triangles with different colors.", EUserInterfaceActionType::RadioButton, FInputChord())
1657 Вызывает UI_COMMAND(ApplyXRayMaterial, "XRay", "Use XRay material to render meshes.", EUserInterfaceActionType::RadioButton, FInputChord())
1658 Вызывает UI_COMMAND(ApplyPerMeshMaterial, "MultiColored", "Assign a different color for each rendered mesh.", EUserInterfaceActionType::RadioButton, FInputChord())
1659 Вызывает UI_COMMAND(ApplyReflectionMaterial, "ReflectionLines", "Use reflective material to show lines of reflection.", EUserInterfaceActionType::RadioButton, FInputChord())
1662 Вызывает UI_COMMAND(ApplyOutlineSelection, "Outline", "Outline selected meshes with a colored contour.", EUserInterfaceActionType::RadioButton, FInputChord())
1663 Вызывает UI_COMMAND(ApplyXRaySelection, "XRay", "Use XRay material on non selected meshes.", EUserInterfaceActionType::RadioButton, FInputChord())
1666 Вызывает UI_COMMAND(ApplyWireframeMode, "Wireframe", "Display all meshes in wireframe.", EUserInterfaceActionType::ToggleButton, FInputChord())
1668 Ветка препроцессора — #ifdef VIEWPORT_EXPERIMENTAL
1670   Вызывает UI_COMMAND(ShowOOBs, "OrientedBox", "Display object oriented bounding boxes.", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-190152"></a>

## UCustomStaticMeshComponent::CreateSceneProxy

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 1675 · function

```
FPrimitiveSceneProxy * UCustomStaticMeshComponent::CreateSceneProxy()
```

AST · строки 1675–1713

```
1677 Объявляет — UStaticMesh* Mesh = GetStaticMesh();
1679 Если (Mesh == nullptr || Mesh->GetRenderData() == nullptr)
1681   Возвращает nullptr
1686 Если (ShouldCreateNaniteProxy() && !bDisplayNaniteFallbackMesh)
1688   Возвращает UStaticMeshComponent::CreateSceneProxy()
1691 Объявляет — FSceneInterface* Scene = GetScene();
1692 Объявляет — const EShaderPlatform ShaderPlatform = Scene ? Scene->GetShaderPlatform() : GMaxRHIShaderPlatform;
1693 Если (Mesh->HasValidNaniteData() && Mesh->HasNaniteFallbackMesh(ShaderPlatform))
1695   Вызывает UE_LOGF(LogStaticMesh, Warning, "Unable to create a proxy for StaticMeshComponent [%ls] because it doesn't have a fallback mesh.", *GetFullName())
1696   Возвращает nullptr
1699 Объявляет — const FStaticMeshLODResourcesArray& LODResources = Mesh->GetRenderData()->LODResources;
1700 Если (LODResources.Num() == 0 || LODResources[FMath::Clamp<int32>(Mesh->GetDefaultMinLOD(), 0, LODResources.Num()-1)].VertexBuffers.StaticMeshVertexBuffer.GetNumVertices() == 0)
1702   Вызывает UE_LOGF(LogStaticMesh, Verbose, "Skipping CreateSceneProxy for StaticMeshComponent %ls (LOD problems)", *GetFullName())
1703   Возвращает nullptr
1705 Вызывает LLM_SCOPE(ELLMTag::StaticMesh)
1707 Объявляет — FPrimitiveSceneProxy* Proxy = ::new FStaticMeshSceneProxyExt(this, false);
1708 Ветка препроцессора — #if STATICMESH_ENABLE_DEBUG_RENDERING
1709   Вызывает SendRenderDebugPhysics(Proxy)
1712 Возвращает Proxy
```

<a id="sym-190153"></a>

## DataprepEditor3DPreviewUtils::BuildStaticMeshes

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 1717 · function

```
void DataprepEditor3DPreviewUtils::BuildStaticMeshes(TSet<UStaticMesh * > & StaticMeshes,TArray<UStaticMesh * > & BuiltMeshes)
```

AST · строки 1717–1805

```
1719 Объявляет — ViewportDebug::FTimeLogger LapTimeLogger( TEXT("Building static meshes") );
1721 Вызывает BuiltMeshes.Empty( StaticMeshes.Num() )
1723 Объявляет — TArray< TArray<FMeshBuildSettings> > StaticMeshesSettings;
1724 Вызывает StaticMeshesSettings.Reserve( StaticMeshes.Num() )
1726 Перебор — for(UStaticMesh* StaticMesh : StaticMeshes)
1728   Если (StaticMesh && (!StaticMesh->GetRenderData() || !StaticMesh->GetRenderData()->IsInitialized()))
1730     Вызывает BuiltMeshes.Add( StaticMesh )
1734 Если (BuiltMeshes.Num() > 0)
1736   Объявляет — FScopedSlowTask SlowTask( BuiltMeshes.Num(), LOCTEXT("BuildStaticMeshes_Title", "Building static meshes ...") );
1737   Вызывает SlowTask.MakeDialog(false)
1739   Объявляет — auto ProgressFunction = [&](UStaticMesh* StaticMesh) { SlowTask.EnterProgressFrame(1.f, FText::FromString(FString::Printf(TEXT("Building Static Mesh %s ..."), *StaticMesh->GetName()))); return true; };
1746   Вызывает BuiltMeshes.Sort( [](const UStaticMesh& Lhs, const UStaticMesh& Rhs) { int32 LhsVerticesNum = Lhs.IsMeshDescriptionValid(0) ? Lhs.GetMeshDescription(0)->Vertices().Num() : 0; int32 RhsVerticesNum = Rhs.IsMeshDescriptionValid(0) ? Rhs.GetMeshDescription(0)->Vertices().Num() : 0; return LhsVerticesNum > RhsVerticesNum; } )
1757   Перебор — for (UStaticMesh* StaticMesh : BuiltMeshes)
1759     Объявляет — int32 NumSourceModels = StaticMesh->GetNumSourceModels();
1760     Объявляет — TArray<FMeshBuildSettings> BuildSettings;
1761     Вызывает BuildSettings.Reserve(NumSourceModels)
1763     Цикл — for (int32 LodIndex = 0; LodIndex < NumSourceModels; LodIndex++)
1765       Объявляет — FStaticMeshSourceModel& SourceModel = StaticMesh->GetSourceModel(LodIndex);
1767       Вызывает BuildSettings.Add(SourceModel.BuildSettings)
1769       Записывает в SourceModel.BuildSettings.bGenerateLightmapUVs значение false
1770       Записывает в SourceModel.BuildSettings.bRecomputeNormals значение false
1771       Записывает в SourceModel.BuildSettings.bRecomputeTangents значение false
1772       Записывает в SourceModel.BuildSettings.bBuildReversedIndexBuffer значение false
1775     Вызывает StaticMeshesSettings.Add(MoveTemp(BuildSettings))
1779   Объявляет — ELogVerbosity::Type PrevLogStaticMeshVerbosity = LogStaticMesh.GetVerbosity();
1780   Вызывает LogStaticMesh.SetVerbosity( ELogVerbosity::Error )
1782   Вызывает UStaticMesh::BatchBuild(BuiltMeshes, true, ProgressFunction)
1785   Вызывает LogStaticMesh.SetVerbosity( PrevLogStaticMeshVerbosity )
1787   Цикл — for(int32 Index = 0; Index < BuiltMeshes.Num(); ++Index)
1789     Объявляет — UStaticMesh* StaticMesh = BuiltMeshes[Index];
1790     Объявляет — TArray<FMeshBuildSettings>& PrevBuildSettings = StaticMeshesSettings[Index];
1792     Объявляет — int32 NumSourceModels = StaticMesh->GetNumSourceModels();
1794     Цикл — for(int32 SourceModelIndex = 0; SourceModelIndex < NumSourceModels; ++SourceModelIndex)
1796       Записывает в StaticMesh->GetSourceModel(SourceModelIndex).BuildSettings значение PrevBuildSettings[SourceModelIndex]
1799     Перебор — for ( FStaticMeshLODResources& LODResources : StaticMesh->GetRenderData()->LODResources )
1801       Записывает в LODResources.bHasColorVertexData значение true
```

<a id="sym-190154"></a>

## DataprepEditor3DPreviewUtils::BuildStaticMeshes::__anon9dd102000602

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 1740 · function

```
DataprepEditor3DPreviewUtils::BuildStaticMeshes::__anon9dd102000602(UStaticMesh* StaticMesh)
```

Лямбда AST · строки 1740–1743

```
1739 Захват лямбды — [&]
1741 Вызывает SlowTask.EnterProgressFrame(1.f, FText::FromString(FString::Printf(TEXT("Building Static Mesh %s ..."), *StaticMesh->GetName())))
1742 Возвращает true
```

<a id="sym-190155"></a>

## DataprepEditor3DPreviewUtils::BuildStaticMeshes::__anon9dd102000702

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 1748 · function

```
DataprepEditor3DPreviewUtils::BuildStaticMeshes::__anon9dd102000702(const UStaticMesh& Lhs, const UStaticMesh& Rhs)
```

Лямбда AST · строки 1748–1753

```
1747 Захват лямбды — []
1749 Объявляет — int32 LhsVerticesNum = Lhs.IsMeshDescriptionValid(0) ? Lhs.GetMeshDescription(0)->Vertices().Num() : 0;
1750 Объявляет — int32 RhsVerticesNum = Rhs.IsMeshDescriptionValid(0) ? Rhs.GetMeshDescription(0)->Vertices().Num() : 0;
1752 Возвращает LhsVerticesNum > RhsVerticesNum
```

<a id="sym-190156"></a>

## DataprepEditor3DPreviewUtils::FindMeshComponents

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.cpp, строка 1807 · function

```
void DataprepEditor3DPreviewUtils::FindMeshComponents(const AActor * InActor,TArray<UStaticMeshComponent * > & MeshComponents,bool bRecursive)
```

AST · строки 1807–1830

```
1809 Если (InActor == nullptr)
1811   Завершает вызов без значения
1814 Объявляет — TArray<UStaticMeshComponent*> StaticMeshComponents;
1815 Вызывает InActor->GetComponents( StaticMeshComponents )
1816 Перебор — for(UStaticMeshComponent* StaticMeshComponent : StaticMeshComponents)
1818   Вызывает MeshComponents.Add( StaticMeshComponent )
1821 Если (bRecursive)
1823   Объявляет — TArray<AActor*> Children;
1824   Вызывает InActor->GetAttachedActors( Children )
1825   Перебор — for(AActor* ChildActor : Children)
1827     Вызывает FindMeshComponents( ChildActor, MeshComponents, bRecursive )
```

<a id="sym-190157"></a>

## UCustomStaticMeshComponent::CreateSceneProxy

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 39 · prototype

```
FPrimitiveSceneProxy * UCustomStaticMeshComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0191.md#sym-190152)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface.
```

<a id="sym-190158"></a>

## FDataprepEditorViewportCommands::FDataprepEditorViewportCommands

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 58 · function

```
FDataprepEditorViewportCommands::FDataprepEditorViewportCommands()
```

AST · строки 58–66

```
59 Инициализирует — : TCommands<FDataprepEditorViewportCommands>( TEXT("DataprepEditorViewport"), // Context name for fast lookup NSLOCTEXT( "DataprepEditorViewportCommands", "DataprepEditorViewportText", "Dataprep Editor Viewport"), // Localized context name for displaying NAME_None, // Parent FAppStyle::GetAppStyleSetName() // Icon Style Set )
65 Пустое тело функции.
```

<a id="sym-190159"></a>

## FDataprepEditorViewportCommands::RegisterCommands

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 69 · prototype

```
void FDataprepEditorViewportCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0191.md#sym-190151)

Комментарий исходника

```
TCommand<> interface
```

<a id="sym-190160"></a>

## SDataprepEditorViewportToolbar::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 97 · function

```
SDataprepEditorViewportToolbar::SLATE_BEGIN_ARGS(SDataprepEditorViewportToolbar)
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-190161"></a>

## SDataprepEditorViewportToolbar::SLATE_END_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 98 · prototype

```
SDataprepEditorViewportToolbar::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-190162"></a>

## SDataprepEditorViewportToolbar::GenerateShowMenu

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 103 · prototype

```
TSharedRef<SWidget> SDataprepEditorViewportToolbar::GenerateShowMenu() const
```

[Разбор связанной реализации](symbols-0191.md#sym-190144)

Комментарий исходника

```
SCommonEditorViewportToolbarBase interface
```

<a id="sym-190163"></a>

## SDataprepEditorViewportToolbar::ExtendLeftAlignedToolbarSlots

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 104 · prototype

```
void SDataprepEditorViewportToolbar::ExtendLeftAlignedToolbarSlots(TSharedPtr<SHorizontalBox> MainBoxPtr,TSharedPtr<SViewportToolBar> ParentToolBarPtr) const
```

[Разбор связанной реализации](symbols-0191.md#sym-190145)

<a id="sym-190164"></a>

## SDataprepEditorViewportToolbar::IsViewModeSupported

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 108 · prototype

```
bool SDataprepEditorViewportToolbar::IsViewModeSupported(EViewModeIndex ViewModeIndex) const
```

[Разбор связанной реализации](symbols-0191.md#sym-190146)

Комментарий исходника

```
SViewportToolBar interface
```

<a id="sym-190165"></a>

## SDataprepEditorViewportToolbar::GenerateRenderingMenu

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 113 · prototype

```
TSharedRef<SWidget> SDataprepEditorViewportToolbar::GenerateRenderingMenu() const
```

[Разбор связанной реализации](symbols-0191.md#sym-190147)

Комментарий исходника

```
Generates the toolbar rendering menu content
```

<a id="sym-190166"></a>

## SDataprepEditorViewportToolbar::GenerateExperimentalMenu

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 117 · prototype

```
TSharedRef<SWidget> SDataprepEditorViewportToolbar::GenerateExperimentalMenu() const
```

[Разбор связанной реализации](symbols-0191.md#sym-190149)

Комментарий исходника

```
Generates the toolbar experimental menu content
```

<a id="sym-190167"></a>

## FDataprepEditorViewportClient::FDataprepEditorViewportClient

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 124 · prototype

```
FDataprepEditorViewportClient::FDataprepEditorViewportClient(const TSharedRef<SEditorViewport> & InDataprepEditorViewport,const TSharedRef<FAdvancedPreviewScene> & InPreviewScene)
```

[Разбор связанной реализации](symbols-0191.md#sym-190137)

<a id="sym-190168"></a>

## FDataprepEditorViewportClient::~FDataprepEditorViewportClient

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 125 · function

```
FDataprepEditorViewportClient::~FDataprepEditorViewportClient()
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-190169"></a>

## FDataprepEditorViewportClient::InputKey

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 128 · prototype

```
bool FDataprepEditorViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-0191.md#sym-190138)

Комментарий исходника

```
FEditorViewportClient interface
```

<a id="sym-190170"></a>

## FDataprepEditorViewportClient::ProcessClick

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 129 · prototype

```
void FDataprepEditorViewportClient::ProcessClick(class FSceneView & View,class HHitProxy * HitProxy,FKey Key,EInputEvent Event,uint32 HitX,uint32 HitY)
```

[Разбор связанной реализации](symbols-0191.md#sym-190139)

<a id="sym-190171"></a>

## FDataprepEditorViewportClient::DrawCanvas

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 130 · prototype

```
void FDataprepEditorViewportClient::DrawCanvas(FViewport & InViewport,FSceneView & View,FCanvas & Canvas)
```

[Разбор связанной реализации](symbols-0191.md#sym-190140)

<a id="sym-190172"></a>

## FDataprepEditorViewportClient::Draw

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 134 · prototype

```
void FDataprepEditorViewportClient::Draw(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0191.md#sym-190141)

Комментарий исходника

```
FViewElementDrawer interface
```

<a id="sym-190173"></a>

## FDataprepEditorViewportClient::Draw

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 135 · prototype

```
void FDataprepEditorViewportClient::Draw(FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0191.md#sym-190142)

<a id="sym-190174"></a>

## SDataprepEditorViewport::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 150 · function

```
SDataprepEditorViewport::SLATE_BEGIN_ARGS(SDataprepEditorViewport)
```

AST · строки 150–150

```
150 Пустое тело функции.
```

<a id="sym-190175"></a>

## SDataprepEditorViewport::SLATE_ARGUMENT

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 151 · prototype

```
SDataprepEditorViewport::SLATE_ARGUMENT(UWorld *,WorldToPreview)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-190176"></a>

## SDataprepEditorViewport::SDataprepEditorViewport

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 156 · prototype

```
SDataprepEditorViewport::SDataprepEditorViewport()
```

[Разбор связанной реализации](symbols-0191.md#sym-190098)

<a id="sym-190177"></a>

## SDataprepEditorViewport::~SDataprepEditorViewport

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 157 · prototype

```
SDataprepEditorViewport::~SDataprepEditorViewport()
```

[Разбор связанной реализации](symbols-0191.md#sym-190099)

<a id="sym-190178"></a>

## SDataprepEditorViewport::UpdateScene

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 160 · prototype

```
void SDataprepEditorViewport::UpdateScene()
```

[Разбор связанной реализации](symbols-0191.md#sym-190104)

Комментарий исходника

```
UpdateScene the viewport with the current content of the editor's preview world
```

<a id="sym-190179"></a>

## SDataprepEditorViewport::FocusViewportOnScene

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 163 · prototype

```
void SDataprepEditorViewport::FocusViewportOnScene()
```

[Разбор связанной реализации](symbols-0191.md#sym-190106)

Комментарий исходника

```
Move the camera so that we can see the full scene
```

<a id="sym-190180"></a>

## SDataprepEditorViewport::ClearScene

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 166 · prototype

```
void SDataprepEditorViewport::ClearScene()
```

[Разбор связанной реализации](symbols-0191.md#sym-190102)

Комментарий исходника

```
Delete all the rendering data created by the viewport for display
```

<a id="sym-190181"></a>

## SDataprepEditorViewport::GetViewportWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 169 · prototype

```
TSharedRef<class SEditorViewport> SDataprepEditorViewport::GetViewportWidget()
```

[Разбор связанной реализации](symbols-0191.md#sym-190107)

Комментарий исходника

```
ICommonEditorViewportToolbarInfoProvider interface
```

<a id="sym-190182"></a>

## SDataprepEditorViewport::GetExtenders

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 170 · prototype

```
TSharedPtr<FExtender> SDataprepEditorViewport::GetExtenders() const
```

[Разбор связанной реализации](symbols-0191.md#sym-190108)

<a id="sym-190183"></a>

## SDataprepEditorViewport::OnFloatingButtonClicked

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 171 · prototype

```
void SDataprepEditorViewport::OnFloatingButtonClicked()
```

[Разбор связанной реализации](symbols-0191.md#sym-190109)

<a id="sym-190184"></a>

## SDataprepEditorViewport::SelectActors

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 174 · prototype

```
void SDataprepEditorViewport::SelectActors(const TArray<AActor * > & SelectedActors)
```

[Разбор связанной реализации](symbols-0191.md#sym-190125)

<a id="sym-190185"></a>

## SDataprepEditorViewport::SetActorVisibility

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 177 · prototype

```
void SDataprepEditorViewport::SetActorVisibility(AActor * SceneActor,bool bInVisibility)
```

[Разбор связанной реализации](symbols-0191.md#sym-190126)

Комментарий исходника

```
Change visibility of preview mesh components
```

<a id="sym-190186"></a>

## SDataprepEditorViewport::LoadDefaultSettings

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 180 · prototype

```
void SDataprepEditorViewport::LoadDefaultSettings()
```

[Разбор связанной реализации](symbols-0191.md#sym-190135)

Комментарий исходника

```
Load the settings affecting the viewport, i.e. environment map
```

<a id="sym-190187"></a>

## SDataprepEditorViewport::ReleaseDefaultMaterials

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 183 · prototype

```
void SDataprepEditorViewport::ReleaseDefaultMaterials()
```

[Разбор связанной реализации](symbols-0191.md#sym-190120)

Комментарий исходника

```
Release the materials used for the different rendering options in the viewport
```

<a id="sym-190188"></a>

## SDataprepEditorViewport::GetDrawCallsAverage

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 185 · function

```
int32 SDataprepEditorViewport::GetDrawCallsAverage() const
```

AST · строки 185–188

```
187 Возвращает AverageDrawCalls
```

<a id="sym-190189"></a>

## SDataprepEditorViewport::MakeEditorViewportClient

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 192 · prototype

```
TSharedRef<FEditorViewportClient> SDataprepEditorViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0191.md#sym-190110)

Комментарий исходника

```
SEditorViewport interface
```

<a id="sym-190190"></a>

## SDataprepEditorViewport::OnGetViewportContentVisibility

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 193 · prototype

```
EVisibility SDataprepEditorViewport::OnGetViewportContentVisibility() const
```

[Разбор связанной реализации](symbols-0191.md#sym-190116)

<a id="sym-190191"></a>

## SDataprepEditorViewport::BindCommands

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 194 · prototype

```
void SDataprepEditorViewport::BindCommands()
```

[Разбор связанной реализации](symbols-0191.md#sym-190115)

<a id="sym-190192"></a>

## SDataprepEditorViewport::OnFocusViewportToSelection

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 195 · prototype

```
void SDataprepEditorViewport::OnFocusViewportToSelection()
```

[Разбор связанной реализации](symbols-0191.md#sym-190117)

<a id="sym-190193"></a>

## SDataprepEditorViewport::BuildViewportToolbar

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 196 · prototype

```
TSharedPtr<SWidget> SDataprepEditorViewport::BuildViewportToolbar()
```

[Разбор связанной реализации](symbols-0191.md#sym-190111)

<a id="sym-190194"></a>

## SDataprepEditorViewport::PopulateViewportOverlays

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 197 · prototype

```
void SDataprepEditorViewport::PopulateViewportOverlays(TSharedRef<SOverlay> Overlay)
```

[Разбор связанной реализации](symbols-0191.md#sym-190112)

<a id="sym-190195"></a>

## SDataprepEditorViewport::FOverlayTextItem::FOverlayTextItem

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 228 · function

```
SDataprepEditorViewport::FOverlayTextItem::FOverlayTextItem(const FText & InText,const FName & InStyle="TextBlock.ShadowedText")
```

AST · строки 228–230

```
229 Инициализирует — : Text(InText), Style(InStyle)
230 Пустое тело функции.
```

<a id="sym-190196"></a>

## SDataprepEditorViewport::IsAPreviewComponent

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 237 · function

```
bool SDataprepEditorViewport::IsAPreviewComponent(const UStaticMeshComponent * Component) const
```

Возвращает результат MeshComponentsReverseMapping.Contains с аргументами  Component . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–237

```
237 Возвращает MeshComponentsReverseMapping.Contains( Component )
```

<a id="sym-190197"></a>

## SDataprepEditorViewport::ClearSelection

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 240 · prototype

```
void SDataprepEditorViewport::ClearSelection(bool bNotify=false)
```

[Разбор связанной реализации](symbols-0191.md#sym-190124)

Комментарий исходника

```
Clear the selection and if required notify
```

<a id="sym-190198"></a>

## SDataprepEditorViewport::SetSelection

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 243 · prototype

```
void SDataprepEditorViewport::SetSelection(UStaticMeshComponent * Component)
```

[Разбор связанной реализации](symbols-0191.md#sym-190121)

Комментарий исходника

```
Set the selection to this preview mesh component and calls UpdateSelection
```

<a id="sym-190199"></a>

## SDataprepEditorViewport::AddToSelection

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 246 · prototype

```
void SDataprepEditorViewport::AddToSelection(UStaticMeshComponent * Component)
```

[Разбор связанной реализации](symbols-0191.md#sym-190122)

Комментарий исходника

```
Add this preview mesh component to the selection and calls UpdateSelection
```

<a id="sym-190200"></a>

## SDataprepEditorViewport::RemoveFromSelection

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 249 · prototype

```
void SDataprepEditorViewport::RemoveFromSelection(UStaticMeshComponent * Component)
```

[Разбор связанной реализации](symbols-0191.md#sym-190123)

Комментарий исходника

```
Remove this preview mesh component from the selection and calls UpdateSelection
```

<a id="sym-190201"></a>

## SDataprepEditorViewport::IsSelected

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 252 · function

```
bool SDataprepEditorViewport::IsSelected(UStaticMeshComponent * Component) const
```

Возвращает результат SelectedPreviewComponents.Contains с аргументами  Component . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–252

```
252 Возвращает SelectedPreviewComponents.Contains( Component )
```

<a id="sym-190202"></a>

## SDataprepEditorViewport::UpdateSelection

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 258 · prototype

```
void SDataprepEditorViewport::UpdateSelection(bool bNotify=true)
```

[Разбор связанной реализации](symbols-0191.md#sym-190127)

Комментарий исходника

```
Applies the selection material on all selected mesh components.
If none is selected, applies current rendering material
```

<a id="sym-190203"></a>

## SDataprepEditorViewport::InitializeDefaultMaterials

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 261 · prototype

```
void SDataprepEditorViewport::InitializeDefaultMaterials()
```

[Разбор связанной реализации](symbols-0191.md#sym-190118)

Комментарий исходника

```
Initialize the materials used for the different rendering options
```

<a id="sym-190204"></a>

## SDataprepEditorViewport::SetRenderingMaterial

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 264 · prototype

```
void SDataprepEditorViewport::SetRenderingMaterial(ERenderingMaterialType InRenderingMaterial)
```

[Разбор связанной реализации](symbols-0191.md#sym-190129)

Комментарий исходника

```
Set the material to apply on the preview mesh components
```

<a id="sym-190205"></a>

## SDataprepEditorViewport::IsRenderingMaterialApplied

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 267 · function

```
bool SDataprepEditorViewport::IsRenderingMaterialApplied(ERenderingMaterialType InRenderingMaterialType) const
```

Результат определяет оператор == для левого операнда RenderingMaterialType и правого операнда InRenderingMaterialType.

AST · строки 267–270

```
269 Возвращает RenderingMaterialType == InRenderingMaterialType
```

<a id="sym-190206"></a>

## SDataprepEditorViewport::ApplyRenderingMaterial

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 275 · prototype

```
void SDataprepEditorViewport::ApplyRenderingMaterial()
```

[Разбор связанной реализации](symbols-0191.md#sym-190133)

Комментарий исходника

```
Modifies materials used on all the preview static mesh components based on value of RenderingMaterialType
```

<a id="sym-190207"></a>

## SDataprepEditorViewport::GetRenderingMaterial

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 282 · prototype

```
UMaterialInterface * SDataprepEditorViewport::GetRenderingMaterial(UStaticMeshComponent * PreviewMeshComponent)
```

[Разбор связанной реализации](symbols-0191.md#sym-190132)

Комментарий исходника

```
Returns a pointer to the material interface to used on a preview static mesh component based on value of RenderingMaterialType
@param PreviewMeshComponent	The preview static mesh component
@remark Returns null pointer if RenderingMaterialType is equal to ERenderingMaterialType::OriginalRenderingMaterial
```

<a id="sym-190208"></a>

## SDataprepEditorViewport::ToggleWireframeRenderingMode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 284 · prototype

```
void SDataprepEditorViewport::ToggleWireframeRenderingMode()
```

[Разбор связанной реализации](symbols-0191.md#sym-190130)

<a id="sym-190209"></a>

## SDataprepEditorViewport::IsWireframeRenderingModeOn

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 286 · function

```
bool SDataprepEditorViewport::IsWireframeRenderingModeOn()
```

AST · строки 286–286

```
286 Возвращает bWireframeRenderingMode
```

<a id="sym-190210"></a>

## SDataprepEditorViewport::UpdateOverlayText

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 288 · prototype

```
void SDataprepEditorViewport::UpdateOverlayText()
```

[Разбор связанной реализации](symbols-0191.md#sym-190113)

<a id="sym-190211"></a>

## SDataprepEditorViewport::UpdatePerfStats

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 290 · prototype

```
void SDataprepEditorViewport::UpdatePerfStats()
```

[Разбор связанной реализации](symbols-0191.md#sym-190114)

<a id="sym-190212"></a>

## SDataprepEditorViewport::ToggleShowOrientedBox

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 293 · prototype

```
void SDataprepEditorViewport::ToggleShowOrientedBox()
```

[Разбор связанной реализации](symbols-0191.md#sym-190150)

<a id="sym-190213"></a>

## SDataprepEditorViewport::IsShowOrientedBoxOn

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 295 · function

```
bool SDataprepEditorViewport::IsShowOrientedBoxOn()
```

AST · строки 295–295

```
295 Возвращает bShowOrientedBox
```

<a id="sym-190214"></a>

## SDataprepEditorViewport::SetSelectionMode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 299 · prototype

```
void SDataprepEditorViewport::SetSelectionMode(ESelectionModeType InSelectionMode)
```

[Разбор связанной реализации](symbols-0191.md#sym-190131)

Комментарий исходника

```
Set the selection mode
```

<a id="sym-190215"></a>

## SDataprepEditorViewport::IsSetSelectionModeApplied

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 302 · function

```
bool SDataprepEditorViewport::IsSetSelectionModeApplied(ESelectionModeType InSelectionMode)
```

Результат определяет оператор == для левого операнда InSelectionMode и правого операнда CurrentSelectionMode.

AST · строки 302–302

```
302 Возвращает InSelectionMode == CurrentSelectionMode
```

<a id="sym-190216"></a>

## SDataprepEditorViewport::IsComponentSelected

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 305 · prototype

```
bool SDataprepEditorViewport::IsComponentSelected(const UPrimitiveComponent * PrimitiveComponent)
```

[Разбор связанной реализации](symbols-0191.md#sym-190128)

Комментарий исходника

```
Returns true if the given primitive component is part of the selection set
```

<a id="sym-190217"></a>

## SDataprepEditorViewport::SetShowNaniteFallback

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 308 · prototype

```
void SDataprepEditorViewport::SetShowNaniteFallback(bool bShow)
```

[Разбор связанной реализации](symbols-0191.md#sym-190136)

Комментарий исходника

```
Sets the show Nanite flag
```

<a id="sym-190218"></a>

## SDataprepEditorViewport::ToggleShowNaniteFallback

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 311 · function

```
void SDataprepEditorViewport::ToggleShowNaniteFallback()
```

Передаёт управление SetShowNaniteFallback с аргументами !bShowNaniteFallbackMenuChecked. Сам вызов записан как отдельная инструкция.

AST · строки 311–311

```
311 Вызывает SetShowNaniteFallback(!bShowNaniteFallbackMenuChecked)
```

<a id="sym-190219"></a>

## SDataprepEditorViewport::IsSetShowNaniteFallbackChecked

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 314 · function

```
bool SDataprepEditorViewport::IsSetShowNaniteFallbackChecked() const
```

AST · строки 314–314

```
314 Возвращает bShowNaniteFallbackMenuChecked
```

<a id="sym-190220"></a>

## SDataprepEditorViewport::IsShowNaniteFallbackVisible

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 317 · function

```
bool SDataprepEditorViewport::IsShowNaniteFallbackVisible() const
```

AST · строки 317–317

```
317 Возвращает bCanShowNaniteFallbackMenu
```

<a id="sym-190221"></a>

## SDataprepEditorViewport::CreateActor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepEditorViewport.h, строка 319 · prototype

```
AActor * SDataprepEditorViewport::CreateActor(USceneComponent * ParentComponent,const TCHAR * ActorName)
```

[Разбор связанной реализации](symbols-0191.md#sym-190148)

<a id="sym-190222"></a>

## SDataprepPaletteExpanderArrow::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.cpp, строка 39 · function

```
SDataprepPaletteExpanderArrow::SLATE_BEGIN_ARGS(SDataprepPaletteExpanderArrow)
```

AST · строки 39–44

```
40 Инициализирует — : _StyleSet(&FCoreStyle::Get()) , _IndentAmount(10) , _BaseIndentLevel(0) , _ShouldDrawWires(false)
44 Пустое тело функции.
```

<a id="sym-190223"></a>

## SDataprepPaletteExpanderArrow::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.cpp, строка 55 · function

```
void SDataprepPaletteExpanderArrow::Construct(const FArguments & InArgs,const FCustomExpanderData & ActionMenuData)
```

AST · строки 55–92

```
57 Записывает в OwnerRowPtr значение ActionMenuData.TableRow
58 Если (!ActionMenuData.RowAction.IsValid())
60   Записывает в OwnerRowPtr значение ActionMenuData.TableRow
61   Записывает в StyleSet значение InArgs._StyleSet
62   Вызывает SetIndentAmount(InArgs._IndentAmount)
63   Вызывает SetBaseIndentLevel(InArgs._BaseIndentLevel)
64   Вызывает ShouldDrawWires.Assign(*this, InArgs._ShouldDrawWires)
66   Операция — ChildSlot .Padding( FMargin( 3.0f, 12.0f, 4.0f, 9.0f ) ) [ SAssignNew(ExpanderArrow, SButton) .ButtonStyle( FCoreStyle::Get(), "NoBorder" ) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ClickMethod( EButtonClickMethod::MouseDown ) .OnClicked( this, &SDataprepPaletteExpanderArrow::OnArrowClicked ) .ContentPadding(0.f) .ForegroundColor( FSlateColor::UseForeground() ) .IsFocusable( false ) [ SNew(SImage) .Image( this, &SDataprepPaletteExpanderArrow::GetExpanderImage ) .ColorAndOpacity( FSlateColor::UseForeground() ) ] ]
85 Иначе
87   Операция — ChildSlot [ SNullWidget::NullWidget ]
```

<a id="sym-190224"></a>

## SDataprepPalette::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.cpp, строка 95 · function

```
void SDataprepPalette::Construct(const FArguments & InArgs)
```

AST · строки 95–258

```
98 Объявляет — FEditorWidgetsModule& EditorWidgetsModule = FModuleManager::LoadModuleChecked< FEditorWidgetsModule >( "EditorWidgets" );
99 Объявляет — TSharedRef< SWidget > AssetDiscoveryIndicator = EditorWidgetsModule.CreateAssetDiscoveryIndicator( EAssetDiscoveryIndicatorScaleMode::Scale_Vertical );
102 Записывает в AllCategory значение LOCTEXT("All Category", "All")
103 Записывает в SelectorsCategory значение FDataprepFilterMenuActionCollector::FilterCategory
104 Записывает в OperationsCategory значение FDataprepOperationMenuActionCollector::OperationCategory
106 Вызывает SAssignNew(FilterBox, SSearchBox) .OnTextChanged(this, &SDataprepPalette::OnFilterTextChanged)
109 Операция — this->ChildSlot [ SNew(SVerticalBox) // Path and history +SVerticalBox::Slot() .AutoHeight() .Padding( 0, 0, 0, 0 ) [ SNew( SWrapBox ) .UseAllottedSize( true ) .InnerSlotPadding( FVector2D( 5, 2 ) ) + SWrapBox::Slot() .FillLineWhenSizeLessThan( 600 ) .FillEmptySpace( true ) .Padding( 3, 3, 3, 0 ) [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .AutoWidth() .Padding( FMargin( 2 ) ) [ SNew( SHorizontalBox ) // Add New + SHorizontalBox::Slot() .AutoWidth() .VAlign( VAlign_Center ) .HAlign( HAlign_Left ) [ SNew( SComboButton ) .ComboButtonStyle( FAppStyle::Get(), "ToolbarComboButton" ) .ButtonStyle(FAppStyle::Get(), "FlatButton.Success") .ForegroundColor(FLinearColor::White) .ContentPadding(FMargin(6, 2)) .OnGetMenuContent_Lambda( [this]{ return ConstructAddActionMenu(); } ) .HasDownArrow(false) .ButtonContent() [ SNew( SHorizontalBox ) // New Icon + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "NormalText.Important") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) .Text(FEditorFontGlyphs::File) ] // New Text + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4, 0, 0, 0) [ SNew( STextBlock ) .TextStyle( FAppStyle::Get(), "NormalText.Important" ) .Text( LOCTEXT( "AddNewButton", "Add New" ) ) ] // Down Arrow + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(4, 0, 0, 0) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "NormalText.Important") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) .Text(FEditorFontGlyphs::Caret_Down) ] ] ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(2, 0, 2, 0) [ FilterBox.ToSharedRef() ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0,0,0,0) [ SNew(SBox) .HeightOverride(2.0f) [ SNew(SImage) .Image(new FSlateColorBrush(FLinearColor( FColor( 34, 34, 34) ) ) ) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SBorder) .Padding(2.0f) .BorderImage( FAppStyle::GetBrush("ToolPanel.GroupBorder") ) [ SNew(SVerticalBox) // Content list + SVerticalBox::Slot() [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(GraphActionMenu, SGraphActionMenu) .OnGetFilterText(this, &SDataprepPalette::GetFilterText) .OnActionDragged( this, &SDataprepPalette::OnActionDragged ) .OnCreateCustomRowExpander( this, &SDataprepPalette::OnCreateCustomRowExpander ) .OnCreateWidgetForAction( this, &SDataprepPalette::OnCreateWidgetForAction ) .OnCollectAllActions( this, &SDataprepPalette::CollectAllActions ) .OnContextMenuOpening(this, &SDataprepPalette::OnContextMenuOpening) .AutoExpandActionMenu( true ) .OnGetSectionTitle( this, &SDataprepPalette::OnGetSectionTitle ) ] + SOverlay::Slot() .HAlign( HAlign_Fill ) .VAlign( VAlign_Bottom ) .Padding(FMargin(24, 0, 24, 0)) [ // Asset discovery indicator AssetDiscoveryIndicator ] ] ] ] ]
253 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked< FAssetRegistryModule >( TEXT("AssetRegistry") );
254 Вызывает AssetRegistryModule.Get().OnFilesLoaded().AddSP( this, &SDataprepPalette::RefreshActionsList, true )
255 Вызывает AssetRegistryModule.Get().OnAssetAdded().AddSP( this, &SDataprepPalette::AddAssetFromAssetRegistry )
256 Вызывает AssetRegistryModule.Get().OnAssetRemoved().AddSP( this, &SDataprepPalette::RemoveAssetFromRegistry )
257 Вызывает AssetRegistryModule.Get().OnAssetRenamed().AddSP( this, &SDataprepPalette::RenameAssetFromRegistry )
```

<a id="sym-190225"></a>

## SDataprepPalette::Construct::__anonbdbd05080102

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.cpp, строка 146 · function

```
SDataprepPalette::Construct::__anonbdbd05080102
```

Лямбда AST · строки 146–146

```
146 Захват лямбды — [this]
146 Возвращает ConstructAddActionMenu()
```

<a id="sym-190226"></a>

## SDataprepPalette::CreateBackground

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.cpp, строка 260 · function

```
TSharedRef<SWidget> SDataprepPalette::CreateBackground(const TAttribute<FSlateColor> & InColorAndOpacity)
```

AST · строки 260–272

```
262 Возвращает SNew(SOverlay) +SOverlay::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .Padding(0.f) [ SNew(SImage) .ColorAndOpacity(InColorAndOpacity) .Image(FDataprepEditorStyle::GetBrush( "DataprepEditor.Node.Body" )) ]
```

<a id="sym-190227"></a>

## SDataprepPalette::OnGetSectionTitle

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.cpp, строка 274 · function

```
FText SDataprepPalette::OnGetSectionTitle(int32 InSection)
```

AST · строки 274–294

```
276 Объявляет — FText SectionTitle;
278 Выбор ветви — switch (InSection)
280   Ветка DataprepMenuActionCollectorUtils::EDataprepMenuActionCategory::Filter
281     Записывает в SectionTitle значение LOCTEXT("FilterTitle", "Filter")
282     Выходит из ближайшего цикла или switch — break;
283   Ветка DataprepMenuActionCollectorUtils::EDataprepMenuActionCategory::SelectionTransform
284     Записывает в SectionTitle значение LOCTEXT("SelectionTransformTitle", "Selection Transform")
285     Выходит из ближайшего цикла или switch — break;
286   Ветка DataprepMenuActionCollectorUtils::EDataprepMenuActionCategory::Operation
287     Записывает в SectionTitle значение LOCTEXT("OperationTitle", "Operation")
288     Выходит из ближайшего цикла или switch — break;
289 Операция — ;
291 Вызывает check(!SectionTitle.IsEmpty())
293 Возвращает SectionTitle
```

<a id="sym-190228"></a>

## SDataprepPalette::OnGetWidgetColor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.cpp, строка 296 · function

```
FSlateColor SDataprepPalette::OnGetWidgetColor(FLinearColor InDefaultColor,FIsSelected InIsActionSelectedDelegate)
```

AST · строки 296–303

```
298 Если (InIsActionSelectedDelegate.IsBound() && InIsActionSelectedDelegate.Execute())
300   Возвращает InDefaultColor + FColor(90, 90, 90)
302 Возвращает InDefaultColor
```

<a id="sym-190229"></a>

## SDataprepPalette::OnCreateWidgetForAction

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.cpp, строка 305 · function

```
TSharedRef<SWidget> SDataprepPalette::OnCreateWidgetForAction(FCreateWidgetForActionData * const InCreateData)
```

AST · строки 305–402

```
307 Объявляет — FText Category;
309 Объявляет — FLinearColor OutlineColor;
310 Объявляет — FLinearColor BodyColor = FColor(91, 91, 91);
312 Если ( TSharedPtr<FDataprepSchemaAction> DataprepSchemaAction = StaticCastSharedPtr<FDataprepSchemaAction>( InCreateData->Action ) )
314   Записывает в Category значение FText::Format(LOCTEXT("DataprepSchemaActionCategory", "({0})"), DataprepSchemaAction->ActionCategory)
316   Выбор ветви — switch ( DataprepSchemaAction->GetSectionID() )
318     Ветка DataprepMenuActionCollectorUtils::EDataprepMenuActionCategory::Filter
319       Записывает в OutlineColor значение FDataprepEditorStyle::GetColor("DataprepActionStep.Filter.OutlineColor")
320       Выходит из ближайшего цикла или switch — break;
321     Ветка DataprepMenuActionCollectorUtils::EDataprepMenuActionCategory::SelectionTransform
322       Записывает в OutlineColor значение FDataprepEditorStyle::GetColor("DataprepActionStep.SelectionTransform.OutlineColor")
323       Выходит из ближайшего цикла или switch — break;
324     Ветка DataprepMenuActionCollectorUtils::EDataprepMenuActionCategory::Operation
325       Записывает в OutlineColor значение FDataprepEditorStyle::GetColor("DataprepActionStep.Operation.OutlineColor")
326       Выходит из ближайшего цикла или switch — break;
330 Объявляет — TAttribute<FSlateColor> OutlineColorAttribute = TAttribute<FSlateColor>::Create(TAttribute<FSlateColor>::FGetter::CreateSP(this, &SDataprepPalette::OnGetWidgetColor, OutlineColor, InCreateData->IsRowSelectedDelegate));
331 Объявляет — TAttribute<FSlateColor> BodyColorAttribute = TAttribute<FSlateColor>::Create(TAttribute<FSlateColor>::FGetter::CreateSP(this, &SDataprepPalette::OnGetWidgetColor, BodyColor, InCreateData->IsRowSelectedDelegate));
333 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SBox) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SOverlay) + SOverlay::Slot() .Padding(FMargin(1.f, 2.f, 2.f, 2.f)) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ CreateBackground(OutlineColorAttribute) ] + SOverlay::Slot() .Padding(FMargin(6.f, 2.f, 1.f, 2.f)) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ CreateBackground(BodyColorAttribute) ] + SOverlay::Slot() .Padding( FMargin(11.f, 2.f, 11.f, 2.f) ) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew( SVerticalBox ) .Clipping(EWidgetClipping::ClipToBounds) + SVerticalBox::Slot() .AutoHeight() [ SNew( SHorizontalBox ) .ToolTipText(InCreateData->Action->GetTooltipDescription()) + SHorizontalBox::Slot() .AutoWidth() .Padding(5.f, 5.0f, 0.0f, 5.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 10)) .ColorAndOpacity(FLinearColor::White) .Text(InCreateData->Action->GetMenuDescription()) .HighlightText(InCreateData->HighlightText) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.f, 5.0f, 0.0f, 5.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Category) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 9)) .ColorAndOpacity(FLinearColor::Gray) ] ] ] ] ] ]
```

<a id="sym-190230"></a>

## SDataprepPalette::GetFilterText

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.cpp, строка 404 · function

```
FText SDataprepPalette::GetFilterText() const
```

Возвращает результат FilterBox->GetText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 404–407

```
406 Возвращает FilterBox->GetText()
```

<a id="sym-190231"></a>

## SDataprepPalette::OnFilterTextChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.cpp, строка 409 · function

```
void SDataprepPalette::OnFilterTextChanged(const FText & InFilterText)
```

Передаёт управление GraphActionMenu->GenerateFilteredItems с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 409–412

```
411 Вызывает GraphActionMenu->GenerateFilteredItems(false)
```

<a id="sym-190232"></a>

## SDataprepPalette::ConstructAddActionMenu

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.cpp, строка 414 · function

```
TSharedRef<SWidget> SDataprepPalette::ConstructAddActionMenu()
```

AST · строки 414–442

```
416 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr, nullptr, /*bCloseSelfOnly=*/true);
418 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("DataprepPaletteLabel", "Dataprep Palette"))
420 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("CreateNewFilterLabel", "Create New Filter"), LOCTEXT("CreateNewFilterTooltip", "Create new user-defined filter"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { if (FDataprepEditorUtils::CreateUserDefinedFilter()) { RefreshActionsList(true); } })) )
429 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("CreateNewOperatorLabel", "Create New Operator"), LOCTEXT("CreateNewOperatorTooltip", "Create new user-defined operator"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { if (FDataprepEditorUtils::CreateUserDefinedOperation()) { RefreshActionsList(true); } })) )
439 Вызывает MenuBuilder.EndSection()
441 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-190233"></a>

## SDataprepPalette::ConstructAddActionMenu::__anonbdbd05080202

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.cpp, строка 422 · function

```
SDataprepPalette::ConstructAddActionMenu::__anonbdbd05080202()
```

Лямбда AST · строки 422–427

```
421 Захват лямбды — [this]
423 Если (FDataprepEditorUtils::CreateUserDefinedFilter())
425   Вызывает RefreshActionsList(true)
```

<a id="sym-190234"></a>

## SDataprepPalette::ConstructAddActionMenu::__anonbdbd05080302

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.cpp, строка 431 · function

```
SDataprepPalette::ConstructAddActionMenu::__anonbdbd05080302()
```

Лямбда AST · строки 431–436

```
430 Захват лямбды — [this]
432 Если (FDataprepEditorUtils::CreateUserDefinedOperation())
434   Вызывает RefreshActionsList(true)
```

<a id="sym-190235"></a>

## SDataprepPalette::OnContextMenuOpening

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.cpp, строка 444 · function

```
TSharedPtr<SWidget> SDataprepPalette::OnContextMenuOpening()
```

AST · строки 444–481

```
446 Объявляет — TArray<TSharedPtr<FEdGraphSchemaAction> > SelectedActions;
447 Вызывает GraphActionMenu->GetSelectedActions( SelectedActions )
448 Если ( SelectedActions.Num() != 1 )
450   Возвращает TSharedPtr<SWidget>()
453 Объявляет — TSharedPtr<FDataprepSchemaAction> DataprepSchemaAction = StaticCastSharedPtr<FDataprepSchemaAction>( SelectedActions[0] );
455 Если ( !DataprepSchemaAction || DataprepSchemaAction->GeneratedClassObjectPath.IsEmpty() )
457   Возвращает TSharedPtr<SWidget>()
460 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
461 Объявляет — FMenuBuilder MenuBuilder( bShouldCloseWindowAfterMenuSelection, nullptr );
463 Вызывает MenuBuilder.BeginSection("BasicOperations")
465 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenInBP", "Open in Blueprint Editor"), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([ObjectPath = DataprepSchemaAction->GeneratedClassObjectPath]() { if ( UObject* Obj = StaticLoadObject( UObject::StaticClass(), nullptr, *ObjectPath ) ) { FKismetEditorUtilities::BringKismetToFocusAttentionOnObject( Obj ); } })) )
478 Вызывает MenuBuilder.EndSection()
480 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-190236"></a>

## SDataprepPalette::OnContextMenuOpening::__anonbdbd05080402

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.cpp, строка 470 · function

```
SDataprepPalette::OnContextMenuOpening::__anonbdbd05080402()
```

Лямбда AST · строки 470–475

```
469 Захват лямбды — [ObjectPath = DataprepSchemaAction->GeneratedClassObjectPath]
471 Если ( UObject* Obj = StaticLoadObject( UObject::StaticClass(), nullptr, *ObjectPath ) )
473   Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject( Obj )
```

<a id="sym-190237"></a>

## SDataprepPalette::CollectAllActions

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.cpp, строка 483 · function

```
void SDataprepPalette::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 483–490

```
485 Объявляет — FDataprepAllMenuActionCollector ActionCollector;
486 Перебор — for ( TSharedPtr< FDataprepSchemaAction > Action : ActionCollector.CollectActions() )
488   Вызывает OutAllActions.AddAction(StaticCastSharedPtr< FEdGraphSchemaAction >(Action))
```

<a id="sym-190238"></a>

## SDataprepPalette::OnActionDragged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.cpp, строка 492 · function

```
FReply SDataprepPalette::OnActionDragged(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions,const FPointerEvent & MouseEvent)
```

AST · строки 492–504

```
494 Если (InActions.Num() > 0 && InActions[0].IsValid() )
496   Если ( InActions[0]->GetTypeId() == FDataprepSchemaAction::StaticGetTypeId() )
498     Объявляет — TSharedPtr<FDataprepSchemaAction> InAction = StaticCastSharedPtr<FDataprepSchemaAction>( InActions[0] );
499     Возвращает FReply::Handled().BeginDragDrop( FDataprepDragDropOp::New( InAction.ToSharedRef() ) )
503 Возвращает FReply::Unhandled()
```

<a id="sym-190239"></a>

## SDataprepPalette::OnCreateCustomRowExpander

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.cpp, строка 506 · function

```
TSharedRef<SExpanderArrow> SDataprepPalette::OnCreateCustomRowExpander(const FCustomExpanderData & InCustomExpanderData) const
```

Возвращает результат SNew с аргументами SDataprepPaletteExpanderArrow, InCustomExpanderData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 506–509

```
508 Возвращает SNew(SDataprepPaletteExpanderArrow, InCustomExpanderData)
```

<a id="sym-190240"></a>

## SDataprepPalette::AddAssetFromAssetRegistry

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.cpp, строка 511 · function

```
void SDataprepPalette::AddAssetFromAssetRegistry(const FAssetData & InAddedAssetData)
```

Передаёт управление RefreshAssetInRegistry с аргументами  InAddedAssetData . Сам вызов записан как отдельная инструкция.

AST · строки 511–514

```
513 Вызывает RefreshAssetInRegistry( InAddedAssetData )
```

<a id="sym-190241"></a>

## SDataprepPalette::RemoveAssetFromRegistry

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.cpp, строка 516 · function

```
void SDataprepPalette::RemoveAssetFromRegistry(const FAssetData & InRemovedAssetData)
```

Передаёт управление RefreshAssetInRegistry с аргументами  InRemovedAssetData . Сам вызов записан как отдельная инструкция.

AST · строки 516–519

```
518 Вызывает RefreshAssetInRegistry( InRemovedAssetData )
```

<a id="sym-190242"></a>

## SDataprepPalette::RenameAssetFromRegistry

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.cpp, строка 521 · function

```
void SDataprepPalette::RenameAssetFromRegistry(const FAssetData & InRenamedAssetData,const FString & InNewName)
```

Передаёт управление RefreshAssetInRegistry с аргументами  InRenamedAssetData . Сам вызов записан как отдельная инструкция.

AST · строки 521–524

```
523 Вызывает RefreshAssetInRegistry( InRenamedAssetData )
```

<a id="sym-190243"></a>

## SDataprepPalette::RefreshAssetInRegistry

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.cpp, строка 526 · function

```
void SDataprepPalette::RefreshAssetInRegistry(const FAssetData & InAssetData)
```

AST · строки 526–554

```
529 Объявляет — FAssetDataTagMapSharedView::FFindTagResult GeneratedClassPathPtr = InAssetData.TagsAndValues.FindTag( TEXT("GeneratedClass") );
530 Если (GeneratedClassPathPtr.IsSet())
532   Объявляет — const FTopLevelAssetPath ClassObjectPath(FPackageName::ExportTextPathToObjectPath( GeneratedClassPathPtr.GetValue() ));
534   Объявляет — TArray<FTopLevelAssetPath> OutAncestorClassNames;
536   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked< FAssetRegistryModule >( TEXT("AssetRegistry") );
537   Вызывает AssetRegistryModule.Get().GetAncestorClassNames(ClassObjectPath, OutAncestorClassNames)
539   Объявляет — bool bIsTrackedClass = false;
540   Перебор — for ( FTopLevelAssetPath Ancestor : OutAncestorClassNames )
542     Если ( Ancestor == UDataprepOperation::StaticClass()->GetClassPathName() )
544       Записывает в bIsTrackedClass значение true
545       Выходит из ближайшего цикла или switch — break;
549   Если ( bIsTrackedClass )
551     Вызывает RefreshActionsList( true )
```

<a id="sym-190244"></a>

## SDataprepPalette::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.h, строка 14 · function

```
SDataprepPalette::SLATE_BEGIN_ARGS(SDataprepPalette)
```

AST · строки 14–15

```
15 Пустое тело функции.
```

<a id="sym-190245"></a>

## SDataprepPalette::SLATE_END_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.h, строка 16 · prototype

```
SDataprepPalette::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-190246"></a>

## SDataprepPalette::CollectAllActions

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.h, строка 22 · prototype

```
void SDataprepPalette::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-0191.md#sym-190237)

Комментарий исходника

```
SGraphPalette Interface
```

<a id="sym-190247"></a>

## SDataprepPalette::OnCreateWidgetForAction

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.h, строка 23 · prototype

```
TSharedRef<SWidget> SDataprepPalette::OnCreateWidgetForAction(FCreateWidgetForActionData * const InCreateData)
```

[Разбор связанной реализации](symbols-0191.md#sym-190229)

<a id="sym-190248"></a>

## SDataprepPalette::OnActionDragged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.h, строка 24 · prototype

```
FReply SDataprepPalette::OnActionDragged(const TArray<TSharedPtr<FEdGraphSchemaAction>> & InActions,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0191.md#sym-190238)

<a id="sym-190249"></a>

## SDataprepPalette::OnCreateCustomRowExpander

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.h, строка 29 · prototype

```
TSharedRef<class SExpanderArrow> SDataprepPalette::OnCreateCustomRowExpander(const FCustomExpanderData & InCustomExpanderData) const
```

[Разбор связанной реализации](symbols-0191.md#sym-190239)

Комментарий исходника

```
CallBack from the GraphActionMenu for when the custom row expender is created
```

<a id="sym-190250"></a>

## SDataprepPalette::AddAssetFromAssetRegistry

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.h, строка 32 · prototype

```
void SDataprepPalette::AddAssetFromAssetRegistry(const FAssetData & InAddedAssetData)
```

[Разбор связанной реализации](symbols-0191.md#sym-190240)

Комментарий исходника

```
Callback from the Asset Registry when a new asset is added.
```

<a id="sym-190251"></a>

## SDataprepPalette::RemoveAssetFromRegistry

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.h, строка 35 · prototype

```
void SDataprepPalette::RemoveAssetFromRegistry(const FAssetData & InRemoveddAssetData)
```

[Разбор связанной реализации](symbols-0191.md#sym-190241)

Комментарий исходника

```
Callback from the Asset Registry when an asset is removed.
```

<a id="sym-190252"></a>

## SDataprepPalette::RenameAssetFromRegistry

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.h, строка 38 · prototype

```
void SDataprepPalette::RenameAssetFromRegistry(const FAssetData & InRenamedAssetData,const FString & InNewName)
```

[Разбор связанной реализации](symbols-0191.md#sym-190242)

Комментарий исходника

```
Callback from the Asset Registry when an asset is renamed.
```

<a id="sym-190253"></a>

## SDataprepPalette::RefreshAssetInRegistry

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.h, строка 40 · prototype

```
void SDataprepPalette::RefreshAssetInRegistry(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0191.md#sym-190243)

<a id="sym-190254"></a>

## SDataprepPalette::GetFilterText

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.h, строка 42 · prototype

```
FText SDataprepPalette::GetFilterText() const
```

[Разбор связанной реализации](symbols-0191.md#sym-190230)

<a id="sym-190255"></a>

## SDataprepPalette::CreateBackground

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.h, строка 44 · prototype

```
TSharedRef<SWidget> SDataprepPalette::CreateBackground(const TAttribute<FSlateColor> & ColorAndOpacity)
```

[Разбор связанной реализации](symbols-0191.md#sym-190226)

<a id="sym-190256"></a>

## SDataprepPalette::OnFilterTextChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.h, строка 46 · prototype

```
void SDataprepPalette::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0191.md#sym-190231)

<a id="sym-190257"></a>

## SDataprepPalette::OnGetSectionTitle

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.h, строка 48 · prototype

```
FText SDataprepPalette::OnGetSectionTitle(int32 InSection)
```

[Разбор связанной реализации](symbols-0191.md#sym-190227)

<a id="sym-190258"></a>

## SDataprepPalette::OnGetWidgetColor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.h, строка 50 · prototype

```
FSlateColor SDataprepPalette::OnGetWidgetColor(FLinearColor InDefaultColor,FIsSelected InIsActionSelectedDelegate)
```

[Разбор связанной реализации](symbols-0191.md#sym-190228)

<a id="sym-190259"></a>

## SDataprepPalette::ConstructAddActionMenu

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.h, строка 52 · prototype

```
TSharedRef<SWidget> SDataprepPalette::ConstructAddActionMenu()
```

[Разбор связанной реализации](symbols-0191.md#sym-190232)

<a id="sym-190260"></a>

## SDataprepPalette::OnContextMenuOpening

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPalette.h, строка 53 · prototype

```
TSharedPtr<SWidget> SDataprepPalette::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-0191.md#sym-190235)

<a id="sym-190261"></a>

## SDataprepPreviewRow::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPreviewRow.cpp, строка 12 · function

```
void SDataprepPreviewRow::Construct(const FArguments & InArgs,const TSharedPtr<FDataprepPreviewProcessingResult> & InPreviewData)
```

AST · строки 12–42

```
14 Записывает в PreviewData значение InPreviewData
16 Объявляет — FSlateFontInfo AwsomeFontStyle = FAppStyle::Get().GetFontStyle("FontAwesome.11");
17 Записывает в AwsomeFontStyle.Size значение 9
19 Операция — ChildSlot [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .VAlign( VAlign_Center ) .HAlign( HAlign_Left ) .MaxWidth(15.f) [ SNew( STextBlock ) .Font( AwsomeFontStyle ) .ColorAndOpacity( FDataprepEditorStyle::GetColor("Graph.ActionStepNode.PreviewColor")) .Text( this, &SDataprepPreviewRow::GetIcon ) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew( STextBlock ) .Text( this, &SDataprepPreviewRow::GetLabel ) .HighlightText( InArgs._HighlightText ) .ColorAndOpacity( this, &SDataprepPreviewRow::GetTextColor ) ] ]
```

<a id="sym-190262"></a>

## SDataprepPreviewRow::GetIcon

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPreviewRow.cpp, строка 44 · function

```
FText SDataprepPreviewRow::GetIcon() const
```

AST · строки 44–64

```
46 Если ( FDataprepPreviewProcessingResult* Result = PreviewData.Get() )
48   Выбор ветви — switch ( Result->Status )
50     Ветка EDataprepPreviewStatus::BeingProcessed
51       Возвращает FEditorFontGlyphs::Refresh
52     Ветка EDataprepPreviewStatus::Pass
53       Возвращает FEditorFontGlyphs::Check
54     Ветка EDataprepPreviewStatus::Failed
55       Возвращает FText::GetEmpty()
56     Ветка EDataprepPreviewStatus::NotSupported
57       Возвращает FEditorFontGlyphs::Question
58     Ветка default
59       Выходит из ближайшего цикла или switch — break;
63 Возвращает FEditorFontGlyphs::Bug
```

<a id="sym-190263"></a>

## SDataprepPreviewRow::GetLabel

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPreviewRow.cpp, строка 66 · function

```
FText SDataprepPreviewRow::GetLabel() const
```

AST · строки 66–74

```
68 Если ( FDataprepPreviewProcessingResult* Result = PreviewData.Get() )
70   Возвращает Result->GetFetchedDataAsText()
73 Возвращает {}
```

<a id="sym-190264"></a>

## SDataprepPreviewRow::GetTextColor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPreviewRow.cpp, строка 76 · function

```
FSlateColor SDataprepPreviewRow::GetTextColor() const
```

AST · строки 76–87

```
78 Если ( FDataprepPreviewProcessingResult* Result = PreviewData.Get() )
80   Если ( Result->Status == EDataprepPreviewStatus::Pass )
82     Возвращает FSlateColor::UseForeground()
86 Возвращает FSlateColor::UseSubduedForeground()
```

<a id="sym-190265"></a>

## SDataprepPreviewRow::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPreviewRow.h, строка 15 · function

```
SDataprepPreviewRow::SLATE_BEGIN_ARGS(SDataprepPreviewRow)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-190266"></a>

## SDataprepPreviewRow::SLATE_ATTRIBUTE

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPreviewRow.h, строка 16 · prototype

```
SDataprepPreviewRow::SLATE_ATTRIBUTE(FText,HighlightText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-190267"></a>

## SDataprepPreviewRow::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPreviewRow.h, строка 19 · prototype

```
void SDataprepPreviewRow::Construct(const FArguments & InArgs,const TSharedPtr<FDataprepPreviewProcessingResult> & InPreviewData)
```

[Разбор связанной реализации](symbols-0191.md#sym-190261)

<a id="sym-190268"></a>

## SDataprepPreviewRow::GetIcon

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPreviewRow.h, строка 22 · prototype

```
FText SDataprepPreviewRow::GetIcon() const
```

[Разбор связанной реализации](symbols-0191.md#sym-190262)

<a id="sym-190269"></a>

## SDataprepPreviewRow::GetLabel

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPreviewRow.h, строка 24 · prototype

```
FText SDataprepPreviewRow::GetLabel() const
```

[Разбор связанной реализации](symbols-0191.md#sym-190263)

<a id="sym-190270"></a>

## SDataprepPreviewRow::GetTextColor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepPreviewRow.h, строка 26 · prototype

```
FSlateColor SDataprepPreviewRow::GetTextColor() const
```

[Разбор связанной реализации](symbols-0191.md#sym-190264)

<a id="sym-190271"></a>

## FContentProducerEntry::FContentProducerEntry

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.cpp, строка 26 · function

```
FContentProducerEntry::FContentProducerEntry(int32 InProducerIndex,UDataprepAssetProducers * InAssetProducersPtr)
```

AST · строки 26–41

```
27 Инициализирует — : ProducerIndex( InProducerIndex ) , bIsEnabled( false ) , bIsSuperseded( false ) , AssetProducersPtr( InAssetProducersPtr )
32 Если ( UDataprepAssetProducers* AssetProducers = AssetProducersPtr.Get() )
34   Если ( const UDataprepContentProducer* Producer = AssetProducers->GetProducer( ProducerIndex ) )
36     Записывает в bIsEnabled значение AssetProducers->IsProducerEnabled( ProducerIndex )
37     Записывает в bIsSuperseded значение AssetProducers->IsProducerSuperseded( ProducerIndex )
38     Записывает в Label значение Producer->GetLabel().ToString()
```

<a id="sym-190272"></a>

## FContentProducerEntry::ToggleProducer

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.cpp, строка 44 · function

```
void FContentProducerEntry::ToggleProducer()
```

AST · строки 44–54

```
46 Если ( UDataprepAssetProducers* AssetProducers = AssetProducersPtr.Get() )
48   Объявляет — const FScopedTransaction Transaction( LOCTEXT("Producers_ToggleProducer", "Toggle Producer") );
49   Вызывает AssetProducers->EnableProducer(ProducerIndex, !bIsEnabled)
52   Записывает в bIsEnabled значение AssetProducers->IsProducerEnabled(ProducerIndex)
```

<a id="sym-190273"></a>

## FContentProducerEntry::RemoveProducer

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.cpp, строка 56 · function

```
void FContentProducerEntry::RemoveProducer()
```

AST · строки 56–62

```
58 Если ( UDataprepAssetProducers* AssetProducers = AssetProducersPtr.Get() )
60   Вызывает AssetProducers->RemoveProducer( ProducerIndex )
```

<a id="sym-190274"></a>

## SDataprepProducersTableRow::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.cpp, строка 66 · function

```
void SDataprepProducersTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTableView,const TSharedRef<FContentProducerEntry> & InNode,TSharedRef<FDetailColumnSizeData> InColumnSizeData)
```

AST · строки 66–81

```
68 Записывает в Node значение InNode
69 Вызывает STableRow::Construct(STableRow::FArguments(), OwnerTableView)
71 Объявляет — FContentProducerEntryPtr ProducerStackEntry = Node.Pin();
73 Если (!ProducerStackEntry.IsValid())
75   Вызывает SetRowContent( SNullWidget::NullWidget )
77 Иначе
79   Вызывает SetRowContent( GetInputMainWidget( InColumnSizeData ) )
```

<a id="sym-190275"></a>

## SDataprepProducersTableRow::GetInputMainWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.cpp, строка 83 · function

```
TSharedRef<SWidget> SDataprepProducersTableRow::GetInputMainWidget(TSharedRef<FDetailColumnSizeData> ColumnSizeData)
```

AST · строки 83–135

```
85 Объявляет — FContentProducerEntryPtr ProducerStackEntry = Node.Pin();
87 Если ( !ProducerStackEntry.IsValid() )
89   Возвращает SNullWidget::NullWidget
92 Объявляет — auto DeleteEntry = [ProducerStackEntry]() { ProducerStackEntry->RemoveProducer(); return FReply::Handled(); };
98 Объявляет — TSharedPtr<SWidget> Widget = SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBrush")) [ SNew(SHorizontalBox) // Input entry label + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew( SDataprepDetailsView ) .Object( ProducerStackEntry->GetProducer() ) .ColumnSizeData( ColumnSizeData ) .ResizableColumn(false) ] // Delete button + SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Top) .Padding(FMargin(0.0f, 7.0f, 0.0f, 0.0f)) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ToolTipText(LOCTEXT("DataprepProducersWidget_DeleteToolTip", "Delete this producer")) .IsFocusable(false) .OnClicked_Lambda(DeleteEntry) .VAlign(VAlign_Top) .Content() [ SNew(STextBlock) .Font(FDataprepEditorUtils::GetGlyphFont()) .ColorAndOpacity(FLinearColor::White) .Text(FEditorFontGlyphs::Trash) ] ] ];
134 Возвращает Widget.ToSharedRef()
```

<a id="sym-190276"></a>

## SDataprepProducersTableRow::GetInputMainWidget::__anon64f772f40102

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.cpp, строка 93 · function

```
SDataprepProducersTableRow::GetInputMainWidget::__anon64f772f40102()
```

Лямбда AST · строки 93–96

```
92 Захват лямбды — [ProducerStackEntry]
94 Вызывает ProducerStackEntry->RemoveProducer()
95 Возвращает FReply::Handled()
```

<a id="sym-190277"></a>

## SDataprepProducersTreeView::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.cpp, строка 137 · function

```
void SDataprepProducersTreeView::Construct(const FArguments & InArgs,UDataprepAssetProducers * InAssetProducersPtr,TSharedRef<FDetailColumnSizeData> InColumnSizeData)
```

AST · строки 137–153

```
139 Записывает в ColumnSizeData значение InColumnSizeData
140 Записывает в AssetProducersPtr значение InAssetProducersPtr
142 Вызывает check( AssetProducersPtr.IsValid() )
144 Вызывает BuildProducerEntries()
146 Вызывает STreeView::Construct ( STreeView::FArguments() .TreeItemsSource(&RootNodes) .OnGenerateRow(this, &SDataprepProducersTreeView::OnGenerateRow) .OnGetChildren(this, &SDataprepProducersTreeView::OnGetChildren) )
```

<a id="sym-190278"></a>

## SDataprepProducersTreeView::GetDisplayIndexOfNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.cpp, строка 155 · function

```
int32 SDataprepProducersTreeView::GetDisplayIndexOfNode(FContentProducerEntryRef InNode)
```

Возвращает результат LinearizedItems.Find с аргументами InNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает LinearizedItems.Find(InNode)
```

<a id="sym-190279"></a>

## SDataprepProducersTreeView::Refresh

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.cpp, строка 160 · function

```
void SDataprepProducersTreeView::Refresh()
```

AST · строки 160–164

```
162 Вызывает BuildProducerEntries()
163 Вызывает RequestTreeRefresh()
```

<a id="sym-190280"></a>

## SDataprepProducersTreeView::OnExpansionChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.cpp, строка 166 · function

```
void SDataprepProducersTreeView::OnExpansionChanged(FContentProducerEntryRef InItem,bool bInIsExpanded)
```

AST · строки 166–168

```
167 Пустое тело функции.
```

<a id="sym-190281"></a>

## SDataprepProducersTreeView::OnGenerateRow

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.cpp, строка 170 · function

```
TSharedRef<ITableRow> SDataprepProducersTreeView::OnGenerateRow(FContentProducerEntryRef InDisplayNode,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 170–173

```
172 Возвращает SNew(SDataprepProducersTableRow, OwnerTable, InDisplayNode, ColumnSizeData.ToSharedRef())
```

<a id="sym-190282"></a>

## SDataprepProducersTreeView::OnGetChildren

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.cpp, строка 175 · function

```
void SDataprepProducersTreeView::OnGetChildren(FContentProducerEntryRef InParent,TArray<FContentProducerEntryRef> & OutChildren) const
```

Передаёт управление OutChildren.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает OutChildren.Reset()
```

<a id="sym-190283"></a>

## SDataprepProducersTreeView::BuildProducerEntries

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.cpp, строка 180 · function

```
void SDataprepProducersTreeView::BuildProducerEntries()
```

AST · строки 180–194

```
182 Если ( UDataprepAssetProducers* AssetProducers = AssetProducersPtr.Get() )
184   Объявляет — int32 ProducersCount = AssetProducers->GetProducersCount();
186   Вызывает RootNodes.Empty( ProducersCount )
188   Цикл — for( int32 Index = 0; Index < ProducersCount; ++Index )
190     Объявляет — TSharedRef<FContentProducerEntry> ProducerStackEntry = MakeShareable( new FContentProducerEntry( Index, AssetProducers ) );
191     Вызывает RootNodes.Add( ProducerStackEntry )
```

<a id="sym-190284"></a>

## SDataprepProducersWidget::~SDataprepProducersWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.cpp, строка 196 · function

```
SDataprepProducersWidget::~SDataprepProducersWidget()
```

AST · строки 196–202

```
198 Если ( UDataprepAssetProducers* AssetProducers = AssetProducersPtr.Get())
200   Вызывает AssetProducers->GetOnChanged().RemoveAll(this)
```

<a id="sym-190285"></a>

## SDataprepProducersWidget::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.cpp, строка 204 · function

```
void SDataprepProducersWidget::Construct(const FArguments & InArgs,UDataprepAssetProducers * InAssetProducersPtr)
```

AST · строки 204–287

```
206 Записывает в DataprepImportProducersDelegate значение InArgs._DataprepImportProducersDelegate
207 Записывает в DataprepImportProducersEnabledDelegate значение InArgs._DataprepImportProducersEnabledDelegate
209 Записывает в AssetProducersPtr значение InAssetProducersPtr
210 Вызывает AssetProducersPtr->GetOnChanged().AddSP( this, &SDataprepProducersWidget::OnDataprepProducersChanged )
212 Записывает в TreeView значение SNew( SDataprepProducersTreeView, InAssetProducersPtr, InArgs._ColumnSizeData.ToSharedRef() )
214 Записывает в AddNewMenu значение SNew(SComboButton) .ComboButtonStyle( FAppStyle::Get(), "ToolbarComboButton" ) .ForegroundColor( FLinearColor::White ) .ToolTipText( LOCTEXT("AddNewToolTip", "Add a new producer.") ) .OnGetMenuContent( this, &SDataprepProducersWidget::CreateAddProducerMenuWidget ) .HasDownArrow( false ) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding( FMargin(0, 1) ) .HAlign( HAlign_Center ) [ SNew(STextBlock) .Font( FDataprepEditorUtils::GetGlyphFont() ) .ColorAndOpacity( FLinearColor::White ) .Text( FEditorFontGlyphs::Plus_Circle ) ] ]
235 Объявляет — TSharedRef<SScrollBar> ScrollBar = SNew(SScrollBar);
237 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SScrollBox) .ExternalScrollbar(ScrollBar) + SScrollBox::Slot() [ // Section for producers SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ TreeView.ToSharedRef() ] ] + SScrollBox::Slot() .HAlign( HAlign_Center ) .Padding(20) [ SNew(SPrimaryButton) .Text( LOCTEXT( "ImportButton", "Import" ) ) .ToolTipText( LOCTEXT( "ImportButtonTooltip", "Load inputs' data into the Dataprep Editor" ) ) .OnClicked(FOnClicked::CreateLambda([this]() { DataprepImportProducersDelegate.ExecuteIfBound(); return FReply::Handled(); })) .IsEnabled_Lambda([this]() { if (AssetProducersPtr->GetProducersCount() > 0 && DataprepImportProducersDelegate.IsBound() && DataprepImportProducersEnabledDelegate.IsBound()) { return DataprepImportProducersEnabledDelegate.IsBound(); } return false; }) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew( SBox ) .WidthOverride( FOptionalSize( 16 ) ) [ ScrollBar ] ] ]
```

<a id="sym-190286"></a>

## SDataprepProducersWidget::Construct::__anon64f772f40202

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.cpp, строка 263 · function

```
SDataprepProducersWidget::Construct::__anon64f772f40202()
```

Лямбда AST · строки 263–266

```
262 Захват лямбды — [this]
264 Вызывает DataprepImportProducersDelegate.ExecuteIfBound()
265 Возвращает FReply::Handled()
```

<a id="sym-190287"></a>

## SDataprepProducersWidget::Construct::__anon64f772f40302

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.cpp, строка 268 · function

```
SDataprepProducersWidget::Construct::__anon64f772f40302()
```

Лямбда AST · строки 268–274

```
267 Захват лямбды — [this]
269 Если (AssetProducersPtr->GetProducersCount() > 0 && DataprepImportProducersDelegate.IsBound() && DataprepImportProducersEnabledDelegate.IsBound())
271   Возвращает DataprepImportProducersEnabledDelegate.IsBound()
273 Возвращает false
```

<a id="sym-190288"></a>

## SDataprepProducersWidget::OnDataprepProducersChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.cpp, строка 289 · function

```
void SDataprepProducersWidget::OnDataprepProducersChanged(FDataprepAssetChangeType ChangeType,int32 Index)
```

Передаёт управление TreeView->Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 289–292

```
291 Вызывает TreeView->Refresh()
```

<a id="sym-190289"></a>

## SDataprepProducersWidget::CreateAddProducerMenuWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.cpp, строка 294 · function

```
TSharedRef<SWidget> SDataprepProducersWidget::CreateAddProducerMenuWidget()
```

AST · строки 294–337

```
296 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
298 Объявляет — TSharedPtr<FUICommandList> CommandList = MakeShared<FUICommandList>();
299 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CommandList);
301 Вызывает MenuBuilder.BeginSection("AddNewProducer", LOCTEXT("DataprepProducersWidget_AddImports", "Add Producer"))
303 Объявляет — FUIAction MenuAction;
306 Цикл — for( TObjectIterator< UClass > It ; It ; ++It )
308   Объявляет — UClass* CurrentClass = (*It);
310   Если ( !CurrentClass->HasAnyClassFlags( CLASS_Abstract ) )
312     Если ( CurrentClass->IsChildOf( UDataprepContentProducer::StaticClass() ) )
314       Объявляет — UDataprepContentProducer* DefaultProducer = CurrentClass->GetDefaultObject<UDataprepContentProducer>();
315       Если (!ensure(DefaultProducer) || !DefaultProducer->IsActive())
317         Переходит к следующей итерации — continue;
320       Вызывает MenuAction.ExecuteAction.BindSP(this, &SDataprepProducersWidget::OnAddProducer, CurrentClass)
322       Вызывает MenuBuilder.AddMenuEntry( DefaultProducer->GetLabel(), DefaultProducer->GetDescription(), FSlateIcon( FDataprepEditorStyle::GetStyleSetName(), TEXT("DataprepEditor.Producer") ), MenuAction, NAME_None, EUserInterfaceActionType::Button )
334 Вызывает MenuBuilder.EndSection()
336 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-190290"></a>

## SDataprepProducersWidget::OnAddProducer

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.cpp, строка 339 · function

```
void SDataprepProducersWidget::OnAddProducer(UClass * ProducerClass)
```

AST · строки 339–348

```
341 Если ( UDataprepAssetProducers* AssetProducers = AssetProducersPtr.Get() )
343   Объявляет — const FScopedTransaction Transaction( LOCTEXT("Producers_AddProducer", "Add Producer") );
344   Вызывает AssetProducers->AddProducer(ProducerClass)
347 Вызывает TreeView->Refresh()
```

<a id="sym-190291"></a>

## FDataprepAssetProducersDetails::CreateWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.cpp, строка 350 · function

```
TSharedRef<SWidget> FDataprepAssetProducersDetails::CreateWidget(UDataprepAssetProducers * Producers)
```

Возвращает результат SNew с аргументами SDataprepProducersWidget, Producers . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–353

```
352 Возвращает SNew(SDataprepProducersWidget, Producers )
```

<a id="sym-190292"></a>

## FDataprepAssetProducersDetails::CustomizeDetails

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.cpp, строка 355 · function

```
void FDataprepAssetProducersDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 355–379

```
357 Объявляет — TArray< TWeakObjectPtr< UObject > > Objects;
358 Вызывает DetailBuilder.GetObjectsBeingCustomized( Objects )
359 Вызывает check( Objects.Num() > 0 )
361 Объявляет — UDataprepAssetProducers* Producers = Cast< UDataprepAssetProducers >(Objects[0].Get());
362 Вызывает check( Producers )
364 Объявляет — TArray<FName> CategoryNames;
365 Вызывает DetailBuilder.GetCategoryNames( CategoryNames )
367 Объявляет — FName CategoryName = CategoryNames.Num() > 0 ? CategoryNames[0] : FName( TEXT("DatasmithDirProducer") );
368 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory( CategoryName, FText::GetEmpty(), ECategoryPriority::Important );
370 Объявляет — FDetailWidgetRow& CustomRow = CategoryBuilder.AddCustomRow( FText::GetEmpty() ) .NameContent() [ SNullWidget::NullWidget ] .ValueContent() [ CreateWidget( Producers ) ];
```

<a id="sym-190293"></a>

## FContentProducerEntry::FContentProducerEntry

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.h, строка 19 · prototype

```
FContentProducerEntry::FContentProducerEntry(int32 InProducerIndex,UDataprepAssetProducers * InAssetProducersPtr)
```

[Разбор связанной реализации](symbols-0191.md#sym-190271)

<a id="sym-190294"></a>

## FContentProducerEntry::HasValidData

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.h, строка 21 · function

```
bool FContentProducerEntry::HasValidData()
```

AST · строки 21–24

```
23 Возвращает AssetProducersPtr.IsValid() && AssetProducersPtr->GetProducer( ProducerIndex ) != nullptr
```

<a id="sym-190295"></a>

## FContentProducerEntry::GetProducer

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.h, строка 26 · function

```
UDataprepContentProducer * FContentProducerEntry::GetProducer()
```

AST · строки 26–29

```
28 Возвращает AssetProducersPtr.IsValid() ? AssetProducersPtr->GetProducer( ProducerIndex ) : nullptr
```

<a id="sym-190296"></a>

## FContentProducerEntry::WillBeRun

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.h, строка 31 · function

```
bool FContentProducerEntry::WillBeRun()
```

AST · строки 31–31

```
31 Возвращает bIsEnabled && !bIsSuperseded
```

<a id="sym-190297"></a>

## FContentProducerEntry::ToggleProducer

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.h, строка 33 · prototype

```
void FContentProducerEntry::ToggleProducer()
```

[Разбор связанной реализации](symbols-0191.md#sym-190272)

<a id="sym-190298"></a>

## FContentProducerEntry::RemoveProducer

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.h, строка 35 · prototype

```
void FContentProducerEntry::RemoveProducer()
```

[Разбор связанной реализации](symbols-0191.md#sym-190273)

<a id="sym-190299"></a>

## SDataprepProducersTableRow::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.h, строка 51 · function

```
SDataprepProducersTableRow::SLATE_BEGIN_ARGS(SDataprepProducersTableRow)
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-190300"></a>

## SDataprepProducersTableRow::SLATE_END_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.h, строка 52 · prototype

```
SDataprepProducersTableRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-190301"></a>

## SDataprepProducersTableRow::GetInputMainWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.h, строка 56 · prototype

```
TSharedRef<SWidget> SDataprepProducersTableRow::GetInputMainWidget(TSharedRef<FDetailColumnSizeData> ColumnSizeData)
```

[Разбор связанной реализации](symbols-0191.md#sym-190275)

<a id="sym-190302"></a>

## SDataprepProducersTableRow::GetDisplayNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.h, строка 58 · function

```
TSharedPtr<FContentProducerEntry> SDataprepProducersTableRow::GetDisplayNode() const
```

Возвращает результат Node.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает Node.Pin()
```

<a id="sym-190303"></a>

## SDataprepProducersTreeView::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.h, строка 71 · function

```
SDataprepProducersTreeView::SLATE_BEGIN_ARGS(SDataprepProducersTreeView)
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-190304"></a>

## SDataprepProducersTreeView::SLATE_END_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.h, строка 72 · prototype

```
SDataprepProducersTreeView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-190305"></a>

## SDataprepProducersTreeView::GetDisplayIndexOfNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.h, строка 76 · prototype

```
int32 SDataprepProducersTreeView::GetDisplayIndexOfNode(FContentProducerEntryRef InNode)
```

[Разбор связанной реализации](symbols-0191.md#sym-190278)

<a id="sym-190306"></a>

## SDataprepProducersTreeView::Refresh

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.h, строка 79 · prototype

```
void SDataprepProducersTreeView::Refresh()
```

[Разбор связанной реализации](symbols-0191.md#sym-190279)

Комментарий исходника

```
Caches the nodes the VariantManagerNodeTree is using and refreshes the display
```

<a id="sym-190307"></a>

## SDataprepProducersTreeView::OnExpansionChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.h, строка 82 · prototype

```
void SDataprepProducersTreeView::OnExpansionChanged(FContentProducerEntryRef InItem,bool bIsExpanded)
```

[Разбор связанной реализации](symbols-0191.md#sym-190280)

<a id="sym-190308"></a>

## SDataprepProducersTreeView::OnGenerateRow

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.h, строка 83 · prototype

```
TSharedRef<ITableRow> SDataprepProducersTreeView::OnGenerateRow(FContentProducerEntryRef InDisplayNode,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0191.md#sym-190281)

<a id="sym-190309"></a>

## SDataprepProducersTreeView::OnGetChildren

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.h, строка 84 · prototype

```
void SDataprepProducersTreeView::OnGetChildren(FContentProducerEntryRef InParent,TArray<FContentProducerEntryRef> & OutChildren) const
```

[Разбор связанной реализации](symbols-0191.md#sym-190282)

<a id="sym-190310"></a>

## SDataprepProducersTreeView::BuildProducerEntries

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.h, строка 87 · prototype

```
void SDataprepProducersTreeView::BuildProducerEntries()
```

[Разбор связанной реализации](symbols-0191.md#sym-190283)

<a id="sym-190311"></a>

## DECLARE_DELEGATE

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.h, строка 96 · prototype

```
DECLARE_DELEGATE(FDataprepImportProducers)
```

Явное объявление · строки 96–96

```
Объявляет одноадресный делегат. Аргументы объявления — (FDataprepImportProducers). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-190312"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.h, строка 97 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FDataprepImportProducersEnabled)
```

Явное объявление · строки 97–97

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FDataprepImportProducersEnabled). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-190313"></a>

## SDataprepProducersWidget::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.h, строка 103 · function

```
SDataprepProducersWidget::SLATE_BEGIN_ARGS(SDataprepProducersWidget)
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-190314"></a>

## SDataprepProducersWidget::SLATE_ARGUMENT

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.h, строка 104 · prototype

```
SDataprepProducersWidget::SLATE_ARGUMENT(TSharedPtr<FDetailColumnSizeData>,ColumnSizeData)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-190315"></a>

## SDataprepProducersWidget::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.h, строка 111 · prototype

```
void SDataprepProducersWidget::Construct(const FArguments & InArgs,UDataprepAssetProducers * InAssetProducersPtr)
```

[Разбор связанной реализации](symbols-0191.md#sym-190285)

<a id="sym-190316"></a>

## SDataprepProducersWidget::CreateAddProducerMenuWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.h, строка 113 · prototype

```
TSharedRef<SWidget> SDataprepProducersWidget::CreateAddProducerMenuWidget()
```

[Разбор связанной реализации](symbols-0191.md#sym-190289)

<a id="sym-190317"></a>

## SDataprepProducersWidget::Refresh

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.h, строка 115 · function

```
void SDataprepProducersWidget::Refresh()
```

Передаёт управление TreeView->Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 115–115

```
115 Вызывает TreeView->Refresh()
```

<a id="sym-190318"></a>

## SDataprepProducersWidget::GetAddNewMenu

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.h, строка 117 · function

```
TSharedPtr<SWidget> SDataprepProducersWidget::GetAddNewMenu()
```

AST · строки 117–117

```
117 Возвращает AddNewMenu
```

<a id="sym-190319"></a>

## SDataprepProducersWidget::OnAddProducer

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.h, строка 120 · prototype

```
void SDataprepProducersWidget::OnAddProducer(UClass * ProducerClass)
```

[Разбор связанной реализации](symbols-0191.md#sym-190290)

<a id="sym-190320"></a>

## SDataprepProducersWidget::OnDataprepProducersChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.h, строка 123 · prototype

```
void SDataprepProducersWidget::OnDataprepProducersChanged(FDataprepAssetChangeType ChangeType,int32 Index)
```

[Разбор связанной реализации](symbols-0191.md#sym-190288)

<a id="sym-190321"></a>

## FDataprepAssetProducersDetails::MakeDetails

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.h, строка 137 · function

```
TSharedRef<IDetailCustomization> FDataprepAssetProducersDetails::MakeDetails()
```

AST · строки 137–137

```
137 Возвращает MakeShared<FDataprepAssetProducersDetails>()
```

<a id="sym-190322"></a>

## FDataprepAssetProducersDetails::CustomizeDetails

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.h, строка 140 · prototype

```
void FDataprepAssetProducersDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0191.md#sym-190292)

Комментарий исходника

```
Called when details should be customized
```

<a id="sym-190323"></a>

## FDataprepAssetProducersDetails::CreateWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepProducersWidget.h, строка 143 · prototype

```
TSharedRef<SWidget> FDataprepAssetProducersDetails::CreateWidget(UDataprepAssetProducers * Producers)
```

[Разбор связанной реализации](symbols-0191.md#sym-190291)

<a id="sym-190324"></a>

## DataprepStats::STableRow::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepStats.cpp, строка 22 · function

```
DataprepStats::STableRow::SLATE_BEGIN_ARGS(STableRow)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-190325"></a>

## DataprepStats::STableRow::SLATE_END_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepStats.cpp, строка 23 · function

```
DataprepStats::STableRow::SLATE_END_ARGS()
```

Границы Ctags · строки 23–29

```
27 Записывает в ItemPtr значение InItemPtr
28 Вызывает SMultiColumnTableRow<FDataprepStatPtr>::Construct(FSuperRowType::FArguments(), InOwnerTable)
```

<a id="sym-190326"></a>

## DataprepStats::STableRow::CreateTextForCount

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepStats.cpp, строка 31 · function

```
TSharedPtr<STextBlock> DataprepStats::STableRow::CreateTextForCount(const TAttribute<int32> * InAttribute)
```

AST · строки 31–44

```
33 Возвращает SNew(STextBlock) .Text(TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateLambda([=]() { FText CellText = FText::FromString("-"); if (InAttribute->IsSet()) { CellText = FText::AsNumber(InAttribute->Get()); } return CellText; })))
```

<a id="sym-190327"></a>

## DataprepStats::STableRow::CreateTextForCount::__anon0495b6080102

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepStats.cpp, строка 35 · function

```
DataprepStats::STableRow::CreateTextForCount::__anon0495b6080102()
```

Лямбда AST · строки 35–43

```
34 Захват лямбды — [=]
36 Объявляет — FText CellText = FText::FromString("-");
38 Если (InAttribute->IsSet())
40   Записывает в CellText значение FText::AsNumber(InAttribute->Get())
42 Возвращает CellText
```

<a id="sym-190328"></a>

## DataprepStats::STableRow::GenerateWidgetForColumn

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepStats.cpp, строка 46 · function

```
TSharedRef<SWidget> DataprepStats::STableRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 46–118

```
48 Объявляет — TSharedPtr<SBox> CellText;
49 Объявляет — const FLinearColor DividerColor(0.16f, 0.16f, 0.16f);
50 Объявляет — const float MarginHoriz = 12.0f;
51 Объявляет — const float MarginVert = 4.0f;
53 Если (ItemPtr->StatPtr.IsValid())
56   Если (InColumnName == DataprepStats::ColumnNameOnImport)
58     Записывает в CellText значение SNew(SBox) .Padding(FMargin(MarginHoriz, MarginVert)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(ItemPtr->StatPtr->StatName) ]
66   Иначе
66     Если (InColumnName == DataprepStats::ColumnNameOnImportCount || InColumnName == DataprepStats::ColumnNameAfterExecuteCount)
68       Объявляет — TSharedPtr<STextBlock> CountText;
70       Если (InColumnName == DataprepStats::ColumnNameAfterExecuteCount)
72         Записывает в CountText значение CreateTextForCount(&ItemPtr->StatPtr->PostExecuteCount)
73         Вызывает CountText->SetColorAndOpacity(FLinearColor(0.9f, 0.9f, 0.0f))
75       Иначе
77         Записывает в CountText значение CreateTextForCount(&ItemPtr->StatPtr->PreExecuteCount)
80       Записывает в CellText значение SNew(SBox) .Padding(FMargin(MarginHoriz, MarginVert)) .VAlign(VAlign_Center) [ CountText.ToSharedRef() ]
88 Иначе
91   Если (InColumnName == DataprepStats::ColumnNameOnImport)
93     Записывает в CellText значение SNew(SBox) .Padding(FMargin(4, 12, 4, 8)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromName(ItemPtr->StatCategory)) .TextStyle(FAppStyle::Get(), "ContentBrowser.TopBar.Font") ]
102   Иначе
104     Записывает в CellText значение SNew(SBox)
108 Возвращает SNew(SOverlay) +SOverlay::Slot() [ SNew(SColorBlock) .Color(ItemPtr->BgColor) ] +SOverlay::Slot() [ CellText.ToSharedRef() ]
```

<a id="sym-190329"></a>

## SDataprepStats::AddStat

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepStats.cpp, строка 122 · function

```
void SDataprepStats::AddStat(const FName & InStatName,const FName & InStatCategory,const FDataprepStat & InStat)
```

AST · строки 122–160

```
124 Объявляет — int32 CategoryItemIndex = INDEX_NONE;
125 Цикл — for (int32 ItemIndex = 0; ItemIndex < ListEntries.Num(); ++ItemIndex)
127   Если (ListEntries[ItemIndex]->StatCategory == InStatCategory)
129     Записывает в CategoryItemIndex значение ItemIndex
130     Выходит из ближайшего цикла или switch — break;
135 Объявляет — const FLinearColor BgColor1 = FLinearColor::Transparent;
136 Объявляет — const FLinearColor BgColor2 = FLinearColor(0.068f, 0.068f, 0.068f);
138 Если (CategoryItemIndex == INDEX_NONE)
141   Объявляет — FStatListEntryPtr CategoryItemPtr = MakeShared<FStatListEntry>();
142   Записывает в CategoryItemPtr->StatName значение NAME_None
143   Записывает в CategoryItemPtr->StatCategory значение InStatCategory
144   Записывает в CategoryItemPtr->StatPtr значение TSharedPtr<FDataprepStat>()
145   Записывает в CategoryItemPtr->BgColor значение BgColor1
146   Записывает в CategoryItemIndex значение ListEntries.Add(CategoryItemPtr)
147   Вызывает StatCountsMap.Add(InStatCategory, 0)
150 Объявляет — const int32 ItemCount = ++StatCountsMap[InStatCategory];
151 Объявляет — FStatListEntryPtr StatItemPtr = MakeShared<FStatListEntry>();
152 Записывает в StatItemPtr->StatCategory значение InStatCategory
153 Записывает в StatItemPtr->StatName значение InStatName
154 Записывает в StatItemPtr->StatPtr значение MakeShared<FDataprepStat>(InStat)
155 Записывает в StatItemPtr->BgColor значение (ItemCount % 2) == 0 ? BgColor1 : BgColor2
157 Вызывает ListEntries.Insert(StatItemPtr, CategoryItemIndex + ItemCount)
159 Вызывает StatsListView->RebuildList()
```

<a id="sym-190330"></a>

## SDataprepStats::GetStat

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepStats.cpp, строка 162 · function

```
FDataprepStatPtr SDataprepStats::GetStat(const FName & InStatName)
```

AST · строки 162–172

```
164 Цикл — for (int StatIndex = 0; StatIndex < ListEntries.Num(); ++StatIndex)
166   Если (ListEntries[StatIndex]->StatName == InStatName)
168     Возвращает ListEntries[StatIndex]->StatPtr
171 Возвращает FDataprepStatPtr()
```

<a id="sym-190331"></a>

## SDataprepStats::SetStats

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepStats.cpp, строка 174 · function

```
void SDataprepStats::SetStats(const TSharedPtr<FDataprepStats> & InStats,bool bIsPreExecute)
```

AST · строки 174–206

```
176 Объявляет — auto SetSingleStat = [this, InStats, bIsPreExecute](const FName InStatName) { FDataprepStats* Stats = InStats.Get(); FDataprepStatPtr StatPtr = GetStat(InStatName); if (StatPtr.IsValid()) { TAttribute<int32>& Attr = bIsPreExecute ? StatPtr->PreExecuteCount : StatPtr->PostExecuteCount; if (Stats != nullptr) { Attr.Set(Stats->Get(InStatName)); } else { Attr = TAttribute<int32>(); } } };
194 Вызывает SetSingleStat(FDataprepStats::StatNameTriangles)
195 Вызывает SetSingleStat(FDataprepStats::StatNameVertices)
196 Вызывает SetSingleStat(FDataprepStats::StatNameNaniteTriangles)
197 Вызывает SetSingleStat(FDataprepStats::StatNameNaniteVertices)
198 Вызывает SetSingleStat(FDataprepStats::StatNameTextures)
199 Вызывает SetSingleStat(FDataprepStats::StatNameTextureSize)
200 Вызывает SetSingleStat(FDataprepStats::StatNameMeshes)
201 Вызывает SetSingleStat(FDataprepStats::StatNameSkeletalMeshes)
202 Вызывает SetSingleStat(FDataprepStats::StatNameLights)
203 Вызывает SetSingleStat(FDataprepStats::StatNameMaterials)
204 Вызывает SetSingleStat(FDataprepStats::StatNameActors)
205 Вызывает SetSingleStat(FDataprepStats::StatNameActorComponents)
```

<a id="sym-190332"></a>

## SDataprepStats::SetStats::__anon0495b6080202

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepStats.cpp, строка 177 · function

```
SDataprepStats::SetStats::__anon0495b6080202(const FName InStatName)
```

Лямбда AST · строки 177–192

```
176 Захват лямбды — [this, InStats, bIsPreExecute]
178 Объявляет — FDataprepStats* Stats = InStats.Get();
179 Объявляет — FDataprepStatPtr StatPtr = GetStat(InStatName);
180 Если (StatPtr.IsValid())
182   Объявляет — TAttribute<int32>& Attr = bIsPreExecute ? StatPtr->PreExecuteCount : StatPtr->PostExecuteCount;
183   Если (Stats != nullptr)
185     Вызывает Attr.Set(Stats->Get(InStatName))
187   Иначе
189     Записывает в Attr значение TAttribute<int32>()
```

<a id="sym-190333"></a>

## SDataprepStats::ClearStats

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepStats.cpp, строка 208 · function

```
void SDataprepStats::ClearStats(bool bInClearPreExecuteStats,bool bInClearPostExecuteStats)
```

AST · строки 208–226

```
210 Перебор — for (const FStatListEntryPtr& EntryPtr : ListEntries)
212   Если (EntryPtr->StatName == NAME_None)
214     Переходит к следующей итерации — continue;
217   Если (bInClearPreExecuteStats)
219     Записывает в EntryPtr->StatPtr->PreExecuteCount значение TAttribute<int32>()
221   Если (bInClearPostExecuteStats)
223     Записывает в EntryPtr->StatPtr->PostExecuteCount значение TAttribute<int32>()
```

<a id="sym-190334"></a>

## SDataprepStats::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepStats.cpp, строка 228 · function

```
void SDataprepStats::Construct(const FArguments & InArgs)
```

AST · строки 228–263

```
230 Операция — ChildSlot [ SNew(SBorder) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SAssignNew(StatsListView, FDataprepStatListView) .ListItemsSource(&ListEntries) .OnGenerateRow_Lambda([this](FStatListEntryPtr InItem, const TSharedRef<STableViewBase>& InOwnerTable) { return SNew(DataprepStats::STableRow, InOwnerTable, InItem); }) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(DataprepStats::ColumnNameOnImport) .DefaultLabel(FText()) .FillWidth(0.33f) + SHeaderRow::Column(DataprepStats::ColumnNameOnImportCount) .DefaultLabel(LOCTEXT("ColumnPreCountLabel", "On Import")) .FillWidth(0.33f) + SHeaderRow::Column(DataprepStats::ColumnNameAfterExecuteCount) .DefaultLabel(LOCTEXT("ColumnPostCountLabel", "After Execute")) .FillWidth(0.33f) ) ] ] ]
262 Вызывает StatsListView->SetSelectionMode(ESelectionMode::None)
```

<a id="sym-190335"></a>

## SDataprepStats::Construct::__anon0495b6080302

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepStats.cpp, строка 241 · function

```
SDataprepStats::Construct::__anon0495b6080302(FStatListEntryPtr InItem, const TSharedRef<STableViewBase>& InOwnerTable)
```

Лямбда AST · строки 241–243

```
240 Захват лямбды — [this]
242 Возвращает SNew(DataprepStats::STableRow, InOwnerTable, InItem)
```

<a id="sym-190336"></a>

## FDataprepStat::FDataprepStat

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepStats.h, строка 14 · function

```
FDataprepStat::FDataprepStat(const FText & InName,const TAttribute<int32> & InPreExecuteCount=TAttribute<int32> (),const TAttribute<int32> & InPostExecuteCount=TAttribute<int32> ())
```

Выполняет присваивание StatName из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 14–19

```
18 Записывает в StatName значение InName
```

<a id="sym-190337"></a>

## SDataprepStats::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepStats.h, строка 43 · function

```
SDataprepStats::SLATE_BEGIN_ARGS(SDataprepStats)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-190338"></a>

## SDataprepStats::SLATE_END_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepStats.h, строка 44 · prototype

```
SDataprepStats::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-190339"></a>

## SDataprepStats::AddStat

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepStats.h, строка 48 · prototype

```
void SDataprepStats::AddStat(const FName & InStatName,const FName & InStatCategory,const FDataprepStat & InStat)
```

[Разбор связанной реализации](symbols-0191.md#sym-190329)

<a id="sym-190340"></a>

## SDataprepStats::GetStat

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepStats.h, строка 50 · prototype

```
FDataprepStatPtr SDataprepStats::GetStat(const FName & InStatName)
```

[Разбор связанной реализации](symbols-0191.md#sym-190330)

<a id="sym-190341"></a>

## SDataprepStats::SetStats

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepStats.h, строка 52 · prototype

```
void SDataprepStats::SetStats(const TSharedPtr<FDataprepStats> & InStats,bool bIsPreExecute)
```

[Разбор связанной реализации](symbols-0191.md#sym-190331)

<a id="sym-190342"></a>

## SDataprepStats::ClearStats

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SDataprepStats.h, строка 54 · prototype

```
void SDataprepStats::ClearStats(bool bInClearPreExecuteStats,bool bInClearPostExecuteStats)
```

[Разбор связанной реализации](symbols-0191.md#sym-190333)

<a id="sym-190343"></a>

## IDataprepEditorModule::Get

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Public/DataprepEditorModule.h, строка 31 · function

```
IDataprepEditorModule & IDataprepEditorModule::Get()
```

Границы Ctags · строки 31–34

```
33 Возвращает FModuleManager::LoadModuleChecked<IDataprepEditorModule>(DATAPREPEDITOR_MODULE_NAME)
```

<a id="sym-190344"></a>

## IDataprepEditorModule::IsAvailable

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Public/DataprepEditorModule.h, строка 41 · function

```
bool IDataprepEditorModule::IsAvailable()
```

AST · строки 41–44

```
43 Возвращает FModuleManager::Get().IsModuleLoaded(DATAPREPEDITOR_MODULE_NAME)
```

<a id="sym-190345"></a>

## IDataprepEditorModule::CreateDataprepProducersWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Public/DataprepEditorModule.h, строка 46 · prototype

```
TSharedRef<SWidget> IDataprepEditorModule::CreateDataprepProducersWidget(UDataprepAssetProducers * AssetProducers)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-190346"></a>

## IDataprepEditorModule::CreateDataprepDetailsView

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Public/DataprepEditorModule.h, строка 47 · prototype

```
TSharedRef<SWidget> IDataprepEditorModule::CreateDataprepDetailsView(UObject * ObjectToDetail)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-190347"></a>

## DEFINE_LOG_CATEGORY

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Private/DataprepEditorScriptingLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogDataprepEditorScripting)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-190348"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Private/DataprepEditorScriptingLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDataprepEditorScripting,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-190349"></a>

## IMPLEMENT_MODULE

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Private/DataprepEditorScriptingUtilitiesModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,DataprepEditorScriptingUtilities)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-190350"></a>

## EditorDataprepAssetLibraryUtils::LogInvalidDataprepAssetInterface

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Private/EditorDataprepAssetLibrary.cpp, строка 14 · function

```
void EditorDataprepAssetLibraryUtils::LogInvalidDataprepAssetInterface()
```

Текст тела в диапазоне Ctags · строки 14–17

```
16 Строка реализации — UE_LOGF(LogDataprepEditorScripting, Error, "The dataprep asset interface was null.")
```

<a id="sym-190351"></a>

## EditorDataprepAssetLibraryUtils::LogInvalidDataprepAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Private/EditorDataprepAssetLibrary.cpp, строка 19 · function

```
void EditorDataprepAssetLibraryUtils::LogInvalidDataprepAsset()
```

Текст тела в диапазоне Ctags · строки 19–22

```
21 Строка реализации — UE_LOGF(LogDataprepEditorScripting, Error, "The dataprep asset was null.")
```

<a id="sym-190352"></a>

## EditorDataprepAssetLibraryUtils::LogInvalidDataprepAction

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Private/EditorDataprepAssetLibrary.cpp, строка 24 · function

```
void EditorDataprepAssetLibraryUtils::LogInvalidDataprepAction()
```

Передаёт управление UE_LOGF с аргументами LogDataprepEditorScripting, Error, "The dataprep action was null.". Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает UE_LOGF(LogDataprepEditorScripting, Error, "The dataprep action was null.")
```

<a id="sym-190353"></a>

## EditorDataprepAssetLibraryUtils::GetProducers

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Private/EditorDataprepAssetLibrary.cpp, строка 29 · function

```
const UDataprepAssetProducers * EditorDataprepAssetLibraryUtils::GetProducers(const UDataprepAssetInterface * DataprepAssetInterface)
```

AST · строки 29–39

```
31 Если ( DataprepAssetInterface )
33   Объявляет — const UDataprepAssetProducers* Producers = DataprepAssetInterface->GetProducers();
34   Вызывает check( Producers )
35   Возвращает Producers
38 Возвращает nullptr
```

<a id="sym-190354"></a>

## EditorDataprepAssetLibraryUtils::GetProducers

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Private/EditorDataprepAssetLibrary.cpp, строка 41 · function

```
UDataprepAssetProducers * EditorDataprepAssetLibraryUtils::GetProducers(UDataprepAssetInterface * DataprepAssetInterface)
```

AST · строки 41–44

```
43 Возвращает const_cast<UDataprepAssetProducers*>( GetProducers(const_cast<const UDataprepAssetInterface*>( DataprepAssetInterface ) ) )
```

<a id="sym-190355"></a>

## EditorDataprepAssetLibraryUtils::AddProducer

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Private/EditorDataprepAssetLibrary.cpp, строка 46 · function

```
UDataprepContentProducer * EditorDataprepAssetLibraryUtils::AddProducer(UDataprepAssetInterface * DataprepAssetInterface,const TSubclassOf<UDataprepContentProducer> & ProducerClass,bool bIsAutomated)
```

AST · строки 46–74

```
48 Если ( !DataprepAssetInterface )
50   Вызывает EditorDataprepAssetLibraryUtils::LogInvalidDataprepAssetInterface()
51   Возвращает nullptr
54 Объявляет — UClass* Class = ProducerClass.Get();
55 Если ( !Class || bool(Class->ClassFlags & CLASS_Abstract) )
57   Вызывает UE_LOGF(LogDataprepEditorScripting, Error, "Cannot add a producer because the class is not abstract or null")
58   Возвращает nullptr
61 Если ( UDataprepAssetProducers* Producers = EditorDataprepAssetLibraryUtils::GetProducers( DataprepAssetInterface ) )
63   Если ( bIsAutomated )
65     Возвращает Producers->AddProducerAutomated(Class)
67   Иначе
69     Возвращает Producers->AddProducer(Class)
73 Возвращает nullptr
```

<a id="sym-190356"></a>

## UEditorDataprepAssetLibrary::ExecuteDataprep

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Private/EditorDataprepAssetLibrary.cpp, строка 78 · function

```
bool UEditorDataprepAssetLibrary::ExecuteDataprep(UDataprepAssetInterface * DataprepAssetInterface,EDataprepReportMethod LogReportingMethod,EDataprepReportMethod ProgressReportingMethod)
```

AST с фрагментами · строки 78–124

```
80 Если ( DataprepAssetInterface )
82   Если ( nullptr == DataprepAssetInterface->GetConsumer() )
84     Вызывает UE_LOGF( LogDataprepEditorScripting, Error, "Cannot execute recipe: no Dataprep consumer found." )
85     Возвращает false
88   Объявляет — TSharedPtr<IDataprepLogger> Logger;
89   Объявляет — TSharedPtr<IDataprepProgressReporter> Reporter;
91   Выбор ветви — switch (LogReportingMethod)
93     Ветка EDataprepReportMethod::StandardLog
94     Ветка EDataprepReportMethod::SameFeedbackAsEditor
95       Записывает в Logger значение MakeShared<FDataprepCoreUtils::FDataprepLogger>()
96       Выходит из ближайшего цикла или switch — break;
97     Ветка EDataprepReportMethod::NoFeedback
98     Ветка default
99       Выходит из ближайшего цикла или switch — break;
102   Выбор ветви — switch (ProgressReportingMethod)
104     Ветка EDataprepReportMethod::StandardLog
105       Записывает в Reporter значение MakeShared<FDataprepCoreUtils::FDataprepProgressTextReporter>()
106       Выходит из ближайшего цикла или switch — break;
107     Ветка EDataprepReportMethod::SameFeedbackAsEditor
108       Записывает в Reporter значение MakeShared<FDataprepCoreUtils::FDataprepProgressUIReporter>()
109       Выходит из ближайшего цикла или switch — break;
110     Ветка EDataprepReportMethod::NoFeedback
111       Выходит из ближайшего цикла или switch — break;
112     Ветка default
113       Выходит из ближайшего цикла или switch — break;
116   Возвращает FDataprepCoreUtils::ExecuteDataprep( DataprepAssetInterface, Logger, Reporter )
118 Иначе
120   Вызывает EditorDataprepAssetLibraryUtils::LogInvalidDataprepAssetInterface()
123 Возвращает false
```

<a id="sym-190357"></a>

## UEditorDataprepAssetLibrary::GetProducersCount

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Private/EditorDataprepAssetLibrary.cpp, строка 126 · function

```
int32 UEditorDataprepAssetLibrary::GetProducersCount(const UDataprepAssetInterface * DataprepAssetInterface)
```

AST · строки 126–138

```
128 Если ( !DataprepAssetInterface )
130   Вызывает EditorDataprepAssetLibraryUtils::LogInvalidDataprepAssetInterface()
132 Иначе
132   Если ( const UDataprepAssetProducers* Producers = EditorDataprepAssetLibraryUtils::GetProducers( DataprepAssetInterface ) )
134     Возвращает Producers->GetProducersCount()
137 Возвращает INDEX_NONE
```

<a id="sym-190358"></a>

## UEditorDataprepAssetLibrary::GetProducer

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Private/EditorDataprepAssetLibrary.cpp, строка 140 · function

```
UDataprepContentProducer * UEditorDataprepAssetLibrary::GetProducer(UDataprepAssetInterface * DataprepAssetInterface,int32 Index)
```

AST · строки 140–152

```
142 Если ( !DataprepAssetInterface )
144   Вызывает EditorDataprepAssetLibraryUtils::LogInvalidDataprepAssetInterface()
146 Иначе
146   Если ( UDataprepAssetProducers* Producers = EditorDataprepAssetLibraryUtils::GetProducers( DataprepAssetInterface ) )
148     Возвращает Producers->GetProducer( Index )
151 Возвращает nullptr
```

<a id="sym-190359"></a>

## UEditorDataprepAssetLibrary::RemoveProducer

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Private/EditorDataprepAssetLibrary.cpp, строка 154 · function

```
void UEditorDataprepAssetLibrary::RemoveProducer(UDataprepAssetInterface * DataprepAssetInterface,int32 Index)
```

AST · строки 154–164

```
156 Если ( !DataprepAssetInterface )
158   Вызывает EditorDataprepAssetLibraryUtils::LogInvalidDataprepAssetInterface()
160 Иначе
160   Если (UDataprepAssetProducers * Producers = EditorDataprepAssetLibraryUtils::GetProducers(DataprepAssetInterface))
162     Вызывает Producers->RemoveProducer( Index )
```

<a id="sym-190360"></a>

## UEditorDataprepAssetLibrary::AddProducer

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Private/EditorDataprepAssetLibrary.cpp, строка 166 · function

```
UDataprepContentProducer * UEditorDataprepAssetLibrary::AddProducer(UDataprepAssetInterface * DataprepAssetInterface,TSubclassOf<UDataprepContentProducer> ProducerClass)
```

AST · строки 166–170

```
168 Объявляет — constexpr bool bIsAutomated = false;
169 Возвращает EditorDataprepAssetLibraryUtils::AddProducer( DataprepAssetInterface, ProducerClass, bIsAutomated )
```

<a id="sym-190361"></a>

## UEditorDataprepAssetLibrary::AddProducerAutomated

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Private/EditorDataprepAssetLibrary.cpp, строка 172 · function

```
UDataprepContentProducer * UEditorDataprepAssetLibrary::AddProducerAutomated(UDataprepAssetInterface * DataprepAssetInterface,TSubclassOf<UDataprepContentProducer> ProducerClass)
```

AST · строки 172–176

```
174 Объявляет — constexpr bool bIsAutomated = true;
175 Возвращает EditorDataprepAssetLibraryUtils::AddProducer( DataprepAssetInterface, ProducerClass, bIsAutomated )
```

<a id="sym-190362"></a>

## UEditorDataprepAssetLibrary::GetActionCount

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Private/EditorDataprepAssetLibrary.cpp, строка 178 · function

```
int32 UEditorDataprepAssetLibrary::GetActionCount(UDataprepAsset * DataprepAsset)
```

AST · строки 178–190

```
180 Если ( DataprepAsset )
182   Возвращает DataprepAsset->GetActionCount()
184 Иначе
186   Вызывает EditorDataprepAssetLibraryUtils::LogInvalidDataprepAsset()
189 Возвращает INDEX_NONE
```

<a id="sym-190363"></a>

## UEditorDataprepAssetLibrary::RemoveAction

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Private/EditorDataprepAssetLibrary.cpp, строка 192 · function

```
void UEditorDataprepAssetLibrary::RemoveAction(UDataprepAsset * DataprepAsset,int32 Index)
```

AST · строки 192–202

```
194 Если ( DataprepAsset )
196   Вызывает DataprepAsset->RemoveAction( Index )
198 Иначе
200   Вызывает EditorDataprepAssetLibraryUtils::LogInvalidDataprepAsset()
```

<a id="sym-190364"></a>

## UEditorDataprepAssetLibrary::AddAction

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Private/EditorDataprepAssetLibrary.cpp, строка 204 · function

```
UDataprepActionAsset * UEditorDataprepAssetLibrary::AddAction(UDataprepAsset * DataprepAsset)
```

AST · строки 204–219

```
207 Объявляет — UDataprepActionAsset* NewDataprepAction = nullptr;
209 Если ( DataprepAsset )
211   Записывает в NewDataprepAction значение DataprepAsset->GetAction( DataprepAsset->AddAction() )
213 Иначе
215   Вызывает EditorDataprepAssetLibraryUtils::LogInvalidDataprepAsset()
218 Возвращает NewDataprepAction
```

<a id="sym-190365"></a>

## UEditorDataprepAssetLibrary::AddActionByDuplication

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Private/EditorDataprepAssetLibrary.cpp, строка 221 · function

```
UDataprepActionAsset * UEditorDataprepAssetLibrary::AddActionByDuplication(UDataprepAsset * DataprepAsset,UDataprepActionAsset * ActionToDuplicate)
```

AST с фрагментами · строки 221–240

```
223 Объявляет — UDataprepActionAsset* NewDataprepAction = nullptr;
225 Если ( !DataprepAsset )
227   Вызывает EditorDataprepAssetLibraryUtils::LogInvalidDataprepAsset()
229 Иначе
229   Если ( !ActionToDuplicate )
231     Вызывает UE_LOGF(LogDataprepEditorScripting, Error, "The action to duplicate is null.")
233   Иначе
235     Объявляет — uint32 NewActionIndex = DataprepAsset->AddAction( ActionToDuplicate );
236     Записывает в NewDataprepAction значение DataprepAsset->GetAction( NewActionIndex )
239 Возвращает NewDataprepAction
```

<a id="sym-190366"></a>

## UEditorDataprepAssetLibrary::SwapActions

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Private/EditorDataprepAssetLibrary.cpp, строка 242 · function

```
void UEditorDataprepAssetLibrary::SwapActions(UDataprepAsset * DataprepAsset,int32 FirstActionIndex,int32 SecondActionIndex)
```

AST · строки 242–252

```
244 Если ( DataprepAsset )
246   Вызывает DataprepAsset->SwapActions( FirstActionIndex, SecondActionIndex )
248 Иначе
250   Вызывает EditorDataprepAssetLibraryUtils::LogInvalidDataprepAsset()
```

<a id="sym-190367"></a>

## UEditorDataprepAssetLibrary::GetAction

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Private/EditorDataprepAssetLibrary.cpp, строка 254 · function

```
UDataprepActionAsset * UEditorDataprepAssetLibrary::GetAction(UDataprepAsset * DataprepAsset,int32 Index)
```

AST · строки 254–266

```
256 Если ( DataprepAsset )
258   Возвращает DataprepAsset->GetAction( Index )
260 Иначе
262   Вызывает EditorDataprepAssetLibraryUtils::LogInvalidDataprepAsset()
265 Возвращает nullptr
```

<a id="sym-190368"></a>

## UEditorDataprepAssetLibrary::GetConsumer

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Private/EditorDataprepAssetLibrary.cpp, строка 268 · function

```
UDataprepContentConsumer * UEditorDataprepAssetLibrary::GetConsumer(UDataprepAssetInterface * DataprepAssetInterface)
```

AST · строки 268–280

```
270 Если ( DataprepAssetInterface )
272   Возвращает DataprepAssetInterface->GetConsumer()
274 Иначе
276   Вызывает EditorDataprepAssetLibraryUtils::LogInvalidDataprepAssetInterface()
279 Возвращает nullptr
```

<a id="sym-190369"></a>

## UEditorDataprepAssetLibrary::GetStepsCount

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Private/EditorDataprepAssetLibrary.cpp, строка 282 · function

```
int32 UEditorDataprepAssetLibrary::GetStepsCount(UDataprepActionAsset * DataprepAction)
```

AST · строки 282–291

```
284 Если (DataprepAction)
286   Возвращает DataprepAction->GetStepsCount()
289 Вызывает EditorDataprepAssetLibraryUtils::LogInvalidDataprepAction()
290 Возвращает INDEX_NONE
```

<a id="sym-190370"></a>

## UEditorDataprepAssetLibrary::AddStep

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Private/EditorDataprepAssetLibrary.cpp, строка 293 · function

```
UDataprepParameterizableObject * UEditorDataprepAssetLibrary::AddStep(UDataprepActionAsset * DataprepAction,TSubclassOf<UDataprepParameterizableObject> StepType)
```

AST · строки 293–309

```
295 Если (DataprepAction)
297   Объявляет — int32 NewActionIndex = DataprepAction->AddStep(StepType);
298   Если (NewActionIndex != INDEX_NONE)
300     Возвращает DataprepAction->GetStep(NewActionIndex)->GetStepObject()
303 Иначе
305   Вызывает EditorDataprepAssetLibraryUtils::LogInvalidDataprepAction()
308 Возвращает nullptr
```

<a id="sym-190371"></a>

## UEditorDataprepAssetLibrary::AddStepByDuplication

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Private/EditorDataprepAssetLibrary.cpp, строка 311 · function

```
UDataprepParameterizableObject * UEditorDataprepAssetLibrary::AddStepByDuplication(UDataprepActionAsset * DataprepAction,UDataprepParameterizableObject * StepObject)
```

AST · строки 311–327

```
313 Если (DataprepAction)
315   Объявляет — int32 NewActionIndex = DataprepAction->AddStep( StepObject );
316   Если ( NewActionIndex != INDEX_NONE )
318     Возвращает DataprepAction->GetStep( NewActionIndex )->GetStepObject()
321 Иначе
323   Вызывает EditorDataprepAssetLibraryUtils::LogInvalidDataprepAction()
326 Возвращает nullptr
```

<a id="sym-190372"></a>

## UEditorDataprepAssetLibrary::RemoveStep

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Private/EditorDataprepAssetLibrary.cpp, строка 329 · function

```
void UEditorDataprepAssetLibrary::RemoveStep(UDataprepActionAsset * DataprepAction,int32 Index)
```

AST · строки 329–339

```
331 Если ( DataprepAction )
333   Объявляет — int32 NewActionIndex = DataprepAction->RemoveStep( Index );
335 Иначе
337   Вызывает EditorDataprepAssetLibraryUtils::LogInvalidDataprepAction()
```

<a id="sym-190373"></a>

## UEditorDataprepAssetLibrary::MoveStep

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Private/EditorDataprepAssetLibrary.cpp, строка 341 · function

```
void UEditorDataprepAssetLibrary::MoveStep(UDataprepActionAsset * DataprepAction,int32 StepIndex,int32 DestinationIndex)
```

AST · строки 341–351

```
343 Если ( DataprepAction )
345   Объявляет — int32 NewActionIndex = DataprepAction->MoveStep( StepIndex, DestinationIndex );
347 Иначе
349   Вызывает EditorDataprepAssetLibraryUtils::LogInvalidDataprepAction()
```

<a id="sym-190374"></a>

## UEditorDataprepAssetLibrary::SwapSteps

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Private/EditorDataprepAssetLibrary.cpp, строка 353 · function

```
void UEditorDataprepAssetLibrary::SwapSteps(UDataprepActionAsset * DataprepAction,int32 FirstIndex,int32 SecondIndex)
```

AST · строки 353–363

```
355 Если ( DataprepAction )
357   Объявляет — int32 NewActionIndex = DataprepAction->SwapSteps( FirstIndex, SecondIndex );
359 Иначе
361   Вызывает EditorDataprepAssetLibraryUtils::LogInvalidDataprepAction()
```

<a id="sym-190375"></a>

## UEditorDataprepAssetLibrary::GetStepObject

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Private/EditorDataprepAssetLibrary.cpp, строка 365 · function

```
UDataprepParameterizableObject * UEditorDataprepAssetLibrary::GetStepObject(UDataprepActionAsset * DataprepAction,int32 Index)
```

AST · строки 365–380

```
367 Если ( DataprepAction )
369   Если ( UDataprepActionStep* Step = DataprepAction->GetStep(Index).Get() )
371     Возвращает Step->GetStepObject()
374 Иначе
376   Вызывает EditorDataprepAssetLibraryUtils::LogInvalidDataprepAction()
379 Возвращает nullptr
```

<a id="sym-190376"></a>

## UEditorDataprepAssetLibrary::ExecuteDataprep

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Public/EditorDataprepAssetLibrary.h, строка 68 · prototype

```
bool UEditorDataprepAssetLibrary::ExecuteDataprep(UDataprepAssetInterface * DataprepAssetInterface,EDataprepReportMethod LogReportingMethod,EDataprepReportMethod ProgressReportingMethod)
```

[Разбор связанной реализации](symbols-0191.md#sym-190356)

Комментарий исходника

```
Runs the Dataprep asset's producers, execute its recipe and finally runs the consumer to output the results.
@param	DataprepAssetInterface		Dataprep asset to run.
@param	LogReportingMethod		Chose the way the log from the producers, operations and consumer will be reported (this will only affect the log from dataprep).
@param	ProgressReportingMethod		The way that the progress updates will be reported.
@return	True if successful.
```

<a id="sym-190377"></a>

## UEditorDataprepAssetLibrary::GetProducersCount

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Public/EditorDataprepAssetLibrary.h, строка 76 · prototype

```
int32 UEditorDataprepAssetLibrary::GetProducersCount(const UDataprepAssetInterface * DataprepAssetInterface)
```

[Разбор связанной реализации](symbols-0191.md#sym-190357)

Комментарий исходника

```
Get number of the producer of a dataprep asset
@param DataprepAssetInterface The dataprep asset from which to get the number of producer
@return The number of producers of a dataprep asset
```

<a id="sym-190378"></a>

## UEditorDataprepAssetLibrary::GetProducer

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Public/EditorDataprepAssetLibrary.h, строка 84 · prototype

```
UDataprepContentProducer * UEditorDataprepAssetLibrary::GetProducer(UDataprepAssetInterface * DataprepAssetInterface,int32 Index)
```

[Разбор связанной реализации](symbols-0191.md#sym-190358)

Комментарий исходника

```
Get a producer from a dataprep asset.
@param DataprepAssetInterface The dataprep asset from which the producer will be retrieved
@param Index The index of the producer in the dataprep asset
```

<a id="sym-190379"></a>

## UEditorDataprepAssetLibrary::RemoveProducer

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Public/EditorDataprepAssetLibrary.h, строка 92 · prototype

```
void UEditorDataprepAssetLibrary::RemoveProducer(UDataprepAssetInterface * DataprepAssetInterface,int32 Index)
```

[Разбор связанной реализации](symbols-0191.md#sym-190359)

Комментарий исходника

```
Remove a producer from a dataprep asset
@param DataprepAssetInterface The dataprep asset from which the producer will be removed
@param Index Index of the producer to remove
```

<a id="sym-190380"></a>

## UEditorDataprepAssetLibrary::AddProducer

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Public/EditorDataprepAssetLibrary.h, строка 101 · prototype

```
UDataprepContentProducer * UEditorDataprepAssetLibrary::AddProducer(UDataprepAssetInterface * DataprepAssetInterface,TSubclassOf<UDataprepContentProducer> ProducerClass)
```

[Разбор связанной реализации](symbols-0191.md#sym-190360)

Комментарий исходника

```
Add a producer to a dataprep asset (The producer will act as if was call from the dataprep editor, use the automated version if you don't want any ui)
@param DataprepAssetInterface The dataprep asset on which the producer will be added.
@param ProducerClass The type of producer to add
@return The created producer
```

<a id="sym-190381"></a>

## UEditorDataprepAssetLibrary::AddProducerAutomated

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Public/EditorDataprepAssetLibrary.h, строка 110 · prototype

```
UDataprepContentProducer * UEditorDataprepAssetLibrary::AddProducerAutomated(UDataprepAssetInterface * DataprepAssetInterface,TSubclassOf<UDataprepContentProducer> ProducerClass)
```

[Разбор связанной реализации](symbols-0191.md#sym-190361)

Комментарий исходника

```
Add a producer to a dataprep asset
@param DataprepAssetInterface The dataprep asset on which the producer will be added.
@param ProducerClass The type of producer to add
@return The created producer
```

<a id="sym-190382"></a>

## UEditorDataprepAssetLibrary::GetActionCount

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Public/EditorDataprepAssetLibrary.h, строка 118 · prototype

```
int32 UEditorDataprepAssetLibrary::GetActionCount(UDataprepAsset * DataprepAsset)
```

[Разбор связанной реализации](symbols-0191.md#sym-190362)

Комментарий исходника

```
Get number of actions of a dataprep asset
@param DataprepAsset The dataprep asset from which to get the number of action
@return The number of actions of a dataprep asset
```

<a id="sym-190383"></a>

## UEditorDataprepAssetLibrary::RemoveAction

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Public/EditorDataprepAssetLibrary.h, строка 126 · prototype

```
void UEditorDataprepAssetLibrary::RemoveAction(UDataprepAsset * DataprepAsset,int32 Index)
```

[Разбор связанной реализации](symbols-0191.md#sym-190363)

Комментарий исходника

```
Remove an action from a dataprep asset
@param DataprepAsset The dataprep asset from which the action will be removed
@param Index Index of the action to remove
```

<a id="sym-190384"></a>

## UEditorDataprepAssetLibrary::AddAction

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Public/EditorDataprepAssetLibrary.h, строка 135 · prototype

```
UDataprepActionAsset * UEditorDataprepAssetLibrary::AddAction(UDataprepAsset * DataprepAsset)
```

[Разбор связанной реализации](symbols-0191.md#sym-190364)

Комментарий исходника

```
Add an action to a dataprep asset
@param DataprepAsset The dataprep asset to which the action will added
@return the new action
@note the action is added at the end of the action list
```

<a id="sym-190385"></a>

## UEditorDataprepAssetLibrary::AddActionByDuplication

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Public/EditorDataprepAssetLibrary.h, строка 145 · prototype

```
UDataprepActionAsset * UEditorDataprepAssetLibrary::AddActionByDuplication(UDataprepAsset * DataprepAsset,UDataprepActionAsset * ActionToDuplicate)
```

[Разбор связанной реализации](symbols-0191.md#sym-190365)

Комментарий исходника

```
Add an action to a dataprep asset
@param DataprepAsset The dataprep asset to which the action will added
@param ActionToDuplicate The action that will be duplicated
@return the new action
@note the action is added at the end of the action list
```

<a id="sym-190386"></a>

## UEditorDataprepAssetLibrary::SwapActions

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Public/EditorDataprepAssetLibrary.h, строка 154 · prototype

```
void UEditorDataprepAssetLibrary::SwapActions(UDataprepAsset * DataprepAsset,int32 FirstActionIndex,int32 SecondActionIndex)
```

[Разбор связанной реализации](symbols-0191.md#sym-190366)

Комментарий исходника

```
Swap the actions of a dataprep asset
@param DataprepAsset The dataprep asset on which the actions will swapped
@param FirstActionIndex The index of the first action
@param SecondActionIndex The index of the second action
```

<a id="sym-190387"></a>

## UEditorDataprepAssetLibrary::GetAction

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Public/EditorDataprepAssetLibrary.h, строка 162 · prototype

```
UDataprepActionAsset * UEditorDataprepAssetLibrary::GetAction(UDataprepAsset * DataprepAsset,int32 Index)
```

[Разбор связанной реализации](symbols-0191.md#sym-190367)

Комментарий исходника

```
Get an action from a dataprep asset.
@param DataprepAsset The dataprep asset from which the action will be retrieved
@param Index The index of the action in the dataprep asset
```

<a id="sym-190388"></a>

## UEditorDataprepAssetLibrary::GetConsumer

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Public/EditorDataprepAssetLibrary.h, строка 169 · prototype

```
UDataprepContentConsumer * UEditorDataprepAssetLibrary::GetConsumer(UDataprepAssetInterface * DataprepAssetInterface)
```

[Разбор связанной реализации](symbols-0191.md#sym-190368)

Комментарий исходника

```
Access the consumer of a dataprep asset
@param DataprepAssetInterface The dataprep asset from which the consumer retrieved
```

<a id="sym-190389"></a>

## UEditorDataprepAssetLibrary::GetStepsCount

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Public/EditorDataprepAssetLibrary.h, строка 177 · prototype

```
int32 UEditorDataprepAssetLibrary::GetStepsCount(UDataprepActionAsset * DataprepAction)
```

[Разбор связанной реализации](symbols-0191.md#sym-190369)

Комментарий исходника

```
Get the number of steps for a dataprep action
@param DataprepAction The dataprep action from which we will count the number steps
@return The number of steps the dataprep action
```

<a id="sym-190390"></a>

## UEditorDataprepAssetLibrary::AddStep

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Public/EditorDataprepAssetLibrary.h, строка 186 · prototype

```
UDataprepParameterizableObject * UEditorDataprepAssetLibrary::AddStep(UDataprepActionAsset * DataprepAction,TSubclassOf<UDataprepParameterizableObject> StepType)
```

[Разбор связанной реализации](symbols-0191.md#sym-190370)

Комментарий исходника

```
Add a step to a dataprep action
@param DataprepAction The dataprep action on which the step will be added
@param StepType The type of the step we want to add. It can be a fetcher (for the filters) or a operation.z
@return The object of the new step
```

<a id="sym-190391"></a>

## UEditorDataprepAssetLibrary::AddStepByDuplication

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Public/EditorDataprepAssetLibrary.h, строка 195 · prototype

```
UDataprepParameterizableObject * UEditorDataprepAssetLibrary::AddStepByDuplication(UDataprepActionAsset * DataprepAction,UDataprepParameterizableObject * StepObject)
```

[Разбор связанной реализации](symbols-0191.md#sym-190371)

Комментарий исходника

```
Add a step to a dataprep action by duplicating the step object
@param DataprepAction The dataprep action on which the step will be added
@param StepObject The step that will be duplicated into the action
@return The object of the new step
```

<a id="sym-190392"></a>

## UEditorDataprepAssetLibrary::RemoveStep

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Public/EditorDataprepAssetLibrary.h, строка 203 · prototype

```
void UEditorDataprepAssetLibrary::RemoveStep(UDataprepActionAsset * DataprepAction,int32 Index)
```

[Разбор связанной реализации](symbols-0191.md#sym-190372)

Комментарий исходника

```
Remove a step from the action
@param DataprepAction The dataprep action from which we will remove the step
@param Index the index of the step to remove
```

<a id="sym-190393"></a>

## UEditorDataprepAssetLibrary::MoveStep

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Public/EditorDataprepAssetLibrary.h, строка 212 · prototype

```
void UEditorDataprepAssetLibrary::MoveStep(UDataprepActionAsset * DataprepAction,int32 StepIndex,int32 DestinationIndex)
```

[Разбор связанной реализации](symbols-0191.md#sym-190373)

Комментарий исходника

```
Move a step of the dataprep action
@param DataprepAction The dataprep action on which a step will be moved
@param StepIndex The index of the step to move
@param DestinationIndex The index where the step will be moved
```

<a id="sym-190394"></a>

## UEditorDataprepAssetLibrary::SwapSteps

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Public/EditorDataprepAssetLibrary.h, строка 221 · prototype

```
void UEditorDataprepAssetLibrary::SwapSteps(UDataprepActionAsset * DataprepAction,int32 FirstIndex,int32 SecondIndex)
```

[Разбор связанной реализации](symbols-0191.md#sym-190374)

Комментарий исходника

```
Swap the steps of a dataprep action
@param DataprepAction The dataprep action on which the step will be swapped
@param FirstIndex The index of the first step
@param SecondIndex The index of the seconds step
```

<a id="sym-190395"></a>

## UEditorDataprepAssetLibrary::GetStepObject

Plugins/Enterprise/DataprepEditor/Source/DataprepEditorScriptingUtilities/Public/EditorDataprepAssetLibrary.h, строка 230 · prototype

```
UDataprepParameterizableObject * UEditorDataprepAssetLibrary::GetStepObject(UDataprepActionAsset * DataprepAction,int32 Index)
```

[Разбор связанной реализации](symbols-0191.md#sym-190375)

Комментарий исходника

```
Return the object of a step from the dataprep action
@param DataprepAction The dataprep action on which the step object will retrieve
@param Index The index of the step
@return The retrieved step object (Generally a dataprep operation or filter)
```

<a id="sym-190396"></a>

## DataprepEditingOperationTime::FTimeLogger::FTimeLogger

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 49 · function

```
DataprepEditingOperationTime::FTimeLogger::FTimeLogger(const FString & InText,FLogFunc && InLogFunc)
```

AST · строки 49–55

```
50 Инициализирует — : StartTime( FPlatformTime::Cycles64() ) , Text( InText ) , LogFunc(MoveTemp(InLogFunc))
54 Вызывает UE_LOGF( LogDataprep, Log, "%ls ...", *Text )
```

<a id="sym-190397"></a>

## DataprepEditingOperationTime::FTimeLogger::~FTimeLogger

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 57 · function

```
DataprepEditingOperationTime::FTimeLogger::~FTimeLogger()
```

AST · строки 57–66

```
60 Объявляет — double ElapsedSeconds = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartTime);
62 Объявляет — int ElapsedMin = int(ElapsedSeconds / 60.0);
63 Обновляет ElapsedSeconds операцией -= с 60.0 * (double)ElapsedMin
64 Объявляет — FText Msg = FText::Format( LOCTEXT("DataprepOperation_LogTime", "{0} took {1} min {2} s."), FText::FromString( Text ), ElapsedMin, FText::FromString( FString::Printf( TEXT("%.3f"), ElapsedSeconds ) ) );
65 Вызывает LogFunc( Msg )
```

<a id="sym-190398"></a>

## DatasmithEditingOperationsUtils::FindActorsToMerge

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 78 · prototype

```
void DatasmithEditingOperationsUtils::FindActorsToMerge(const TArray<AActor * > & ChildrenActors,TArray<AActor * > & ActorsToMerge)
```

[Разбор связанной реализации](symbols-0191.md#sym-190431)

<a id="sym-190399"></a>

## DatasmithEditingOperationsUtils::FindActorsToCollapseOrDelete

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 79 · prototype

```
void DatasmithEditingOperationsUtils::FindActorsToCollapseOrDelete(const TArray<AActor * > & ActorsToVisit,TArray<AActor * > & ActorsToCollapse,TArray<UObject * > & ActorsToDelete)
```

[Разбор связанной реализации](symbols-0191.md#sym-190432)

<a id="sym-190400"></a>

## DatasmithEditingOperationsUtils::GetRootActors

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 80 · prototype

```
void DatasmithEditingOperationsUtils::GetRootActors(UWorld * World,TArray<AActor * > & RootActors)
```

[Разбор связанной реализации](symbols-0191.md#sym-190433)

<a id="sym-190401"></a>

## DatasmithEditingOperationsUtils::GetComponentsToMerge

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 81 · prototype

```
void DatasmithEditingOperationsUtils::GetComponentsToMerge(UWorld * & World,const TArray<UObject * > & InObjects,TArray<UStaticMeshComponent * > & ComponentsToMerge)
```

[Разбор связанной реализации](symbols-0191.md#sym-190434)

<a id="sym-190402"></a>

## DatasmithEditingOperationsUtils::CollectObjectsToDeleteAfterMeshMerging

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 82 · prototype

```
TArray<UObject * > DatasmithEditingOperationsUtils::CollectObjectsToDeleteAfterMeshMerging(TArray<UStaticMeshComponent * > & InMergedComponents)
```

[Разбор связанной реализации](symbols-0191.md#sym-190435)

<a id="sym-190403"></a>

## DatasmithEditingOperationsUtils::GetActorDepth

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 84 · function

```
int32 DatasmithEditingOperationsUtils::GetActorDepth(AActor * Actor)
```

AST · строки 84–87

```
86 Возвращает Actor ? 1 + GetActorDepth(Actor->GetAttachParentActor()) : 0
```

<a id="sym-190404"></a>

## DatasmithEditingOperationsUtils::FMergingData::FMergingData

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 92 · prototype

```
DatasmithEditingOperationsUtils::FMergingData::FMergingData(const TArray<UPrimitiveComponent * > & PrimitiveComponents)
```

[Разбор связанной реализации](symbols-0191.md#sym-190437)

<a id="sym-190405"></a>

## DatasmithEditingOperationsUtils::FMergingData::Equals

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 94 · prototype

```
bool DatasmithEditingOperationsUtils::FMergingData::Equals(const FMergingData & Other)
```

[Разбор связанной реализации](symbols-0191.md#sym-190438)

<a id="sym-190406"></a>

## UDataprepDeleteObjectsOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 100 · function

```
void UDataprepDeleteObjectsOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

AST · строки 100–170

```
102 Ветка препроцессора — #ifdef LOG_TIME
103   Объявляет — DataprepEditingOperationTime::FTimeLogger TimeLogger( TEXT("RemoveObjects"), [&]( FText Text) { this->LogInfo( Text ); });
107 Операция — struct FActorAndDepth { AActor* Actor; int32 Depth; }
113 Объявляет — TArray<FActorAndDepth> ActorsToDelete;
114 Вызывает ActorsToDelete.Reserve(InContext.Objects.Num())
116 Объявляет — TArray<UObject*> ObjectsToDelete;
117 Вызывает ObjectsToDelete.Reserve(InContext.Objects.Num())
119 Перебор — for (UObject* Object : InContext.Objects)
121   Если ( !ensure(Object) || !IsValid(Object) )
123     Переходит к следующей итерации — continue;
126   Если (AActor* Actor = Cast< AActor >( Object ))
128     Вызывает ActorsToDelete.Add(FActorAndDepth{Actor, DatasmithEditingOperationsUtils::GetActorDepth(Actor)})
130   Иначе
130     Если (FDataprepCoreUtils::IsAsset(Object))
132       Вызывает ObjectsToDelete.Add(Object)
137 Вызывает ActorsToDelete.Sort([](const FActorAndDepth& Lhs, const FActorAndDepth& Rhs){ return Lhs.Depth > Rhs.Depth; })
139 Объявляет — bool bSelectionAffected = false;
140 Перебор — for (const FActorAndDepth& ActorInfo : ActorsToDelete)
142   Объявляет — AActor* Actor = ActorInfo.Actor;
144   Если (Actor && Actor->GetRootComponent())
147     Объявляет — TArray< USceneComponent* > AttachChildren = Actor->GetRootComponent()->GetAttachChildren();
148     Объявляет — USceneComponent* AttachParent = Actor->GetRootComponent()->GetAttachParent();
150     Перебор — for ( USceneComponent* ChildComponent : AttachChildren )
152       Если (ChildComponent)
155         Объявляет — AActor* Owner = ChildComponent->GetOwner();
156         Если ( Owner == Actor || !IsValid(Owner) || InContext.Objects.Contains(Owner) /* Slow!!! */)
158           Переходит к следующей итерации — continue;
161         Вызывает ChildComponent->AttachToComponent( AttachParent, FAttachmentTransformRules::KeepWorldTransform )
166   Вызывает ObjectsToDelete.Add( Actor )
169 Вызывает DeleteObjects( ObjectsToDelete )
```

<a id="sym-190407"></a>

## UDataprepDeleteObjectsOperation::OnExecution_Implementation::__anon3a3fbede0102

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 103 · function

```
UDataprepDeleteObjectsOperation::OnExecution_Implementation::__anon3a3fbede0102( FText Text)
```

Лямбда AST · строки 103–103

```
103 Захват лямбды — [&]
103 Вызывает this->LogInfo( Text )
```

<a id="sym-190408"></a>

## UDataprepDeleteObjectsOperation::OnExecution_Implementation::__anon3a3fbede0202

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 137 · function

```
UDataprepDeleteObjectsOperation::OnExecution_Implementation::__anon3a3fbede0202(const FActorAndDepth& Lhs, const FActorAndDepth& Rhs)
```

Лямбда AST · строки 137–137

```
137 Захват лямбды — []
137 Возвращает Lhs.Depth > Rhs.Depth
```

<a id="sym-190409"></a>

## UDataprepMergeActorsOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 172 · function

```
void UDataprepMergeActorsOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

AST · строки 172–223

```
174 Объявляет — TArray<UStaticMeshComponent*> ComponentsToMerge;
175 Объявляет — UWorld* CurrentWorld = nullptr;
177 Вызывает DatasmithEditingOperationsUtils::GetComponentsToMerge(CurrentWorld, InContext.Objects, ComponentsToMerge)
180 Если ( ComponentsToMerge.Num() < 2)
182   Вызывает UE_LOGF( LogDataprep, Log, "No static mesh actors to merge" )
183   Завершает вызов без значения
186 Ветка препроцессора — #ifdef LOG_TIME
187   Объявляет — DataprepEditingOperationTime::FTimeLogger TimeLogger( TEXT("MergeActors"), [&]( FText Text) { this->LogInfo( Text ); });
190 Если (!MergeStaticMeshActors(CurrentWorld, ComponentsToMerge, NewActorLabel.IsEmpty() ? TEXT("Merged") : *NewActorLabel ))
192   Завершает вызов без значения
196 Если (MergedActor->GetRootComponent() == nullptr)
198   Объявляет — USceneComponent* RootComponent = NewObject< USceneComponent >( MergedActor, USceneComponent::StaticClass(), *MergedActor->GetActorLabel(), RF_Transactional );
200   Вызывает MergedActor->AddInstanceComponent( RootComponent )
201   Вызывает MergedActor->SetRootComponent( RootComponent )
204 Вызывает MergedActor->GetRootComponent()->SetWorldLocation( MergedMeshWorldLocation )
206 Объявляет — AActor* Owner = ComponentsToMerge[0]->GetOwner<AActor>();
207 Вызывает ensure( Owner )
209 Если ( AActor* OwnerParent = Owner ? Owner->GetAttachParentActor() : nullptr )
213   Вызывает MergedActor->GetRootComponent()->AttachToComponent( OwnerParent->GetRootComponent(), FAttachmentTransformRules::KeepWorldTransform )
217 Объявляет — TArray<UObject*> ObjectsToDelete = DatasmithEditingOperationsUtils::CollectObjectsToDeleteAfterMeshMerging(ComponentsToMerge);
219 Если ( ObjectsToDelete.Num() > 0 )
221   Вызывает DeleteObjects( ObjectsToDelete )
```

<a id="sym-190410"></a>

## UDataprepMergeActorsOperation::OnExecution_Implementation::__anon3a3fbede0302

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 187 · function

```
UDataprepMergeActorsOperation::OnExecution_Implementation::__anon3a3fbede0302( FText Text)
```

Лямбда AST · строки 187–187

```
187 Захват лямбды — [&]
187 Вызывает this->LogInfo( Text )
```

<a id="sym-190411"></a>

## UDataprepMergeActorsOperation::MergeStaticMeshActors

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 225 · function

```
bool UDataprepMergeActorsOperation::MergeStaticMeshActors(UWorld * World,const TArray<UStaticMeshComponent * > & ComponentsToMerge,const FString & RootName,bool bCreateActor)
```

AST · строки 225–286

```
227 Объявляет — TSet<UStaticMesh*> StaticMeshes;
228 Объявляет — TArray<UPrimitiveComponent*> PrimitiveComponentsToMerge;
229 Перебор — for(UStaticMeshComponent* StaticMeshComponent : ComponentsToMerge)
231   Вызывает PrimitiveComponentsToMerge.Add(StaticMeshComponent)
233   Если (StaticMeshComponent->GetStaticMesh()->GetRenderData() == nullptr)
235     Вызывает StaticMeshes.Add(StaticMeshComponent->GetStaticMesh())
239 Объявляет — DataprepOperationsLibraryUtil::FStaticMeshBuilder StaticMeshBuilder( StaticMeshes );
244 Объявляет — const IMeshMergeUtilities& MeshUtilities = FModuleManager::Get().LoadModuleChecked<IMeshMergeModule>("MeshMergeUtilities").GetUtilities();
246 Объявляет — FMeshMergingSettings MergeSettings;
247 Записывает в MergeSettings.PivotType значение bPivotPointAtZero ? EMeshMergePivotType::WorldOrigin : EMeshMergePivotType::Automatic
249 Объявляет — TArray<UObject*> CreatedAssets;
250 Объявляет — const float ScreenAreaSize = TNumericLimits<float>::Max();
251 Объявляет — FVector MMWL;
252 Вызывает MeshUtilities.MergeComponentsToStaticMesh( PrimitiveComponentsToMerge, World, MergeSettings, nullptr, GetTransientPackage(), FString(), CreatedAssets, MMWL, ScreenAreaSize, true)
253 Записывает в MergedMeshWorldLocation значение MMWL
255 Объявляет — UStaticMesh* UtilitiesMergedMesh = nullptr;
256 Если (!CreatedAssets.FindItemByClass(&UtilitiesMergedMesh))
258   Вызывает UE_LOGF(LogDataprep, Error, "MergeStaticMeshActors failed. No mesh was created.")
259   Возвращает false
263 Записывает в MergedMesh значение Cast<UStaticMesh>( AddAsset( UtilitiesMergedMesh, NewActorLabel.IsEmpty() ? TEXT("Merged_Mesh") : *NewActorLabel ) )
264 Если (!MergedMesh)
266   Вызывает UE_LOGF(LogDataprep, Error, "MergeStaticMeshActors failed. Internal error while creating the merged mesh.")
267   Возвращает false
270 Если (bCreateActor == true)
273   Записывает в MergedActor значение Cast<AStaticMeshActor>( CreateActor( AStaticMeshActor::StaticClass(), NewActorLabel.IsEmpty() ? TEXT("Merged_Actor") : *NewActorLabel ) )
274   Если (!MergedActor)
276     Вызывает UE_LOGF(LogDataprep, Error, "MergeStaticMeshActors failed. Internal error while creating the merged actor.")
277     Возвращает false
280   Вызывает MergedActor->GetStaticMeshComponent()->SetStaticMesh(MergedMesh)
281   Вызывает MergedActor->SetActorLabel(NewActorLabel)
282   Вызывает World->UpdateCullDistanceVolumes(MergedActor, MergedActor->GetStaticMeshComponent())
285 Возвращает true
```

<a id="sym-190412"></a>

## UDataprepCreateProxyMeshOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 288 · function

```
void UDataprepCreateProxyMeshOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

AST · строки 288–458

```
290 Объявляет — TArray<UStaticMeshComponent*> ComponentsToMerge;
291 Объявляет — UWorld* CurrentWorld = nullptr;
293 Вызывает DatasmithEditingOperationsUtils::GetComponentsToMerge(CurrentWorld, InContext.Objects, ComponentsToMerge)
296 Если (ComponentsToMerge.Num() == 0)
298   Вызывает UE_LOGF(LogDataprep, Log, "No static mesh to merge")
299   Завершает вызов без значения
303 Объявляет — TSet<UStaticMesh*> StaticMeshes;
304 Перебор — for(UPrimitiveComponent* PrimitiveComponent : ComponentsToMerge)
306   Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(PrimitiveComponent))
308     Если (StaticMeshComponent->GetStaticMesh()->GetRenderData() == nullptr)
310       Вызывает StaticMeshes.Add(StaticMeshComponent->GetStaticMesh())
315 Объявляет — DataprepOperationsLibraryUtil::FStaticMeshBuilder StaticMeshBuilder( StaticMeshes );
318 Объявляет — FMeshProxySettings ProxySettings;
319 Записывает в ProxySettings.bOverrideVoxelSize значение false
321 Объявляет — const float Coefficient = 2.0f * Quality / 100.0f;
323 Объявляет — const float MinScreenSize = Coefficient <= 1.0f ? 100.0f : 300.0f;
324 Объявляет — const float MaxScreenSize = Coefficient <= 1.0f ? 300.0f : 1200.0f;
325 Записывает в ProxySettings.ScreenSize значение FMath::FloorToInt( FMath::Lerp( MinScreenSize, MaxScreenSize, Coefficient <= 1.0f ? Coefficient : Coefficient - 1.0f ) + 0.5f )
328 Записывает в ProxySettings.bReuseMeshLightmapUVs значение true
329 Вызывает StaticMeshes.Empty( ComponentsToMerge.Num() )
330 Перебор — for(UPrimitiveComponent* PrimitiveComponent : ComponentsToMerge)
332   Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(PrimitiveComponent))
334     Если (StaticMeshComponent->GetStaticMesh())
336       Вызывает StaticMeshes.Add( StaticMeshComponent->GetStaticMesh() )
341 Перебор — for(UStaticMesh* StaticMesh : StaticMeshes)
343   Объявляет — const FMeshBuildSettings& BuildSettings = StaticMesh->GetSourceModel(0).BuildSettings;
344   Если (!BuildSettings.bGenerateLightmapUVs)
346     Записывает в ProxySettings.bReuseMeshLightmapUVs значение false
347     Выходит из ближайшего цикла или switch — break;
349   Иначе
349     Если (FMeshDescription* MeshDescription = StaticMesh->GetMeshDescription( 0 ))
351       Объявляет — FStaticMeshAttributes Attributes(*MeshDescription);
352       Объявляет — bool bHasValidLightmapUVs = Attributes.GetVertexInstanceUVs().IsValid() && Attributes.GetVertexInstanceUVs().GetNumChannels() > BuildSettings.SrcLightmapIndex && Attributes.GetVertexInstanceUVs().GetNumChannels() > BuildSettings.DstLightmapIndex;
355       Если (!bHasValidLightmapUVs)
357         Записывает в ProxySettings.bReuseMeshLightmapUVs значение false
358         Выходит из ближайшего цикла или switch — break;
364 Записывает в ProxySettings.MaterialSettings.bMetallicMap значение true
365 Записывает в ProxySettings.MaterialSettings.bRoughnessMap значение true
367 Объявляет — const int32 TextureSize = (Coefficient <= 0.5f) ? 512 : ((Coefficient <= 1.0f) ? 1024 : ((Coefficient <= 1.5f) ? 2048 : 4096 ));
368 Записывает в ProxySettings.MaterialSettings.TextureSize значение FIntPoint( TextureSize, TextureSize )
370 Объявляет — const TCHAR* ProxyBasePackageName = TEXT("TOREPLACE");
373 Объявляет — FCreateProxyDelegate ProxyDelegate;
374 Вызывает ProxyDelegate.BindLambda( [&](const FGuid Guid, TArray<UObject*>& AssetsToSync ) { UStaticMesh* ProxyMesh = nullptr; if(!AssetsToSync.FindItemByClass(&ProxyMesh)) { UE_LOGF(LogDataprep, Error, "CreateProxyMesh failed. No mesh was created."); return; } // Add asset to set of assets in Dataprep action working set MergedMesh = Cast<UStaticMesh>(AddAsset(ProxyMesh, NewActorLabel.IsEmpty() ? TEXT("Proxy_Mesh") : *NewActorLabel)); if(!MergedMesh) { UE_LOGF(LogDataprep, Error, "CreateProxyMesh failed. Internal error while creating the merged mesh."); return; } // Place new mesh in the world (on a new actor) MergedActor = Cast<AStaticMeshActor>(CreateActor(AStaticMeshActor::StaticClass(), NewActorLabel.IsEmpty() ? TEXT("Proxy_Actor") : *NewActorLabel)); if(!MergedActor) { UE_LOGF(LogDataprep, Error, "CreateProxyMesh failed. Internal error while creating the merged actor."); return; } MergedActor->GetStaticMeshComponent()->SetStaticMesh(MergedMesh); MergedActor->SetActorLabel(NewActorLabel.IsEmpty() ? TEXT("Proxy_Actor") : *NewActorLabel); CurrentWorld->UpdateCullDistanceVolumes(MergedActor, MergedActor->GetStaticMeshComponent()); // Add the other assets created by the merge, i.e. material, texture, etc, to the context TArray< TPair< UObject*, UObject* > > RedirectionMap; RedirectionMap.Reserve( AssetsToSync.Num() ); for(UObject* Object : AssetsToSync) { if( Cast<UStaticMesh>(Object) != ProxyMesh) { const FString AssetName = Object->GetName().Replace( ProxyBasePackageName, NewActorLabel.IsEmpty() ? *GetDisplayOperationName().ToString() : *NewActorLabel, ESearchCase::CaseSensitive ); UObject* AssetFromMerge = AddAsset( Object, *AssetName ); RedirectionMap.Emplace( AssetFromMerge, Object ); } } // Update references accordingly for(TPair< UObject*, UObject* >& MapEntry : RedirectionMap) { TArray<UObject*> ObjectsToReplace(&MapEntry.Value, 1); ObjectTools::ForceReplaceReferences( MapEntry.Key, ObjectsToReplace ); } })
426 Объявляет — FGuid JobGuid = FGuid::NewGuid();
428 Объявляет — const IMeshMergeUtilities& MergeUtilities = FModuleManager::Get().LoadModuleChecked<IMeshMergeModule>("MeshMergeUtilities").GetUtilities();
430 Вызывает MergeUtilities.CreateProxyMesh(ComponentsToMerge, ProxySettings, nullptr, GetTransientPackage(), ProxyBasePackageName, JobGuid, ProxyDelegate)
433 Если (MergedActor->GetRootComponent() == nullptr)
435   Объявляет — USceneComponent* RootComponent = NewObject< USceneComponent >(MergedActor, USceneComponent::StaticClass(), *MergedActor->GetActorLabel(), RF_Transactional);
437   Вызывает MergedActor->AddInstanceComponent(RootComponent)
438   Вызывает MergedActor->SetRootComponent(RootComponent)
441 Объявляет — AActor* Owner = ComponentsToMerge[0]->GetOwner<AActor>();
442 Вызывает ensure( Owner )
444 Если ( AActor* OwnerParent = Owner ? Owner->GetAttachParentActor() : nullptr )
448   Вызывает MergedActor->GetRootComponent()->AttachToComponent( OwnerParent->GetRootComponent(), FAttachmentTransformRules::KeepWorldTransform )
452 Объявляет — TArray<UObject*> ObjectsToDelete = DatasmithEditingOperationsUtils::CollectObjectsToDeleteAfterMeshMerging(ComponentsToMerge);
454 Если ( ObjectsToDelete.Num() > 0 )
456   Вызывает DeleteObjects( ObjectsToDelete )
```

<a id="sym-190413"></a>

## UDataprepCreateProxyMeshOperation::OnExecution_Implementation::__anon3a3fbede0402

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 375 · function

```
UDataprepCreateProxyMeshOperation::OnExecution_Implementation::__anon3a3fbede0402(const FGuid Guid, TArray<UObject*>& AssetsToSync )
```

Лямбда AST · строки 375–424

```
374 Захват лямбды — [&]
376 Объявляет — UStaticMesh* ProxyMesh = nullptr;
377 Если (!AssetsToSync.FindItemByClass(&ProxyMesh))
379   Вызывает UE_LOGF(LogDataprep, Error, "CreateProxyMesh failed. No mesh was created.")
380   Завершает вызов без значения
384 Записывает в MergedMesh значение Cast<UStaticMesh>(AddAsset(ProxyMesh, NewActorLabel.IsEmpty() ? TEXT("Proxy_Mesh") : *NewActorLabel))
385 Если (!MergedMesh)
387   Вызывает UE_LOGF(LogDataprep, Error, "CreateProxyMesh failed. Internal error while creating the merged mesh.")
388   Завершает вызов без значения
392 Записывает в MergedActor значение Cast<AStaticMeshActor>(CreateActor(AStaticMeshActor::StaticClass(), NewActorLabel.IsEmpty() ? TEXT("Proxy_Actor") : *NewActorLabel))
393 Если (!MergedActor)
395   Вызывает UE_LOGF(LogDataprep, Error, "CreateProxyMesh failed. Internal error while creating the merged actor.")
396   Завершает вызов без значения
399 Вызывает MergedActor->GetStaticMeshComponent()->SetStaticMesh(MergedMesh)
400 Вызывает MergedActor->SetActorLabel(NewActorLabel.IsEmpty() ? TEXT("Proxy_Actor") : *NewActorLabel)
401 Вызывает CurrentWorld->UpdateCullDistanceVolumes(MergedActor, MergedActor->GetStaticMeshComponent())
404 Объявляет — TArray< TPair< UObject*, UObject* > > RedirectionMap;
405 Вызывает RedirectionMap.Reserve( AssetsToSync.Num() )
407 Перебор — for(UObject* Object : AssetsToSync)
409   Если ( Cast<UStaticMesh>(Object) != ProxyMesh)
411     Объявляет — const FString AssetName = Object->GetName().Replace( ProxyBasePackageName, NewActorLabel.IsEmpty() ? *GetDisplayOperationName().ToString() : *NewActorLabel, ESearchCase::CaseSensitive );
412     Объявляет — UObject* AssetFromMerge = AddAsset( Object, *AssetName );
414     Вызывает RedirectionMap.Emplace( AssetFromMerge, Object )
419 Перебор — for(TPair< UObject*, UObject* >& MapEntry : RedirectionMap)
421   Объявляет — TArray<UObject*> ObjectsToReplace(&MapEntry.Value, 1);
422   Вызывает ObjectTools::ForceReplaceReferences( MapEntry.Key, ObjectsToReplace )
```

<a id="sym-190414"></a>

## UDataprepDeleteUnusedAssetsOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 460 · function

```
void UDataprepDeleteUnusedAssetsOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

AST · строки 460–549

```
462 Объявляет — UWorld* World = nullptr;
464 Объявляет — TSet<UObject*> UsedAssets;
465 Вызывает UsedAssets.Reserve(InContext.Objects.Num())
467 Объявляет — auto CollectAssets = [&UsedAssets](UMaterialInterface* MaterialInterface ) { UsedAssets.Add(MaterialInterface); if(UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(MaterialInterface)) { if(MaterialInstance->Parent) { UsedAssets.Add(MaterialInstance->Parent); } } TArray<UTexture*> Textures; MaterialInterface->GetUsedTextures(Textures); for (UTexture* Texture : Textures) { UsedAssets.Add(Texture); } };
486 Ветка препроцессора — #ifdef LOG_TIME
487   Объявляет — DataprepEditingOperationTime::FTimeLogger TimeLogger( TEXT("CleanWorld"), [&]( FText Text) { this->LogInfo( Text ); });
490 Перебор — for (UObject* Object : InContext.Objects)
492   Если ( !ensure(Object) || !IsValid(Object) )
494     Переходит к следующей итерации — continue;
497   Если (AActor* Actor = Cast< AActor >( Object ))
499     Записывает в World значение Actor->GetWorld()
501     Объявляет — TArray<UActorComponent*> Components = Actor->GetComponents().Array();
502     Вызывает Components.Append( Actor->GetInstanceComponents() )
504     Перебор — for(UActorComponent* Component : Components)
506       Если (UStaticMeshComponent* MeshComponent = Cast<UStaticMeshComponent>(Component))
508         Если (UStaticMesh* StaticMesh = MeshComponent->GetStaticMesh())
510           Вызывает UsedAssets.Add(StaticMesh)
512           Перебор — for(FStaticMaterial& StaticMaterial : StaticMesh->GetStaticMaterials())
514             Если (UMaterialInterface* MaterialInterface = StaticMaterial.MaterialInterface)
516               Вызывает CollectAssets(MaterialInterface)
521         Перебор — for(UMaterialInterface* MaterialInterface : MeshComponent->OverrideMaterials)
523           Если (MaterialInterface)
525             Вызывает CollectAssets(MaterialInterface)
531   Иначе
531     Если (ULevelSequence* LevelSequence = Cast<ULevelSequence>(Object))
533       Вызывает UsedAssets.Add(LevelSequence)
537 Объявляет — TArray<UObject*> ObjectsToDelete;
538 Вызывает ObjectsToDelete.Reserve(InContext.Objects.Num())
540 Перебор — for(UObject* Object : InContext.Objects)
542   Если (FDataprepCoreUtils::IsAsset(Object) && !UsedAssets.Contains(Object))
544     Вызывает ObjectsToDelete.Add(Object)
548 Вызывает DeleteObjects( ObjectsToDelete )
```

<a id="sym-190415"></a>

## UDataprepDeleteUnusedAssetsOperation::OnExecution_Implementation::__anon3a3fbede0502

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 468 · function

```
UDataprepDeleteUnusedAssetsOperation::OnExecution_Implementation::__anon3a3fbede0502(UMaterialInterface* MaterialInterface )
```

Лямбда AST · строки 468–484

```
467 Захват лямбды — [&UsedAssets]
469 Вызывает UsedAssets.Add(MaterialInterface)
470 Если (UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(MaterialInterface))
472   Если (MaterialInstance->Parent)
474     Вызывает UsedAssets.Add(MaterialInstance->Parent)
478 Объявляет — TArray<UTexture*> Textures;
479 Вызывает MaterialInterface->GetUsedTextures(Textures)
480 Перебор — for (UTexture* Texture : Textures)
482   Вызывает UsedAssets.Add(Texture)
```

<a id="sym-190416"></a>

## UDataprepDeleteUnusedAssetsOperation::OnExecution_Implementation::__anon3a3fbede0602

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 487 · function

```
UDataprepDeleteUnusedAssetsOperation::OnExecution_Implementation::__anon3a3fbede0602( FText Text)
```

Лямбда AST · строки 487–487

```
487 Захват лямбды — [&]
487 Вызывает this->LogInfo( Text )
```

<a id="sym-190417"></a>

## UDataprepCompactSceneGraphOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 551 · function

```
void UDataprepCompactSceneGraphOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

AST · строки 551–583

```
553 Ветка препроцессора — #ifdef LOG_TIME
554   Объявляет — DataprepEditingOperationTime::FTimeLogger TimeLogger(TEXT("CompactSceneGraph"), [&](FText Text) { this->LogInfo(Text); });
557 Объявляет — TMap<AActor*, bool> VisibilityMap;
558 Перебор — for (UObject* Object : InContext.Objects)
560   Если (!ensure(Object) || !IsValid(Object))
562     Переходит к следующей итерации — continue;
565   Если (AActor* Actor = Cast<AActor>(Object))
567     Вызывает IsActorVisible(Actor, VisibilityMap)
571 Объявляет — TArray<UObject*> ObjectsToDelete;
572 Вызывает ObjectsToDelete.Reserve(InContext.Objects.Num())
574 Перебор — for (const TPair<AActor*, bool>& ActorVisiblity : VisibilityMap)
576   Если (!ActorVisiblity.Value)
578     Вызывает ObjectsToDelete.Add(ActorVisiblity.Key)
582 Вызывает DeleteObjects(ObjectsToDelete)
```

<a id="sym-190418"></a>

## UDataprepCompactSceneGraphOperation::OnExecution_Implementation::__anon3a3fbede0702

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 554 · function

```
UDataprepCompactSceneGraphOperation::OnExecution_Implementation::__anon3a3fbede0702(FText Text)
```

Лямбда AST · строки 554–554

```
554 Захват лямбды — [&]
554 Вызывает this->LogInfo(Text)
```

<a id="sym-190419"></a>

## UDataprepSpawnActorsAtLocation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 585 · function

```
void UDataprepSpawnActorsAtLocation::OnExecution_Implementation(const FDataprepContext & InContext)
```

AST · строки 585–680

```
587 Ветка препроцессора — #ifdef LOG_TIME
588   Объявляет — DataprepEditingOperationTime::FTimeLogger TimeLogger(TEXT("SpawnActorsAtLocation"), [&](FText Text) { this->LogInfo(Text); });
591 Если (!SelectedAsset)
593   Вызывает UE_LOGF(LogDataprep, Log, "No asset was selected")
594   Завершает вызов без значения
597 Перебор — for (UObject* Object : InContext.Objects)
599   Если (!ensure(Object) || !IsValid(Object))
601     Переходит к следующей итерации — continue;
604   Если (AActor* Actor = Cast<AActor>(Object))
606     Объявляет — const FAssetData AssetData(SelectedAsset);
608     Если (!AssetData.IsValid())
610       Переходит к следующей итерации — continue;
613     Объявляет — UClass* AssetClass = Cast<UClass>(SelectedAsset);
615     Если (AssetClass == nullptr)
617       Записывает в AssetClass значение SelectedAsset->GetClass()
618       Вызывает check(AssetClass)
624     Объявляет — const TArray<UActorFactory*>& ActorFactories = GEditor->ActorFactories;
625     Объявляет — UActorFactory* ActorFactory = nullptr;
626     Цикл — for (int32 FactoryIdx = 0; FactoryIdx < ActorFactories.Num(); FactoryIdx++)
629       Объявляет — FText UnusedErrorMessage;
630       Если (ActorFactories[FactoryIdx]->CanCreateActorFrom(AssetData, UnusedErrorMessage))
632         Записывает в ActorFactory значение ActorFactories[FactoryIdx]
633         Выходит из ближайшего цикла или switch — break;
637     Если (!ActorFactory)
639       Переходит к следующей итерации — continue;
643     Объявляет — AActor* DefaultActor = ActorFactory->GetDefaultActor(AssetData);
644     Вызывает check(DefaultActor)
646     Объявляет — AActor* NewActor = CreateActor(DefaultActor->GetClass(), Actor->GetName());
647     Вызывает check(NewActor)
649     Если (AStaticMeshActor* StaticMeshActor = Cast<AStaticMeshActor>( NewActor ))
652       Объявляет — UStaticMesh* StaticMesh = CastChecked<UStaticMesh>(SelectedAsset);
655       Объявляет — UStaticMeshComponent* StaticMeshComponent = StaticMeshActor->GetStaticMeshComponent();
656       Вызывает check(StaticMeshComponent)
658       Вызывает StaticMeshComponent->UnregisterComponent()
660       Вызывает StaticMeshComponent->SetStaticMesh(StaticMesh)
661       Если (StaticMesh->GetRenderData())
663         Записывает в StaticMeshComponent->StaticMeshDerivedDataKey значение StaticMesh->GetRenderData()->DerivedDataKey
667       Вызывает StaticMeshComponent->RegisterComponent()
670     Вызывает NewActor->SetActorRelativeTransform(Actor->GetRootComponent()->GetRelativeTransform())
671     Вызывает NewActor->SetActorLabel(Actor->GetActorLabel() + TEXT("_SA"))
673     Объявляет — AActor* ParentActor = Actor->GetAttachParentActor();
674     Если (ParentActor)
676       Вызывает NewActor->AttachToActor(ParentActor, FAttachmentTransformRules::KeepRelativeTransform)
```

<a id="sym-190420"></a>

## UDataprepSpawnActorsAtLocation::OnExecution_Implementation::__anon3a3fbede0802

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 588 · function

```
UDataprepSpawnActorsAtLocation::OnExecution_Implementation::__anon3a3fbede0802(FText Text)
```

Лямбда AST · строки 588–588

```
588 Захват лямбды — [&]
588 Вызывает this->LogInfo(Text)
```

<a id="sym-190421"></a>

## UDataprepSpawnActorsAtLocation::SetAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 682 · function

```
void UDataprepSpawnActorsAtLocation::SetAsset(UObject * Asset)
```

AST · строки 682–686

```
684 Вызывает Modify()
685 Записывает в SelectedAsset значение Asset
```

<a id="sym-190422"></a>

## FDataprepSpawnActorsAtLocationDetails::CreateWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 688 · function

```
TSharedRef<SWidget> FDataprepSpawnActorsAtLocationDetails::CreateWidget()
```

AST · строки 688–710

```
690 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0) .MaxWidth(100.0f) [ SAssignNew(AssetPickerAnchor, SComboButton) .ButtonStyle(FAppStyle::Get(), "PropertyEditor.AssetComboStyle") .ContentPadding(FMargin(2, 2, 2, 1)) .MenuPlacement(MenuPlacement_BelowAnchor) .ButtonContent() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "PropertyEditor.AssetClass") .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .Text(this, &FDataprepSpawnActorsAtLocationDetails::OnGetComboTextValue) .ToolTipText(this, &FDataprepSpawnActorsAtLocationDetails::GetObjectToolTip) ] .OnGetMenuContent(this, &FDataprepSpawnActorsAtLocationDetails::GenerateAssetPicker) ]
```

<a id="sym-190423"></a>

## FDataprepSpawnActorsAtLocationDetails::GetAssetData

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 712 · function

```
const FAssetData & FDataprepSpawnActorsAtLocationDetails::GetAssetData() const
```

Границы Ctags · строки 712–731

```
714 Если (DataprepOperation->SelectedAsset)
716   Если (FSoftObjectPath(DataprepOperation->SelectedAsset) == CachedAssetData.GetSoftObjectPath())
719     Записывает в CachedAssetData значение FAssetData(DataprepOperation->SelectedAsset, true)
722 Иначе
724   Если (CachedAssetData.IsValid())
726     Записывает в CachedAssetData значение FAssetData()
730 Возвращает CachedAssetData
```

<a id="sym-190424"></a>

## FDataprepSpawnActorsAtLocationDetails::GetObjectToolTip

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 733 · function

```
FText FDataprepSpawnActorsAtLocationDetails::GetObjectToolTip() const
```

AST · строки 733–743

```
735 Объявляет — FText Value = FText::GetEmpty();
736 Объявляет — const FAssetData& CurrentAssetData = GetAssetData();
738 Если (CurrentAssetData.IsValid())
740   Записывает в Value значение FText::FromString(CurrentAssetData.GetFullName())
742 Возвращает Value
```

<a id="sym-190425"></a>

## FDataprepSpawnActorsAtLocationDetails::OnGetComboTextValue

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 745 · function

```
FText FDataprepSpawnActorsAtLocationDetails::OnGetComboTextValue() const
```

AST · строки 745–758

```
747 Объявляет — FText Value = LOCTEXT( "DefaultComboText", "Select Asset" );
749 Если (DataprepOperation->SelectedAsset != nullptr)
751   Объявляет — const FAssetData& CurrentAssetData = GetAssetData();
752   Если (CurrentAssetData.IsValid())
754     Записывает в Value значение FText::FromString(CurrentAssetData.AssetName.ToString())
757 Возвращает Value
```

<a id="sym-190426"></a>

## FDataprepSpawnActorsAtLocationDetails::GenerateAssetPicker

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 760 · function

```
TSharedRef<SWidget> FDataprepSpawnActorsAtLocationDetails::GenerateAssetPicker()
```

AST · строки 760–785

```
762 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
764 Объявляет — FAssetPickerConfig AssetPickerConfig;
765 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UStaticMesh::StaticClass()->GetClassPathName())
766 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UBlueprint::StaticClass()->GetClassPathName())
767 Записывает в AssetPickerConfig.bAllowNullSelection значение true
768 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
769 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &FDataprepSpawnActorsAtLocationDetails::OnAssetSelectedFromPicker)
770 Записывает в AssetPickerConfig.OnAssetEnterPressed значение FOnAssetEnterPressed::CreateSP(this, &FDataprepSpawnActorsAtLocationDetails::OnAssetEnterPressedInPicker)
771 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
772 Записывает в AssetPickerConfig.bAllowDragging значение false
774 Возвращает SNew(SBox) .HeightOverride(300) .WidthOverride(300) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] ]
```

<a id="sym-190427"></a>

## FDataprepSpawnActorsAtLocationDetails::OnAssetSelectedFromPicker

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 787 · function

```
void FDataprepSpawnActorsAtLocationDetails::OnAssetSelectedFromPicker(const struct FAssetData & AssetData)
```

AST · строки 787–802

```
789 Если (AssetPickerAnchor.IsValid())
791   Вызывает AssetPickerAnchor->SetIsOpen(false)
795   Вызывает AssetPickerAnchor.Reset()
799 Объявляет — FScopedTransaction Transaction( LOCTEXT("SpawnActorSetAsset", "Choose Asset for Spawn Actor") );
800 Вызывает DataprepOperation->SetAsset(AssetData.GetAsset())
```

<a id="sym-190428"></a>

## FDataprepSpawnActorsAtLocationDetails::OnAssetEnterPressedInPicker

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 804 · function

```
void FDataprepSpawnActorsAtLocationDetails::OnAssetEnterPressedInPicker(const TArray<FAssetData> & InSelectedAssets)
```

AST · строки 804–810

```
806 Если (InSelectedAssets.Num() > 0)
808   Вызывает OnAssetSelectedFromPicker(InSelectedAssets[0])
```

<a id="sym-190429"></a>

## FDataprepSpawnActorsAtLocationDetails::CustomizeDetails

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 812 · function

```
void FDataprepSpawnActorsAtLocationDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 812–842

```
814 Объявляет — TArray< TWeakObjectPtr< UObject > > Objects;
816 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
817 Вызывает check(Objects.Num() > 0)
819 Записывает в DataprepOperation значение Cast< UDataprepSpawnActorsAtLocation >(Objects[0].Get())
820 Вызывает check(DataprepOperation)
822 Вызывает DetailBuilder.HideCategory(FName(TEXT("Warning")))
823 Объявляет — IDetailCategoryBuilder& ImportSettingsCategoryBuilder = DetailBuilder.EditCategory(FName(TEXT("SelectedAsset_Internal")), FText::GetEmpty(), ECategoryPriority::Important);
826 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UDataprepSpawnActorsAtLocation, SelectedAsset))
828 Объявляет — FDetailWidgetRow& CustomAssetImportRow = ImportSettingsCategoryBuilder.AddCustomRow(FText::FromString(TEXT("Selected Asset")));
830 Операция — CustomAssetImportRow.NameContent() [ SNew(STextBlock) .Text(LOCTEXT("DatasmithActorOperationsLabel", "Selected Asset")) .ToolTipText(LOCTEXT("DatasmithMeshOperationsTooltip", "Selected Asset to spawn Actor from")) .Font(DetailBuilder.GetDetailFont()) ]
838 Операция — CustomAssetImportRow.ValueContent() [ CreateWidget() ]
```

<a id="sym-190430"></a>

## UDataprepCompactSceneGraphOperation::IsActorVisible

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 844 · function

```
bool UDataprepCompactSceneGraphOperation::IsActorVisible(AActor * Actor,TMap<AActor *,bool> & VisibilityMap)
```

AST · строки 844–882

```
846 Если (!Actor)
848   Возвращает false
853 Объявляет — bool* bIsVisible = VisibilityMap.Find(Actor);
854 Если (bIsVisible)
856   Возвращает *bIsVisible
859 Объявляет — TArray<UActorComponent*> Components = Actor->GetComponents().Array();
860 Перебор — for (UActorComponent* Component : Components)
862   Если (UMeshComponent* MeshComponent = Cast<UMeshComponent>(Component))
864     Вызывает VisibilityMap.Add(Actor, true)
865     Возвращает true
869 Объявляет — TArray<AActor*> AttachedActors;
870 Вызывает Actor->GetAttachedActors(AttachedActors)
871 Перебор — for (AActor* AttachedActor : AttachedActors)
873   Если (IsActorVisible(AttachedActor, VisibilityMap))
875     Вызывает VisibilityMap.Add(Actor, true)
876     Возвращает true
880 Вызывает VisibilityMap.Add(Actor, false)
881 Возвращает false
```

<a id="sym-190431"></a>

## DatasmithEditingOperationsUtils::FindActorsToMerge

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 886 · function

```
void DatasmithEditingOperationsUtils::FindActorsToMerge(const TArray<AActor * > & ChildrenActors,TArray<AActor * > & ActorsToMerge)
```

AST · строки 886–922

```
888 Перебор — for(AActor* ChildActor : ChildrenActors)
890   Объявляет — TArray<AActor*> ActorsToVisit;
891   Вызывает ChildActor->GetAttachedActors(ActorsToVisit)
893   Объявляет — bool bCouldBeMerged = ActorsToVisit.Num() > 0;
894   Перебор — for(AActor* ActorToVisit : ActorsToVisit)
896     Объявляет — TArray<AActor*> Children;
897     Вызывает ActorToVisit->GetAttachedActors(Children)
899     Если (Children.Num() > 0)
901       Записывает в bCouldBeMerged значение false
902       Выходит из ближайшего цикла или switch — break;
906     Объявляет — UStaticMeshComponent* Component = ActorToVisit->FindComponentByClass<UStaticMeshComponent>();
907     Если (Component == nullptr)
909       Записывает в bCouldBeMerged значение false
910       Выходит из ближайшего цикла или switch — break;
914   Если (bCouldBeMerged)
916     Вызывает ActorsToMerge.Add(ChildActor)
917     Переходит к следующей итерации — continue;
920   Вызывает FindActorsToMerge(ActorsToVisit, ActorsToMerge)
```

<a id="sym-190432"></a>

## DatasmithEditingOperationsUtils::FindActorsToCollapseOrDelete

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 924 · function

```
void DatasmithEditingOperationsUtils::FindActorsToCollapseOrDelete(const TArray<AActor * > & ActorsToVisit,TArray<AActor * > & ActorsToCollapse,TArray<UObject * > & ActorsToDelete)
```

AST · строки 924–961

```
926 Перебор — for(AActor* Actor : ActorsToVisit)
928   Если (Actor->GetClass() == AActor::StaticClass())
930     Объявляет — TArray<AActor*> AttachedActors;
931     Вызывает Actor->GetAttachedActors(AttachedActors)
933     Если (AttachedActors.Num() == 0)
935       Вызывает ActorsToDelete.Add( Actor )
936       Переходит к следующей итерации — continue;
938     Иначе
938       Если (AttachedActors.Num() == 1)
940         Объявляет — AActor* ChildActor = AttachedActors[0];
942         Объявляет — TArray<AActor*> AttachedChildActors;
943         Вызывает ChildActor->GetAttachedActors(AttachedChildActors)
945         Если (AttachedChildActors.Num() == 0)
947           Вызывает ActorsToCollapse.Add(Actor)
948           Переходит к следующей итерации — continue;
952     Вызывает FindActorsToCollapseOrDelete(AttachedActors, ActorsToCollapse, ActorsToDelete)
954   Иначе
956     Объявляет — TArray<AActor*> AttachedActors;
957     Вызывает Actor->GetAttachedActors(AttachedActors)
958     Вызывает FindActorsToCollapseOrDelete(AttachedActors, ActorsToCollapse, ActorsToDelete)
```

<a id="sym-190433"></a>

## DatasmithEditingOperationsUtils::GetRootActors

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 963 · function

```
void DatasmithEditingOperationsUtils::GetRootActors(UWorld * World,TArray<AActor * > & OutRootActors)
```

AST · строки 963–984

```
965 Перебор — for(ULevel* Level : World->GetLevels())
967   Перебор — for(AActor* Actor : Level->Actors)
969     Объявляет — const bool bIsValidRootActor = IsValid(Actor) && Actor->IsEditable() && !Actor->IsTemplate() && !FActorEditorUtils::IsABuilderBrush(Actor) && !Actor->IsA(AWorldSettings::StaticClass()) && Actor->GetParentActor() == nullptr && Actor->GetRootComponent() != nullptr && Actor->GetRootComponent()->GetAttachParent() == nullptr;
978     Если (bIsValidRootActor )
980       Вызывает OutRootActors.Add( Actor )
```

<a id="sym-190434"></a>

## DatasmithEditingOperationsUtils::GetComponentsToMerge

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 986 · function

```
void DatasmithEditingOperationsUtils::GetComponentsToMerge(UWorld * & World,const TArray<UObject * > & InObjects,TArray<UStaticMeshComponent * > & ComponentsToMerge)
```

AST · строки 986–1050

```
988 Записывает в World значение nullptr
990 Перебор — for(UObject* Object : InObjects)
992   Если (AActor* Actor = Cast<AActor>(Object))
994     Если (IsValidChecked(Actor))
997       Если (World == nullptr)
999         Записывает в World значение Actor->GetWorld()
1002       Если (World != Actor->GetWorld())
1004         Вызывает UE_LOGF( LogDataprep, Log, "Actor %ls is not part of the Dataprep transient world ...", *Actor->GetActorLabel() )
1005         Переходит к следующей итерации — continue;
1008       Объявляет — TInlineComponentArray<UStaticMeshComponent*> ComponentArray;
1009       Вызывает Actor->GetComponents(ComponentArray)
1011       Перебор — for(UStaticMeshComponent* MeshComponent : ComponentArray)
1014         Если (!MeshComponent->IsEditorOnly() && !MeshComponent->IsVisualizationComponent())
1016           Если (MeshComponent->GetStaticMesh() && MeshComponent->GetStaticMesh()->GetNumSourceModels() > 0)
1018             Вызывает ComponentsToMerge.Add(MeshComponent)
1024   Иначе
1024     Если (UStaticMeshComponent* MeshComponent = Cast< UStaticMeshComponent >(Object))
1027       Если (!MeshComponent->IsEditorOnly() && !MeshComponent->IsVisualizationComponent())
1029         Если (MeshComponent->GetStaticMesh() && MeshComponent->GetStaticMesh()->GetSourceModels().Num() > 0)
1031           Если (AActor* Owner = MeshComponent->GetAttachmentRootActor())
1033             Если (World == nullptr)
1035               Записывает в World значение Owner->GetWorld()
1038             Если (World != Owner->GetWorld())
1040               Вызывает UE_LOGF( LogDataprep, Log, "Actor %ls is not part of the Dataprep transient world ...", *Owner->GetActorLabel() )
1041               Переходит к следующей итерации — continue;
1044             Вызывает ComponentsToMerge.Add(MeshComponent)
```

<a id="sym-190435"></a>

## DatasmithEditingOperationsUtils::CollectObjectsToDeleteAfterMeshMerging

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 1052 · function

```
TArray<UObject * > DatasmithEditingOperationsUtils::CollectObjectsToDeleteAfterMeshMerging(TArray<UStaticMeshComponent * > & InMergedComponents)
```

AST · строки 1052–1146

```
1055 Вызывает InMergedComponents.Sort([](const USceneComponent &A, const USceneComponent &B) -> bool { return A.IsAttachedTo(&B); })
1057 Объявляет — TArray<UObject*> ObjectsToDelete;
1058 Вызывает ObjectsToDelete.Reserve(InMergedComponents.Num())
1059 Объявляет — TSet<UStaticMesh*> StaticMeshes;
1060 Вызывает StaticMeshes.Reserve(InMergedComponents.Num())
1062 Перебор — for( UStaticMeshComponent* Component : InMergedComponents )
1064   Если (UStaticMesh* StaticMesh = Component->GetStaticMesh())
1066     Вызывает Component->SetStaticMesh(nullptr)
1067     Вызывает StaticMeshes.Add(StaticMesh)
1070   Если ( Component->GetNumChildrenComponents() > 0 )
1073     Объявляет — USceneComponent* NewParentForChildren = nullptr;
1075     Если ( Component->GetOwner()->GetRootComponent() == Component )
1078       Объявляет — USceneComponent* FirstChild = Component->GetChildComponent( 0 );
1079       Вызывает Component->GetOwner()->SetRootComponent( FirstChild )
1080       Записывает в NewParentForChildren значение FirstChild
1083     Если ( USceneComponent* Parent = Component->GetAttachParent() )
1085       Вызывает Component->GetChildComponent( 0 )->AttachToComponent( Parent, FAttachmentTransformRules::KeepWorldTransform )
1087       Если ( !NewParentForChildren )
1089         Записывает в NewParentForChildren значение Parent
1093     Цикл — for( int32 ChildIndex = 1; ChildIndex < Component->GetNumChildrenComponents(); ++ChildIndex )
1095       Вызывает Component->GetChildComponent( ChildIndex )->AttachToComponent( NewParentForChildren, FAttachmentTransformRules::KeepWorldTransform )
1099   Вызывает Component->DetachFromComponent(FDetachmentTransformRules::KeepRelativeTransform)
1102   Объявляет — USceneComponent* RootComponent = Cast<USceneComponent>(Component->GetOwner()->GetRootComponent());
1103   Вызывает check( RootComponent )
1105   Объявляет — const bool bCanRemoveActor = ( RootComponent == Component ) || ( RootComponent->GetNumChildrenComponents() == 0 && RootComponent->GetClass() == USceneComponent::StaticClass() );
1107   Если ( bCanRemoveActor )
1109     Вызывает ObjectsToDelete.Add( Component->GetOwner() )
1111   Иначе
1113     Вызывает ObjectsToDelete.Add( Component )
1118 Цикл — for (TObjectIterator<UStaticMeshComponent> It; It; ++It)
1120   Если (UStaticMesh* StaticMesh = It->GetStaticMesh())
1122     Если (StaticMeshes.Contains(StaticMesh))
1124       Вызывает StaticMeshes.Remove(StaticMesh)
1129 Если (StaticMeshes.Num() > 0)
1131   Объявляет — FDerivedDataCacheInterface& DDC = GetDerivedDataCacheRef();
1133   Перебор — for (UStaticMesh* StaticMesh : StaticMeshes)
1135     Если (FStaticMeshRenderData* RenderData = StaticMesh->GetRenderData())
1138       Вызывает DDC.MarkTransient(*RenderData->DerivedDataKey)
1142   Вызывает ObjectsToDelete.Append(StaticMeshes.Array())
1145 Возвращает MoveTemp( ObjectsToDelete )
```

<a id="sym-190436"></a>

## DatasmithEditingOperationsUtils::CollectObjectsToDeleteAfterMeshMerging::__anon3a3fbede0902

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 1055 · function

```
bool DatasmithEditingOperationsUtils::CollectObjectsToDeleteAfterMeshMerging::__anon3a3fbede0902(const USceneComponent &A, const USceneComponent &B)
```

Лямбда AST · строки 1055–1055

```
1055 Захват лямбды — []
1055 Возвращает A.IsAttachedTo(&B)
```

<a id="sym-190437"></a>

## DatasmithEditingOperationsUtils::FMergingData::FMergingData

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 1148 · function

```
DatasmithEditingOperationsUtils::FMergingData::FMergingData(const TArray<UPrimitiveComponent * > & PrimitiveComponents)
```

AST · строки 1148–1162

```
1150 Вызывает Data.Reserve(PrimitiveComponents.Num())
1152 Перебор — for(UPrimitiveComponent* PrimitveComponent : PrimitiveComponents)
1154   Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(PrimitveComponent))
1156     Объявляет — FSoftObjectPath SoftObjectPath(StaticMeshComponent->GetStaticMesh());
1158     Объявляет — TArray< FTransform >& Transforms = Data.FindOrAdd(SoftObjectPath.ToString());
1159     Вызывает Transforms.Add(PrimitveComponent->GetRelativeTransform())
```

<a id="sym-190438"></a>

## DatasmithEditingOperationsUtils::FMergingData::Equals

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.cpp, строка 1164 · function

```
bool DatasmithEditingOperationsUtils::FMergingData::Equals(const FMergingData & Other)
```

AST · строки 1164–1197

```
1166 Перебор — for(auto& OtherEntry : Other.Data)
1168   Объявляет — TArray< FTransform >* Transforms = Data.Find(OtherEntry.Key);
1169   Если (Transforms == nullptr)
1171     Возвращает false
1174   Объявляет — TArray<bool> TransformMatched;
1175   Вызывает TransformMatched.AddZeroed(Transforms->Num())
1176   Перебор — for(const FTransform& OtherTransform : OtherEntry.Value)
1178     Объявляет — int32 FoundTransformIndex = -1;
1179     Цикл — for(int32 Index = 0; Index < Transforms->Num(); ++Index)
1181       Если (TransformMatched[Index] == false && (*Transforms)[Index].Equals(OtherTransform))
1183         Записывает в TransformMatched[Index] значение true
1184         Записывает в FoundTransformIndex значение Index
1185         Выходит из ближайшего цикла или switch — break;
1189     Если (FoundTransformIndex == -1)
1191       Возвращает false
1196 Возвращает true
```

<a id="sym-190439"></a>

## UDataprepDeleteObjectsOperation::GetCategory_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.h, строка 26 · function

```
FText UDataprepDeleteObjectsOperation::GetCategory_Implementation() const
```

AST · строки 26–29

```
28 Возвращает FDataprepOperationCategories::ObjectOperation
```

<a id="sym-190440"></a>

## UDataprepDeleteObjectsOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.h, строка 32 · prototype

```
void UDataprepDeleteObjectsOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

[Разбор связанной реализации](symbols-0191.md#sym-190406)

<a id="sym-190441"></a>

## UDataprepMergeActorsOperation::UDataprepMergeActorsOperation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.h, строка 42 · function

```
UDataprepMergeActorsOperation::UDataprepMergeActorsOperation()
```

AST · строки 42–49

```
43 Инициализирует — : bDeleteMergedActors_DEPRECATED(true) , bDeleteMergedMeshes_DEPRECATED(true) , bPivotPointAtZero(false) , MergedMesh(nullptr) , MergedActor(nullptr)
48 Пустое тело функции.
```

<a id="sym-190442"></a>

## UDataprepMergeActorsOperation::GetCategory_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.h, строка 53 · function

```
FText UDataprepMergeActorsOperation::GetCategory_Implementation() const
```

AST · строки 53–56

```
55 Возвращает FDataprepOperationCategories::ActorOperation
```

<a id="sym-190443"></a>

## UDataprepMergeActorsOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.h, строка 78 · prototype

```
void UDataprepMergeActorsOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

[Разбор связанной реализации](symbols-0191.md#sym-190409)

<a id="sym-190444"></a>

## UDataprepMergeActorsOperation::MergeStaticMeshActors

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.h, строка 81 · prototype

```
bool UDataprepMergeActorsOperation::MergeStaticMeshActors(UWorld * World,const TArray<UStaticMeshComponent * > & ComponentsToMerge,const FString & RootName,bool bCreateActor=true)
```

[Разбор связанной реализации](symbols-0191.md#sym-190411)

<a id="sym-190445"></a>

## UDataprepCreateProxyMeshOperation::UDataprepCreateProxyMeshOperation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.h, строка 95 · function

```
UDataprepCreateProxyMeshOperation::UDataprepCreateProxyMeshOperation()
```

AST · строки 95–100

```
96 Инициализирует — : Quality(50.f) , MergedMesh(nullptr) , MergedActor(nullptr)
99 Пустое тело функции.
```

<a id="sym-190446"></a>

## UDataprepCreateProxyMeshOperation::GetCategory_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.h, строка 104 · function

```
FText UDataprepCreateProxyMeshOperation::GetCategory_Implementation() const
```

AST · строки 104–107

```
106 Возвращает FDataprepOperationCategories::ActorOperation
```

<a id="sym-190447"></a>

## UDataprepCreateProxyMeshOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.h, строка 117 · prototype

```
void UDataprepCreateProxyMeshOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

[Разбор связанной реализации](symbols-0191.md#sym-190412)

<a id="sym-190448"></a>

## UDataprepDeleteUnusedAssetsOperation::GetCategory_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.h, строка 131 · function

```
FText UDataprepDeleteUnusedAssetsOperation::GetCategory_Implementation() const
```

AST · строки 131–134

```
133 Возвращает FDataprepOperationCategories::ObjectOperation
```

<a id="sym-190449"></a>

## UDataprepDeleteUnusedAssetsOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.h, строка 137 · prototype

```
void UDataprepDeleteUnusedAssetsOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

[Разбор связанной реализации](symbols-0191.md#sym-190414)

<a id="sym-190450"></a>

## UDataprepCompactSceneGraphOperation::GetCategory_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.h, строка 148 · function

```
FText UDataprepCompactSceneGraphOperation::GetCategory_Implementation() const
```

AST · строки 148–151

```
150 Возвращает FDataprepOperationCategories::ActorOperation
```

<a id="sym-190451"></a>

## UDataprepCompactSceneGraphOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.h, строка 154 · prototype

```
void UDataprepCompactSceneGraphOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

[Разбор связанной реализации](symbols-0191.md#sym-190417)

<a id="sym-190452"></a>

## UDataprepCompactSceneGraphOperation::IsActorVisible

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.h, строка 157 · prototype

```
bool UDataprepCompactSceneGraphOperation::IsActorVisible(AActor *,TMap<AActor *,bool> & VisibilityMap)
```

[Разбор связанной реализации](symbols-0191.md#sym-190430)

<a id="sym-190453"></a>

## UDataprepSpawnActorsAtLocation::GetCategory_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.h, строка 167 · function

```
FText UDataprepSpawnActorsAtLocation::GetCategory_Implementation() const
```

AST · строки 167–170

```
169 Возвращает FDataprepOperationCategories::ActorOperation
```

<a id="sym-190454"></a>

## UDataprepSpawnActorsAtLocation::SetAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.h, строка 172 · prototype

```
void UDataprepSpawnActorsAtLocation::SetAsset(UObject * Asset)
```

[Разбор связанной реализации](symbols-0191.md#sym-190421)

<a id="sym-190455"></a>

## UDataprepSpawnActorsAtLocation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.h, строка 178 · prototype

```
void UDataprepSpawnActorsAtLocation::OnExecution_Implementation(const FDataprepContext & InContext)
```

[Разбор связанной реализации](symbols-0191.md#sym-190419)

<a id="sym-190456"></a>

## FDataprepSpawnActorsAtLocationDetails::MakeDetails

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.h, строка 185 · function

```
TSharedRef<IDetailCustomization> FDataprepSpawnActorsAtLocationDetails::MakeDetails()
```

AST · строки 185–188

```
187 Возвращает MakeShared<FDataprepSpawnActorsAtLocationDetails>()
```

<a id="sym-190457"></a>

## FDataprepSpawnActorsAtLocationDetails::FDataprepSpawnActorsAtLocationDetails

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.h, строка 190 · function

```
FDataprepSpawnActorsAtLocationDetails::FDataprepSpawnActorsAtLocationDetails()
```

AST · строки 190–190

```
190 Инициализирует — : DataprepOperation(nullptr)
190 Пустое тело функции.
```

<a id="sym-190458"></a>

## FDataprepSpawnActorsAtLocationDetails::CustomizeDetails

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.h, строка 193 · prototype

```
void FDataprepSpawnActorsAtLocationDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0191.md#sym-190429)

Комментарий исходника

```
Called when details should be customized
```

<a id="sym-190459"></a>

## FDataprepSpawnActorsAtLocationDetails::GetAssetData

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.h, строка 196 · prototype

```
const FAssetData & FDataprepSpawnActorsAtLocationDetails::GetAssetData() const
```

[Разбор связанной реализации](symbols-0191.md#sym-190423)

<a id="sym-190460"></a>

## FDataprepSpawnActorsAtLocationDetails::CreateWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.h, строка 197 · prototype

```
TSharedRef<SWidget> FDataprepSpawnActorsAtLocationDetails::CreateWidget()
```

[Разбор связанной реализации](symbols-0191.md#sym-190422)

<a id="sym-190461"></a>

## FDataprepSpawnActorsAtLocationDetails::GenerateAssetPicker

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.h, строка 198 · prototype

```
TSharedRef<SWidget> FDataprepSpawnActorsAtLocationDetails::GenerateAssetPicker()
```

[Разбор связанной реализации](symbols-0191.md#sym-190426)

<a id="sym-190462"></a>

## FDataprepSpawnActorsAtLocationDetails::OnGetComboTextValue

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.h, строка 199 · prototype

```
FText FDataprepSpawnActorsAtLocationDetails::OnGetComboTextValue() const
```

[Разбор связанной реализации](symbols-0191.md#sym-190425)

<a id="sym-190463"></a>

## FDataprepSpawnActorsAtLocationDetails::GetObjectToolTip

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.h, строка 200 · prototype

```
FText FDataprepSpawnActorsAtLocationDetails::GetObjectToolTip() const
```

[Разбор связанной реализации](symbols-0191.md#sym-190424)

<a id="sym-190464"></a>

## FDataprepSpawnActorsAtLocationDetails::OnAssetSelectedFromPicker

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.h, строка 201 · prototype

```
void FDataprepSpawnActorsAtLocationDetails::OnAssetSelectedFromPicker(const struct FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0191.md#sym-190427)

<a id="sym-190465"></a>

## FDataprepSpawnActorsAtLocationDetails::OnAssetEnterPressedInPicker

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepEditingOperations.h, строка 202 · prototype

```
void FDataprepSpawnActorsAtLocationDetails::OnAssetEnterPressedInPicker(const TArray<FAssetData> & InSelectedAssets)
```

[Разбор связанной реализации](symbols-0191.md#sym-190428)

<a id="sym-190466"></a>

## DataprepFilterLibraryImpl::CastIfValid

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepFilterLibrary.cpp, строка 11 · function

```
T * DataprepFilterLibraryImpl::CastIfValid(UObject * Target)
```

AST · строки 11–14

```
13 Возвращает !IsValid(Target) ? nullptr : Cast<T>(Target)
```

<a id="sym-190467"></a>

## UDataprepFilterLibrary::FilterByClass

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepFilterLibrary.cpp, строка 18 · function

```
TArray<UObject * > UDataprepFilterLibrary::FilterByClass(const TArray<UObject * > & TargetArray,TSubclassOf<UObject> ObjectClass)
```

Возвращает результат UEditorFilterLibrary::ByClass с аргументами  TargetArray, ObjectClass, EEditorScriptingFilterType::Include . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает UEditorFilterLibrary::ByClass( TargetArray, ObjectClass, EEditorScriptingFilterType::Include )
```

<a id="sym-190468"></a>

## UDataprepFilterLibrary::FilterByName

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepFilterLibrary.cpp, строка 23 · function

```
TArray<UObject * > UDataprepFilterLibrary::FilterByName(const TArray<UObject * > & TargetArray,const FString & NameSubString,EEditorScriptingStringMatchType StringMatch)
```

Возвращает результат UEditorFilterLibrary::ByIDName с аргументами  TargetArray, NameSubString, StringMatch, EEditorScriptingFilterType::Include . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает UEditorFilterLibrary::ByIDName( TargetArray, NameSubString, StringMatch, EEditorScriptingFilterType::Include )
```

<a id="sym-190469"></a>

## UDataprepFilterLibrary::FilterBySize

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepFilterLibrary.cpp, строка 28 · function

```
TArray<UObject * > UDataprepFilterLibrary::FilterBySize(const TArray<UObject * > & TargetArray,EDataprepSizeSource SizeSource,EDataprepSizeFilterMode FilterMode,float Threshold)
```

AST · строки 28–72

```
30 Объявляет — TArray< UObject* > Result;
32 Объявляет — auto ConditionnalAdd = [=, &Result](float RefValue, UObject* Object) -> void { if ( (RefValue <= Threshold && FilterMode == EDataprepSizeFilterMode::SmallerThan) || (RefValue >= Threshold && FilterMode == EDataprepSizeFilterMode::BiggerThan) ) { Result.Add(Object); } };
41 Выбор ветви — switch (SizeSource)
43   Ветка EDataprepSizeSource::BoundingBoxVolume
45     Объявляет — auto GetAnyVolume = [](UObject* Object) -> FBox { if ( AActor* Actor = DataprepFilterLibraryImpl::CastIfValid<AActor>(Object) ) { return Actor->GetComponentsBoundingBox(); } else if ( UStaticMesh* Mesh = DataprepFilterLibraryImpl::CastIfValid<UStaticMesh>(Object) ) { return Mesh->GetBoundingBox(); } return FBox{}; };
58     Перебор — for ( UObject* Object : TargetArray )
60       Объявляет — FBox BoundingVolume = GetAnyVolume(Object);
61       Если (BoundingVolume.IsValid)
63         Вызывает ConditionnalAdd(BoundingVolume.GetVolume(), Object)
67     Выходит из ближайшего цикла или switch — break;
71 Возвращает Result
```

<a id="sym-190470"></a>

## UDataprepFilterLibrary::FilterBySize::__anon6cc733310102

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepFilterLibrary.cpp, строка 33 · function

```
void UDataprepFilterLibrary::FilterBySize::__anon6cc733310102(float RefValue, UObject* Object)
```

Лямбда AST · строки 33–39

```
32 Захват лямбды — [=, &Result]
34 Если ( (RefValue <= Threshold && FilterMode == EDataprepSizeFilterMode::SmallerThan) || (RefValue >= Threshold && FilterMode == EDataprepSizeFilterMode::BiggerThan) )
37   Вызывает Result.Add(Object)
```

<a id="sym-190471"></a>

## UDataprepFilterLibrary::FilterBySize::__anon6cc733310202

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepFilterLibrary.cpp, строка 46 · function

```
FBox UDataprepFilterLibrary::FilterBySize::__anon6cc733310202(UObject* Object)
```

Лямбда AST · строки 46–56

```
45 Захват лямбды — []
47 Если ( AActor* Actor = DataprepFilterLibraryImpl::CastIfValid<AActor>(Object) )
49   Возвращает Actor->GetComponentsBoundingBox()
51 Иначе
51   Если ( UStaticMesh* Mesh = DataprepFilterLibraryImpl::CastIfValid<UStaticMesh>(Object) )
53     Возвращает Mesh->GetBoundingBox()
55 Возвращает FBox{}
```

<a id="sym-190472"></a>

## UDataprepFilterLibrary::FilterByTag

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepFilterLibrary.cpp, строка 74 · function

```
TArray<AActor * > UDataprepFilterLibrary::FilterByTag(const TArray<AActor * > & TargetArray,FName Tag)
```

Возвращает результат UEditorFilterLibrary::ByActorTag с аргументами  TargetArray, Tag, EEditorScriptingFilterType::Include . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает UEditorFilterLibrary::ByActorTag( TargetArray, Tag, EEditorScriptingFilterType::Include )
```

<a id="sym-190473"></a>

## UDataprepFilterLibrary::FilterByClass

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepFilterLibrary.h, строка 37 · prototype

```
TArray<UObject * > UDataprepFilterLibrary::FilterByClass(const TArray<UObject * > & TargetArray,TSubclassOf<UObject> ObjectClass)
```

[Разбор связанной реализации](symbols-0191.md#sym-190467)

Комментарий исходника

```
Filter the array based on the Object's class.
@param	TargetArray		Array of Object to filter. The array will not change.
@param	ObjectClass		The Class of the object.
@return	The filtered list.
```

<a id="sym-190474"></a>

## UDataprepFilterLibrary::FilterByName

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepFilterLibrary.h, строка 47 · prototype

```
TArray<UObject * > UDataprepFilterLibrary::FilterByName(const TArray<UObject * > & TargetArray,const FString & NameSubString,EEditorScriptingStringMatchType StringMatch=EEditorScriptingStringMatchType::Contains)
```

[Разбор связанной реализации](symbols-0191.md#sym-190468)

Комментарий исходника

```
Filter the array based on the Object name.
@param	TargetArray		Array of Object to filter. The array will not change.
@param	NameSubString	The name to filter with.
@param	StringMatch		Contains the NameSubString OR matches with the wildcard *? OR exactly the same value.
@return	The filtered list.
```

<a id="sym-190475"></a>

## UDataprepFilterLibrary::FilterBySize

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepFilterLibrary.h, строка 58 · prototype

```
TArray<UObject * > UDataprepFilterLibrary::FilterBySize(const TArray<UObject * > & TargetArray,EDataprepSizeSource SizeSource,EDataprepSizeFilterMode FilterMode,float Threshold)
```

[Разбор связанной реализации](symbols-0191.md#sym-190469)

Комментарий исходника

```
Filter the array based on the geometry size.
@param	TargetArray       Array of Actors or StaticMeshes to filter. The array will not change.
@param   SizeSource        The reference dimension
@param   FilterMode        How to compare the object size with the threshold
@param   Threshold         Limit value
@return	The filtered list.
```

<a id="sym-190476"></a>

## UDataprepFilterLibrary::FilterByTag

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepFilterLibrary.h, строка 67 · prototype

```
TArray<AActor * > UDataprepFilterLibrary::FilterByTag(const TArray<AActor * > & TargetArray,FName Tag)
```

[Разбор связанной реализации](symbols-0191.md#sym-190472)

Комментарий исходника

```
Filter the array based on a tag.
@param	TargetArray		Array of Actors to filter. The array will not change.
@param	Tag				The tag to filter with.
@return	The filtered list.
```

<a id="sym-190477"></a>

## FDataprepLibrariesModule::StartupModule

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepLibrariesModule.cpp, строка 26 · function

```
void FDataprepLibrariesModule::StartupModule()
```

AST · строки 26–34

```
28 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked< FPropertyEditorModule >( TEXT("PropertyEditor") );
29 Вызывает PropertyModule.RegisterCustomClassLayout( UDataprepSetLODGroupOperation::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic( &FDataprepSetLODGroupDetails::MakeDetails ) )
30 Вызывает PropertyModule.RegisterCustomClassLayout( UDataprepSpawnActorsAtLocation::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FDataprepSpawnActorsAtLocationDetails::MakeDetails ) )
31 Вызывает PropertyModule.RegisterCustomClassLayout(UDataprepSetOutputFolder::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FDataprepSetOutputFolderDetails::MakeDetails))
32 Вызывает PropertyModule.RegisterCustomClassLayout(UDataprepSetNaniteSettingsOperation::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FDataprepSetNaniteSettingsDetails::MakeDetails))
33 Вызывает RegisterMenus()
```

<a id="sym-190478"></a>

## FDataprepLibrariesModule::ShutdownModule

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepLibrariesModule.cpp, строка 36 · function

```
void FDataprepLibrariesModule::ShutdownModule()
```

AST · строки 36–40

```
38 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked< FPropertyEditorModule >( TEXT("PropertyEditor") );
39 Вызывает PropertyModule.UnregisterCustomClassLayout( TEXT("DataprepSetLODGroupOperation") )
```

<a id="sym-190479"></a>

## FDataprepLibrariesModule::RegisterMenus

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepLibrariesModule.cpp, строка 42 · function

```
void FDataprepLibrariesModule::RegisterMenus()
```

AST · строки 42–139

```
44 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
45 Объявляет — UToolMenu* Menu = ToolMenus->ExtendMenu("DataprepEditor.AssetContextMenu");
47 Если (!Menu)
49   Завершает вызов без значения
52 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("AssetActions");
54 Вызывает Section.AddDynamicEntry("GetMaterials", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { UDataprepEditorContextMenuContext* Context = InSection.FindContext<UDataprepEditorContextMenuContext>(); if (Context) { if (Context->SelectedObjects.Num() > 0) { TSet< UMaterialInterface* > Materials; // Only keep materials for (UObject* Asset : Context->SelectedObjects) { if (UMaterialInterface* Material = Cast<UMaterialInterface>(Asset)) { Materials.Add(Material); } } if (Materials.Num() == 0) { return; } InSection.AddMenuEntry( "CreateSubstitutionTable", LOCTEXT("CreateSubstitutionTableLabel", "Create Substitution Table"), LOCTEXT("CreateSubstitutionTableTooltip", "Create substitution table from selected materials"), FSlateIcon(), FExecuteAction::CreateLambda([Materials]() { FString NewNameSuggestion = FString(TEXT("MaterialSubstitutionDataTable")); FString PackageNameSuggestion = FString(TEXT("/Game/")) + NewNameSuggestion; FString Name; FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools"); AssetToolsModule.Get().CreateUniqueAssetName(PackageNameSuggestion, TEXT(""), PackageNameSuggestion, Name); TSharedPtr<SDlgPickAssetPath> PickAssetPathWidget = SNew(SDlgPickAssetPath) .Title(LOCTEXT("CreateSubstitutionTablePickName", "Choose New DataTable Location")) .DefaultAssetPath(FText::FromString(PackageNameSuggestion)); FString DataTableName; FString PackageName; if (PickAssetPathWidget->ShowModal() == EAppReturnType::Ok) { // Get the full name of where we want to create the asset. PackageName = PickAssetPathWidget->GetFullAssetPath().ToString(); DataTableName = FPackageName::GetLongPackageAssetName(PackageName); // Check if the user inputed a valid asset name, if they did not, give it the generated default name if (DataTableName.IsEmpty()) { // Use the defaults that were already generated. PackageName = PackageNameSuggestion; DataTableName = *Name; } } UPackage* Package = CreatePackage(*PackageName); check(Package); // Create DataTable object UDataTable* DataTable = NewObject<UDataTable>(Package, *DataTableName, RF_Public | RF_Standalone); DataTable->RowStruct = FMaterialSubstitutionDataTable::StaticStruct(); for (UMaterialInterface* Material : Materials) { FMaterialSubstitutionDataTable RowData; RowData.SearchString = Material->GetName(); RowData.StringMatch = EEditorScriptingStringMatchType::ExactMatch; RowData.MaterialReplacement = nullptr; DataTable->AddRow(Material->GetFName(), RowData); } FAssetRegistryModule::AssetCreated( DataTable ); FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser"); ContentBrowserModule.Get().SyncBrowserToAssets(TArray<UObject*>({ DataTable }), true); Package->MarkPackageDirty(); })); } } }))
```

<a id="sym-190480"></a>

## FDataprepLibrariesModule::RegisterMenus::__anoncdf745190102

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepLibrariesModule.cpp, строка 55 · function

```
FDataprepLibrariesModule::RegisterMenus::__anoncdf745190102(FToolMenuSection& InSection)
```

Лямбда AST · строки 55–138

```
54 Захват лямбды — []
56 Объявляет — UDataprepEditorContextMenuContext* Context = InSection.FindContext<UDataprepEditorContextMenuContext>();
57 Если (Context)
59   Если (Context->SelectedObjects.Num() > 0)
61     Объявляет — TSet< UMaterialInterface* > Materials;
64     Перебор — for (UObject* Asset : Context->SelectedObjects)
66       Если (UMaterialInterface* Material = Cast<UMaterialInterface>(Asset))
68         Вызывает Materials.Add(Material)
72     Если (Materials.Num() == 0)
74       Завершает вызов без значения
77     Вызывает InSection.AddMenuEntry( "CreateSubstitutionTable", LOCTEXT("CreateSubstitutionTableLabel", "Create Substitution Table"), LOCTEXT("CreateSubstitutionTableTooltip", "Create substitution table from selected materials"), FSlateIcon(), FExecuteAction::CreateLambda([Materials]() { FString NewNameSuggestion = FString(TEXT("MaterialSubstitutionDataTable")); FString PackageNameSuggestion = FString(TEXT("/Game/")) + NewNameSuggestion; FString Name; FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools"); AssetToolsModule.Get().CreateUniqueAssetName(PackageNameSuggestion, TEXT(""), PackageNameSuggestion, Name); TSharedPtr<SDlgPickAssetPath> PickAssetPathWidget = SNew(SDlgPickAssetPath) .Title(LOCTEXT("CreateSubstitutionTablePickName", "Choose New DataTable Location")) .DefaultAssetPath(FText::FromString(PackageNameSuggestion)); FString DataTableName; FString PackageName; if (PickAssetPathWidget->ShowModal() == EAppReturnType::Ok) { // Get the full name of where we want to create the asset. PackageName = PickAssetPathWidget->GetFullAssetPath().ToString(); DataTableName = FPackageName::GetLongPackageAssetName(PackageName); // Check if the user inputed a valid asset name, if they did not, give it the generated default name if (DataTableName.IsEmpty()) { // Use the defaults that were already generated. PackageName = PackageNameSuggestion; DataTableName = *Name; } } UPackage* Package = CreatePackage(*PackageName); check(Package); // Create DataTable object UDataTable* DataTable = NewObject<UDataTable>(Package, *DataTableName, RF_Public | RF_Standalone); DataTable->RowStruct = FMaterialSubstitutionDataTable::StaticStruct(); for (UMaterialInterface* Material : Materials) { FMaterialSubstitutionDataTable RowData; RowData.SearchString = Material->GetName(); RowData.StringMatch = EEditorScriptingStringMatchType::ExactMatch; RowData.MaterialReplacement = nullptr; DataTable->AddRow(Material->GetFName(), RowData); } FAssetRegistryModule::AssetCreated( DataTable ); FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser"); ContentBrowserModule.Get().SyncBrowserToAssets(TArray<UObject*>({ DataTable }), true); Package->MarkPackageDirty(); }))
```

<a id="sym-190481"></a>

## FDataprepLibrariesModule::RegisterMenus::__anoncdf745190102::__anoncdf745190202

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepLibrariesModule.cpp, строка 83 · function

```
FDataprepLibrariesModule::RegisterMenus::__anoncdf745190102::__anoncdf745190202()
```

Лямбда AST · строки 83–135

```
82 Захват лямбды — [Materials]
84 Объявляет — FString NewNameSuggestion = FString(TEXT("MaterialSubstitutionDataTable"));
85 Объявляет — FString PackageNameSuggestion = FString(TEXT("/Game/")) + NewNameSuggestion;
86 Объявляет — FString Name;
87 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
88 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(PackageNameSuggestion, TEXT(""), PackageNameSuggestion, Name)
90 Объявляет — TSharedPtr<SDlgPickAssetPath> PickAssetPathWidget = SNew(SDlgPickAssetPath) .Title(LOCTEXT("CreateSubstitutionTablePickName", "Choose New DataTable Location")) .DefaultAssetPath(FText::FromString(PackageNameSuggestion));
95 Объявляет — FString DataTableName;
96 Объявляет — FString PackageName;
98 Если (PickAssetPathWidget->ShowModal() == EAppReturnType::Ok)
101   Записывает в PackageName значение PickAssetPathWidget->GetFullAssetPath().ToString()
102   Записывает в DataTableName значение FPackageName::GetLongPackageAssetName(PackageName)
105   Если (DataTableName.IsEmpty())
108     Записывает в PackageName значение PackageNameSuggestion
109     Записывает в DataTableName значение *Name
113 Объявляет — UPackage* Package = CreatePackage(*PackageName);
114 Вызывает check(Package)
117 Объявляет — UDataTable* DataTable = NewObject<UDataTable>(Package, *DataTableName, RF_Public | RF_Standalone);
118 Записывает в DataTable->RowStruct значение FMaterialSubstitutionDataTable::StaticStruct()
120 Перебор — for (UMaterialInterface* Material : Materials)
122   Объявляет — FMaterialSubstitutionDataTable RowData;
123   Записывает в RowData.SearchString значение Material->GetName()
124   Записывает в RowData.StringMatch значение EEditorScriptingStringMatchType::ExactMatch
125   Записывает в RowData.MaterialReplacement значение nullptr
126   Вызывает DataTable->AddRow(Material->GetFName(), RowData)
129 Вызывает FAssetRegistryModule::AssetCreated( DataTable )
131 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
132 Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(TArray<UObject*>({ DataTable }), true)
134 Вызывает Package->MarkPackageDirty()
```

<a id="sym-190482"></a>

## DataprepOperationTime::FTimeLogger::FTimeLogger

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 30 · function

```
DataprepOperationTime::FTimeLogger::FTimeLogger(const FString & InText,FLogFunc && InLogFunc)
```

AST · строки 30–36

```
31 Инициализирует — : StartTime( FPlatformTime::Cycles64() ) , Text( InText ) , LogFunc(MoveTemp(InLogFunc))
35 Вызывает UE_LOGF( LogDataprep, Log, "%ls ...", *Text )
```

<a id="sym-190483"></a>

## DataprepOperationTime::FTimeLogger::~FTimeLogger

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 38 · function

```
DataprepOperationTime::FTimeLogger::~FTimeLogger()
```

AST · строки 38–47

```
41 Объявляет — double ElapsedSeconds = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartTime);
43 Объявляет — int ElapsedMin = int(ElapsedSeconds / 60.0);
44 Обновляет ElapsedSeconds операцией -= с 60.0 * (double)ElapsedMin
45 Объявляет — FText Msg = FText::Format( LOCTEXT("DataprepOperation_LogTime", "{0} took {1} min {2} s."), FText::FromString( Text ), ElapsedMin, FText::FromString( FString::Printf( TEXT("%.3f"), ElapsedSeconds ) ) );
46 Вызывает LogFunc( Msg )
```

<a id="sym-190484"></a>

## UDataprepSetLODsOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 58 · function

```
void UDataprepSetLODsOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

AST · строки 58–99

```
60 Если (ReductionSettings.Num() > MAX_STATIC_MESH_LODS)
62   Объявляет — FText Message = FText::Format( LOCTEXT( "DatasmithMeshOperations_SetLODs_Max", "Limiting number of reduction settings to max allowed, {0}" ), MAX_STATIC_MESH_LODS );
63   Вызывает LogWarning( Message )
67 Объявляет — const int32 LODCount = FMath::Min( ReductionSettings.Num(), MAX_STATIC_MESH_LODS );
68 Если ( LODCount == 0 )
70   Объявляет — FText OutReason = FText( LOCTEXT( "DatasmithMeshOperations_SetLODs", "No reduction settings. Aborting operation..." ) );
71   Вызывает LogInfo( OutReason )
72   Завершает вызов без значения
76 Объявляет — FStaticMeshReductionOptions ReductionOptions;
78 Записывает в ReductionOptions.bAutoComputeLODScreenSize значение bAutoComputeLODScreenSize
79 Вызывает ReductionOptions.ReductionSettings.SetNum( LODCount )
81 Цикл — for(int32 Index = 0; Index < LODCount; ++Index)
83   Записывает в ReductionOptions.ReductionSettings[Index].PercentTriangles значение FMath::Clamp( ReductionSettings[Index].PercentTriangles, 0.f, 1.f )
84   Записывает в ReductionOptions.ReductionSettings[Index].ScreenSize значение FMath::Clamp( ReductionSettings[Index].ScreenSize, 0.f, 1.f )
87 Ветка препроцессора — #ifdef LOG_TIME
88   Объявляет — DataprepOperationTime::FTimeLogger TimeLogger( TEXT("SetLods"), [&]( FText Text) { this->LogInfo( Text ); });
92 Объявляет — TArray<UObject*> ModifiedStaticMeshes;
93 Вызывает UDataprepOperationsLibrary::SetLods( InContext.Objects, ReductionOptions, ModifiedStaticMeshes )
95 Если (ModifiedStaticMeshes.Num() > 0)
97   Вызывает AssetsModified( MoveTemp( ModifiedStaticMeshes ) )
```

<a id="sym-190485"></a>

## UDataprepSetLODsOperation::OnExecution_Implementation::__anonbf6b5e7a0102

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 88 · function

```
UDataprepSetLODsOperation::OnExecution_Implementation::__anonbf6b5e7a0102( FText Text)
```

Лямбда AST · строки 88–88

```
88 Захват лямбды — [&]
88 Вызывает this->LogInfo( Text )
```

<a id="sym-190486"></a>

## UDataprepSetLODGroupOperation::UDataprepSetLODGroupOperation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 101 · function

```
UDataprepSetLODGroupOperation::UDataprepSetLODGroupOperation()
```

AST · строки 101–107

```
103 Объявляет — TArray<FName> LODGroupNames;
104 Вызывает UStaticMesh::GetLODGroups( LODGroupNames )
106 Записывает в GroupName значение LODGroupNames[0]
```

<a id="sym-190487"></a>

## UDataprepSetLODGroupOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 109 · function

```
void UDataprepSetLODGroupOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

AST · строки 109–123

```
111 Ветка препроцессора — #ifdef LOG_TIME
112   Объявляет — DataprepOperationTime::FTimeLogger TimeLogger( TEXT("SetLODGroup"), [&]( FText Text) { this->LogInfo( Text ); });
116 Объявляет — TArray<UObject*> ModifiedStaticMeshes;
117 Вызывает UDataprepOperationsLibrary::SetLODGroup( InContext.Objects, GroupName, ModifiedStaticMeshes )
119 Если (ModifiedStaticMeshes.Num() > 0)
121   Вызывает AssetsModified( MoveTemp( ModifiedStaticMeshes ) )
```

<a id="sym-190488"></a>

## UDataprepSetLODGroupOperation::OnExecution_Implementation::__anonbf6b5e7a0202

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 112 · function

```
UDataprepSetLODGroupOperation::OnExecution_Implementation::__anonbf6b5e7a0202( FText Text)
```

Лямбда AST · строки 112–112

```
112 Захват лямбды — [&]
112 Вызывает this->LogInfo( Text )
```

<a id="sym-190489"></a>

## UDataprepSetSimpleCollisionOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 125 · function

```
void UDataprepSetSimpleCollisionOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

AST · строки 125–139

```
127 Ветка препроцессора — #ifdef LOG_TIME
128   Объявляет — DataprepOperationTime::FTimeLogger TimeLogger( TEXT("SetSimpleCollision"), [&]( FText Text) { this->LogInfo( Text ); });
132 Объявляет — TArray<UObject*> ModifiedStaticMeshes;
133 Вызывает UDataprepOperationsLibrary::SetSimpleCollision( InContext.Objects, ShapeType, ModifiedStaticMeshes )
135 Если (ModifiedStaticMeshes.Num() > 0)
137   Вызывает AssetsModified( MoveTemp( ModifiedStaticMeshes ) )
```

<a id="sym-190490"></a>

## UDataprepSetSimpleCollisionOperation::OnExecution_Implementation::__anonbf6b5e7a0302

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 128 · function

```
UDataprepSetSimpleCollisionOperation::OnExecution_Implementation::__anonbf6b5e7a0302( FText Text)
```

Лямбда AST · строки 128–128

```
128 Захват лямбды — [&]
128 Вызывает this->LogInfo( Text )
```

<a id="sym-190491"></a>

## UDataprepSetConvexDecompositionCollisionOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 141 · function

```
void UDataprepSetConvexDecompositionCollisionOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

AST · строки 141–155

```
143 Ветка препроцессора — #ifdef LOG_TIME
144   Объявляет — DataprepOperationTime::FTimeLogger TimeLogger( TEXT("SetConvexDecompositionCollision"), [&]( FText Text) { this->LogInfo( Text ); });
148 Объявляет — TArray<UObject*> ModifiedStaticMeshes;
149 Вызывает UDataprepOperationsLibrary::SetConvexDecompositionCollision( InContext.Objects, HullCount, MaxHullVerts, HullPrecision, ModifiedStaticMeshes )
151 Если (ModifiedStaticMeshes.Num() > 0)
153   Вызывает AssetsModified( MoveTemp( ModifiedStaticMeshes ) )
```

<a id="sym-190492"></a>

## UDataprepSetConvexDecompositionCollisionOperation::OnExecution_Implementation::__anonbf6b5e7a0402

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 144 · function

```
UDataprepSetConvexDecompositionCollisionOperation::OnExecution_Implementation::__anonbf6b5e7a0402( FText Text)
```

Лямбда AST · строки 144–144

```
144 Захват лямбды — [&]
144 Вызывает this->LogInfo( Text )
```

<a id="sym-190493"></a>

## UDataprepSetMobilityOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 157 · function

```
void UDataprepSetMobilityOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

AST · строки 157–165

```
159 Ветка препроцессора — #ifdef LOG_TIME
160   Объявляет — DataprepOperationTime::FTimeLogger TimeLogger( TEXT("SetMobility"), [&]( FText Text) { this->LogInfo( Text ); });
164 Вызывает UDataprepOperationsLibrary::SetMobility( InContext.Objects, MobilityType )
```

<a id="sym-190494"></a>

## UDataprepSetMobilityOperation::OnExecution_Implementation::__anonbf6b5e7a0502

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 160 · function

```
UDataprepSetMobilityOperation::OnExecution_Implementation::__anonbf6b5e7a0502( FText Text)
```

Лямбда AST · строки 160–160

```
160 Захват лямбды — [&]
160 Вызывает this->LogInfo( Text )
```

<a id="sym-190495"></a>

## UDataprepSetMaterialOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 167 · function

```
void UDataprepSetMaterialOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

AST · строки 167–182

```
169 Если (Material == nullptr)
171   Объявляет — FText OutReason = FText( LOCTEXT( "DatasmithMeshOperations_SetMaterial", "No material specified. Aborting operation..." ) );
172   Вызывает LogInfo( OutReason )
173   Завершает вызов без значения
176 Ветка препроцессора — #ifdef LOG_TIME
177   Объявляет — DataprepOperationTime::FTimeLogger TimeLogger( TEXT("SetMaterial"), [&]( FText Text) { this->LogInfo( Text ); });
181 Вызывает UDataprepOperationsLibrary::SetMaterial( InContext.Objects, Material )
```

<a id="sym-190496"></a>

## UDataprepSetMaterialOperation::OnExecution_Implementation::__anonbf6b5e7a0602

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 177 · function

```
UDataprepSetMaterialOperation::OnExecution_Implementation::__anonbf6b5e7a0602( FText Text)
```

Лямбда AST · строки 177–177

```
177 Захват лямбды — [&]
177 Вызывает this->LogInfo( Text )
```

<a id="sym-190497"></a>

## UDataprepSubstituteMaterialOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 184 · function

```
void UDataprepSubstituteMaterialOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

AST · строки 184–199

```
186 Если (MaterialSubstitute == nullptr)
188   Объявляет — FText OutReason = FText( LOCTEXT( "DatasmithDirProducer_SubstituteMaterial", "No material specified. Aborting operation..." ) );
189   Вызывает LogInfo( OutReason )
190   Завершает вызов без значения
193 Ветка препроцессора — #ifdef LOG_TIME
194   Объявляет — DataprepOperationTime::FTimeLogger TimeLogger( TEXT("SubstituteMaterial"), [&]( FText Text) { this->LogInfo( Text ); });
198 Вызывает UDataprepOperationsLibrary::SubstituteMaterial( InContext.Objects, MaterialSearch, StringMatch, MaterialSubstitute )
```

<a id="sym-190498"></a>

## UDataprepSubstituteMaterialOperation::OnExecution_Implementation::__anonbf6b5e7a0702

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 194 · function

```
UDataprepSubstituteMaterialOperation::OnExecution_Implementation::__anonbf6b5e7a0702( FText Text)
```

Лямбда AST · строки 194–194

```
194 Захват лямбды — [&]
194 Вызывает this->LogInfo( Text )
```

<a id="sym-190499"></a>

## UDataprepSubstituteMaterialByTableOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 201 · function

```
void UDataprepSubstituteMaterialByTableOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

AST · строки 201–216

```
203 Если (MaterialDataTable == nullptr)
205   Объявляет — FText OutReason = FText( LOCTEXT( "DatasmithDirProducer_SubstituteMaterialByTable", "No data table specified. Aborting operation..." ) );
206   Вызывает LogInfo( OutReason )
207   Завершает вызов без значения
210 Ветка препроцессора — #ifdef LOG_TIME
211   Объявляет — DataprepOperationTime::FTimeLogger TimeLogger( TEXT("SubstituteMaterialsByTable"), [&]( FText Text) { this->LogInfo( Text ); });
215 Вызывает UDataprepOperationsLibrary::SubstituteMaterialsByTable( InContext.Objects, MaterialDataTable )
```

<a id="sym-190500"></a>

## UDataprepSubstituteMaterialByTableOperation::OnExecution_Implementation::__anonbf6b5e7a0802

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 211 · function

```
UDataprepSubstituteMaterialByTableOperation::OnExecution_Implementation::__anonbf6b5e7a0802( FText Text)
```

Лямбда AST · строки 211–211

```
211 Захват лямбды — [&]
211 Вызывает this->LogInfo( Text )
```

<a id="sym-190501"></a>

## FDataprepSetLODGroupDetails::OnLODGroupChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 218 · function

```
void FDataprepSetLODGroupDetails::OnLODGroupChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type)
```

AST · строки 218–225

```
220 Объявляет — int32 Index = LODGroupOptions.Find(NewValue);
221 Если (Index != INDEX_NONE && LodGroupPropertyHandle.IsValid() )
223   Вызывает LodGroupPropertyHandle->SetValue( LODGroupNames[Index] )
```

<a id="sym-190502"></a>

## FDataprepSetLODGroupDetails::CreateWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 227 · function

```
TSharedRef<SWidget> FDataprepSetLODGroupDetails::CreateWidget()
```

AST · строки 227–255

```
230 Вызывает LODGroupNames.Reset()
231 Вызывает UStaticMesh::GetLODGroups( LODGroupNames )
233 Вызывает LODGroupOptions.Reset()
234 Объявляет — TArray<FText> LODGroupDisplayNames;
235 Вызывает UStaticMesh::GetLODGroupsDisplayNames( LODGroupDisplayNames )
236 Цикл — for (int32 GroupIndex = 0; GroupIndex < LODGroupDisplayNames.Num(); ++GroupIndex)
238   Вызывает LODGroupOptions.Add( MakeShareable( new FString( LODGroupDisplayNames[GroupIndex].ToString() ) ) )
242 Объявляет — int32 SelectedIndex = LODGroupNames.Find( DataprepOperation->GroupName );
243 Если (SelectedIndex == INDEX_NONE)
245   Записывает в SelectedIndex значение 0
246   Записывает в DataprepOperation->GroupName значение LODGroupNames[SelectedIndex]
251 Возвращает SNew( STextComboBox ) .OptionsSource( &LODGroupOptions ) .InitiallySelectedItem(LODGroupOptions[SelectedIndex]) .OnSelectionChanged( this, &FDataprepSetLODGroupDetails::OnLODGroupChanged )
```

<a id="sym-190503"></a>

## FDataprepSetLODGroupDetails::CustomizeDetails

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 257 · function

```
void FDataprepSetLODGroupDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 257–291

```
259 Объявляет — TArray< TWeakObjectPtr< UObject > > Objects;
260 Вызывает DetailBuilder.GetObjectsBeingCustomized( Objects )
261 Вызывает check( Objects.Num() > 0 )
263 Записывает в DataprepOperation значение Cast< UDataprepSetLODGroupOperation >(Objects[0].Get())
264 Вызывает check( DataprepOperation )
266 Объявляет — TArray<FName> CategoryNames;
267 Вызывает DetailBuilder.GetCategoryNames( CategoryNames )
269 Объявляет — FName CategoryName = CategoryNames.Num() > 0 ? CategoryNames[0] : FName( TEXT("SetLOGGroup_Internal") );
270 Объявляет — IDetailCategoryBuilder& ImportSettingsCategoryBuilder = DetailBuilder.EditCategory( CategoryName, FText::GetEmpty(), ECategoryPriority::Important );
272 Записывает в LodGroupPropertyHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDataprepSetLODGroupOperation, GroupName))
275 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UDataprepSetLODGroupOperation, GroupName))
277 Объявляет — FDetailWidgetRow& CustomAssetImportRow = ImportSettingsCategoryBuilder.AddCustomRow( FText::FromString( TEXT( "LODGroup" ) ) );
279 Операция — CustomAssetImportRow.NameContent() [ SNew(STextBlock) .Text(LOCTEXT("DatasmithMeshOperationsLabel", "LODGroupName")) .ToolTipText(LOCTEXT("DatasmithMeshOperationsTooltip", "List of predefined LODGroup")) .Font( DetailBuilder.GetDetailFont() ) ]
287 Операция — CustomAssetImportRow.ValueContent() [ CreateWidget() ]
```

<a id="sym-190504"></a>

## UDataprepSetMeshOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 293 · function

```
void UDataprepSetMeshOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

AST · строки 293–308

```
295 Если (StaticMesh == nullptr)
297   Объявляет — FText OutReason = FText( LOCTEXT( "DatasmithMeshOperations_SetMesh", "No mesh specified. Aborting operation..." ) );
298   Вызывает LogInfo( OutReason )
299   Завершает вызов без значения
302 Ветка препроцессора — #ifdef LOG_TIME
303   Объявляет — DataprepOperationTime::FTimeLogger TimeLogger( TEXT("SetMesh"), [&]( FText Text) { this->LogInfo( Text ); });
307 Вызывает UDataprepOperationsLibrary::SetMesh( InContext.Objects, StaticMesh )
```

<a id="sym-190505"></a>

## UDataprepSetMeshOperation::OnExecution_Implementation::__anonbf6b5e7a0902

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 303 · function

```
UDataprepSetMeshOperation::OnExecution_Implementation::__anonbf6b5e7a0902( FText Text)
```

Лямбда AST · строки 303–303

```
303 Захват лямбды — [&]
303 Вызывает this->LogInfo( Text )
```

<a id="sym-190506"></a>

## UDataprepAddTagsOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 310 · function

```
void UDataprepAddTagsOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

AST · строки 310–318

```
312 Ветка препроцессора — #ifdef LOG_TIME
313   Объявляет — DataprepOperationTime::FTimeLogger TimeLogger(TEXT("AddTags"), [&](FText Text) { this->LogInfo(Text); });
317 Вызывает UDataprepOperationsLibrary::AddTags(InContext.Objects, Tags)
```

<a id="sym-190507"></a>

## UDataprepAddTagsOperation::OnExecution_Implementation::__anonbf6b5e7a0a02

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 313 · function

```
UDataprepAddTagsOperation::OnExecution_Implementation::__anonbf6b5e7a0a02(FText Text)
```

Лямбда AST · строки 313–313

```
313 Захват лямбды — [&]
313 Вызывает this->LogInfo(Text)
```

<a id="sym-190508"></a>

## UDataprepSetMetadataOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 320 · function

```
void UDataprepSetMetadataOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

AST · строки 320–328

```
322 Ветка препроцессора — #ifdef LOG_TIME
323   Объявляет — DataprepOperationTime::FTimeLogger TimeLogger(TEXT("AddMetadata"), [&](FText Text) { this->LogInfo(Text); });
327 Вызывает UDataprepOperationsLibrary::AddMetadata(InContext.Objects, Metadata)
```

<a id="sym-190509"></a>

## UDataprepSetMetadataOperation::OnExecution_Implementation::__anonbf6b5e7a0b02

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 323 · function

```
UDataprepSetMetadataOperation::OnExecution_Implementation::__anonbf6b5e7a0b02(FText Text)
```

Лямбда AST · строки 323–323

```
323 Захват лямбды — [&]
323 Вызывает this->LogInfo(Text)
```

<a id="sym-190510"></a>

## UDataprepConsolidateObjectsOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 330 · function

```
void UDataprepConsolidateObjectsOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

AST · строки 330–338

```
332 Ветка препроцессора — #ifdef LOG_TIME
333   Объявляет — DataprepOperationTime::FTimeLogger TimeLogger(TEXT("ConsolidateObjects"), [&](FText Text) { this->LogInfo(Text); });
337 Вызывает UDataprepOperationsLibrary::ConsolidateObjects(InContext.Objects)
```

<a id="sym-190511"></a>

## UDataprepConsolidateObjectsOperation::OnExecution_Implementation::__anonbf6b5e7a0c02

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 333 · function

```
UDataprepConsolidateObjectsOperation::OnExecution_Implementation::__anonbf6b5e7a0c02(FText Text)
```

Лямбда AST · строки 333–333

```
333 Захват лямбды — [&]
333 Вызывает this->LogInfo(Text)
```

<a id="sym-190512"></a>

## UDataprepRandomizeTransformOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 340 · function

```
void UDataprepRandomizeTransformOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

AST · строки 340–348

```
342 Ветка препроцессора — #ifdef LOG_TIME
343   Объявляет — DataprepOperationTime::FTimeLogger TimeLogger(TEXT("RandomizeTransform"), [&](FText Text) { this->LogInfo(Text); });
347 Вызывает UDataprepOperationsLibrary::RandomizeTransform(InContext.Objects, TransformType, ReferenceFrame, Min, Max)
```

<a id="sym-190513"></a>

## UDataprepRandomizeTransformOperation::OnExecution_Implementation::__anonbf6b5e7a0d02

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 343 · function

```
UDataprepRandomizeTransformOperation::OnExecution_Implementation::__anonbf6b5e7a0d02(FText Text)
```

Лямбда AST · строки 343–343

```
343 Захват лямбды — [&]
343 Вызывает this->LogInfo(Text)
```

<a id="sym-190514"></a>

## UDataprepRandomizeTransformOperation::PostEditChangeProperty

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 350 · function

```
void UDataprepRandomizeTransformOperation::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 350–369

```
352 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
354 Объявляет — const FName PropertyName = PropertyChangedEvent.MemberProperty->GetFName();
356 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDataprepRandomizeTransformOperation, Min))
358   Записывает в Max.X значение FMath::Max(Max.X, Min.X)
359   Записывает в Max.Y значение FMath::Max(Max.Y, Min.Y)
360   Записывает в Max.Z значение FMath::Max(Max.Z, Min.Z)
363 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDataprepRandomizeTransformOperation, Max))
365   Записывает в Min.X значение FMath::Min(Max.X, Min.X)
366   Записывает в Min.Y значение FMath::Min(Max.Y, Min.Y)
367   Записывает в Min.Z значение FMath::Min(Max.Z, Min.Z)
```

<a id="sym-190515"></a>

## UDataprepFlipFacesOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 371 · function

```
void UDataprepFlipFacesOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

AST · строки 371–403

```
373 Ветка препроцессора — #ifdef LOG_TIME
374   Объявляет — DataprepOperationTime::FTimeLogger TimeLogger(TEXT("FlipFaces"), [&](FText Text) { this->LogInfo(Text); });
377 Объявляет — TSet<UStaticMesh*> StaticMeshes;
380 Перебор — for (UObject* Object : InContext.Objects)
382   Если (AActor* Actor = Cast< AActor >(Object))
384     Объявляет — TInlineComponentArray<UStaticMeshComponent*> StaticMeshComponents(Actor);
385     Перебор — for (UStaticMeshComponent* StaticMeshComponent : StaticMeshComponents)
387       Объявляет — UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
389       Если (nullptr == StaticMesh)
391         Переходит к следующей итерации — continue;
393       Вызывает StaticMeshes.Add(StaticMesh)
399 Вызывает UDataprepOperationsLibrary::FlipFaces(StaticMeshes)
402 Вызывает UStaticMesh::BatchBuild(StaticMeshes.Array())
```

<a id="sym-190516"></a>

## UDataprepFlipFacesOperation::OnExecution_Implementation::__anonbf6b5e7a0e02

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 374 · function

```
UDataprepFlipFacesOperation::OnExecution_Implementation::__anonbf6b5e7a0e02(FText Text)
```

Лямбда AST · строки 374–374

```
374 Захват лямбды — [&]
374 Вызывает this->LogInfo(Text)
```

<a id="sym-190517"></a>

## UDataprepSetOutputFolder::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 405 · function

```
void UDataprepSetOutputFolder::OnExecution_Implementation(const FDataprepContext & InContext)
```

AST · строки 405–412

```
407 Ветка препроцессора — #ifdef LOG_TIME
408   Объявляет — DataprepOperationTime::FTimeLogger TimeLogger(TEXT("RandomizeTransform"), [&](FText Text) { this->LogInfo(Text); });
411 Вызывает UDataprepOperationsLibrary::SetSubOuputFolder(InContext.Objects, FolderName)
```

<a id="sym-190518"></a>

## UDataprepSetOutputFolder::OnExecution_Implementation::__anonbf6b5e7a0f02

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 408 · function

```
UDataprepSetOutputFolder::OnExecution_Implementation::__anonbf6b5e7a0f02(FText Text)
```

Лямбда AST · строки 408–408

```
408 Захват лямбды — [&]
408 Вызывает this->LogInfo(Text)
```

<a id="sym-190519"></a>

## FDataprepSetOutputFolderDetails::CustomizeDetails

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 414 · function

```
void FDataprepSetOutputFolderDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 414–445

```
416 Объявляет — TArray< TWeakObjectPtr< UObject > > Objects;
417 Вызывает DetailBuilder.GetObjectsBeingCustomized( Objects )
418 Вызывает check( Objects.Num() > 0 )
420 Записывает в Operation значение Cast< UDataprepSetOutputFolder >(Objects[0].Get())
421 Вызывает check( Operation )
423 Объявляет — TArray<FName> CategoryNames;
424 Вызывает DetailBuilder.GetCategoryNames( CategoryNames )
426 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory( NAME_None, FText::GetEmpty(), ECategoryPriority::Important );
428 Записывает в FolderNamePropertyHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDataprepSetOutputFolder, FolderName))
429 Вызывает FolderNamePropertyHandle->MarkHiddenByCustomization()
431 Объявляет — FDetailWidgetRow& CustomAssetImportRow = CategoryBuilder.AddCustomRow( FText::FromString( TEXT( "Folder Name" ) ) );
433 Операция — CustomAssetImportRow.NameContent() [ FolderNamePropertyHandle->CreatePropertyNameWidget() ]
438 Операция — CustomAssetImportRow.ValueContent() [ SAssignNew(TextBox, SEditableTextBox) .OnTextChanged(this, &FDataprepSetOutputFolderDetails::FolderName_TextChanged) .OnTextCommitted(this, &FDataprepSetOutputFolderDetails::FolderName_TextCommited) .Text(FText::FromString(Operation->FolderName)) ]
```

<a id="sym-190520"></a>

## FDataprepSetOutputFolderDetails::FolderName_TextCommited

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 447 · function

```
void FDataprepSetOutputFolderDetails::FolderName_TextCommited(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 447–460

```
449 Если (bValidFolderName)
451   Вызывает FolderNamePropertyHandle->SetValue(InText.ToString())
453 Иначе
456   Вызывает TextBox->SetText(FText::FromString(Operation->FolderName))
459 Записывает в bValidFolderName значение true
```

<a id="sym-190521"></a>

## FDataprepSetOutputFolderDetails::FolderName_TextChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 462 · function

```
void FDataprepSetOutputFolderDetails::FolderName_TextChanged(const FText & Text)
```

AST с фрагментами · строки 462–510

```
465 Объявляет — const FString InvalidChars = INVALID_OBJECTPATH_CHARACTERS TEXT(".");
467 Объявляет — FText ErrorMessage;
468 Объявляет — FString FolderPath = Text.ToString();
470 Если (FolderPath.Len() == 0)
472   Записывает в ErrorMessage значение LOCTEXT("InvalidFolderName_PathEmpty", "A folder path must be at least one character long")
474 Иначе
474   Если (FolderPath.StartsWith(TEXT("/")))
476     Записывает в ErrorMessage значение LOCTEXT("InvalidFolderName_MustBeRelative", "A folder path must be relative")
478   Иначе
481     Объявляет — FString Char;
482     Цикл — for (int32 CharIdx = 0; CharIdx < FolderPath.Len(); ++CharIdx)
484       Записывает в Char значение FolderPath.Mid(CharIdx, 1)
486       Если (InvalidChars.Contains(*Char))
488         Объявляет — FString ReadableInvalidChars = InvalidChars;
489         Вызывает ReadableInvalidChars.ReplaceInline(TEXT("\r"), TEXT(""))
490         Вызывает ReadableInvalidChars.ReplaceInline(TEXT("\n"), TEXT(""))
491         Вызывает ReadableInvalidChars.ReplaceInline(TEXT("\t"), TEXT(""))
493         Записывает в ErrorMessage значение FText::Format(LOCTEXT("InvalidFolderName_InvalidCharacters", "A folder path may not contain any of the following characters: {0}"), FText::FromString(ReadableInvalidChars))
494         Выходит из ближайшего цикла или switch — break;
499 Если (!ErrorMessage.IsEmpty() || !FFileHelper::IsFilenameValidForSaving(FolderPath, ErrorMessage))
501   Вызывает TextBox->SetError(ErrorMessage)
503 Иначе
506   Вызывает TextBox->SetError(FText::GetEmpty())
509 Записывает в bValidFolderName значение ErrorMessage.IsEmpty()
```

<a id="sym-190522"></a>

## UDataprepAddToLayerOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 512 · function

```
void UDataprepAddToLayerOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

AST · строки 512–520

```
514 Ветка препроцессора — #ifdef LOG_TIME
515   Объявляет — DataprepOperationTime::FTimeLogger TimeLogger(TEXT("AddToLayer"), [&](FText Text) { this->LogInfo(Text); });
519 Вызывает UDataprepOperationsLibrary::AddToLayer(InContext.Objects, LayerName)
```

<a id="sym-190523"></a>

## UDataprepAddToLayerOperation::OnExecution_Implementation::__anonbf6b5e7a1002

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 515 · function

```
UDataprepAddToLayerOperation::OnExecution_Implementation::__anonbf6b5e7a1002(FText Text)
```

Лямбда AST · строки 515–515

```
515 Захват лямбды — [&]
515 Вызывает this->LogInfo(Text)
```

<a id="sym-190524"></a>

## UDataprepSetCollisionComplexityOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 522 · function

```
void UDataprepSetCollisionComplexityOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

AST · строки 522–536

```
524 Ветка препроцессора — #ifdef LOG_TIME
525   Объявляет — DataprepOperationTime::FTimeLogger TimeLogger( TEXT("SetCollisionComplexity"), [&]( FText Text) { this->LogInfo( Text ); });
529 Объявляет — TArray<UObject*> ModifiedStaticMeshes;
530 Вызывает UDataprepOperationsLibrary::SetCollisionComplexity( InContext.Objects, CollisionTraceFlag, ModifiedStaticMeshes )
532 Если (ModifiedStaticMeshes.Num() > 0)
534   Вызывает AssetsModified( MoveTemp( ModifiedStaticMeshes ) )
```

<a id="sym-190525"></a>

## UDataprepSetCollisionComplexityOperation::OnExecution_Implementation::__anonbf6b5e7a1102

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 525 · function

```
UDataprepSetCollisionComplexityOperation::OnExecution_Implementation::__anonbf6b5e7a1102( FText Text)
```

Лямбда AST · строки 525–525

```
525 Захват лямбды — [&]
525 Вызывает this->LogInfo( Text )
```

<a id="sym-190526"></a>

## UDataprepSetMaxTextureSizeOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 538 · function

```
void UDataprepSetMaxTextureSizeOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

AST · строки 538–564

```
540 Ветка препроцессора — #ifdef LOG_TIME
541   Объявляет — DataprepOperationTime::FTimeLogger TimeLogger(TEXT("SetMaxTextureSize"), [&](FText Text) { this->LogInfo(Text); });
544 Объявляет — TSet<UTexture2D*> Textures;
547 Перебор — for (UObject* Object : InContext.Objects)
549   Если (UTexture2D* Texture = Cast< UTexture2D >(Object))
551     Объявляет — const int32 TextureWidth = Texture->GetSizeX();
552     Объявляет — const int32 TextureHeight = Texture->GetSizeY();
553     Объявляет — const bool bPowerOfTwo = FMath::IsPowerOfTwo(TextureWidth) && FMath::IsPowerOfTwo(TextureHeight);
555     Если (bPowerOfTwo || bAllowPadding)
557       Вызывает Textures.Add(Texture)
563 Вызывает UDataprepOperationsLibrary::ResizeTextures(Textures.Array(), MaxTextureSize)
```

<a id="sym-190527"></a>

## UDataprepSetMaxTextureSizeOperation::OnExecution_Implementation::__anonbf6b5e7a1202

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 541 · function

```
UDataprepSetMaxTextureSizeOperation::OnExecution_Implementation::__anonbf6b5e7a1202(FText Text)
```

Лямбда AST · строки 541–541

```
541 Захват лямбды — [&]
541 Вызывает this->LogInfo(Text)
```

<a id="sym-190528"></a>

## UDataprepSetMaxTextureSizeOperation::PostEditChangeProperty

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 566 · function

```
void UDataprepSetMaxTextureSizeOperation::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 566–579

```
568 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
570 Объявляет — const FName PropertyName = PropertyChangedEvent.MemberProperty->GetFName();
572 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UDataprepSetMaxTextureSizeOperation, MaxTextureSize))
574   Если (!FMath::IsPowerOfTwo(MaxTextureSize))
576     Записывает в MaxTextureSize значение FMath::RoundUpToPowerOfTwo(MaxTextureSize)
```

<a id="sym-190529"></a>

## UDataprepSetNaniteSettingsOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 581 · function

```
void UDataprepSetNaniteSettingsOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

AST · строки 581–595

```
583 Ветка препроцессора — #ifdef LOG_TIME
584   Объявляет — DataprepOperationTime::FTimeLogger TimeLogger(TEXT("SetNaniteSettings"), [&](FText Text) { this->LogInfo(Text); });
588 Объявляет — TArray<UObject*> ModifiedStaticMeshes;
589 Вызывает UDataprepOperationsLibrary::SetNaniteSettings(InContext.Objects, bNaniteEnabled, PositionPrecision, PercentTriangles * 0.01f, ModifiedStaticMeshes)
591 Если (ModifiedStaticMeshes.Num() > 0)
593   Вызывает AssetsModified(MoveTemp(ModifiedStaticMeshes))
```

<a id="sym-190530"></a>

## UDataprepSetNaniteSettingsOperation::OnExecution_Implementation::__anonbf6b5e7a1302

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 584 · function

```
UDataprepSetNaniteSettingsOperation::OnExecution_Implementation::__anonbf6b5e7a1302(FText Text)
```

Лямбда AST · строки 584–584

```
584 Захват лямбды — [&]
584 Вызывает this->LogInfo(Text)
```

<a id="sym-190531"></a>

## NaniteSettingsUtils::PositionPrecisionIndexToValue

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 607 · function

```
int32 NaniteSettingsUtils::PositionPrecisionIndexToValue(int32 Index)
```

AST · строки 607–621

```
609 Вызывает check(Index >= 0)
611 Если (Index == 0)
613   Возвращает MIN_int32
615 Иначе
617   Объявляет — int32 Value = DisplayPositionPrecisionMin + (Index - 1);
618   Записывает в Value значение FMath::Min(Value, DisplayPositionPrecisionMax)
619   Возвращает Value
```

<a id="sym-190532"></a>

## NaniteSettingsUtils::PositionPrecisionValueToIndex

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 623 · function

```
int32 NaniteSettingsUtils::PositionPrecisionValueToIndex(int32 Value)
```

AST · строки 623–634

```
625 Если (Value == MIN_int32)
627   Возвращает 0
629 Иначе
631   Записывает в Value значение FMath::Clamp(Value, DisplayPositionPrecisionMin, DisplayPositionPrecisionMax)
632   Возвращает Value - DisplayPositionPrecisionMin + 1
```

<a id="sym-190533"></a>

## NaniteSettingsUtils::PositionPrecisionValueToDisplayString

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 636 · function

```
FString NaniteSettingsUtils::PositionPrecisionValueToDisplayString(int32 Value)
```

AST · строки 636–649

```
638 Вызывает check(Value != MIN_int32)
640 Если (Value <= 0)
642   Возвращает FString::Printf(TEXT("%dcm"), 1 << (-Value))
644 Иначе
646   Объявляет — const float fValue = FMath::Exp2((double)-Value);
647   Возвращает FString::Printf(TEXT("1/%dcm (%.3gcm)"), 1 << Value, fValue)
```

<a id="sym-190534"></a>

## FDataprepSetNaniteSettingsDetails::OnPositionPrecisionChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 652 · function

```
void FDataprepSetNaniteSettingsDetails::OnPositionPrecisionChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type)
```

AST · строки 652–661

```
654 Объявляет — using namespace NaniteSettingsUtils;
656 Объявляет — int32 Index = PositionPrecisionNames.Find(NewValue);
657 Если (Index != INDEX_NONE && PositionPrecisionPropertyHandle.IsValid())
659   Вызывает PositionPrecisionPropertyHandle->SetValue(PositionPrecisionIndexToValue(Index))
```

<a id="sym-190535"></a>

## FDataprepSetNaniteSettingsDetails::CreateWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 663 · function

```
TSharedRef<SWidget> FDataprepSetNaniteSettingsDetails::CreateWidget()
```

AST · строки 663–689

```
665 Объявляет — using namespace NaniteSettingsUtils;
668 Если (PositionPrecisionNames.Num() == 0)
670   Вызывает PositionPrecisionNames.Reserve(20)
672   Вызывает PositionPrecisionNames.Add(MakeShareable(new FString(TEXT("Auto"))))
674   Цикл — for (int32 Value = DisplayPositionPrecisionMin; Value <= DisplayPositionPrecisionMax; ++Value)
676     Вызывает PositionPrecisionNames.Add(MakeShareable(new FString(PositionPrecisionValueToDisplayString(Value))))
681 Объявляет — int32 SelectedIndex = PositionPrecisionValueToIndex(DataprepOperation->PositionPrecision);
685 Возвращает SNew(STextComboBox) .OptionsSource(&PositionPrecisionNames) .InitiallySelectedItem(PositionPrecisionNames[SelectedIndex]) .OnSelectionChanged(this, &FDataprepSetNaniteSettingsDetails::OnPositionPrecisionChanged)
```

<a id="sym-190536"></a>

## FDataprepSetNaniteSettingsDetails::CustomizeDetails

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.cpp, строка 691 · function

```
void FDataprepSetNaniteSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 691–725

```
693 Объявляет — TArray< TWeakObjectPtr< UObject > > Objects;
694 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
695 Вызывает check(Objects.Num() > 0)
697 Записывает в DataprepOperation значение Cast< UDataprepSetNaniteSettingsOperation >(Objects[0].Get())
698 Вызывает check(DataprepOperation)
700 Объявляет — TArray<FName> CategoryNames;
701 Вызывает DetailBuilder.GetCategoryNames(CategoryNames)
703 Объявляет — FName CategoryName = CategoryNames.Num() > 0 ? CategoryNames[0] : FName(TEXT("MeshOperation_Internal"));
704 Объявляет — IDetailCategoryBuilder& ImportSettingsCategoryBuilder = DetailBuilder.EditCategory(CategoryName, FText::GetEmpty(), ECategoryPriority::Important);
706 Записывает в PositionPrecisionPropertyHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UDataprepSetNaniteSettingsOperation, PositionPrecision))
709 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UDataprepSetNaniteSettingsOperation, PositionPrecision))
711 Объявляет — FDetailWidgetRow& CustomAssetImportRow = ImportSettingsCategoryBuilder.AddCustomRow(FText::FromString(TEXT("Position Precision")));
713 Операция — CustomAssetImportRow.NameContent() [ SNew(STextBlock) .Text(LOCTEXT("DatasmithNaniteOperationsLabel", "PositionPrecision")) .ToolTipText(LOCTEXT("DatasmithNaniteOperationsTooltip", "List of predefined position precision")) .Font(DetailBuilder.GetDetailFont()) ]
721 Операция — CustomAssetImportRow.ValueContent() [ CreateWidget() ]
```

<a id="sym-190537"></a>

## UDataprepSetLODsOperation::UDataprepSetLODsOperation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 44 · function

```
UDataprepSetLODsOperation::UDataprepSetLODsOperation()
```

AST · строки 44–47

```
45 Инициализирует — : bAutoComputeLODScreenSize(true)
46 Пустое тело функции.
```

<a id="sym-190538"></a>

## UDataprepSetLODsOperation::GetCategory_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 60 · function

```
FText UDataprepSetLODsOperation::GetCategory_Implementation() const
```

AST · строки 60–63

```
62 Возвращает FDataprepOperationCategories::MeshOperation
```

<a id="sym-190539"></a>

## UDataprepSetLODsOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 66 · prototype

```
void UDataprepSetLODsOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

[Разбор связанной реализации](symbols-0191.md#sym-190484)

<a id="sym-190540"></a>

## UDataprepSetLODGroupOperation::UDataprepSetLODGroupOperation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 76 · prototype

```
UDataprepSetLODGroupOperation::UDataprepSetLODGroupOperation()
```

[Разбор связанной реализации](symbols-0191.md#sym-190486)

<a id="sym-190541"></a>

## UDataprepSetLODGroupOperation::GetCategory_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 80 · function

```
FText UDataprepSetLODGroupOperation::GetCategory_Implementation() const
```

AST · строки 80–83

```
82 Возвращает FDataprepOperationCategories::MeshOperation
```

<a id="sym-190542"></a>

## UDataprepSetLODGroupOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 86 · prototype

```
void UDataprepSetLODGroupOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

[Разбор связанной реализации](symbols-0191.md#sym-190487)

<a id="sym-190543"></a>

## UDataprepSetSimpleCollisionOperation::UDataprepSetSimpleCollisionOperation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 102 · function

```
UDataprepSetSimpleCollisionOperation::UDataprepSetSimpleCollisionOperation()
```

AST · строки 102–105

```
103 Инициализирует — : ShapeType(EScriptCollisionShapeType::Box)
104 Пустое тело функции.
```

<a id="sym-190544"></a>

## UDataprepSetSimpleCollisionOperation::GetCategory_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 114 · function

```
FText UDataprepSetSimpleCollisionOperation::GetCategory_Implementation() const
```

AST · строки 114–117

```
116 Возвращает FDataprepOperationCategories::MeshOperation
```

<a id="sym-190545"></a>

## UDataprepSetSimpleCollisionOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 120 · prototype

```
void UDataprepSetSimpleCollisionOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

[Разбор связанной реализации](symbols-0191.md#sym-190489)

<a id="sym-190546"></a>

## UDataprepSetConvexDecompositionCollisionOperation::UDataprepSetConvexDecompositionCollisionOperation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 129 · function

```
UDataprepSetConvexDecompositionCollisionOperation::UDataprepSetConvexDecompositionCollisionOperation()
```

AST · строки 129–134

```
130 Инициализирует — : HullCount(4) , MaxHullVerts(16) , HullPrecision(100000)
133 Пустое тело функции.
```

<a id="sym-190547"></a>

## UDataprepSetConvexDecompositionCollisionOperation::GetCategory_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 151 · function

```
FText UDataprepSetConvexDecompositionCollisionOperation::GetCategory_Implementation() const
```

AST · строки 151–154

```
153 Возвращает FDataprepOperationCategories::MeshOperation
```

<a id="sym-190548"></a>

## UDataprepSetConvexDecompositionCollisionOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 157 · prototype

```
void UDataprepSetConvexDecompositionCollisionOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

[Разбор связанной реализации](symbols-0191.md#sym-190491)

<a id="sym-190549"></a>

## UDataprepSetMobilityOperation::UDataprepSetMobilityOperation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 166 · function

```
UDataprepSetMobilityOperation::UDataprepSetMobilityOperation()
```

AST · строки 166–169

```
167 Инициализирует — : MobilityType(EComponentMobility::Static)
168 Пустое тело функции.
```

<a id="sym-190550"></a>

## UDataprepSetMobilityOperation::GetCategory_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 178 · function

```
FText UDataprepSetMobilityOperation::GetCategory_Implementation() const
```

AST · строки 178–181

```
180 Возвращает FDataprepOperationCategories::ActorOperation
```

<a id="sym-190551"></a>

## UDataprepSetMobilityOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 184 · prototype

```
void UDataprepSetMobilityOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

[Разбор связанной реализации](symbols-0191.md#sym-190493)

<a id="sym-190552"></a>

## UDataprepSetMaterialOperation::UDataprepSetMaterialOperation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 193 · function

```
UDataprepSetMaterialOperation::UDataprepSetMaterialOperation()
```

AST · строки 193–196

```
194 Инициализирует — : Material(nullptr)
195 Пустое тело функции.
```

<a id="sym-190553"></a>

## UDataprepSetMaterialOperation::GetCategory_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 205 · function

```
FText UDataprepSetMaterialOperation::GetCategory_Implementation() const
```

AST · строки 205–208

```
207 Возвращает FDataprepOperationCategories::ObjectOperation
```

<a id="sym-190554"></a>

## UDataprepSetMaterialOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 211 · prototype

```
void UDataprepSetMaterialOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

[Разбор связанной реализации](symbols-0191.md#sym-190495)

<a id="sym-190555"></a>

## UDataprepSubstituteMaterialOperation::UDataprepSubstituteMaterialOperation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 220 · function

```
UDataprepSubstituteMaterialOperation::UDataprepSubstituteMaterialOperation()
```

AST · строки 220–225

```
221 Инициализирует — : MaterialSearch(TEXT("*")) , StringMatch(EEditorScriptingStringMatchType::MatchesWildcard) , MaterialSubstitute(nullptr)
224 Пустое тело функции.
```

<a id="sym-190556"></a>

## UDataprepSubstituteMaterialOperation::GetCategory_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 242 · function

```
FText UDataprepSubstituteMaterialOperation::GetCategory_Implementation() const
```

AST · строки 242–245

```
244 Возвращает FDataprepOperationCategories::ObjectOperation
```

<a id="sym-190557"></a>

## UDataprepSubstituteMaterialOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 248 · prototype

```
void UDataprepSubstituteMaterialOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

[Разбор связанной реализации](symbols-0191.md#sym-190497)

<a id="sym-190558"></a>

## UDataprepSubstituteMaterialByTableOperation::UDataprepSubstituteMaterialByTableOperation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 257 · function

```
UDataprepSubstituteMaterialByTableOperation::UDataprepSubstituteMaterialByTableOperation()
```

AST · строки 257–260

```
258 Инициализирует — : MaterialDataTable(nullptr)
259 Пустое тело функции.
```

<a id="sym-190559"></a>

## UDataprepSubstituteMaterialByTableOperation::GetCategory_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 269 · function

```
FText UDataprepSubstituteMaterialByTableOperation::GetCategory_Implementation() const
```

AST · строки 269–272

```
271 Возвращает FDataprepOperationCategories::ObjectOperation
```

<a id="sym-190560"></a>

## UDataprepSubstituteMaterialByTableOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 275 · prototype

```
void UDataprepSubstituteMaterialByTableOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

[Разбор связанной реализации](symbols-0191.md#sym-190499)

<a id="sym-190561"></a>

## FDataprepSetLODGroupDetails::MakeDetails

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 283 · function

```
TSharedRef<IDetailCustomization> FDataprepSetLODGroupDetails::MakeDetails()
```

AST · строки 283–283

```
283 Возвращает MakeShared<FDataprepSetLODGroupDetails>()
```

<a id="sym-190562"></a>

## FDataprepSetLODGroupDetails::FDataprepSetLODGroupDetails

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 285 · function

```
FDataprepSetLODGroupDetails::FDataprepSetLODGroupDetails()
```

AST · строки 285–285

```
285 Инициализирует — : DataprepOperation(nullptr)
285 Пустое тело функции.
```

<a id="sym-190563"></a>

## FDataprepSetLODGroupDetails::CustomizeDetails

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 288 · prototype

```
void FDataprepSetLODGroupDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0191.md#sym-190503)

Комментарий исходника

```
Called when details should be customized
```

<a id="sym-190564"></a>

## FDataprepSetLODGroupDetails::CreateWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 291 · prototype

```
TSharedRef<SWidget> FDataprepSetLODGroupDetails::CreateWidget()
```

[Разбор связанной реализации](symbols-0191.md#sym-190502)

<a id="sym-190565"></a>

## FDataprepSetLODGroupDetails::OnLODGroupChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 292 · prototype

```
void FDataprepSetLODGroupDetails::OnLODGroupChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0191.md#sym-190501)

<a id="sym-190566"></a>

## UDataprepSetMeshOperation::UDataprepSetMeshOperation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 309 · function

```
UDataprepSetMeshOperation::UDataprepSetMeshOperation()
```

AST · строки 309–312

```
310 Инициализирует — : StaticMesh(nullptr)
311 Пустое тело функции.
```

<a id="sym-190567"></a>

## UDataprepSetMeshOperation::GetCategory_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 321 · function

```
FText UDataprepSetMeshOperation::GetCategory_Implementation() const
```

AST · строки 321–324

```
323 Возвращает FDataprepOperationCategories::ActorOperation
```

<a id="sym-190568"></a>

## UDataprepSetMeshOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 327 · prototype

```
void UDataprepSetMeshOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

[Разбор связанной реализации](symbols-0191.md#sym-190504)

<a id="sym-190569"></a>

## UDataprepAddTagsOperation::GetCategory_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 343 · function

```
FText UDataprepAddTagsOperation::GetCategory_Implementation() const
```

AST · строки 343–346

```
345 Возвращает FDataprepOperationCategories::ActorOperation
```

<a id="sym-190570"></a>

## UDataprepAddTagsOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 349 · prototype

```
void UDataprepAddTagsOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

[Разбор связанной реализации](symbols-0191.md#sym-190506)

<a id="sym-190571"></a>

## UDataprepSetMetadataOperation::GetCategory_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 365 · function

```
FText UDataprepSetMetadataOperation::GetCategory_Implementation() const
```

AST · строки 365–368

```
367 Возвращает FDataprepOperationCategories::ActorOperation
```

<a id="sym-190572"></a>

## UDataprepSetMetadataOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 371 · prototype

```
void UDataprepSetMetadataOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

[Разбор связанной реализации](symbols-0191.md#sym-190508)

<a id="sym-190573"></a>

## UDataprepConsolidateObjectsOperation::GetCategory_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 384 · function

```
FText UDataprepConsolidateObjectsOperation::GetCategory_Implementation() const
```

AST · строки 384–387

```
386 Возвращает FDataprepOperationCategories::AssetOperation
```

<a id="sym-190574"></a>

## UDataprepConsolidateObjectsOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 390 · prototype

```
void UDataprepConsolidateObjectsOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

[Разбор связанной реализации](symbols-0191.md#sym-190510)

<a id="sym-190575"></a>

## UDataprepRandomizeTransformOperation::UDataprepRandomizeTransformOperation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 399 · function

```
UDataprepRandomizeTransformOperation::UDataprepRandomizeTransformOperation()
```

AST · строки 399–403

```
400 Инициализирует — : TransformType(ERandomizeTransformType::Location) , ReferenceFrame(ERandomizeTransformReferenceFrame::Relative)
402 Пустое тело функции.
```

<a id="sym-190576"></a>

## UDataprepRandomizeTransformOperation::GetCategory_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 407 · function

```
FText UDataprepRandomizeTransformOperation::GetCategory_Implementation() const
```

AST · строки 407–410

```
409 Возвращает FDataprepOperationCategories::ActorOperation
```

<a id="sym-190577"></a>

## UDataprepRandomizeTransformOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 425 · prototype

```
void UDataprepRandomizeTransformOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

[Разбор связанной реализации](symbols-0191.md#sym-190512)

<a id="sym-190578"></a>

## UDataprepRandomizeTransformOperation::PostEditChangeProperty

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 429 · prototype

```
void UDataprepRandomizeTransformOperation::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0191.md#sym-190514)

Комментарий исходника

```
Track Min/Max changes and force values to be meaningful: Min<=Max
```

<a id="sym-190579"></a>

## UDataprepFlipFacesOperation::GetCategory_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 441 · function

```
FText UDataprepFlipFacesOperation::GetCategory_Implementation() const
```

AST · строки 441–444

```
443 Возвращает FDataprepOperationCategories::MeshOperation
```

<a id="sym-190580"></a>

## UDataprepFlipFacesOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 447 · prototype

```
void UDataprepFlipFacesOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

[Разбор связанной реализации](symbols-0191.md#sym-190515)

<a id="sym-190581"></a>

## UDataprepSetOutputFolder::UDataprepSetOutputFolder

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 456 · function

```
UDataprepSetOutputFolder::UDataprepSetOutputFolder()
```

AST · строки 456–459

```
457 Инициализирует — : FolderName(TEXT("MySubFolder"))
458 Пустое тело функции.
```

<a id="sym-190582"></a>

## UDataprepSetOutputFolder::GetCategory_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 468 · function

```
FText UDataprepSetOutputFolder::GetCategory_Implementation() const
```

AST · строки 468–471

```
470 Возвращает FDataprepOperationCategories::AssetOperation
```

<a id="sym-190583"></a>

## UDataprepSetOutputFolder::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 474 · prototype

```
void UDataprepSetOutputFolder::OnExecution_Implementation(const FDataprepContext & InContext)
```

[Разбор связанной реализации](symbols-0191.md#sym-190517)

<a id="sym-190584"></a>

## FDataprepSetOutputFolderDetails::MakeDetails

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 481 · function

```
TSharedRef<IDetailCustomization> FDataprepSetOutputFolderDetails::MakeDetails()
```

AST · строки 481–481

```
481 Возвращает MakeShared<FDataprepSetOutputFolderDetails>()
```

<a id="sym-190585"></a>

## FDataprepSetOutputFolderDetails::CustomizeDetails

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 484 · prototype

```
void FDataprepSetOutputFolderDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0191.md#sym-190519)

Комментарий исходника

```
Called when details should be customized
```

<a id="sym-190586"></a>

## FDataprepSetOutputFolderDetails::FolderName_TextChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 487 · prototype

```
void FDataprepSetOutputFolderDetails::FolderName_TextChanged(const FText & Text)
```

[Разбор связанной реализации](symbols-0191.md#sym-190521)

<a id="sym-190587"></a>

## FDataprepSetOutputFolderDetails::FolderName_TextCommited

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 488 · prototype

```
void FDataprepSetOutputFolderDetails::FolderName_TextCommited(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0191.md#sym-190520)

<a id="sym-190588"></a>

## UDataprepAddToLayerOperation::GetCategory_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 512 · function

```
FText UDataprepAddToLayerOperation::GetCategory_Implementation() const
```

AST · строки 512–515

```
514 Возвращает FDataprepOperationCategories::ActorOperation
```

<a id="sym-190589"></a>

## UDataprepAddToLayerOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 518 · prototype

```
void UDataprepAddToLayerOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

[Разбор связанной реализации](symbols-0191.md#sym-190522)

<a id="sym-190590"></a>

## UDataprepSetCollisionComplexityOperation::UDataprepSetCollisionComplexityOperation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 527 · function

```
UDataprepSetCollisionComplexityOperation::UDataprepSetCollisionComplexityOperation()
```

AST · строки 527–530

```
528 Инициализирует — : CollisionTraceFlag(ECollisionTraceFlag::CTF_UseDefault)
529 Пустое тело функции.
```

<a id="sym-190591"></a>

## UDataprepSetCollisionComplexityOperation::GetCategory_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 538 · function

```
FText UDataprepSetCollisionComplexityOperation::GetCategory_Implementation() const
```

AST · строки 538–541

```
540 Возвращает FDataprepOperationCategories::MeshOperation
```

<a id="sym-190592"></a>

## UDataprepSetCollisionComplexityOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 544 · prototype

```
void UDataprepSetCollisionComplexityOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

[Разбор связанной реализации](symbols-0191.md#sym-190524)

<a id="sym-190593"></a>

## UDataprepSetMaxTextureSizeOperation::GetCategory_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 562 · function

```
FText UDataprepSetMaxTextureSizeOperation::GetCategory_Implementation() const
```

AST · строки 562–565

```
564 Возвращает FDataprepOperationCategories::AssetOperation
```

<a id="sym-190594"></a>

## UDataprepSetMaxTextureSizeOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 568 · prototype

```
void UDataprepSetMaxTextureSizeOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

[Разбор связанной реализации](symbols-0191.md#sym-190526)

<a id="sym-190595"></a>

## UDataprepSetMaxTextureSizeOperation::PostEditChangeProperty

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 572 · prototype

```
void UDataprepSetMaxTextureSizeOperation::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0191.md#sym-190528)

Комментарий исходника

```
Track changes of MaxTextureSize and force values to be power of two
```

<a id="sym-190596"></a>

## UDataprepSetNaniteSettingsOperation::GetCategory_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 596 · function

```
FText UDataprepSetNaniteSettingsOperation::GetCategory_Implementation() const
```

AST · строки 596–599

```
598 Возвращает FDataprepOperationCategories::MeshOperation
```

<a id="sym-190597"></a>

## UDataprepSetNaniteSettingsOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 602 · prototype

```
void UDataprepSetNaniteSettingsOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

[Разбор связанной реализации](symbols-0191.md#sym-190529)

<a id="sym-190598"></a>

## FDataprepSetNaniteSettingsDetails::MakeDetails

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 610 · function

```
TSharedRef<IDetailCustomization> FDataprepSetNaniteSettingsDetails::MakeDetails()
```

AST · строки 610–610

```
610 Возвращает MakeShared<FDataprepSetNaniteSettingsDetails>()
```

<a id="sym-190599"></a>

## FDataprepSetNaniteSettingsDetails::FDataprepSetNaniteSettingsDetails

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 612 · function

```
FDataprepSetNaniteSettingsDetails::FDataprepSetNaniteSettingsDetails()
```

AST · строки 612–612

```
612 Инициализирует — : DataprepOperation(nullptr)
612 Пустое тело функции.
```

<a id="sym-190600"></a>

## FDataprepSetNaniteSettingsDetails::CustomizeDetails

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 615 · prototype

```
void FDataprepSetNaniteSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0191.md#sym-190536)

Комментарий исходника

```
Called when details should be customized
```

<a id="sym-190601"></a>

## FDataprepSetNaniteSettingsDetails::CreateWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 618 · prototype

```
TSharedRef<SWidget> FDataprepSetNaniteSettingsDetails::CreateWidget()
```

[Разбор связанной реализации](symbols-0191.md#sym-190535)

<a id="sym-190602"></a>

## FDataprepSetNaniteSettingsDetails::OnPositionPrecisionChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperations.h, строка 619 · prototype

```
void FDataprepSetNaniteSettingsDetails::OnPositionPrecisionChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0191.md#sym-190534)

<a id="sym-190603"></a>

## DEFINE_LOG_CATEGORY

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.cpp, строка 26 · prototype

```
DEFINE_LOG_CATEGORY(LogDataprep)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-190604"></a>

## UDataprepOperationsLibrary::SetLods

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.cpp, строка 32 · function

```
void UDataprepOperationsLibrary::SetLods(const TArray<UObject * > & SelectedObjects,const FStaticMeshReductionOptions & ReductionOptions,TArray<UObject * > & ModifiedObjects)
```

AST · строки 32–55

```
34 Объявляет — TSet<UStaticMesh*> SelectedMeshes = DataprepOperationsLibraryUtil::GetSelectedMeshes(SelectedObjects);
36 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
38 Если (!StaticMeshEditorSubsystem)
40   Завершает вызов без значения
44 Перебор — for (UStaticMesh* StaticMesh : SelectedMeshes)
46   Если (StaticMesh)
48     Объявляет — DataprepOperationsLibraryUtil::FScopedStaticMeshEdit StaticMeshEdit( StaticMesh );
50     Вызывает StaticMeshEditorSubsystem->SetLodsWithNotification(StaticMesh, ReductionOptions, false)
52     Вызывает ModifiedObjects.Add( StaticMesh )
```

<a id="sym-190605"></a>

## UDataprepOperationsLibrary::SetSimpleCollision

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.cpp, строка 57 · function

```
void UDataprepOperationsLibrary::SetSimpleCollision(const TArray<UObject * > & SelectedObjects,const EScriptCollisionShapeType ShapeType,TArray<UObject * > & ModifiedObjects)
```

AST · строки 57–104

```
59 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
61 Если (!StaticMeshEditorSubsystem)
63   Завершает вызов без значения
66 Объявляет — TSet<UStaticMesh*> SelectedMeshes = DataprepOperationsLibraryUtil::GetSelectedMeshes(SelectedObjects);
69 Объявляет — bool bNeedRenderData = false;
70 Выбор ветви — switch (ShapeType)
72   Ветка EScriptCollisionShapeType::NDOP10_X
73   Ветка EScriptCollisionShapeType::NDOP10_Y
74   Ветка EScriptCollisionShapeType::NDOP10_Z
75   Ветка EScriptCollisionShapeType::NDOP18
76   Ветка EScriptCollisionShapeType::NDOP26
78     Записывает в bNeedRenderData значение true
79     Выходит из ближайшего цикла или switch — break;
81   Ветка default
83     Выходит из ближайшего цикла или switch — break;
87 Объявляет — DataprepOperationsLibraryUtil::FStaticMeshBuilder StaticMeshBuilder( bNeedRenderData ? SelectedMeshes : TSet<UStaticMesh*>() );
90 Перебор — for (UStaticMesh* StaticMesh : SelectedMeshes)
92   Если (StaticMesh)
94     Объявляет — DataprepOperationsLibraryUtil::FScopedStaticMeshEdit StaticMeshEdit( StaticMesh );
97     Вызывает StaticMeshEditorSubsystem->RemoveCollisionsWithNotification( StaticMesh, false )
99     Вызывает StaticMeshEditorSubsystem->AddSimpleCollisionsWithNotification( StaticMesh, ShapeType, false )
101     Вызывает ModifiedObjects.Add( StaticMesh )
```

<a id="sym-190606"></a>

## UDataprepOperationsLibrary::SetConvexDecompositionCollision

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.cpp, строка 106 · function

```
void UDataprepOperationsLibrary::SetConvexDecompositionCollision(const TArray<UObject * > & SelectedObjects,int32 HullCount,int32 MaxHullVerts,int32 HullPrecision,TArray<UObject * > & ModifiedObjects)
```

AST с фрагментами · строки 106–129

```
108 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UDataprepOperationsLibrary::SetConvexDecompositionCollision)
110 Объявляет — TSet<UStaticMesh*> SelectedMeshes = DataprepOperationsLibraryUtil::GetSelectedMeshes(SelectedObjects);
113 Объявляет — DataprepOperationsLibraryUtil::FStaticMeshBuilder StaticMeshBuilder(SelectedMeshes);
115 Объявляет — TArray<UStaticMesh*> StaticMeshes = SelectedMeshes.Array();
116 Вызывает StaticMeshes.RemoveAll([](UStaticMesh* StaticMesh) { return StaticMesh == nullptr; })
119 Объявляет — UStaticMeshEditorSubsystem* StaticMeshEditorSubsystem = GEditor->GetEditorSubsystem<UStaticMeshEditorSubsystem>();
121 Если (!StaticMeshEditorSubsystem)
123   Завершает вызов без значения
126 Вызывает StaticMeshEditorSubsystem->BulkSetConvexDecompositionCollisionsWithNotification(StaticMeshes, HullCount, MaxHullVerts, HullPrecision, false)
128 Вызывает ModifiedObjects.Append(StaticMeshes)
```

<a id="sym-190607"></a>

## UDataprepOperationsLibrary::SetConvexDecompositionCollision::__anon0cccd08f0102

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.cpp, строка 116 · function

```
UDataprepOperationsLibrary::SetConvexDecompositionCollision::__anon0cccd08f0102(UStaticMesh* StaticMesh)
```

Лямбда AST · строки 116–116

```
116 Захват лямбды — []
116 Возвращает StaticMesh == nullptr
```

<a id="sym-190608"></a>

## UDataprepOperationsLibrary::SubstituteMaterial

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.cpp, строка 131 · function

```
void UDataprepOperationsLibrary::SubstituteMaterial(const TArray<UObject * > & SelectedObjects,const FString & MaterialSearch,EEditorScriptingStringMatchType StringMatch,UMaterialInterface * MaterialSubstitute)
```

AST · строки 131–136

```
133 Объявляет — TArray<UMaterialInterface*> MaterialsUsed = DataprepOperationsLibraryUtil::GetUsedMaterials(SelectedObjects);
135 Вызывает SubstituteMaterial(SelectedObjects, MaterialSearch, StringMatch, MaterialsUsed, MaterialSubstitute)
```

<a id="sym-190609"></a>

## UDataprepOperationsLibrary::SubstituteMaterialsByTable

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.cpp, строка 138 · function

```
void UDataprepOperationsLibrary::SubstituteMaterialsByTable(const TArray<UObject * > & SelectedObjects,const UDataTable * DataTable)
```

AST · строки 138–156

```
140 Если (DataTable == nullptr || DataTable->GetRowStruct() == nullptr || !DataTable->GetRowStruct()->IsChildOf(FMaterialSubstitutionDataTable::StaticStruct()))
142   Завершает вызов без значения
145 Объявляет — TArray<UMaterialInterface*> MaterialsUsed = DataprepOperationsLibraryUtil::GetUsedMaterials(SelectedObjects);
147 Объявляет — const TMap<FName, uint8*>& MaterialTableRowMap = DataTable->GetRowMap();
148 Перебор — for (auto& MaterialTableRowEntry : MaterialTableRowMap)
150   Объявляет — const FMaterialSubstitutionDataTable* MaterialRow = (const FMaterialSubstitutionDataTable*)MaterialTableRowEntry.Value;
151   Если (MaterialRow != nullptr && MaterialRow->MaterialReplacement != nullptr)
153     Вызывает SubstituteMaterial(SelectedObjects, MaterialRow->SearchString, MaterialRow->StringMatch, MaterialsUsed, MaterialRow->MaterialReplacement)
```

<a id="sym-190610"></a>

## UDataprepOperationsLibrary::SubstituteMaterial

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.cpp, строка 158 · function

```
void UDataprepOperationsLibrary::SubstituteMaterial(const TArray<UObject * > & SelectedObjects,const FString & MaterialSearch,EEditorScriptingStringMatchType StringMatch,const TArray<UMaterialInterface * > & MaterialList,UMaterialInterface * MaterialSubstitute)
```

AST · строки 158–219

```
160 Объявляет — TArray<UObject*> MatchingObjects = UEditorFilterLibrary::ByIDName(TArray<UObject*>(MaterialList), MaterialSearch, StringMatch, EEditorScriptingFilterType::Include);
162 Объявляет — TArray<UMaterialInterface*> MaterialsToReplace;
163 Перебор — for (UObject* Object : MatchingObjects)
165   Если (UMaterialInterface* MaterialInterface = Cast<UMaterialInterface>(Object))
167     Вызывает MaterialsToReplace.Add(MaterialInterface)
171 Перебор — for (UMaterialInterface* MaterialToReplace : MaterialsToReplace)
173   Перебор — for (UObject* Object : SelectedObjects)
175     Если (AActor* Actor = Cast< AActor >(Object))
178       Объявляет — TInlineComponentArray<UMeshComponent*> MeshComponents(Actor);
179       Перебор — for (UMeshComponent* MeshComponent : MeshComponents)
181         Объявляет — int32 MaterialCount = FMath::Max( MeshComponent->GetNumOverrideMaterials(), MeshComponent->GetNumMaterials() );
183         Цикл — for (int32 Index = 0; Index < MaterialCount; ++Index)
185           Если (MeshComponent->GetMaterial(Index) == MaterialToReplace)
187             Вызывает MeshComponent->SetMaterial(Index, MaterialSubstitute)
192     Иначе
192       Если (UMeshComponent* MeshComponent = Cast< UMeshComponent >(Object))
194         Объявляет — int32 MaterialCount = FMath::Max( MeshComponent->GetNumOverrideMaterials(), MeshComponent->GetNumMaterials() );
196         Цикл — for (int32 Index = 0; Index < MaterialCount; ++Index)
198           Если (MeshComponent->GetMaterial(Index) == MaterialToReplace)
200             Вызывает MeshComponent->SetMaterial(Index, MaterialSubstitute)
204       Иначе
204         Если (UStaticMesh* StaticMesh = Cast< UStaticMesh >(Object))
206           Объявляет — DataprepOperationsLibraryUtil::FScopedStaticMeshEdit StaticMeshEdit( StaticMesh );
208           Объявляет — TArray<FStaticMaterial>& StaticMaterials = StaticMesh->GetStaticMaterials();
209           Цикл — for (int32 Index = 0; Index < StaticMesh->GetStaticMaterials().Num(); ++Index)
211             Если (StaticMesh->GetMaterial(Index) == MaterialToReplace)
213               Вызывает DataprepOperationsLibraryUtil::SetMaterial( StaticMesh, Index, MaterialSubstitute )
```

<a id="sym-190611"></a>

## UDataprepOperationsLibrary::SetMobility

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.cpp, строка 221 · function

```
void UDataprepOperationsLibrary::SetMobility(const TArray<UObject * > & SelectedObjects,EComponentMobility::Type MobilityType)
```

AST · строки 221–243

```
223 Перебор — for (UObject* Object : SelectedObjects)
225   Если (AActor* Actor = Cast< AActor >(Object))
227     Объявляет — TInlineComponentArray<USceneComponent*> SceneComponents(Actor);
228     Перебор — for (USceneComponent* SceneComponent : SceneComponents)
230       Вызывает SceneComponent->SetMobility(MobilityType)
233     Если (ADatasmithAreaLightActor* DatasmithAreaLightActor = Cast<ADatasmithAreaLightActor>(Actor))
235       Записывает в DatasmithAreaLightActor->Mobility значение MobilityType
238   Иначе
238     Если (USceneComponent* SceneComponent = Cast< USceneComponent >(Object))
240       Вызывает SceneComponent->SetMobility(MobilityType)
```

<a id="sym-190612"></a>

## UDataprepOperationsLibrary::SetMaterial

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.cpp, строка 245 · function

```
void UDataprepOperationsLibrary::SetMaterial(const TArray<UObject * > & SelectedObjects,UMaterialInterface * MaterialSubstitute)
```

AST · строки 245–282

```
247 Перебор — for (UObject* Object : SelectedObjects)
249   Если (AActor* Actor = Cast< AActor >(Object))
252     Объявляет — TInlineComponentArray<UMeshComponent*> MeshComponents(Actor);
253     Перебор — for (UMeshComponent* MeshComponent : MeshComponents)
255       Объявляет — int32 MaterialCount = FMath::Max( MeshComponent->GetNumOverrideMaterials(), MeshComponent->GetNumMaterials() );
257       Цикл — for (int32 Index = 0; Index < MaterialCount; ++Index)
259         Вызывает MeshComponent->SetMaterial(Index, MaterialSubstitute)
263   Иначе
263     Если (UStaticMesh* StaticMesh = Cast< UStaticMesh >(Object))
265       Объявляет — DataprepOperationsLibraryUtil::FScopedStaticMeshEdit StaticMeshEdit( StaticMesh );
267       Цикл — for (int32 Index = 0; Index < StaticMesh->GetStaticMaterials().Num(); ++Index)
269         Вызывает DataprepOperationsLibraryUtil::SetMaterial( StaticMesh, Index, MaterialSubstitute )
272     Иначе
272       Если (UMeshComponent* MeshComponent = Cast< UMeshComponent >(Object))
274         Объявляет — int32 MaterialCount = FMath::Max( MeshComponent->GetNumOverrideMaterials(), MeshComponent->GetNumMaterials() );
276         Цикл — for (int32 Index = 0; Index < MaterialCount; ++Index)
278           Вызывает MeshComponent->SetMaterial(Index, MaterialSubstitute)
```

<a id="sym-190613"></a>

## UDataprepOperationsLibrary::SetLODGroup

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.cpp, строка 284 · function

```
void UDataprepOperationsLibrary::SetLODGroup(const TArray<UObject * > & SelectedObjects,FName & LODGroupName,TArray<UObject * > & ModifiedObjects)
```

AST · строки 284–303

```
286 Объявляет — TArray<FName> LODGroupNames;
287 Вызывает UStaticMesh::GetLODGroups( LODGroupNames )
289 Если ( LODGroupNames.Find( LODGroupName ) != INDEX_NONE )
291   Объявляет — TSet<UStaticMesh*> SelectedMeshes = DataprepOperationsLibraryUtil::GetSelectedMeshes(SelectedObjects);
294   Перебор — for (UStaticMesh* StaticMesh : SelectedMeshes)
296     Если (StaticMesh)
298       Вызывает StaticMesh->SetLODGroup( LODGroupName, false)
299       Вызывает ModifiedObjects.Add( StaticMesh )
```

<a id="sym-190614"></a>

## UDataprepOperationsLibrary::SetMesh

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.cpp, строка 305 · function

```
void UDataprepOperationsLibrary::SetMesh(const TArray<UObject * > & SelectedObjects,UStaticMesh * MeshSubstitute)
```

AST · строки 305–326

```
307 Перебор — for (UObject* Object : SelectedObjects)
309   Если (AActor* Actor = Cast< AActor >(Object))
312     Объявляет — TInlineComponentArray<UStaticMeshComponent*> MeshComponents(Actor);
313     Перебор — for (UStaticMeshComponent* MeshComponent : MeshComponents)
315       Если (MeshComponent)
317         Вызывает MeshComponent->SetStaticMesh( MeshSubstitute )
321   Иначе
321     Если (UStaticMeshComponent* MeshComponent = Cast< UStaticMeshComponent >( Object ))
323       Вызывает MeshComponent->SetStaticMesh( MeshSubstitute )
```

<a id="sym-190615"></a>

## UDataprepOperationsLibrary::SubstituteMesh

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.cpp, строка 328 · function

```
void UDataprepOperationsLibrary::SubstituteMesh(const TArray<UObject * > & SelectedObjects,const FString & MeshSearch,EEditorScriptingStringMatchType StringMatch,UStaticMesh * MeshSubstitute)
```

AST · строки 328–333

```
330 Объявляет — TArray<UStaticMesh*> MeshesUsed = DataprepOperationsLibraryUtil::GetUsedMeshes(SelectedObjects);
332 Вызывает SubstituteMesh( SelectedObjects, MeshSearch, StringMatch, MeshesUsed, MeshSubstitute )
```

<a id="sym-190616"></a>

## UDataprepOperationsLibrary::SubstituteMeshesByTable

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.cpp, строка 335 · function

```
void UDataprepOperationsLibrary::SubstituteMeshesByTable(const TArray<UObject * > &,const UDataTable *)
```

AST · строки 335–337

```
336 Пустое тело функции.
```

<a id="sym-190617"></a>

## UDataprepOperationsLibrary::SubstituteMesh

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.cpp, строка 339 · function

```
void UDataprepOperationsLibrary::SubstituteMesh(const TArray<UObject * > & SelectedObjects,const FString & MeshSearch,EEditorScriptingStringMatchType StringMatch,const TArray<UStaticMesh * > & MeshList,UStaticMesh * MeshSubstitute)
```

AST · строки 339–367

```
341 Объявляет — TArray<UObject*> MatchingObjects = UEditorFilterLibrary::ByIDName(TArray<UObject*>(MeshList), MeshSearch, StringMatch, EEditorScriptingFilterType::Include);
343 Объявляет — TSet<UStaticMesh*> MeshesToReplace;
344 Перебор — for (UObject* Object : MatchingObjects)
346   Если (UStaticMesh* StaticMesh = Cast<UStaticMesh>(Object))
348     Вызывает MeshesToReplace.Add(StaticMesh)
352 Перебор — for (UObject* Object : SelectedObjects)
354   Если (AActor* Actor = Cast< AActor >(Object))
357     Объявляет — TInlineComponentArray<UStaticMeshComponent*> MeshComponents(Actor);
358     Перебор — for (UStaticMeshComponent* MeshComponent : MeshComponents)
360       Если ( MeshesToReplace.Contains( MeshComponent->GetStaticMesh() ) )
362         Вызывает MeshComponent->SetStaticMesh( MeshSubstitute )
```

<a id="sym-190618"></a>

## UDataprepOperationsLibrary::AddTags

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.cpp, строка 369 · function

```
void UDataprepOperationsLibrary::AddTags(const TArray<UObject * > & SelectedObjects,const TArray<FName> & InTags)
```

AST · строки 369–393

```
371 Объявляет — TFunction<void(TArray<FName>&)> AddNewTags = [&InTags](TArray<FName>& InExistingTags) { for (int TagIndex = 0; TagIndex < InTags.Num(); ++TagIndex) { if (!InTags[TagIndex].IsNone() && (INDEX_NONE == InExistingTags.Find(InTags[TagIndex]))) { InExistingTags.Add(InTags[TagIndex]); } } };
382 Перебор — for (UObject* Object : SelectedObjects)
384   Если (AActor* Actor = Cast< AActor >(Object))
386     Вызывает AddNewTags(Actor->Tags)
388   Иначе
388     Если (UActorComponent* Comp = Cast< UActorComponent >(Object))
390       Вызывает AddNewTags(Comp->ComponentTags)
```

<a id="sym-190619"></a>

## UDataprepOperationsLibrary::AddTags::__anon0cccd08f0202

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.cpp, строка 372 · function

```
UDataprepOperationsLibrary::AddTags::__anon0cccd08f0202(TArray<FName>& InExistingTags)
```

Лямбда AST · строки 372–380

```
371 Захват лямбды — [&InTags]
373 Цикл — for (int TagIndex = 0; TagIndex < InTags.Num(); ++TagIndex)
375   Если (!InTags[TagIndex].IsNone() && (INDEX_NONE == InExistingTags.Find(InTags[TagIndex])))
377     Вызывает InExistingTags.Add(InTags[TagIndex])
```

<a id="sym-190620"></a>

## UDataprepOperationsLibrary::AddMetadata

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.cpp, строка 395 · function

```
void UDataprepOperationsLibrary::AddMetadata(const TArray<UObject * > & SelectedObjects,const TMap<FName,FString> & InMetadata)
```

AST · строки 395–439

```
397 Объявляет — UDatasmithAssetUserData::FMetaDataContainer Metadata;
400 Объявляет — int32 ValueCount = InMetadata.Num();
401 Вызывает Metadata.Reserve(ValueCount)
403 Перебор — for (auto& Elem : InMetadata)
405   Вызывает Metadata.Add(Elem.Key, *Elem.Value)
408 Вызывает Metadata.KeySort(FNameLexicalLess())
410 Если (Metadata.Num() > 0)
412   Перебор — for (UObject* Object : SelectedObjects)
414     Если (AActor* Actor = Cast< AActor >(Object))
416       Объявляет — UActorComponent* ActorComponent = Actor->GetRootComponent();
417       Если (ActorComponent)
419         Записывает в Object значение ActorComponent
423     Если (Object->GetClass()->ImplementsInterface(UInterface_AssetUserData::StaticClass()))
425       Объявляет — IInterface_AssetUserData* AssetUserData = Cast< IInterface_AssetUserData >(Object);
427       Объявляет — UDatasmithAssetUserData* DatasmithUserData = AssetUserData->GetAssetUserData< UDatasmithAssetUserData >();
429       Если (!DatasmithUserData)
431         Записывает в DatasmithUserData значение NewObject<UDatasmithAssetUserData>(Object, NAME_None, RF_Public | RF_Transactional)
432         Вызывает AssetUserData->AddAssetUserData(DatasmithUserData)
435       Вызывает DatasmithUserData->MetaData.Append(Metadata)
```

<a id="sym-190621"></a>

## UDataprepOperationsLibrary::ConsolidateObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.cpp, строка 441 · function

```
void UDataprepOperationsLibrary::ConsolidateObjects(const TArray<UObject * > & SelectedObjects)
```

AST · строки 441–558

```
443 Если (SelectedObjects.Num() < 2)
445   Завершает вызов без значения
449 Объявляет — UObject* ObjectToConsolidateTo = SelectedObjects[0];
450 Вызывает check(ObjectToConsolidateTo)
452 Объявляет — UObject* Outer = ObjectToConsolidateTo->GetOuter();
454 Если (nullptr == Outer || !Outer->IsA(UPackage::StaticClass()))
456   Вызывает UE_LOGF(LogDataprep, Warning, "Consolidate failed: the object %ls is not an asset", *ObjectToConsolidateTo->GetName())
457   Завершает вызов без значения
460 Объявляет — const UClass* ComparisonClass = ObjectToConsolidateTo->GetClass();
461 Вызывает check(ComparisonClass)
463 Объявляет — TArray<UObject*> OutCompatibleObjects;
467 Цикл — for (int32 ObjectIndex = 1; ObjectIndex < SelectedObjects.Num(); ++ObjectIndex)
469   Объявляет — UObject* CurProposedObj = SelectedObjects[ObjectIndex];
470   Вызывает check(CurProposedObj)
473   Если (CurProposedObj->GetClass()->IsChildOf(UObjectRedirector::StaticClass()))
475     Переходит к следующей итерации — continue;
478   Если (CurProposedObj->GetClass() != ComparisonClass)
480     Объявляет — const UClass* NearestCommonBase = CurProposedObj->FindNearestCommonBaseClass(ComparisonClass);
483     Если (!(NearestCommonBase->IsChildOf(UTexture::StaticClass())) && !(NearestCommonBase->IsChildOf(UMaterialInterface::StaticClass())))
485       Переходит к следующей итерации — continue;
490   Вызывает OutCompatibleObjects.Add(CurProposedObj)
495 Объявляет — auto GetAssetClassRank = [&](const UClass* AssetClass) -> int8 { if (AssetClass->IsChildOf(UTexture::StaticClass())) { return 0; } else if (AssetClass->IsChildOf(UMaterialFunction::StaticClass())) { return 1; } else if (AssetClass->IsChildOf(UMaterialFunctionInstance::StaticClass())) { return 2; } else if (AssetClass->IsChildOf(UMaterial::StaticClass())) { return 3; } else if (AssetClass->IsChildOf(UMaterialInstance::StaticClass())) { return 4; } else if (AssetClass->IsChildOf(UStaticMesh::StaticClass())) { return 5; } return 6; };
525 Вызывает Algo::Sort(OutCompatibleObjects, [&](const UObject* A, const UObject* B) { int8 AValue = A ? GetAssetClassRank(A->GetClass()) : 7; int8 BValue = B ? GetAssetClassRank(B->GetClass()) : 7; return AValue > BValue; })
534 Объявляет — TSet<UObject*> ExistingRedirectors;
535 Цикл — for (TObjectIterator<UObjectRedirector> Itr; Itr; ++Itr)
537   Вызывает ExistingRedirectors.Add(*Itr)
541 Вызывает ObjectTools::ConsolidateObjects(ObjectToConsolidateTo, OutCompatibleObjects, false)
544 Объявляет — TArray<UObject*> RedirectorsToDelete;
545 Цикл — for (TObjectIterator<UObjectRedirector> Itr; Itr; ++Itr)
547   Если (!ExistingRedirectors.Contains(*Itr))
549     Вызывает FDataprepCoreUtils::MoveToTransientPackage(*Itr)
550     Вызывает RedirectorsToDelete.Add(*Itr)
554 Если (RedirectorsToDelete.Num() > 0)
556   Вызывает FDataprepCoreUtils::PurgeObjects(RedirectorsToDelete)
```

<a id="sym-190622"></a>

## UDataprepOperationsLibrary::ConsolidateObjects::__anon0cccd08f0302

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.cpp, строка 496 · function

```
int8 UDataprepOperationsLibrary::ConsolidateObjects::__anon0cccd08f0302(const UClass* AssetClass)
```

Лямбда AST · строки 496–523

```
495 Захват лямбды — [&]
497 Если (AssetClass->IsChildOf(UTexture::StaticClass()))
499   Возвращает 0
501 Иначе
501   Если (AssetClass->IsChildOf(UMaterialFunction::StaticClass()))
503     Возвращает 1
505   Иначе
505     Если (AssetClass->IsChildOf(UMaterialFunctionInstance::StaticClass()))
507       Возвращает 2
509     Иначе
509       Если (AssetClass->IsChildOf(UMaterial::StaticClass()))
511         Возвращает 3
513       Иначе
513         Если (AssetClass->IsChildOf(UMaterialInstance::StaticClass()))
515           Возвращает 4
517         Иначе
517           Если (AssetClass->IsChildOf(UStaticMesh::StaticClass()))
519             Возвращает 5
522 Возвращает 6
```

<a id="sym-190623"></a>

## UDataprepOperationsLibrary::ConsolidateObjects::__anon0cccd08f0402

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.cpp, строка 526 · function

```
UDataprepOperationsLibrary::ConsolidateObjects::__anon0cccd08f0402(const UObject* A, const UObject* B)
```

Лямбда AST · строки 526–530

```
525 Захват лямбды — [&]
527 Объявляет — int8 AValue = A ? GetAssetClassRank(A->GetClass()) : 7;
528 Объявляет — int8 BValue = B ? GetAssetClassRank(B->GetClass()) : 7;
529 Возвращает AValue > BValue
```

<a id="sym-190624"></a>

## UDataprepOperationsLibrary::RandomizeTransform

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.cpp, строка 560 · function

```
void UDataprepOperationsLibrary::RandomizeTransform(const TArray<UObject * > & SelectedObjects,ERandomizeTransformType TransformType,ERandomizeTransformReferenceFrame ReferenceFrame,const FVector & Min,const FVector & Max)
```

AST · строки 560–620

```
562 Перебор — for (UObject* Object : SelectedObjects)
564   Если (AActor* Actor = Cast< AActor >(Object))
566     Если (!Actor->GetRootComponent())
568       Переходит к следующей итерации — continue;
572     Объявляет — const FVector Offset(FMath::RandRange(Min.X, Max.X), FMath::RandRange(Min.Y, Max.Y), FMath::RandRange(Min.Z, Max.Z));
576     Объявляет — USceneComponent* RootComponent = Actor->GetRootComponent();
578     Выбор ветви — switch (TransformType)
580       Ветка ERandomizeTransformType::Rotation
582         Объявляет — const FRotator OffsetRotation = FRotator::MakeFromEuler(Offset);
583         Если (ReferenceFrame == ERandomizeTransformReferenceFrame::World)
585           Вызывает RootComponent->SetWorldRotation(RootComponent->GetComponentRotation() + OffsetRotation)
587         Иначе
589           Вызывает RootComponent->SetRelativeRotation(RootComponent->GetRelativeRotation() + OffsetRotation)
591         Выходит из ближайшего цикла или switch — break;
593       Ветка ERandomizeTransformType::Scale
595         Если (ReferenceFrame == ERandomizeTransformReferenceFrame::World)
597           Вызывает RootComponent->SetWorldScale3D(RootComponent->GetComponentScale() + Offset)
599         Иначе
601           Вызывает RootComponent->SetRelativeScale3D(RootComponent->GetRelativeScale3D() + Offset)
603         Выходит из ближайшего цикла или switch — break;
605       Ветка ERandomizeTransformType::Location
607         Если (ReferenceFrame == ERandomizeTransformReferenceFrame::World)
609           Вызывает RootComponent->SetWorldLocation(RootComponent->GetComponentLocation() + Offset)
611         Иначе
613           Вызывает RootComponent->SetRelativeLocation(RootComponent->GetRelativeLocation() + Offset)
615         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-190625"></a>

## UDataprepOperationsLibrary::FlipFaces

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.cpp, строка 622 · function

```
void UDataprepOperationsLibrary::FlipFaces(const TSet<UStaticMesh * > & StaticMeshes)
```

AST · строки 622–640

```
624 Перебор — for (UStaticMesh* StaticMesh : StaticMeshes)
626   Если (nullptr == StaticMesh || !StaticMesh->IsMeshDescriptionValid(0))
628     Переходит к следующей итерации — continue;
631   Объявляет — FMeshDescription* MeshDescription = StaticMesh->GetMeshDescription(0);
633   Объявляет — UStaticMesh::FCommitMeshDescriptionParams Params;
634   Записывает в Params.bMarkPackageDirty значение false
635   Записывает в Params.bUseHashAsGuid значение true
637   Вызывает FStaticMeshOperations::FlipPolygons(*MeshDescription)
638   Вызывает StaticMesh->CommitMeshDescription(0, Params)
```

<a id="sym-190626"></a>

## UDataprepOperationsLibrary::SetSubOuputLevel

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.cpp, строка 642 · function

```
void UDataprepOperationsLibrary::SetSubOuputLevel(const TArray<UObject * > & SelectedObjects,const FString & SubLevelName)
```

AST · строки 642–674

```
644 Если (SubLevelName.IsEmpty())
646   Завершает вызов без значения
649 Перебор — for (UObject* Object : SelectedObjects)
651   Если (AActor* Actor = Cast< AActor >(Object))
653     Если (USceneComponent* RootComponent = Actor->GetRootComponent())
655       Если ( RootComponent->GetClass()->ImplementsInterface(UInterface_AssetUserData::StaticClass()) )
657         Если ( IInterface_AssetUserData* AssetUserDataInterface = Cast< IInterface_AssetUserData >( RootComponent ) )
659           Объявляет — UDataprepConsumerUserData* DataprepContentUserData = AssetUserDataInterface->GetAssetUserData< UDataprepConsumerUserData >();
661           Если ( !DataprepContentUserData )
663             Объявляет — EObjectFlags Flags = RF_Public;
664             Записывает в DataprepContentUserData значение NewObject< UDataprepConsumerUserData >( RootComponent, NAME_None, Flags )
665             Вызывает AssetUserDataInterface->AddAssetUserData( DataprepContentUserData )
668           Вызывает DataprepContentUserData->AddMarker(UDataprepContentConsumer::RelativeOutput, SubLevelName)
```

<a id="sym-190627"></a>

## UDataprepOperationsLibrary::SetSubOuputFolder

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.cpp, строка 676 · function

```
void UDataprepOperationsLibrary::SetSubOuputFolder(const TArray<UObject * > & SelectedObjects,const FString & SubFolderName)
```

AST · строки 676–706

```
678 Если (SubFolderName.IsEmpty())
680   Завершает вызов без значения
683 Перебор — for (UObject* Object : SelectedObjects)
685   Объявляет — const bool bValidObject = Object->HasAnyFlags(RF_Public) && IsValid(Object) && Object->GetClass()->ImplementsInterface(UInterface_AssetUserData::StaticClass());
689   Если (bValidObject)
691     Если ( IInterface_AssetUserData* AssetUserDataInterface = Cast< IInterface_AssetUserData >( Object ) )
693       Объявляет — UDataprepConsumerUserData* DataprepContentUserData = AssetUserDataInterface->GetAssetUserData< UDataprepConsumerUserData >();
695       Если ( !DataprepContentUserData )
697         Объявляет — EObjectFlags Flags = RF_Public;
698         Записывает в DataprepContentUserData значение NewObject< UDataprepConsumerUserData >( Object, NAME_None, Flags )
699         Вызывает AssetUserDataInterface->AddAssetUserData( DataprepContentUserData )
702       Вызывает DataprepContentUserData->AddMarker(UDataprepContentConsumer::RelativeOutput, SubFolderName)
```

<a id="sym-190628"></a>

## UDataprepOperationsLibrary::AddToLayer

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.cpp, строка 708 · function

```
void UDataprepOperationsLibrary::AddToLayer(const TArray<UObject * > & SelectedObjects,const FName & LayerName)
```

AST · строки 708–725

```
710 Если (LayerName == NAME_None)
712   Завершает вызов без значения
715 Перебор — for (UObject* Object : SelectedObjects)
717   Если (AActor* Actor = Cast< AActor >(Object))
719     Если (IsValid(Actor))
721       Вызывает Actor->Layers.AddUnique(LayerName)
```

<a id="sym-190629"></a>

## UDataprepOperationsLibrary::SetCollisionComplexity

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.cpp, строка 727 · function

```
void UDataprepOperationsLibrary::SetCollisionComplexity(const TArray<UObject * > & InSelectedObjects,const ECollisionTraceFlag InCollisionTraceFlag,TArray<UObject * > & InModifiedObjects)
```

AST · строки 727–746

```
729 Объявляет — TSet<UStaticMesh*> SelectedMeshes = DataprepOperationsLibraryUtil::GetSelectedMeshes(InSelectedObjects);
731 Объявляет — DataprepOperationsLibraryUtil::FStaticMeshBuilder StaticMeshBuilder( SelectedMeshes );
733 Перебор — for (UStaticMesh* StaticMesh : SelectedMeshes)
735   Если (StaticMesh)
737     Объявляет — DataprepOperationsLibraryUtil::FScopedStaticMeshEdit StaticMeshEdit( StaticMesh );
739     Если (UBodySetup* BodySetup = StaticMesh->GetBodySetup())
741       Записывает в BodySetup->CollisionTraceFlag значение InCollisionTraceFlag
742       Вызывает InModifiedObjects.Add( StaticMesh )
```

<a id="sym-190630"></a>

## UDataprepOperationsLibrary::ResizeTextures

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.cpp, строка 748 · function

```
void UDataprepOperationsLibrary::ResizeTextures(const TArray<UTexture2D * > & InTextures,int32 InMaxSize)
```

AST · строки 748–768

```
750 Объявляет — static const FName MaxTextureSizeName = GET_MEMBER_NAME_CHECKED(UTexture, MaxTextureSize);
751 Объявляет — FProperty* MaxTextureSizeProperty = FindFProperty<FProperty>( UTexture::StaticClass(), MaxTextureSizeName );
752 Объявляет — FPropertyChangedEvent PropertyChangedEvent(MaxTextureSizeProperty);
754 Перебор — for (UTexture2D* Texture : InTextures)
756   Вызывает Texture->PreEditChange(MaxTextureSizeProperty)
758   Объявляет — const int32 TextureWidth = Texture->GetSizeX();
759   Объявляет — const int32 TextureHeight = Texture->GetSizeY();
760   Если (!FMath::IsPowerOfTwo(TextureWidth) || !FMath::IsPowerOfTwo(TextureHeight))
763     Записывает в Texture->PowerOfTwoMode значение ETexturePowerOfTwoSetting::PadToPowerOfTwo
765   Записывает в Texture->MaxTextureSize значение InMaxSize
766   Вызывает Texture->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-190631"></a>

## UDataprepOperationsLibrary::SetNaniteSettings

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.cpp, строка 770 · function

```
void UDataprepOperationsLibrary::SetNaniteSettings(const TArray<UObject * > & SelectedObjects,bool bEnabled,int32 PositionPrecision,float PercentTriangles,TArray<UObject * > & ModifiedObjects)
```

AST · строки 770–795

```
772 Ветка препроцессора — #if WITH_EDITORONLY_DATA
773   Объявляет — TSet<UStaticMesh*> SelectedMeshes = DataprepOperationsLibraryUtil::GetSelectedMeshes(SelectedObjects);
775   Объявляет — FMeshNaniteSettings NewSettings;
776   Записывает в NewSettings.bEnabled значение bEnabled
777   Записывает в NewSettings.PositionPrecision значение PositionPrecision
778   Записывает в NewSettings.FallbackPercentTriangles значение FMath::Clamp(PercentTriangles, 0.f, 1.f)
781   Объявляет — TArray<UStaticMesh*> ModifiedMeshes;
782   Вызывает ModifiedMeshes.Reserve(SelectedMeshes.Num())
784   Перебор — for (UStaticMesh* StaticMesh : SelectedMeshes)
786     Если (StaticMesh && StaticMesh->GetNaniteSettings() != NewSettings)
788       Вызывает StaticMesh->SetNaniteSettings(NewSettings)
789       Вызывает ModifiedMeshes.Add(StaticMesh)
793   Вызывает ModifiedObjects.Append(ModifiedMeshes)
```

<a id="sym-190632"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.h, строка 23 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDataprep,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-190633"></a>

## UDataprepOperationsLibrary::SetLods

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.h, строка 150 · prototype

```
void UDataprepOperationsLibrary::SetLods(const TArray<UObject * > & SelectedObjects,const FStaticMeshReductionOptions & ReductionOptions,TArray<UObject * > & ModifiedObjects)
```

[Разбор связанной реализации](symbols-0191.md#sym-190604)

Комментарий исходника

```
Generate LODs on the static meshes contained in the input array
by the actors contained in the input array
@param	SelectedObjects			Array of UObjects to process.
@param	ReductionOptions		Options on how to generate LODs on the mesh.
@remark: Static meshes are not re-built after the new LODs are set
Generates an array of unique static meshes from the input array either by a cast if
the UObject is a UStaticMesh or collecting the static meshes referred to if the UObject
is a AActor
Calls UEditorStaticMeshLibrary::SetLods on each static mesh of the resulting array.
```

<a id="sym-190634"></a>

## UDataprepOperationsLibrary::SetSimpleCollision

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.h, строка 166 · prototype

```
void UDataprepOperationsLibrary::SetSimpleCollision(const TArray<UObject * > & SelectedObjects,const EScriptCollisionShapeType ShapeType,TArray<UObject * > & ModifiedObjects)
```

[Разбор связанной реализации](symbols-0191.md#sym-190605)

Комментарий исходника

```
Set one simple collision of the given shape type on the static meshes contained in the
input array or referred to by the actors contained in the input array
@param	SelectedActors			Array of actors to process.
@param	ShapeType				Options on which simple collision to add to the mesh.
@remark: Static meshes are not re-built after the new collision settings are set
Generates an array of unique static meshes from the input array either by a cast if
the UObject is a UStaticMesh or collecting the static meshes referred to if the UObject
is a AActor
Calls UEditorStaticMeshLibrary::RemoveCollisions to remove any existing collisions
on each static mesh of the resulting array
Calls UEditorStaticMeshLibrary::AddSimpleCollisions on each static mesh of the resulting array.
```

<a id="sym-190635"></a>

## UDataprepOperationsLibrary::SetConvexDecompositionCollision

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.h, строка 183 · prototype

```
void UDataprepOperationsLibrary::SetConvexDecompositionCollision(const TArray<UObject * > & SelectedObjects,int32 HullCount,int32 MaxHullVerts,int32 HullPrecision,TArray<UObject * > & ModifiedObjects)
```

[Разбор связанной реализации](symbols-0191.md#sym-190606)

Комментарий исходника

```
Add complex collision on the static meshes contained in the input array
by the actors contained in the input array
@param	SelectedActors			Array of actors to process.
@param	HullCount				Maximum number of convex pieces that will be created. Must be positive.
@param	MaxHullVerts			Maximum number of vertices allowed for any generated convex hull.
@param	HullPrecision			Number of voxels to use when generating collision. Must be positive.
@remark: Static meshes are not re-built after the new collision settings are set
Generates an array of unique static meshes from the input array either by a cast if
the UObject is a UStaticMesh or collecting the static meshes referred to if the UObject
is a AActor
Calls UEditorStaticMeshLibrary::SetConvexDecompositionCollisions on each static mesh of the resulting array.
Note that any simple collisions on each static mesh of the resulting array will be removed.
```

<a id="sym-190636"></a>

## UDataprepOperationsLibrary::SubstituteMaterial

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.h, строка 195 · prototype

```
void UDataprepOperationsLibrary::SubstituteMaterial(const TArray<UObject * > & SelectedObjects,const FString & MaterialSearch,EEditorScriptingStringMatchType StringMatch,UMaterialInterface * MaterialSubstitute)
```

[Разбор связанной реализации](symbols-0191.md#sym-190608)

Комментарий исходника

```
Replaces designated materials in all or specific content folders with specific ones
@param SelectedObjects: Objects to consider for the substitution
@param MaterialSearch: Name of the material(s) to search for. Wildcard is supported
@param StringMatch: Type of matching to perform with MaterialSearch string
@param MaterialSubstitute: Material to use for the substitution
@remark: A material override will be added to static mesh components if their attached
		static mesh uses the searched material but not themselves
```

<a id="sym-190637"></a>

## UDataprepOperationsLibrary::SubstituteMaterialsByTable

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.h, строка 204 · prototype

```
void UDataprepOperationsLibrary::SubstituteMaterialsByTable(const TArray<UObject * > & SelectedObjects,const UDataTable * DataTable)
```

[Разбор связанной реализации](symbols-0191.md#sym-190609)

Комментарий исходника

```
Replaces designated materials in all or specific content folders with requested ones
@param SelectedObjects: Objects to consider for the substitution
@param DataTable: Data table to use for the substitution
@remark: SubstituteMaterial is called for each entry of the input data table
```

<a id="sym-190638"></a>

## UDataprepOperationsLibrary::SetLODGroup

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.h, строка 212 · prototype

```
void UDataprepOperationsLibrary::SetLODGroup(const TArray<UObject * > & SelectedObjects,FName & LODGroupName,TArray<UObject * > & ModifiedObjects)
```

[Разбор связанной реализации](symbols-0191.md#sym-190613)

Комментарий исходника

```
Remove inputs content
@param Objects Objects to remove
@remark: Static meshes are not re-built after the new LOD groups are set
```

<a id="sym-190639"></a>

## UDataprepOperationsLibrary::SetMaterial

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.h, строка 220 · prototype

```
void UDataprepOperationsLibrary::SetMaterial(const TArray<UObject * > & SelectedObjects,UMaterialInterface * MaterialSubstitute)
```

[Разбор связанной реализации](symbols-0191.md#sym-190612)

Комментарий исходника

```
Set the material to all elements of a set of Static Meshes or Static Mesh Actors
@param SelectedObjects	Objects to set the input material on
@param MaterialInterface Material to use
```

<a id="sym-190640"></a>

## UDataprepOperationsLibrary::SetMobility

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.h, строка 229 · prototype

```
void UDataprepOperationsLibrary::SetMobility(const TArray<UObject * > & SelectedObjects,EComponentMobility::Type MobilityType)
```

[Разбор связанной реализации](symbols-0191.md#sym-190611)

Комментарий исходника

```
Set mobility on a set of static mesh actors
@param SelectedObjects Objects to set mobility on
@param MobilityType Type of mobility to set on selected mesh actors
@remark: Only objects of class AStaticMeshActor will be considered
```

<a id="sym-190641"></a>

## UDataprepOperationsLibrary::SetMesh

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.h, строка 237 · prototype

```
void UDataprepOperationsLibrary::SetMesh(const TArray<UObject * > & SelectedObjects,UStaticMesh * MeshSubstitute)
```

[Разбор связанной реализации](symbols-0191.md#sym-190614)

Комментарий исходника

```
Set the mesh to all elements of a set of Actors containing StaticMeshComponents
@param SelectedObjects	Objects to set the input mesh on
@param MeshSubstitute	Mesh to use
```

<a id="sym-190642"></a>

## UDataprepOperationsLibrary::SubstituteMesh

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.h, строка 247 · prototype

```
void UDataprepOperationsLibrary::SubstituteMesh(const TArray<UObject * > & SelectedObjects,const FString & MeshSearch,EEditorScriptingStringMatchType StringMatch,UStaticMesh * MeshSubstitute)
```

[Разбор связанной реализации](symbols-0191.md#sym-190615)

Комментарий исходника

```
Replaces designated meshes in all or specific content folders with specific ones
@param SelectedObjects:	Objects to consider for the substitution
@param MeshSearch:		Name of the mesh(es) to search for. Wildcard is supported
@param StringMatch:		Type of matching to perform with MeshSearch string
@param MeshSubstitute:	Mesh to use for the substitution
```

<a id="sym-190643"></a>

## UDataprepOperationsLibrary::SubstituteMeshesByTable

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.h, строка 256 · prototype

```
void UDataprepOperationsLibrary::SubstituteMeshesByTable(const TArray<UObject * > & SelectedObjects,const UDataTable * DataTable)
```

[Разбор связанной реализации](symbols-0191.md#sym-190616)

Комментарий исходника

```
Replaces designated meshes in all or specific content folders with requested ones
@param SelectedObjects:	Objects to consider for the substitution
@param DataTable:		Data table to use for the substitution
@remark: SubstituteMesh is called for each entry of the input data table
```

<a id="sym-190644"></a>

## UDataprepOperationsLibrary::AddTags

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.h, строка 264 · prototype

```
void UDataprepOperationsLibrary::AddTags(const TArray<UObject * > & SelectedObjects,const TArray<FName> & InTags)
```

[Разбор связанной реализации](symbols-0191.md#sym-190618)

Комментарий исходника

```
Add tags to a set of actors
@param SelectedObjects	Objects to add the tags to
@param Tags				Array of tags to add
```

<a id="sym-190645"></a>

## UDataprepOperationsLibrary::AddMetadata

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.h, строка 272 · prototype

```
void UDataprepOperationsLibrary::AddMetadata(const TArray<UObject * > & SelectedObjects,const TMap<FName,FString> & InMetadata)
```

[Разбор связанной реализации](symbols-0191.md#sym-190620)

Комментарий исходника

```
Adds metadata to selected objects that implement the UInterface_AssetUserData interface.
@param SelectedObjects:	Objects to consider
@param InMetadata:		The metadata to append
```

<a id="sym-190646"></a>

## UDataprepOperationsLibrary::ConsolidateObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.h, строка 279 · prototype

```
void UDataprepOperationsLibrary::ConsolidateObjects(const TArray<UObject * > & SelectedObjects)
```

[Разбор связанной реализации](symbols-0191.md#sym-190621)

Комментарий исходника

```
Replace all references to the assets in the array, except the first, with the first asset of the array.
@param SelectedObjects	Objects to consolidate
```

<a id="sym-190647"></a>

## UDataprepOperationsLibrary::RandomizeTransform

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.h, строка 289 · prototype

```
void UDataprepOperationsLibrary::RandomizeTransform(const TArray<UObject * > & SelectedObjects,ERandomizeTransformType TransformType,ERandomizeTransformReferenceFrame ReferenceFrame,const FVector & Min,const FVector & Max)
```

[Разбор связанной реализации](symbols-0191.md#sym-190624)

Комментарий исходника

```
Alters transform of selected objects by appling randomly generated offset to one of the transform components (rotation, scale or translation)
@param SelectedObjects:	Objects to consider
@param TransformType:	Selected transform component to randomize
@param Min:				Start of randomization range
@param Max:				End of randomization range
```

<a id="sym-190648"></a>

## UDataprepOperationsLibrary::FlipFaces

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.h, строка 296 · prototype

```
void UDataprepOperationsLibrary::FlipFaces(const TSet<UStaticMesh * > & StaticMeshes)
```

[Разбор связанной реализации](symbols-0191.md#sym-190625)

Комментарий исходника

```
Flip the faces of all elements of a set of Static Meshes or Static Mesh Actors
@param SelectedObjects	Objects to the flip the faces of
```

<a id="sym-190649"></a>

## UDataprepOperationsLibrary::SetSubOuputLevel

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.h, строка 305 · prototype

```
void UDataprepOperationsLibrary::SetSubOuputLevel(const TArray<UObject * > & SelectedObjects,const FString & SubLevelName)
```

[Разбор связанной реализации](symbols-0191.md#sym-190626)

Комментарий исходника

```
Add/Edit UDataprepConsumerUserData with the requested name for the sub-level
@param SelectedObjects:	Objects to consider
@param SubLevelName:	Name of the sub-level
@note - This operation only applies on actors
```

<a id="sym-190650"></a>

## UDataprepOperationsLibrary::SetSubOuputFolder

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.h, строка 314 · prototype

```
void UDataprepOperationsLibrary::SetSubOuputFolder(const TArray<UObject * > & SelectedObjects,const FString & SubFolderName)
```

[Разбор связанной реализации](symbols-0191.md#sym-190627)

Комментарий исходника

```
Add/Edit UDataprepConsumerUserData with the requested name for the sub-folder
@param SelectedObjects:	Objects to consider
@param SubFolderName:	Name of the sub-folder
@note - This operation only applies on assets
```

<a id="sym-190651"></a>

## UDataprepOperationsLibrary::AddToLayer

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.h, строка 323 · prototype

```
void UDataprepOperationsLibrary::AddToLayer(const TArray<UObject * > & SelectedObjects,const FName & LayerName)
```

[Разбор связанной реализации](symbols-0191.md#sym-190628)

Комментарий исходника

```
Add all Actors to a given layer.
@param SelectedObjects:	Objects to consider
@param LayerName:	Name of the sub-folder
@note - This operation only applies on assets
```

<a id="sym-190652"></a>

## UDataprepOperationsLibrary::SetCollisionComplexity

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.h, строка 332 · prototype

```
void UDataprepOperationsLibrary::SetCollisionComplexity(const TArray<UObject * > & InSelectedObjects,const ECollisionTraceFlag InCollisionTraceFlag,TArray<UObject * > & InModifiedObjects)
```

[Разбор связанной реализации](symbols-0191.md#sym-190629)

Комментарий исходника

```
Set collision complexity for selected meshes
@param	InSelectedObjects			Array of meshes to process.
@param	InCollisionTraceFlag		The new collision complexity.
@param	InModifiedObjects			List of modified meshes.
```

<a id="sym-190653"></a>

## UDataprepOperationsLibrary::ResizeTextures

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.h, строка 341 · prototype

```
void UDataprepOperationsLibrary::ResizeTextures(const TArray<UTexture2D * > & InTextures,int32 InMaxSize)
```

[Разбор связанной реализации](symbols-0191.md#sym-190630)

Комментарий исходника

```
Resize textures to max width/height and optionally ensure power of two size.
@param InTextures:	Textures to resize
@param InMaxSize:	Max allowed width or height
@note - This operation only applies on assets
```

<a id="sym-190654"></a>

## UDataprepOperationsLibrary::SetNaniteSettings

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.h, строка 352 · prototype

```
void UDataprepOperationsLibrary::SetNaniteSettings(const TArray<UObject * > & InSelectedObjects,bool bInEnabled,int32 InPositionPrecision,float InPercentTriangles,TArray<UObject * > & OutModifiedObjects)
```

[Разбор связанной реализации](symbols-0191.md#sym-190631)

Комментарий исходника

```
Set Nanite settings for selected meshes
@param	InSelectedObjects			Array of objects to process.
@param	bInEnabled					If true, Nanite data will be generated.
@param	InPositionPrecision			Step size is 2^(-PositionPrecision) cm. MIN_int32 is auto.
@param	InPercentTriangles			Percentage of triangles to keep from LOD0. 1.0 = no reduction, 0.0 = no triangles.
@param	OutModifiedObjects			List of modified objects the processed meshes will be added to
```

<a id="sym-190655"></a>

## UDataprepOperationsLibrary::SubstituteMaterial

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.h, строка 355 · prototype

```
void UDataprepOperationsLibrary::SubstituteMaterial(const TArray<UObject * > & SelectedObjects,const FString & MaterialSearch,EEditorScriptingStringMatchType StringMatch,const TArray<UMaterialInterface * > & MaterialList,UMaterialInterface * MaterialSubstitute)
```

[Разбор связанной реализации](symbols-0191.md#sym-190610)

<a id="sym-190656"></a>

## UDataprepOperationsLibrary::SubstituteMesh

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibrary.h, строка 356 · prototype

```
void UDataprepOperationsLibrary::SubstituteMesh(const TArray<UObject * > & SelectedObjects,const FString & MeshSearch,EEditorScriptingStringMatchType StringMatch,const TArray<UStaticMesh * > & MeshList,UStaticMesh * MeshSubstitute)
```

[Разбор связанной реализации](symbols-0191.md#sym-190617)

<a id="sym-190657"></a>

## DataprepOperationsLibraryUtil::GetSelectedMeshes

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibraryUtil.cpp, строка 15 · function

```
TSet<UStaticMesh * > DataprepOperationsLibraryUtil::GetSelectedMeshes(const TArray<AActor * > & SelectedActors)
```

AST · строки 15–35

```
17 Объявляет — TSet<UStaticMesh*> SelectedMeshes;
19 Перебор — for (AActor* Actor : SelectedActors)
21   Если (Actor)
23     Объявляет — TInlineComponentArray<UStaticMeshComponent*> StaticMeshComponents(Actor);
24     Перебор — for (UStaticMeshComponent* StaticMeshComponent : StaticMeshComponents)
26       Если (UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh())
28         Вызывает SelectedMeshes.Add( StaticMesh )
34 Возвращает SelectedMeshes
```

<a id="sym-190658"></a>

## DataprepOperationsLibraryUtil::GetSelectedMeshes

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibraryUtil.cpp, строка 37 · function

```
TSet<UStaticMesh * > DataprepOperationsLibraryUtil::GetSelectedMeshes(const TArray<UObject * > & SelectedObjects)
```

AST · строки 37–68

```
39 Объявляет — TSet<UStaticMesh*> SelectedMeshes;
41 Перебор — for (UObject* Object : SelectedObjects)
43   Если ( UStaticMesh* StaticMesh = Cast<UStaticMesh>(Object) )
45     Вызывает SelectedMeshes.Add( StaticMesh )
47   Иначе
47     Если ( Object->IsA(UStaticMeshComponent::StaticClass()) )
49       Если ((StaticMesh = Cast<UStaticMeshComponent>(Object)->GetStaticMesh()) != nullptr )
51         Вызывает SelectedMeshes.Add(StaticMesh)
54     Иначе
54       Если (AActor* Actor = Cast<AActor>(Object) )
56         Объявляет — TInlineComponentArray<UStaticMeshComponent*> StaticMeshComponents( Actor );
57         Перебор — for (UStaticMeshComponent* StaticMeshComponent : StaticMeshComponents)
59           Если ((StaticMesh = StaticMeshComponent->GetStaticMesh()) != nullptr)
61             Вызывает SelectedMeshes.Add( StaticMesh )
67 Возвращает SelectedMeshes
```

<a id="sym-190659"></a>

## DataprepOperationsLibraryUtil::GetUsedMaterials

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibraryUtil.cpp, строка 70 · function

```
TArray<UMaterialInterface * > DataprepOperationsLibraryUtil::GetUsedMaterials(const TArray<UObject * > & SelectedObjects)
```

AST · строки 70–112

```
72 Объявляет — TSet<UMaterialInterface*> MaterialSet;
74 Перебор — for (UObject* Object : SelectedObjects)
76   Если (AActor* Actor = Cast< AActor >(Object))
79     Объявляет — TInlineComponentArray<UMeshComponent*> MeshComponents(Actor);
80     Перебор — for (UMeshComponent* MeshComponent : MeshComponents)
82       Объявляет — int32 MaterialCount = FMath::Max( MeshComponent->GetNumOverrideMaterials(), MeshComponent->GetNumMaterials() );
84       Цикл — for (int32 Index = 0; Index < MaterialCount; ++Index)
86         Вызывает MaterialSet.Add(MeshComponent->GetMaterial(Index))
90   Иначе
90     Если (UStaticMesh* StaticMesh = Cast< UStaticMesh >(Object))
92       Цикл — for (int32 Index = 0; Index < StaticMesh->GetStaticMaterials().Num(); ++Index)
94         Вызывает MaterialSet.Add(StaticMesh->GetMaterial(Index))
97     Иначе
97       Если (UMeshComponent* MeshComponent = Cast< UMeshComponent >(Object))
99         Объявляет — int32 MaterialCount = FMath::Max( MeshComponent->GetNumOverrideMaterials(), MeshComponent->GetNumMaterials() );
101         Цикл — for (int32 Index = 0; Index < MaterialCount; ++Index)
103           Если (UMaterialInterface* Material = MeshComponent->GetMaterial(Index))
105             Вызывает MaterialSet.Add(Material)
111 Возвращает MaterialSet.Array()
```

<a id="sym-190660"></a>

## DataprepOperationsLibraryUtil::GetUsedMeshes

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibraryUtil.cpp, строка 114 · function

```
TArray<UStaticMesh * > DataprepOperationsLibraryUtil::GetUsedMeshes(const TArray<UObject * > & SelectedObjects)
```

AST · строки 114–135

```
116 Объявляет — TSet<UStaticMesh*> MeshesSet;
118 Перебор — for (UObject* Object : SelectedObjects)
120   Если (AActor* Actor = Cast< AActor >(Object))
123     Объявляет — TInlineComponentArray<UStaticMeshComponent*> MeshComponents(Actor);
124     Перебор — for (UStaticMeshComponent* MeshComponent : MeshComponents)
126       Если (MeshComponent && MeshComponent->GetStaticMesh())
128         Вызывает MeshesSet.Add( MeshComponent->GetStaticMesh() )
134 Возвращает MeshesSet.Array()
```

<a id="sym-190661"></a>

## DataprepOperationsLibraryUtil::FScopedStaticMeshEdit::FScopedStaticMeshEdit

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibraryUtil.cpp, строка 137 · function

```
DataprepOperationsLibraryUtil::FScopedStaticMeshEdit::FScopedStaticMeshEdit(UStaticMesh * InStaticMesh)
```

AST · строки 137–141

```
138 Инициализирует — : StaticMesh( InStaticMesh )
140 Записывает в BuildSettingsBackup значение PreventStaticMeshBuild( StaticMesh )
```

<a id="sym-190662"></a>

## DataprepOperationsLibraryUtil::FScopedStaticMeshEdit::~FScopedStaticMeshEdit

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibraryUtil.cpp, строка 143 · function

```
DataprepOperationsLibraryUtil::FScopedStaticMeshEdit::~FScopedStaticMeshEdit()
```

AST · строки 143–146

```
145 Вызывает RestoreStaticMeshBuild( StaticMesh, MoveTemp( BuildSettingsBackup ) )
```

<a id="sym-190663"></a>

## DataprepOperationsLibraryUtil::FScopedStaticMeshEdit::PreventStaticMeshBuild

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibraryUtil.cpp, строка 148 · function

```
TArray<FMeshBuildSettings> DataprepOperationsLibraryUtil::FScopedStaticMeshEdit::PreventStaticMeshBuild(UStaticMesh * StaticMesh)
```

AST · строки 148–172

```
150 Если ( !StaticMesh )
152   Возвращает {}
155 Объявляет — TArray< FMeshBuildSettings > BuildSettingsBackup;
157 Объявляет — int32 NumSourceModels = StaticMesh->GetNumSourceModels();
158 Цикл — for (int32 LodIndex = 0; LodIndex < NumSourceModels; LodIndex++)
160   Объявляет — FStaticMeshSourceModel& SourceModel = StaticMesh->GetSourceModel(LodIndex);
161   Вызывает BuildSettingsBackup.Add( SourceModel.BuildSettings )
164   Записывает в SourceModel.BuildSettings.bGenerateLightmapUVs значение false
165   Записывает в SourceModel.BuildSettings.bRecomputeNormals значение false
166   Записывает в SourceModel.BuildSettings.bRecomputeTangents значение false
167   Записывает в SourceModel.BuildSettings.bBuildReversedIndexBuffer значение false
168   Записывает в SourceModel.BuildSettings.bComputeWeightedNormals значение false
171 Возвращает BuildSettingsBackup
```

<a id="sym-190664"></a>

## DataprepOperationsLibraryUtil::FScopedStaticMeshEdit::RestoreStaticMeshBuild

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibraryUtil.cpp, строка 174 · function

```
void DataprepOperationsLibraryUtil::FScopedStaticMeshEdit::RestoreStaticMeshBuild(UStaticMesh * StaticMesh,const TArray<FMeshBuildSettings> & BuildSettingsBackup)
```

AST · строки 174–198

```
176 Если ( !StaticMesh )
178   Завершает вызов без значения
182 Цикл — for ( int32 LODIndex = 0; LODIndex < BuildSettingsBackup.Num() ; ++LODIndex )
185   Если (StaticMesh->IsSourceModelValid( LODIndex ))
187     Объявляет — const FMeshBuildSettings& CachedBuildSettings = BuildSettingsBackup[ LODIndex ];
188     Объявляет — FMeshBuildSettings& BuildSettings = StaticMesh->GetSourceModel(LODIndex).BuildSettings;
191     Записывает в BuildSettings.bGenerateLightmapUVs значение CachedBuildSettings.bGenerateLightmapUVs
192     Записывает в BuildSettings.bRecomputeNormals значение CachedBuildSettings.bRecomputeNormals
193     Записывает в BuildSettings.bRecomputeTangents значение CachedBuildSettings.bRecomputeTangents
194     Записывает в BuildSettings.bBuildReversedIndexBuffer значение CachedBuildSettings.bBuildReversedIndexBuffer
195     Записывает в BuildSettings.bComputeWeightedNormals значение CachedBuildSettings.bComputeWeightedNormals
```

<a id="sym-190665"></a>

## DataprepOperationsLibraryUtil::SetMaterial

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibraryUtil.cpp, строка 201 · function

```
void DataprepOperationsLibraryUtil::SetMaterial(UStaticMesh * StaticMesh,int32 MaterialIndex,UMaterialInterface * NewMaterial)
```

AST · строки 201–215

```
203 Если ( StaticMesh->GetStaticMaterials().IsValidIndex( MaterialIndex ) )
205   Объявляет — FStaticMaterial& StaticMaterial = StaticMesh->GetStaticMaterials()[ MaterialIndex ];
206   Записывает в StaticMaterial.MaterialInterface значение NewMaterial
207   Если ( NewMaterial != nullptr )
209     Если ( StaticMaterial.MaterialSlotName == NAME_None )
211       Записывает в StaticMaterial.MaterialSlotName значение NewMaterial->GetFName()
```

<a id="sym-190666"></a>

## DataprepOperationsLibraryUtil::FStaticMeshBuilder::FStaticMeshBuilder

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibraryUtil.cpp, строка 217 · function

```
DataprepOperationsLibraryUtil::FStaticMeshBuilder::FStaticMeshBuilder(const TSet<UStaticMesh * > & InStaticMeshes)
```

AST · строки 217–220

```
219 Записывает в StaticMeshes значение BuildStaticMeshes( InStaticMeshes )
```

<a id="sym-190667"></a>

## DataprepOperationsLibraryUtil::FStaticMeshBuilder::~FStaticMeshBuilder

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibraryUtil.cpp, строка 222 · function

```
DataprepOperationsLibraryUtil::FStaticMeshBuilder::~FStaticMeshBuilder()
```

AST · строки 222–232

```
225 Перебор — for(UStaticMesh* StaticMesh : StaticMeshes)
227   Если (StaticMesh)
229     Вызывает StaticMesh->SetRenderData(nullptr)
```

<a id="sym-190668"></a>

## DataprepOperationsLibraryUtil::BuildStaticMeshes

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibraryUtil.cpp, строка 234 · function

```
TArray<UStaticMesh * > DataprepOperationsLibraryUtil::BuildStaticMeshes(const TSet<UStaticMesh * > & StaticMeshes,bool bForceBuild)
```

AST · строки 234–335

```
236 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DataprepOperationsLibraryUtil::BuildStaticMeshes)
238 Объявляет — TArray<UStaticMesh*> BuiltMeshes;
239 Вызывает BuiltMeshes.Reserve( StaticMeshes.Num() )
241 Если (bForceBuild)
243   Вызывает BuiltMeshes.Append( StaticMeshes.Array() )
245 Иначе
247   Перебор — for(UStaticMesh* StaticMesh : StaticMeshes)
249     Если (StaticMesh && (!StaticMesh->GetRenderData() || !StaticMesh->GetRenderData()->IsInitialized()))
251       Вызывает BuiltMeshes.Add( StaticMesh )
256 Если (BuiltMeshes.Num() > 0)
259   Вызывает BuiltMeshes.Sort( [](const UStaticMesh& Lhs, const UStaticMesh& Rhs) { int32 LhsVerticesNum = Lhs.IsMeshDescriptionValid(0) ? Lhs.GetMeshDescription(0)->Vertices().Num() : 0; int32 RhsVerticesNum = Rhs.IsMeshDescriptionValid(0) ? Rhs.GetMeshDescription(0)->Vertices().Num() : 0; return LhsVerticesNum > RhsVerticesNum; } )
270   Объявляет — TArray< TArray<FMeshBuildSettings> > StaticMeshesSettings;
271   Вызывает StaticMeshesSettings.Reserve( BuiltMeshes.Num() )
273   Перебор — for (UStaticMesh* StaticMesh : BuiltMeshes)
275     Объявляет — int32 NumSourceModels = StaticMesh->GetNumSourceModels();
276     Объявляет — TArray<FMeshBuildSettings> BuildSettings;
277     Вызывает BuildSettings.Reserve(NumSourceModels)
279     Цикл — for(int32 Index = 0; Index < NumSourceModels; ++Index)
281       Объявляет — FStaticMeshSourceModel& SourceModel = StaticMesh->GetSourceModel(Index);
283       Вызывает BuildSettings.Add( SourceModel.BuildSettings )
285       Если (FMeshDescription* MeshDescription = StaticMesh->GetMeshDescription(Index))
287         Объявляет — FStaticMeshAttributes Attributes(*MeshDescription);
288         Если (SourceModel.BuildSettings.DstLightmapIndex != -1)
290           Объявляет — TVertexInstanceAttributesConstRef<FVector2f> VertexInstanceUVs = Attributes.GetVertexInstanceUVs();
291           Записывает в SourceModel.BuildSettings.bGenerateLightmapUVs значение VertexInstanceUVs.IsValid() && VertexInstanceUVs.GetNumChannels() > SourceModel.BuildSettings.DstLightmapIndex
293         Иначе
295           Записывает в SourceModel.BuildSettings.bGenerateLightmapUVs значение false
298         Записывает в SourceModel.BuildSettings.bRecomputeNormals значение !(Attributes.GetVertexInstanceNormals().IsValid() && Attributes.GetVertexInstanceNormals().GetNumChannels() > 0)
299         Записывает в SourceModel.BuildSettings.bRecomputeTangents значение false
304     Вызывает StaticMeshesSettings.Add(MoveTemp(BuildSettings))
308   Объявляет — ELogVerbosity::Type PrevLogStaticMeshVerbosity = LogStaticMesh.GetVerbosity();
309   Вызывает LogStaticMesh.SetVerbosity( ELogVerbosity::Error )
311   Вызывает UStaticMesh::BatchBuild(BuiltMeshes, true )
314   Вызывает LogStaticMesh.SetVerbosity( PrevLogStaticMeshVerbosity )
316   Цикл — for(int32 Index = 0; Index < BuiltMeshes.Num(); ++Index)
318     Объявляет — UStaticMesh* StaticMesh = BuiltMeshes[Index];
319     Объявляет — TArray<FMeshBuildSettings>& PrevBuildSettings = StaticMeshesSettings[Index];
321     Объявляет — int32 NumSourceModels = StaticMesh->GetNumSourceModels();
322     Цикл — for(int32 SourceModelIndex = 0; SourceModelIndex < NumSourceModels; ++SourceModelIndex)
324       Записывает в StaticMesh->GetSourceModel(SourceModelIndex).BuildSettings значение PrevBuildSettings[SourceModelIndex]
327     Перебор — for ( FStaticMeshLODResources& LODResources : StaticMesh->GetRenderData()->LODResources )
329       Записывает в LODResources.bHasColorVertexData значение true
334 Возвращает BuiltMeshes
```

<a id="sym-190669"></a>

## DataprepOperationsLibraryUtil::BuildStaticMeshes::__anon5af4662d0102

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepOperationsLibraryUtil.cpp, строка 261 · function

```
DataprepOperationsLibraryUtil::BuildStaticMeshes::__anon5af4662d0102(const UStaticMesh& Lhs, const UStaticMesh& Rhs)
```

Лямбда AST · строки 261–266

```
260 Захват лямбды — []
262 Объявляет — int32 LhsVerticesNum = Lhs.IsMeshDescriptionValid(0) ? Lhs.GetMeshDescription(0)->Vertices().Num() : 0;
263 Объявляет — int32 RhsVerticesNum = Rhs.IsMeshDescriptionValid(0) ? Rhs.GetMeshDescription(0)->Vertices().Num() : 0;
265 Возвращает LhsVerticesNum > RhsVerticesNum
```

<a id="sym-190670"></a>

## DataprepSelectionTransformsUtils::GetDataprepObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepSelectionTransforms.cpp, строка 18 · function

```
TSet<T * > DataprepSelectionTransformsUtils::GetDataprepObjects()
```

AST · строки 18–36

```
20 Объявляет — TSet<T*> Objects;
22 Цикл — for (TObjectIterator<T> It; It; ++It)
24   Если (const UPackage* Package = It->GetPackage())
26     Объявляет — const FString PackageName = Package->GetName();
28     Если (PackageName.StartsWith(DataprepCorePrivateUtils::GetRootPackagePath()))
30       Вызывает Objects.Add(*It)
35 Возвращает MoveTemp(Objects)
```

<a id="sym-190671"></a>

## UDataprepReferenceSelectionTransform::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepSelectionTransforms.cpp, строка 39 · function

```
void UDataprepReferenceSelectionTransform::OnExecution_Implementation(const TArray<UObject * > & InObjects,TArray<UObject * > & OutObjects)
```

AST · строки 39–161

```
41 Объявляет — TSet<UObject*> Assets;
43 Объявляет — TFunction<void(UMaterialInterface*)> AddMaterialReferenced = [&Assets](UMaterialInterface* InMaterial) { if (UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(InMaterial)) { if (MaterialInstance->Parent) { Assets.Add(MaterialInstance->Parent); } } // Collect textures TArray<UTexture*> Textures; InMaterial->GetUsedTextures(Textures); for (UTexture* Texture : Textures) { Assets.Add(Texture); } };
62 Объявляет — TFunction<void(UStaticMesh*)> AddMeshReferenced = [&Assets, &AddMaterialReferenced, this](UStaticMesh* InMesh) { for (FStaticMaterial& StaticMaterial : InMesh->GetStaticMaterials()) { if (UMaterialInterface* MaterialInterface = StaticMaterial.MaterialInterface) { Assets.Add(MaterialInterface); if (bAllowIndirectReferences) { AddMaterialReferenced(MaterialInterface); } } } };
78 Перебор — for (UObject* Object : InObjects)
80   Если (!ensure(Object) || !IsValid(Object))
82     Переходит к следующей итерации — continue;
85   Если (AActor* Actor = Cast< AActor >(Object))
87     Объявляет — TArray<UActorComponent*> Components = Actor->GetComponents().Array();
88     Вызывает Components.Append(Actor->GetInstanceComponents())
90     Перебор — for (UActorComponent* Component : Components)
92       Если (UStaticMeshComponent* MeshComponent = Cast<UStaticMeshComponent>(Component))
94         Если (UStaticMesh* StaticMesh = MeshComponent->GetStaticMesh())
96           Вызывает Assets.Add(StaticMesh)
98           Если (bAllowIndirectReferences)
100             Вызывает AddMeshReferenced(StaticMesh)
104         Перебор — for (UMaterialInterface* MaterialInterface : MeshComponent->OverrideMaterials)
106           Если (MaterialInterface != nullptr)
108             Вызывает Assets.Add(MaterialInterface)
110             Если (bAllowIndirectReferences)
112               Вызывает AddMaterialReferenced(MaterialInterface)
119   Иначе
119     Если (UStaticMeshComponent* MeshComponent = Cast< UStaticMeshComponent >(Object))
121       Если (UStaticMesh* StaticMesh = MeshComponent->GetStaticMesh())
123         Вызывает Assets.Add(StaticMesh)
125         Если (bAllowIndirectReferences)
127           Вызывает AddMeshReferenced(StaticMesh)
131       Перебор — for (UMaterialInterface* MaterialInterface : MeshComponent->OverrideMaterials)
133         Если (MaterialInterface != nullptr)
135           Вызывает Assets.Add(MaterialInterface)
137           Если (bAllowIndirectReferences)
139             Вызывает AddMaterialReferenced(MaterialInterface)
144     Иначе
144       Если (UStaticMesh* StaticMesh = Cast< UStaticMesh >(Object))
146         Вызывает AddMeshReferenced(StaticMesh)
149       Иначе
149         Если (UMaterialInterface* MaterialInterface = Cast< UMaterialInterface >(Object))
151           Вызывает AddMaterialReferenced(MaterialInterface)
154   Если (bOutputCanIncludeInput)
156     Вызывает Assets.Add(Object)
160 Вызывает OutObjects.Append(Assets.Array())
```

<a id="sym-190672"></a>

## UDataprepReferenceSelectionTransform::OnExecution_Implementation::__anon34a490ab0102

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepSelectionTransforms.cpp, строка 44 · function

```
UDataprepReferenceSelectionTransform::OnExecution_Implementation::__anon34a490ab0102(UMaterialInterface* InMaterial)
```

Лямбда AST · строки 44–60

```
43 Захват лямбды — [&Assets]
45 Если (UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(InMaterial))
47   Если (MaterialInstance->Parent)
49     Вызывает Assets.Add(MaterialInstance->Parent)
54 Объявляет — TArray<UTexture*> Textures;
55 Вызывает InMaterial->GetUsedTextures(Textures)
56 Перебор — for (UTexture* Texture : Textures)
58   Вызывает Assets.Add(Texture)
```

<a id="sym-190673"></a>

## UDataprepReferenceSelectionTransform::OnExecution_Implementation::__anon34a490ab0202

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepSelectionTransforms.cpp, строка 63 · function

```
UDataprepReferenceSelectionTransform::OnExecution_Implementation::__anon34a490ab0202(UStaticMesh* InMesh)
```

Лямбда AST · строки 63–76

```
62 Захват лямбды — [&Assets, &AddMaterialReferenced, this]
64 Перебор — for (FStaticMaterial& StaticMaterial : InMesh->GetStaticMaterials())
66   Если (UMaterialInterface* MaterialInterface = StaticMaterial.MaterialInterface)
68     Вызывает Assets.Add(MaterialInterface)
70     Если (bAllowIndirectReferences)
72       Вызывает AddMaterialReferenced(MaterialInterface)
```

<a id="sym-190674"></a>

## UDataprepReferencedSelectionTransform::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepSelectionTransforms.cpp, строка 163 · function

```
void UDataprepReferencedSelectionTransform::OnExecution_Implementation(const TArray<UObject * > & InObjects,TArray<UObject * > & OutObjects)
```

AST · строки 163–276

```
165 Объявляет — TSet<UObject*> Assets;
167 Объявляет — TFunction<bool(const UMaterialInterface*, const UTexture*)> DoesMaterialUseTexture = [](const UMaterialInterface* Material, const UTexture* CheckTexture) -> bool { TArray<UTexture*> Textures; Material->GetUsedTextures(Textures); for (int32 i = 0; i < Textures.Num(); i++) { if (Textures[i] == CheckTexture) { return true; } } return false; };
181 Объявляет — TSet<AActor*> Actors = DataprepSelectionTransformsUtils::GetDataprepObjects<AActor>();
182 Объявляет — TSet<UStaticMesh*> Meshes = DataprepSelectionTransformsUtils::GetDataprepObjects<UStaticMesh>();
183 Объявляет — TSet<UMaterialInterface*> Materials = DataprepSelectionTransformsUtils::GetDataprepObjects<UMaterialInterface>();
185 Перебор — for (UObject* Object : InObjects)
187   Если (!ensure(Object) || !IsValidChecked(Object))
189     Переходит к следующей итерации — continue;
192   Если (UStaticMesh* StaticMesh = Cast< UStaticMesh >(Object))
195     Перебор — for (AActor* Actor : Actors)
197       Объявляет — TInlineComponentArray<UStaticMeshComponent*> StaticMeshComponents(Actor);
198       Перебор — for (UStaticMeshComponent* StaticMeshComponent : StaticMeshComponents)
200         Объявляет — UStaticMesh* ActorMesh = StaticMeshComponent->GetStaticMesh();
201         Если (ActorMesh == StaticMesh)
203           Вызывает Assets.Add(Actor)
208   Иначе
208     Если (UMaterialInterface* MaterialInterface = Cast< UMaterialInterface >(Object))
211       Перебор — for (AActor* Actor : Actors)
213         Объявляет — TInlineComponentArray<UMeshComponent*> MeshComponents(Actor);
214         Перебор — for (UMeshComponent* MeshComponent : MeshComponents)
216           Перебор — for (UMaterialInterface* MeshComponentMaterialInterface : MeshComponent->OverrideMaterials)
218             Если (MeshComponentMaterialInterface == MaterialInterface)
220               Вызывает Assets.Add(Actor)
227       Перебор — for (UStaticMesh* Mesh : Meshes)
229         Перебор — for (FStaticMaterial& StaticMaterial : Mesh->GetStaticMaterials())
231           Объявляет — UMaterialInterface* StaticMaterialInterface = StaticMaterial.MaterialInterface;
232           Если (StaticMaterialInterface == MaterialInterface)
234             Вызывает Assets.Add(Mesh)
240       Если (UMaterial* Material = Cast<UMaterial>(MaterialInterface))
242         Перебор — for (UMaterialInterface* MatInterface : Materials)
244           Если (MatInterface->GetMaterial() == Material)
246             Вызывает Assets.Add(MatInterface)
251     Иначе
251       Если (UTexture* Texture = Cast< UTexture >(Object))
254         Перебор — for (UMaterialInterface* MatInterface : Materials)
256           Если (DoesMaterialUseTexture(MatInterface, Texture))
258             Если (UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(MatInterface))
260               Вызывает Assets.Add(MaterialInstance)
261               Если (MaterialInstance->Parent)
263                 Вызывает Assets.Add(MaterialInstance->Parent)
266             Иначе
266               Если (UMaterial* Material = Cast<UMaterial>(MatInterface))
268                 Вызывает Assets.Add(Material)
275 Вызывает OutObjects.Append(Assets.Array())
```

<a id="sym-190675"></a>

## UDataprepReferencedSelectionTransform::OnExecution_Implementation::__anon34a490ab0302

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepSelectionTransforms.cpp, строка 168 · function

```
bool UDataprepReferencedSelectionTransform::OnExecution_Implementation::__anon34a490ab0302(const UMaterialInterface* Material, const UTexture* CheckTexture)
```

Лямбда AST · строки 168–179

```
167 Захват лямбды — []
169 Объявляет — TArray<UTexture*> Textures;
170 Вызывает Material->GetUsedTextures(Textures)
171 Цикл — for (int32 i = 0; i < Textures.Num(); i++)
173   Если (Textures[i] == CheckTexture)
175     Возвращает true
178 Возвращает false
```

<a id="sym-190676"></a>

## UDataprepHierarchySelectionTransform::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepSelectionTransforms.cpp, строка 278 · function

```
void UDataprepHierarchySelectionTransform::OnExecution_Implementation(const TArray<UObject * > & InObjects,TArray<UObject * > & OutObjects)
```

AST · строки 278–354

```
280 Объявляет — TArray<UObject*> ObjectsToVisit;
282 Перебор — for (UObject* Object : InObjects)
284   Если (!ensure(Object) || !IsValid(Object))
286     Переходит к следующей итерации — continue;
289   Если (AActor* Actor = Cast< AActor >(Object))
291     Объявляет — TArray<AActor*> Children;
292     Вызывает Actor->GetAttachedActors( Children )
294     Вызывает ObjectsToVisit.Append( Children )
296   Иначе
296     Если (USceneComponent* SceneComponent = Cast< USceneComponent >(Object))
298       Вызывает ObjectsToVisit.Append( SceneComponent->GetAttachChildren() )
302 Объявляет — TSet<UObject*> NewSelection;
304 Цикл с условием — while ( ObjectsToVisit.Num() > 0)
306   Объявляет — UObject* VisitedObject = ObjectsToVisit.Pop();
308   Если (VisitedObject == nullptr)
310     Переходит к следующей итерации — continue;
313   Вызывает NewSelection.Add(VisitedObject)
315   Если (SelectionPolicy == EDataprepHierarchySelectionPolicy::AllDescendants)
318     Если (AActor* Actor = Cast< AActor >(VisitedObject))
320       Объявляет — TArray<AActor*> Children;
321       Вызывает Actor->GetAttachedActors( Children )
322       Вызывает ObjectsToVisit.Append( Children )
324     Иначе
324       Если (USceneComponent* SceneComponent = Cast< USceneComponent >(VisitedObject))
326         Вызывает ObjectsToVisit.Append( SceneComponent->GetAttachChildren() )
331 Вызывает OutObjects.Append(NewSelection.Array())
333 Если (bOutputCanIncludeInput)
335   Вызывает OutObjects.Reserve( OutObjects.Num() + InObjects.Num())
337   Перебор — for (UObject* Object : InObjects)
339     Если (!ensure(Object) || !IsValid(Object))
341       Переходит к следующей итерации — continue;
344     Если (AActor* Actor = Cast< AActor >(Object))
346       Вызывает OutObjects.Add(Object)
348     Иначе
348       Если (USceneComponent* SceneComponent = Cast< USceneComponent >(Object))
350         Вызывает OutObjects.Add(Object)
```

<a id="sym-190677"></a>

## UDataprepActorComponentsSelectionTransform::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepSelectionTransforms.cpp, строка 356 · function

```
void UDataprepActorComponentsSelectionTransform::OnExecution_Implementation(const TArray<UObject * > & InObjects,TArray<UObject * > & OutObjects)
```

AST · строки 356–385

```
358 Объявляет — TSet<UActorComponent*> NewSelection;
360 Перебор — for (UObject* Object : InObjects)
362   Если (!ensure(Object) || ! IsValidChecked(Object))
364     Переходит к следующей итерации — continue;
367   Если (AActor* Actor = Cast< AActor >(Object))
369     Объявляет — const TSet< UActorComponent* >& Components = Actor->GetComponents();
370     Перебор — for (UActorComponent* Comp : Components)
372       Вызывает NewSelection.Add( Comp )
375   Иначе
375     Если (UActorComponent* Component = Cast< UActorComponent >(Object))
377       Если (bOutputCanIncludeInput)
379         Вызывает NewSelection.Add( Component )
384 Вызывает OutObjects.Append( NewSelection.Array() )
```

<a id="sym-190678"></a>

## UDataprepOwningActorSelectionTransform::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepSelectionTransforms.cpp, строка 387 · function

```
void UDataprepOwningActorSelectionTransform::OnExecution_Implementation(const TArray<UObject * > & InObjects,TArray<UObject * > & OutObjects)
```

AST · строки 387–405

```
389 Объявляет — TSet<AActor*> NewSelection;
391 Перебор — for (UObject* Object : InObjects)
393   Если (!ensure(Object) || !IsValidChecked(Object))
395     Переходит к следующей итерации — continue;
398   Если (UActorComponent* Component = Cast< UActorComponent >(Object))
400     Вызывает NewSelection.Add( Component->GetOwner() )
404 Вызывает OutObjects.Append( NewSelection.Array() )
```

<a id="sym-190679"></a>

## UDataprepReferenceSelectionTransform::UDataprepReferenceSelectionTransform

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepSelectionTransforms.h, строка 25 · function

```
UDataprepReferenceSelectionTransform::UDataprepReferenceSelectionTransform()
```

AST · строки 25–27

```
26 Инициализирует — : bAllowIndirectReferences(false)
27 Пустое тело функции.
```

<a id="sym-190680"></a>

## UDataprepReferenceSelectionTransform::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepSelectionTransforms.h, строка 30 · prototype

```
void UDataprepReferenceSelectionTransform::OnExecution_Implementation(const TArray<UObject * > & InObjects,TArray<UObject * > & OutObjects)
```

[Разбор связанной реализации](symbols-0191.md#sym-190671)

<a id="sym-190681"></a>

## UDataprepReferencedSelectionTransform::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepSelectionTransforms.h, строка 42 · prototype

```
void UDataprepReferencedSelectionTransform::OnExecution_Implementation(const TArray<UObject * > & InObjects,TArray<UObject * > & OutObjects)
```

[Разбор связанной реализации](symbols-0191.md#sym-190674)

<a id="sym-190682"></a>

## UDataprepHierarchySelectionTransform::UDataprepHierarchySelectionTransform

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepSelectionTransforms.h, строка 50 · function

```
UDataprepHierarchySelectionTransform::UDataprepHierarchySelectionTransform()
```

AST · строки 50–52

```
51 Инициализирует — : SelectionPolicy(EDataprepHierarchySelectionPolicy::ImmediateChildren)
52 Пустое тело функции.
```

<a id="sym-190683"></a>

## UDataprepHierarchySelectionTransform::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepSelectionTransforms.h, строка 55 · prototype

```
void UDataprepHierarchySelectionTransform::OnExecution_Implementation(const TArray<UObject * > & InObjects,TArray<UObject * > & OutObjects)
```

[Разбор связанной реализации](symbols-0191.md#sym-190676)

<a id="sym-190684"></a>

## UDataprepActorComponentsSelectionTransform::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepSelectionTransforms.h, строка 67 · prototype

```
void UDataprepActorComponentsSelectionTransform::OnExecution_Implementation(const TArray<UObject * > & InObjects,TArray<UObject * > & OutObjects)
```

[Разбор связанной реализации](symbols-0191.md#sym-190677)

<a id="sym-190685"></a>

## UDataprepOwningActorSelectionTransform::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/DataprepSelectionTransforms.h, строка 76 · prototype

```
void UDataprepOwningActorSelectionTransform::OnExecution_Implementation(const TArray<UObject * > & InObjects,TArray<UObject * > & OutObjects)
```

[Разбор связанной реализации](symbols-0191.md#sym-190678)

<a id="sym-190686"></a>

## UDataprepIsClassOfFetcher::Fetch_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/Fetchers/DataprepBoolFetcherLibrary.cpp, строка 12 · function

```
bool UDataprepIsClassOfFetcher::Fetch_Implementation(const UObject * Object,bool & bOutFetchSucceded) const
```

AST · строки 12–29

```
14 Если ( Object )
16   Записывает в bOutFetchSucceded значение true
17   Если ( bShouldIncludeChildClass )
19     Возвращает Object->GetClass()->IsChildOf( Class )
21   Иначе
23     Возвращает Object->GetClass() == Class.Get()
27 Записывает в bOutFetchSucceded значение false
28 Возвращает false
```

<a id="sym-190687"></a>

## UDataprepIsClassOfFetcher::IsThreadSafe

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/Fetchers/DataprepBoolFetcherLibrary.cpp, строка 31 · function

```
bool UDataprepIsClassOfFetcher::IsThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–34

```
33 Возвращает true
```

<a id="sym-190688"></a>

## UDataprepIsClassOfFetcher::GetAdditionalKeyword_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/Fetchers/DataprepBoolFetcherLibrary.cpp, строка 36 · function

```
FText UDataprepIsClassOfFetcher::GetAdditionalKeyword_Implementation() const
```

AST · строки 36–39

```
38 Возвращает AdditionalKeyword
```

<a id="sym-190689"></a>

## UDataprepIsClassOfFetcher::GetNodeDisplayFetcherName_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/Fetchers/DataprepBoolFetcherLibrary.cpp, строка 41 · function

```
FText UDataprepIsClassOfFetcher::GetNodeDisplayFetcherName_Implementation() const
```

Возвращает результат LOCTEXT с аргументами "ClassFilterTitle", "Class". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает LOCTEXT("ClassFilterTitle", "Class")
```

<a id="sym-190690"></a>

## UDataprepFloatBoundingVolumeFetcher::Fetch_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/Fetchers/DataprepFloatFetcherLibrary.cpp, строка 12 · function

```
float UDataprepFloatBoundingVolumeFetcher::Fetch_Implementation(const UObject * Object,bool & bOutFetchSucceded) const
```

AST · строки 12–53

```
14 Если ( IsValid(Object) )
16   Объявляет — TOptional<float> Volume;
17   Если ( const AActor* Actor = Cast<const AActor>( Object ) )
19     Объявляет — const FBox ActorBox = Actor->GetComponentsBoundingBox();
20     Если ( ActorBox.IsValid )
22       Записывает в Volume значение ActorBox.GetVolume()
25   Иначе
25     Если ( const UStaticMesh* StaticMesh = Cast<const UStaticMesh>( Object ) )
27       Объявляет — const FBox MeshBox = StaticMesh->GetBoundingBox();
29       Если (MeshBox.IsValid)
31         Записывает в Volume значение MeshBox.GetVolume()
34     Иначе
34       Если ( const UPrimitiveComponent* PrimComp = Cast<const UPrimitiveComponent>( Object ) )
36         Объявляет — const FBox CompBounds = PrimComp->CalcBounds(PrimComp->GetComponentToWorld()).GetBox();
38         Если (CompBounds.IsValid)
40           Записывает в Volume значение CompBounds.GetVolume()
44   Если ( Volume.IsSet() )
46     Записывает в bOutFetchSucceded значение true
47     Возвращает Volume.GetValue()
51 Записывает в bOutFetchSucceded значение false
52 Возвращает {}
```

<a id="sym-190691"></a>

## UDataprepFloatBoundingVolumeFetcher::IsThreadSafe

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/Fetchers/DataprepFloatFetcherLibrary.cpp, строка 55 · function

```
bool UDataprepFloatBoundingVolumeFetcher::IsThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–58

```
57 Возвращает true
```

<a id="sym-190692"></a>

## UDataprepFloatBoundingVolumeFetcher::GetNodeDisplayFetcherName_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/Fetchers/DataprepFloatFetcherLibrary.cpp, строка 60 · function

```
FText UDataprepFloatBoundingVolumeFetcher::GetNodeDisplayFetcherName_Implementation() const
```

Возвращает результат LOCTEXT с аргументами "BoundingVolumeFilterTitle", "Bounding Volume". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает LOCTEXT("BoundingVolumeFilterTitle", "Bounding Volume")
```

<a id="sym-190693"></a>

## UDataprepTriangleCountFetcher::Fetch_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/Fetchers/DataprepIntegerFetcherLibrary.cpp, строка 13 · function

```
int32 UDataprepTriangleCountFetcher::Fetch_Implementation(const UObject * Object,bool & bOutFetchSucceded) const
```

AST · строки 13–65

```
15 Записывает в bOutFetchSucceded значение false
17 Если ( IsValid(Object) )
19   Объявляет — auto GetStaticMeshTriangleCount = [](const UStaticMesh* StaticMesh) -> int { if ( !StaticMesh ) { return 0; } check( StaticMesh->GetRenderData() ); return StaticMesh->GetRenderData()->LODResources[0].GetNumTriangles(); };
31   Объявляет — int TriangleCount = 0;
33   Если ( const AActor* Actor = Cast<const AActor>( Object ) )
35     Перебор — for ( const UActorComponent* ActorComponent : Actor->GetComponents() )
37       Если ( const UPrimitiveComponent* PrimComp = Cast<const UPrimitiveComponent>( ActorComponent ) )
39         Если ( const UStaticMeshComponent* StaticMeshComponent = Cast<const UStaticMeshComponent>( ActorComponent ) )
41           Обновляет TriangleCount операцией += с GetStaticMeshTriangleCount( StaticMeshComponent->GetStaticMesh() )
42           Записывает в bOutFetchSucceded значение true
47   Иначе
47     Если ( const UStaticMeshComponent* StaticMeshComponent = Cast<const UStaticMeshComponent>( Object ) )
49       Если ( const UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh() )
51         Записывает в TriangleCount значение GetStaticMeshTriangleCount( StaticMesh )
52         Записывает в bOutFetchSucceded значение true
55     Иначе
55       Если ( const UStaticMesh* StaticMesh = Cast<const UStaticMesh>( Object ) )
57         Записывает в TriangleCount значение GetStaticMeshTriangleCount( StaticMesh )
58         Записывает в bOutFetchSucceded значение true
61   Возвращает TriangleCount
64 Возвращает {}
```

<a id="sym-190694"></a>

## UDataprepTriangleCountFetcher::Fetch_Implementation::__anon8c8efefd0102

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/Fetchers/DataprepIntegerFetcherLibrary.cpp, строка 20 · function

```
int UDataprepTriangleCountFetcher::Fetch_Implementation::__anon8c8efefd0102(const UStaticMesh* StaticMesh)
```

Лямбда AST · строки 20–29

```
19 Захват лямбды — []
21 Если ( !StaticMesh )
23   Возвращает 0
26 Вызывает check( StaticMesh->GetRenderData() )
28 Возвращает StaticMesh->GetRenderData()->LODResources[0].GetNumTriangles()
```

<a id="sym-190695"></a>

## UDataprepTriangleCountFetcher::IsThreadSafe

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/Fetchers/DataprepIntegerFetcherLibrary.cpp, строка 67 · function

```
bool UDataprepTriangleCountFetcher::IsThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 67–70

```
69 Возвращает true
```

<a id="sym-190696"></a>

## UDataprepTriangleCountFetcher::GetNodeDisplayFetcherName_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/Fetchers/DataprepIntegerFetcherLibrary.cpp, строка 72 · function

```
FText UDataprepTriangleCountFetcher::GetNodeDisplayFetcherName_Implementation() const
```

Возвращает результат LOCTEXT с аргументами "TriangleCountFilterTitle", "Triangle Count". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает LOCTEXT("TriangleCountFilterTitle", "Triangle Count")
```

<a id="sym-190697"></a>

## UDataprepVertexCountFetcher::Fetch_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/Fetchers/DataprepIntegerFetcherLibrary.cpp, строка 79 · function

```
int32 UDataprepVertexCountFetcher::Fetch_Implementation(const UObject * Object,bool & bOutFetchSucceded) const
```

AST · строки 79–131

```
81 Записывает в bOutFetchSucceded значение false
83 Если ( IsValid(Object) )
85   Объявляет — auto GetStaticMeshVertexCount = []( const UStaticMesh* StaticMesh ) -> int { if ( !StaticMesh ) { return 0; } check( StaticMesh->GetRenderData()); return StaticMesh->GetRenderData()->LODResources[0].GetNumVertices(); };
97   Объявляет — int VertexCount = 0;
99   Если ( const AActor* Actor = Cast<const AActor>(Object) )
101     Перебор — for ( const UActorComponent* ActorComponent : Actor->GetComponents() )
103       Если ( const UPrimitiveComponent* PrimComp = Cast<const UPrimitiveComponent>(ActorComponent) )
105         Если ( const UStaticMeshComponent* StaticMeshComponent = Cast<const UStaticMeshComponent>(ActorComponent) )
107           Обновляет VertexCount операцией += с GetStaticMeshVertexCount( StaticMeshComponent->GetStaticMesh() )
108           Записывает в bOutFetchSucceded значение true
113   Иначе
113     Если ( const UStaticMeshComponent* StaticMeshComponent = Cast<const UStaticMeshComponent>( Object ) )
115       Если ( const UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh() )
117         Записывает в VertexCount значение GetStaticMeshVertexCount( StaticMesh )
118         Записывает в bOutFetchSucceded значение true
121     Иначе
121       Если ( const UStaticMesh* StaticMesh = Cast<const UStaticMesh>(Object) )
123         Записывает в VertexCount значение GetStaticMeshVertexCount(StaticMesh)
124         Записывает в bOutFetchSucceded значение true
127   Возвращает VertexCount
130 Возвращает {}
```

<a id="sym-190698"></a>

## UDataprepVertexCountFetcher::Fetch_Implementation::__anon8c8efefd0202

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/Fetchers/DataprepIntegerFetcherLibrary.cpp, строка 86 · function

```
int UDataprepVertexCountFetcher::Fetch_Implementation::__anon8c8efefd0202( const UStaticMesh* StaticMesh )
```

Лямбда AST · строки 86–95

```
85 Захват лямбды — []
87 Если ( !StaticMesh )
89   Возвращает 0
92 Вызывает check( StaticMesh->GetRenderData())
94 Возвращает StaticMesh->GetRenderData()->LODResources[0].GetNumVertices()
```

<a id="sym-190699"></a>

## UDataprepVertexCountFetcher::IsThreadSafe

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/Fetchers/DataprepIntegerFetcherLibrary.cpp, строка 133 · function

```
bool UDataprepVertexCountFetcher::IsThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 133–136

```
135 Возвращает true
```

<a id="sym-190700"></a>

## UDataprepVertexCountFetcher::GetNodeDisplayFetcherName_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/Fetchers/DataprepIntegerFetcherLibrary.cpp, строка 138 · function

```
FText UDataprepVertexCountFetcher::GetNodeDisplayFetcherName_Implementation() const
```

Возвращает результат LOCTEXT с аргументами "VertexCountFilterTitle", "Vertex Count". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает LOCTEXT("VertexCountFilterTitle", "Vertex Count")
```

<a id="sym-190701"></a>

## UDataprepStringObjectNameFetcher::Fetch_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/Fetchers/DataprepStringFetcherLibrary.cpp, строка 11 · function

```
FString UDataprepStringObjectNameFetcher::Fetch_Implementation(const UObject * Object,bool & bOutFetchSucceded) const
```

AST · строки 11–21

```
13 Если ( Object )
15   Записывает в bOutFetchSucceded значение true
16   Возвращает Object->GetName()
19 Записывает в bOutFetchSucceded значение false
20 Возвращает {}
```

<a id="sym-190702"></a>

## UDataprepStringObjectNameFetcher::IsThreadSafe

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/Fetchers/DataprepStringFetcherLibrary.cpp, строка 23 · function

```
bool UDataprepStringObjectNameFetcher::IsThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–26

```
25 Возвращает true
```

<a id="sym-190703"></a>

## UDataprepStringObjectNameFetcher::GetNodeDisplayFetcherName_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/Fetchers/DataprepStringFetcherLibrary.cpp, строка 28 · function

```
FText UDataprepStringObjectNameFetcher::GetNodeDisplayFetcherName_Implementation() const
```

Возвращает результат LOCTEXT с аргументами "ObjectNameFilterTitle", "Object Name". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("ObjectNameFilterTitle", "Object Name")
```

<a id="sym-190704"></a>

## UDataprepStringActorLabelFetcher::Fetch_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/Fetchers/DataprepStringFetcherLibrary.cpp, строка 35 · function

```
FString UDataprepStringActorLabelFetcher::Fetch_Implementation(const UObject * Object,bool & bOutFetchSucceded) const
```

AST · строки 35–45

```
37 Если ( const AActor* Actor = Cast<const AActor>( Object ) )
39   Записывает в bOutFetchSucceded значение true
40   Возвращает Actor->GetActorLabel()
43 Записывает в bOutFetchSucceded значение false
44 Возвращает {}
```

<a id="sym-190705"></a>

## UDataprepStringActorLabelFetcher::IsThreadSafe

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/Fetchers/DataprepStringFetcherLibrary.cpp, строка 47 · function

```
bool UDataprepStringActorLabelFetcher::IsThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–50

```
49 Возвращает true
```

<a id="sym-190706"></a>

## UDataprepStringActorLabelFetcher::GetNodeDisplayFetcherName_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/Fetchers/DataprepStringFetcherLibrary.cpp, строка 52 · function

```
FText UDataprepStringActorLabelFetcher::GetNodeDisplayFetcherName_Implementation() const
```

Возвращает результат LOCTEXT с аргументами "ActorLabelFilterTitle", "Actor Label". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает LOCTEXT("ActorLabelFilterTitle", "Actor Label")
```

<a id="sym-190707"></a>

## UDataprepStringActorTagsFetcher::Fetch_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/Fetchers/DataprepStringsArrayFetcherLibrary.cpp, строка 11 · function

```
TArray<FString> UDataprepStringActorTagsFetcher::Fetch_Implementation(const UObject * Object,bool & bOutFetchSucceded) const
```

AST · строки 11–38

```
13 Если (const AActor* Actor = Cast<const AActor>(Object))
15   Записывает в bOutFetchSucceded значение true
16   Объявляет — TArray<FString> Tags;
17   Вызывает Tags.Reserve(Actor->Tags.Num())
18   Цикл — for (int TagIndex = 0; TagIndex < Actor->Tags.Num(); ++TagIndex)
20     Вызывает Tags.Add(Actor->Tags[TagIndex].ToString())
22   Возвращает MoveTemp(Tags)
24 Иначе
24   Если (const UActorComponent* Component = Cast<const UActorComponent>(Object))
26     Записывает в bOutFetchSucceded значение true
27     Объявляет — TArray<FString> Tags;
28     Вызывает Tags.Reserve(Component->ComponentTags.Num())
29     Цикл — for (int TagIndex = 0; TagIndex < Component->ComponentTags.Num(); ++TagIndex)
31       Вызывает Tags.Add(Component->ComponentTags[TagIndex].ToString())
33     Возвращает MoveTemp(Tags)
36 Записывает в bOutFetchSucceded значение false
37 Возвращает {}
```

<a id="sym-190708"></a>

## UDataprepStringActorTagsFetcher::IsThreadSafe

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/Fetchers/DataprepStringsArrayFetcherLibrary.cpp, строка 40 · function

```
bool UDataprepStringActorTagsFetcher::IsThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–43

```
42 Возвращает true
```

<a id="sym-190709"></a>

## UDataprepStringActorTagsFetcher::GetNodeDisplayFetcherName_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/Fetchers/DataprepStringsArrayFetcherLibrary.cpp, строка 45 · function

```
FText UDataprepStringActorTagsFetcher::GetNodeDisplayFetcherName_Implementation() const
```

Возвращает результат LOCTEXT с аргументами "ActorTagsFilterTitle", "Tag". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает LOCTEXT("ActorTagsFilterTitle", "Tag")
```

<a id="sym-190710"></a>

## UDataprepStringActorLayersFetcher::Fetch_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/Fetchers/DataprepStringsArrayFetcherLibrary.cpp, строка 52 · function

```
TArray<FString> UDataprepStringActorLayersFetcher::Fetch_Implementation(const UObject * Object,bool & bOutFetchSucceded) const
```

AST · строки 52–69

```
54 Объявляет — const AActor* Actor = Cast<const AActor>(Object);
55 Если (Actor)
57   Записывает в bOutFetchSucceded значение true
58   Объявляет — TArray<FString> Layers;
59   Вызывает Layers.Reserve(Actor->Layers.Num())
60   Цикл — for (int LayerIndex = 0; LayerIndex < Actor->Layers.Num(); ++LayerIndex)
62     Вызывает Layers.Add(Actor->Layers[LayerIndex].ToString())
64   Возвращает MoveTemp(Layers)
67 Записывает в bOutFetchSucceded значение false
68 Возвращает {}
```

<a id="sym-190711"></a>

## UDataprepStringActorLayersFetcher::IsThreadSafe

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/Fetchers/DataprepStringsArrayFetcherLibrary.cpp, строка 71 · function

```
bool UDataprepStringActorLayersFetcher::IsThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–74

```
73 Возвращает true
```

<a id="sym-190712"></a>

## UDataprepStringActorLayersFetcher::GetNodeDisplayFetcherName_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Private/Fetchers/DataprepStringsArrayFetcherLibrary.cpp, строка 76 · function

```
FText UDataprepStringActorLayersFetcher::GetNodeDisplayFetcherName_Implementation() const
```

Возвращает результат LOCTEXT с аргументами "ActorLayersFilterTitle", "Layer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает LOCTEXT("ActorLayersFilterTitle", "Layer")
```

<a id="sym-190713"></a>

## DataprepOperationsLibraryUtil::FStaticMeshBuilder::FStaticMeshBuilder

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/DataprepOperationsLibraryUtil.h, строка 16 · prototype

```
DataprepOperationsLibraryUtil::FStaticMeshBuilder::FStaticMeshBuilder(const TSet<UStaticMesh * > & InStaticMeshes)
```

[Разбор связанной реализации](symbols-0191.md#sym-190666)

<a id="sym-190714"></a>

## DataprepOperationsLibraryUtil::FStaticMeshBuilder::~FStaticMeshBuilder

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/DataprepOperationsLibraryUtil.h, строка 17 · prototype

```
DataprepOperationsLibraryUtil::FStaticMeshBuilder::~FStaticMeshBuilder()
```

[Разбор связанной реализации](symbols-0191.md#sym-190667)

<a id="sym-190715"></a>

## DataprepOperationsLibraryUtil::FScopedStaticMeshEdit::FScopedStaticMeshEdit

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/DataprepOperationsLibraryUtil.h, строка 25 · prototype

```
DataprepOperationsLibraryUtil::FScopedStaticMeshEdit::FScopedStaticMeshEdit(UStaticMesh * InStaticMesh)
```

[Разбор связанной реализации](symbols-0191.md#sym-190661)

<a id="sym-190716"></a>

## DataprepOperationsLibraryUtil::FScopedStaticMeshEdit::FScopedStaticMeshEdit

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/DataprepOperationsLibraryUtil.h, строка 27 · prototype

```
DataprepOperationsLibraryUtil::FScopedStaticMeshEdit::FScopedStaticMeshEdit(const FScopedStaticMeshEdit & Other)
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-190717"></a>

## DataprepOperationsLibraryUtil::FScopedStaticMeshEdit::FScopedStaticMeshEdit

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/DataprepOperationsLibraryUtil.h, строка 28 · prototype

```
DataprepOperationsLibraryUtil::FScopedStaticMeshEdit::FScopedStaticMeshEdit(FScopedStaticMeshEdit && Other)
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-190718"></a>

## DataprepOperationsLibraryUtil::FScopedStaticMeshEdit::operator =

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/DataprepOperationsLibraryUtil.h, строка 30 · prototype

```
FScopedStaticMeshEdit & DataprepOperationsLibraryUtil::FScopedStaticMeshEdit::operator =(const FScopedStaticMeshEdit & Other)
```

Явное объявление · строки 30–30

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-190719"></a>

## DataprepOperationsLibraryUtil::FScopedStaticMeshEdit::operator =

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/DataprepOperationsLibraryUtil.h, строка 31 · prototype

```
FScopedStaticMeshEdit & DataprepOperationsLibraryUtil::FScopedStaticMeshEdit::operator =(FScopedStaticMeshEdit && Other)
```

Явное объявление · строки 31–31

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-190720"></a>

## DataprepOperationsLibraryUtil::FScopedStaticMeshEdit::~FScopedStaticMeshEdit

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/DataprepOperationsLibraryUtil.h, строка 33 · prototype

```
DataprepOperationsLibraryUtil::FScopedStaticMeshEdit::~FScopedStaticMeshEdit()
```

[Разбор связанной реализации](symbols-0191.md#sym-190662)

<a id="sym-190721"></a>

## DataprepOperationsLibraryUtil::FScopedStaticMeshEdit::PreventStaticMeshBuild

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/DataprepOperationsLibraryUtil.h, строка 36 · prototype

```
TArray<FMeshBuildSettings> DataprepOperationsLibraryUtil::FScopedStaticMeshEdit::PreventStaticMeshBuild(UStaticMesh * StaticMesh)
```

[Разбор связанной реализации](symbols-0191.md#sym-190663)

<a id="sym-190722"></a>

## DataprepOperationsLibraryUtil::FScopedStaticMeshEdit::RestoreStaticMeshBuild

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/DataprepOperationsLibraryUtil.h, строка 38 · prototype

```
void DataprepOperationsLibraryUtil::FScopedStaticMeshEdit::RestoreStaticMeshBuild(UStaticMesh * StaticMesh,const TArray<FMeshBuildSettings> & BuildSettingsBackup)
```

[Разбор связанной реализации](symbols-0191.md#sym-190664)

<a id="sym-190723"></a>

## DataprepOperationsLibraryUtil::BuildStaticMeshes

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/DataprepOperationsLibraryUtil.h, строка 51 · prototype

```
TArray<UStaticMesh * > DataprepOperationsLibraryUtil::BuildStaticMeshes(const TSet<UStaticMesh * > & StaticMeshes,bool bForceBuild=false)
```

[Разбор связанной реализации](symbols-0191.md#sym-190668)

Комментарий исходника

```
Builds render data of a set of static meshes.
@param StaticMeshes	Set of static meshes to build if render data is missing or a forced build is required
@param bForceBuild	Indicates if all static meshes should be built or only the incomplete ones
@returns the array of static meshes which have actually been built
```

<a id="sym-190724"></a>

## DataprepOperationsLibraryUtil::GetSelectedMeshes

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/DataprepOperationsLibraryUtil.h, строка 58 · prototype

```
TSet<UStaticMesh * > DataprepOperationsLibraryUtil::GetSelectedMeshes(const TArray<UObject * > & SelectedObjects)
```

[Разбор связанной реализации](symbols-0191.md#sym-190658)

Комментарий исходника

```
Find the set of static meshes in or referenced by a given array of objects.
@param SelectedObjects	Array of UObjects to go through
@returns a set of static meshes
```

<a id="sym-190725"></a>

## DataprepOperationsLibraryUtil::GetUsedMaterials

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/DataprepOperationsLibraryUtil.h, строка 65 · prototype

```
TArray<UMaterialInterface * > DataprepOperationsLibraryUtil::GetUsedMaterials(const TArray<UObject * > & SelectedObjects)
```

[Разбор связанной реализации](symbols-0191.md#sym-190659)

Комментарий исходника

```
Find the materials used by a set of objects.
@param SelectedObjects	Array of UObjects to go through
@returns array of materials
```

<a id="sym-190726"></a>

## DataprepOperationsLibraryUtil::GetUsedMeshes

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/DataprepOperationsLibraryUtil.h, строка 72 · prototype

```
TArray<UStaticMesh * > DataprepOperationsLibraryUtil::GetUsedMeshes(const TArray<UObject * > & SelectedObjects)
```

[Разбор связанной реализации](symbols-0191.md#sym-190660)

Комментарий исходника

```
Find the meshes referenced by a set of actors.
@param SelectedObjects	Array of UObjects to go through
@returns array of static meshes used by the actors. Meshes in the result array are unique
```

<a id="sym-190727"></a>

## DataprepOperationsLibraryUtil::SetMaterial

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/DataprepOperationsLibraryUtil.h, строка 77 · prototype

```
void DataprepOperationsLibraryUtil::SetMaterial(UStaticMesh * StaticMesh,int32 MaterialIndex,UMaterialInterface * NewMaterial)
```

[Разбор связанной реализации](symbols-0191.md#sym-190665)

Комментарий исходника

```
Customized version of UStaticMesh::SetMaterial avoiding the triggering of UStaticMesh::Build and its side-effects
```

<a id="sym-190728"></a>

## UDataprepIsClassOfFetcher::Fetch_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/Fetchers/DataprepBoolFetcherLibrary.h, строка 19 · prototype

```
bool UDataprepIsClassOfFetcher::Fetch_Implementation(const UObject * Object,bool & bOutFetchSucceded) const
```

[Разбор связанной реализации](symbols-0191.md#sym-190686)

Комментарий исходника

```
~ UDataprepBoolFetcher interface
```

<a id="sym-190729"></a>

## UDataprepIsClassOfFetcher::IsThreadSafe

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/Fetchers/DataprepBoolFetcherLibrary.h, строка 23 · prototype

```
bool UDataprepIsClassOfFetcher::IsThreadSafe() const
```

[Разбор связанной реализации](symbols-0191.md#sym-190687)

Комментарий исходника

```
~ UDataprepFetcher interface
```

<a id="sym-190730"></a>

## UDataprepIsClassOfFetcher::GetAdditionalKeyword_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/Fetchers/DataprepBoolFetcherLibrary.h, строка 24 · prototype

```
FText UDataprepIsClassOfFetcher::GetAdditionalKeyword_Implementation() const
```

[Разбор связанной реализации](symbols-0191.md#sym-190688)

<a id="sym-190731"></a>

## UDataprepIsClassOfFetcher::GetNodeDisplayFetcherName_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/Fetchers/DataprepBoolFetcherLibrary.h, строка 25 · prototype

```
FText UDataprepIsClassOfFetcher::GetNodeDisplayFetcherName_Implementation() const
```

[Разбор связанной реализации](symbols-0191.md#sym-190689)

<a id="sym-190732"></a>

## UDataprepFloatBoundingVolumeFetcher::Fetch_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/Fetchers/DataprepFloatFetcherLibrary.h, строка 17 · prototype

```
float UDataprepFloatBoundingVolumeFetcher::Fetch_Implementation(const UObject * Object,bool & bOutFetchSucceded) const
```

[Разбор связанной реализации](symbols-0191.md#sym-190690)

Комментарий исходника

```
~ UDataprepFloatFetcher interface
```

<a id="sym-190733"></a>

## UDataprepFloatBoundingVolumeFetcher::IsThreadSafe

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/Fetchers/DataprepFloatFetcherLibrary.h, строка 21 · prototype

```
bool UDataprepFloatBoundingVolumeFetcher::IsThreadSafe() const
```

[Разбор связанной реализации](symbols-0191.md#sym-190691)

Комментарий исходника

```
~ UDataprepFetcher interface
```

<a id="sym-190734"></a>

## UDataprepFloatBoundingVolumeFetcher::GetNodeDisplayFetcherName_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/Fetchers/DataprepFloatFetcherLibrary.h, строка 22 · prototype

```
FText UDataprepFloatBoundingVolumeFetcher::GetNodeDisplayFetcherName_Implementation() const
```

[Разбор связанной реализации](symbols-0191.md#sym-190692)

<a id="sym-190735"></a>

## UDataprepTriangleCountFetcher::Fetch_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/Fetchers/DataprepIntegerFetcherLibrary.h, строка 17 · prototype

```
int32 UDataprepTriangleCountFetcher::Fetch_Implementation(const UObject * Object,bool & bOutFetchSucceded) const
```

[Разбор связанной реализации](symbols-0191.md#sym-190693)

Комментарий исходника

```
~ UDataprepIntegerFetcher interface
```

<a id="sym-190736"></a>

## UDataprepTriangleCountFetcher::IsThreadSafe

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/Fetchers/DataprepIntegerFetcherLibrary.h, строка 21 · prototype

```
bool UDataprepTriangleCountFetcher::IsThreadSafe() const
```

[Разбор связанной реализации](symbols-0191.md#sym-190695)

Комментарий исходника

```
~ UDataprepFetcher interface
```

<a id="sym-190737"></a>

## UDataprepTriangleCountFetcher::GetNodeDisplayFetcherName_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/Fetchers/DataprepIntegerFetcherLibrary.h, строка 22 · prototype

```
FText UDataprepTriangleCountFetcher::GetNodeDisplayFetcherName_Implementation() const
```

[Разбор связанной реализации](symbols-0191.md#sym-190696)

<a id="sym-190738"></a>

## UDataprepVertexCountFetcher::Fetch_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/Fetchers/DataprepIntegerFetcherLibrary.h, строка 32 · prototype

```
int32 UDataprepVertexCountFetcher::Fetch_Implementation(const UObject * Object,bool & bOutFetchSucceded) const
```

[Разбор связанной реализации](symbols-0191.md#sym-190697)

Комментарий исходника

```
~ UDataprepIntegerFetcher interface
```

<a id="sym-190739"></a>

## UDataprepVertexCountFetcher::IsThreadSafe

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/Fetchers/DataprepIntegerFetcherLibrary.h, строка 36 · prototype

```
bool UDataprepVertexCountFetcher::IsThreadSafe() const
```

[Разбор связанной реализации](symbols-0191.md#sym-190699)

Комментарий исходника

```
~ UDataprepFetcher interface
```

<a id="sym-190740"></a>

## UDataprepVertexCountFetcher::GetNodeDisplayFetcherName_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/Fetchers/DataprepIntegerFetcherLibrary.h, строка 37 · prototype

```
FText UDataprepVertexCountFetcher::GetNodeDisplayFetcherName_Implementation() const
```

[Разбор связанной реализации](symbols-0191.md#sym-190700)

<a id="sym-190741"></a>

## UDataprepStringObjectNameFetcher::Fetch_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/Fetchers/DataprepStringFetcherLibrary.h, строка 17 · prototype

```
FString UDataprepStringObjectNameFetcher::Fetch_Implementation(const UObject * Object,bool & bOutFetchSucceded) const
```

[Разбор связанной реализации](symbols-0191.md#sym-190701)

Комментарий исходника

```
~ UDataprepStringFetcher interface
```

<a id="sym-190742"></a>

## UDataprepStringObjectNameFetcher::IsThreadSafe

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/Fetchers/DataprepStringFetcherLibrary.h, строка 21 · prototype

```
bool UDataprepStringObjectNameFetcher::IsThreadSafe() const
```

[Разбор связанной реализации](symbols-0191.md#sym-190702)

Комментарий исходника

```
~ UDataprepFetcher interface
```

<a id="sym-190743"></a>

## UDataprepStringObjectNameFetcher::GetNodeDisplayFetcherName_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/Fetchers/DataprepStringFetcherLibrary.h, строка 22 · prototype

```
FText UDataprepStringObjectNameFetcher::GetNodeDisplayFetcherName_Implementation() const
```

[Разбор связанной реализации](symbols-0191.md#sym-190703)

<a id="sym-190744"></a>

## UDataprepStringActorLabelFetcher::Fetch_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/Fetchers/DataprepStringFetcherLibrary.h, строка 33 · prototype

```
FString UDataprepStringActorLabelFetcher::Fetch_Implementation(const UObject * Object,bool & bOutFetchSucceded) const
```

[Разбор связанной реализации](symbols-0191.md#sym-190704)

Комментарий исходника

```
~ UDataprepStringFetcher interface
```

<a id="sym-190745"></a>

## UDataprepStringActorLabelFetcher::IsThreadSafe

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/Fetchers/DataprepStringFetcherLibrary.h, строка 37 · prototype

```
bool UDataprepStringActorLabelFetcher::IsThreadSafe() const
```

[Разбор связанной реализации](symbols-0191.md#sym-190705)

Комментарий исходника

```
~ UDataprepFetcher interface
```

<a id="sym-190746"></a>

## UDataprepStringActorLabelFetcher::GetNodeDisplayFetcherName_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/Fetchers/DataprepStringFetcherLibrary.h, строка 38 · prototype

```
FText UDataprepStringActorLabelFetcher::GetNodeDisplayFetcherName_Implementation() const
```

[Разбор связанной реализации](symbols-0191.md#sym-190706)

<a id="sym-190747"></a>

## UDataprepStringActorTagsFetcher::Fetch_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/Fetchers/DataprepStringsArrayFetcherLibrary.h, строка 18 · prototype

```
TArray<FString> UDataprepStringActorTagsFetcher::Fetch_Implementation(const UObject * Object,bool & bOutFetchSucceded) const
```

[Разбор связанной реализации](symbols-0191.md#sym-190707)

Комментарий исходника

```
~ UDataprepStringsArrayFetcher interface
```

<a id="sym-190748"></a>

## UDataprepStringActorTagsFetcher::IsThreadSafe

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/Fetchers/DataprepStringsArrayFetcherLibrary.h, строка 22 · prototype

```
bool UDataprepStringActorTagsFetcher::IsThreadSafe() const
```

[Разбор связанной реализации](symbols-0191.md#sym-190708)

Комментарий исходника

```
~ UDataprepFetcher interface
```

<a id="sym-190749"></a>

## UDataprepStringActorTagsFetcher::GetNodeDisplayFetcherName_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/Fetchers/DataprepStringsArrayFetcherLibrary.h, строка 23 · prototype

```
FText UDataprepStringActorTagsFetcher::GetNodeDisplayFetcherName_Implementation() const
```

[Разбор связанной реализации](symbols-0191.md#sym-190709)

<a id="sym-190750"></a>

## UDataprepStringActorLayersFetcher::Fetch_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/Fetchers/DataprepStringsArrayFetcherLibrary.h, строка 34 · prototype

```
TArray<FString> UDataprepStringActorLayersFetcher::Fetch_Implementation(const UObject * Object,bool & bOutFetchSucceded) const
```

[Разбор связанной реализации](symbols-0191.md#sym-190710)

Комментарий исходника

```
~ UDataprepStringsArrayFetcher interface
```

<a id="sym-190751"></a>

## UDataprepStringActorLayersFetcher::IsThreadSafe

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/Fetchers/DataprepStringsArrayFetcherLibrary.h, строка 38 · prototype

```
bool UDataprepStringActorLayersFetcher::IsThreadSafe() const
```

[Разбор связанной реализации](symbols-0191.md#sym-190711)

Комментарий исходника

```
~ UDataprepFetcher interface
```

<a id="sym-190752"></a>

## UDataprepStringActorLayersFetcher::GetNodeDisplayFetcherName_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepLibraries/Public/Fetchers/DataprepStringsArrayFetcherLibrary.h, строка 39 · prototype

```
FText UDataprepStringActorLayersFetcher::GetNodeDisplayFetcherName_Implementation() const
```

[Разбор связанной реализации](symbols-0191.md#sym-190712)

<a id="sym-190753"></a>

## UDatasmithC4DImportOptions::UDatasmithC4DImportOptions

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImportOptions.cpp, строка 11 · function

```
UDatasmithC4DImportOptions::UDatasmithC4DImportOptions(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–21

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в bImportEmptyMesh значение false
15 Записывает в bOptimizeEmptySingleChildActors значение false
16 Записывает в bAlwaysGenerateNormals значение false
17 Записывает в ScaleVertices значение 1.0
18 Ветка препроцессора — #if WITH_EDITOR
19   Записывает в bExportToUDatasmith значение false
```

<a id="sym-190754"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 48 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDatasmithC4DImport,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-190755"></a>

## FDatasmithC4DImporter::FDatasmithC4DImporter

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 59 · function

```
FDatasmithC4DImporter::FDatasmithC4DImporter(TSharedRef<IDatasmithScene> & OutScene,FDatasmithC4DImportOptions & InOptions)
```

AST · строки 59–63

```
60 Инициализирует — : Options(InOptions) , DatasmithScene(OutScene)
62 Пустое тело функции.
```

<a id="sym-190756"></a>

## FDatasmithC4DImporter::~FDatasmithC4DImporter

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 65 · function

```
FDatasmithC4DImporter::~FDatasmithC4DImporter()
```

AST · строки 65–74

```
67 Объявляет — using namespace cineware;
69 Если (C4dDocument != nullptr)
71   Вызывает DeleteObj(C4dDocument)
72   Записывает в C4dDocument значение nullptr
```

<a id="sym-190757"></a>

## FDatasmithC4DImporter::SetImportOptions

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 76 · function

```
void FDatasmithC4DImporter::SetImportOptions(FDatasmithC4DImportOptions & InOptions)
```

Выполняет присваивание Options из InOptions. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–79

```
78 Записывает в Options значение InOptions
```

<a id="sym-190758"></a>

## __anon48acad5b0111::ComputePolygonDataHash

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 83 · function

```
FMD5Hash __anon48acad5b0111::ComputePolygonDataHash(cineware::PolygonObject * PolyObject)
```

AST · строки 83–145

```
85 Объявляет — cineware::Int32 PointCount = PolyObject->GetPointCount();
86 Объявляет — cineware::Int32 PolygonCount = PolyObject->GetPolygonCount();
87 Объявляет — const cineware::Vector* Points = PolyObject->GetPointR();
88 Объявляет — const cineware::CPolygon* Polygons = PolyObject->GetPolygonR();
89 Объявляет — cineware::Vector32* Normals = PolyObject->CreatePhongNormals();
90 Объявляет — cineware::GeData Data;
92 Объявляет — FMD5 MD5;
93 Вызывает MD5.Update(reinterpret_cast<const uint8*>(Points), sizeof(cineware::Vector)*PointCount)
94 Вызывает MD5.Update(reinterpret_cast<const uint8*>(Polygons), sizeof(cineware::CPolygon)*PolygonCount)
95 Если (Normals)
97   Вызывает MD5.Update(reinterpret_cast<const uint8*>(Normals), sizeof(cineware::Vector32)*PointCount)
98   Вызывает cineware::DeleteMem(Normals)
102 Цикл — for (cineware::BaseTag* Tag = PolyObject->GetFirstTag(); Tag; Tag = Tag->GetNext())
104   Объявляет — cineware::Int32 TagType = Tag->GetType();
105   Если (TagType == Tuvw)
107     Объявляет — cineware::ConstUVWHandle UVWHandle = static_cast<cineware::UVWTag*>(Tag)->GetDataAddressR();
108     Цикл — for (int32 PolygonIndex = 0; PolygonIndex < PolygonCount; ++PolygonIndex)
110       Объявляет — cineware::UVWStruct UVWStruct;
111       Вызывает cineware::UVWTag::Get(UVWHandle, PolygonIndex, UVWStruct)
112       Вызывает MD5.Update(reinterpret_cast<const uint8*>(&UVWStruct), sizeof(cineware::UVWStruct))
115   Иначе
115     Если (TagType == Tpolygonselection)
117       Объявляет — cineware::SelectionTag* SelectionTag = static_cast<cineware::SelectionTag*>(Tag);
118       Объявляет — cineware::BaseSelect* BaseSelect = SelectionTag->GetBaseSelect();
120       Объявляет — FString SelectionName = MelangeGetString(SelectionTag, cineware::POLYGONSELECTIONTAG_NAME);
121       Объявляет — uint32 NameHash = GetTypeHash(SelectionName);
122       Вызывает MD5.Update(reinterpret_cast<const uint8*>(&NameHash), sizeof(NameHash))
124       Объявляет — TArray<cineware::Int32> PolygonSelections;
125       Вызывает PolygonSelections.Reserve(BaseSelect->GetCount())
127       Объявляет — cineware::Int32 Segment = 0;
128       Объявляет — cineware::Int32 RangeStart = 0;
129       Объявляет — cineware::Int32 RangeEnd = 0;
130       Объявляет — cineware::Int32 Selection = 0;
131       Цикл с условием — while (BaseSelect->GetRange(Segment++, &RangeStart, &RangeEnd))
133         Цикл — for (Selection = RangeStart; Selection <= RangeEnd; ++Selection)
135           Вызывает PolygonSelections.Add(Selection)
138       Вызывает MD5.Update(reinterpret_cast<const uint8*>(PolygonSelections.GetData()), PolygonSelections.Num() * sizeof(cineware::Int32))
142 Объявляет — FMD5Hash Result;
143 Вызывает Result.Set(MD5)
144 Возвращает Result
```

<a id="sym-190759"></a>

## FCraneCameraAttributes::SetAttributeByID

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 169 · function

```
void FCraneCameraAttributes::SetAttributeByID(int32 AttributeID,double AttributeValue)
```

AST · строки 169–212

```
171 Выбор ветви — switch (AttributeID)
173   Ветка cineware::CRANECAMERA_BASE_HEIGHT
174     Записывает в BaseHeight значение (float)AttributeValue
175     Выходит из ближайшего цикла или switch — break;
176   Ветка cineware::CRANECAMERA_BASE_HEADING
177     Записывает в BaseHeading значение (float)FMath::RadiansToDegrees(AttributeValue)
178     Выходит из ближайшего цикла или switch — break;
179   Ветка cineware::CRANECAMERA_ARM_LENGTH
180     Записывает в ArmLength значение (float)AttributeValue
181     Выходит из ближайшего цикла или switch — break;
182   Ветка cineware::CRANECAMERA_ARM_PITCH
183     Записывает в ArmPitch значение (float)FMath::RadiansToDegrees(AttributeValue)
184     Выходит из ближайшего цикла или switch — break;
185   Ветка cineware::CRANECAMERA_HEAD_HEIGHT
186     Записывает в HeadHeight значение (float)AttributeValue
187     Выходит из ближайшего цикла или switch — break;
188   Ветка cineware::CRANECAMERA_HEAD_HEADING
189     Записывает в HeadHeading значение (float)FMath::RadiansToDegrees(AttributeValue)
190     Выходит из ближайшего цикла или switch — break;
191   Ветка cineware::CRANECAMERA_HEAD_WIDTH
192     Записывает в HeadWidth значение (float)AttributeValue
193     Выходит из ближайшего цикла или switch — break;
194   Ветка cineware::CRANECAMERA_CAM_PITCH
195     Записывает в CamPitch значение (float)FMath::RadiansToDegrees(AttributeValue)
196     Выходит из ближайшего цикла или switch — break;
197   Ветка cineware::CRANECAMERA_CAM_BANKING
198     Записывает в CamBanking значение (float)FMath::RadiansToDegrees(AttributeValue)
199     Выходит из ближайшего цикла или switch — break;
200   Ветка cineware::CRANECAMERA_CAM_OFFSET
201     Записывает в CamOffset значение (float)AttributeValue
202     Выходит из ближайшего цикла или switch — break;
203   Ветка cineware::CRANECAMERA_COMPENSATE_PITCH
204     Записывает в bCompensatePitch значение static_cast<bool>(AttributeValue)
205     Выходит из ближайшего цикла или switch — break;
206   Ветка cineware::CRANECAMERA_COMPENSATE_HEADING
207     Записывает в bCompensateHeading значение static_cast<bool>(AttributeValue)
208     Выходит из ближайшего цикла или switch — break;
209   Ветка default
210     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-190760"></a>

## ExtractCraneCameraAttributes

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 216 · function

```
TSharedRef<FCraneCameraAttributes> ExtractCraneCameraAttributes(cineware::BaseTag * CraneTag)
```

AST · строки 216–270

```
218 Объявляет — TSharedRef<FCraneCameraAttributes> Result = MakeShared<FCraneCameraAttributes>();
220 Объявляет — cineware::GeData Data;
221 Если (CraneTag->GetParameter(cineware::CRANECAMERA_BASE_HEIGHT, Data))
223   Вызывает Result->SetAttributeByID(cineware::CRANECAMERA_BASE_HEIGHT, Data.GetFloat())
225 Если (CraneTag->GetParameter(cineware::CRANECAMERA_BASE_HEADING, Data))
227   Вызывает Result->SetAttributeByID(cineware::CRANECAMERA_BASE_HEADING, Data.GetFloat())
229 Если (CraneTag->GetParameter(cineware::CRANECAMERA_ARM_LENGTH, Data))
231   Вызывает Result->SetAttributeByID(cineware::CRANECAMERA_ARM_LENGTH, Data.GetFloat())
233 Если (CraneTag->GetParameter(cineware::CRANECAMERA_ARM_PITCH, Data))
235   Вызывает Result->SetAttributeByID(cineware::CRANECAMERA_ARM_PITCH, Data.GetFloat())
237 Если (CraneTag->GetParameter(cineware::CRANECAMERA_HEAD_HEIGHT, Data))
239   Вызывает Result->SetAttributeByID(cineware::CRANECAMERA_HEAD_HEIGHT, Data.GetFloat())
241 Если (CraneTag->GetParameter(cineware::CRANECAMERA_HEAD_HEADING, Data))
243   Вызывает Result->SetAttributeByID(cineware::CRANECAMERA_HEAD_HEADING, Data.GetFloat())
245 Если (CraneTag->GetParameter(cineware::CRANECAMERA_HEAD_WIDTH, Data))
247   Вызывает Result->SetAttributeByID(cineware::CRANECAMERA_HEAD_WIDTH, Data.GetFloat())
249 Если (CraneTag->GetParameter(cineware::CRANECAMERA_CAM_PITCH, Data))
251   Вызывает Result->SetAttributeByID(cineware::CRANECAMERA_CAM_PITCH, Data.GetFloat())
253 Если (CraneTag->GetParameter(cineware::CRANECAMERA_CAM_BANKING, Data))
255   Вызывает Result->SetAttributeByID(cineware::CRANECAMERA_CAM_BANKING, Data.GetFloat())
257 Если (CraneTag->GetParameter(cineware::CRANECAMERA_CAM_OFFSET, Data))
259   Вызывает Result->SetAttributeByID(cineware::CRANECAMERA_CAM_OFFSET, Data.GetFloat())
261 Если (CraneTag->GetParameter(cineware::CRANECAMERA_COMPENSATE_PITCH, Data))
263   Вызывает Result->SetAttributeByID(cineware::CRANECAMERA_COMPENSATE_PITCH, Data.GetInt32())
265 Если (CraneTag->GetParameter(cineware::CRANECAMERA_COMPENSATE_HEADING, Data))
267   Вызывает Result->SetAttributeByID(cineware::CRANECAMERA_COMPENSATE_HEADING, Data.GetInt32())
269 Возвращает Result
```

<a id="sym-190761"></a>

## CalculateCraneCameraTransform

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 274 · function

```
FTransform CalculateCraneCameraTransform(const FCraneCameraAttributes & Params)
```

AST · строки 274–329

```
282 Объявляет — FTransform Conv = FTransform(FRotator(0, -90, 0), FVector(0, 0, 0));
286 Объявляет — FTransform Cam = FTransform(FRotator(0, 0, 0), FVector(0, -Params.CamOffset, 0)) * FTransform(FRotator(-Params.CamBanking, 0, 0), FVector(0, 0, 0)) * FTransform(FRotator(0, 0, Params.CamPitch), FVector(0, 0, 0));
290 Объявляет — FTransform Head = FTransform(FRotator(0, 0, 0), FVector(Params.HeadWidth, 0, 0)) * FTransform(FRotator(0, -Params.HeadHeading, 0), FVector(0, 0, 0)) * FTransform(FRotator(0, 0, 0), FVector(0, 0, -Params.HeadHeight));
294 Объявляет — FTransform Arm = FTransform(FRotator(0, 0, 0), FVector(0, -Params.ArmLength, 0)) * FTransform(FRotator(0, 0, Params.ArmPitch), FVector(0, 0, 0));
297 Объявляет — FTransform Base = FTransform(FRotator(0, Params.BaseHeading, 0), FVector(0, 0, 0)) * FTransform(FRotator(0, 0, 0), FVector(0, 0, Params.BaseHeight));
303 Если (Params.bCompensatePitch)
305   Записывает в Arm значение FTransform(FRotator(0, 0, -Params.ArmPitch), FVector(0, 0, 0)) * Arm
312 Если (Params.bCompensateHeading)
314   Записывает в Arm значение FTransform(FRotator(0, -Params.BaseHeading, 0), FVector(0, 0, 0)) * Arm
318 Объявляет — FTransform FinalTransUE = Conv * Cam * Head * Arm * Base;
319 Объявляет — FVector TranslationUE = FinalTransUE.GetTranslation();
320 Объявляет — FVector3f EulerUE = (FVector3f)FinalTransUE.GetRotation().Euler();
327 Возвращает FTransform(FRotator(EulerUE.Y, EulerUE.X, -EulerUE.Z-90), FVector(TranslationUE.X, TranslationUE.Z, -TranslationUE.Y))
```

<a id="sym-190762"></a>

## FDatasmithC4DImporter::ImportSpline

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 331 · function

```
void FDatasmithC4DImporter::ImportSpline(cineware::SplineObject * SplineActor)
```

AST · строки 331–380

```
335 Объявляет — cineware::SplineObject* SplineCache = static_cast<cineware::SplineObject*>(GetBestMelangeCache(SplineActor));
337 Если (SplineActor && SplineCache)
339   Объявляет — int32 NumPoints = SplineCache->GetPointCount();
340   Если (NumPoints < 2)
342     Завершает вызов без значения
345   Объявляет — TArray<FRichCurve>& XYZCurves = SplineCurves.FindOrAdd(SplineActor);
346   Вызывает XYZCurves.SetNum(3)
347   Объявляет — FRichCurve& XCurve = XYZCurves[0];
348   Объявляет — FRichCurve& YCurve = XYZCurves[1];
349   Объявляет — FRichCurve& ZCurve = XYZCurves[2];
351   Объявляет — float PercentageDenominator = (float)(NumPoints-1);
354   Если (SplineActor->GetIsClosed())
357     Операция — ++PercentageDenominator
360   Объявляет — cineware::Matrix Trans = SplineCache->GetMg();
362   Объявляет — const cineware::Vector* Points = SplineCache->GetPointR();
363   Цикл — for (int32 PointIndex = 0; PointIndex < NumPoints; ++PointIndex)
365     Объявляет — const cineware::Vector& Point = Trans * Points[PointIndex];
366     Объявляет — float Percent = PointIndex / PercentageDenominator;
367     Вызывает XCurve.AddKey(Percent, (float)Point.x)
368     Вызывает YCurve.AddKey(Percent, (float)Point.y)
369     Вызывает ZCurve.AddKey(Percent, (float)Point.z)
372   Если (SplineActor->GetIsClosed())
374     Объявляет — const cineware::Vector& FirstPoint = Trans * Points[0];
375     Вызывает XCurve.AddKey(1.0f, (float)FirstPoint.x)
376     Вызывает YCurve.AddKey(1.0f, (float)FirstPoint.y)
377     Вызывает ZCurve.AddKey(1.0f, (float)FirstPoint.z)
```

<a id="sym-190763"></a>

## FDatasmithC4DImporter::GetBestMelangeCache

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 382 · function

```
cineware::BaseObject * FDatasmithC4DImporter::GetBestMelangeCache(cineware::BaseObject * Object)
```

AST · строки 382–412

```
384 Если (Object == nullptr)
386   Возвращает nullptr
391 Объявляет — cineware::BaseObject* ObjectCache = Object->GetCache();
394 Если (ObjectCache)
396   Если (ObjectCache->GetDeformCache())
398     Записывает в ObjectCache значение ObjectCache->GetDeformCache()
401 Иначе
403   Записывает в ObjectCache значение Object->GetDeformCache()
406 Если (ObjectCache)
408   Вызывает CachesOriginalObject.Add(ObjectCache, Object)
411 Возвращает ObjectCache
```

<a id="sym-190764"></a>

## FDatasmithC4DImporter::MelangeObjectID

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 414 · function

```
TOptional<FString> FDatasmithC4DImporter::MelangeObjectID(cineware::BaseObject * Object)
```

AST · строки 414–452

```
417 Объявляет — FString HierarchyPosition;
418 Объявляет — bool InCache = false;
419 Объявляет — cineware::BaseObject* ParentObject = Object;
420 Цикл с условием — while (ParentObject)
422   Объявляет — int ObjectHierarchyIndex = 0;
423   Объявляет — cineware::BaseObject* PrevObject = ParentObject->GetPred();
424   Цикл с условием — while (PrevObject)
426     Операция — ObjectHierarchyIndex++
427     Записывает в PrevObject значение PrevObject->GetPred()
429   Записывает в HierarchyPosition значение "_" + FString::FromInt(ObjectHierarchyIndex) + HierarchyPosition
431   Объявляет — cineware::BaseObject** OriginalObject = CachesOriginalObject.Find(ParentObject);
432   Если (OriginalObject)
434     Записывает в InCache значение true
435     Записывает в Object значение *OriginalObject
436     Записывает в ParentObject значение Object
437     Записывает в HierarchyPosition значение "_C" + HierarchyPosition
439   Иначе
441     Записывает в ParentObject значение ParentObject->GetUp()
445 Объявляет — TOptional<FString> MelangeID = GetMelangeBaseList2dID(Object);
446 Если (MelangeID && InCache)
448   Обновляет MelangeID.GetValue() операцией += с HierarchyPosition.Right(HierarchyPosition.Len() - HierarchyPosition.Find("_C", ESearchCase::CaseSensitive) - 2)
451 Возвращает MelangeID
```

<a id="sym-190765"></a>

## FC4DImporterImpl::CanRemoveActor

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 457 · function

```
bool FC4DImporterImpl::CanRemoveActor(const TSharedPtr<IDatasmithActorElement> & Actor,const TSet<FString> & ActorNamesToKeep,TSharedRef<IDatasmithScene> & DatasmithScene)
```

AST · строки 457–484

```
459 Если (Actor->IsA(EDatasmithElementType::Camera | EDatasmithElementType::Light))
461   Возвращает false
464 Если (Actor->IsA(EDatasmithElementType::StaticMeshActor))
466   Объявляет — TSharedPtr<IDatasmithMeshActorElement> MeshActor = StaticCastSharedPtr<IDatasmithMeshActorElement>(Actor);
467   Если (MeshActor->GetStaticMeshPathName() != FString())
469     Возвращает false
473 Если (DatasmithScene->GetMetaData(Actor))
475   Возвращает false
478 Если (ActorNamesToKeep.Contains(FString(Actor->GetName())))
480   Возвращает false
483 Возвращает true
```

<a id="sym-190766"></a>

## FC4DImporterImpl::RemoveEmptyActorsRecursive

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 486 · function

```
void FC4DImporterImpl::RemoveEmptyActorsRecursive(TSharedPtr<IDatasmithActorElement> & Actor,const TSet<FString> & NamesOfActorsToKeep,TSharedRef<IDatasmithScene> & DatasmithScene)
```

AST · строки 486–511

```
490 Цикл — for (int32 ChildIndex = Actor->GetChildrenCount() - 1; ChildIndex >= 0; --ChildIndex)
493   Объявляет — TSharedPtr<IDatasmithActorElement> Child = Actor->GetChild(ChildIndex);
495   Вызывает RemoveEmptyActorsRecursive(Child, NamesOfActorsToKeep, DatasmithScene)
498   Если (Child->GetChildrenCount() <= 1 && CanRemoveActor(Child, NamesOfActorsToKeep, DatasmithScene))
500     Цикл — for (int32 GrandChildIndex = Child->GetChildrenCount() - 1; GrandChildIndex >= 0; --GrandChildIndex)
502       Объявляет — TSharedPtr<IDatasmithActorElement> GrandChild = Child->GetChild(GrandChildIndex);
504       Вызывает Child->RemoveChild(GrandChild)
505       Вызывает Actor->AddChild(GrandChild)
508     Вызывает Actor->RemoveChild(Child)
```

<a id="sym-190767"></a>

## FC4DImporterImpl::KeepParentsOfAnimatedNodes

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 516 · function

```
bool FC4DImporterImpl::KeepParentsOfAnimatedNodes(const TSharedPtr<IDatasmithActorElement> & Actor,TSet<FString> & NamesOfActorsToKeep)
```

AST · строки 516–531

```
518 Объявляет — bool bKeepThisNode = NamesOfActorsToKeep.Contains(Actor->GetName());
520 Цикл — for (int32 ChildIndex = 0; ChildIndex < Actor->GetChildrenCount(); ++ChildIndex)
522   Обновляет bKeepThisNode операцией |= с KeepParentsOfAnimatedNodes(Actor->GetChild(ChildIndex), NamesOfActorsToKeep)
525 Если (bKeepThisNode)
527   Вызывает NamesOfActorsToKeep.Add(Actor->GetName())
530 Возвращает bKeepThisNode
```

<a id="sym-190768"></a>

## FC4DImporterImpl::RemoveEmptyActors

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 533 · function

```
void FC4DImporterImpl::RemoveEmptyActors(TSharedRef<IDatasmithScene> & DatasmithScene,const TSet<FString> & NamesOfActorsToKeep)
```

AST · строки 533–540

```
535 Цикл — for (int32 ActorIndex = 0; ActorIndex < DatasmithScene->GetActorsCount(); ++ActorIndex)
537   Объявляет — TSharedPtr<IDatasmithActorElement> Actor = DatasmithScene->GetActor(ActorIndex);
538   Вызывает RemoveEmptyActorsRecursive(Actor, NamesOfActorsToKeep, DatasmithScene)
```

<a id="sym-190769"></a>

## FC4DImporterImpl::CreateMetadataForActor

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 545 · function

```
TSharedPtr<IDatasmithMetaDataElement> FC4DImporterImpl::CreateMetadataForActor(const TSharedPtr<IDatasmithActorElement> & Actor,const TSharedRef<IDatasmithScene> & DatasmithScene)
```

AST · строки 545–556

```
547 Если (!Actor.IsValid())
549   Возвращает nullptr
552 Объявляет — TSharedPtr<IDatasmithMetaDataElement> Metadata = FDatasmithSceneFactory::CreateMetaData(Actor->GetName());
553 Вызывает Metadata->SetAssociatedElement(Actor)
554 Вызывает DatasmithScene->AddMetaData(Metadata)
555 Возвращает Metadata
```

<a id="sym-190770"></a>

## FC4DImporterImpl::AddMetadataVector

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 558 · function

```
void FC4DImporterImpl::AddMetadataVector(IDatasmithMetaDataElement * Metadata,const FString & Key,const FVector & Value)
```

AST · строки 558–565

```
560 Объявляет — TSharedPtr<IDatasmithKeyValueProperty> MetadataPropertyPtr = FDatasmithSceneFactory::CreateKeyValueProperty(*Key);
561 Вызывает MetadataPropertyPtr->SetPropertyType(EDatasmithKeyValuePropertyType::Vector)
562 Вызывает MetadataPropertyPtr->SetValue(*Value.ToString())
564 Вызывает Metadata->AddProperty(MetadataPropertyPtr)
```

<a id="sym-190771"></a>

## FC4DImporterImpl::AddMetadataColor

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 567 · function

```
void FC4DImporterImpl::AddMetadataColor(IDatasmithMetaDataElement * Metadata,const FString & Key,const FVector & Value)
```

AST · строки 567–574

```
569 Объявляет — TSharedPtr<IDatasmithKeyValueProperty> MetadataPropertyPtr = FDatasmithSceneFactory::CreateKeyValueProperty(*Key);
570 Вызывает MetadataPropertyPtr->SetPropertyType(EDatasmithKeyValuePropertyType::Color)
571 Вызывает MetadataPropertyPtr->SetValue(*Value.ToString())
573 Вызывает Metadata->AddProperty(MetadataPropertyPtr)
```

<a id="sym-190772"></a>

## FC4DImporterImpl::AddMetadataFloat

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 576 · function

```
void FC4DImporterImpl::AddMetadataFloat(IDatasmithMetaDataElement * Metadata,const FString & Key,float Value)
```

AST · строки 576–583

```
578 Объявляет — TSharedPtr<IDatasmithKeyValueProperty> MetadataPropertyPtr = FDatasmithSceneFactory::CreateKeyValueProperty(*Key);
579 Вызывает MetadataPropertyPtr->SetPropertyType(EDatasmithKeyValuePropertyType::Float)
580 Вызывает MetadataPropertyPtr->SetValue(*LexToString(Value))
582 Вызывает Metadata->AddProperty(MetadataPropertyPtr)
```

<a id="sym-190773"></a>

## FC4DImporterImpl::AddMetadataTexture

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 585 · function

```
void FC4DImporterImpl::AddMetadataTexture(IDatasmithMetaDataElement * Metadata,const FString & Key,const FString & FilePath)
```

AST · строки 585–592

```
587 Объявляет — TSharedPtr<IDatasmithKeyValueProperty> MetadataPropertyPtr = FDatasmithSceneFactory::CreateKeyValueProperty(*Key);
588 Вызывает MetadataPropertyPtr->SetPropertyType(EDatasmithKeyValuePropertyType::Texture)
589 Вызывает MetadataPropertyPtr->SetValue(*FilePath)
591 Вызывает Metadata->AddProperty(MetadataPropertyPtr)
```

<a id="sym-190774"></a>

## FC4DImporterImpl::AddMetadataBool

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 594 · function

```
void FC4DImporterImpl::AddMetadataBool(IDatasmithMetaDataElement * Metadata,const FString & Key,bool bValue)
```

AST · строки 594–601

```
596 Объявляет — TSharedPtr<IDatasmithKeyValueProperty> MetadataPropertyPtr = FDatasmithSceneFactory::CreateKeyValueProperty(*Key);
597 Вызывает MetadataPropertyPtr->SetPropertyType(EDatasmithKeyValuePropertyType::Bool)
598 Вызывает MetadataPropertyPtr->SetValue(bValue? TEXT("True") : TEXT("False"))
600 Вызывает Metadata->AddProperty(MetadataPropertyPtr)
```

<a id="sym-190775"></a>

## FC4DImporterImpl::AddMetadataString

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 603 · function

```
void FC4DImporterImpl::AddMetadataString(IDatasmithMetaDataElement * Metadata,const FString & Key,const FString & Value)
```

AST · строки 603–610

```
605 Объявляет — TSharedPtr<IDatasmithKeyValueProperty> MetadataPropertyPtr = FDatasmithSceneFactory::CreateKeyValueProperty(*Key);
606 Вызывает MetadataPropertyPtr->SetPropertyType(EDatasmithKeyValuePropertyType::String)
607 Вызывает MetadataPropertyPtr->SetValue(*Value)
609 Вызывает Metadata->AddProperty(MetadataPropertyPtr)
```

<a id="sym-190776"></a>

## FC4DImporterImpl::ImportActorMetadata

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 612 · function

```
void FC4DImporterImpl::ImportActorMetadata(cineware::BaseObject * Object,const TSharedPtr<IDatasmithActorElement> & Actor,TSharedRef<IDatasmithScene> & DatasmithScene)
```

AST · строки 612–681

```
614 Объявляет — cineware::DynamicDescription* DynamicDescription = Object->GetDynamicDescription();
615 Если (!DynamicDescription)
617   Завершает вызов без значения
620 Объявляет — TSharedPtr<IDatasmithMetaDataElement> Metadata = nullptr;
622 Объявляет — void* BrowserHandle = DynamicDescription->BrowseInit();
623 Объявляет — cineware::DescID DescId;
624 Объявляет — const cineware::BaseContainer* DescContainer;
625 Цикл с условием — while (DynamicDescription->BrowseGetNext(BrowserHandle, &DescId, &DescContainer))
627   Если (DescId[0].id != cineware::ID_USERDATA)
629     Переходит к следующей итерации — continue;
629     Операция — ;
632   Если (!Metadata.IsValid())
634     Записывает в Metadata значение CreateMetadataForActor(Actor, DatasmithScene)
635     Если (!Metadata.IsValid())
637       Завершает вызов без значения
641   Объявляет — cineware::GeData Data;
642   Если (!Object->GetParameter(DescId, Data))
644     Переходит к следующей итерации — continue;
647   Объявляет — FString DataName = MelangeStringToFString(DescContainer->GetString(cineware::DESC_NAME));
649   Объявляет — cineware::Int32 UserDataType = DescContainer->GetInt32(cineware::DESC_CUSTOMGUI);
650   Если (UserDataType == cineware::DA_VECTOR)
652     Объявляет — FVector ConvertedVector = ConvertMelangePosition(Data.GetVector());
653     Вызывает AddMetadataVector(Metadata.Get(), *DataName, ConvertedVector)
655   Иначе
655     Если (UserDataType == cineware::DA_REAL)
657       Вызывает AddMetadataFloat(Metadata.Get(), *DataName, static_cast<float>(Data.GetFloat()))
659     Иначе
659       Если (UserDataType == 1000492 /*color*/)
661         Вызывает AddMetadataColor(Metadata.Get(), *DataName, MelangeVectorToFVector(Data.GetVector()))
663       Иначе
663         Если (UserDataType == 1000484 /*texture*/)
665           Вызывает AddMetadataTexture(Metadata.Get(), *DataName, *GeDataToString(Data))
667         Иначе
667           Если (UserDataType == 400006001 /*boolean*/)
669             Вызывает AddMetadataBool(Metadata.Get(), *DataName, Data.GetInt32() != 0)
671           Иначе
673             Объявляет — FString ValueString = GeDataToString(Data);
674             Если (!ValueString.IsEmpty())
676               Вызывает AddMetadataString(Metadata.Get(), *DataName, *ValueString)
680 Вызывает DynamicDescription->BrowseFree(BrowserHandle)
```

<a id="sym-190777"></a>

## FDatasmithC4DImporter::AddChildActor

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 684 · function

```
bool FDatasmithC4DImporter::AddChildActor(cineware::BaseObject * Object,TSharedPtr<IDatasmithActorElement> ParentActor,cineware::Matrix WorldTransformMatrix,const TSharedPtr<IDatasmithActorElement> & Actor)
```

AST · строки 684–796

```
686 Вызывает FC4DImporterImpl::ImportActorMetadata(Object, Actor, DatasmithScene)
688 Если (NamesOfAllActors.Contains(Actor->GetName()))
691   Возвращает false
693 Вызывает NamesOfAllActors.Add(Actor->GetName())
695 Вызывает ActorElementToAnimationSources.Add(Actor.Get(), Object)
697 Если (Object->GetType() == Ocamera || Object->GetType() == Olight)
701   Объявляет — cineware::Matrix CameraRotation( cineware::Vector(0.0, 0.0, 0.0), cineware::Vector(0.0, 0.0, 1.0), cineware::Vector(0.0, 1.0, 0.0), cineware::Vector(-1.0, 0.0, 0.0));
706   Записывает в WorldTransformMatrix значение WorldTransformMatrix * CameraRotation
710 Объявляет — float FloatMatrix[16];
711 Записывает в FloatMatrix[0] значение static_cast<float>(WorldTransformMatrix.v1.x)
712 Записывает в FloatMatrix[1] значение static_cast<float>(WorldTransformMatrix.v1.y)
713 Записывает в FloatMatrix[2] значение static_cast<float>(WorldTransformMatrix.v1.z)
714 Записывает в FloatMatrix[3] значение 0
715 Записывает в FloatMatrix[4] значение static_cast<float>(WorldTransformMatrix.v2.x)
716 Записывает в FloatMatrix[5] значение static_cast<float>(WorldTransformMatrix.v2.y)
717 Записывает в FloatMatrix[6] значение static_cast<float>(WorldTransformMatrix.v2.z)
718 Записывает в FloatMatrix[7] значение 0
719 Записывает в FloatMatrix[8] значение static_cast<float>(WorldTransformMatrix.v3.x)
720 Записывает в FloatMatrix[9] значение static_cast<float>(WorldTransformMatrix.v3.y)
721 Записывает в FloatMatrix[10] значение static_cast<float>(WorldTransformMatrix.v3.z)
722 Записывает в FloatMatrix[11] значение 0
723 Записывает в FloatMatrix[12] значение static_cast<float>(WorldTransformMatrix.off.x)
724 Записывает в FloatMatrix[13] значение static_cast<float>(WorldTransformMatrix.off.y)
725 Записывает в FloatMatrix[14] значение static_cast<float>(WorldTransformMatrix.off.z)
726 Записывает в FloatMatrix[15] значение 1.0
730 Объявляет — Imath::Matrix44<float> Matrix(FloatMatrix[0], FloatMatrix[1], FloatMatrix[2], 0.0, FloatMatrix[4], FloatMatrix[5], FloatMatrix[6], 0.0, FloatMatrix[8], FloatMatrix[9], FloatMatrix[10], 0.0, 0.0, 0.0, 0.0, 1.0);
736 Объявляет — Imath::Vec3<float> Scale(1.0f, 1.0f, 1.0f);
737 Объявляет — Imath::Vec3<float> Shear(0.0f, 0.0f, 0.0f);
738 Объявляет — bool bExtracted = Imath::extractAndRemoveScalingAndShear<float>(Matrix, Scale, Shear, false);
739 Если (!bExtracted)
741   Вызывает UE_LOGF(LogDatasmithC4DImport, Warning, "Actor %ls (%ls) has some zero scaling", Actor->GetName(), Actor->GetLabel())
745   Записывает в Scale значение Imath::Vec3<float>(1.0f, 1.0f, 1.0f)
746   Записывает в Shear значение Imath::Vec3<float>(0.0f, 0.0f, 0.0f)
750 Объявляет — Imath::Quat<float> Quaternion = Imath::extractQuat<float>(Matrix);
753 Объявляет — FVector WorldScale = FVector(Scale.x, Scale.z, Scale.y);
757 Объявляет — float Y = Quaternion.v.y;
758 Объявляет — float Z = Quaternion.v.z;
759 Записывает в Quaternion.v.y значение -Z
760 Записывает в Quaternion.v.z значение Y
761 Вызывает Quaternion.normalize()
764 Объявляет — float Angle = Quaternion.angle();
765 Объявляет — Imath::Vec3<float> Axis = Quaternion.axis();
766 Объявляет — FQuat WorldRotation = FQuat(FVector(Axis.x, Axis.y, Axis.z), Angle);
769 Объявляет — FVector WorldTranslation = ConvertMelangePosition(FVector(FloatMatrix[12], FloatMatrix[13], FloatMatrix[14]));
774 Объявляет — int32 ChildCount = Actor->GetChildrenCount();
775 Объявляет — TArray<TSharedPtr<IDatasmithActorElement>> Children;
776 Вызывает Children.SetNum(ChildCount)
777 Цикл — for (int32 ChildIndex = ChildCount - 1; ChildIndex >= 0; --ChildIndex)
779   Объявляет — const TSharedPtr<IDatasmithActorElement>& Child = Actor->GetChild(ChildIndex);
781   Записывает в Children[ChildIndex] значение Child
782   Вызывает Actor->RemoveChild(Child)
785 Вызывает Actor->SetTranslation(WorldTranslation)
786 Вызывает Actor->SetScale(WorldScale)
787 Вызывает Actor->SetRotation(WorldRotation)
789 Вызывает ParentActor->AddChild(Actor)
790 Перебор — for (const TSharedPtr<IDatasmithActorElement>& Child : Children)
792   Вызывает Actor->AddChild(Child, EDatasmithActorAttachmentRule::KeepWorldTransform)
795 Возвращает true
```

<a id="sym-190778"></a>

## FDatasmithC4DImporter::ImportNullActor

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 798 · function

```
TSharedPtr<IDatasmithActorElement> FDatasmithC4DImporter::ImportNullActor(cineware::BaseObject * Object,const FString & DatasmithName,const FString & DatasmithLabel)
```

AST · строки 798–803

```
800 Объявляет — TSharedPtr<IDatasmithActorElement> ActorElement = FDatasmithSceneFactory::CreateActor(*DatasmithName);
801 Вызывает ActorElement->SetLabel(*DatasmithLabel)
802 Возвращает ActorElement
```

<a id="sym-190779"></a>

## __anon48acad5b0211::CreateDatasmithLightActorElement

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 812 · function

```
TSharedPtr<IDatasmithLightActorElement> __anon48acad5b0211::CreateDatasmithLightActorElement(int32 MelangeLightTypeId,const FString & Name,const FString & Label)
```

AST · строки 812–854

```
814 Объявляет — TSharedPtr<IDatasmithLightActorElement> Result = nullptr;
815 Выбор ветви — switch (MelangeLightTypeId)
817   Ветка cineware::LIGHT_TYPE_OMNI
818     Записывает в Result значение FDatasmithSceneFactory::CreatePointLight(*Name)
819     Выходит из ближайшего цикла или switch — break;
820   Ветка cineware::LIGHT_TYPE_SPOT
821     Записывает в Result значение FDatasmithSceneFactory::CreateSpotLight(*Name)
822     Выходит из ближайшего цикла или switch — break;
823   Ветка cineware::LIGHT_TYPE_SPOTRECT
824     Записывает в Result значение FDatasmithSceneFactory::CreateSpotLight(*Name)
825     Выходит из ближайшего цикла или switch — break;
826   Ветка cineware::LIGHT_TYPE_DISTANT
827     Записывает в Result значение FDatasmithSceneFactory::CreateDirectionalLight(*Name)
828     Выходит из ближайшего цикла или switch — break;
829   Ветка cineware::LIGHT_TYPE_PARALLEL
830     Записывает в Result значение FDatasmithSceneFactory::CreateSpotLight(*Name)
831     Выходит из ближайшего цикла или switch — break;
832   Ветка cineware::LIGHT_TYPE_PARSPOTRECT
833     Записывает в Result значение FDatasmithSceneFactory::CreateSpotLight(*Name)
834     Выходит из ближайшего цикла или switch — break;
835   Ветка cineware::LIGHT_TYPE_TUBE
836     Записывает в Result значение FDatasmithSceneFactory::CreateSpotLight(*Name)
837     Выходит из ближайшего цикла или switch — break;
838   Ветка cineware::LIGHT_TYPE_AREA
839     Записывает в Result значение FDatasmithSceneFactory::CreateAreaLight(*Name)
840     Выходит из ближайшего цикла или switch — break;
841   Ветка cineware::LIGHT_TYPE_PHOTOMETRIC
842     Записывает в Result значение FDatasmithSceneFactory::CreatePointLight(*Name)
843     Выходит из ближайшего цикла или switch — break;
844   Ветка default
845     Выходит из ближайшего цикла или switch — break;
848 Если (Result.IsValid())
850   Вызывает Result->SetLabel(*Label)
853 Возвращает Result
```

<a id="sym-190780"></a>

## __anon48acad5b0211::GetDatasmithLightIntensityUnits

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 856 · function

```
EDatasmithLightUnits __anon48acad5b0211::GetDatasmithLightIntensityUnits(int32 MelangeLightUnitId)
```

AST · строки 856–869

```
858 Выбор ветви — switch (MelangeLightUnitId)
860   Ветка cineware::LIGHT_PHOTOMETRIC_UNIT_LUMEN
861     Возвращает EDatasmithLightUnits::Lumens
862   Ветка cineware::LIGHT_PHOTOMETRIC_UNIT_CANDELA
863     Возвращает EDatasmithLightUnits::Candelas
864   Ветка default
865     Выходит из ближайшего цикла или switch — break;
868 Возвращает EDatasmithLightUnits::Unitless
```

<a id="sym-190781"></a>

## __anon48acad5b0211::GetDatasmithAreaLightShape

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 872 · function

```
EDatasmithLightShape __anon48acad5b0211::GetDatasmithAreaLightShape(int32 AreaLightC4DId)
```

AST · строки 872–899

```
874 Выбор ветви — switch (AreaLightC4DId)
876   Ветка cineware::LIGHT_AREADETAILS_SHAPE_DISC
877     Возвращает EDatasmithLightShape::Disc
878   Ветка cineware::LIGHT_AREADETAILS_SHAPE_RECTANGLE
879     Возвращает EDatasmithLightShape::Rectangle
880   Ветка cineware::LIGHT_AREADETAILS_SHAPE_SPHERE
881     Возвращает EDatasmithLightShape::Sphere
882   Ветка cineware::LIGHT_AREADETAILS_SHAPE_CYLINDER
883     Возвращает EDatasmithLightShape::Cylinder
884   Ветка cineware::LIGHT_AREADETAILS_SHAPE_CUBE
885     Возвращает EDatasmithLightShape::Rectangle
886   Ветка cineware::LIGHT_AREADETAILS_SHAPE_HEMISPHERE
887     Возвращает EDatasmithLightShape::Sphere
888   Ветка cineware::LIGHT_AREADETAILS_SHAPE_OBJECT
889     Возвращает EDatasmithLightShape::None
890   Ветка cineware::LIGHT_AREADETAILS_SHAPE_LINE
891     Возвращает EDatasmithLightShape::Cylinder
892   Ветка cineware::LIGHT_AREADETAILS_SHAPE_PCYLINDER
893     Возвращает EDatasmithLightShape::Cylinder
894   Ветка default
895     Выходит из ближайшего цикла или switch — break;
898 Возвращает EDatasmithLightShape::None
```

<a id="sym-190782"></a>

## __anon48acad5b0311::ToLinearColor

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 906 · function

```
FVector __anon48acad5b0311::ToLinearColor(const FVector & Color)
```

AST · строки 906–917

```
909 Если (MelangeColorProfile == cineware::DOCUMENT_COLORPROFILE_LINEAR)
911   Возвращает Color
915 Объявляет — FLinearColor ActuallyLinearColor = FLinearColor(FLinearColor(Color).QuantizeRound());
916 Возвращает FVector(ActuallyLinearColor.R, ActuallyLinearColor.G, ActuallyLinearColor.B)
```

<a id="sym-190783"></a>

## __anon48acad5b0311::MelangeGetLayerColor

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 920 · function

```
FVector __anon48acad5b0311::MelangeGetLayerColor(cineware::BaseList2D * MelangeObject,cineware::Int32 ColorAttributeID,cineware::Int32 BrightnessAttributeID)
```

AST · строки 920–930

```
922 Объявляет — FVector Result = FVector::ZeroVector;
923 Если (MelangeObject)
925   Объявляет — float Brightness = MelangeGetFloat(MelangeObject, BrightnessAttributeID);
926   Объявляет — FVector Color = MelangeGetVector(MelangeObject, ColorAttributeID);
927   Записывает в Result значение ToLinearColor(Color * Brightness)
929 Возвращает Result
```

<a id="sym-190784"></a>

## __anon48acad5b0311::MelangeGetColor

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 933 · function

```
FVector __anon48acad5b0311::MelangeGetColor(cineware::BaseList2D * MelangeObject,cineware::Int32 MelangeDescId)
```

AST · строки 933–941

```
935 Объявляет — FVector Result = FVector::ZeroVector;
936 Если (MelangeObject)
938   Записывает в Result значение ToLinearColor(MelangeGetVector(MelangeObject, MelangeDescId))
940 Возвращает Result
```

<a id="sym-190785"></a>

## __anon48acad5b0311::AddColorToMaterial

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 943 · function

```
void __anon48acad5b0311::AddColorToMaterial(const TSharedPtr<IDatasmithMaterialInstanceElement> & Material,const FString & DatasmithPropName,const FLinearColor & LinearColor)
```

AST · строки 943–950

```
945 Объявляет — TSharedPtr<IDatasmithKeyValueProperty> MaterialPropertyPtr = FDatasmithSceneFactory::CreateKeyValueProperty(*DatasmithPropName);
946 Вызывает MaterialPropertyPtr->SetPropertyType(EDatasmithKeyValuePropertyType::Color)
947 Вызывает MaterialPropertyPtr->SetValue(*LinearColor.ToString())
949 Вызывает Material->AddProperty(MaterialPropertyPtr)
```

<a id="sym-190786"></a>

## __anon48acad5b0311::AddFloatToMaterial

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 952 · function

```
void __anon48acad5b0311::AddFloatToMaterial(const TSharedPtr<IDatasmithMaterialInstanceElement> & Material,const FString & DatasmithPropName,float Value)
```

AST · строки 952–959

```
954 Объявляет — TSharedPtr<IDatasmithKeyValueProperty> MaterialPropertyPtr = FDatasmithSceneFactory::CreateKeyValueProperty(*DatasmithPropName);
955 Вызывает MaterialPropertyPtr->SetPropertyType(EDatasmithKeyValuePropertyType::Float)
956 Вызывает MaterialPropertyPtr->SetValue(*LexToString(Value))
958 Вызывает Material->AddProperty(MaterialPropertyPtr)
```

<a id="sym-190787"></a>

## __anon48acad5b0311::AddBoolToMaterial

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 961 · function

```
void __anon48acad5b0311::AddBoolToMaterial(const TSharedPtr<IDatasmithMaterialInstanceElement> & Material,const FString & DatasmithPropName,bool bValue)
```

AST · строки 961–968

```
963 Объявляет — TSharedPtr<IDatasmithKeyValueProperty> MaterialPropertyPtr = FDatasmithSceneFactory::CreateKeyValueProperty(*DatasmithPropName);
964 Вызывает MaterialPropertyPtr->SetPropertyType(EDatasmithKeyValuePropertyType::Bool)
965 Вызывает MaterialPropertyPtr->SetValue(bValue ? TEXT("True") : TEXT("False"))
967 Вызывает Material->AddProperty(MaterialPropertyPtr)
```

<a id="sym-190788"></a>

## __anon48acad5b0311::AddTextureToMaterial

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 970 · function

```
void __anon48acad5b0311::AddTextureToMaterial(const TSharedPtr<IDatasmithMaterialInstanceElement> & Material,const FString & DatasmithPropName,TSharedPtr<IDatasmithTextureElement> Texture)
```

AST · строки 970–982

```
972 Если (Texture == nullptr)
974   Завершает вызов без значения
977 Объявляет — TSharedPtr<IDatasmithKeyValueProperty> MaterialPropertyPtr = FDatasmithSceneFactory::CreateKeyValueProperty(*DatasmithPropName);
978 Вызывает MaterialPropertyPtr->SetPropertyType(EDatasmithKeyValuePropertyType::Texture)
979 Вызывает MaterialPropertyPtr->SetValue(Texture->GetName())
981 Вызывает Material->AddProperty(MaterialPropertyPtr)
```

<a id="sym-190789"></a>

## FDatasmithC4DImporter::ImportLight

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 985 · function

```
TSharedPtr<IDatasmithLightActorElement> FDatasmithC4DImporter::ImportLight(cineware::BaseObject * InC4DLightPtr,const FString & DatasmithName,const FString & DatasmithLabel)
```

AST · строки 985–1136

```
987 Объявляет — cineware::GeData C4DData;
990 Объявляет — int32 LightTypeId = MelangeGetInt32(InC4DLightPtr, cineware::LIGHT_TYPE);
991 Объявляет — TSharedPtr<IDatasmithLightActorElement> LightActor = CreateDatasmithLightActorElement(LightTypeId, DatasmithName, DatasmithLabel);
992 Если (!LightActor.IsValid())
994   Вызывает UE_LOGF(LogDatasmithC4DImport, Warning, "Failed to create DatasmithLightActorElement for light '%ls'", *MelangeObjectName(InC4DLightPtr))
995   Возвращает nullptr
999 Объявляет — FLinearColor Color = FLinearColor(MelangeGetColor(InC4DLightPtr, cineware::LIGHT_COLOR));
1002 Объявляет — bool bUseTemperature = MelangeGetBool(InC4DLightPtr, cineware::LIGHT_TEMPERATURE);
1003 Объявляет — double Temperature = MelangeGetDouble(InC4DLightPtr, cineware::LIGHT_TEMPERATURE_MAIN);
1004 Если (Temperature == 0)
1006   Записывает в Temperature значение 6500.0
1010 Объявляет — double Intensity = 1.0;
1011 Объявляет — EDatasmithLightUnits Units = EDatasmithLightUnits::Unitless;
1012 Если (MelangeGetBool(InC4DLightPtr, cineware::LIGHT_PHOTOMETRIC_UNITS))
1014   Записывает в Units значение GetDatasmithLightIntensityUnits(MelangeGetInt32(InC4DLightPtr, cineware::LIGHT_PHOTOMETRIC_UNIT))
1016   Записывает в Intensity значение MelangeGetDouble(InC4DLightPtr, cineware::LIGHT_PHOTOMETRIC_INTENSITY)
1020 Обновляет Intensity операцией *= с MelangeGetDouble(InC4DLightPtr, cineware::LIGHT_BRIGHTNESS)
1021 Если (Units == EDatasmithLightUnits::Unitless)
1023   Если (LightActor->IsA(EDatasmithElementType::PointLight))
1025     Обновляет Intensity операцией *= с UnitlessIESandPointLightIntensity
1027   Иначе
1029     Обновляет Intensity операцией *= с UnitlessGlobalLightIntensity
1036 Объявляет — FString IESPath;
1037 Объявляет — TOptional<double> IESBrightnessScale;
1038 Объявляет — bool bUseIES = LightTypeId == cineware::LIGHT_TYPE_PHOTOMETRIC && MelangeGetBool(InC4DLightPtr, cineware::LIGHT_PHOTOMETRIC_DATA);
1039 Если (bUseIES)
1041   Объявляет — FString IESFilename = MelangeGetString(InC4DLightPtr, cineware::LIGHT_PHOTOMETRIC_FILE);
1043   Записывает в IESPath значение SearchForFile(IESFilename, C4dDocumentFilename)
1044   Если (IESPath.IsEmpty())
1046     Записывает в bUseIES значение false
1047     Вызывает UE_LOGF(LogDatasmithC4DImport, Warning, "Could not find IES file '%ls' used by light '%ls'", *IESFilename, *MelangeObjectName(InC4DLightPtr))
1049   Иначе
1052     Объявляет — const FString BaseFilename = FPaths::GetBaseFilename(IESPath);
1053     Объявляет — FString TextureName = FDatasmithUtils::SanitizeObjectName(BaseFilename + TEXT("_IES"));
1054     Объявляет — TSharedPtr<IDatasmithTextureElement> Texture = FDatasmithSceneFactory::CreateTexture(*TextureName);
1055     Вызывает Texture->SetTextureMode(EDatasmithTextureMode::Ies)
1056     Вызывает Texture->SetLabel(*BaseFilename)
1057     Вызывает Texture->SetFile(*IESPath)
1058     Вызывает DatasmithScene->AddTexture(Texture)
1061     Вызывает LightActor->SetUseIesBrightness(Units == EDatasmithLightUnits::Unitless)
1062     Вызывает LightActor->SetIesTexturePathName(*TextureName)
1068 Вызывает LightActor->SetIntensity(Intensity)
1069 Вызывает LightActor->SetUseIes(bUseIES)
1070 Вызывает LightActor->SetTemperature(Temperature)
1071 Вызывает LightActor->SetUseTemperature(bUseTemperature)
1072 Вызывает LightActor->SetColor(Color)
1075 Если (LightActor->IsA(EDatasmithElementType::PointLight))
1077   Объявляет — TSharedPtr<IDatasmithPointLightElement> PointLightActor = StaticCastSharedPtr<IDatasmithPointLightElement>(LightActor);
1079   Вызывает PointLightActor->SetIntensityUnits(Units)
1082   Объявляет — int32 FalloffOption = MelangeGetInt32(InC4DLightPtr, cineware::LIGHT_DETAILS_FALLOFF);
1083   Если (FalloffOption == cineware::LIGHT_DETAILS_FALLOFF_NONE)
1085     Вызывает PointLightActor->SetAttenuationRadius(16384.0f)
1088   Иначе
1090     Вызывает PointLightActor->SetAttenuationRadius(MelangeGetFloat(InC4DLightPtr, cineware::LIGHT_DETAILS_OUTERDISTANCE))
1095 Если (LightActor->IsA(EDatasmithElementType::SpotLight))
1097   Объявляет — TSharedPtr<IDatasmithSpotLightElement> SpotLightActor = StaticCastSharedPtr<IDatasmithSpotLightElement>(LightActor);
1100   Объявляет — float LightInnerAngleInRadians = MelangeGetFloat(InC4DLightPtr, cineware::LIGHT_DETAILS_INNERANGLE);
1101   Вызывает SpotLightActor->SetInnerConeAngle((FMath::RadiansToDegrees(LightInnerAngleInRadians) * 90) / 175)
1104   Объявляет — float LightOuterAngleInRadians = MelangeGetFloat(InC4DLightPtr, cineware::LIGHT_DETAILS_OUTERANGLE);
1105   Вызывает SpotLightActor->SetOuterConeAngle((FMath::RadiansToDegrees(LightOuterAngleInRadians) * 90) / 175)
1109 Если (LightActor->IsA(EDatasmithElementType::AreaLight))
1111   Объявляет — TSharedPtr<IDatasmithAreaLightElement> AreaLightActor = StaticCastSharedPtr<IDatasmithAreaLightElement>(LightActor);
1114   Вызывает AreaLightActor->SetWidth(MelangeGetFloat(InC4DLightPtr, cineware::LIGHT_AREADETAILS_SIZEX))
1117   Вызывает AreaLightActor->SetLength(MelangeGetFloat(InC4DLightPtr, cineware::LIGHT_AREADETAILS_SIZEY))
1120   Объявляет — EDatasmithLightShape AreaShape = GetDatasmithAreaLightShape(MelangeGetInt32(InC4DLightPtr, cineware::LIGHT_AREADETAILS_SHAPE));
1124   Объявляет — EDatasmithAreaLightType AreaType = EDatasmithAreaLightType::Point;
1125   Объявляет — bool bOnlyZ = MelangeGetBool(InC4DLightPtr, cineware::LIGHT_DETAILS_ONLYZ);
1126   Если (bOnlyZ || AreaShape == EDatasmithLightShape::Rectangle || AreaShape == EDatasmithLightShape::Disc)
1128     Записывает в AreaType значение EDatasmithAreaLightType::Rect
1131   Вызывает AreaLightActor->SetLightType(AreaType)
1132   Вызывает AreaLightActor->SetLightShape(AreaShape)
1135 Возвращает LightActor
```

<a id="sym-190790"></a>

## FDatasmithC4DImporter::ImportCamera

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 1138 · function

```
TSharedPtr<IDatasmithCameraActorElement> FDatasmithC4DImporter::ImportCamera(cineware::BaseObject * InC4DCameraPtr,const FString & DatasmithName,const FString & DatasmithLabel)
```

AST · строки 1138–1204

```
1140 Объявляет — TSharedPtr<IDatasmithCameraActorElement> CameraActor = FDatasmithSceneFactory::CreateCameraActor(*DatasmithName);
1141 Вызывает CameraActor->SetLabel(*DatasmithLabel)
1143 Объявляет — cineware::GeData C4DData;
1145 Объявляет — cineware::BaseTag* LookAtTag = InC4DCameraPtr->GetTag(Ttargetexpression);
1146 Объявляет — cineware::BaseList2D* LookAtObject = LookAtTag ? MelangeGetLink(LookAtTag, cineware::TARGETEXPRESSIONTAG_LINK) : nullptr;
1147 Если (LookAtObject)
1150   Объявляет — TOptional<FString> LookAtID = GetMelangeBaseList2dID(LookAtObject);
1151   Если (!LookAtID)
1153     Возвращает TSharedPtr<IDatasmithCameraActorElement>()
1155   Вызывает CameraActor->SetLookAtActor(*(LookAtID.GetValue()))
1156   Вызывает CameraActor->SetLookAtAllowRoll(true)
1157   Вызывает NamesOfActorsToKeep.Add(LookAtID.GetValue())
1160 Объявляет — float CameraFocusDistanceInCM = MelangeGetFloat(InC4DCameraPtr, cineware::CAMERAOBJECT_TARGETDISTANCE);
1161 Вызывает CameraActor->SetFocusDistance(CameraFocusDistanceInCM)
1163 Объявляет — float CameraFocalLengthMilimeters = MelangeGetFloat(InC4DCameraPtr, cineware::CAMERA_FOCUS);
1164 Вызывает CameraActor->SetFocalLength(CameraFocalLengthMilimeters)
1166 Объявляет — float CameraHorizontalFieldOfViewInDegree = FMath::RadiansToDegrees(MelangeGetFloat(InC4DCameraPtr, cineware::CAMERAOBJECT_FOV));
1167 Объявляет — float CameraSensorWidthInMillimeter = 2 * (CameraFocalLengthMilimeters * tan((0.5f * CameraHorizontalFieldOfViewInDegree) / 57.296f));
1168 Вызывает CameraActor->SetSensorWidth(CameraSensorWidthInMillimeter)
1171 Объявляет — cineware::RenderData* SceneRenderer = C4dDocument->GetActiveRenderData();
1172 Объявляет — cineware::Float AspectRatioOfRenderer, RendererWidth, RendererHeight, PixelAspectRatio;
1173 Вызывает SceneRenderer->GetResolution(RendererWidth, RendererHeight, PixelAspectRatio, AspectRatioOfRenderer)
1174 Объявляет — double AspectRatio = RendererWidth / RendererHeight;
1175 Вызывает CameraActor->SetSensorAspectRatio(static_cast<float>(AspectRatio))
1179 Если (MelangeGetBool(InC4DCameraPtr, cineware::CAMERAOBJECT_EXPOSURE))
1181   Объявляет — float ShutterSpeed = MelangeGetFloat(InC4DCameraPtr, cineware::CAMERAOBJECT_SHUTTER_SPEED_VALUE);
1182   Вызывает CameraActor->GetPostProcess()->SetCameraShutterSpeed(ShutterSpeed ? 1.0f/ShutterSpeed : -1.0f)
1184   Объявляет — float ISO = MelangeGetFloat(InC4DCameraPtr, cineware::CAMERAOBJECT_ISO_VALUE);
1185   Вызывает CameraActor->GetPostProcess()->SetCameraISO(ISO ? ISO : -1.0f)
1187 Объявляет — float Aperture = MelangeGetFloat(InC4DCameraPtr, cineware::CAMERAOBJECT_FNUMBER_VALUE);
1188 Вызывает CameraActor->SetFStop(Aperture ? Aperture : -1.0f)
1190 Объявляет — cineware::BaseTag* Tag = InC4DCameraPtr->GetFirstTag();
1191 Цикл с условием — while (Tag)
1193   Объявляет — cineware::Int32 TagType = Tag->GetType();
1194   Если (TagType == Tcrane)
1196     Объявляет — TSharedRef<FCraneCameraAttributes> Attributes = ExtractCraneCameraAttributes(Tag);
1197     Вызывает CraneCameraToAttributes.Add(InC4DCameraPtr, Attributes)
1198     Выходит из ближайшего цикла или switch — break;
1200   Записывает в Tag значение Tag->GetNext()
1203 Возвращает CameraActor
```

<a id="sym-190791"></a>

## FDatasmithC4DImporter::ImportTexture

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 1206 · function

```
TSharedPtr<IDatasmithTextureElement> FDatasmithC4DImporter::ImportTexture(const FString & TexturePath,EDatasmithTextureMode TextureMode)
```

AST · строки 1206–1233

```
1208 Если (TexturePath.IsEmpty())
1210   Возвращает nullptr
1213 Объявляет — const TCHAR* TexturePathChr = *TexturePath;
1214 Если (TexturePathChr == nullptr)
1216   Возвращает nullptr
1219 Объявляет — const FString TextureHash = FMD5::HashAnsiString(TexturePathChr);
1220 Объявляет — const FString TextureName = FString::Printf(TEXT("%ls_%d"), *TextureHash, int32(TextureMode));
1221 Если (TSharedPtr<IDatasmithTextureElement>* FoundImportedTexture = ImportedTextures.Find(TextureName))
1223   Возвращает *FoundImportedTexture
1226 Объявляет — TSharedPtr<IDatasmithTextureElement> Texture = FDatasmithSceneFactory::CreateTexture(*TextureName);
1227 Вызывает Texture->SetTextureMode(TextureMode)
1228 Вызывает Texture->SetLabel(*FPaths::GetBaseFilename(TexturePath))
1229 Вызывает Texture->SetFile(*TexturePath)
1230 Вызывает DatasmithScene->AddTexture(Texture)
1232 Возвращает Texture
```

<a id="sym-190792"></a>

## FDatasmithC4DImporter::GetBaseShaderTextureFilePath

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 1235 · function

```
FString FDatasmithC4DImporter::GetBaseShaderTextureFilePath(cineware::BaseList2D * BaseShader)
```

AST · строки 1235–1258

```
1237 Объявляет — FString TextureFilePath;
1239 Цикл с условием — while (BaseShader && TextureFilePath.IsEmpty())
1241   Выбор ветви — switch (BaseShader->GetType())
1243     Ветка Xbitmap
1245       Объявляет — FString Filepath = MelangeFilenameToPath(static_cast<cineware::BaseShader*>(BaseShader)->GetFileName());
1246       Записывает в TextureFilePath значение SearchForFile(Filepath, C4dDocumentFilename)
1247       Выходит из ближайшего цикла или switch — break;
1249     Ветка default
1250       Записывает в TextureFilePath значение GetBaseShaderTextureFilePath(static_cast<cineware::BaseShader*>(BaseShader)->GetDown())
1251       Выходит из ближайшего цикла или switch — break;
1254   Записывает в BaseShader значение BaseShader->GetNext()
1257 Возвращает TextureFilePath
```

<a id="sym-190793"></a>

## FDatasmithC4DImporter::ImportMaterial

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 1260 · function

```
TSharedPtr<IDatasmithMaterialInstanceElement> FDatasmithC4DImporter::ImportMaterial(cineware::Material * InC4DMaterialPtr)
```

AST · строки 1260–1565

```
1262 Объявляет — TOptional<FString> DatasmithName = GetMelangeBaseList2dID(InC4DMaterialPtr);
1263 Если (!DatasmithName)
1265   Возвращает TSharedPtr<IDatasmithMaterialInstanceElement>()
1267 Объявляет — FString DatasmithLabel = FDatasmithUtils::SanitizeObjectName(MelangeObjectName(InC4DMaterialPtr));
1269 Объявляет — TSharedPtr<IDatasmithMaterialInstanceElement> MaterialPtr = FDatasmithSceneFactory::CreateMaterialInstance(*(DatasmithName.GetValue()));
1270 Вызывает MaterialPtr->SetLabel(*DatasmithLabel)
1271 Вызывает MaterialPtr->SetMaterialType(EDatasmithReferenceMaterialType::Opaque)
1274 Объявляет — bool bUseColor = InC4DMaterialPtr->GetChannelState(CHANNEL_COLOR);
1275 Вызывает AddBoolToMaterial(MaterialPtr, TEXT("Use_Color"), bUseColor)
1276 Если (bUseColor)
1278   Объявляет — FLinearColor Color = FLinearColor(MelangeGetLayerColor(InC4DMaterialPtr, cineware::MATERIAL_COLOR_COLOR, cineware::MATERIAL_COLOR_BRIGHTNESS));
1279   Вызывает AddColorToMaterial(MaterialPtr, TEXT("Color"), Color)
1281   Объявляет — cineware::BaseList2D* MaterialShader = MelangeGetLink(InC4DMaterialPtr, cineware::MATERIAL_COLOR_SHADER);
1282   Объявляет — FString TextureFilePath = GetBaseShaderTextureFilePath(MaterialShader);
1283   Объявляет — TSharedPtr<IDatasmithTextureElement> ColorMap = ImportTexture(TextureFilePath, EDatasmithTextureMode::Diffuse);
1284   Вызывает AddTextureToMaterial(MaterialPtr, TEXT("ColorMap"), ColorMap)
1286   Объявляет — bool bUseColorMap = !TextureFilePath.IsEmpty();
1287   Вызывает AddBoolToMaterial(MaterialPtr, TEXT("Use_ColorMap"), bUseColorMap)
1288   Если (bUseColorMap)
1290     Вызывает AddFloatToMaterial(MaterialPtr, TEXT("Exposure"), 0)
1293     Объявляет — int32 MixingTypeId = MelangeGetInt32(InC4DMaterialPtr, cineware::MATERIAL_COLOR_TEXTUREMIXING);
1294     Выбор ветви — switch (MixingTypeId)
1296       Ветка cineware::MATERIAL_TEXTUREMIXING_ADD
1297         Вызывает AddBoolToMaterial(MaterialPtr, TEXT("MixMode_Add"), true)
1298         Выходит из ближайшего цикла или switch — break;
1299       Ветка cineware::MATERIAL_TEXTUREMIXING_SUBTRACT
1300         Вызывает AddBoolToMaterial(MaterialPtr, TEXT("MixMode_Subtract"), true)
1301         Выходит из ближайшего цикла или switch — break;
1302       Ветка cineware::MATERIAL_TEXTUREMIXING_MULTIPLY
1303         Вызывает AddBoolToMaterial(MaterialPtr, TEXT("MixMode_Multiply"), true)
1304         Выходит из ближайшего цикла или switch — break;
1305       Ветка default
1306         Вызывает AddBoolToMaterial(MaterialPtr, TEXT("MixMode_Normal"), true)
1307         Выходит из ближайшего цикла или switch — break;
1310     Объявляет — float MixStrength = MelangeGetFloat(InC4DMaterialPtr, cineware::MATERIAL_COLOR_TEXTURESTRENGTH);
1311     Вызывает AddFloatToMaterial(MaterialPtr, TEXT("Mix_Strength"), MixStrength)
1316 Объявляет — bool bUseEmissive = InC4DMaterialPtr->GetChannelState(CHANNEL_LUMINANCE);
1317 Вызывает AddBoolToMaterial(MaterialPtr, TEXT("Use_Emissive"), bUseEmissive)
1318 Если (bUseEmissive)
1320   Объявляет — float EmissiveGlowStrength = MelangeGetFloat(InC4DMaterialPtr, cineware::MATERIAL_LUMINANCE_BRIGHTNESS);
1321   Вызывает AddFloatToMaterial(MaterialPtr, TEXT("Emissive_Glow_Strength"), EmissiveGlowStrength)
1323   Объявляет — FLinearColor EmissiveColor = FLinearColor(MelangeGetColor(InC4DMaterialPtr, cineware::MATERIAL_LUMINANCE_COLOR));
1324   Вызывает AddColorToMaterial(MaterialPtr, TEXT("Emissive_Color"), EmissiveColor)
1326   Объявляет — cineware::BaseList2D* LuminanceShader = MelangeGetLink(InC4DMaterialPtr, cineware::MATERIAL_LUMINANCE_SHADER);
1327   Объявляет — FString LuminanceFilePath = GetBaseShaderTextureFilePath(LuminanceShader);
1328   Объявляет — TSharedPtr<IDatasmithTextureElement> EmissiveMap = ImportTexture(LuminanceFilePath, EDatasmithTextureMode::Other);
1329   Вызывает AddTextureToMaterial(MaterialPtr, TEXT("Emissive_Map"), EmissiveMap)
1331   Объявляет — bool bUseEmissiveMap = !LuminanceFilePath.IsEmpty();
1332   Вызывает AddBoolToMaterial(MaterialPtr, TEXT("Use_EmissiveMap"), bUseEmissiveMap)
1333   Если (bUseEmissiveMap)
1335     Объявляет — float EmissiveMapExposure = MelangeGetFloat(InC4DMaterialPtr, cineware::MATERIAL_LUMINANCE_TEXTURESTRENGTH);
1336     Вызывает AddFloatToMaterial(MaterialPtr, TEXT("Emissive_Map_Exposure"), EmissiveMapExposure)
1341 Объявляет — bool bUseTransparency = InC4DMaterialPtr->GetChannelState(CHANNEL_TRANSPARENCY);
1342 Вызывает AddBoolToMaterial(MaterialPtr, TEXT("Use_Transparency"), bUseTransparency)
1343 Если (bUseTransparency)
1345   Вызывает MaterialPtr->SetMaterialType(EDatasmithReferenceMaterialType::Transparent)
1347   Объявляет — cineware::BaseList2D* TransparencyShader = MelangeGetLink(InC4DMaterialPtr, cineware::MATERIAL_TRANSPARENCY_SHADER);
1348   Объявляет — FString TransparencyMapPath = GetBaseShaderTextureFilePath(TransparencyShader);
1349   Объявляет — TSharedPtr<IDatasmithTextureElement> TransparencyMap = ImportTexture(TransparencyMapPath, EDatasmithTextureMode::Other);
1350   Вызывает AddTextureToMaterial(MaterialPtr, TEXT("Transparency_Map"), TransparencyMap)
1352   Объявляет — bool bUseTransparencyMap = !TransparencyMapPath.IsEmpty();
1353   Вызывает AddBoolToMaterial(MaterialPtr, TEXT("Use_TransparencyMap"), bUseTransparencyMap)
1354   Если (bUseTransparencyMap)
1356     Объявляет — float TextureStrength = MelangeGetFloat(InC4DMaterialPtr, cineware::MATERIAL_TRANSPARENCY_TEXTURESTRENGTH);
1357     Вызывает AddFloatToMaterial(MaterialPtr, TEXT("TransparencyMap_Amount"), TextureStrength)
1359   Иначе
1361     Объявляет — float BrightnessValue = MelangeGetFloat(InC4DMaterialPtr, cineware::MATERIAL_TRANSPARENCY_BRIGHTNESS);
1362     Объявляет — FVector3f TransparencyColor = (FVector3f)MelangeGetVector(InC4DMaterialPtr, cineware::MATERIAL_TRANSPARENCY_COLOR);
1365     Вызывает AddFloatToMaterial(MaterialPtr, TEXT("Transparency_Amount"), BrightnessValue * TransparencyColor.X * TransparencyColor.Y * TransparencyColor.Z)
1368   Объявляет — float TransparencyRefraction = MelangeGetFloat(InC4DMaterialPtr, cineware::MATERIAL_TRANSPARENCY_REFRACTION);
1369   Вызывает AddFloatToMaterial(MaterialPtr, TEXT("Transparency_Refraction"), TransparencyRefraction)
1372 Объявляет — cineware::GeData C4DData;
1375 Объявляет — bool bUseSpecular = InC4DMaterialPtr->GetChannelState(CHANNEL_REFLECTION);
1376 Вызывает AddBoolToMaterial(MaterialPtr, TEXT("Use_Specular"), bUseSpecular)
1377 Если (bUseSpecular)
1379   Объявляет — cineware::Int32 ReflectionLayerCount = InC4DMaterialPtr->GetReflectionLayerCount();
1380   Если (ReflectionLayerCount > 0)
1382     Объявляет — bool bUseReflectionColor = false;
1385     Объявляет — FVector ReflectionColor(0, 0, 0);
1386     Цикл — for (int32 LayerIndex = ReflectionLayerCount - 1; LayerIndex >= 0; --LayerIndex)
1388       Объявляет — cineware::ReflectionLayer* ReflectionLayer = InC4DMaterialPtr->GetReflectionLayerIndex(LayerIndex);
1389       Если (ReflectionLayer == nullptr)
1391         Переходит к следующей итерации — continue;
1394       Объявляет — cineware::Int32 ReflectionLayerBaseId = ReflectionLayer->GetDataID();
1395       Объявляет — cineware::Int32 ReflectionLayerFlags = ReflectionLayer->GetFlags();
1398       Объявляет — int32 LayerType = MelangeGetInt32(InC4DMaterialPtr, ReflectionLayerBaseId+REFLECTION_LAYER_MAIN_DISTRIBUTION);
1399       Если (LayerType == REFLECTION_DISTRIBUTION_SPECULAR_PHONG || LayerType == REFLECTION_DISTRIBUTION_SPECULAR_BLINN || LayerType == REFLECTION_DISTRIBUTION_IRAWAN)
1401         Переходит к следующей итерации — continue;
1405       Если (ReflectionLayerFlags & REFLECTION_FLAG_ACTIVE)
1408         Объявляет — int32 BlendMode = MelangeGetInt32(InC4DMaterialPtr, ReflectionLayerBaseId+REFLECTION_LAYER_MAIN_BLEND_MODE);
1411         Объявляет — float Opacity = MelangeGetFloat(InC4DMaterialPtr, ReflectionLayerBaseId+REFLECTION_LAYER_MAIN_OPACITY);
1413         Записывает в bUseReflectionColor значение true
1414         Объявляет — FVector LayerColor = MelangeGetLayerColor(InC4DMaterialPtr, ReflectionLayerBaseId + REFLECTION_LAYER_COLOR_COLOR, ReflectionLayerBaseId + REFLECTION_LAYER_COLOR_BRIGHTNESS);
1419         Объявляет — cineware::Int32 FresnelMode = InC4DMaterialPtr->GetParameter(ReflectionLayerBaseId + REFLECTION_LAYER_FRESNEL_MODE, C4DData) ? C4DData.GetInt32() : REFLECTION_FRESNEL_NONE;
1420         Выбор ветви — switch (FresnelMode)
1422           Ветка REFLECTION_FRESNEL_NONE
1423             Обновляет Opacity операцией *= с 1.0f
1424             Выходит из ближайшего цикла или switch — break;
1425           Ветка REFLECTION_FRESNEL_DIELECTRIC
1426             Обновляет Opacity операцией *= с 0.0f
1427             Выходит из ближайшего цикла или switch — break;
1428           Ветка REFLECTION_FRESNEL_CONDUCTOR
1429             Обновляет Opacity операцией *= с 0.4f
1430             Выходит из ближайшего цикла или switch — break;
1431           Ветка default
1432             Выходит из ближайшего цикла или switch — break;
1436         Если (BlendMode == 0)
1438           Записывает в ReflectionColor значение LayerColor * Opacity + ReflectionColor * (1 - Opacity)
1441         Иначе
1441           Если (BlendMode == 1)
1443             Записывает в ReflectionColor значение LayerColor * Opacity + ReflectionColor
1448     Вызывает AddBoolToMaterial(MaterialPtr, TEXT("Use_ReflectionColor"), bUseReflectionColor)
1449     Если (bUseReflectionColor)
1452       Объявляет — float GlobalReflection = static_cast<float>(MelangeGetDouble(InC4DMaterialPtr, REFLECTION_LAYER_GLOBAL_REFLECTION));
1453       Объявляет — float GlobalSpecular = static_cast<float>(MelangeGetDouble(InC4DMaterialPtr, REFLECTION_LAYER_GLOBAL_SPECULAR));
1458       Объявляет — float ReflectionChannelColorWeight = (GlobalReflection * 0.75f + GlobalSpecular * 0.25f);
1459       Вызывает AddFloatToMaterial(MaterialPtr, TEXT("ReflectionColor_Strength"), ReflectionChannelColorWeight)
1460       Вызывает AddColorToMaterial(MaterialPtr, TEXT("ReflectionColor"), FLinearColor(ReflectionColor))
1464     Объявляет — cineware::ReflectionLayer* ReflectionLayer = InC4DMaterialPtr->GetReflectionLayerIndex(0);
1466     Объявляет — bool bUseReflectance = (ReflectionLayer != nullptr);
1467     Вызывает AddBoolToMaterial(MaterialPtr, TEXT("Use_Reflectance"), bUseReflectance)
1468     Если (bUseReflectance)
1470       Объявляет — cineware::Int32 ReflectionLayerBaseId = ReflectionLayer->GetDataID();
1472       Объявляет — float SpecularStrength = MelangeGetFloat(InC4DMaterialPtr, ReflectionLayerBaseId + REFLECTION_LAYER_MAIN_VALUE_SPECULAR);
1473       Вызывает AddFloatToMaterial(MaterialPtr, TEXT("Specular_Strength"), SpecularStrength)
1475       Объявляет — cineware::BaseList2D* RoughnessShader = MelangeGetLink(InC4DMaterialPtr, ReflectionLayerBaseId + REFLECTION_LAYER_MAIN_SHADER_ROUGHNESS);
1476       Объявляет — FString RoughnessMapPath = GetBaseShaderTextureFilePath(RoughnessShader);
1477       Объявляет — TSharedPtr<IDatasmithTextureElement> RoughnessMap1 = ImportTexture(RoughnessMapPath, EDatasmithTextureMode::Diffuse);
1478       Вызывает AddTextureToMaterial(MaterialPtr, TEXT("RoughnessMap1"), RoughnessMap1)
1480       Объявляет — bool bUseRoughnessMap = !RoughnessMapPath.IsEmpty();
1481       Вызывает AddBoolToMaterial(MaterialPtr, TEXT("Use_RoughnessMap"), bUseRoughnessMap)
1482       Если (bUseRoughnessMap)
1484         Объявляет — float RoughnessMapStrength = MelangeGetFloat(InC4DMaterialPtr, ReflectionLayerBaseId + REFLECTION_LAYER_MAIN_VALUE_ROUGHNESS);
1485         Вызывает AddFloatToMaterial(MaterialPtr, TEXT("RoughnessMap1_Strength"), RoughnessMapStrength)
1487       Иначе
1489         Объявляет — float RoughnessStrength = MelangeGetFloat(InC4DMaterialPtr, cineware::MATERIAL_SPECULAR_WIDTH /*appears to be the computed roughness*/);
1490         Вызывает AddFloatToMaterial(MaterialPtr, TEXT("Roughness_Strength"), RoughnessStrength)
1493       Объявляет — int32 FresnelMode = MelangeGetInt32(InC4DMaterialPtr, ReflectionLayerBaseId + REFLECTION_LAYER_FRESNEL_MODE);
1495       Объявляет — bool bUseMetalic = (FresnelMode == REFLECTION_FRESNEL_CONDUCTOR);
1496       Вызывает AddBoolToMaterial(MaterialPtr, TEXT("Use_Metalic"), bUseMetalic)
1497       Если (bUseMetalic)
1499         Вызывает AddFloatToMaterial(MaterialPtr, TEXT("Metalic_Amount"), 0.5f)
1501         Объявляет — cineware::BaseList2D* MetallicShader = MelangeGetLink(InC4DMaterialPtr, ReflectionLayerBaseId + REFLECTION_LAYER_TRANS_TEXTURE);
1502         Объявляет — FString MetallicMapPath = GetBaseShaderTextureFilePath(MetallicShader);
1503         Объявляет — TSharedPtr<IDatasmithTextureElement> MetalicMap = ImportTexture(MetallicMapPath, EDatasmithTextureMode::Specular);
1504         Вызывает AddTextureToMaterial(MaterialPtr, TEXT("MetalicMap"), MetalicMap)
1506         Объявляет — bool bUseMetalicMap = !MetallicMapPath.IsEmpty();
1507         Вызывает AddBoolToMaterial(MaterialPtr, TEXT("Use_MetalicMap"), bUseMetalicMap)
1514 Объявляет — bool bUseAO = InC4DMaterialPtr->GetChannelState(CHANNEL_DIFFUSION);
1515 Вызывает AddBoolToMaterial(MaterialPtr, TEXT("Use_AO"), bUseAO)
1516 Если (bUseAO)
1518   Объявляет — cineware::BaseList2D* DiffusionShader = MelangeGetLink(InC4DMaterialPtr, cineware::MATERIAL_DIFFUSION_SHADER);
1519   Объявляет — FString AOMapPath = GetBaseShaderTextureFilePath(DiffusionShader);
1520   Объявляет — TSharedPtr<IDatasmithTextureElement> AOMap = ImportTexture(AOMapPath, EDatasmithTextureMode::Diffuse);
1521   Вызывает AddTextureToMaterial(MaterialPtr, TEXT("AO_Map"), AOMap)
1523   Если (!AOMapPath.IsEmpty())
1525     Объявляет — float AOStrength = MelangeGetFloat(InC4DMaterialPtr, cineware::MATERIAL_DIFFUSION_TEXTURESTRENGTH);
1526     Вызывает AddFloatToMaterial(MaterialPtr, TEXT("AO_Strength"), AOStrength)
1531 Объявляет — bool bUseAlpha = !bUseTransparency && InC4DMaterialPtr->GetChannelState(CHANNEL_ALPHA);
1532 Вызывает AddBoolToMaterial(MaterialPtr, TEXT("Use_Alpha"), bUseAlpha)
1533 Если (bUseAlpha)
1535   Вызывает MaterialPtr->SetMaterialType(EDatasmithReferenceMaterialType::CutOut)
1537   Объявляет — cineware::BaseList2D* AlphaShader = MelangeGetLink(InC4DMaterialPtr, cineware::MATERIAL_ALPHA_SHADER);
1538   Объявляет — FString AlphaMapPath = GetBaseShaderTextureFilePath(AlphaShader);
1539   Объявляет — TSharedPtr<IDatasmithTextureElement> AlphaMap = ImportTexture(AlphaMapPath, EDatasmithTextureMode::Diffuse);
1540   Вызывает AddTextureToMaterial(MaterialPtr, TEXT("Alpha_Map"), AlphaMap)
1542   Объявляет — bool bUseAlphaInvert = MelangeGetBool(InC4DMaterialPtr, cineware::MATERIAL_ALPHA_INVERT);
1543   Вызывает AddBoolToMaterial(MaterialPtr, TEXT("Use_Alpha_Invert"), bUseAlphaInvert)
1547 Объявляет — bool bUseNormal = InC4DMaterialPtr->GetChannelState(CHANNEL_NORMAL);
1548 Вызывает AddBoolToMaterial(MaterialPtr, TEXT("Use_Normal"), bUseNormal)
1549 Если (bUseNormal)
1551   Объявляет — cineware::BaseList2D* NormalShader = MelangeGetLink(InC4DMaterialPtr, cineware::MATERIAL_NORMAL_SHADER);
1552   Объявляет — FString NormalMapPath = GetBaseShaderTextureFilePath(NormalShader);
1553   Объявляет — TSharedPtr<IDatasmithTextureElement> NormalMap = ImportTexture(NormalMapPath, EDatasmithTextureMode::Normal);
1554   Вызывает AddTextureToMaterial(MaterialPtr, TEXT("Normal_Map"), NormalMap)
1556   Если (!NormalMapPath.IsEmpty())
1558     Объявляет — float NormalMapStrength = MelangeGetFloat(InC4DMaterialPtr, cineware::MATERIAL_NORMAL_STRENGTH);
1559     Вызывает AddFloatToMaterial(MaterialPtr, TEXT("Normal_Strength"), NormalMapStrength)
1563 Вызывает DatasmithScene->AddMaterial(MaterialPtr)
1564 Возвращает MaterialPtr
```

<a id="sym-190794"></a>

## FDatasmithC4DImporter::ImportSimpleColorMaterial

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 1567 · function

```
TSharedPtr<IDatasmithMaterialInstanceElement> FDatasmithC4DImporter::ImportSimpleColorMaterial(cineware::BaseObject * Object,int32 UseColor)
```

AST · строки 1567–1612

```
1569 Объявляет — TOptional<FString> DatasmithName = GetMelangeBaseList2dID(Object);
1570 Если (!DatasmithName)
1572   Возвращает TSharedPtr<IDatasmithMaterialInstanceElement>()
1574 Объявляет — FString DatasmithLabel = FDatasmithUtils::SanitizeObjectName(MelangeObjectName(Object) + TEXT("_DisplayColor"));
1576 Объявляет — FVector DisplayColor{1.0f, 1.0f, 1.0f};
1577 Если (UseColor == cineware::ID_BASEOBJECT_USECOLOR_AUTOMATIC || UseColor == cineware::ID_BASEOBJECT_USECOLOR_ALWAYS)
1579   Записывает в DisplayColor значение MelangeGetColor(Object, cineware::ID_BASEOBJECT_COLOR)
1581 Иначе
1581   Если (UseColor == cineware::ID_BASEOBJECT_USECOLOR_LAYER)
1583     Если (cineware::LayerObject* LayerObject = static_cast<cineware::LayerObject*>(MelangeGetLink(Object, cineware::ID_LAYER_LINK)))
1585       Записывает в DisplayColor значение MelangeGetColor(LayerObject, cineware::ID_LAYER_COLOR)
1587     Иначе
1589       Записывает в DisplayColor значение GetDocumentDefaultColor()
1593 Объявляет — FString MaterialHash = TEXT("DisplayColor_") + LexToString(GetTypeHash(DisplayColor));
1595 Объявляет — TSharedPtr<IDatasmithMaterialInstanceElement>& Material = MaterialNameToMaterialElement.FindOrAdd(MaterialHash);
1596 Если (Material.IsValid())
1598   Возвращает Material
1601 Записывает в Material значение FDatasmithSceneFactory::CreateMaterialInstance(*(DatasmithName.GetValue()))
1602 Вызывает Material->SetLabel(*DatasmithLabel)
1603 Вызывает Material->SetMaterialType(EDatasmithReferenceMaterialType::Opaque)
1606 Вызывает AddColorToMaterial(Material, TEXT("Color"), FLinearColor(DisplayColor))
1607 Вызывает AddBoolToMaterial(Material, TEXT("Use_Color"), true)
1608 Вызывает AddBoolToMaterial(Material, TEXT("Use_ColorMap"), false)
1610 Вызывает DatasmithScene->AddMaterial(Material)
1611 Возвращает Material
```

<a id="sym-190795"></a>

## FDatasmithC4DImporter::ImportMaterialHierarchy

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 1614 · function

```
bool FDatasmithC4DImporter::ImportMaterialHierarchy(cineware::BaseMaterial * InC4DMaterialPtr)
```

AST · строки 1614–1635

```
1617 Вызывает MaterialNameToMaterialElement.Empty()
1619 Цикл — for (; InC4DMaterialPtr; InC4DMaterialPtr = InC4DMaterialPtr->GetNext())
1621   Если (InC4DMaterialPtr->GetType() == Mmaterial)
1623     Если (TSharedPtr<IDatasmithMaterialInstanceElement> DatasmithMaterial = ImportMaterial(static_cast<cineware::Material*>(InC4DMaterialPtr)))
1625       Вызывает MaterialNameToMaterialElement.Add(DatasmithMaterial->GetName(), DatasmithMaterial)
1627     Иначе
1629       Возвращает false
1634 Возвращает true
```

<a id="sym-190796"></a>

## FDatasmithC4DImporter::CustomizeMaterial

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 1637 · function

```
FString FDatasmithC4DImporter::CustomizeMaterial(const FString & InMaterialID,const FString & InMeshID,cineware::TextureTag * InTextureTag)
```

AST · строки 1637–1679

```
1639 Объявляет — FString CustomMaterialID = InMaterialID + InMeshID;
1641 Если (MaterialNameToMaterialElement.Contains(CustomMaterialID))
1643   Возвращает CustomMaterialID
1646 Если (MaterialNameToMaterialElement.Contains(InMaterialID))
1648   Объявляет — cineware::GeData Data;
1649   Объявляет — float OffsetX = MelangeGetFloat(InTextureTag, cineware::TEXTURETAG_OFFSETX);
1650   Объявляет — float OffsetY = MelangeGetFloat(InTextureTag, cineware::TEXTURETAG_OFFSETY);
1651   Объявляет — float TilesX = MelangeGetFloat(InTextureTag, cineware::TEXTURETAG_TILESX);
1652   Объявляет — float TilesY = MelangeGetFloat(InTextureTag, cineware::TEXTURETAG_TILESY);
1654   Если (OffsetX != 0.0F || OffsetY != 0.0F || TilesX != 1.0F || TilesY != 1.0F)
1656     Объявляет — TSharedPtr<IDatasmithMaterialInstanceElement> CustomizedMaterial = FDatasmithSceneFactory::CreateMaterialInstance(*CustomMaterialID);
1659     Объявляет — TSharedPtr<IDatasmithMaterialInstanceElement> OriginalMaterial = MaterialNameToMaterialElement[InMaterialID];
1660     Цикл — for (int32 PropertyIndex = 0; PropertyIndex < OriginalMaterial->GetPropertiesCount(); ++PropertyIndex)
1662       Вызывает CustomizedMaterial->AddProperty(OriginalMaterial->GetProperty(PropertyIndex))
1664     Вызывает CustomizedMaterial->SetLabel(OriginalMaterial->GetLabel())
1666     Вызывает AddFloatToMaterial(CustomizedMaterial, TEXT("Offset_U"), OffsetX)
1667     Вызывает AddFloatToMaterial(CustomizedMaterial, TEXT("Offset_V"), OffsetY)
1668     Вызывает AddFloatToMaterial(CustomizedMaterial, TEXT("Tile_U"), TilesX)
1669     Вызывает AddFloatToMaterial(CustomizedMaterial, TEXT("Tile_V"), TilesY)
1671     Вызывает MaterialNameToMaterialElement.Add(CustomMaterialID, CustomizedMaterial)
1673     Вызывает DatasmithScene->AddMaterial(CustomizedMaterial)
1674     Возвращает CustomMaterialID
1678 Возвращает InMaterialID
```

<a id="sym-190797"></a>

## FDatasmithC4DImporter::GetCustomizedMaterialAssignment

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 1681 · function

```
TMap<int32,FString> FDatasmithC4DImporter::GetCustomizedMaterialAssignment(const FString & DatasmithMeshName,const TArray<cineware::TextureTag * > & TextureTags)
```

AST · строки 1681–1706

```
1683 Объявляет — TMap<int32, FString> SlotToMaterialName;
1687 Цикл — for (int32 SlotIndex = 0; SlotIndex < TextureTags.Num(); ++SlotIndex)
1689   Объявляет — cineware::TextureTag* Tag = TextureTags[SlotIndex];
1691   Объявляет — FString CustomizedMaterialName;
1692   Объявляет — cineware::BaseList2D* TextureMaterial = Tag ? MelangeGetLink(Tag, cineware::TEXTURETAG_MATERIAL) : nullptr;
1693   Если (TextureMaterial)
1696     Если (TOptional<FString> MaterialID = GetMelangeBaseList2dID(TextureMaterial))
1698       Записывает в CustomizedMaterialName значение CustomizeMaterial(MaterialID.GetValue(), DatasmithMeshName, Tag)
1702   Вызывает SlotToMaterialName.Add(SlotIndex, CustomizedMaterialName)
1705 Возвращает SlotToMaterialName
```

<a id="sym-190798"></a>

## FDatasmithC4DImporter::ImportPolygon

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 1708 · function

```
TSharedPtr<IDatasmithMeshActorElement> FDatasmithC4DImporter::ImportPolygon(cineware::PolygonObject * PolyObject,const FString & DatasmithActorName,const FString & DatasmithActorLabel,const TArray<cineware::TextureTag * > & TextureTags)
```

AST · строки 1708–1810

```
1710 Объявляет — FMD5Hash PolygonHash = ComputePolygonDataHash(PolyObject);
1711 Объявляет — FString HashString = BytesToHex(PolygonHash.GetBytes(), PolygonHash.GetSize());
1713 Объявляет — TOptional<FString> MelangeID = MelangeObjectID(PolyObject);
1714 Если (!MelangeID.IsSet())
1716   Возвращает nullptr
1718 Объявляет — const FString& DatasmithMeshName = MelangeID.GetValue();
1720 Объявляет — IDatasmithMeshElement* ResultMeshElement = nullptr;
1721 Если (TSharedRef<IDatasmithMeshElement>* PreviousMesh = PolygonHashToMeshElement.Find(HashString))
1723   Записывает в ResultMeshElement значение &PreviousMesh->Get()
1725 Иначе
1727   Объявляет — TSharedPtr<IDatasmithMeshElement> MeshElement = ImportMesh(PolyObject, *DatasmithMeshName, DatasmithActorLabel);
1728   Записывает в ResultMeshElement значение MeshElement.Get()
1733   Вызывает ResultMeshElement->SetFileHash(PolygonHash)
1735   Вызывает PolygonHashToMeshElement.Add(HashString, MeshElement.ToSharedRef())
1738 Объявляет — TSharedPtr<IDatasmithMeshActorElement> MeshActorElement = FDatasmithSceneFactory::CreateMeshActor(*DatasmithActorName);
1739 Вызывает MeshActorElement->SetLabel(*DatasmithActorLabel)
1740 Вызывает MeshActorElement->SetStaticMeshPathName(ResultMeshElement->GetName())
1743 Объявляет — bool bMeshHasMaterialAssignments = false;
1744 Цикл — for ( int32 SlotIndex = 0; SlotIndex < ResultMeshElement->GetMaterialSlotCount(); ++SlotIndex )
1746   Объявляет — TSharedPtr<IDatasmithMaterialIDElement> SlotIDElement = ResultMeshElement->GetMaterialSlotAt(SlotIndex);
1747   Если ( !SlotIDElement.IsValid() )
1749     Переходит к следующей итерации — continue;
1752   Если ( ResultMeshElement->GetMaterial( SlotIDElement->GetId() ) != nullptr )
1754     Записывает в bMeshHasMaterialAssignments значение true
1755     Выходит из ближайшего цикла или switch — break;
1759 Объявляет — const int32 UseColor = MelangeGetInt32(PolyObject, cineware::ID_BASEOBJECT_USECOLOR);
1762 Объявляет — TMap<int32, FString> SlotIndexToMaterialName = GetCustomizedMaterialAssignment(DatasmithMeshName, TextureTags);
1763 Перебор — for (const TPair<int32, FString>& Pair : SlotIndexToMaterialName)
1765   Объявляет — int32 SlotIndex = Pair.Key;
1766   Объявляет — FString MaterialName = Pair.Value;
1769   Объявляет — TSharedPtr<IDatasmithMaterialInstanceElement> TargetMaterial = nullptr;
1770   Если (UseColor == cineware::ID_BASEOBJECT_USECOLOR_ALWAYS || UseColor == cineware::ID_BASEOBJECT_USECOLOR_LAYER)
1772     Записывает в TargetMaterial значение ImportSimpleColorMaterial(PolyObject, UseColor)
1774   Иначе
1774     Если (UseColor == cineware::ID_BASEOBJECT_USECOLOR_AUTOMATIC)
1776       Если (MaterialName.IsEmpty())
1778         Записывает в TargetMaterial значение ImportSimpleColorMaterial(PolyObject, UseColor)
1780       Иначе
1782         Объявляет — TSharedPtr<IDatasmithMaterialInstanceElement>* FoundMaterial = MaterialNameToMaterialElement.Find(MaterialName);
1783         Если (FoundMaterial && FoundMaterial->IsValid())
1785           Записывает в TargetMaterial значение *FoundMaterial
1791   Если (TargetMaterial.IsValid())
1793     Записывает в MaterialName значение TargetMaterial->GetName()
1798   Объявляет — TSharedRef<IDatasmithMaterialIDElement> MaterialIDElement = FDatasmithSceneFactory::CreateMaterialId(*MaterialName);
1799   Вызывает MaterialIDElement->SetId(SlotIndex)
1800   Вызывает MeshActorElement->AddMaterialOverride(MaterialIDElement)
1803   Если (!bMeshHasMaterialAssignments || MaterialName.IsEmpty())
1805     Вызывает ResultMeshElement->SetMaterial(*MaterialName, SlotIndex)
1809 Возвращает MeshActorElement
```

<a id="sym-190799"></a>

## MarkActorsAsParticlesRecursive

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 1812 · function

```
void MarkActorsAsParticlesRecursive(cineware::BaseObject * ActorObject,TSet<cineware::BaseObject * > & ParticleActors)
```

AST · строки 1812–1823

```
1814 Если (ActorObject == nullptr)
1816   Завершает вызов без значения
1819 Вызывает ParticleActors.Add(ActorObject)
1821 Вызывает MarkActorsAsParticlesRecursive(ActorObject->GetDown(), ParticleActors)
1822 Вызывает MarkActorsAsParticlesRecursive(ActorObject->GetNext(), ParticleActors)
```

<a id="sym-190800"></a>

## FDatasmithC4DImporter::MarkActorsAsParticles

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 1825 · function

```
void FDatasmithC4DImporter::MarkActorsAsParticles(cineware::BaseObject * EmitterObject,cineware::BaseObject * EmittersCache)
```

AST · строки 1825–1838

```
1827 Если (EmitterObject == nullptr || EmittersCache == nullptr)
1829   Завершает вызов без значения
1833 Объявляет — cineware::GeData Data;
1834 Если (EmitterObject->GetParameter(cineware::PARTICLEOBJECT_SHOWOBJECTS, Data) && Data.GetType() == cineware::DA_LONG && Data.GetBool())
1836   Вызывает MarkActorsAsParticlesRecursive(EmittersCache->GetDown(), ParticleActors)
```

<a id="sym-190801"></a>

## __anon48acad5b0411::AddFrameValueToAnimMap

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 1844 · function

```
void __anon48acad5b0411::AddFrameValueToAnimMap(cineware::BaseObject * Object,int32 FrameNumber,int32 TransformVectorIndex,EDatasmithTransformType TransformType,cineware::Float FrameValue,cineware::Int32 MelangeTransformType,FVector & InitialSize,TMap<int32,TMap<EDatasmithTransformType,FVector>> & TransformFrames,TMap<EDatasmithTransformType,FVector> InitialValues)
```

AST · строки 1844–1885

```
1856 Объявляет — TMap<EDatasmithTransformType, FVector>* FrameValues = TransformFrames.Find(FrameNumber);
1857 Если (!FrameValues)
1859   Записывает в FrameValues значение &TransformFrames.Add(FrameNumber)
1861 Объявляет — FVector* TransformValues = FrameValues->Find(TransformType);
1862 Если (!TransformValues)
1864   Записывает в TransformValues значение &FrameValues->Add(TransformType)
1865   Записывает в *TransformValues значение *InitialValues.Find(TransformType)
1867 Объявляет — float Value = static_cast<float>(FrameValue);
1868 Если (TransformType == EDatasmithTransformType::Scale)
1870   Если (MelangeTransformType == 1100)
1873     Если (InitialSize[TransformVectorIndex] == 0)
1875       Записывает в InitialSize[TransformVectorIndex] значение Value
1876       Записывает в Value значение 1.0
1878     Иначе
1880       Обновляет Value операцией /= с (float)InitialSize[TransformVectorIndex]
1884 Записывает в (*TransformValues)[TransformVectorIndex] значение Value
```

<a id="sym-190802"></a>

## FDatasmithC4DImporter::ImportAnimations

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 1888 · function

```
void FDatasmithC4DImporter::ImportAnimations(TSharedPtr<IDatasmithActorElement> ActorElement)
```

AST · строки 1888–2348

```
1890 Объявляет — cineware::BaseObject* Object = *ActorElementToAnimationSources.Find(ActorElement.Get());
1891 Объявляет — cineware::Int32 ObjectType = Object->GetType();
1893 Объявляет — TMap<EDatasmithTransformType, FVector> InitialValues;
1894 Объявляет — cineware::Vector MelangeRotation = Object->GetRelRot();
1895 Записывает в InitialValues.Add(EDatasmithTransformType::Rotation) значение FVector(static_cast<float>(MelangeRotation.x), static_cast<float>(MelangeRotation.y), static_cast<float>(MelangeRotation.z))
1896 Записывает в InitialValues.Add(EDatasmithTransformType::Translation) значение MelangeVectorToFVector(Object->GetRelPos())
1897 Записывает в InitialValues.Add(EDatasmithTransformType::Scale) значение MelangeVectorToFVector(Object->GetRelScale())
1899 Объявляет — TMap<int32, TMap<EDatasmithTransformType, FVector>> TransformFrames;
1900 Объявляет — FVector InitialSize(0, 0, 0);
1904 Объявляет — cineware::Matrix WorldToLocal = ~Object->GetUpMg();
1906 Объявляет — cineware::ROTATIONORDER RotationOrder = Object->GetRotationOrder();
1909 Цикл — for(cineware::BaseTag* Tag = Object->GetFirstTag(); Tag; Tag=Tag->GetNext())
1911   Объявляет — cineware::Int32 TagType = Tag->GetType();
1913   Если (TagType == Tcrane && ObjectType == Ocamera)
1915     Объявляет — TSharedRef<FCraneCameraAttributes>* FoundAttributes = CraneCameraToAttributes.Find(Object);
1916     Если (!FoundAttributes)
1918       Вызывает UE_LOGF(LogDatasmithC4DImport, Warning, "Trying to parse animations for crane camera '%ls', but it doesn't have crane camera attributes!", *MelangeObjectName(Object))
1919       Переходит к следующей итерации — continue;
1922     Объявляет — TMap<int32, cineware::CCurve*> CurvesByAttribute;
1924     Объявляет — cineware::BaseTime MinStartTime(FLT_MAX);
1925     Объявляет — cineware::BaseTime MaxEndTime(-FLT_MAX);
1928     Цикл — for (cineware::CTrack* Track = Tag->GetFirstCTrack(); Track; Track = Track->GetNext())
1930       Объявляет — cineware::DescID TrackDescID = Track->GetDescriptionID();
1931       Объявляет — int32 Depth = TrackDescID.GetDepth();
1932       Если (Depth != 1)
1934         Переходит к следующей итерации — continue;
1936       Объявляет — int32 AttributeID = TrackDescID[0].id;
1938       Объявляет — cineware::CCurve* Curve = Track->GetCurve();
1939       Если (!Curve || Curve->GetKeyCount() == 0)
1941         Переходит к следующей итерации — continue;
1944       Записывает в MinStartTime значение FMath::Min(MinStartTime, Curve->GetStartTime())
1945       Записывает в MaxEndTime значение FMath::Max(MaxEndTime, Curve->GetEndTime())
1947       Вызывает CurvesByAttribute.Add(AttributeID, Curve)
1955     Объявляет — int32 FirstFrame = MinStartTime.GetFrame(MelangeFPS);
1956     Объявляет — int32 LastFrame = MaxEndTime.GetFrame(MelangeFPS);
1957     Цикл — for (int32 FrameNumber = FirstFrame; FrameNumber <= LastFrame; ++FrameNumber)
1959       Объявляет — cineware::BaseTime FrameTime = cineware::BaseTime(MinStartTime.Get() + cineware::Float((FrameNumber-FirstFrame) * (1.0 / MelangeFPS)));
1962       Объявляет — FCraneCameraAttributes AttributesForFrame = **FoundAttributes;
1963       Перебор — for (const TPair<int, cineware::CCurve*>& Pair : CurvesByAttribute)
1965         Объявляет — const cineware::CCurve* AttributeCurve = Pair.Value;
1966         Объявляет — const int32& AttributeID = Pair.Key;
1967         Объявляет — double AttributeValue = AttributeCurve->GetValue(FrameTime);
1969         Вызывает AttributesForFrame.SetAttributeByID(AttributeID, AttributeValue)
1976       Записывает в AttributesForFrame.bCompensatePitch значение (*FoundAttributes)->bCompensatePitch
1977       Записывает в AttributesForFrame.bCompensateHeading значение (*FoundAttributes)->bCompensateHeading
1979       Объявляет — FTransform TransformForFrame = CalculateCraneCameraTransform(AttributesForFrame);
1980       Объявляет — FVector Translation = TransformForFrame.GetTranslation();
1981       Объявляет — FVector RotationEuler = TransformForFrame.GetRotation().Euler();
1983       Цикл — for (int32 Component = 0; Component < 3; ++Component)
1985         Вызывает AddFrameValueToAnimMap( Object, FrameNumber, Component, EDatasmithTransformType::Translation, Translation[Component], cineware::ID_BASEOBJECT_REL_POSITION, InitialSize, TransformFrames, InitialValues)
1996         Вызывает AddFrameValueToAnimMap( Object, FrameNumber, Component, EDatasmithTransformType::Rotation, FMath::DegreesToRadians(RotationEuler[Component]), cineware::ID_BASEOBJECT_REL_ROTATION, InitialSize, TransformFrames, InitialValues)
2011   Иначе
2011     Если (TagType == Taligntospline)
2013       Объявляет — cineware::SplineObject* SplineObj = static_cast<cineware::SplineObject*>(MelangeGetLink(Tag, cineware::ALIGNTOSPLINETAG_LINK));
2014       Если (!SplineObj)
2016         Переходит к следующей итерации — continue;
2019       Объявляет — TArray<FRichCurve>* FoundSpline = SplineCurves.Find(SplineObj);
2020       Если (!FoundSpline)
2022         Вызывает UE_LOGF(LogDatasmithC4DImport, Error, "Did not find target spline object '%ls' for %ls's AlignToSpline animation!", *MelangeObjectName(SplineObj), *MelangeObjectName(Object))
2023         Переходит к следующей итерации — continue;
2026       Цикл — for (cineware::CTrack* Track = Tag->GetFirstCTrack(); Track; Track=Track->GetNext())
2028         Объявляет — cineware::DescID TrackDescID = Track->GetDescriptionID();
2030         Объявляет — int32 Depth = TrackDescID.GetDepth();
2031         Если (Depth != 1)
2033           Переходит к следующей итерации — continue;
2036         Объявляет — cineware::Int32 MelangeTransformType = TrackDescID[0].id;
2037         Если (MelangeTransformType != cineware::ALIGNTOSPLINETAG_POSITION)
2039           Переходит к следующей итерации — continue;
2042         Объявляет — cineware::CCurve* Curve = Track->GetCurve();
2043         Если (!Curve)
2045           Переходит к следующей итерации — continue;
2049         Объявляет — cineware::BaseTime StartTime = Curve->GetStartTime();
2050         Объявляет — cineware::BaseTime EndTime = Curve->GetEndTime();
2051         Объявляет — int32 FirstFrame = StartTime.GetFrame(MelangeFPS);
2052         Объявляет — int32 LastFrame = EndTime.GetFrame(MelangeFPS);
2053         Цикл — for (int32 FrameNumber = FirstFrame; FrameNumber <= LastFrame; ++FrameNumber)
2057           Объявляет — float Percent = (float)Curve->GetValue(cineware::BaseTime(StartTime.Get() + cineware::Float((FrameNumber-FirstFrame) * (1.0 / MelangeFPS))));
2060           Объявляет — cineware::Vector Location = WorldToLocal * cineware::Vector((*FoundSpline)[0].Eval(Percent), (*FoundSpline)[1].Eval(Percent), (*FoundSpline)[2].Eval(Percent));
2063           Цикл — for (int32 Component = 0; Component < 3; ++Component)
2065             Объявляет — float ComponentValue = (float)Location[Component];
2066             Вызывает AddFrameValueToAnimMap( Object, FrameNumber, Component, EDatasmithTransformType::Translation, ComponentValue, cineware::ID_BASEOBJECT_REL_POSITION, InitialSize, TransformFrames, InitialValues)
2083 Объявляет — cineware::BaseTime MaxTime(-1.0);
2084 Цикл — for(cineware::CTrack* Track = Object->GetFirstCTrack(); Track; Track=Track->GetNext())
2086   Объявляет — cineware::DescID TrackDescID = Track->GetDescriptionID();
2087   Если (TrackDescID.GetDepth() != 2)
2089     Переходит к следующей итерации — continue;
2092   Если (TrackDescID[1].id != cineware::VECTOR_X && TrackDescID[1].id != cineware::VECTOR_Y && TrackDescID[1].id != cineware::VECTOR_Z)
2094     Переходит к следующей итерации — continue;
2097   Если (cineware::CCurve* Curve = Track->GetCurve())
2099     Записывает в MaxTime значение FMath::Max(MaxTime, Curve->GetEndTime())
2104 Цикл — for(cineware::CTrack* Track = Object->GetFirstCTrack(); Track; Track=Track->GetNext())
2106   Объявляет — cineware::DescID TrackDescID = Track->GetDescriptionID();
2107   Если (TrackDescID.GetDepth() != 2)
2109     Переходит к следующей итерации — continue;
2112   Объявляет — int32 TransformVectorIndex;
2113   Выбор ветви — switch (TrackDescID[1].id)
2115     Ветка cineware::VECTOR_X
2115       Записывает в TransformVectorIndex значение 0
2115       Выходит из ближайшего цикла или switch — break;
2116     Ветка cineware::VECTOR_Y
2116       Записывает в TransformVectorIndex значение 1
2116       Выходит из ближайшего цикла или switch — break;
2117     Ветка cineware::VECTOR_Z
2117       Записывает в TransformVectorIndex значение 2
2117       Выходит из ближайшего цикла или switch — break;
2118     Ветка default
2118       Переходит к следующей итерации — continue;
2121   Объявляет — EDatasmithTransformType TransformType;
2122   Объявляет — cineware::Int32 MelangeTransformType = TrackDescID[0].id;
2123   Выбор ветви — switch (MelangeTransformType)
2125     Ветка cineware::ID_BASEOBJECT_REL_POSITION
2125       Записывает в TransformType значение EDatasmithTransformType::Translation
2125       Выходит из ближайшего цикла или switch — break;
2126     Ветка cineware::ID_BASEOBJECT_REL_ROTATION
2126       Записывает в TransformType значение EDatasmithTransformType::Rotation
2126       Выходит из ближайшего цикла или switch — break;
2127     Ветка 1100
2128     Ветка cineware::ID_BASEOBJECT_REL_SCALE
2128       Записывает в TransformType значение EDatasmithTransformType::Scale
2128       Выходит из ближайшего цикла или switch — break;
2129     Ветка default
2129       Переходит к следующей итерации — continue;
2132   Объявляет — cineware::CCurve* Curve = Track->GetCurve();
2133   Если (!Curve)
2135     Переходит к следующей итерации — continue;
2138   Цикл — for (cineware::Int32 KeyIndex = 0; KeyIndex < Curve->GetKeyCount(); KeyIndex++)
2140     Объявляет — cineware::CKey* CurrentKey = Curve->GetKey(KeyIndex);
2141     Объявляет — cineware::CINTERPOLATION Interpolation = CurrentKey->GetInterpolation();
2143     Объявляет — int32 FrameNumber = CurrentKey->GetTime().GetFrame(MelangeFPS);
2144     Объявляет — cineware::Float FrameValue = CurrentKey->GetValue();
2145     Вызывает AddFrameValueToAnimMap( Object, FrameNumber, TransformVectorIndex, TransformType, FrameValue, MelangeTransformType, InitialSize, TransformFrames, InitialValues)
2156     Если (KeyIndex < Curve->GetKeyCount() - 1)
2159       Объявляет — cineware::CKey* NextKey = Curve->GetKey(KeyIndex+1);
2160       Объявляет — cineware::BaseTime CurrentKeyTime = CurrentKey->GetTime();
2161       Объявляет — cineware::BaseTime NextKeyTime = NextKey->GetTime();
2162       Объявляет — int32 NextKeyFrameNumber = NextKeyTime.GetFrame(MelangeFPS);
2163       Объявляет — int32 FrameCount = NextKeyFrameNumber - FrameNumber;
2164       Объявляет — cineware::Float ElapsedTime = NextKeyTime.Get() - CurrentKeyTime.Get();
2165       Цикл — for (int32 FrameIndex = 1; FrameIndex < FrameCount; FrameIndex++)
2167         Операция — FrameNumber++
2168         Записывает в FrameValue значение Curve->GetValue(cineware::BaseTime(CurrentKeyTime.Get() + ((ElapsedTime / FrameCount) * FrameIndex)))
2169         Вызывает AddFrameValueToAnimMap( Object, FrameNumber, TransformVectorIndex, TransformType, FrameValue, MelangeTransformType, InitialSize, TransformFrames, InitialValues)
2186   Объявляет — cineware::Float LastValue = Curve->GetValue(Curve->GetEndTime());
2187   Объявляет — cineware::Int32 FirstFrameToFill = Curve->GetEndTime().GetFrame(MelangeFPS) + 1;
2188   Объявляет — cineware::Int32 LastFrameToFill = MaxTime.GetFrame(MelangeFPS);
2189   Цикл — for (cineware::Int32 Frame = FirstFrameToFill; Frame <= LastFrameToFill; ++Frame)
2191     Вызывает AddFrameValueToAnimMap( Object, Frame, TransformVectorIndex, TransformType, LastValue, MelangeTransformType, InitialSize, TransformFrames, InitialValues)
2205 Если (TransformFrames.Num() == 0)
2207   Завершает вызов без значения
2211 Вызывает NamesOfActorsToKeep.Add(ActorElement->GetName())
2216 Если (ParticleActors.Contains(Object))
2218   Объявляет — int32 FirstFrameAdded = MAX_int32;
2219   Объявляет — int32 LastFrameAdded = -1;
2220   Перебор — for (const TPair<int32, TMap<EDatasmithTransformType, FVector>>& Pair : TransformFrames)
2222     Записывает в LastFrameAdded значение FMath::Max(LastFrameAdded, Pair.Key)
2223     Записывает в FirstFrameAdded значение FMath::Min(FirstFrameAdded, Pair.Key)
2226   Объявляет — TSharedRef<IDatasmithVisibilityAnimationElement> VisibilityAnimation = FDatasmithSceneFactory::CreateVisibilityAnimation(ActorElement->GetName());
2229   Если (FirstFrameAdded != 0)
2231     Вызывает VisibilityAnimation->AddFrame(FDatasmithVisibilityFrameInfo(0, false))
2235   Вызывает VisibilityAnimation->AddFrame(FDatasmithVisibilityFrameInfo(FirstFrameAdded, true))
2236   Вызывает VisibilityAnimation->AddFrame(FDatasmithVisibilityFrameInfo(LastFrameAdded, true))
2239   Объявляет — cineware::GeData Data;
2240   Если (C4dDocument->GetParameter(cineware::DOCUMENT_MAXTIME, Data) && Data.GetType() == cineware::DA_TIME)
2242     Объявляет — const cineware::BaseTime& Time = Data.GetTime();
2243     Объявляет — int32 LastDocumentFrame = Time.GetFrame(MelangeFPS);
2245     Если (LastFrameAdded < LastDocumentFrame)
2247       Вызывает VisibilityAnimation->AddFrame(FDatasmithVisibilityFrameInfo(LastFrameAdded+1, false))
2251   Вызывает LevelSequence->AddAnimation(VisibilityAnimation)
2254 Объявляет — TSharedRef< IDatasmithTransformAnimationElement > Animation = FDatasmithSceneFactory::CreateTransformAnimation(ActorElement->GetName());
2255 Цикл — for (int32 TransformTypeIndex = 0; TransformTypeIndex < 3; TransformTypeIndex++)
2257   Объявляет — EDatasmithTransformType TransFormType;
2258   Выбор ветви — switch (TransformTypeIndex)
2260     Ветка 0
2260       Записывает в TransFormType значение EDatasmithTransformType::Translation
2260       Выходит из ближайшего цикла или switch — break;
2261     Ветка 1
2261       Записывает в TransFormType значение EDatasmithTransformType::Rotation
2261       Выходит из ближайшего цикла или switch — break;
2262     Ветка default
2262       Записывает в TransFormType значение EDatasmithTransformType::Scale
2265   Объявляет — FVector* LastValue = InitialValues.Find(TransFormType);
2266   Перебор — for (auto& FrameValues : TransformFrames)
2268     Объявляет — FVector* TransformValue = FrameValues.Value.Find(TransFormType);
2269     Если (!TransformValue)
2271       Записывает в TransformValue значение LastValue
2273     Иначе
2275       Записывает в LastValue значение TransformValue
2277     Объявляет — FVector ConvertedValue = *TransformValue;
2278     Если (TransFormType == EDatasmithTransformType::Scale)
2280       Записывает в ConvertedValue значение FVector(TransformValue->X, TransformValue->Z, TransformValue->Y)
2282     Иначе
2282       Если (TransFormType == EDatasmithTransformType::Translation)
2284         Записывает в ConvertedValue значение ConvertMelangeDirection(*TransformValue)
2286       Иначе
2286         Если (TransFormType == EDatasmithTransformType::Rotation)
2289           Объявляет — FVector3f TransformValueCopy = (FVector3f)*TransformValue;
2293           Если (RotationOrder == cineware::ROTATIONORDER_HPB)
2295             Вызывает Swap(TransformValueCopy.X, TransformValueCopy.Y)
2301           Объявляет — FQuat XRot = FQuat(FVector(1, 0, 0), -TransformValueCopy.X);
2302           Объявляет — FQuat YRot = FQuat(FVector(0, 1, 0), TransformValueCopy.Z);
2303           Объявляет — FQuat ZRot = FQuat(FVector(0, 0, 1), -TransformValueCopy.Y);
2308           Вызывает Swap(YRot, ZRot)
2310           Объявляет — FQuat FinalQuat;
2311           Выбор ветви — switch (RotationOrder)
2313             Ветка cineware::ROTATIONORDER_XZYGLOBAL
2314               Записывает в FinalQuat значение YRot * ZRot * XRot
2315               Выходит из ближайшего цикла или switch — break;
2316             Ветка cineware::ROTATIONORDER_XYZGLOBAL
2317               Записывает в FinalQuat значение ZRot * YRot * XRot
2318               Выходит из ближайшего цикла или switch — break;
2319             Ветка cineware::ROTATIONORDER_YZXGLOBAL
2320               Записывает в FinalQuat значение XRot * ZRot * YRot
2321               Выходит из ближайшего цикла или switch — break;
2322             Ветка cineware::ROTATIONORDER_ZYXGLOBAL
2323               Записывает в FinalQuat значение XRot * YRot * ZRot
2324               Выходит из ближайшего цикла или switch — break;
2325             Ветка cineware::ROTATIONORDER_YXZGLOBAL
2326               Записывает в FinalQuat значение ZRot * XRot * YRot
2327               Выходит из ближайшего цикла или switch — break;
2328             Ветка cineware::ROTATIONORDER_ZXYGLOBAL
2329             Ветка cineware::ROTATIONORDER_HPB
2330             Ветка default
2331               Записывает в FinalQuat значение YRot * XRot * ZRot
2332               Выходит из ближайшего цикла или switch — break;
2336           Если (Object->GetType() == Olight || Object->GetType() == Ocamera)
2338             Записывает в FinalQuat значение FinalQuat * FQuat(FVector(0, 0, 1), FMath::DegreesToRadians(-90.0f))
2341           Записывает в ConvertedValue значение FinalQuat.Euler()
2343     Вызывает Animation->AddFrame(TransFormType, FDatasmithTransformFrameInfo(FrameValues.Key, ConvertedValue))
2347 Вызывает LevelSequence->AddAnimation(Animation)
```

<a id="sym-190803"></a>

## FDatasmithC4DImporter::ImportActorHierarchyAnimations

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 2350 · function

```
void FDatasmithC4DImporter::ImportActorHierarchyAnimations(TSharedPtr<IDatasmithActorElement> ActorElement)
```

AST · строки 2350–2359

```
2352 Цикл — for (int32 ChildIndex = 0; ChildIndex < ActorElement->GetChildrenCount(); ++ChildIndex)
2354   Объявляет — TSharedPtr<IDatasmithActorElement> ChildActorElement = ActorElement->GetChild(ChildIndex);
2356   Вызывает ImportAnimations(ChildActorElement)
2357   Вызывает ImportActorHierarchyAnimations(ChildActorElement)
```

<a id="sym-190804"></a>

## FDatasmithC4DImporter::GetDocumentDefaultColor

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 2361 · function

```
FVector FDatasmithC4DImporter::GetDocumentDefaultColor()
```

AST · строки 2361–2381

```
2363 Если (!DefaultDocumentColorLinear.IsSet())
2365   Объявляет — const int32 DefaultColorType = MelangeGetInt32(C4dDocument, cineware::DOCUMENT_DEFAULTMATERIAL_TYPE);
2366   Выбор ветви — switch (DefaultColorType)
2368     Ветка cineware::DOCUMENT_DEFAULTMATERIAL_TYPE_WHITE
2369       Записывает в DefaultDocumentColorLinear значение FVector(0.603828f, 0.603828f, 0.603828f)
2370       Выходит из ближайшего цикла или switch — break;
2371     Ветка cineware::DOCUMENT_DEFAULTMATERIAL_TYPE_USER
2372       Записывает в DefaultDocumentColorLinear значение MelangeGetColor(C4dDocument, cineware::DOCUMENT_DEFAULTMATERIAL_COLOR)
2373       Выходит из ближайшего цикла или switch — break;
2374     Ветка cineware::DOCUMENT_DEFAULTMATERIAL_TYPE_BLUE
2375     Ветка default
2376       Записывает в DefaultDocumentColorLinear значение FVector(0.099899f, 0.116971f, 0.138432f)
2380 Возвращает DefaultDocumentColorLinear.GetValue()
```

<a id="sym-190805"></a>

## FDatasmithC4DImporter::GetActiveTextureTags

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 2383 · function

```
TArray<cineware::TextureTag * > FDatasmithC4DImporter::GetActiveTextureTags(const cineware::BaseObject * Object,const TArray<cineware::TextureTag * > & OrderedTextureTags)
```

AST · строки 2383–2445

```
2385 Если (!Object)
2387   Возвращает {}
2390 Объявляет — TArray<cineware::BaseSelect*> OrderedSelectionTags;
2391 Вызывает OrderedSelectionTags.Add(nullptr)
2393 Объявляет — TMap<FString, cineware::BaseSelect*> SelectionTagsByName;
2397 Цикл — for (cineware::BaseTag* Tag = const_cast<cineware::BaseObject*>(Object)->GetFirstTag(); Tag; Tag = Tag->GetNext())
2399   Если (Tag->GetType() == Tpolygonselection)
2401     Объявляет — FString SelectionName = MelangeGetString(Tag, cineware::POLYGONSELECTIONTAG_NAME);
2402     Если (!SelectionName.IsEmpty())
2404       Объявляет — cineware::BaseSelect* BaseSelect = static_cast<cineware::SelectionTag*>(Tag)->GetBaseSelect();
2405       Вызывает OrderedSelectionTags.Add(BaseSelect)
2407       Вызывает SelectionTagsByName.Add(SelectionName, BaseSelect)
2414 Объявляет — TMap<cineware::BaseSelect*, cineware::TextureTag*> ActiveTextureTags;
2415 Перебор — for (cineware::TextureTag* TextureTag : OrderedTextureTags)
2417   Объявляет — cineware::BaseSelect* UsedSelectionTag = nullptr;
2419   Объявляет — FString UsedSelectionTagName = MelangeGetString(TextureTag, cineware::TEXTURETAG_RESTRICTION);
2420   Если (!UsedSelectionTagName.IsEmpty())
2422     Если (cineware::BaseSelect** FoundSelectionTag = SelectionTagsByName.Find(UsedSelectionTagName))
2424       Записывает в UsedSelectionTag значение *FoundSelectionTag
2428   Объявляет — cineware::BaseList2D* TextureMaterial = TextureTag ? MelangeGetLink(TextureTag, cineware::TEXTURETAG_MATERIAL) : nullptr;
2432   Вызывает ActiveTextureTags.Add(UsedSelectionTag, TextureTag)
2437 Объявляет — TArray<cineware::TextureTag*> OrderedActiveTextureTags;
2438 Перебор — for (cineware::BaseSelect* SelectionTag : OrderedSelectionTags)
2440   Объявляет — cineware::TextureTag** TextureTagForSelection = ActiveTextureTags.Find(SelectionTag);
2441   Вызывает OrderedActiveTextureTags.Add(TextureTagForSelection ? *TextureTagForSelection : nullptr)
2444 Возвращает OrderedActiveTextureTags
```

<a id="sym-190806"></a>

## FDatasmithC4DImporter::RegisterInstancedHierarchy

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 2447 · function

```
void FDatasmithC4DImporter::RegisterInstancedHierarchy(cineware::BaseObject * InstanceSubObject,cineware::BaseObject * OriginalSubObject)
```

AST · строки 2447–2458

```
2449 Если (!InstanceSubObject || !OriginalSubObject)
2451   Завершает вызов без значения
2454 Вызывает InstancedSubObjectsToOriginals.Add(InstanceSubObject, OriginalSubObject)
2456 Вызывает RegisterInstancedHierarchy(InstanceSubObject->GetDown(), OriginalSubObject->GetDown())
2457 Вызывает RegisterInstancedHierarchy(InstanceSubObject->GetNext(), OriginalSubObject->GetNext())
```

<a id="sym-190807"></a>

## FDatasmithC4DImporter::RedirectInstancedAnimations

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 2460 · function

```
void FDatasmithC4DImporter::RedirectInstancedAnimations()
```

AST · строки 2460–2469

```
2462 Перебор — for (TPair<IDatasmithActorElement*, cineware::BaseObject*>& Entry : ActorElementToAnimationSources)
2464   Если (cineware::BaseObject** OriginalObject = InstancedSubObjectsToOriginals.Find(Entry.Value))
2466     Записывает в Entry.Value значение *OriginalObject
```

<a id="sym-190808"></a>

## FDatasmithC4DImporter::ImportObjectAndChildren

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 2471 · function

```
TSharedPtr<IDatasmithActorElement> FDatasmithC4DImporter::ImportObjectAndChildren(cineware::BaseObject * ActorObject,cineware::BaseObject * DataObject,TSharedPtr<IDatasmithActorElement> ParentActor,const cineware::Matrix & WorldTransformMatrix,const FString & InstancePath,const FString & DatasmithLabel,const TArray<cineware::TextureTag * > & TextureTags)
```

AST · строки 2471–2715

```
2473 Объявляет — TSharedPtr<IDatasmithActorElement> ActorElement;
2474 Объявляет — cineware::Int32 ObjectType = DataObject->GetType();
2475 Объявляет — cineware::BaseObject* ActorCache = GetBestMelangeCache(ActorObject);
2476 Объявляет — cineware::BaseObject* DataCache = GetBestMelangeCache(DataObject);
2477 Если (!DataCache)
2479   Записывает в DataCache значение ActorCache
2481 Иначе
2481   Если (!ActorCache)
2483     Записывает в ActorCache значение DataCache
2486 Объявляет — TOptional<FString> DatasmithName = MelangeObjectID(ActorObject);
2487 Если (!DatasmithName)
2489   Вызывает UE_LOGF(LogDatasmithC4DImport, Error, "Could not get the ID of object \"%ls\"", *MelangeObjectName(ActorObject))
2490   Записывает в DatasmithName значение FString(TEXT("Invalid object"))
2493 Если (!InstancePath.IsEmpty())
2495   Записывает в DatasmithName значение MD5FromString(InstancePath) + "_" + DatasmithName.GetValue()
2498 Объявляет — cineware::Matrix NewWorldTransformMatrix = WorldTransformMatrix * ActorObject->GetMl();
2501 Объявляет — FString TargetLayerName;
2502 Объявляет — bool bActorVisible = true;
2503 Если (cineware::LayerObject* LayerObject = static_cast<cineware::LayerObject*>(MelangeGetLink(ActorObject, cineware::ID_LAYER_LINK)))
2512   Записывает в bActorVisible значение MelangeGetBool(LayerObject, cineware::ID_LAYER_VIEW)
2514   Записывает в TargetLayerName значение MelangeObjectName(LayerObject)
2517 Если (bActorVisible)
2519   Объявляет — bool bSuccess = true;
2520   Объявляет — bool bImportCache = false;
2522   Если (ObjectType == Oparticle)
2526     Вызывает MarkActorsAsParticles(ActorObject, ActorCache)
2529   Выбор ветви — switch (ObjectType)
2531     Ветка Ocloner
2532     Ветка Oarray
2543       Если (ObjectType == Ocloner && MelangeGetInt32(ActorObject, cineware::MGCLONER_VOLUMEINSTANCES_MODE) != 0)
2546         Вызывает UE_LOGF(LogDatasmithC4DImport, Warning, "Render-instance or multi-instance Cloners are not supported. Actor '%ls' will be ignored", *MelangeObjectName(ActorObject))
2548       Иначе
2548         Если (ObjectType == Oarray && MelangeGetInt32(ActorObject, cineware::ARRAYOBJECT_RENDERINSTANCES) != 0)
2551           Вызывает UE_LOGF(LogDatasmithC4DImport, Warning, "Render-instance Arrays are not supported. Actor '%ls' will be ignored", *MelangeObjectName(ActorObject))
2553         Иначе
2555           Записывает в ActorElement значение ImportNullActor(ActorObject, DatasmithName.GetValue(), DatasmithLabel)
2556           Если (DataCache != nullptr && DataCache->GetType() == Onull && AddChildActor(ActorObject, ParentActor, NewWorldTransformMatrix, ActorElement))
2558             Вызывает ImportHierarchy(ActorCache->GetDown(), DataCache->GetDown(), ActorElement, NewWorldTransformMatrix, InstancePath, TextureTags)
2559             Возвращает ActorElement
2562           Записывает в bSuccess значение false
2565       Выходит из ближайшего цикла или switch — break;
2567     Ветка Oatomarray
2568     Ветка Oconnector
2571       Записывает в ActorElement значение ImportNullActor(ActorObject, DatasmithName.GetValue(), DatasmithLabel)
2576       Вызывает NamesOfActorsToKeep.Add(ActorElement->GetName())
2577       Если (DataCache != nullptr && AddChildActor(ActorObject, ParentActor, NewWorldTransformMatrix, ActorElement))
2579         Вызывает ImportHierarchy(ActorCache, DataCache, ActorElement, NewWorldTransformMatrix, InstancePath, TextureTags)
2580         Возвращает ActorElement
2583       Записывает в bSuccess значение false
2584       Выходит из ближайшего цикла или switch — break;
2586     Ветка Ofracture
2587     Ветка ID_MOTIONFRACTUREVORONOI
2588     Ветка Osymmetry
2589     Ветка Osds
2590     Ветка Oboole
2591       Записывает в ActorElement значение ImportNullActor(ActorObject, DatasmithName.GetValue() +"0"/*to be different than the cache root*/, DatasmithLabel)
2592       Если (DataCache != nullptr && AddChildActor(ActorObject, ParentActor, NewWorldTransformMatrix, ActorElement) && ImportObjectAndChildren(ActorCache, DataCache, ActorElement, NewWorldTransformMatrix, InstancePath, DatasmithLabel, TextureTags))
2595         Возвращает ActorElement
2598       Записывает в bSuccess значение false
2599       Выходит из ближайшего цикла или switch — break;
2601     Ветка Oinstance
2602       Если (cineware::BaseObject* InstanceLink = static_cast<cineware::BaseObject*>(MelangeGetLink(DataObject, cineware::INSTANCEOBJECT_LINK)))
2604         Если (TOptional<FString> ObjectID = MelangeObjectID(DataObject))
2607           Записывает в ActorElement значение ImportNullActor(ActorObject, DatasmithName.GetValue(), DatasmithLabel)
2608           Вызывает NamesOfActorsToKeep.Add(ActorElement->GetName())
2610           Если (ActorCache != nullptr)
2613             Записывает в bImportCache значение false
2614             Вызывает ImportHierarchy(ActorCache, DataCache, ActorElement, NewWorldTransformMatrix, ObjectID.GetValue() + InstancePath, TextureTags)
2618             Вызывает RegisterInstancedHierarchy(ActorCache->GetDown(), InstanceLink->GetDown())
2620           Иначе
2622             Записывает в bSuccess значение false
2625         Иначе
2627           Записывает в bSuccess значение false
2630       Иначе
2632         Записывает в bSuccess значение false
2634       Выходит из ближайшего цикла или switch — break;
2636     Ветка Ospline
2637       Если (cineware::SplineObject* Spline = static_cast<cineware::SplineObject*>(ActorObject))
2639         Вызывает ImportSpline(Spline)
2641       Выходит из ближайшего цикла или switch — break;
2643     Ветка default
2644       Записывает в bImportCache значение true
2645       Выходит из ближайшего цикла или switch — break;
2648   Если (bSuccess && bImportCache && ActorCache)
2650     Записывает в ActorElement значение ImportObjectAndChildren(ActorCache, DataCache, nullptr, ActorCache->GetMg(), InstancePath, DatasmithLabel, TextureTags)
2652   Иначе
2652     Если (ObjectType == Opolygon)
2654       Объявляет — cineware::PolygonObject* PolygonObject = static_cast<cineware::PolygonObject*>(DataObject);
2655       Если (Options.bImportEmptyMesh || PolygonObject->GetPolygonCount() > 0)
2657         Объявляет — TArray<cineware::TextureTag*> ActiveTextureTags = GetActiveTextureTags(PolygonObject, TextureTags);
2658         Если (TSharedPtr<IDatasmithMeshActorElement> MeshActorElement = ImportPolygon(PolygonObject, DatasmithName.GetValue(), DatasmithLabel, ActiveTextureTags))
2660           Записывает в ActorElement значение MeshActorElement
2662         Иначе
2664           Записывает в bSuccess значение false
2668     Иначе
2668       Если (ObjectType == Ocamera)
2670         Если (TSharedPtr<IDatasmithCameraActorElement> CameraElement = ImportCamera(DataObject, DatasmithName.GetValue(), DatasmithLabel))
2672           Записывает в ActorElement значение CameraElement
2674         Иначе
2676           Записывает в bSuccess значение false
2679       Иначе
2679         Если (ObjectType == Olight)
2681           Записывает в ActorElement значение ImportLight(DataObject, DatasmithName.GetValue(), DatasmithLabel)
2684   Если (!bSuccess)
2686     Вызывает UE_LOGF(LogDatasmithC4DImport, Error, "Could not import the object \"%ls\"", *MelangeObjectName(ActorObject))
2691 Если (!ActorElement.IsValid())
2693   Записывает в ActorElement значение ImportNullActor(ActorObject, DatasmithName.GetValue(), DatasmithLabel)
2696 Объявляет — bool bSuccessfullyAddedChildActor = true;
2697 Если (ParentActor)
2699   Если (!AddChildActor(ActorObject, ParentActor, NewWorldTransformMatrix, ActorElement))
2701     Записывает в bSuccessfullyAddedChildActor значение false
2702     Вызывает UE_LOGF(LogDatasmithC4DImport, Error, "Could not create the actor for the object \"%ls\"", *MelangeObjectName(ActorObject))
2707 Если (bActorVisible && bSuccessfullyAddedChildActor)
2709   Вызывает ActorElement->SetLayer(*TargetLayerName)
2712 Вызывает ImportHierarchy(ActorObject->GetDown(), DataObject->GetDown(), ActorElement, NewWorldTransformMatrix, InstancePath, TextureTags)
2714 Возвращает ActorElement
```

<a id="sym-190809"></a>

## FDatasmithC4DImporter::ImportHierarchy

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 2717 · function

```
void FDatasmithC4DImporter::ImportHierarchy(cineware::BaseObject * ActorObject,cineware::BaseObject * DataObject,TSharedPtr<IDatasmithActorElement> ParentActor,const cineware::Matrix & WorldTransformMatrix,const FString & InstancePath,const TArray<cineware::TextureTag * > & TextureTags)
```

AST · строки 2717–2761

```
2719 Цикл с условием — while (ActorObject || DataObject)
2721   Если (!DataObject)
2723     Записывает в DataObject значение ActorObject
2725   Иначе
2725     Если (!ActorObject)
2727       Записывает в ActorObject значение DataObject
2731   Объявляет — TArray<cineware::TextureTag*> TextureTagsDown = TextureTags;
2733   Объявляет — bool SkipObject = false;
2734   Цикл — for (cineware::BaseTag* Tag = ActorObject->GetFirstTag(); Tag; Tag = Tag->GetNext())
2736     Объявляет — cineware::Int32 TagType = Tag->GetType();
2737     Если (TagType == Tannotation)
2739       Объявляет — FString AnnotationLabel = MelangeGetString(Tag, 10014);
2740       Если (AnnotationLabel.Compare("EXCLUDE", ESearchCase::IgnoreCase) == 0)
2742         Записывает в SkipObject значение true
2743         Выходит из ближайшего цикла или switch — break;
2746     Иначе
2746       Если (TagType == Ttexture)
2748         Вызывает TextureTagsDown.Add(static_cast<cineware::TextureTag*>(Tag))
2752   Если (!SkipObject)
2754     Объявляет — FString DatasmithLabel = FDatasmithUtils::SanitizeObjectName(MelangeObjectName(ActorObject));
2755     Вызывает ImportObjectAndChildren(ActorObject, DataObject, ParentActor, WorldTransformMatrix, InstancePath, DatasmithLabel, TextureTagsDown)
2758   Записывает в ActorObject значение ActorObject->GetNext()
2759   Записывает в DataObject значение DataObject->GetNext()
```

<a id="sym-190810"></a>

## FDatasmithC4DImporter::ImportMesh

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 2763 · function

```
TSharedPtr<IDatasmithMeshElement> FDatasmithC4DImporter::ImportMesh(cineware::PolygonObject * PolyObject,const FString & DatasmithMeshName,const FString & DatasmithLabel)
```

AST · строки 2763–3054

```
2765 Если (!PolyObject)
2767   Возвращает nullptr
2770 Объявляет — cineware::Int32 PointCount = PolyObject->GetPointCount();
2771 Объявляет — cineware::Int32 PolygonCount = PolyObject->GetPolygonCount();
2772 Если (PointCount == 0 || PolygonCount == 0)
2775   Возвращает nullptr
2778 Объявляет — const cineware::Vector* Points = PolyObject->GetPointR();
2779 Объявляет — const cineware::CPolygon* Polygons = PolyObject->GetPolygonR();
2780 Если (!Points || !Polygons)
2783   Вызывает ensure(false)
2784   Возвращает nullptr
2788 Объявляет — cineware::Vector32* Normals = nullptr;
2789 Если (PolyObject->GetTag(Tphong))
2791   Записывает в Normals значение PolyObject->CreatePhongNormals()
2795 Объявляет — TArray<cineware::ConstUVWHandle> UVWTagsData;
2796 Объявляет — TArray<cineware::BaseSelect*> SelectionTags;
2797 Вызывает SelectionTags.Add(nullptr)
2799 Цикл — for (cineware::BaseTag* Tag = PolyObject->GetFirstTag(); Tag; Tag = Tag->GetNext())
2801   Объявляет — cineware::Int32 TagType = Tag->GetType();
2802   Если (TagType == Tuvw)
2804     Объявляет — cineware::UVWTag* UVWTag = static_cast<cineware::UVWTag*>(Tag);
2805     Если (UVWTag->GetDataCount() == PolygonCount)
2807       Вызывает UVWTagsData.Add(UVWTag->GetDataAddressR())
2809     Иначе
2811       Возвращает TSharedPtr<IDatasmithMeshElement>()
2814   Иначе
2814     Если (TagType == Tpolygonselection)
2816       Объявляет — FString SelectionName = MelangeGetString(Tag, cineware::POLYGONSELECTIONTAG_NAME);
2817       Если (!SelectionName.IsEmpty())
2819         Вызывает SelectionTags.Add(static_cast<cineware::SelectionTag*>(Tag)->GetBaseSelect())
2824 Если (UVWTagsData.Num() > MAX_STATIC_TEXCOORDS-1)
2826   Вызывает UE_LOGF(LogDatasmithC4DImport, Error, "Mesh '%ls' has %d UV channels! Only the first %d will be used", *DatasmithLabel, MAX_STATIC_TEXCOORDS-1, UVWTagsData.Num())
2827   Вызывает UVWTagsData.SetNum(MAX_STATIC_TEXCOORDS-1)
2830 Объявляет — int32 NumSlots = SelectionTags.Num();
2833 Объявляет — FMeshDescription MeshDescription;
2834 Вызывает DatasmithMeshHelper::PrepareAttributeForStaticMesh(MeshDescription)
2835 Вызывает MeshDescription.Empty()
2837 Объявляет — FStaticMeshAttributes StaticMeshAttributes(MeshDescription);
2838 Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = StaticMeshAttributes.GetVertexPositions();
2839 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceNormals = StaticMeshAttributes.GetVertexInstanceNormals();
2840 Объявляет — TVertexInstanceAttributesRef<FVector2f> VertexInstanceUVs = StaticMeshAttributes.GetVertexInstanceUVs();
2841 Объявляет — TPolygonGroupAttributesRef<FName> PolygonGroupImportedMaterialSlotNames = StaticMeshAttributes.GetPolygonGroupMaterialSlotNames();
2844 Вызывает MeshDescription.ReserveNewVertices(PointCount)
2845 Вызывает MeshDescription.ReserveNewVertexInstances(PolygonCount)
2846 Вызывает MeshDescription.ReserveNewEdges(PolygonCount)
2847 Вызывает MeshDescription.ReserveNewPolygons(PolygonCount)
2848 Вызывает MeshDescription.ReserveNewPolygonGroups(NumSlots)
2851 Объявляет — int32 UVChannelCount = UVWTagsData.Num();
2852 Если (!VertexInstanceUVs.IsValid())
2854   Возвращает TSharedPtr<IDatasmithMeshElement>()
2856 Вызывает VertexInstanceUVs.SetNumChannels(FMath::Max(1, UVChannelCount))
2859 Если (!VertexPositions.IsValid())
2861   Возвращает nullptr
2864 Цикл — for (int32 PointIndex = 0; PointIndex < PointCount; ++PointIndex)
2866   Объявляет — FVertexID NewVertexID = MeshDescription.CreateVertex();
2868   Если (NewVertexID.GetValue() != PointIndex)
2871     Возвращает nullptr
2874   Записывает в VertexPositions[NewVertexID] значение (FVector3f)ConvertMelangePosition(Points[PointIndex])
2878 Цикл — for (int32 SlotIndex = 0; SlotIndex < NumSlots; ++SlotIndex)
2880   Объявляет — FPolygonGroupID PolyGroupId = MeshDescription.CreatePolygonGroup();
2881   Записывает в PolygonGroupImportedMaterialSlotNames[PolyGroupId] значение DatasmithMeshHelper::DefaultSlotName(SlotIndex)
2885 Объявляет — TArray<int32> QuadIndexOffsets = { 0, 1, 3, 1, 2, 3 };
2886 Объявляет — TArray<int32> TriangleIndexOffsets = { 0, 1, 2 };
2887 Объявляет — TArray<int32>* IndexOffsets;
2890 Объявляет — TArray<FVertexInstanceID> IDsCopy;
2891 Вызывает IDsCopy.SetNumUninitialized(3)
2892 Объявляет — TArray<FVector> QuadNormals;
2893 Вызывает QuadNormals.SetNumZeroed(4)
2894 Объявляет — TArray<FVector2f> QuadUVs;
2895 Вызывает QuadUVs.SetNumZeroed(4)
2898 Объявляет — TArray<FVertexID> TriangleVertices;
2899 Вызывает TriangleVertices.SetNumZeroed(3)
2900 Объявляет — TArray<FVector> TriangleVertexPositions;
2901 Вызывает TriangleVertexPositions.SetNumZeroed(3)
2904 Цикл — for (int32 PolygonIndex = 0; PolygonIndex < PolygonCount; ++PolygonIndex)
2906   Объявляет — const cineware::CPolygon& Polygon = Polygons[PolygonIndex];
2909   Если (Polygon.c == Polygon.d)
2911     Записывает в IndexOffsets значение &TriangleIndexOffsets
2913   Иначе
2915     Записывает в IndexOffsets значение &QuadIndexOffsets
2919   Объявляет — TArray<FVertexID> VerticesForPolygon;
2920   Перебор — for ( int32 VertexIndexOffset : *IndexOffsets )
2922     Вызывает VerticesForPolygon.Emplace( Polygon[ VertexIndexOffset ] )
2926   Объявляет — TArray<FVertexInstanceID> VertexInstances;
2927   Цикл — for ( int32 TriangleIndex = 0; TriangleIndex < VerticesForPolygon.Num() / 3; ++TriangleIndex )
2929     Цикл — for ( int32 VertexIndex = 0; VertexIndex < 3; ++VertexIndex )
2931       Объявляет — FVertexID VertID = VerticesForPolygon[ TriangleIndex * 3 + VertexIndex ];
2933       Записывает в TriangleVertices[ VertexIndex ] значение VertID
2934       Записывает в TriangleVertexPositions[ VertexIndex ] значение (FVector)VertexPositions[ VertID ]
2938     Объявляет — FVector RawNormal = ( ( TriangleVertexPositions[ 1 ] - TriangleVertexPositions[ 2 ] ) ^ ( TriangleVertexPositions[ 0 ] - TriangleVertexPositions[ 2 ] ) );
2939     Если ( RawNormal.SizeSquared() < UE_SMALL_NUMBER )
2941       Переходит к следующей итерации — continue;
2945     Перебор — for ( const FVertexID VertID : TriangleVertices )
2947       Вызывает VertexInstances.Add( MeshDescription.CreateVertexInstance( VertID ) )
2952   Если (Normals)
2954     Цикл — for (int32 VertexIndex = 0; VertexIndex < 4; ++VertexIndex)
2956       Записывает в QuadNormals[VertexIndex] значение ConvertMelangeDirection(Normals[PolygonIndex * 4 + VertexIndex])
2959     Цикл — for (int32 VertexCount = 0; VertexCount < VertexInstances.Num(); ++VertexCount)
2961       Объявляет — FVertexInstanceID& VertInstanceID = VertexInstances[VertexCount];
2962       Объявляет — int32 VertexIDInQuad = (*IndexOffsets)[VertexCount];
2964       Вызывает VertexInstanceNormals.Set(VertInstanceID, (FVector3f)QuadNormals[VertexIDInQuad])
2969   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < UVChannelCount; ++ChannelIndex)
2971     Объявляет — cineware::ConstUVWHandle UVWTagData = UVWTagsData[ChannelIndex];
2972     Объявляет — cineware::UVWStruct UVWStruct;
2973     Вызывает cineware::UVWTag::Get(UVWTagData, PolygonIndex, UVWStruct)
2974     Объявляет — cineware::Vector* UVs = &UVWStruct.a;
2977     Цикл — for (int32 VertexIndex = 0; VertexIndex < 4; ++VertexIndex)
2979       Объявляет — cineware::Vector& PointUVs = UVs[VertexIndex];
2980       Объявляет — FVector2f& UnrealUVs = QuadUVs[VertexIndex];
2982       Если (PointUVs.z != 0.0f && PointUVs.z != 1.0f)
2984         Записывает в UnrealUVs.X значение static_cast<float>(PointUVs.x / PointUVs.z)
2985         Записывает в UnrealUVs.Y значение static_cast<float>(PointUVs.y / PointUVs.z)
2987       Иначе
2989         Записывает в UnrealUVs.X значение static_cast<float>(PointUVs.x)
2990         Записывает в UnrealUVs.Y значение static_cast<float>(PointUVs.y)
2993       Если (UnrealUVs.ContainsNaN())
2995         Вызывает UnrealUVs.Set(0, 0)
2999     Цикл — for (int32 VertexCount = 0; VertexCount < VertexInstances.Num(); ++VertexCount)
3001       Объявляет — FVertexInstanceID& VertInstanceID = VertexInstances[VertexCount];
3002       Объявляет — int32 VertexIDInQuad = (*IndexOffsets)[VertexCount];
3004       Вызывает VertexInstanceUVs.Set(VertInstanceID, ChannelIndex, QuadUVs[VertexIDInQuad])
3011   Объявляет — int32 SlotIndex = NumSlots - 1;
3012   Цикл — for (; SlotIndex > 0; --SlotIndex)
3014     Объявляет — cineware::BaseSelect* SelectionTag = SelectionTags[SlotIndex];
3016     Если (SelectionTag && SelectionTag->IsSelected(PolygonIndex))
3018       Выходит из ближайшего цикла или switch — break;
3023   Цикл — for (int32 TriangleIndex = 0; TriangleIndex < VertexInstances.Num() / 3; ++TriangleIndex)
3025     Вызывает FMemory::Memcpy(IDsCopy.GetData(), VertexInstances.GetData() + TriangleIndex * 3, sizeof(FVertexInstanceID) * 3)
3028     Вызывает IDsCopy.Swap(0, 2)
3030     Объявляет — const FPolygonID NewPolygonID = MeshDescription.CreatePolygon(FPolygonGroupID(SlotIndex), IDsCopy);
3033     Вызывает MeshDescription.ComputePolygonTriangulation(NewPolygonID)
3037 Объявляет — int32 NumPolygons = MeshDescription.Polygons().Num();
3038 Объявляет — TArray<uint32> ZeroedFaceSmoothingMask;
3039 Вызывает ZeroedFaceSmoothingMask.SetNumZeroed(NumPolygons)
3040 Вызывает FStaticMeshOperations::ConvertSmoothGroupToHardEdges(ZeroedFaceSmoothingMask, MeshDescription)
3042 Если (Normals)
3044   Вызывает cineware::DeleteMem(Normals)
3047 Объявляет — TSharedRef<IDatasmithMeshElement> MeshElement = FDatasmithSceneFactory::CreateMesh(*DatasmithMeshName);
3048 Вызывает MeshElement->SetLabel(*DatasmithLabel)
3050 Вызывает MeshElementToMeshDescription.Add(&MeshElement.Get(), MoveTemp(MeshDescription))
3052 Вызывает DatasmithScene->AddMesh(MeshElement)
3053 Возвращает MeshElement
```

<a id="sym-190811"></a>

## FDatasmithC4DImporter::GetGeometriesForMeshElementAndRelease

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 3056 · function

```
void FDatasmithC4DImporter::GetGeometriesForMeshElementAndRelease(const TSharedRef<IDatasmithMeshElement> MeshElement,TArray<FMeshDescription> & OutMeshDescriptions)
```

AST · строки 3056–3062

```
3058 Если (FMeshDescription* MeshDesc = MeshElementToMeshDescription.Find(&MeshElement.Get()))
3060   Вызывает OutMeshDescriptions.Add(MoveTemp(*MeshDesc))
```

<a id="sym-190812"></a>

## FDatasmithC4DImporter::GetLevelSequence

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 3064 · function

```
TSharedPtr<IDatasmithLevelSequenceElement> FDatasmithC4DImporter::GetLevelSequence()
```

AST · строки 3064–3067

```
3066 Возвращает LevelSequence
```

<a id="sym-190813"></a>

## FDatasmithC4DImporter::OpenFile

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 3069 · function

```
bool FDatasmithC4DImporter::OpenFile(const FString & InFilename)
```

AST с фрагментами · строки 3069–3136

```
3071 Вызывает SCOPE_CYCLE_COUNTER(STAT_C4DImporter_LoadFile)
3073 Объявляет — using namespace cineware;
3075 Если (!FPaths::FileExists(InFilename))
3077   Возвращает false
3080 Записывает в C4dDocument значение NewObj(BaseDocument)
3081 Если (C4dDocument == nullptr)
3083   Возвращает false
3086 Объявляет — HyperFile *C4Dfile = NewObj(HyperFile);
3087 Если (!C4Dfile)
3089   Вызывает DeleteObj(C4dDocument)
3090   Возвращает false
3093 Если (C4Dfile->Open(DOC_IDENT, TCHAR_TO_ANSI(*InFilename), FILEOPEN_READ))
3096   Объявляет — bool bSuccess = C4dDocument != nullptr && C4dDocument->ReadObject(C4Dfile, true);
3098   Объявляет — int64 LastPos = static_cast<int64>(C4Dfile->GetPosition());
3099   Объявляет — int64 Length = static_cast<int64>(C4Dfile->GetLength());
3100   Объявляет — int64 Version = static_cast<int64>(C4Dfile->GetFileVersion());
3101   Объявляет — FILEERROR Error = C4Dfile->GetError();
3103   Если (bSuccess)
3105     Вызывает UE_LOGF(LogDatasmithC4DImport, Log, "Melange SDK successfully read the file '%ls' (read %lld out of %lld bytes, version %lld)", *InFilename, LastPos, Length, Version)
3107   Иначе
3109     Вызывает UE_LOGF(LogDatasmithC4DImport, Warning, "Melange SDK did not read the entire file '%ls' (read %lld out of %lld bytes, version %lld, error code: %d). Imported scene may contain errors or missing data.", *InFilename, LastPos, Length, Version, Error)
3112 Иначе
3114   Вызывает UE_LOGF(LogDatasmithC4DImport, Error, "Cannot open file '%ls'", *InFilename)
3115   Вызывает DeleteObj(C4Dfile)
3116   Вызывает DeleteObj(C4dDocument)
3117   Возвращает false
3120 Записывает в C4dDocumentFilename значение InFilename
3122 Вызывает C4Dfile->Close()
3123 Вызывает DeleteObj(C4Dfile)
3125 Если (C4dDocument != nullptr && !C4dDocument->HasCaches())
3127   Объявляет — FText ErrorMsg = FText::Format(LOCTEXT("C4DNotSavedForMelange", "The file '{0}' was not saved for Melange."), FText::FromString(C4dDocumentFilename));
3128   Вызывает UE_LOGF(LogDatasmithC4DImport, Warning, "%ls", *ErrorMsg.ToString())
3130   Объявляет — FNotificationInfo NotificationInfo(ErrorMsg);
3131   Записывает в NotificationInfo.ExpireDuration значение 5.0f
3132   Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
3135 Возвращает true
```

<a id="sym-190814"></a>

## FDatasmithC4DImporter::FindMelangeObject

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 3138 · function

```
cineware::BaseObject * FDatasmithC4DImporter::FindMelangeObject(const FString & SearchObjectID,cineware::BaseObject * Object)
```

AST · строки 3138–3163

```
3140 Объявляет — cineware::BaseObject* FoundObject = nullptr;
3142 Цикл с условием — while (Object && !FoundObject)
3144   Если (TOptional<FString> ObjectID = MelangeObjectID(Object))
3146     Если (ObjectID.GetValue() == SearchObjectID)
3148       Записывает в FoundObject значение Object
3149       Выходит из ближайшего цикла или switch — break;
3152   Иначе
3155     Выходит из ближайшего цикла или switch — break;
3158   Записывает в FoundObject значение FindMelangeObject(SearchObjectID, Object->GetDown())
3159   Записывает в Object значение Object->GetNext()
3162 Возвращает FoundObject
```

<a id="sym-190815"></a>

## FDatasmithC4DImporter::GoToMelangeHierarchyPosition

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 3165 · function

```
cineware::BaseObject * FDatasmithC4DImporter::GoToMelangeHierarchyPosition(cineware::BaseObject * Object,const FString & HierarchyPosition)
```

AST · строки 3165–3192

```
3167 Если (Object)
3169   Объявляет — int32 SeparatorIndex = 0;
3170   Объявляет — bool SeparatorFound = HierarchyPosition.FindChar('_', SeparatorIndex);
3171   Объявляет — int32 IndexFromRoot = FCString::Atoi(SeparatorFound ? *HierarchyPosition.Left(SeparatorIndex) : *HierarchyPosition);
3172   Цикл с условием — while (Object && IndexFromRoot > 0)
3174     Записывает в Object значение Object->GetNext()
3175     Операция — IndexFromRoot--
3178   Если (SeparatorFound && HierarchyPosition.Len() > SeparatorIndex + 1)
3180     Объявляет — FString NextHierarchyPosition = HierarchyPosition.Right(HierarchyPosition.Len() - SeparatorIndex - 1);
3181     Если (NextHierarchyPosition.Left(2) == "C_")
3183       Записывает в Object значение GoToMelangeHierarchyPosition(GetBestMelangeCache(Object), NextHierarchyPosition.Right(NextHierarchyPosition.Len() - 2))
3185     Иначе
3185       Если (Object)
3187         Записывает в Object значение GoToMelangeHierarchyPosition(Object->GetDown(), NextHierarchyPosition)
3191 Возвращает Object
```

<a id="sym-190816"></a>

## FDatasmithC4DImporter::ProcessScene

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 3194 · function

```
bool FDatasmithC4DImporter::ProcessScene()
```

AST · строки 3194–3251

```
3197 Записывает в MelangeFPS значение static_cast<cineware::Float>(MelangeGetInt32(C4dDocument, cineware::DOCUMENT_FPS))
3198 Если (MelangeFPS == 0.0f)
3200   Вызывает UE_LOGF(LogDatasmithC4DImport, Error, "DOCUMENT_FPS not found")
3201   Возвращает false
3203 Записывает в MelangeColorProfile значение MelangeGetInt32(C4dDocument, cineware::DOCUMENT_COLORPROFILE)
3204 Объявляет — cineware::RenderData* RenderData = C4dDocument->GetActiveRenderData();
3205 Если (!RenderData)
3207   Вызывает UE_LOGF(LogDatasmithC4DImport, Error, "Active Render Data not found")
3208   Возвращает false
3212 Вызывает ImportedTextures.Empty()
3213 Если (!ImportMaterialHierarchy(C4dDocument->GetFirstMaterial()))
3215   Возвращает false
3217 Вызывает ImportedTextures.Empty()
3221 Объявляет — TSharedPtr<IDatasmithActorElement> RootActor = FDatasmithSceneFactory::CreateActor(TEXT("RootActor"));
3222 Вызывает DatasmithScene->AddActor(RootActor)
3223 Объявляет — TArray<cineware::TextureTag*> TextureTags;
3224 Вызывает ImportHierarchy(C4dDocument->GetFirstObject(), C4dDocument->GetFirstObject(), RootActor, cineware::Matrix(), "", TextureTags)
3227 Записывает в LevelSequence значение FDatasmithSceneFactory::CreateLevelSequence(DatasmithScene->GetName())
3228 Вызывает LevelSequence->SetFrameRate(static_cast<float>(MelangeFPS))
3229 Вызывает DatasmithScene->AddLevelSequence(LevelSequence.ToSharedRef())
3230 Вызывает RedirectInstancedAnimations()
3231 Вызывает ImportActorHierarchyAnimations(RootActor)
3234 Вызывает FC4DImporterImpl::KeepParentsOfAnimatedNodes(RootActor, NamesOfActorsToKeep)
3235 Вызывает FC4DImporterImpl::RemoveEmptyActors(DatasmithScene, NamesOfActorsToKeep)
3236 Вызывает DatasmithScene->RemoveActor(RootActor, EDatasmithActorRemovalRule::KeepChildrenAndKeepRelativeTransform)
3238 Ветка препроцессора — #if WITH_EDITOR
3239   Если (Options.bExportToUDatasmith)
3241     Записывает в SceneExporterRef значение TSharedRef<FDatasmithSceneExporter>(new FDatasmithSceneExporter)
3242     Вызывает SceneExporterRef->PreExport()
3243     Объявляет — FString SceneName = FDatasmithUtils::SanitizeFileName(FDatasmithUtils::SanitizeObjectName(FPaths::GetBaseFilename(C4dDocumentFilename)));
3244     Вызывает SceneExporterRef->SetName(*SceneName)
3245     Вызывает SceneExporterRef->SetOutputPath(*FPaths::GetPath(C4dDocumentFilename))
3246     Вызывает SceneExporterRef->Export(DatasmithScene)
3250 Возвращает true
```

<a id="sym-190817"></a>

## FDatasmithC4DImporter::UnloadScene

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 3253 · function

```
void FDatasmithC4DImporter::UnloadScene()
```

Передаёт управление DeleteObj с аргументами C4dDocument. Сам вызов записан как отдельная инструкция.

AST · строки 3253–3256

```
3255 Вызывает DeleteObj(C4dDocument)
```

<a id="sym-190818"></a>

## RecursivelyParseLayers

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.cpp, строка 3259 · function

```
void RecursivelyParseLayers(cineware::LayerObject * CurrentLayer,TSet<FName> & VisibleLayers)
```

AST · строки 3259–3276

```
3261 Если (CurrentLayer == nullptr)
3263   Завершает вызов без значения
3266 Объявляет — FString Name = MelangeObjectName(CurrentLayer);
3268 Объявляет — cineware::GeData Data;
3269 Если (MelangeGetBool(CurrentLayer, cineware::ID_LAYER_VIEW))
3271   Вызывает VisibleLayers.Add(FName(*Name))
3274 Вызывает RecursivelyParseLayers(CurrentLayer->GetDown(), VisibleLayers)
3275 Вызывает RecursivelyParseLayers(CurrentLayer->GetNext(), VisibleLayers)
```

<a id="sym-190819"></a>

## FDatasmithC4DImporter::FDatasmithC4DImporter

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 59 · prototype

```
FDatasmithC4DImporter::FDatasmithC4DImporter(TSharedRef<IDatasmithScene> & OutScene,FDatasmithC4DImportOptions & InOptions)
```

[Разбор связанной реализации](symbols-0191.md#sym-190755)

<a id="sym-190820"></a>

## FDatasmithC4DImporter::~FDatasmithC4DImporter

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 60 · prototype

```
FDatasmithC4DImporter::~FDatasmithC4DImporter()
```

[Разбор связанной реализации](symbols-0191.md#sym-190756)

<a id="sym-190821"></a>

## FDatasmithC4DImporter::SetImportOptions

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 63 · prototype

```
void FDatasmithC4DImporter::SetImportOptions(FDatasmithC4DImportOptions & InOptions)
```

[Разбор связанной реализации](symbols-0191.md#sym-190757)

Комментарий исходника

```
Updates the used import options to InOptions
```

<a id="sym-190822"></a>

## FDatasmithC4DImporter::OpenFile

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 66 · prototype

```
bool FDatasmithC4DImporter::OpenFile(const FString & InFilename)
```

[Разбор связанной реализации](symbols-0191.md#sym-190813)

Комментарий исходника

```
Open and load a .4cd file into C4dDocument
```

<a id="sym-190823"></a>

## FDatasmithC4DImporter::ProcessScene

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 69 · prototype

```
bool FDatasmithC4DImporter::ProcessScene()
```

[Разбор связанной реализации](symbols-0191.md#sym-190816)

Комментарий исходника

```
Parse the scene contained in the previously opened file and process its content according to parameters from incoming context
```

<a id="sym-190824"></a>

## FDatasmithC4DImporter::UnloadScene

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 72 · prototype

```
void FDatasmithC4DImporter::UnloadScene()
```

[Разбор связанной реализации](symbols-0191.md#sym-190817)

Комментарий исходника

```
Unload cineware resources after importing
```

<a id="sym-190825"></a>

## FDatasmithC4DImporter::GetGeometriesForMeshElementAndRelease

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 74 · prototype

```
void FDatasmithC4DImporter::GetGeometriesForMeshElementAndRelease(const TSharedRef<IDatasmithMeshElement> MeshElement,TArray<FMeshDescription> & OutMeshDescriptions)
```

[Разбор связанной реализации](symbols-0191.md#sym-190811)

<a id="sym-190826"></a>

## FDatasmithC4DImporter::GetLevelSequence

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 75 · prototype

```
TSharedPtr<IDatasmithLevelSequenceElement> FDatasmithC4DImporter::GetLevelSequence()
```

[Разбор связанной реализации](symbols-0191.md#sym-190812)

<a id="sym-190827"></a>

## FDatasmithC4DImporter::GetBestMelangeCache

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 78 · prototype

```
cineware::BaseObject * FDatasmithC4DImporter::GetBestMelangeCache(cineware::BaseObject * Object)
```

[Разбор связанной реализации](symbols-0191.md#sym-190763)

Комментарий исходника

```
Finds the most derived cache for a cineware object. That will be e.g. a polygon cache or a deformed polygon cache, if it has one
```

<a id="sym-190828"></a>

## FDatasmithC4DImporter::MelangeObjectID

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 81 · prototype

```
TOptional<FString> FDatasmithC4DImporter::MelangeObjectID(cineware::BaseObject * Object)
```

[Разбор связанной реализации](symbols-0191.md#sym-190764)

Комментарий исходника

```
Generates a unique identifier string for a cineware object based on the object's name and its position in the hierarchy
```

<a id="sym-190829"></a>

## FDatasmithC4DImporter::FindMelangeObject

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 84 · prototype

```
cineware::BaseObject * FDatasmithC4DImporter::FindMelangeObject(const FString & SearchObjectID,cineware::BaseObject * Object)
```

[Разбор связанной реализации](symbols-0191.md#sym-190814)

Комментарий исходника

```
Searches the cineware object hierarchy for a cineware::BaseObject that has a MelangeObjectID equal to SearchObjectID
```

<a id="sym-190830"></a>

## FDatasmithC4DImporter::GoToMelangeHierarchyPosition

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 87 · prototype

```
cineware::BaseObject * FDatasmithC4DImporter::GoToMelangeHierarchyPosition(cineware::BaseObject * Object,const FString & HierarchyPosition)
```

[Разбор связанной реализации](symbols-0191.md#sym-190815)

Комментарий исходника

```
Fetch the object corresponding to the position encoded in HierarchyPosition, starting from Object
```

<a id="sym-190831"></a>

## FDatasmithC4DImporter::MarkActorsAsParticles

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 96 · prototype

```
void FDatasmithC4DImporter::MarkActorsAsParticles(cineware::BaseObject * EmitterObject,cineware::BaseObject * EmittersCache)
```

[Разбор связанной реализации](symbols-0191.md#sym-190800)

Комментарий исходника

```
Marks actors children of EmitterObject as ParticleActors, so that they can receive an artificial visibility animation track to
emulate the look of the particle spawning and despawning
```

<a id="sym-190832"></a>

## FDatasmithC4DImporter::ImportNullActor

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 104 · prototype

```
TSharedPtr<IDatasmithActorElement> FDatasmithC4DImporter::ImportNullActor(cineware::BaseObject * Object,const FString & DatasmithName,const FString & DatasmithLabel)
```

[Разбор связанной реализации](symbols-0191.md#sym-190778)

Комментарий исходника

```
Import cineware objects into Datasmith elements. Assets like meshes, materials and textures are added to the Datasmith scene directly,
while actors are merely returned and must be added as children to scene actors or added to the scene manually.

Returns a null TSharedPtr if an error occurred during the import process.
```

<a id="sym-190833"></a>

## FDatasmithC4DImporter::ImportLight

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 105 · prototype

```
TSharedPtr<IDatasmithLightActorElement> FDatasmithC4DImporter::ImportLight(cineware::BaseObject * LightObject,const FString & DatasmithName,const FString & DatasmithLabel)
```

[Разбор связанной реализации](symbols-0191.md#sym-190789)

<a id="sym-190834"></a>

## FDatasmithC4DImporter::ImportCamera

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 106 · prototype

```
TSharedPtr<IDatasmithCameraActorElement> FDatasmithC4DImporter::ImportCamera(cineware::BaseObject * CameraObject,const FString & DatasmithName,const FString & DatasmithLabel)
```

[Разбор связанной реализации](symbols-0191.md#sym-190790)

<a id="sym-190835"></a>

## FDatasmithC4DImporter::ImportPolygon

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 107 · prototype

```
TSharedPtr<IDatasmithMeshActorElement> FDatasmithC4DImporter::ImportPolygon(cineware::PolygonObject * PolyObject,const FString & DatasmithName,const FString & DatasmithLabel,const TArray<cineware::TextureTag * > & TextureTags)
```

[Разбор связанной реализации](symbols-0191.md#sym-190798)

<a id="sym-190836"></a>

## FDatasmithC4DImporter::ImportMaterial

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 108 · prototype

```
TSharedPtr<IDatasmithMaterialInstanceElement> FDatasmithC4DImporter::ImportMaterial(cineware::Material * InC4DMaterialPtr)
```

[Разбор связанной реализации](symbols-0191.md#sym-190793)

<a id="sym-190837"></a>

## FDatasmithC4DImporter::ImportSimpleColorMaterial

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 109 · prototype

```
TSharedPtr<IDatasmithMaterialInstanceElement> FDatasmithC4DImporter::ImportSimpleColorMaterial(cineware::BaseObject * Object,int32 UseColor)
```

[Разбор связанной реализации](symbols-0191.md#sym-190794)

<a id="sym-190838"></a>

## FDatasmithC4DImporter::ImportTexture

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 110 · prototype

```
TSharedPtr<IDatasmithTextureElement> FDatasmithC4DImporter::ImportTexture(const FString & TexturePath,EDatasmithTextureMode TextureMode)
```

[Разбор связанной реализации](symbols-0191.md#sym-190791)

<a id="sym-190839"></a>

## FDatasmithC4DImporter::ImportMesh

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 111 · prototype

```
TSharedPtr<IDatasmithMeshElement> FDatasmithC4DImporter::ImportMesh(cineware::PolygonObject * PolyObject,const FString & DatasmithMeshName,const FString & DatasmithLabel)
```

[Разбор связанной реализации](symbols-0191.md#sym-190810)

<a id="sym-190840"></a>

## FDatasmithC4DImporter::ImportSpline

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 114 · prototype

```
void FDatasmithC4DImporter::ImportSpline(cineware::SplineObject * ActorObject)
```

[Разбор связанной реализации](symbols-0191.md#sym-190762)

Комментарий исходника

```
Parses the spline and its cache into SplineCurves so that it can be used as paths for animation later
```

<a id="sym-190841"></a>

## FDatasmithC4DImporter::ImportMaterialHierarchy

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 117 · prototype

```
bool FDatasmithC4DImporter::ImportMaterialHierarchy(cineware::BaseMaterial * InC4DMaterialPtr)
```

[Разбор связанной реализации](symbols-0191.md#sym-190795)

Комментарий исходника

```
Traverse the cineware material hierarchy contained in the c4d file and import each into IDatasmithMaterialInstanceElements
```

<a id="sym-190842"></a>

## FDatasmithC4DImporter::ImportAnimations

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 120 · prototype

```
void FDatasmithC4DImporter::ImportAnimations(TSharedPtr<IDatasmithActorElement> ActorElement)
```

[Разбор связанной реализации](symbols-0191.md#sym-190802)

Комментарий исходника

```
Uses ActorElementToC4DObject to find the corresponding cineware object for ActorElement and adds all of its animations to LevelSequence
```

<a id="sym-190843"></a>

## FDatasmithC4DImporter::ImportActorHierarchyAnimations

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 123 · prototype

```
void FDatasmithC4DImporter::ImportActorHierarchyAnimations(TSharedPtr<IDatasmithActorElement> ActorElement)
```

[Разбор связанной реализации](symbols-0191.md#sym-190803)

Комментарий исходника

```
Traverse the Datasmith scene's IDatasmithActorElement hierarchy and import all animations for the corresponding cineware actors
```

<a id="sym-190844"></a>

## FDatasmithC4DImporter::GetBaseShaderTextureFilePath

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 126 · prototype

```
FString FDatasmithC4DImporter::GetBaseShaderTextureFilePath(cineware::BaseList2D * BaseShader)
```

[Разбор связанной реализации](symbols-0191.md#sym-190792)

Комментарий исходника

```
Searches for the first valid texture used by BaseShader
```

<a id="sym-190845"></a>

## FDatasmithC4DImporter::CustomizeMaterial

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 133 · prototype

```
FString FDatasmithC4DImporter::CustomizeMaterial(const FString & InMaterialID,const FString & InMeshID,cineware::TextureTag * InTextureTag)
```

[Разбор связанной реализации](symbols-0191.md#sym-190796)

Комментарий исходника

```
Generates a new copy of the IDatasmithMaterialInstanceElement with name InMaterialID and alter its properties to match values retrieved
from InTextureTag, and adds the new material to the Datasmith scene. This is used because texture tags are closer to material
instances, and may have different "overrides" for each property
```

<a id="sym-190846"></a>

## FDatasmithC4DImporter::GetCustomizedMaterialAssignment

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 138 · prototype

```
TMap<int32,FString> FDatasmithC4DImporter::GetCustomizedMaterialAssignment(const FString & DatasmithMeshName,const TArray<cineware::TextureTag * > & TextureTags)
```

[Разбор связанной реализации](symbols-0191.md#sym-190797)

Комментарий исходника

```
Creates customized materials if necessary, and returns a map from material slot indices to material names
```

<a id="sym-190847"></a>

## FDatasmithC4DImporter::ImportObjectAndChildren

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 141 · prototype

```
TSharedPtr<IDatasmithActorElement> FDatasmithC4DImporter::ImportObjectAndChildren(cineware::BaseObject * ActorObject,cineware::BaseObject * DataObject,TSharedPtr<IDatasmithActorElement> ParentActor,const cineware::Matrix & WorldTransformMatrix,const FString & InstancePath,const FString & DatasmithLabel,const TArray<cineware::TextureTag * > & TextureTags)
```

[Разбор связанной реализации](symbols-0191.md#sym-190808)

Комментарий исходника

```
Imports a cineware actor, which might involve parsing another small hierarchy of subnodes and deformers
```

<a id="sym-190848"></a>

## FDatasmithC4DImporter::ImportHierarchy

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 144 · prototype

```
void FDatasmithC4DImporter::ImportHierarchy(cineware::BaseObject * ActorObject,cineware::BaseObject * DataObject,TSharedPtr<IDatasmithActorElement> ParentActor,const cineware::Matrix & WorldTransformMatrix,const FString & InstancePath,const TArray<cineware::TextureTag * > & TextureTags)
```

[Разбор связанной реализации](symbols-0191.md#sym-190809)

Комментарий исходника

```
Traverse the cineware actor hierarchy importing all nodes
```

<a id="sym-190849"></a>

## FDatasmithC4DImporter::AddChildActor

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 150 · prototype

```
bool FDatasmithC4DImporter::AddChildActor(cineware::BaseObject * Object,TSharedPtr<IDatasmithActorElement> ParentActor,cineware::Matrix WorldTransformMatrix,const TSharedPtr<IDatasmithActorElement> & Actor)
```

[Разбор связанной реализации](symbols-0191.md#sym-190777)

Комментарий исходника

```
Adds Actor as a child of ParentActor using the corresponding WorldTransformMatrix. Object is the corresponding cineware Object to Actor.
This will also do the necessary coordinate system conversions between cineware and Unreal.
```

<a id="sym-190850"></a>

## FDatasmithC4DImporter::DECLARE_EVENT_TwoParams

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 153 · function

```
FDatasmithC4DImporter::DECLARE_EVENT_TwoParams(FDatasmithC4DTranslator,FPreTranslateEvent,cineware::BaseDocument *,const FString &)
```

Границы Ctags · строки 153–154

```
154 Возвращает PreTranslateEvent
```

<a id="sym-190851"></a>

## FDatasmithC4DImporter::GetDocumentDefaultColor

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 162 · prototype

```
FVector FDatasmithC4DImporter::GetDocumentDefaultColor()
```

[Разбор связанной реализации](symbols-0191.md#sym-190804)

<a id="sym-190852"></a>

## FDatasmithC4DImporter::GetActiveTextureTags

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 165 · prototype

```
TArray<cineware::TextureTag * > FDatasmithC4DImporter::GetActiveTextureTags(const cineware::BaseObject * Object,const TArray<cineware::TextureTag * > & OrderedTextureTags)
```

[Разбор связанной реализации](symbols-0191.md#sym-190805)

Комментарий исходника

```
Returns the TextureTags that should affect this object. May check parent objects, so relies on CachesOriginalObject
```

<a id="sym-190853"></a>

## FDatasmithC4DImporter::RegisterInstancedHierarchy

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 171 · prototype

```
void FDatasmithC4DImporter::RegisterInstancedHierarchy(cineware::BaseObject * InstanceRoot,cineware::BaseObject * OriginalRoot)
```

[Разбор связанной реализации](symbols-0191.md#sym-190806)

Комментарий исходника

```
Traverses the original and instanced hierarchy simultaneously and register links between instanced objects and their originals
```

<a id="sym-190854"></a>

## FDatasmithC4DImporter::RedirectInstancedAnimations

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DImporter.h, строка 178 · prototype

```
void FDatasmithC4DImporter::RedirectInstancedAnimations()
```

[Разбор связанной реализации](symbols-0191.md#sym-190807)

Комментарий исходника

```
Replaces the values of ActorElementToAnimationSources to point to the original objects, in case they are instanced objects.
This is required because we need to parse the instanced hierarchy to fetch the correct polygons and materials, but Cinema 4D only places animations
on the original hierarchy.
```

<a id="sym-190855"></a>

## cineware::MemAllocNC

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DMelangeSDKOverload.cpp, строка 25 · function

```
void * cineware::MemAllocNC(Int size)
```

Возвращает результат FMemory::Malloc с аргументами size > 0 ? size : 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–31

```
30 Возвращает FMemory::Malloc(size > 0 ? size : 1)
```

<a id="sym-190856"></a>

## cineware::MemAlloc

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DMelangeSDKOverload.cpp, строка 33 · function

```
void * cineware::MemAlloc(Int size)
```

AST · строки 33–41

```
35 Объявляет — void* mem = MemAllocNC(size);
36 Если (!mem)
38   Возвращает nullptr
40 Возвращает FMemory::Memset(mem, 0, size)
```

<a id="sym-190857"></a>

## cineware::MemRealloc

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DMelangeSDKOverload.cpp, строка 43 · function

```
void * cineware::MemRealloc(void * orimem,Int size)
```

Возвращает результат FMemory::Realloc с аргументами orimem, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает FMemory::Realloc(orimem, size)
```

<a id="sym-190858"></a>

## cineware::MemFree

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DMelangeSDKOverload.cpp, строка 48 · function

```
void cineware::MemFree(void * & mem)
```

AST · строки 48–56

```
50 Если (!mem)
52   Завершает вызов без значения
54 Вызывает FMemory::Free(mem)
55 Записывает в mem значение nullptr
```

<a id="sym-190859"></a>

## GetWriterInfo

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DMelangeSDKOverload.cpp, строка 62 · function

```
void GetWriterInfo(cineware::Int32 & id,cineware::String & appname)
```

AST · строки 62–77

```
74 Записывает в id значение 1050125
76 Записывает в appname значение "Datasmith C4D Importer"
```

<a id="sym-190860"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DTranslator.cpp, строка 24 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(DatasmithC4DTranslatorLog,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-190861"></a>

## NotifyImprovedImporter

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DTranslator.cpp, строка 26 · prototype

```
void NotifyImprovedImporter()
```

[Разбор связанной реализации](symbols-0191.md#sym-190870)

<a id="sym-190862"></a>

## FDatasmithC4DTranslator::Initialize

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DTranslator.cpp, строка 28 · function

```
void FDatasmithC4DTranslator::Initialize(FDatasmithTranslatorCapabilities & OutCapabilities)
```

AST · строки 28–35

```
30 Записывает в OutCapabilities.bIsEnabled значение true
31 Записывает в OutCapabilities.bParallelLoadStaticMeshSupported значение true
33 Объявляет — TArray<FFileFormatInfo>& Formats = OutCapabilities.SupportedFileFormats;
34 Вызывает Formats.Emplace(TEXT("c4d"), TEXT("Cinema 4D file format"))
```

<a id="sym-190863"></a>

## FDatasmithC4DTranslator::LoadScene

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DTranslator.cpp, строка 37 · function

```
bool FDatasmithC4DTranslator::LoadScene(TSharedRef<IDatasmithScene> OutScene)
```

AST · строки 37–52

```
39 Вызывает NotifyImprovedImporter()
41 Вызывает OutScene->SetHost(TEXT("C4DTranslator"))
43 Если (!Importer.IsValid())
45   Объявляет — FDatasmithC4DImportOptions C4DImportOptions;
46   Записывает в Importer значение MakeShared<FDatasmithC4DImporter>(OutScene, C4DImportOptions)
49 Вызывает Importer->OpenFile(GetSource().GetSourceFile())
51 Возвращает Importer->ProcessScene()
```

<a id="sym-190864"></a>

## FDatasmithC4DTranslator::UnloadScene

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DTranslator.cpp, строка 54 · function

```
void FDatasmithC4DTranslator::UnloadScene()
```

AST · строки 54–60

```
56 Если (Importer)
58   Вызывает Importer->UnloadScene()
```

<a id="sym-190865"></a>

## FDatasmithC4DTranslator::LoadStaticMesh

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DTranslator.cpp, строка 62 · function

```
bool FDatasmithC4DTranslator::LoadStaticMesh(const TSharedRef<IDatasmithMeshElement> MeshElement,FDatasmithMeshElementPayload & OutMeshPayload)
```

AST · строки 62–76

```
64 Если (ensure(Importer.IsValid()))
66   Объявляет — TArray<FMeshDescription> MeshDescriptions;
67   Вызывает Importer->GetGeometriesForMeshElementAndRelease(MeshElement, MeshDescriptions)
68   Если (MeshDescriptions.Num() > 0)
70     Вызывает OutMeshPayload.LodMeshes.Add(MoveTemp(MeshDescriptions[0]))
71     Возвращает true
75 Возвращает false
```

<a id="sym-190866"></a>

## FDatasmithC4DTranslator::LoadLevelSequence

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DTranslator.cpp, строка 78 · function

```
bool FDatasmithC4DTranslator::LoadLevelSequence(const TSharedRef<IDatasmithLevelSequenceElement> LevelSequenceElement,FDatasmithLevelSequencePayload & OutLevelSequencePayload)
```

AST · строки 78–90

```
80 Если (ensure(Importer.IsValid()))
82   Если (LevelSequenceElement == Importer->GetLevelSequence())
85     Возвращает true
89 Возвращает false
```

<a id="sym-190867"></a>

## FDatasmithC4DTranslator::GetSceneImportOptions

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DTranslator.cpp, строка 92 · function

```
void FDatasmithC4DTranslator::GetSceneImportOptions(TArray<TObjectPtr<UDatasmithOptionsBase>> & Options)
```

AST · строки 92–95

```
94 Вызывает Options.Add(GetOrCreateC4DImportOptions())
```

<a id="sym-190868"></a>

## FDatasmithC4DTranslator::SetSceneImportOptions

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DTranslator.cpp, строка 97 · function

```
void FDatasmithC4DTranslator::SetSceneImportOptions(const TArray<TObjectPtr<UDatasmithOptionsBase>> & Options)
```

AST · строки 97–120

```
99 Перебор — for (const TObjectPtr<UDatasmithOptionsBase>& OptionPtr : Options)
101   Если (UDatasmithC4DImportOptions* InImportOptions = Cast<UDatasmithC4DImportOptions>(OptionPtr))
103     Записывает в ImportOptions значение InImportOptions
107 Если (Importer.IsValid())
109   Объявляет — FDatasmithC4DImportOptions C4DImportOptions;
110   Записывает в C4DImportOptions.bImportEmptyMesh значение ImportOptions->bImportEmptyMesh
111   Ветка препроцессора — #if WITH_EDITORONLY_DATA
112     Записывает в C4DImportOptions.bExportToUDatasmith значение ImportOptions->bExportToUDatasmith
114   Записывает в C4DImportOptions.bAlwaysGenerateNormals значение ImportOptions->bAlwaysGenerateNormals
115   Записывает в C4DImportOptions.ScaleVertices значение ImportOptions->ScaleVertices
116   Записывает в C4DImportOptions.bOptimizeEmptySingleChildActors значение ImportOptions->bOptimizeEmptySingleChildActors
118   Вызывает Importer->SetImportOptions(C4DImportOptions)
```

<a id="sym-190869"></a>

## FDatasmithC4DTranslator::GetOrCreateC4DImportOptions

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DTranslator.cpp, строка 122 · function

```
TObjectPtr<UDatasmithC4DImportOptions> & FDatasmithC4DTranslator::GetOrCreateC4DImportOptions()
```

Границы Ctags · строки 122–129

```
124 Если (!ImportOptions)
126   Записывает в ImportOptions значение Datasmith::MakeOptionsObjectPtr<UDatasmithC4DImportOptions>()
128 Возвращает ImportOptions
```

<a id="sym-190870"></a>

## NotifyImprovedImporter

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DTranslator.cpp, строка 133 · function

```
void NotifyImprovedImporter()
```

AST · строки 133–164

```
135 Ветка препроцессора — #if WITH_EDITOR
136   Если (!IsInGameThread() && !IsInSlateThread() && !IsInAsyncLoadingThread())
138     Завершает вызов без значения
141   Если (IsRunningCommandlet())
143     Завершает вызов без значения
146   Вызывает UE_LOGF(DatasmithC4DTranslatorLog, Warning, "Old DatasmithC4DTranslator loaded")
148   Объявляет — const FText Msg = FText::Format(LOCTEXT("DatasmithC4DImporterLoaded", "Improved Cineware Import available at {0}"), FText::FromString(IMPROVED_IMPORTER_URL));
151   Объявляет — FNotificationInfo Info(Msg);
152   Записывает в Info.ExpireDuration значение 8.0f
153   Записывает в Info.bUseLargeFont значение true
154   Записывает в Info.bUseSuccessFailIcons значение true
155   Записывает в Info.Image значение FAppStyle::GetBrush(TEXT("MessageLog.Warning"))
156   Записывает в Info.Hyperlink значение FSimpleDelegate::CreateLambda([]() { const FString URL = IMPROVED_IMPORTER_URL; FPlatformProcess::LaunchURL(*URL, nullptr, nullptr); })
160   Записывает в Info.HyperlinkText значение LOCTEXT("GoToMaxon", "Go to Maxon...")
162   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-190871"></a>

## NotifyImprovedImporter::__anonbd2a81b30102

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DTranslator.cpp, строка 156 · function

```
NotifyImprovedImporter::__anonbd2a81b30102()
```

Лямбда AST · строки 156–159

```
156 Захват лямбды — []
157 Объявляет — const FString URL = IMPROVED_IMPORTER_URL;
158 Вызывает FPlatformProcess::LaunchURL(*URL, nullptr, nullptr)
```

<a id="sym-190872"></a>

## FDatasmithC4DTranslator::GetFName

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DTranslator.h, строка 15 · function

```
FName FDatasmithC4DTranslator::GetFName() const
```

AST · строки 15–15

```
15 Возвращает "DatasmithC4DTranslator"
```

<a id="sym-190873"></a>

## FDatasmithC4DTranslator::Initialize

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DTranslator.h, строка 18 · function

```
void FDatasmithC4DTranslator::Initialize(FDatasmithTranslatorCapabilities & OutCapabilities)
```

Выполняет присваивание OutCapabilities.bIsEnabled из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 18–18

```
18 Записывает в OutCapabilities.bIsEnabled значение false
```

<a id="sym-190874"></a>

## FDatasmithC4DTranslator::Initialize

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DTranslator.h, строка 21 · prototype

```
void FDatasmithC4DTranslator::Initialize(FDatasmithTranslatorCapabilities & OutCapabilities)
```

[Разбор связанной реализации](symbols-0191.md#sym-190862)

<a id="sym-190875"></a>

## FDatasmithC4DTranslator::LoadScene

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DTranslator.h, строка 22 · prototype

```
bool FDatasmithC4DTranslator::LoadScene(TSharedRef<IDatasmithScene> OutScene)
```

[Разбор связанной реализации](symbols-0191.md#sym-190863)

<a id="sym-190876"></a>

## FDatasmithC4DTranslator::UnloadScene

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DTranslator.h, строка 23 · prototype

```
void FDatasmithC4DTranslator::UnloadScene()
```

[Разбор связанной реализации](symbols-0191.md#sym-190864)

<a id="sym-190877"></a>

## FDatasmithC4DTranslator::LoadStaticMesh

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DTranslator.h, строка 25 · prototype

```
bool FDatasmithC4DTranslator::LoadStaticMesh(const TSharedRef<IDatasmithMeshElement> MeshElement,FDatasmithMeshElementPayload & OutMeshPayload)
```

[Разбор связанной реализации](symbols-0191.md#sym-190865)

<a id="sym-190878"></a>

## FDatasmithC4DTranslator::LoadLevelSequence

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DTranslator.h, строка 26 · prototype

```
bool FDatasmithC4DTranslator::LoadLevelSequence(const TSharedRef<IDatasmithLevelSequenceElement> LevelSequenceElement,FDatasmithLevelSequencePayload & OutLevelSequencePayload)
```

[Разбор связанной реализации](symbols-0191.md#sym-190866)

<a id="sym-190879"></a>

## FDatasmithC4DTranslator::GetSceneImportOptions

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DTranslator.h, строка 28 · prototype

```
void FDatasmithC4DTranslator::GetSceneImportOptions(TArray<TObjectPtr<UDatasmithOptionsBase>> & Options)
```

[Разбор связанной реализации](symbols-0191.md#sym-190867)

<a id="sym-190880"></a>

## FDatasmithC4DTranslator::SetSceneImportOptions

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DTranslator.h, строка 29 · prototype

```
void FDatasmithC4DTranslator::SetSceneImportOptions(const TArray<TObjectPtr<UDatasmithOptionsBase>> & Options)
```

[Разбор связанной реализации](symbols-0191.md#sym-190868)

<a id="sym-190881"></a>

## FDatasmithC4DTranslator::GetOrCreateC4DImportOptions

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DTranslator.h, строка 36 · prototype

```
TObjectPtr<UDatasmithC4DImportOptions> & FDatasmithC4DTranslator::GetOrCreateC4DImportOptions()
```

[Разбор связанной реализации](symbols-0191.md#sym-190869)

<a id="sym-190882"></a>

## FC4DTranslatorModule::FC4DTranslatorModule

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DTranslatorModule.cpp, строка 31 · function

```
FC4DTranslatorModule::FC4DTranslatorModule()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-190883"></a>

## FC4DTranslatorModule::StartupModule

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DTranslatorModule.cpp, строка 36 · function

```
void FC4DTranslatorModule::StartupModule()
```

AST · строки 36–56

```
38 Ветка препроцессора — #if WITH_EDITOR
39   Объявляет — const FString EnvVariable = FPlatformMisc::GetEnvironmentVariable(TEXT("DATASMITHC4D_DEBUG"));
40   Если (!EnvVariable.IsEmpty())
42     Цикл — for (TFieldIterator<FProperty> It(UDatasmithC4DImportOptions::StaticClass()); It; ++It)
44       Объявляет — FProperty* Property = *It;
45       Если (Property && Property->HasMetaData(TEXT("Category")) && Property->GetMetaData(TEXT("Category")) == TEXT("DebugProperty"))
47         Вызывает Property->SetMetaData(TEXT("Category"), TEXT("PrivateSettings"))
55 Вызывает Datasmith::RegisterTranslator<FDatasmithC4DTranslator>()
```

<a id="sym-190884"></a>

## FC4DTranslatorModule::ShutdownModule

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DTranslatorModule.cpp, строка 58 · function

```
void FC4DTranslatorModule::ShutdownModule()
```

AST · строки 58–64

```
60 Если (FModuleManager::Get().IsModuleLoaded(TEXT("DatasmithTranslator")))
62   Вызывает Datasmith::UnregisterTranslator<FDatasmithC4DTranslator>()
```

<a id="sym-190885"></a>

## FC4DTranslatorModule::StartupModule

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DTranslatorModule.cpp, строка 74 · function

```
void FC4DTranslatorModule::StartupModule()
```

AST · строки 74–76

```
75 Пустое тело функции.
```

<a id="sym-190886"></a>

## FC4DTranslatorModule::ShutdownModule

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DTranslatorModule.cpp, строка 78 · function

```
void FC4DTranslatorModule::ShutdownModule()
```

AST · строки 78–80

```
79 Пустое тело функции.
```

<a id="sym-190887"></a>

## IMPLEMENT_MODULE

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DTranslatorModule.cpp, строка 84 · prototype

```
IMPLEMENT_MODULE(FC4DTranslatorModule,DatasmithC4DTranslator)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-190888"></a>

## MelangeGetInt32

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.cpp, строка 17 · function

```
int32 MelangeGetInt32(cineware::BaseList2D * Object,cineware::Int32 Parameter)
```

AST · строки 17–28

```
19 Если (Object)
21   Объявляет — cineware::GeData Data;
22   Если (Object->GetParameter(Parameter, Data) && Data.GetType() == cineware::DA_LONG)
24     Возвращает static_cast<int32>(Data.GetInt32())
27 Возвращает 0
```

<a id="sym-190889"></a>

## MelangeGetInt64

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.cpp, строка 30 · function

```
int64 MelangeGetInt64(cineware::BaseList2D * Object,cineware::Int32 Parameter)
```

AST · строки 30–41

```
32 Если (Object)
34   Объявляет — cineware::GeData Data;
35   Если (Object->GetParameter(Parameter, Data) && Data.GetType() == cineware::DA_LLONG)
37     Возвращает static_cast<int64>(Data.GetInt64())
40 Возвращает 0
```

<a id="sym-190890"></a>

## MelangeGetBool

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.cpp, строка 43 · function

```
bool MelangeGetBool(cineware::BaseList2D * Object,cineware::Int32 Parameter)
```

AST · строки 43–54

```
45 Если (Object)
47   Объявляет — cineware::GeData Data;
48   Если (Object->GetParameter(Parameter, Data) && Data.GetType() == cineware::DA_LONG)
50     Возвращает Data.GetBool()
53 Возвращает false
```

<a id="sym-190891"></a>

## MelangeGetDouble

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.cpp, строка 56 · function

```
double MelangeGetDouble(cineware::BaseList2D * Object,cineware::Int32 Parameter)
```

AST · строки 56–74

```
58 Если (Object)
60   Объявляет — cineware::GeData Data;
61   Если (Object->GetParameter(Parameter, Data))
63     Если (Data.GetType() == cineware::DA_REAL)
65       Возвращает static_cast<double>(Data.GetFloat())
67     Иначе
67       Если (Data.GetType() == cineware::DA_TIME)
69         Возвращает static_cast<double>(Data.GetTime().Get())
73 Возвращает 0.0
```

<a id="sym-190892"></a>

## MelangeGetVector

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.cpp, строка 76 · function

```
FVector MelangeGetVector(cineware::BaseList2D * Object,cineware::Int32 Parameter)
```

AST · строки 76–87

```
78 Если (Object)
80   Объявляет — cineware::GeData Data;
81   Если (Object->GetParameter(Parameter, Data) && Data.GetType() == cineware::DA_VECTOR)
83     Возвращает MelangeVectorToFVector(Data.GetVector())
86 Возвращает FVector::ZeroVector
```

<a id="sym-190893"></a>

## MelangeGetMatrix

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.cpp, строка 89 · function

```
FMatrix MelangeGetMatrix(cineware::BaseList2D * Object,cineware::Int32 Parameter)
```

AST · строки 89–103

```
91 Если (Object)
93   Объявляет — cineware::GeData Data;
94   Если (Object->GetParameter(Parameter, Data) && Data.GetType() == cineware::DA_MATRIX)
96     Возвращает MelangeMatrixToFMatrix(Data.GetMatrix())
100 Объявляет — FMatrix Result;
101 Вызывает Result.SetIdentity()
102 Возвращает Result
```

<a id="sym-190894"></a>

## MelangeGetByteArray

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.cpp, строка 105 · function

```
TArray<uint8> MelangeGetByteArray(cineware::BaseList2D * Object,cineware::Int32 Parameter)
```

AST · строки 105–119

```
107 Объявляет — TArray<uint8> Result;
108 Если (Object)
110   Объявляет — cineware::GeData Data;
111   Если (Object->GetParameter(Parameter, Data) && Data.GetType() == cineware::DA_BYTEARRAY)
113     Объявляет — const cineware::ByteArray& Arr = Data.GetByteArray();
114     Вызывает Result.SetNumUninitialized(static_cast<int32>(Arr.size))
115     Вызывает FMemory::Memcpy(Result.GetData(), Arr.mem, Arr.size)
118 Возвращает Result
```

<a id="sym-190895"></a>

## MelangeGetString

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.cpp, строка 121 · function

```
FString MelangeGetString(cineware::BaseList2D * Object,cineware::Int32 Parameter)
```

AST · строки 121–139

```
123 Если (Object)
125   Объявляет — cineware::GeData Data;
126   Если (Object->GetParameter(Parameter, Data))
128     Если (Data.GetType() == cineware::DA_STRING)
130       Возвращает MelangeStringToFString(Data.GetString())
132     Иначе
132       Если (Data.GetType() == cineware::DA_FILENAME)
134         Возвращает MelangeFilenameToPath(Data.GetFilename())
138 Возвращает FString()
```

<a id="sym-190896"></a>

## MelangeGetLink

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.cpp, строка 141 · function

```
cineware::BaseList2D * MelangeGetLink(cineware::BaseList2D * Object,cineware::Int32 Parameter)
```

AST · строки 141–152

```
143 Если (Object)
145   Объявляет — cineware::GeData Data;
146   Если (Object->GetParameter(Parameter, Data) && Data.GetType() == cineware::DA_ALIASLINK)
148     Возвращает Data.GetLink()
151 Возвращает nullptr
```

<a id="sym-190897"></a>

## MelangeGetFloat

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.cpp, строка 154 · function

```
float MelangeGetFloat(cineware::BaseList2D * Object,cineware::Int32 Parameter)
```

AST · строки 154–157

```
156 Возвращает static_cast<float>(MelangeGetDouble(Object, Parameter))
```

<a id="sym-190898"></a>

## ConvertMelangePosition

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.cpp, строка 159 · function

```
FVector ConvertMelangePosition(const cineware::Vector32 & MelangePosition,float WorldUnitScale)
```

AST · строки 159–162

```
161 Возвращает ConvertMelangePosition(MelangeVectorToFVector(MelangePosition), WorldUnitScale)
```

<a id="sym-190899"></a>

## ConvertMelangePosition

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.cpp, строка 164 · function

```
FVector ConvertMelangePosition(const cineware::Vector64 & MelangePosition,float WorldUnitScale)
```

AST · строки 164–167

```
166 Возвращает ConvertMelangePosition(MelangeVectorToFVector(MelangePosition), WorldUnitScale)
```

<a id="sym-190900"></a>

## ConvertMelangePosition

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.cpp, строка 169 · function

```
FVector ConvertMelangePosition(const FVector & MelangePosition,float WorldUnitScale)
```

AST · строки 169–172

```
171 Возвращает WorldUnitScale * FVector(MelangePosition.X, -MelangePosition.Z, MelangePosition.Y)
```

<a id="sym-190901"></a>

## ConvertMelangeDirection

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.cpp, строка 174 · function

```
FVector ConvertMelangeDirection(const cineware::Vector32 & MelangePosition)
```

AST · строки 174–177

```
176 Возвращает ConvertMelangeDirection(MelangeVectorToFVector(MelangePosition))
```

<a id="sym-190902"></a>

## ConvertMelangeDirection

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.cpp, строка 179 · function

```
FVector ConvertMelangeDirection(const cineware::Vector64 & MelangePosition)
```

AST · строки 179–182

```
181 Возвращает ConvertMelangeDirection(MelangeVectorToFVector(MelangePosition))
```

<a id="sym-190903"></a>

## ConvertMelangeDirection

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.cpp, строка 184 · function

```
FVector ConvertMelangeDirection(const FVector & MelangePosition)
```

Возвращает результат FVector с аргументами MelangePosition.X, -MelangePosition.Z, MelangePosition.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает FVector(MelangePosition.X, -MelangePosition.Z, MelangePosition.Y)
```

<a id="sym-190904"></a>

## MelangeVectorToFVector

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.cpp, строка 189 · function

```
FVector MelangeVectorToFVector(const cineware::Vector32 & MelangeVector)
```

Возвращает результат FVector с аргументами MelangeVector.x, MelangeVector.y, MelangeVector.z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает FVector(MelangeVector.x, MelangeVector.y, MelangeVector.z)
```

<a id="sym-190905"></a>

## MelangeVectorToFVector

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.cpp, строка 194 · function

```
FVector MelangeVectorToFVector(const cineware::Vector64 & MelangeVector)
```

AST · строки 194–199

```
196 Возвращает FVector(static_cast<float>(MelangeVector.x), static_cast<float>(MelangeVector.y), static_cast<float>(MelangeVector.z))
```

<a id="sym-190906"></a>

## MelangeVector4ToFVector4

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.cpp, строка 201 · function

```
FVector4 MelangeVector4ToFVector4(const cineware::Vector4d32 & MelangeVector)
```

Возвращает результат FVector4 с аргументами MelangeVector.x, MelangeVector.y, MelangeVector.z, MelangeVector.w. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает FVector4(MelangeVector.x, MelangeVector.y, MelangeVector.z, MelangeVector.w)
```

<a id="sym-190907"></a>

## MelangeVector4ToFVector4

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.cpp, строка 206 · function

```
FVector4 MelangeVector4ToFVector4(const cineware::Vector4d64 & MelangeVector)
```

AST · строки 206–212

```
208 Возвращает FVector4(static_cast<float>(MelangeVector.x), static_cast<float>(MelangeVector.y), static_cast<float>(MelangeVector.z), static_cast<float>(MelangeVector.w))
```

<a id="sym-190908"></a>

## MelangeMatrixToFMatrix

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.cpp, строка 214 · function

```
FMatrix MelangeMatrixToFMatrix(const cineware::Matrix & Matrix)
```

AST · строки 214–220

```
216 Возвращает FMatrix(MelangeVectorToFVector(Matrix.v1), MelangeVectorToFVector(Matrix.v2), MelangeVectorToFVector(Matrix.v3), MelangeVectorToFVector(Matrix.off))
```

<a id="sym-190909"></a>

## MelangeStringToFString

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.cpp, строка 222 · function

```
FString MelangeStringToFString(const cineware::String & MelangeString)
```

AST · строки 222–226

```
224 Объявляет — TUniquePtr<cineware::Char> CStr(MelangeString.GetCStringCopy());
225 Возвращает CStr.Get()
```

<a id="sym-190910"></a>

## MD5FromString

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.cpp, строка 228 · function

```
FString MD5FromString(const FString & Value)
```

AST · строки 228–235

```
230 Объявляет — FMD5 MD5;
231 Вызывает MD5.Update(reinterpret_cast<const uint8*>(*Value), sizeof(TCHAR)*Value.Len())
232 Объявляет — uint8 MD5Hash[16];
233 Вызывает MD5.Final(MD5Hash)
234 Возвращает BytesToHex(MD5Hash, 16)
```

<a id="sym-190911"></a>

## MelangeFilenameToPath

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.cpp, строка 237 · function

```
FString MelangeFilenameToPath(const cineware::Filename & Filename)
```

AST · строки 237–240

```
239 Возвращает MelangeStringToFString(Filename.GetString())
```

<a id="sym-190912"></a>

## SearchForFile

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.cpp, строка 242 · function

```
FString SearchForFile(FString Filename,const FString & C4dDocumentFilename)
```

AST · строки 242–289

```
244 Вызывает FPaths::NormalizeFilename(Filename)
246 Если (FPaths::FileExists(Filename))
248   Возвращает Filename
251 Объявляет — FString DocumentPath = FPaths::GetPath(C4dDocumentFilename);
254 Если (FPaths::IsRelative(Filename))
256   Объявляет — FString AbsolutePath = FPaths::Combine(DocumentPath, Filename);
258   Если (FPaths::FileExists(AbsolutePath))
260     Возвращает AbsolutePath
266 Объявляет — FString CleanFilename = FPaths::GetCleanFilename(Filename);
267 Объявляет — FString LocalPath = FPaths::Combine(DocumentPath, CleanFilename);
268 Если (FPaths::FileExists(LocalPath))
270   Возвращает LocalPath
274 Объявляет — FString PathInTex = FPaths::Combine(DocumentPath, FString("tex"), CleanFilename);
275 Если (FPaths::FileExists(PathInTex))
277   Возвращает PathInTex
281 Объявляет — TArray<FString> FoundFiles;
282 Вызывает IFileManager::Get().FindFilesRecursive(FoundFiles, *DocumentPath, *CleanFilename, true, false)
283 Если (FoundFiles.Num() > 0)
285   Возвращает FoundFiles[0]
288 Возвращает ""
```

<a id="sym-190913"></a>

## MelangeObjectName

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.cpp, строка 291 · function

```
FString MelangeObjectName(cineware::BaseList2D * Object)
```

AST · строки 291–299

```
293 Если (!Object)
295   Возвращает FString(TEXT("Invalid object"))
298 Возвращает MelangeStringToFString(Object->GetName())
```

<a id="sym-190914"></a>

## MelangeObjectTypeName

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.cpp, строка 301 · function

```
FString MelangeObjectTypeName(cineware::BaseList2D * Object)
```

AST · строки 301–309

```
303 Если (!Object)
305   Возвращает FString(TEXT("Invalid object"))
308 Возвращает MelangeStringToFString(cineware::String(cineware::GetObjectTypeName(Object->GetType())))
```

<a id="sym-190915"></a>

## GeDataToString

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.cpp, строка 311 · function

```
FString GeDataToString(const cineware::GeData & Data)
```

AST с фрагментами · строки 311–356

```
313 Выбор ветви — switch (Data.GetType())
315   Ветка cineware::DA_NIL
316     Возвращает TEXT("NIL")
317   Ветка cineware::DA_VOID
318     Возвращает TEXT("VOID")
319   Ветка cineware::DA_LONG
320     Возвращает FString::Printf(TEXT("%d"), Data.GetInt32())
321   Ветка cineware::DA_REAL
322     Возвращает FString::Printf(TEXT("%f"), Data.GetFloat())
323   Ветка cineware::DA_TIME
324     Возвращает FString::Printf(TEXT("%f"), Data.GetTime().Get())
325   Ветка cineware::DA_VECTOR
326     Возвращает MelangeVectorToFVector(Data.GetVector()).ToString()
327   Ветка cineware::DA_MATRIX
328     Возвращает MelangeMatrixToFMatrix(Data.GetMatrix()).ToString()
329   Ветка cineware::DA_LLONG
330     Возвращает FString::Printf(TEXT("%" INT64_FMT), Data.GetInt64())
331   Ветка cineware::DA_BYTEARRAY
333     Объявляет — const cineware::ByteArray& Arr = Data.GetByteArray();
334     Возвращает BytesToHex(static_cast<const uint8*>(Arr.mem), static_cast<int32>(Arr.size))
336   Ветка cineware::DA_STRING
337     Возвращает MelangeStringToFString(Data.GetString())
338   Ветка cineware::DA_FILENAME
339     Возвращает MelangeFilenameToPath(Data.GetFilename())
340   Ветка cineware::DA_CONTAINER
341     Возвращает FString::Printf(TEXT("%d"), Data.GetContainer()->GetId())
342   Ветка cineware::DA_ALIASLINK
344     Объявляет — cineware::BaseList2D* Target = Data.GetLink();
345     Возвращает FString::Printf(TEXT("%s @0x%llx"), *MelangeObjectName(Target), Target)
347   Ветка cineware::DA_MARKER
348     Возвращает TEXT("MARKER")
349   Ветка cineware::DA_MISSINGPLUG
350     Возвращает TEXT("MISSINGPLUG")
351   Ветка default
352     Выходит из ближайшего цикла или switch — break;
355 Возвращает TEXT("UNKNOWN")
```

<a id="sym-190916"></a>

## GeTypeToString

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.cpp, строка 358 · function

```
FString GeTypeToString(int32 GeType)
```

AST · строки 358–391

```
360 Операция — using GeTypeEntry = TPairInitializer<const int32&, const FString&>;
361 Объявляет — const static TMap<int32, FString> GeTypes ({ GeTypeEntry(cineware::DA_NIL, TEXT("DA_NIL (no value)")), GeTypeEntry(cineware::DA_VOID, TEXT("DA_VOID (void pointer)")), GeTypeEntry(cineware::DA_LONG, TEXT("DA_LONG (int32)")), GeTypeEntry(cineware::DA_REAL, TEXT("DA_REAL (double)")), GeTypeEntry(cineware::DA_TIME, TEXT("DA_TIME (double)")), GeTypeEntry(cineware::DA_VECTOR, TEXT("DA_VECTOR (cineware::Vector)")), GeTypeEntry(cineware::DA_MATRIX, TEXT("DA_MATRIX (cineware::Matrix)")), GeTypeEntry(cineware::DA_LLONG, TEXT("DA_LLONG (int64)")), GeTypeEntry(cineware::DA_BYTEARRAY, TEXT("DA_BYTEARRAY (void pointer)")), GeTypeEntry(cineware::DA_STRING, TEXT("DA_STRING (cineware::String)")), GeTypeEntry(cineware::DA_FILENAME, TEXT("DA_FILENAME (cineware::Filename)")), GeTypeEntry(cineware::DA_CONTAINER, TEXT("DA_CONTAINER (cineware::BaseContainer)")), GeTypeEntry(cineware::DA_ALIASLINK, TEXT("DA_ALIASLINK (cineware::BaseLink)")), GeTypeEntry(cineware::DA_MARKER, TEXT("DA_MARKER (not used)")), GeTypeEntry(cineware::DA_MISSINGPLUG, TEXT("DA_MISSINGPLUG (missing datatype plugin)")) });
380 Если (const FString* FoundTypeName = GeTypes.Find(GeType))
382   Возвращает *FoundTypeName
385 Иначе
385   Если (GeType > 1000000)
387     Возвращает TEXT("DA_CUSTOMDATATYPE (?)")
390 Возвращает TEXT("UNKNOWN_TYPE (?)")
```

<a id="sym-190917"></a>

## MelangeParameterValueToString

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.cpp, строка 393 · function

```
FString MelangeParameterValueToString(cineware::BaseList2D * Object,cineware::Int32 ParameterID)
```

AST · строки 393–404

```
395 Если (Object)
397   Объявляет — cineware::GeData Data;
398   Если (Object->GetParameter(ParameterID, Data))
400     Возвращает GeDataToString(Data)
403 Возвращает TEXT("")
```

<a id="sym-190918"></a>

## GetMelangeBaseList2dID

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.cpp, строка 406 · function

```
TOptional<FString> GetMelangeBaseList2dID(cineware::BaseList2D * BaseList)
```

AST · строки 406–424

```
408 Объявляет — TOptional<FString> MelangeID;
409 Если (BaseList)
411   Если (BaseList->GetUniqueIDCount() > 0)
413     Объявляет — cineware::Int32 AppId;
414     Объявляет — const cineware::Char* IdData;
415     Объявляет — cineware::Int Bytes;
416     Если (BaseList->GetUniqueIDIndex(0, AppId, IdData, Bytes))
418       Вызывает MelangeID.Emplace(BytesToHex(reinterpret_cast<const uint8*>(&AppId), sizeof(AppId)) + "_" + BytesToHex(reinterpret_cast<const uint8*>(IdData), static_cast<int32>(Bytes)))
423 Возвращает MelangeID
```

<a id="sym-190919"></a>

## MelangeGetInt32

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.h, строка 17 · prototype

```
int32 MelangeGetInt32(cineware::BaseList2D * Object,cineware::Int32 Parameter)
```

[Разбор связанной реализации](symbols-0191.md#sym-190888)

Комментарий исходника

```
Retrieves the value of a DA_LONG parameter of a cineware object as a cineware::Int32,
and static_casts it to an int32. Will return 0 if the parameter is invalid
```

<a id="sym-190920"></a>

## MelangeGetInt64

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.h, строка 23 · prototype

```
int64 MelangeGetInt64(cineware::BaseList2D * Object,cineware::Int32 Parameter)
```

[Разбор связанной реализации](symbols-0191.md#sym-190889)

Комментарий исходника

```
Retrieves the value of a DA_LLONG parameter of a cineware object
and returns it as an int64. Will return 0 if the parameter is invalid
```

<a id="sym-190921"></a>

## MelangeGetBool

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.h, строка 29 · prototype

```
bool MelangeGetBool(cineware::BaseList2D * Object,cineware::Int32 Parameter)
```

[Разбор связанной реализации](symbols-0191.md#sym-190890)

Комментарий исходника

```
Retrieves the value of a DA_LONG parameter of a cineware object as a cineware::Bool,
and returns it as a bool. Will return false if the parameter is invalid
```

<a id="sym-190922"></a>

## MelangeGetDouble

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.h, строка 35 · prototype

```
double MelangeGetDouble(cineware::BaseList2D * Object,cineware::Int32 Parameter)
```

[Разбор связанной реализации](symbols-0191.md#sym-190891)

Комментарий исходника

```
Retrieves the value of a DA_REAL parameter of a cineware object
and returns it as a double. Will return 0.0 if the parameter is invalid
```

<a id="sym-190923"></a>

## MelangeGetVector

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.h, строка 42 · prototype

```
FVector MelangeGetVector(cineware::BaseList2D * Object,cineware::Int32 Parameter)
```

[Разбор связанной реализации](symbols-0191.md#sym-190892)

Комментарий исходника

```
Retrieves the value of a DA_VECTOR parameter of a cineware object
and returns it as an FVector. No coordinate or color conversions are applied.
Will return FVector() if the parameter is invalid
```

<a id="sym-190924"></a>

## MelangeGetMatrix

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.h, строка 48 · prototype

```
FMatrix MelangeGetMatrix(cineware::BaseList2D * Object,cineware::Int32 Parameter)
```

[Разбор связанной реализации](symbols-0191.md#sym-190893)

Комментарий исходника

```
Retrieves the value of a DA_MATRIX parameter of a cineware object
and returns it as an FMatrix. Will return an identity matrix if the parameter is invalid
```

<a id="sym-190925"></a>

## MelangeGetByteArray

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.h, строка 54 · prototype

```
TArray<uint8> MelangeGetByteArray(cineware::BaseList2D * Object,cineware::Int32 Parameter)
```

[Разбор связанной реализации](symbols-0191.md#sym-190894)

Комментарий исходника

```
Retrieves the value of a DA_BYTEARRAY parameter of a cineware object
and returns it as an array of bytes. Will return TArray<uint8>() if the parameter is invalid
```

<a id="sym-190926"></a>

## MelangeGetString

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.h, строка 60 · prototype

```
FString MelangeGetString(cineware::BaseList2D * Object,cineware::Int32 Parameter)
```

[Разбор связанной реализации](symbols-0191.md#sym-190895)

Комментарий исходника

```
Retrieves the value of a DA_STRING or DA_FILENAME parameter of a cineware object
and returns it as a string. Will return FString() if the parameter is invalid
```

<a id="sym-190927"></a>

## MelangeGetLink

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.h, строка 66 · prototype

```
cineware::BaseList2D * MelangeGetLink(cineware::BaseList2D * Object,cineware::Int32 Parameter)
```

[Разбор связанной реализации](symbols-0191.md#sym-190896)

Комментарий исходника

```
Retrieves a the object pointed to by an DA_ALIASLINK parameter of a cineware object
and returns it. Will return nullptr if the parameter is invalid
```

<a id="sym-190928"></a>

## MelangeGetFloat

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.h, строка 72 · prototype

```
float MelangeGetFloat(cineware::BaseList2D * Object,cineware::Int32 Parameter)
```

[Разбор связанной реализации](symbols-0191.md#sym-190897)

Комментарий исходника

```
Retrieves the value of a DA_REAL (double) parameter from a cineware object and static_casts it to float.
Will return 0.0f if the parameter is invalid
```

<a id="sym-190929"></a>

## ConvertMelangePosition

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.h, строка 77 · prototype

```
FVector ConvertMelangePosition(const cineware::Vector32 & MelangePosition,float WorldUnitScale=1.0f)
```

[Разбор связанной реализации](symbols-0191.md#sym-190898)

Комментарий исходника

```
Converts a vector representing a position from the cineware coordinate system to the UnrealEditor coordinate system
```

<a id="sym-190930"></a>

## ConvertMelangePosition

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.h, строка 78 · prototype

```
FVector ConvertMelangePosition(const cineware::Vector64 & MelangePosition,float WorldUnitScale=1.0f)
```

[Разбор связанной реализации](symbols-0191.md#sym-190899)

<a id="sym-190931"></a>

## ConvertMelangePosition

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.h, строка 79 · prototype

```
FVector ConvertMelangePosition(const FVector & MelangePosition,float WorldUnitScale=1.0f)
```

[Разбор связанной реализации](symbols-0191.md#sym-190900)

<a id="sym-190932"></a>

## ConvertMelangeDirection

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.h, строка 84 · prototype

```
FVector ConvertMelangeDirection(const cineware::Vector32 & MelangePosition)
```

[Разбор связанной реализации](symbols-0191.md#sym-190901)

Комментарий исходника

```
Converts a vector representing a direction from the cineware coordinate system to the UnrealEditor coordinate system
```

<a id="sym-190933"></a>

## ConvertMelangeDirection

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.h, строка 85 · prototype

```
FVector ConvertMelangeDirection(const cineware::Vector64 & MelangePosition)
```

[Разбор связанной реализации](symbols-0191.md#sym-190902)

<a id="sym-190934"></a>

## ConvertMelangeDirection

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.h, строка 86 · prototype

```
FVector ConvertMelangeDirection(const FVector & MelangePosition)
```

[Разбор связанной реализации](symbols-0191.md#sym-190903)

<a id="sym-190935"></a>

## MelangeVectorToFVector

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.h, строка 91 · prototype

```
FVector MelangeVectorToFVector(const cineware::Vector32 & MelangeVector)
```

[Разбор связанной реализации](symbols-0191.md#sym-190904)

Комментарий исходника

```
Converts a cineware::Vector into an FVector
```

<a id="sym-190936"></a>

## MelangeVectorToFVector

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.h, строка 92 · prototype

```
FVector MelangeVectorToFVector(const cineware::Vector64 & MelangeVector)
```

[Разбор связанной реализации](symbols-0191.md#sym-190905)

<a id="sym-190937"></a>

## MelangeVector4ToFVector4

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.h, строка 97 · prototype

```
FVector4 MelangeVector4ToFVector4(const cineware::Vector4d32 & MelangeVector)
```

[Разбор связанной реализации](symbols-0191.md#sym-190906)

Комментарий исходника

```
Converts a cineware::Vector4d32 into an FVector4
```

<a id="sym-190938"></a>

## MelangeVector4ToFVector4

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.h, строка 102 · prototype

```
FVector4 MelangeVector4ToFVector4(const cineware::Vector4d64 & MelangeVector)
```

[Разбор связанной реализации](symbols-0191.md#sym-190907)

Комментарий исходника

```
Converts a cineware::Vector4d64 into an FVector4
```

<a id="sym-190939"></a>

## MelangeMatrixToFMatrix

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.h, строка 107 · prototype

```
FMatrix MelangeMatrixToFMatrix(const cineware::Matrix & Matrix)
```

[Разбор связанной реализации](symbols-0191.md#sym-190908)

Комментарий исходника

```
Converts a cineware::Matrix into an FMatrix
```

<a id="sym-190940"></a>

## MelangeStringToFString

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.h, строка 112 · prototype

```
FString MelangeStringToFString(const cineware::String & MelangeString)
```

[Разбор связанной реализации](symbols-0191.md#sym-190909)

Комментарий исходника

```
Converts a cineware::String into an FString
```

<a id="sym-190941"></a>

## MD5FromString

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.h, строка 117 · prototype

```
FString MD5FromString(const FString & String)
```

[Разбор связанной реализации](symbols-0191.md#sym-190910)

Комментарий исходника

```
Uses the bytes of 'String' to generate an MD5 hash, and returns the bytes of the hash back as an FString
```

<a id="sym-190942"></a>

## MelangeFilenameToPath

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.h, строка 122 · prototype

```
FString MelangeFilenameToPath(const cineware::Filename & Filename)
```

[Разбор связанной реализации](symbols-0191.md#sym-190911)

Комментарий исходника

```
Converts a cineware::Filename to an FString path
```

<a id="sym-190943"></a>

## SearchForFile

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.h, строка 134 · prototype

```
FString SearchForFile(FString Filename,const FString & C4dDocumentFilename)
```

[Разбор связанной реализации](symbols-0191.md#sym-190912)

Комментарий исходника

```
Searches for a file in places where cineware is likely to put them. Will try things like making the filename
relative to the C4dDocumentFilename's folder, searching the 'tex' folder, and etc. Use this to search for texture
and IES files as the path contained in cineware is likely to be pointing somewhere else if the user didn't export
the scene just right.

@param Filename				The path to the file we're trying to find. Can be relative or absolute
@param C4dDocumentFilename	Path to the main .c4d file being imported e.g. "C:\MyFolder\Scene.c4d"
@return						The full, absolute found filepath if it exists, or an empty string
```

<a id="sym-190944"></a>

## MelangeObjectName

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.h, строка 139 · prototype

```
FString MelangeObjectName(cineware::BaseList2D * Object)
```

[Разбор связанной реализации](symbols-0191.md#sym-190913)

Комментарий исходника

```
Gets the name of a cineware object as an FString, or returns 'Invalid object' if the argument is nullptr
```

<a id="sym-190945"></a>

## MelangeObjectTypeName

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.h, строка 145 · prototype

```
FString MelangeObjectTypeName(cineware::BaseList2D * Object)
```

[Разбор связанной реализации](symbols-0191.md#sym-190914)

Комментарий исходника

```
Gets the type of a cineware object as an FString (e.g. Ocloner, Onull, Opolygon), or 'Invalid object' if the
argument is nullptr
```

<a id="sym-190946"></a>

## GeDataToString

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.h, строка 151 · prototype

```
FString GeDataToString(const cineware::GeData & Data)
```

[Разбор связанной реализации](symbols-0191.md#sym-190915)

Комментарий исходника

```
Gets the data stored within a cineware::GeData object according to its .GetType() and returns that as a string.
Will try to convert to Unreal types first (like FVector or FMatrix) and convert those to string instead
```

<a id="sym-190947"></a>

## GeTypeToString

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.h, строка 157 · prototype

```
FString GeTypeToString(int32 GeType)
```

[Разбор связанной реализации](symbols-0191.md#sym-190916)

Комментарий исходника

```
Converts the type returned by .GetType() of a cineware::GeData instance from an cineware::Int32 into
a human-readable string
```

<a id="sym-190948"></a>

## MelangeParameterValueToString

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.h, строка 163 · prototype

```
FString MelangeParameterValueToString(cineware::BaseList2D * Object,cineware::Int32 ParameterID)
```

[Разбор связанной реализации](symbols-0191.md#sym-190917)

Комментарий исходника

```
Gets the corresponding parameter from Object, and returns the value stored in the resulting GeData as a string.
Will return an empty string if Object is nullptr, but it can return NIL if the parameter is not found
```

<a id="sym-190949"></a>

## GetMelangeBaseList2dID

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Private/DatasmithC4DUtils.h, строка 168 · prototype

```
TOptional<FString> GetMelangeBaseList2dID(cineware::BaseList2D * BaseList)
```

[Разбор связанной реализации](symbols-0191.md#sym-190918)

Комментарий исходника

```
Returns the full cineware ID for the BaseList2D argument as an FString, which will include AppId
```

<a id="sym-190950"></a>

## IDatasmithC4DTranslatorModule::Get

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Public/DatasmithC4DTranslatorModule.h, строка 14 · function

```
IDatasmithC4DTranslatorModule & IDatasmithC4DTranslatorModule::Get()
```

Границы Ctags · строки 14–17

```
16 Возвращает FModuleManager::LoadModuleChecked< IDatasmithC4DTranslatorModule >(C4DTRANSLATOR_MODULE_NAME)
```

<a id="sym-190951"></a>

## IDatasmithC4DTranslatorModule::IsAvailable

Plugins/Enterprise/DatasmithC4DImporter/Source/DatasmithC4DTranslator/Public/DatasmithC4DTranslatorModule.h, строка 19 · function

```
bool IDatasmithC4DTranslatorModule::IsAvailable()
```

AST · строки 19–22

```
21 Возвращает FModuleManager::Get().IsModuleLoaded(C4DTRANSLATOR_MODULE_NAME)
```

<a id="sym-190952"></a>

## CADLibrary::FCADFileData::InitCsvFile

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADFileData.cpp, строка 9 · function

```
void CADLibrary::FCADFileData::InitCsvFile()
```

AST · строки 9–32

```
11 Объявляет — FString CsvData;
12 Вызывает CsvData.Reserve(FCString::Strlen(CSV_HEADER) * 2)
13 Обновляет CsvData операцией += с CSV_HEADER
15 Объявляет — const FString& RootPath = FileDescription.GetRootFolder();
16 Объявляет — const FString& FilePath = FileDescription.GetSourcePath();
19 Объявляет — FString FileName = FilePath.Right(FilePath.Len() - RootPath.Len() - 1);
20 Вызывает FileName.ReplaceCharInline(TEXT(','), TEXT('_'))
21 Обновляет CsvData операцией += с FileName + TEXT(",")
23 Обновляет CsvData операцией += с SceneGraphArchive.ArchiveFileName + TEXT(",")
26 Объявляет — FFileStatData FileStatData = IFileManager::Get().GetStatData(*FileDescription.GetSourcePath());
27 Объявляет — constexpr int64 OneKiloBit = 1024;
28 Обновляет CsvData операцией += с FString::Printf(TEXT("%lld,"), FileStatData.FileSize / OneKiloBit)
29 Обновляет CsvData операцией += с TEXT("\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0")
30 Объявляет — FString CsvPath = GetValidationFilePath();
31 Вызывает FFileHelper::SaveStringToFile(*CsvData, *CsvPath, FFileHelper::EEncodingOptions::ForceUTF8)
```

<a id="sym-190953"></a>

## CADLibrary::FCADFileData::ExportValidationData

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADFileData.cpp, строка 34 · function

```
void CADLibrary::FCADFileData::ExportValidationData()
```

AST · строки 34–95

```
36 Объявляет — FString CsvData;
37 Вызывает CsvData.Reserve(FCString::Strlen(CSV_HEADER))
40 Обновляет CsvData операцией += с FString::Printf(TEXT("%f,"), Record.ImportTime)
42 Обновляет CsvData операцией += с FString::Printf(TEXT("%f,"), Record.SavePrcTime)
44 Обновляет CsvData операцией += с FString::Printf(TEXT("%f,"), Record.AdaptBRepTime)
46 Обновляет CsvData операцией += с FString::Printf(TEXT("%f,"), Record.SewTime)
48 Обновляет CsvData операцией += с FString::Printf(TEXT("%f,"), Record.MeshTime)
50 Обновляет CsvData операцией += с FString::Printf(TEXT("%f,"), Record.LoadProcessTime)
53 Объявляет — constexpr float OneMegaBit = 1024.f * 1024.f;
54 Объявляет — uint64 MaxUsedMemory = Record.MaxMemoryUsed - Record.StartMemoryUsed;
55 Объявляет — float MaxUsedMemoryF = static_cast<float>(MaxUsedMemory) / OneMegaBit;
56 Обновляет CsvData операцией += с FString::Printf(TEXT("%f,"), MaxUsedMemoryF)
59 Вызывает CsvData.AppendInt(SceneGraphArchive.Instances.Num())
60 Обновляет CsvData операцией += с TEXT(",")
62 Вызывает CsvData.AppendInt(SceneGraphArchive.Bodies.Num())
63 Обновляет CsvData операцией += с TEXT(",")
65 Вызывает CsvData.AppendInt(SceneGraphArchive.References.Num())
66 Обновляет CsvData операцией += с TEXT(",")
68 Вызывает CsvData.AppendInt(SceneGraphArchive.UnloadedReferences.Num())
69 Обновляет CsvData операцией += с TEXT(",")
71 Вызывает CsvData.AppendInt(SceneGraphArchive.ExternalReferenceFiles.Num())
72 Обновляет CsvData операцией += с TEXT(",")
75 Вызывает CsvData.AppendInt(SceneGraphArchive.ColorHIdToColor.Num())
76 Обновляет CsvData операцией += с TEXT(",")
78 Вызывает CsvData.AppendInt(SceneGraphArchive.MaterialHIdToMaterial.Num())
79 Обновляет CsvData операцией += с TEXT(",")
81 Объявляет — int32 FaceCount = 0;
82 Объявляет — int32 VertexCount = 0;
83 Вызывает GetMeshStatsToCsv(FaceCount, VertexCount)
86 Вызывает CsvData.AppendInt(FaceCount)
87 Обновляет CsvData операцией += с TEXT(",")
89 Вызывает CsvData.AppendInt(VertexCount)
90 Обновляет CsvData операцией += с TEXT(",")
91 Обновляет CsvData операцией += с TEXT('\0')
93 Объявляет — FString CsvPath = GetValidationFilePath();
94 Вызывает FFileHelper::SaveStringToFile(*CsvData, *CsvPath, FFileHelper::EEncodingOptions::ForceUTF8, &IFileManager::Get(), EFileWrite::FILEWRITE_Append)
```

<a id="sym-190954"></a>

## CADLibrary::FCADFileData::GetMeshStatsToCsv

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADFileData.cpp, строка 97 · function

```
void CADLibrary::FCADFileData::GetMeshStatsToCsv(int32 & FaceCount,int32 & VertexCount)
```

AST · строки 97–105

```
100 Перебор — for (const FBodyMesh& BodyMesh : BodyMeshes)
102   Обновляет FaceCount операцией += с BodyMesh.Faces.Num()
103   Обновляет VertexCount операцией += с BodyMesh.VertexArray.Num()
```

<a id="sym-190955"></a>

## CADLibrary::FCADFileReader::FCADFileReader

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADFileReader.cpp, строка 17 · function

```
CADLibrary::FCADFileReader::FCADFileReader(const FImportParameters & ImportParams,FFileDescriptor & InFile,const FString & EnginePluginsPath,const FString & InCachePath)
```

AST · строки 17–30

```
18 Инициализирует — : CADFileData(ImportParams, InFile, InCachePath)
20 Ветка препроцессора — #ifdef USE_TECHSOFT_SDK
21   Если (ImportParams.GetMesher() == EMesher::CADKernel)
23     Записывает в CADParser значение MakeUnique<FTechSoftFileParserCADKernelTessellator>(CADFileData, EnginePluginsPath)
25   Иначе
27     Записывает в CADParser значение MakeUnique<FTechSoftFileParser>(CADFileData, EnginePluginsPath)
```

<a id="sym-190956"></a>

## CADLibrary::FCADFileReader::FindFile

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADFileReader.cpp, строка 32 · function

```
bool CADLibrary::FCADFileReader::FindFile(FFileDescriptor & File)
```

AST · строки 32–92

```
34 Объявляет — const FString& FileName = File.GetFileName();
36 Объявляет — FString FilePath = FPaths::GetPath(File.GetSourcePath());
37 Объявляет — FString RootFilePath = File.GetRootFolder();
40 Если (IFileManager::Get().FileExists(*File.GetSourcePath()))
42   Возвращает true
52 Объявляет — TArray<FString> RootPaths;
53 Вызывает RootPaths.Reserve(30)
54 Тело цикла — do
56   Записывает в RootFilePath значение FPaths::GetPath(RootFilePath)
57   Вызывает RootPaths.Emplace(RootFilePath)
54 Условие продолжения — (!FPaths::IsDrive(RootFilePath) && !RootFilePath.IsEmpty())
60 Объявляет — TArray<FString> FilePaths;
61 Вызывает FilePaths.Reserve(30)
62 Вызывает FilePaths.Emplace(FileName)
63 Цикл с условием — while (!FPaths::IsDrive(FilePath) && !FilePath.IsEmpty())
65   Объявляет — FString FolderName = FPaths::GetCleanFilename(FilePath);
66   Записывает в FilePath значение FPaths::GetPath(FilePath)
67   Вызывает FilePaths.Emplace(FPaths::Combine(FolderName, FilePaths.Last()))
68 Операция — ;
70 Цикл — for (int32 IndexFolderPath = 0; IndexFolderPath < RootPaths.Num(); IndexFolderPath++)
72   Цикл — for (int32 IndexFilePath = 0; IndexFilePath < FilePaths.Num(); IndexFilePath++)
74     Объявляет — FString NewFilePath = FPaths::Combine(RootPaths[IndexFolderPath], FilePaths[IndexFilePath]);
75     Если (IFileManager::Get().FileExists(*NewFilePath))
77       Вызывает File.SetSourceFilePath(NewFilePath)
78       Возвращает true
79     Операция — ;
85 Если (IFileManager::Get().FileExists(*File.GetSourcePath()))
87   Возвращает true
90 Вызывает CADFileData.LogWarning(FString::Printf(TEXT("File %s cannot be found."), *File.GetFileName()))
91 Возвращает false
```

<a id="sym-190957"></a>

## CADLibrary::FCADFileReader::ProcessFile

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADFileReader.cpp, строка 94 · function

```
ECADParsingResult CADLibrary::FCADFileReader::ProcessFile()
```

AST · строки 94–161

```
96 Если (!CADParser.IsValid())
98   Возвращает ECADParsingResult::ProcessFailed
101 Вызывает CADFileData.SetArchiveNames()
103 Если (!FindFile(CADFileData.GetCADFileDescription()))
105   Возвращает ECADParsingResult::FileNotFound
108 Если (FImportParameters::bGEnableCADCache)
110   Объявляет — bool bNeedToProceed = true;
112   Объявляет — FString CADFileCachePath = CADFileData.GetCADCachePath();
113   Если (IFileManager::Get().FileExists(*CADFileCachePath))
115     Если (!FImportParameters::bGOverwriteCache)
117       Вызывает CADFileData.GetCADFileDescription().SetCacheFile(CADFileCachePath)
118       Объявляет — FString MeshArchiveFilePath = CADFileData.GetMeshArchiveFilePath();
119       Если (IFileManager::Get().FileExists(*MeshArchiveFilePath))
121         Записывает в bNeedToProceed значение false
126   Если (!bNeedToProceed)
129     Вызывает CADFileData.LoadSceneGraphArchive()
133     Вызывает CADFileData.UpdateExternalRefPath()
134     Возвращает ECADParsingResult::ProcessOk
138 Если (FImportParameters::bValidationProcess)
140   Вызывает CADFileData.InitCsvFile()
144 Объявляет — ECADParsingResult Result = CADParser->Process();
146 Если (FImportParameters::bGEnableCADCache)
148   Если (ECADParsingResult::ProcessOk == Result)
150     Вызывает CADFileData.ExportSceneGraphFile()
151     Вызывает CADFileData.ExportMeshArchiveFile()
155 Если (FImportParameters::bValidationProcess)
157   Вызывает CADFileData.ExportValidationData()
160 Возвращает Result
```

<a id="sym-190958"></a>

## DEFINE_LOG_CATEGORY

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADInterfacesModule.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogCADInterfaces)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-190959"></a>

## FCADInterfacesModule::StartupModule

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADInterfacesModule.cpp, строка 17 · prototype

```
void FCADInterfacesModule::StartupModule()
```

[Разбор связанной реализации](symbols-0191.md#sym-190964)

<a id="sym-190960"></a>

## FCADInterfacesModule::ShutdownModule

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADInterfacesModule.cpp, строка 18 · prototype

```
void FCADInterfacesModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0191.md#sym-190965)

<a id="sym-190961"></a>

## ICADInterfacesModule::Get

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADInterfacesModule.cpp, строка 26 · function

```
ICADInterfacesModule & ICADInterfacesModule::Get()
```

Границы Ctags · строки 26–29

```
28 Возвращает FModuleManager::LoadModuleChecked< FCADInterfacesModule >(CADINTERFACES_MODULE_NAME)
```

<a id="sym-190962"></a>

## ICADInterfacesModule::GetAvailability

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADInterfacesModule.cpp, строка 33 · function

```
ECADInterfaceAvailability ICADInterfacesModule::GetAvailability()
```

AST · строки 33–45

```
35 Если (FModuleManager::Get().IsModuleLoaded(CADINTERFACES_MODULE_NAME))
37   Если (CADLibrary::TechSoftInterface::TECHSOFT_InitializeKernel())
39     Возвращает ECADInterfaceAvailability::Available
43 Вызывает UE_LOGF(LogCADInterfaces, Warning, "Failed to load CADInterfaces module. Plug-in may not be functional.")
44 Возвращает ECADInterfaceAvailability::Unavailable
```

<a id="sym-190963"></a>

## ICADInterfacesModule::GetLibraryVersion

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADInterfacesModule.cpp, строка 47 · function

```
const TCHAR * ICADInterfacesModule::GetLibraryVersion()
```

AST · строки 47–50

```
49 Возвращает CADLibrary::FTechSoftInterface::Get().GetVersion()
```

<a id="sym-190964"></a>

## FCADInterfacesModule::StartupModule

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADInterfacesModule.cpp, строка 52 · function

```
void FCADInterfacesModule::StartupModule()
```

AST · строки 52–87

```
55 Ветка препроцессора — #if WITH_EDITOR & defined(USE_TECHSOFT_SDK)
56   Вызывает check(TechSoftLibHandle == nullptr)
59   Объявляет — FString TechSoftDllPath = FPaths::Combine(FPaths::EngineDir(), TEXT("Binaries/ThirdParty/TechSoft"), FPlatformProcess::GetBinariesSubdirectory());
60   Вызывает FPlatformProcess::PushDllDirectory(*TechSoftDllPath)
62   Ветка препроцессора — #if PLATFORM_WINDOWS
63     Объявляет — FString TechSoftDll = TEXT("A3DLIBS.dll");
64     Ветка препроцессора — #elif PLATFORM_LINUX
65       Объявляет — FString TechSoftDll = TEXT("libA3DLIBS.so");
66       Ветка препроцессора — #else
67         Операция — #error Platform not supported
69   Записывает в TechSoftDll значение FPaths::Combine(TechSoftDllPath, TechSoftDll)
71   Если (!FPaths::FileExists(TechSoftDll))
73     Вызывает UE_LOGF(LogCADInterfaces, Warning, "TechSoft module is missing. Plug-in will not be functional.")
75   Иначе
77     Записывает в TechSoftLibHandle значение FPlatformProcess::GetDllHandle(*TechSoftDll)
78     Если (TechSoftLibHandle == nullptr)
80       Вызывает UE_LOGF(LogCADInterfaces, Warning, "Failed to load required library %ls. Plug-in will not be functional.", *TechSoftDll)
84   Вызывает FPlatformProcess::PopDllDirectory(*TechSoftDllPath)
```

<a id="sym-190965"></a>

## FCADInterfacesModule::ShutdownModule

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADInterfacesModule.cpp, строка 89 · function

```
void FCADInterfacesModule::ShutdownModule()
```

AST · строки 89–91

```
90 Пустое тело функции.
```

<a id="sym-190966"></a>

## IMPLEMENT_MODULE

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADInterfacesModule.cpp, строка 93 · prototype

```
IMPLEMENT_MODULE(FCADInterfacesModule,CADInterfaces)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-190967"></a>

## CADLibrary::operator <<

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADSceneGraph.cpp, строка 12 · function

```
FArchive & CADLibrary::operator <<(FArchive & Ar,FArchiveCADObject & Object)
```

Границы Ctags · строки 12–21

```
14 Операция — Ar << Object.Id
15 Операция — Ar << Object.Label
16 Операция — Ar << Object.MetaData
17 Операция — Ar << Object.TransformMatrix
18 Операция — Ar << Object.Unit
19 Операция — Ar << (FArchiveGraphicProperties&) Object
20 Возвращает Ar
```

<a id="sym-190968"></a>

## CADLibrary::FArchiveCADObject::SetNameWithAttributeValue

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADSceneGraph.cpp, строка 23 · function

```
bool CADLibrary::FArchiveCADObject::SetNameWithAttributeValue(const TCHAR * Key)
```

AST · строки 23–32

```
25 Объявляет — FString* LabelPtr = MetaData.Find(Key);
26 Если (LabelPtr != nullptr)
28   Записывает в Label значение *LabelPtr
29   Возвращает true
31 Возвращает false
```

<a id="sym-190969"></a>

## CADLibrary::operator <<

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADSceneGraph.cpp, строка 34 · function

```
FArchive & CADLibrary::operator <<(FArchive & Ar,FArchiveInstance & Instance)
```

Границы Ctags · строки 34–40

```
36 Операция — Ar << (FArchiveWithOverridenChildren&) Instance
37 Операция — Ar << Instance.ReferenceNodeId
38 Операция — Ar << Instance.bIsExternalReference
39 Возвращает Ar
```

<a id="sym-190970"></a>

## CADLibrary::operator <<

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADSceneGraph.cpp, строка 42 · function

```
FArchive & CADLibrary::operator <<(FArchive & Ar,FArchiveReference & Component)
```

Границы Ctags · строки 42–47

```
44 Операция — Ar << (FArchiveCADObject&) Component
45 Операция — Ar << Component.Children
46 Возвращает Ar
```

<a id="sym-190971"></a>

## CADLibrary::operator <<

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADSceneGraph.cpp, строка 49 · function

```
FArchive & CADLibrary::operator <<(FArchive & Ar,FArchiveUnloadedReference & Unloaded)
```

Границы Ctags · строки 49–54

```
51 Операция — Ar << (FArchiveCADObject&) Unloaded
52 Операция — Ar << Unloaded.ExternalFile
53 Возвращает Ar
```

<a id="sym-190972"></a>

## CADLibrary::operator <<

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADSceneGraph.cpp, строка 56 · function

```
FArchive & CADLibrary::operator <<(FArchive & Ar,FArchiveOverrideOccurrence & OverrideOccurrence)
```

Границы Ctags · строки 56–60

```
58 Операция — Ar << (FArchiveWithOverridenChildren&) OverrideOccurrence
59 Возвращает Ar
```

<a id="sym-190973"></a>

## CADLibrary::operator <<

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADSceneGraph.cpp, строка 62 · function

```
FArchive & CADLibrary::operator <<(FArchive & Ar,FArchiveWithOverridenChildren & WithOverridenChildren)
```

Границы Ctags · строки 62–67

```
64 Операция — Ar << (FArchiveCADObject&) WithOverridenChildren
65 Операция — Ar << WithOverridenChildren.OverridenChildren
66 Возвращает Ar
```

<a id="sym-190974"></a>

## CADLibrary::operator <<

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADSceneGraph.cpp, строка 69 · function

```
FArchive & CADLibrary::operator <<(FArchive & Ar,FArchiveBody & Body)
```

Границы Ctags · строки 69–79

```
71 Операция — Ar << (FArchiveCADObject&) Body
72 Операция — Ar << Body.MaterialFaceSet
73 Операция — Ar << Body.ColorFaceSet
74 Операция — Ar << Body.Mesher
75 Операция — Ar << Body.ParentId
76 Операция — Ar << Body.MeshActorUId
78 Возвращает Ar
```

<a id="sym-190975"></a>

## CADLibrary::operator <<

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADSceneGraph.cpp, строка 81 · function

```
FArchive & CADLibrary::operator <<(FArchive & Ar,FArchiveColor & Color)
```

Границы Ctags · строки 81–87

```
83 Операция — Ar << Color.Id
84 Операция — Ar << Color.Color
85 Операция — Ar << Color.UEMaterialUId
86 Возвращает Ar
```

<a id="sym-190976"></a>

## CADLibrary::operator <<

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADSceneGraph.cpp, строка 89 · function

```
FArchive & CADLibrary::operator <<(FArchive & Ar,FArchiveMaterial & Material)
```

Границы Ctags · строки 89–95

```
91 Операция — Ar << Material.Id
92 Операция — Ar << Material.Material
93 Операция — Ar << Material.UEMaterialUId
94 Возвращает Ar
```

<a id="sym-190977"></a>

## CADLibrary::operator <<

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADSceneGraph.cpp, строка 97 · function

```
FArchive & CADLibrary::operator <<(FArchive & Ar,FArchiveSceneGraph & SceneGraph)
```

Границы Ctags · строки 97–117

```
99 Операция — Ar << SceneGraph.SceneGraphId
100 Операция — Ar << SceneGraph.CADFileName
101 Операция — Ar << SceneGraph.ArchiveFileName
102 Операция — Ar << SceneGraph.FullPath
103 Операция — Ar << SceneGraph.ExternalReferenceFiles
105 Операция — Ar << SceneGraph.ColorHIdToColor
106 Операция — Ar << SceneGraph.MaterialHIdToMaterial
108 Операция — Ar << SceneGraph.Instances
109 Операция — Ar << SceneGraph.References
110 Операция — Ar << SceneGraph.UnloadedReferences
111 Операция — Ar << SceneGraph.OverrideOccurrences
112 Операция — Ar << SceneGraph.Bodies
114 Операция — Ar << SceneGraph.CADIdToIndex
116 Возвращает Ar
```

<a id="sym-190978"></a>

## CADLibrary::FArchiveSceneGraph::SerializeMockUp

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADSceneGraph.cpp, строка 119 · function

```
void CADLibrary::FArchiveSceneGraph::SerializeMockUp(const TCHAR * Filename)
```

AST · строки 119–127

```
121 Объявляет — TUniquePtr<FArchive> Archive(IFileManager::Get().CreateFileWriter(Filename));
122 Если (Archive.IsValid())
124   Операция — *Archive << *this
125   Вызывает Archive->Close()
```

<a id="sym-190979"></a>

## CADLibrary::FArchiveSceneGraph::DeserializeMockUpFile

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADSceneGraph.cpp, строка 129 · function

```
void CADLibrary::FArchiveSceneGraph::DeserializeMockUpFile(const TCHAR * Filename)
```

AST · строки 129–137

```
131 Объявляет — TUniquePtr<FArchive> Archive(IFileManager::Get().CreateFileReader(Filename));
132 Если (Archive.IsValid())
134   Операция — *Archive << *this
135   Вызывает Archive->Close()
```

<a id="sym-190980"></a>

## CADLibrary::FArchiveSceneGraph::AddInstance

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADSceneGraph.cpp, строка 139 · function

```
FArchiveInstance & CADLibrary::FArchiveSceneGraph::AddInstance(const FArchiveCADObject & Parent)
```

Границы Ctags · строки 139–148

```
141 Вызывает ensure(Instances.Num() < Instances.Max())
143 Объявляет — const int32 InstanceId = LastEntityId++;
145 Объявляет — int32 Index = Instances.Emplace(InstanceId, Parent);
146 Вызывает CADIdToIndex.Add(Index)
147 Возвращает Instances[Index]
```

<a id="sym-190981"></a>

## CADLibrary::FArchiveSceneGraph::GetInstance

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADSceneGraph.cpp, строка 150 · function

```
FArchiveInstance & CADLibrary::FArchiveSceneGraph::GetInstance(const FCadId CadId)
```

Границы Ctags · строки 150–156

```
152 Вызывает ensure(CADIdToIndex.IsValidIndex(CadId))
153 Объявляет — const int32 Index = CADIdToIndex[CadId];
154 Вызывает ensure(Instances.IsValidIndex(Index))
155 Возвращает Instances[Index]
```

<a id="sym-190982"></a>

## CADLibrary::FArchiveSceneGraph::RemoveLastInstance

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADSceneGraph.cpp, строка 158 · function

```
void CADLibrary::FArchiveSceneGraph::RemoveLastInstance()
```

AST · строки 158–165

```
160 Вызывает ensure(!Instances.IsEmpty())
161 Операция — LastEntityId--
162 Вызывает ensure(Instances.Last().Id == LastEntityId)
163 Вызывает Instances.SetNum(Instances.Num() - 1, EAllowShrinking::No)
164 Вызывает CADIdToIndex.SetNum(CADIdToIndex.Num() - 1, EAllowShrinking::No)
```

<a id="sym-190983"></a>

## CADLibrary::FArchiveSceneGraph::IsAInstance

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADSceneGraph.cpp, строка 167 · function

```
bool CADLibrary::FArchiveSceneGraph::IsAInstance(FCadId CadId) const
```

AST · строки 167–180

```
169 Если (!CADIdToIndex.IsValidIndex(CadId))
171   Возвращает false
173 Объявляет — const int32 Index = CADIdToIndex[CadId];
175 Если (!Instances.IsValidIndex(Index))
177   Возвращает false
179 Возвращает Instances[Index].Id == CadId
```

<a id="sym-190984"></a>

## CADLibrary::FArchiveSceneGraph::AddReference

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADSceneGraph.cpp, строка 182 · function

```
FArchiveReference & CADLibrary::FArchiveSceneGraph::AddReference(FArchiveUnloadedReference & Reference)
```

Границы Ctags · строки 182–197

```
184 Вызывает ensure(References.Num() < References.Max())
186 Объявляет — int32 Index = References.Emplace(Reference.Id, Reference);
188 Объявляет — FArchiveReference& NewReference = References[Index];
189 Вызывает NewReference.MoveTemp(Reference)
192 Вызывает UnloadedReferences.SetNum(UnloadedReferences.Num() - 1, EAllowShrinking::No)
194 Записывает в CADIdToIndex[Reference.Id] значение Index
196 Возвращает NewReference
```

<a id="sym-190985"></a>

## CADLibrary::FArchiveSceneGraph::AddReference

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADSceneGraph.cpp, строка 199 · function

```
FArchiveReference & CADLibrary::FArchiveSceneGraph::AddReference(FArchiveInstance & Parent)
```

Границы Ctags · строки 199–212

```
201 Вызывает ensure(References.Num() < References.Max())
203 Объявляет — const int32 ReferenceId = LastEntityId++;
205 Объявляет — int32 Index = References.Emplace(ReferenceId, Parent);
206 Вызывает CADIdToIndex.Add(Index)
208 Записывает в Parent.bIsExternalReference значение false
209 Записывает в Parent.ReferenceNodeId значение ReferenceId
211 Возвращает References[Index]
```

<a id="sym-190986"></a>

## CADLibrary::FArchiveSceneGraph::AddOccurrence

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADSceneGraph.cpp, строка 214 · function

```
FArchiveReference & CADLibrary::FArchiveSceneGraph::AddOccurrence(FArchiveReference & Parent)
```

Границы Ctags · строки 214–221

```
216 Объявляет — FArchiveInstance& Instance = AddInstance(Parent);
217 Вызывает Parent.AddChild(Instance.Id)
218 Объявляет — FArchiveReference& Reference = AddReference(Instance);
219 Записывает в Instance.ReferenceNodeId значение Reference.Id
220 Возвращает Reference
```

<a id="sym-190987"></a>

## CADLibrary::FArchiveSceneGraph::RemoveLastOccurrence

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADSceneGraph.cpp, строка 223 · function

```
void CADLibrary::FArchiveSceneGraph::RemoveLastOccurrence()
```

AST · строки 223–227

```
225 Вызывает RemoveLastReference()
226 Вызывает RemoveLastInstance()
```

<a id="sym-190988"></a>

## CADLibrary::FArchiveSceneGraph::GetReference

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADSceneGraph.cpp, строка 230 · function

```
FArchiveReference & CADLibrary::FArchiveSceneGraph::GetReference(const FCadId CadId)
```

Границы Ctags · строки 230–236

```
232 Вызывает ensure(CADIdToIndex.IsValidIndex(CadId))
233 Объявляет — const int32 Index = CADIdToIndex[CadId];
234 Вызывает ensure(References.IsValidIndex(Index))
235 Возвращает References[Index]
```

<a id="sym-190989"></a>

## CADLibrary::FArchiveSceneGraph::IsAReference

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADSceneGraph.cpp, строка 238 · function

```
bool CADLibrary::FArchiveSceneGraph::IsAReference(const FCadId CadId) const
```

AST · строки 238–251

```
240 Если (!CADIdToIndex.IsValidIndex(CadId))
242   Возвращает false
244 Объявляет — const int32 Index = CADIdToIndex[CadId];
246 Если (!References.IsValidIndex(Index))
248   Возвращает false
250 Возвращает References[Index].Id == CadId
```

<a id="sym-190990"></a>

## CADLibrary::FArchiveSceneGraph::RemoveLastReference

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADSceneGraph.cpp, строка 253 · function

```
void CADLibrary::FArchiveSceneGraph::RemoveLastReference()
```

AST · строки 253–261

```
255 Вызывает ensure(!References.IsEmpty())
256 Операция — LastEntityId--
257 Вызывает ensure(References.Last().Id == LastEntityId)
259 Вызывает References.SetNum(References.Num() - 1, EAllowShrinking::No)
260 Вызывает CADIdToIndex.SetNum(CADIdToIndex.Num() - 1, EAllowShrinking::No)
```

<a id="sym-190991"></a>

## CADLibrary::FArchiveWithOverridenChildren::AddOverridenChild

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADSceneGraph.cpp, строка 263 · function

```
void CADLibrary::FArchiveWithOverridenChildren::AddOverridenChild(const FCadId ChildId)
```

Передаёт управление OverridenChildren.Add с аргументами ChildId. Сам вызов записан как отдельная инструкция.

AST · строки 263–266

```
265 Вызывает OverridenChildren.Add(ChildId)
```

<a id="sym-190992"></a>

## CADLibrary::FArchiveReference::AddChild

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADSceneGraph.cpp, строка 268 · function

```
void CADLibrary::FArchiveReference::AddChild(const FCadId ChildId)
```

Передаёт управление Children.Add с аргументами ChildId. Сам вызов записан как отдельная инструкция.

AST · строки 268–271

```
270 Вызывает Children.Add(ChildId)
```

<a id="sym-190993"></a>

## CADLibrary::FArchiveReference::RemoveLastChild

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADSceneGraph.cpp, строка 273 · function

```
void CADLibrary::FArchiveReference::RemoveLastChild()
```

Передаёт управление Children.Pop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 273–276

```
275 Вызывает Children.Pop()
```

<a id="sym-190994"></a>

## CADLibrary::FArchiveReference::ChildrenCount

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADSceneGraph.cpp, строка 278 · function

```
int32 CADLibrary::FArchiveReference::ChildrenCount()
```

Возвращает результат Children.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–281

```
280 Возвращает Children.Num()
```

<a id="sym-190995"></a>

## CADLibrary::FArchiveBody::Delete

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADSceneGraph.cpp, строка 283 · function

```
void CADLibrary::FArchiveBody::Delete()
```

AST · строки 283–291

```
285 Записывает в bIsRemoved значение true
286 Вызывает MetaData.Empty()
287 Вызывает ColorFaceSet.Empty()
288 Вызывает MaterialFaceSet.Empty()
289 Вызывает Label.Empty()
290 Записывает в MeshActorUId значение 0
```

<a id="sym-190996"></a>

## CADLibrary::FArchiveReference::MoveTemp

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADSceneGraph.cpp, строка 294 · function

```
void CADLibrary::FArchiveReference::MoveTemp(FArchiveUnloadedReference & Reference)
```

AST · строки 294–303

```
296 Записывает в Id значение Reference.Id
297 Записывает в Label значение ::MoveTemp(Reference.Label)
298 Записывает в MetaData значение ::MoveTemp(Reference.MetaData)
299 Записывает в TransformMatrix значение ::MoveTemp(Reference.TransformMatrix)
300 Записывает в ColorUId значение Reference.ColorUId
301 Записывает в MaterialUId значение Reference.MaterialUId
302 Записывает в Unit значение Reference.Unit
```

<a id="sym-190997"></a>

## CADLibrary::FArchiveReference::CopyMetaData

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADSceneGraph.cpp, строка 305 · function

```
void CADLibrary::FArchiveReference::CopyMetaData(FArchiveUnloadedReference & Reference)
```

AST · строки 305–312

```
307 Записывает в Label значение Reference.Label
308 Записывает в MetaData значение Reference.MetaData
309 Записывает в ColorUId значение Reference.ColorUId
310 Записывает в MaterialUId значение Reference.MaterialUId
311 Записывает в Unit значение Reference.Unit
```

<a id="sym-190998"></a>

## CADLibrary::FArchiveSceneGraph::AddUnloadedReference

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADSceneGraph.cpp, строка 314 · function

```
FArchiveUnloadedReference & CADLibrary::FArchiveSceneGraph::AddUnloadedReference(FArchiveInstance & Parent)
```

Границы Ctags · строки 314–327

```
316 Вызывает ensure(UnloadedReferences.Num() < UnloadedReferences.Max())
318 Объявляет — const int32 ReferenceId = LastEntityId++;
320 Объявляет — int32 Index = UnloadedReferences.Emplace(ReferenceId, Parent);
321 Вызывает CADIdToIndex.Add(Index)
323 Записывает в Parent.bIsExternalReference значение true
324 Записывает в Parent.ReferenceNodeId значение ReferenceId
326 Возвращает UnloadedReferences[Index]
```

<a id="sym-190999"></a>

## CADLibrary::FArchiveSceneGraph::GetUnloadedReference

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADSceneGraph.cpp, строка 329 · function

```
FArchiveUnloadedReference & CADLibrary::FArchiveSceneGraph::GetUnloadedReference(const FCadId CadId)
```

Границы Ctags · строки 329–335

```
331 Вызывает ensure(CADIdToIndex.IsValidIndex(CadId))
332 Объявляет — const int32 Index = CADIdToIndex[CadId];
333 Вызывает ensure(UnloadedReferences.IsValidIndex(Index))
334 Возвращает UnloadedReferences[Index]
```

<a id="sym-191000"></a>

## CADLibrary::FArchiveSceneGraph::AddOverrideOccurrence

Plugins/Enterprise/DatasmithCADImporter/Source/CADInterfaces/Private/CADSceneGraph.cpp, строка 337 · function

```
FArchiveOverrideOccurrence & CADLibrary::FArchiveSceneGraph::AddOverrideOccurrence(FArchiveWithOverridenChildren & Parent)
```

Границы Ctags · строки 337–347

```
339 Вызывает ensure(OverrideOccurrences.Num() < OverrideOccurrences.Max())
341 Объявляет — const int32 ReferenceId = LastEntityId++;
343 Объявляет — int32 Index = OverrideOccurrences.Emplace(ReferenceId, Parent);
344 Вызывает CADIdToIndex.Add(Index)
346 Возвращает OverrideOccurrences[Index]
```

