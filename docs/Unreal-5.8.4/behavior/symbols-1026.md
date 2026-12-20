# Записи 1025001–1026000

[По модулям](README.md) · [Предыдущий том](symbols-1025.md) · [Следующий том](symbols-1027.md)

<a id="sym-1025001"></a>

## FDataTableEditor::GetColumnSortMode

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 477 · function

```
EColumnSortMode::Type FDataTableEditor::GetColumnSortMode(const FName ColumnId) const
```

AST · строки 477–485

```
479 Если (SortByColumn != ColumnId)
481   Возвращает EColumnSortMode::None
484 Возвращает SortMode
```

<a id="sym-1025002"></a>

## FDataTableEditor::OnColumnSortModeChanged

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 487 · function

```
void FDataTableEditor::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 487–537

```
489 Объявляет — int32 ColumnIndex;
491 Записывает в SortMode значение InSortMode
492 Записывает в SortByColumn значение ColumnId
494 Цикл — for (ColumnIndex = 0; ColumnIndex < AvailableColumns.Num(); ++ColumnIndex)
496   Если (AvailableColumns[ColumnIndex]->ColumnId == ColumnId)
498     Выходит из ближайшего цикла или switch — break;
502 Если (AvailableColumns.IsValidIndex(ColumnIndex))
504   Если (InSortMode == EColumnSortMode::Ascending)
506     Вызывает VisibleRows.Sort([ColumnIndex](const FDataTableEditorRowListViewDataPtr& first, const FDataTableEditorRowListViewDataPtr& second) { int32 Result = (first->CellData[ColumnIndex].ToString()).Compare(second->CellData[ColumnIndex].ToString()); if (!Result) { return first->RowNum < second->RowNum; } return Result < 0; })
520   Иначе
520     Если (InSortMode == EColumnSortMode::Descending)
522       Вызывает VisibleRows.Sort([ColumnIndex](const FDataTableEditorRowListViewDataPtr& first, const FDataTableEditorRowListViewDataPtr& second) { int32 Result = (first->CellData[ColumnIndex].ToString()).Compare(second->CellData[ColumnIndex].ToString()); if (!Result) { return first->RowNum > second->RowNum; } return Result > 0; })
536 Вызывает CellsListView->RequestListRefresh()
```

<a id="sym-1025003"></a>

## FDataTableEditor::OnColumnSortModeChanged::__anon2579dad70102

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 507 · function

```
FDataTableEditor::OnColumnSortModeChanged::__anon2579dad70102(const FDataTableEditorRowListViewDataPtr& first, const FDataTableEditorRowListViewDataPtr& second)
```

Лямбда AST · строки 507–517

```
506 Захват лямбды — [ColumnIndex]
508 Объявляет — int32 Result = (first->CellData[ColumnIndex].ToString()).Compare(second->CellData[ColumnIndex].ToString());
510 Если (!Result)
512   Возвращает first->RowNum < second->RowNum
516 Возвращает Result < 0
```

<a id="sym-1025004"></a>

## FDataTableEditor::OnColumnSortModeChanged::__anon2579dad70202

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 523 · function

```
FDataTableEditor::OnColumnSortModeChanged::__anon2579dad70202(const FDataTableEditorRowListViewDataPtr& first, const FDataTableEditorRowListViewDataPtr& second)
```

Лямбда AST · строки 523–532

```
522 Захват лямбды — [ColumnIndex]
524 Объявляет — int32 Result = (first->CellData[ColumnIndex].ToString()).Compare(second->CellData[ColumnIndex].ToString());
526 Если (!Result)
528   Возвращает first->RowNum > second->RowNum
531 Возвращает Result > 0
```

<a id="sym-1025005"></a>

## FDataTableEditor::OnColumnNumberSortModeChanged

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 539 · function

```
void FDataTableEditor::OnColumnNumberSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 539–560

```
541 Записывает в SortMode значение InSortMode
542 Записывает в SortByColumn значение ColumnId
544 Если (InSortMode == EColumnSortMode::Ascending)
546   Вызывает VisibleRows.Sort([](const FDataTableEditorRowListViewDataPtr& first, const FDataTableEditorRowListViewDataPtr& second) { return first->RowNum < second->RowNum; })
551 Иначе
551   Если (InSortMode == EColumnSortMode::Descending)
553     Вызывает VisibleRows.Sort([](const FDataTableEditorRowListViewDataPtr& first, const FDataTableEditorRowListViewDataPtr& second) { return first->RowNum > second->RowNum; })
559 Вызывает CellsListView->RequestListRefresh()
```

<a id="sym-1025006"></a>

## FDataTableEditor::OnColumnNumberSortModeChanged::__anon2579dad70302

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 547 · function

```
FDataTableEditor::OnColumnNumberSortModeChanged::__anon2579dad70302(const FDataTableEditorRowListViewDataPtr& first, const FDataTableEditorRowListViewDataPtr& second)
```

Лямбда AST · строки 547–549

```
546 Захват лямбды — []
548 Возвращает first->RowNum < second->RowNum
```

<a id="sym-1025007"></a>

## FDataTableEditor::OnColumnNumberSortModeChanged::__anon2579dad70402

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 554 · function

```
FDataTableEditor::OnColumnNumberSortModeChanged::__anon2579dad70402(const FDataTableEditorRowListViewDataPtr& first, const FDataTableEditorRowListViewDataPtr& second)
```

Лямбда AST · строки 554–556

```
553 Захват лямбды — []
555 Возвращает first->RowNum > second->RowNum
```

<a id="sym-1025008"></a>

## FDataTableEditor::OnColumnNameSortModeChanged

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 562 · function

```
void FDataTableEditor::OnColumnNameSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 562–583

```
564 Записывает в SortMode значение InSortMode
565 Записывает в SortByColumn значение ColumnId
567 Если (InSortMode == EColumnSortMode::Ascending)
569   Вызывает VisibleRows.Sort([](const FDataTableEditorRowListViewDataPtr& first, const FDataTableEditorRowListViewDataPtr& second) { return (first->DisplayName).ToString() < (second->DisplayName).ToString(); })
574 Иначе
574   Если (InSortMode == EColumnSortMode::Descending)
576     Вызывает VisibleRows.Sort([](const FDataTableEditorRowListViewDataPtr& first, const FDataTableEditorRowListViewDataPtr& second) { return (first->DisplayName).ToString() > (second->DisplayName).ToString(); })
582 Вызывает CellsListView->RequestListRefresh()
```

<a id="sym-1025009"></a>

## FDataTableEditor::OnColumnNameSortModeChanged::__anon2579dad70502

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 570 · function

```
FDataTableEditor::OnColumnNameSortModeChanged::__anon2579dad70502(const FDataTableEditorRowListViewDataPtr& first, const FDataTableEditorRowListViewDataPtr& second)
```

Лямбда AST · строки 570–572

```
569 Захват лямбды — []
571 Возвращает (first->DisplayName).ToString() < (second->DisplayName).ToString()
```

<a id="sym-1025010"></a>

## FDataTableEditor::OnColumnNameSortModeChanged::__anon2579dad70602

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 577 · function

```
FDataTableEditor::OnColumnNameSortModeChanged::__anon2579dad70602(const FDataTableEditorRowListViewDataPtr& first, const FDataTableEditorRowListViewDataPtr& second)
```

Лямбда AST · строки 577–579

```
576 Захват лямбды — []
578 Возвращает (first->DisplayName).ToString() > (second->DisplayName).ToString()
```

<a id="sym-1025011"></a>

## FDataTableEditor::OnEditDataTableStructClicked

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 585 · function

```
void FDataTableEditor::OnEditDataTableStructClicked()
```

AST · строки 585–601

```
587 Объявляет — const UDataTable* DataTable = GetDataTable();
588 Если (DataTable)
590   Объявляет — const UScriptStruct* ScriptStruct = DataTable->GetRowStruct();
592   Если (ScriptStruct)
594     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(ScriptStruct->GetPathName())
595     Если (FSourceCodeNavigation::CanNavigateToStruct(ScriptStruct))
597       Вызывает FSourceCodeNavigation::NavigateToStruct(ScriptStruct)
```

<a id="sym-1025012"></a>

## FDataTableEditor::ExtendToolbar

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 603 · function

```
void FDataTableEditor::ExtendToolbar(TSharedPtr<FExtender> Extender)
```

AST · строки 603–612

```
605 Вызывает Extender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateSP(this, &FDataTableEditor::FillToolbar) )
```

<a id="sym-1025013"></a>

## FDataTableEditor::FillToolbar

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 614 · function

```
void FDataTableEditor::FillToolbar(FToolBarBuilder & ToolbarBuilder)
```

AST · строки 614–685

```
616 Вызывает ToolbarBuilder.BeginSection("DataTableCommands")
618 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &FDataTableEditor::Reimport_Execute), FCanExecuteAction::CreateSP(this, &FDataTableEditor::CanReimport)), NAME_None, LOCTEXT("ReimportText", "Reimport"), LOCTEXT("ReimportTooltip", "Reimport this DataTable"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Reimport"))
627 Вызывает ToolbarBuilder.AddSeparator()
629 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &FDataTableEditor::OnAddClicked)), NAME_None, LOCTEXT("AddIconText", "Add"), LOCTEXT("AddRowToolTip", "Add a new row to the Data Table"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Plus"))
635 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &FDataTableEditor::OnCopyClicked), FCanExecuteAction::CreateSP(this, &FDataTableEditor::CanEditTable)), NAME_None, LOCTEXT("CopyIconText", "Copy"), LOCTEXT("CopyToolTip", "Copy the currently selected row"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Copy"))
643 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &FDataTableEditor::OnPasteClicked), FCanExecuteAction::CreateSP(this, &FDataTableEditor::CanEditTable)), NAME_None, LOCTEXT("PasteIconText", "Paste"), LOCTEXT("PasteToolTip", "Paste on the currently selected row"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Paste"))
651 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &FDataTableEditor::OnDuplicateClicked), FCanExecuteAction::CreateSP(this, &FDataTableEditor::CanEditTable)), NAME_None, LOCTEXT("DuplicateIconText", "Duplicate"), LOCTEXT("DuplicateToolTip", "Duplicate the currently selected row"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Duplicate"))
659 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &FDataTableEditor::OnRemoveClicked), FCanExecuteAction::CreateSP(this, &FDataTableEditor::CanEditTable)), NAME_None, LOCTEXT("RemoveRowIconText", "Remove"), LOCTEXT("RemoveRowToolTip", "Remove the currently selected row from the Data Table"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Delete"))
668 Вызывает ToolbarBuilder.AddSeparator()
670 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &FDataTableEditor::OnCopySheetClicked)), NAME_None, LOCTEXT("CopySheetText", "Copy Sheet"), LOCTEXT("CopySheetTooltip", "Copy this DataTable as a spreadsheet"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Copy"))
676 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &FDataTableEditor::OnPasteSheetClicked)), NAME_None, LOCTEXT("PasteSheetText", "Paste Sheet"), LOCTEXT("PasteSheetTooltip", "Paste spreadsheet values over the DataTable"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Paste"))
683 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-1025014"></a>

## FDataTableEditor::GetEditableDataTable

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 687 · function

```
UDataTable * FDataTableEditor::GetEditableDataTable() const
```

AST · строки 687–690

```
689 Возвращает Cast<UDataTable>(GetEditingObject())
```

<a id="sym-1025015"></a>

## FDataTableEditor::GetBaseToolkitName

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 692 · function

```
FText FDataTableEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами  "AppLabel", "DataTable Editor" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 692–695

```
694 Возвращает LOCTEXT( "AppLabel", "DataTable Editor" )
```

<a id="sym-1025016"></a>

## FDataTableEditor::GetWorldCentricTabPrefix

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 697 · function

```
FString FDataTableEditor::GetWorldCentricTabPrefix() const
```

AST · строки 697–700

```
699 Возвращает LOCTEXT("WorldCentricTabPrefix", "DataTable ").ToString()
```

<a id="sym-1025017"></a>

## FDataTableEditor::GetWorldCentricTabColorScale

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 702 · function

```
FLinearColor FDataTableEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами  0.0f, 0.0f, 0.2f, 0.5f . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 702–705

```
704 Возвращает FLinearColor( 0.0f, 0.0f, 0.2f, 0.5f )
```

<a id="sym-1025018"></a>

## FDataTableEditor::GetRowTextColor

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 707 · function

```
FSlateColor FDataTableEditor::GetRowTextColor(FName RowName) const
```

AST · строки 707–714

```
709 Если (RowName == HighlightedRowName)
711   Возвращает FSlateColor(FColorList::Orange)
713 Возвращает FSlateColor::UseForeground()
```

<a id="sym-1025019"></a>

## FDataTableEditor::GetCellText

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 716 · function

```
FText FDataTableEditor::GetCellText(FDataTableEditorRowListViewDataPtr InRowDataPointer,int32 ColumnIndex) const
```

AST · строки 716–724

```
718 Если (InRowDataPointer.IsValid() && ColumnIndex < InRowDataPointer->CellData.Num())
720   Возвращает InRowDataPointer->CellData[ColumnIndex]
723 Возвращает FText()
```

<a id="sym-1025020"></a>

## FDataTableEditor::GetCellToolTipText

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 726 · function

```
FText FDataTableEditor::GetCellToolTipText(FDataTableEditorRowListViewDataPtr InRowDataPointer,int32 ColumnIndex) const
```

AST · строки 726–741

```
728 Объявляет — FText TooltipText;
730 Если (ColumnIndex < AvailableColumns.Num())
732   Записывает в TooltipText значение AvailableColumns[ColumnIndex]->DisplayName
735 Если (InRowDataPointer.IsValid() && ColumnIndex < InRowDataPointer->CellData.Num())
737   Записывает в TooltipText значение FText::Format(LOCTEXT("ColumnRowNameFmt", "{0}: {1}"), TooltipText, InRowDataPointer->CellData[ColumnIndex])
740 Возвращает TooltipText
```

<a id="sym-1025021"></a>

## FDataTableEditor::GetRowNumberColumnWidth

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 743 · function

```
float FDataTableEditor::GetRowNumberColumnWidth() const
```

AST · строки 743–746

```
745 Возвращает RowNumberColumnWidth
```

<a id="sym-1025022"></a>

## FDataTableEditor::RefreshRowNumberColumnWidth

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 748 · function

```
void FDataTableEditor::RefreshRowNumberColumnWidth()
```

AST · строки 748–761

```
751 Объявляет — TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
752 Объявляет — const FTextBlockStyle& CellTextStyle = FAppStyle::GetWidgetStyle<FTextBlockStyle>("DataTableEditor.CellText");
753 Объявляет — const float CellPadding = 10.0f;
755 Перебор — for (const FDataTableEditorRowListViewDataPtr& RowData : AvailableRows)
757   Объявляет — const float RowNumberWidth = (float)FontMeasure->Measure(FString::FromInt(RowData->RowNum), CellTextStyle.Font).X + CellPadding;
758   Записывает в RowNumberColumnWidth значение FMath::Max(RowNumberColumnWidth, RowNumberWidth)
```

<a id="sym-1025023"></a>

## FDataTableEditor::OnRowNumberColumnResized

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 763 · function

```
void FDataTableEditor::OnRowNumberColumnResized(const float NewWidth)
```

Выполняет присваивание RowNumberColumnWidth из NewWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 763–766

```
765 Записывает в RowNumberColumnWidth значение NewWidth
```

<a id="sym-1025024"></a>

## FDataTableEditor::GetRowNameColumnWidth

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 768 · function

```
float FDataTableEditor::GetRowNameColumnWidth() const
```

AST · строки 768–771

```
770 Возвращает RowNameColumnWidth
```

<a id="sym-1025025"></a>

## FDataTableEditor::RefreshRowNameColumnWidth

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 773 · function

```
void FDataTableEditor::RefreshRowNameColumnWidth()
```

AST · строки 773–786

```
776 Объявляет — TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
777 Объявляет — const FTextBlockStyle& CellTextStyle = FAppStyle::GetWidgetStyle<FTextBlockStyle>("DataTableEditor.CellText");
778 Объявляет — static const float CellPadding = 10.0f;
780 Перебор — for (const FDataTableEditorRowListViewDataPtr& RowData : AvailableRows)
782   Объявляет — const float RowNameWidth = (float)FontMeasure->Measure(RowData->DisplayName, CellTextStyle.Font).X + CellPadding;
783   Записывает в RowNameColumnWidth значение FMath::Max(RowNameColumnWidth, RowNameWidth)
```

<a id="sym-1025026"></a>

## FDataTableEditor::GetColumnWidth

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 788 · function

```
float FDataTableEditor::GetColumnWidth(const int32 ColumnIndex) const
```

AST · строки 788–795

```
790 Если (ColumnWidths.IsValidIndex(ColumnIndex))
792   Возвращает ColumnWidths[ColumnIndex].CurrentWidth
794 Возвращает 0.0f
```

<a id="sym-1025027"></a>

## FDataTableEditor::OnColumnResized

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 797 · function

```
void FDataTableEditor::OnColumnResized(const float NewWidth,const int32 ColumnIndex)
```

AST · строки 797–827

```
799 Если (ColumnWidths.IsValidIndex(ColumnIndex))
801   Объявляет — FColumnWidth& ColumnWidth = ColumnWidths[ColumnIndex];
802   Записывает в ColumnWidth.bIsAutoSized значение false
803   Записывает в ColumnWidth.CurrentWidth значение NewWidth
807   Если (!LayoutData.IsValid())
809     Записывает в LayoutData значение MakeShareable(new FJsonObject())
812   Объявляет — TSharedPtr<FJsonObject> LayoutColumnWidths;
813   Если (!LayoutData->HasField(TEXT("ColumnWidths")))
815     Записывает в LayoutColumnWidths значение MakeShareable(new FJsonObject())
816     Вызывает LayoutData->SetObjectField(TEXT("ColumnWidths"), LayoutColumnWidths)
818   Иначе
820     Записывает в LayoutColumnWidths значение LayoutData->GetObjectField(TEXT("ColumnWidths"))
823   Объявляет — const FString& ColumnName = AvailableColumns[ColumnIndex]->ColumnId.ToString();
824   Вызывает LayoutColumnWidths->SetNumberField(ColumnName, NewWidth)
```

<a id="sym-1025028"></a>

## FDataTableEditor::OnRowNameColumnResized

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 829 · function

```
void FDataTableEditor::OnRowNameColumnResized(const float NewWidth)
```

Выполняет присваивание RowNameColumnWidth из NewWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 829–832

```
831 Записывает в RowNameColumnWidth значение NewWidth
```

<a id="sym-1025029"></a>

## FDataTableEditor::LoadLayoutData

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 834 · function

```
void FDataTableEditor::LoadLayoutData()
```

AST · строки 834–852

```
836 Вызывает LayoutData.Reset()
838 Объявляет — const UDataTable* Table = GetDataTable();
839 Если (!Table)
841   Завершает вызов без значения
844 Объявляет — const FString LayoutDataFilename = FPaths::ProjectSavedDir() / TEXT("AssetData") / TEXT("DataTableEditorLayout") / Table->GetName() + TEXT(".json");
846 Объявляет — FString JsonText;
847 Если (FFileHelper::LoadFileToString(JsonText, *LayoutDataFilename))
849   Объявляет — TSharedRef< TJsonReader<TCHAR> > JsonReader = TJsonReaderFactory<TCHAR>::Create(JsonText);
850   Вызывает FJsonSerializer::Deserialize(JsonReader, LayoutData)
```

<a id="sym-1025030"></a>

## FDataTableEditor::SaveLayoutData

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 854 · function

```
void FDataTableEditor::SaveLayoutData()
```

AST · строки 854–870

```
856 Объявляет — const UDataTable* Table = GetDataTable();
857 Если (!Table || !LayoutData.IsValid())
859   Завершает вызов без значения
862 Объявляет — const FString LayoutDataFilename = FPaths::ProjectSavedDir() / TEXT("AssetData") / TEXT("DataTableEditorLayout") / Table->GetName() + TEXT(".json");
864 Объявляет — FString JsonText;
865 Объявляет — TSharedRef< TJsonWriter< TCHAR, TPrettyJsonPrintPolicy<TCHAR> > > JsonWriter = TJsonWriterFactory< TCHAR, TPrettyJsonPrintPolicy<TCHAR> >::Create(&JsonText);
866 Если (FJsonSerializer::Serialize(LayoutData.ToSharedRef(), JsonWriter))
868   Вызывает FFileHelper::SaveStringToFile(JsonText, *LayoutDataFilename)
```

<a id="sym-1025031"></a>

## FDataTableEditor::MakeRowWidget

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 872 · function

```
TSharedRef<ITableRow> FDataTableEditor::MakeRowWidget(FDataTableEditorRowListViewDataPtr InRowDataPtr,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 872–879

```
874 Возвращает SNew(SDataTableListViewRow, OwnerTable) .DataTableEditor(SharedThis(this)) .RowDataPtr(InRowDataPtr) .IsEditable(CanEditRows())
```

<a id="sym-1025032"></a>

## FDataTableEditor::MakeCellWidget

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 881 · function

```
TSharedRef<SWidget> FDataTableEditor::MakeCellWidget(FDataTableEditorRowListViewDataPtr InRowDataPtr,const int32 InRowIndex,const FName & InColumnId)
```

AST · строки 881–909

```
883 Объявляет — int32 ColumnIndex = 0;
884 Цикл — for (; ColumnIndex < AvailableColumns.Num(); ++ColumnIndex)
886   Объявляет — const FDataTableEditorColumnHeaderDataPtr& ColumnData = AvailableColumns[ColumnIndex];
887   Если (ColumnData->ColumnId == InColumnId)
889     Выходит из ближайшего цикла или switch — break;
894 Если (AvailableColumns.IsValidIndex(ColumnIndex) && InRowDataPtr->CellData.IsValidIndex(ColumnIndex))
896   Возвращает SNew(SBox) .Padding(FMargin(4, 2, 4, 2)) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "DataTableEditor.CellText") .ColorAndOpacity(this, &FDataTableEditor::GetRowTextColor, InRowDataPtr->RowId) .Text(this, &FDataTableEditor::GetCellText, InRowDataPtr, ColumnIndex) .HighlightText(this, &FDataTableEditor::GetFilterText) .ToolTipText(this, &FDataTableEditor::GetCellToolTipText, InRowDataPtr, ColumnIndex) ]
908 Возвращает SNullWidget::NullWidget
```

<a id="sym-1025033"></a>

## FDataTableEditor::OnRowSelectionChanged

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 911 · function

```
void FDataTableEditor::OnRowSelectionChanged(FDataTableEditorRowListViewDataPtr InNewSelection,ESelectInfo::Type InSelectInfo)
```

AST · строки 911–922

```
913 Объявляет — const bool bSelectionChanged = !InNewSelection.IsValid() || InNewSelection->RowId != HighlightedRowName;
914 Объявляет — const FName NewRowName = (InNewSelection.IsValid()) ? InNewSelection->RowId : NAME_None;
916 Вызывает SetHighlightedRow(NewRowName)
918 Если (bSelectionChanged)
920   Вызывает CallbackOnRowHighlighted.ExecuteIfBound(HighlightedRowName)
```

<a id="sym-1025034"></a>

## FDataTableEditor::CopySelectedRow

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 924 · function

```
void FDataTableEditor::CopySelectedRow()
```

AST · строки 924–945

```
926 Объявляет — UDataTable* TablePtr = Cast<UDataTable>(GetEditingObject());
927 Объявляет — uint8* RowPtr = TablePtr ? TablePtr->GetRowMap().FindRef(HighlightedRowName) : nullptr;
929 Если (!RowPtr || !TablePtr->RowStruct)
930   Завершает вызов без значения
932 Объявляет — FString ClipboardValue;
933 Если (GetDefault<UDataTableEditorSettings>()->bCopyAsSpreadsheetCells)
935   Объявляет — TArray<FDataTableRowData> Rows;
936   Вызывает Rows.Emplace(HighlightedRowName, RowPtr)
937   Записывает в ClipboardValue значение USheetSerializationSubSystem::Get()->ExportForSheet(Rows, TablePtr, false)
939 Иначе
941   Вызывает TablePtr->RowStruct->ExportText(ClipboardValue, RowPtr, RowPtr, TablePtr, PPF_Copy, nullptr)
944 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardValue)
```

<a id="sym-1025035"></a>

## FDataTableEditor::PasteOnSelectedRow

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 947 · function

```
void FDataTableEditor::PasteOnSelectedRow()
```

AST · строки 947–1010

```
949 Объявляет — UDataTable* TablePtr = Cast<UDataTable>(GetEditingObject());
950 Объявляет — uint8* RowPtr = TablePtr ? TablePtr->GetRowMap().FindRef(HighlightedRowName) : nullptr;
952 Если (!RowPtr || !TablePtr->RowStruct)
953   Завершает вызов без значения
955 Объявляет — const FScopedTransaction Transaction(LOCTEXT("PasteDataTableRow", "Paste Data Table Row"));
956 Вызывает TablePtr->Modify()
958 Объявляет — FString ClipboardValue;
959 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardValue)
961 Вызывает FDataTableEditorUtils::BroadcastPreChange(TablePtr, FDataTableEditorUtils::EDataTableChangeInfo::RowData)
963 Объявляет — const TCHAR* Result = nullptr;
965 Если (!ClipboardValue.IsEmpty())
967   Вызывает ClipboardValue.TrimEndInline()
970   Если (ClipboardValue[0] == TCHAR('(') && ClipboardValue[ClipboardValue.Len() - 1] == TCHAR(')'))
972     Записывает в Result значение TablePtr->RowStruct->ImportText(*ClipboardValue, RowPtr, TablePtr, PPF_Copy, GWarn, GetPathNameSafe(TablePtr->RowStruct))
975   Иначе
977     Объявляет — FName RowName = HighlightedRowName;
978     Если (USheetSerializationSubSystem::Get()->ImportRowFromSheet(ClipboardValue, TablePtr, RowName, RowPtr, GWarn))
980       Записывает в Result значение *ClipboardValue
981       Если (RowName != HighlightedRowName)
983         Если (!TablePtr->GetRowMap().Contains(RowName))
985           Если (FDataTableEditorUtils::RenameRow(TablePtr, HighlightedRowName, RowName))
987             Вызывает SetHighlightedRow(RowName)
990         Иначе
992           Объявляет — FNotificationInfo Info(LOCTEXT("RowNameAlreadyExists", "Unable to rename row. Name already in use."));
993           Вызывает FSlateNotificationManager::Get().AddNotification(Info)
1000 Вызывает TablePtr->HandleDataTableChanged(HighlightedRowName)
1001 Вызывает TablePtr->MarkPackageDirty()
1003 Вызывает FDataTableEditorUtils::BroadcastPostChange(TablePtr, FDataTableEditorUtils::EDataTableChangeInfo::RowData)
1005 Если (Result == nullptr)
1007   Объявляет — FNotificationInfo Info(LOCTEXT("FailedPaste", "Failed to paste row"));
1008   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-1025036"></a>

## FDataTableEditor::DuplicateSelectedRow

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 1012 · function

```
void FDataTableEditor::DuplicateSelectedRow()
```

AST · строки 1012–1030

```
1014 Объявляет — UDataTable* TablePtr = Cast<UDataTable>(GetEditingObject());
1015 Объявляет — FName NewName = HighlightedRowName;
1017 Если (NewName == NAME_None || TablePtr == nullptr)
1019   Завершает вызов без значения
1022 Объявляет — const TArray<FName> ExistingNames = TablePtr->GetRowNames();
1023 Цикл с условием — while (ExistingNames.Contains(NewName))
1025   Вызывает NewName.SetNumber(NewName.GetNumber() + 1)
1028 Вызывает FDataTableEditorUtils::DuplicateRow(TablePtr, HighlightedRowName, NewName)
1029 Вызывает FDataTableEditorUtils::SelectRow(TablePtr, NewName)
```

<a id="sym-1025037"></a>

## FDataTableEditor::RenameSelectedRowCommand

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 1032 · function

```
void FDataTableEditor::RenameSelectedRowCommand()
```

AST · строки 1032–1047

```
1034 Объявляет — UDataTable* TablePtr = Cast<UDataTable>(GetEditingObject());
1035 Объявляет — FName NewName = HighlightedRowName;
1037 Если (NewName == NAME_None || TablePtr == nullptr)
1039   Завершает вызов без значения
1042 Если (VisibleRows.IsValidIndex(HighlightedVisibleRowIndex))
1044   Объявляет — TSharedPtr< SDataTableListViewRow > RowWidget = StaticCastSharedPtr< SDataTableListViewRow >(CellsListView->WidgetFromItem(VisibleRows[HighlightedVisibleRowIndex]));
1045   Вызывает RowWidget->SetRowForRename()
```

<a id="sym-1025038"></a>

## FDataTableEditor::DeleteSelectedRow

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 1049 · function

```
void FDataTableEditor::DeleteSelectedRow()
```

AST · строки 1049–1075

```
1051 Если (UDataTable* Table = GetEditableDataTable())
1054   Объявляет — const int32 RowToRemoveIndex = VisibleRows.IndexOfByPredicate([&](const FDataTableEditorRowListViewDataPtr& InRowName) -> bool { return InRowName->RowId == HighlightedRowName; });
1059   Если (FDataTableEditorUtils::RemoveRow(Table, HighlightedRowName))
1062     Объявляет — const int32 RowIndexToSelect = FMath::Clamp(RowToRemoveIndex, 0, VisibleRows.Num() - 1);
1063     Если (VisibleRows.IsValidIndex(RowIndexToSelect))
1065       Вызывает FDataTableEditorUtils::SelectRow(Table, VisibleRows[RowIndexToSelect]->RowId)
1069     Иначе
1071       Вызывает CellsListView->RequestListRefresh()
```

<a id="sym-1025039"></a>

## FDataTableEditor::DeleteSelectedRow::__anon2579dad70702

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 1055 · function

```
bool FDataTableEditor::DeleteSelectedRow::__anon2579dad70702(const FDataTableEditorRowListViewDataPtr& InRowName)
```

Лямбда AST · строки 1055–1057

```
1054 Захват лямбды — [&]
1056 Возвращает InRowName->RowId == HighlightedRowName
```

<a id="sym-1025040"></a>

## FDataTableEditor::GetFilterText

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 1077 · function

```
FText FDataTableEditor::GetFilterText() const
```

AST · строки 1077–1080

```
1079 Возвращает ActiveFilterText
```

<a id="sym-1025041"></a>

## FDataTableEditor::OnFilterTextChanged

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 1082 · function

```
void FDataTableEditor::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 1082–1086

```
1084 Записывает в ActiveFilterText значение InFilterText
1085 Вызывает UpdateVisibleRows()
```

<a id="sym-1025042"></a>

## FDataTableEditor::OnFilterTextCommitted

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 1088 · function

```
void FDataTableEditor::OnFilterTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 1088–1095

```
1090 Если (CommitInfo == ETextCommit::OnCleared)
1092   Вызывает SearchBoxWidget->SetText(FText::GetEmpty())
1093   Вызывает OnFilterTextChanged(FText::GetEmpty())
```

<a id="sym-1025043"></a>

## FDataTableEditor::PostRegenerateMenusAndToolbars

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 1097 · function

```
void FDataTableEditor::PostRegenerateMenusAndToolbars()
```

AST · строки 1097–1145

```
1099 Объявляет — const UDataTable* DataTable = GetDataTable();
1101 Если (DataTable)
1103   Объявляет — const UUserDefinedStruct* UDS = Cast<const UUserDefinedStruct>(DataTable->GetRowStruct());
1106   Объявляет — TSharedRef<SHorizontalBox> MenuOverlayBox = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .ShadowOffset(FVector2D::UnitVector) .Text(LOCTEXT("DataTableEditor_RowStructType", "Row Type: ")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SHyperlink) .Style(FAppStyle::Get(), "Common.GotoNativeCodeHyperlink") .OnNavigate(this, &FDataTableEditor::OnEditDataTableStructClicked) .Text(FText::FromName(DataTable->GetRowStructPathName().GetAssetName())) .ToolTipText(LOCTEXT("DataTableRowToolTip", "Open the struct used for each row in this data table")) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(this, &FDataTableEditor::OnFindRowInContentBrowserClicked) .Visibility(UDS ? EVisibility::Visible : EVisibility::Collapsed) .ToolTipText(LOCTEXT("FindRowInCBToolTip", "Find struct in Content Browser")) .ContentPadding(4.0f) .ForegroundColor(FSlateColor::UseForeground()) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Search")) ] ];
1143   Вызывает SetMenuOverlay(MenuOverlayBox)
```

<a id="sym-1025044"></a>

## FDataTableEditor::OnFindRowInContentBrowserClicked

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 1147 · function

```
FReply FDataTableEditor::OnFindRowInContentBrowserClicked()
```

AST · строки 1147–1158

```
1149 Объявляет — const UDataTable* DataTable = GetDataTable();
1150 Если (DataTable)
1152   Объявляет — TArray<FAssetData> ObjectsToSync;
1153   Вызывает ObjectsToSync.Add(FAssetData(DataTable->GetRowStruct()))
1154   Вызывает GEditor->SyncBrowserToObjects(ObjectsToSync)
1157 Возвращает FReply::Handled()
```

<a id="sym-1025045"></a>

## FDataTableEditor::RefreshCachedDataTable

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 1160 · function

```
void FDataTableEditor::RefreshCachedDataTable(const FName InCachedSelection,const bool bUpdateEvenIfValid)
```

AST · строки 1160–1290

```
1162 Объявляет — UDataTable* Table = GetEditableDataTable();
1163 Объявляет — TArray<FDataTableEditorColumnHeaderDataPtr> PreviousColumns = AvailableColumns;
1165 Вызывает FDataTableEditorUtils::CacheDataTableForEditing(Table, AvailableColumns, AvailableRows)
1169 Вызывает RefreshRowNumberColumnWidth()
1170 Вызывает RefreshRowNameColumnWidth()
1173 Вызывает ColumnWidths.SetNum(AvailableColumns.Num())
1174 Цикл — for (int32 ColumnIndex = 0; ColumnIndex < AvailableColumns.Num(); ++ColumnIndex)
1176   Объявляет — const FDataTableEditorColumnHeaderDataPtr& ColumnData = AvailableColumns[ColumnIndex];
1177   Объявляет — FColumnWidth& ColumnWidth = ColumnWidths[ColumnIndex];
1178   Записывает в ColumnWidth.CurrentWidth значение FMath::Clamp(ColumnData->DesiredColumnWidth, 10.0f, 400.0f)
1183 Объявляет — const TSharedPtr<FJsonObject>* LayoutColumnWidths = nullptr;
1184 Если (LayoutData.IsValid() && LayoutData->TryGetObjectField(TEXT("ColumnWidths"), LayoutColumnWidths))
1186   Цикл — for(int32 ColumnIndex = 0; ColumnIndex < AvailableColumns.Num(); ++ColumnIndex)
1188     Объявляет — const FDataTableEditorColumnHeaderDataPtr& ColumnData = AvailableColumns[ColumnIndex];
1190     Объявляет — double LayoutColumnWidth = 0.0f;
1191     Если ((*LayoutColumnWidths)->TryGetNumberField(ColumnData->ColumnId.ToString(), LayoutColumnWidth))
1193       Объявляет — FColumnWidth& ColumnWidth = ColumnWidths[ColumnIndex];
1194       Записывает в ColumnWidth.bIsAutoSized значение false
1195       Записывает в ColumnWidth.CurrentWidth значение static_cast<float>(LayoutColumnWidth)
1201 Если (PreviousColumns != AvailableColumns)
1203   Вызывает ColumnNamesHeaderRow->ClearColumns()
1205   Если (CanEditRows())
1207     Вызывает ColumnNamesHeaderRow->AddColumn( SHeaderRow::Column(RowDragDropColumnId) [ SNew(SBox) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .ToolTip(IDocumentation::Get()->CreateToolTip( LOCTEXT("DataTableRowHandleTooltip", "Drag Drop Handles"), nullptr, *FDataTableEditorUtils::VariableTypesTooltipDocLink, TEXT("DataTableRowHandle"))) [ SNew(STextBlock) .Text(FText::GetEmpty()) ] ] )
1226   Вызывает ColumnNamesHeaderRow->AddColumn( SHeaderRow::Column(RowNumberColumnId) .SortMode(this, &FDataTableEditor::GetColumnSortMode, RowNumberColumnId) .OnSort(this, &FDataTableEditor::OnColumnNumberSortModeChanged) .ManualWidth(this, &FDataTableEditor::GetRowNumberColumnWidth) .OnWidthChanged(this, &FDataTableEditor::OnRowNumberColumnResized) [ SNew(SBox) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .ToolTip(IDocumentation::Get()->CreateToolTip( LOCTEXT("DataTableRowIndexTooltip", "Row Index"), nullptr, *FDataTableEditorUtils::VariableTypesTooltipDocLink, TEXT("DataTableRowIndex"))) [ SNew(STextBlock) .Text(FText::GetEmpty()) ] ] )
1249   Вызывает ColumnNamesHeaderRow->AddColumn( SHeaderRow::Column(RowNameColumnId) .DefaultLabel(LOCTEXT("DataTableRowName", "Row Name")) .ManualWidth(this, &FDataTableEditor::GetRowNameColumnWidth) .OnWidthChanged(this, &FDataTableEditor::OnRowNameColumnResized) .SortMode(this, &FDataTableEditor::GetColumnSortMode, RowNameColumnId) .OnSort(this, &FDataTableEditor::OnColumnNameSortModeChanged) )
1258   Цикл — for (int32 ColumnIndex = 0; ColumnIndex < AvailableColumns.Num(); ++ColumnIndex)
1260     Объявляет — const FDataTableEditorColumnHeaderDataPtr& ColumnData = AvailableColumns[ColumnIndex];
1262     Вызывает ColumnNamesHeaderRow->AddColumn( SHeaderRow::Column(ColumnData->ColumnId) .DefaultLabel(ColumnData->DisplayName) .ManualWidth(TAttribute<float>::Create(TAttribute<float>::FGetter::CreateSP(this, &FDataTableEditor::GetColumnWidth, ColumnIndex))) .OnWidthChanged(this, &FDataTableEditor::OnColumnResized, ColumnIndex) .SortMode(this, &FDataTableEditor::GetColumnSortMode, ColumnData->ColumnId) .OnSort(this, &FDataTableEditor::OnColumnSortModeChanged) [ SNew(SBox) .Padding(FMargin(0, 4, 0, 4)) .VAlign(VAlign_Fill) .ToolTip(IDocumentation::Get()->CreateToolTip(FDataTableEditorUtils::GetRowTypeInfoTooltipText(ColumnData), nullptr, *FDataTableEditorUtils::VariableTypesTooltipDocLink, FDataTableEditorUtils::GetRowTypeTooltipDocExcerptName(ColumnData))) [ SNew(STextBlock) .Justification(ETextJustify::Center) .Text(ColumnData->DisplayName) ] ] )
1284 Вызывает UpdateVisibleRows(InCachedSelection, bUpdateEvenIfValid)
1286 Если (PropertyView.IsValid())
1288   Вызывает PropertyView->SetObject(Table)
```

<a id="sym-1025046"></a>

## FDataTableEditor::UpdateVisibleRows

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 1292 · function

```
void FDataTableEditor::UpdateVisibleRows(const FName InCachedSelection,const bool bUpdateEvenIfValid)
```

AST · строки 1292–1332

```
1294 Если (ActiveFilterText.IsEmptyOrWhitespace())
1296   Записывает в VisibleRows значение AvailableRows
1298 Иначе
1300   Вызывает VisibleRows.Empty(AvailableRows.Num())
1302   Объявляет — const FString& ActiveFilterString = ActiveFilterText.ToString();
1303   Перебор — for (const FDataTableEditorRowListViewDataPtr& RowData : AvailableRows)
1305     Объявляет — bool bPassesFilter = false;
1307     Если (RowData->DisplayName.ToString().Contains(ActiveFilterString))
1309       Записывает в bPassesFilter значение true
1311     Иначе
1313       Перебор — for (const FText& CellText : RowData->CellData)
1315         Если (CellText.ToString().Contains(ActiveFilterString))
1317           Записывает в bPassesFilter значение true
1318           Выходит из ближайшего цикла или switch — break;
1323     Если (bPassesFilter)
1325       Вызывает VisibleRows.Add(RowData)
1330 Вызывает CellsListView->RequestListRefresh()
1331 Вызывает RestoreCachedSelection(InCachedSelection, bUpdateEvenIfValid)
```

<a id="sym-1025047"></a>

## FDataTableEditor::RestoreCachedSelection

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 1334 · function

```
void FDataTableEditor::RestoreCachedSelection(const FName InCachedSelection,const bool bUpdateEvenIfValid)
```

AST · строки 1334–1357

```
1337 Объявляет — bool bSelectedRowIsValid = false;
1338 Если (!InCachedSelection.IsNone())
1340   Записывает в bSelectedRowIsValid значение VisibleRows.ContainsByPredicate([&InCachedSelection](const FDataTableEditorRowListViewDataPtr& RowData) -> bool { return RowData->RowId == InCachedSelection; })
1347 Если (!bSelectedRowIsValid)
1349   Вызывает SetHighlightedRow((VisibleRows.Num() > 0) ? VisibleRows[0]->RowId : NAME_None)
1350   Вызывает CallbackOnRowHighlighted.ExecuteIfBound(HighlightedRowName)
1352 Иначе
1352   Если (bUpdateEvenIfValid)
1354     Вызывает SetHighlightedRow(InCachedSelection)
1355     Вызывает CallbackOnRowHighlighted.ExecuteIfBound(HighlightedRowName)
```

<a id="sym-1025048"></a>

## FDataTableEditor::RestoreCachedSelection::__anon2579dad70802

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 1341 · function

```
bool FDataTableEditor::RestoreCachedSelection::__anon2579dad70802(const FDataTableEditorRowListViewDataPtr& RowData)
```

Лямбда AST · строки 1341–1343

```
1340 Захват лямбды — [&InCachedSelection]
1342 Возвращает RowData->RowId == InCachedSelection
```

<a id="sym-1025049"></a>

## FDataTableEditor::CreateContentBox

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 1359 · function

```
TSharedRef<SVerticalBox> FDataTableEditor::CreateContentBox()
```

AST · строки 1359–1425

```
1361 Объявляет — TSharedRef<SScrollBar> HorizontalScrollBar = SNew(SScrollBar) .Orientation(Orient_Horizontal) .Thickness(FVector2D(12.0f, 12.0f));
1365 Объявляет — TSharedRef<SScrollBar> VerticalScrollBar = SNew(SScrollBar) .Orientation(Orient_Vertical) .Thickness(FVector2D(12.0f, 12.0f));
1369 Записывает в ColumnNamesHeaderRow значение SNew(SHeaderRow)
1371 Записывает в CellsListView значение SNew(SListView<FDataTableEditorRowListViewDataPtr>) .ListItemsSource(&VisibleRows) .HeaderRow(ColumnNamesHeaderRow) .OnGenerateRow(this, &FDataTableEditor::MakeRowWidget) .OnSelectionChanged(this, &FDataTableEditor::OnRowSelectionChanged) .ExternalScrollbar(VerticalScrollBar) .ConsumeMouseWheel(EConsumeMouseWheel::Always) .SelectionMode(ESelectionMode::Single) .AllowOverscroll(EAllowOverscroll::No)
1381 Вызывает LoadLayoutData()
1382 Вызывает RefreshCachedDataTable()
1384 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SAssignNew(SearchBoxWidget, SSearchBox) .InitialText(this, &FDataTableEditor::GetFilterText) .OnTextChanged(this, &FDataTableEditor::OnFilterTextChanged) .OnTextCommitted(this, &FDataTableEditor::OnFilterTextCommitted) ] ] +SVerticalBox::Slot() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SScrollBox) .Orientation(Orient_Horizontal) .ExternalScrollbar(HorizontalScrollBar) +SScrollBox::Slot() [ CellsListView.ToSharedRef() ] ] +SHorizontalBox::Slot() .AutoWidth() [ VerticalScrollBar ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ HorizontalScrollBar ] ]
```

<a id="sym-1025050"></a>

## FDataTableEditor::CreateRowEditorBox

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 1427 · function

```
TSharedRef<SWidget> FDataTableEditor::CreateRowEditorBox()
```

AST · строки 1427–1442

```
1429 Объявляет — UDataTable* Table = Cast<UDataTable>(GetEditingObject());
1432 Если (Table)
1434   Вызывает Table->SetFlags(RF_Transactional)
1437 Объявляет — auto RowEditor = SNew(SRowEditor, Table);
1438 Вызывает RowEditor->RowSelectedCallback.BindSP(this, &FDataTableEditor::SetHighlightedRow)
1439 Вызывает CallbackOnRowHighlighted.BindSP(RowEditor, &SRowEditor::SelectRow)
1440 Вызывает CallbackOnDataTableUndoRedo.BindSP(RowEditor, &SRowEditor::HandleUndoRedo)
1441 Возвращает RowEditor
```

<a id="sym-1025051"></a>

## FDataTableEditor::CreateRowEditor

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 1444 · function

```
TSharedRef<SRowEditor> FDataTableEditor::CreateRowEditor(UDataTable * Table)
```

Возвращает результат SNew с аргументами SRowEditor, Table. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1444–1447

```
1446 Возвращает SNew(SRowEditor, Table)
```

<a id="sym-1025052"></a>

## FDataTableEditor::SpawnTab_RowEditor

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 1449 · function

```
TSharedRef<SDockTab> FDataTableEditor::SpawnTab_RowEditor(const FSpawnTabArgs & Args)
```

AST · строки 1449–1466

```
1451 Вызывает check(Args.GetTabId().TabType == RowEditorTabId)
1453 Возвращает SNew(SDockTab) .Label(LOCTEXT("RowEditorTitle", "Row Editor")) .TabColorScale(GetTabColorScale()) [ SNew(SBorder) .Padding(2) .VAlign(VAlign_Top) .HAlign(HAlign_Fill) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ RowEditorTabWidget.ToSharedRef() ] ]
```

<a id="sym-1025053"></a>

## FDataTableEditor::SpawnTab_DataTable

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 1469 · function

```
TSharedRef<SDockTab> FDataTableEditor::SpawnTab_DataTable(const FSpawnTabArgs & Args)
```

AST · строки 1469–1492

```
1471 Вызывает check( Args.GetTabId().TabType == DataTableTabId )
1473 Объявляет — UDataTable* Table = Cast<UDataTable>(GetEditingObject());
1476 Если (Table)
1478   Вызывает Table->SetFlags(RF_Transactional)
1481 Возвращает SNew(SDockTab) .Label( LOCTEXT("DataTableTitle", "Data Table") ) .TabColorScale( GetTabColorScale() ) [ SNew(SBorder) .Padding(2) .BorderImage( FAppStyle::GetBrush( "ToolPanel.GroupBorder" ) ) [ DataTableTabWidget.ToSharedRef() ] ]
```

<a id="sym-1025054"></a>

## FDataTableEditor::SpawnTab_DataTableDetails

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 1494 · function

```
TSharedRef<SDockTab> FDataTableEditor::SpawnTab_DataTableDetails(const FSpawnTabArgs & Args)
```

AST · строки 1494–1511

```
1496 Вызывает check(Args.GetTabId().TabType == DataTableDetailsTabId)
1498 Вызывает PropertyView->SetObject(GetEditableDataTable())
1500 Возвращает SNew(SDockTab) .Label(LOCTEXT("DataTableDetails", "Data Table Details")) .TabColorScale(GetTabColorScale()) [ SNew(SBorder) .Padding(2) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ PropertyView.ToSharedRef() ] ]
```

<a id="sym-1025055"></a>

## FDataTableEditor::SetHighlightedRow

Source/Editor/DataTableEditor/Private/DataTableEditor.cpp, строка 1513 · function

```
void FDataTableEditor::SetHighlightedRow(FName Name)
```

AST · строки 1513–1554

```
1515 Если (Name == HighlightedRowName)
1517   Завершает вызов без значения
1520 Если (Name.IsNone())
1522   Записывает в HighlightedRowName значение NAME_None
1523   Вызывает CellsListView->ClearSelection()
1524   Записывает в HighlightedVisibleRowIndex значение INDEX_NONE
1526 Иначе
1528   Записывает в HighlightedRowName значение Name
1530   Объявляет — FDataTableEditorRowListViewDataPtr* NewSelectionPtr = NULL;
1531   Цикл — for (HighlightedVisibleRowIndex = 0; HighlightedVisibleRowIndex < VisibleRows.Num(); ++HighlightedVisibleRowIndex)
1533     Если (VisibleRows[HighlightedVisibleRowIndex]->RowId == Name)
1535       Записывает в NewSelectionPtr значение &(VisibleRows[HighlightedVisibleRowIndex])
1537       Выходит из ближайшего цикла или switch — break;
1543   Если (NewSelectionPtr)
1545     Вызывает CellsListView->SetSelection(*NewSelectionPtr)
1547     Вызывает CellsListView->RequestScrollIntoView(*NewSelectionPtr)
1549   Иначе
1551     Вызывает CellsListView->ClearSelection()
```

<a id="sym-1025056"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 44 · prototype

```
DECLARE_DELEGATE_OneParam(FOnRowHighlighted,FName)
```

Явное объявление · строки 44–44

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRowHighlighted,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1025057"></a>

## FDataTableEditor::RegisterTabSpawners

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 56 · prototype

```
void FDataTableEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024969)

<a id="sym-1025058"></a>

## FDataTableEditor::UnregisterTabSpawners

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 57 · prototype

```
void FDataTableEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024970)

<a id="sym-1025059"></a>

## FDataTableEditor::InitDataTableEditor

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 66 · prototype

```
void FDataTableEditor::InitDataTableEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UDataTable * Table)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024986)

Комментарий исходника

```
Edits the specified table

@param	Mode					Asset editing mode for this editor (standalone or world-centric)
@param	InitToolkitHost			When Mode is WorldCentric, this is the level editor instance to spawn this editor within
@param	Table					The table to edit
```

<a id="sym-1025060"></a>

## FDataTableEditor::CanEditRows

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 68 · prototype

```
bool FDataTableEditor::CanEditRows() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024987)

<a id="sym-1025061"></a>

## FDataTableEditor::FDataTableEditor

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 71 · prototype

```
FDataTableEditor::FDataTableEditor()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024974)

Комментарий исходника

```
Constructor
```

<a id="sym-1025062"></a>

## FDataTableEditor::~FDataTableEditor

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 74 · prototype

```
FDataTableEditor::~FDataTableEditor()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024975)

Комментарий исходника

```
Destructor
```

<a id="sym-1025063"></a>

## FDataTableEditor::GetToolkitFName

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 77 · prototype

```
FName FDataTableEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024988)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-1025064"></a>

## FDataTableEditor::GetBaseToolkitName

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 78 · prototype

```
FText FDataTableEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025015)

<a id="sym-1025065"></a>

## FDataTableEditor::GetWorldCentricTabPrefix

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 79 · prototype

```
FString FDataTableEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025016)

<a id="sym-1025066"></a>

## FDataTableEditor::GetWorldCentricTabColorScale

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 80 · prototype

```
FLinearColor FDataTableEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025017)

<a id="sym-1025067"></a>

## FDataTableEditor::PostUndo

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 83 · prototype

```
void FDataTableEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024976)

Комментарий исходника

```
FEditorUndoClient
```

<a id="sym-1025068"></a>

## FDataTableEditor::PostRedo

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 84 · prototype

```
void FDataTableEditor::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024977)

<a id="sym-1025069"></a>

## FDataTableEditor::HandleUndoRedo

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 85 · prototype

```
void FDataTableEditor::HandleUndoRedo()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024978)

<a id="sym-1025070"></a>

## FDataTableEditor::PreChange

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 88 · prototype

```
void FDataTableEditor::PreChange(const class UUserDefinedStruct * Struct,FStructureEditorUtils::EStructureEditorChangeInfo Info)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024979)

Комментарий исходника

```
INotifyOnStructChanged
```

<a id="sym-1025071"></a>

## FDataTableEditor::PostChange

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 89 · prototype

```
void FDataTableEditor::PostChange(const class UUserDefinedStruct * Struct,FStructureEditorUtils::EStructureEditorChangeInfo Info)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024980)

<a id="sym-1025072"></a>

## FDataTableEditor::PreChange

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 92 · prototype

```
void FDataTableEditor::PreChange(const UDataTable * Changed,FDataTableEditorUtils::EDataTableChangeInfo Info)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024982)

Комментарий исходника

```
INotifyOnDataTableChanged
```

<a id="sym-1025073"></a>

## FDataTableEditor::PostChange

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 93 · prototype

```
void FDataTableEditor::PostChange(const UDataTable * Changed,FDataTableEditorUtils::EDataTableChangeInfo Info)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024983)

<a id="sym-1025074"></a>

## FDataTableEditor::SelectionChange

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 94 · prototype

```
void FDataTableEditor::SelectionChange(const UDataTable * Changed,FName RowName)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024981)

<a id="sym-1025075"></a>

## FDataTableEditor::GetDataTable

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 97 · prototype

```
const UDataTable * FDataTableEditor::GetDataTable() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024984)

Комментарий исходника

```
Get the data table being edited
```

<a id="sym-1025076"></a>

## FDataTableEditor::HandlePostChange

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 99 · prototype

```
void FDataTableEditor::HandlePostChange()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024985)

<a id="sym-1025077"></a>

## FDataTableEditor::SetHighlightedRow

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 101 · prototype

```
void FDataTableEditor::SetHighlightedRow(FName Name)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025055)

<a id="sym-1025078"></a>

## FDataTableEditor::GetFilterText

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 103 · prototype

```
FText FDataTableEditor::GetFilterText() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025040)

<a id="sym-1025079"></a>

## FDataTableEditor::GetRowTextColor

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 105 · prototype

```
FSlateColor FDataTableEditor::GetRowTextColor(FName RowName) const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025018)

<a id="sym-1025080"></a>

## FDataTableEditor::RefreshCachedDataTable

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 109 · prototype

```
void FDataTableEditor::RefreshCachedDataTable(const FName InCachedSelection=NAME_None,const bool bUpdateEvenIfValid=false)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025045)

<a id="sym-1025081"></a>

## FDataTableEditor::UpdateVisibleRows

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 111 · prototype

```
void FDataTableEditor::UpdateVisibleRows(const FName InCachedSelection=NAME_None,const bool bUpdateEvenIfValid=false)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025046)

<a id="sym-1025082"></a>

## FDataTableEditor::RestoreCachedSelection

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 113 · prototype

```
void FDataTableEditor::RestoreCachedSelection(const FName InCachedSelection,const bool bUpdateEvenIfValid=false)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025047)

<a id="sym-1025083"></a>

## FDataTableEditor::OnFilterTextChanged

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 115 · prototype

```
void FDataTableEditor::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025041)

<a id="sym-1025084"></a>

## FDataTableEditor::OnFilterTextCommitted

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 116 · prototype

```
void FDataTableEditor::OnFilterTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025042)

<a id="sym-1025085"></a>

## FDataTableEditor::PostRegenerateMenusAndToolbars

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 118 · prototype

```
void FDataTableEditor::PostRegenerateMenusAndToolbars()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025043)

<a id="sym-1025086"></a>

## FDataTableEditor::OnFindRowInContentBrowserClicked

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 120 · prototype

```
FReply FDataTableEditor::OnFindRowInContentBrowserClicked()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025044)

<a id="sym-1025087"></a>

## FDataTableEditor::GetCellText

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 122 · prototype

```
FText FDataTableEditor::GetCellText(FDataTableEditorRowListViewDataPtr InRowDataPointer,int32 ColumnIndex) const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025019)

<a id="sym-1025088"></a>

## FDataTableEditor::GetCellToolTipText

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 123 · prototype

```
FText FDataTableEditor::GetCellToolTipText(FDataTableEditorRowListViewDataPtr InRowDataPointer,int32 ColumnIndex) const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025020)

<a id="sym-1025089"></a>

## FDataTableEditor::CreateContentBox

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 125 · prototype

```
TSharedRef<SVerticalBox> FDataTableEditor::CreateContentBox()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025049)

<a id="sym-1025090"></a>

## FDataTableEditor::CreateRowEditorBox

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 127 · prototype

```
TSharedRef<SWidget> FDataTableEditor::CreateRowEditorBox()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025050)

<a id="sym-1025091"></a>

## FDataTableEditor::CreateRowEditor

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 128 · prototype

```
TSharedRef<SRowEditor> FDataTableEditor::CreateRowEditor(UDataTable * Table)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025051)

<a id="sym-1025092"></a>

## FDataTableEditor::SpawnTab_DataTable

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 131 · prototype

```
TSharedRef<SDockTab> FDataTableEditor::SpawnTab_DataTable(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025053)

Комментарий исходника

```
Spawns the tab with the data table inside
```

<a id="sym-1025093"></a>

## FDataTableEditor::SpawnTab_DataTableDetails

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 134 · prototype

```
TSharedRef<SDockTab> FDataTableEditor::SpawnTab_DataTableDetails(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025054)

Комментарий исходника

```
Spawns the tab with the data table inside
```

<a id="sym-1025094"></a>

## FDataTableEditor::SpawnTab_RowEditor

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 137 · prototype

```
TSharedRef<SDockTab> FDataTableEditor::SpawnTab_RowEditor(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025052)

Комментарий исходника

```
Spawns the tab with the Row Editor inside
```

<a id="sym-1025095"></a>

## FDataTableEditor::GetRowNameColumnWidth

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 139 · prototype

```
float FDataTableEditor::GetRowNameColumnWidth() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025024)

<a id="sym-1025096"></a>

## FDataTableEditor::RefreshRowNameColumnWidth

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 140 · prototype

```
void FDataTableEditor::RefreshRowNameColumnWidth()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025025)

<a id="sym-1025097"></a>

## FDataTableEditor::GetRowNumberColumnWidth

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 142 · prototype

```
float FDataTableEditor::GetRowNumberColumnWidth() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025021)

<a id="sym-1025098"></a>

## FDataTableEditor::RefreshRowNumberColumnWidth

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 143 · prototype

```
void FDataTableEditor::RefreshRowNumberColumnWidth()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025022)

<a id="sym-1025099"></a>

## FDataTableEditor::GetColumnWidth

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 145 · prototype

```
float FDataTableEditor::GetColumnWidth(const int32 ColumnIndex) const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025026)

<a id="sym-1025100"></a>

## FDataTableEditor::OnColumnResized

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 147 · prototype

```
void FDataTableEditor::OnColumnResized(const float NewWidth,const int32 ColumnIndex)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025027)

<a id="sym-1025101"></a>

## FDataTableEditor::OnRowNameColumnResized

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 149 · prototype

```
void FDataTableEditor::OnRowNameColumnResized(const float NewWidth)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025028)

<a id="sym-1025102"></a>

## FDataTableEditor::OnRowNumberColumnResized

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 151 · prototype

```
void FDataTableEditor::OnRowNumberColumnResized(const float NewWidth)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025023)

<a id="sym-1025103"></a>

## FDataTableEditor::LoadLayoutData

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 153 · prototype

```
void FDataTableEditor::LoadLayoutData()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025029)

<a id="sym-1025104"></a>

## FDataTableEditor::SaveLayoutData

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 155 · prototype

```
void FDataTableEditor::SaveLayoutData()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025030)

<a id="sym-1025105"></a>

## FDataTableEditor::MakeRowWidget

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 158 · prototype

```
TSharedRef<ITableRow> FDataTableEditor::MakeRowWidget(FDataTableEditorRowListViewDataPtr InRowDataPtr,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025031)

Комментарий исходника

```
Make the widget for a row entry in the data table row list view
```

<a id="sym-1025106"></a>

## FDataTableEditor::MakeCellWidget

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 161 · prototype

```
TSharedRef<SWidget> FDataTableEditor::MakeCellWidget(FDataTableEditorRowListViewDataPtr InRowDataPtr,const int32 InRowIndex,const FName & InColumnId)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025032)

Комментарий исходника

```
Make the widget for a cell entry in the data table row list view
```

<a id="sym-1025107"></a>

## FDataTableEditor::OnRowSelectionChanged

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 163 · prototype

```
void FDataTableEditor::OnRowSelectionChanged(FDataTableEditorRowListViewDataPtr InNewSelection,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025033)

<a id="sym-1025108"></a>

## FDataTableEditor::CopySelectedRow

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 165 · prototype

```
void FDataTableEditor::CopySelectedRow()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025034)

<a id="sym-1025109"></a>

## FDataTableEditor::PasteOnSelectedRow

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 166 · prototype

```
void FDataTableEditor::PasteOnSelectedRow()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025035)

<a id="sym-1025110"></a>

## FDataTableEditor::DuplicateSelectedRow

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 167 · prototype

```
void FDataTableEditor::DuplicateSelectedRow()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025036)

<a id="sym-1025111"></a>

## FDataTableEditor::RenameSelectedRowCommand

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 168 · prototype

```
void FDataTableEditor::RenameSelectedRowCommand()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025037)

<a id="sym-1025112"></a>

## FDataTableEditor::DeleteSelectedRow

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 169 · prototype

```
void FDataTableEditor::DeleteSelectedRow()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025038)

<a id="sym-1025113"></a>

## FDataTableEditor::CreateAndRegisterDataTableTab

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 172 · prototype

```
void FDataTableEditor::CreateAndRegisterDataTableTab(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024971)

Комментарий исходника

```
Helper function for creating and registering the tab containing the data table data
```

<a id="sym-1025114"></a>

## FDataTableEditor::CreateAndRegisterDataTableDetailsTab

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 175 · prototype

```
void FDataTableEditor::CreateAndRegisterDataTableDetailsTab(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024972)

Комментарий исходника

```
Helper function for creating and registering the tab containing the data table details
```

<a id="sym-1025115"></a>

## FDataTableEditor::CreateAndRegisterRowEditorTab

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 178 · prototype

```
void FDataTableEditor::CreateAndRegisterRowEditorTab(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024973)

Комментарий исходника

```
Helper function for creating and registering the tab containing the row editor
```

<a id="sym-1025116"></a>

## FDataTableEditor::GetDocumentationLink

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 180 · prototype

```
FString FDataTableEditor::GetDocumentationLink() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024989)

<a id="sym-1025117"></a>

## FDataTableEditor::OnAddClicked

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 182 · prototype

```
void FDataTableEditor::OnAddClicked()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024990)

<a id="sym-1025118"></a>

## FDataTableEditor::OnRemoveClicked

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 183 · prototype

```
void FDataTableEditor::OnRemoveClicked()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024991)

<a id="sym-1025119"></a>

## FDataTableEditor::OnMoveRowClicked

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 184 · prototype

```
FReply FDataTableEditor::OnMoveRowClicked(FDataTableEditorUtils::ERowMoveDirection MoveDirection)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024992)

<a id="sym-1025120"></a>

## FDataTableEditor::OnMoveToExtentClicked

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 185 · prototype

```
FReply FDataTableEditor::OnMoveToExtentClicked(FDataTableEditorUtils::ERowMoveDirection MoveDirection)
```

[Разбор связанной реализации](symbols-1025.md#sym-1024993)

<a id="sym-1025121"></a>

## FDataTableEditor::OnCopyClicked

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 186 · prototype

```
void FDataTableEditor::OnCopyClicked()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024994)

<a id="sym-1025122"></a>

## FDataTableEditor::OnPasteClicked

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 187 · prototype

```
void FDataTableEditor::OnPasteClicked()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024995)

<a id="sym-1025123"></a>

## FDataTableEditor::OnDuplicateClicked

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 188 · prototype

```
void FDataTableEditor::OnDuplicateClicked()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024996)

<a id="sym-1025124"></a>

## FDataTableEditor::OnCopySheetClicked

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 189 · prototype

```
void FDataTableEditor::OnCopySheetClicked()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024997)

<a id="sym-1025125"></a>

## FDataTableEditor::OnPasteSheetClicked

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 190 · prototype

```
void FDataTableEditor::OnPasteSheetClicked()
```

[Разбор связанной реализации](symbols-1025.md#sym-1024998)

<a id="sym-1025126"></a>

## FDataTableEditor::CanEditTable

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 191 · prototype

```
bool FDataTableEditor::CanEditTable() const
```

[Разбор связанной реализации](symbols-1025.md#sym-1024999)

<a id="sym-1025127"></a>

## FDataTableEditor::SetDefaultSort

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 193 · prototype

```
void FDataTableEditor::SetDefaultSort()
```

[Разбор связанной реализации](symbols-1025.md#sym-1025000)

<a id="sym-1025128"></a>

## FDataTableEditor::GetColumnSortMode

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 194 · prototype

```
EColumnSortMode::Type FDataTableEditor::GetColumnSortMode(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025001)

<a id="sym-1025129"></a>

## FDataTableEditor::OnColumnSortModeChanged

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 195 · prototype

```
void FDataTableEditor::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025002)

<a id="sym-1025130"></a>

## FDataTableEditor::OnColumnNumberSortModeChanged

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 196 · prototype

```
void FDataTableEditor::OnColumnNumberSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025005)

<a id="sym-1025131"></a>

## FDataTableEditor::OnColumnNameSortModeChanged

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 197 · prototype

```
void FDataTableEditor::OnColumnNameSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025008)

<a id="sym-1025132"></a>

## FDataTableEditor::OnEditDataTableStructClicked

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 199 · prototype

```
void FDataTableEditor::OnEditDataTableStructClicked()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025011)

<a id="sym-1025133"></a>

## FDataTableEditor::ExtendToolbar

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 201 · prototype

```
void FDataTableEditor::ExtendToolbar(TSharedPtr<FExtender> Extender)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025012)

<a id="sym-1025134"></a>

## FDataTableEditor::FillToolbar

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 202 · prototype

```
void FDataTableEditor::FillToolbar(FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025013)

<a id="sym-1025135"></a>

## FDataTableEditor::GetEditableDataTable

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 205 · prototype

```
UDataTable * FDataTableEditor::GetEditableDataTable() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025014)

<a id="sym-1025136"></a>

## FDataTableEditor::FColumnWidth::FColumnWidth

Source/Editor/DataTableEditor/Private/DataTableEditor.h, строка 212 · function

```
FDataTableEditor::FColumnWidth::FColumnWidth()
```

AST · строки 212–216

```
213 Инициализирует — : bIsAutoSized(true) , CurrentWidth(0.0f)
215 Пустое тело функции.
```

<a id="sym-1025137"></a>

## IMPLEMENT_MODULE

Source/Editor/DataTableEditor/Private/DataTableEditorModule.cpp, строка 16 · prototype

```
IMPLEMENT_MODULE(FDataTableEditorModule,DataTableEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1025138"></a>

## FDataTableEditorModule::StartupModule

Source/Editor/DataTableEditor/Private/DataTableEditorModule.cpp, строка 21 · function

```
void FDataTableEditorModule::StartupModule()
```

AST · строки 21–25

```
23 Записывает в MenuExtensibilityManager значение MakeShareable(new FExtensibilityManager)
24 Записывает в ToolBarExtensibilityManager значение MakeShareable(new FExtensibilityManager)
```

<a id="sym-1025139"></a>

## FDataTableEditorModule::ShutdownModule

Source/Editor/DataTableEditor/Private/DataTableEditorModule.cpp, строка 28 · function

```
void FDataTableEditorModule::ShutdownModule()
```

AST · строки 28–32

```
30 Вызывает MenuExtensibilityManager.Reset()
31 Вызывает ToolBarExtensibilityManager.Reset()
```

<a id="sym-1025140"></a>

## FDataTableEditorModule::CreateDataTableEditor

Source/Editor/DataTableEditor/Private/DataTableEditorModule.cpp, строка 35 · function

```
TSharedRef<IDataTableEditor> FDataTableEditorModule::CreateDataTableEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UDataTable * Table)
```

AST · строки 35–43

```
37 Если (Cast<UCompositeDataTable>(Table) != nullptr)
39   Возвращает CreateCompositeDataTableEditor(Mode, InitToolkitHost, Table)
42 Возвращает CreateStandardDataTableEditor(Mode, InitToolkitHost, Table)
```

<a id="sym-1025141"></a>

## FDataTableEditorModule::CreateStandardDataTableEditor

Source/Editor/DataTableEditor/Private/DataTableEditorModule.cpp, строка 45 · function

```
TSharedRef<IDataTableEditor> FDataTableEditorModule::CreateStandardDataTableEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UDataTable * Table)
```

AST · строки 45–50

```
47 Объявляет — TSharedRef< FDataTableEditor > NewDataTableEditor( new FDataTableEditor() );
48 Вызывает NewDataTableEditor->InitDataTableEditor( Mode, InitToolkitHost, Table )
49 Возвращает NewDataTableEditor
```

<a id="sym-1025142"></a>

## FDataTableEditorModule::CreateCompositeDataTableEditor

Source/Editor/DataTableEditor/Private/DataTableEditorModule.cpp, строка 52 · function

```
TSharedRef<IDataTableEditor> FDataTableEditorModule::CreateCompositeDataTableEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UDataTable * Table)
```

AST · строки 52–57

```
54 Объявляет — TSharedRef< FCompositeDataTableEditor > NewDataTableEditor(new FCompositeDataTableEditor());
55 Вызывает NewDataTableEditor->InitDataTableEditor(Mode, InitToolkitHost, Table)
56 Возвращает NewDataTableEditor
```

<a id="sym-1025143"></a>

## SCompositeRowEditor::SCompositeRowEditor

Source/Editor/DataTableEditor/Private/SCompositeRowEditor.cpp, строка 9 · function

```
SCompositeRowEditor::SCompositeRowEditor()
```

AST · строки 9–12

```
10 Инициализирует — : SRowEditor()
11 Пустое тело функции.
```

<a id="sym-1025144"></a>

## SCompositeRowEditor::~SCompositeRowEditor

Source/Editor/DataTableEditor/Private/SCompositeRowEditor.cpp, строка 14 · function

```
SCompositeRowEditor::~SCompositeRowEditor()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-1025145"></a>

## SCompositeRowEditor::Construct

Source/Editor/DataTableEditor/Private/SCompositeRowEditor.cpp, строка 18 · function

```
void SCompositeRowEditor::Construct(const FArguments & InArgs,UDataTable * Changed)
```

Передаёт управление ConstructInternal с аргументами Changed. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает ConstructInternal(Changed)
```

<a id="sym-1025146"></a>

## SCompositeRowEditor::OnAddClicked

Source/Editor/DataTableEditor/Private/SCompositeRowEditor.cpp, строка 23 · function

```
FReply SCompositeRowEditor::OnAddClicked()
```

Возвращает результат SRowEditor::OnAddClicked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает SRowEditor::OnAddClicked()
```

<a id="sym-1025147"></a>

## SCompositeRowEditor::OnRemoveClicked

Source/Editor/DataTableEditor/Private/SCompositeRowEditor.cpp, строка 28 · function

```
FReply SCompositeRowEditor::OnRemoveClicked()
```

Возвращает результат SRowEditor::OnRemoveClicked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает SRowEditor::OnRemoveClicked()
```

<a id="sym-1025148"></a>

## SCompositeRowEditor::OnMoveRowClicked

Source/Editor/DataTableEditor/Private/SCompositeRowEditor.cpp, строка 33 · function

```
FReply SCompositeRowEditor::OnMoveRowClicked(FDataTableEditorUtils::ERowMoveDirection MoveDirection)
```

Возвращает результат SRowEditor::OnMoveRowClicked с аргументами MoveDirection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает SRowEditor::OnMoveRowClicked(MoveDirection)
```

<a id="sym-1025149"></a>

## SCompositeRowEditor::IsMoveRowUpEnabled

Source/Editor/DataTableEditor/Private/SCompositeRowEditor.cpp, строка 38 · function

```
bool SCompositeRowEditor::IsMoveRowUpEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–41

```
40 Возвращает false
```

<a id="sym-1025150"></a>

## SCompositeRowEditor::IsMoveRowDownEnabled

Source/Editor/DataTableEditor/Private/SCompositeRowEditor.cpp, строка 43 · function

```
bool SCompositeRowEditor::IsMoveRowDownEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–46

```
45 Возвращает false
```

<a id="sym-1025151"></a>

## SCompositeRowEditor::IsAddRowEnabled

Source/Editor/DataTableEditor/Private/SCompositeRowEditor.cpp, строка 48 · function

```
bool SCompositeRowEditor::IsAddRowEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–51

```
50 Возвращает false
```

<a id="sym-1025152"></a>

## SCompositeRowEditor::IsRemoveRowEnabled

Source/Editor/DataTableEditor/Private/SCompositeRowEditor.cpp, строка 53 · function

```
bool SCompositeRowEditor::IsRemoveRowEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–56

```
55 Возвращает false
```

<a id="sym-1025153"></a>

## SCompositeRowEditor::GetRenameVisibility

Source/Editor/DataTableEditor/Private/SCompositeRowEditor.cpp, строка 58 · function

```
EVisibility SCompositeRowEditor::GetRenameVisibility() const
```

AST · строки 58–61

```
60 Возвращает EVisibility::Collapsed
```

<a id="sym-1025154"></a>

## SCompositeRowEditor::SLATE_BEGIN_ARGS

Source/Editor/DataTableEditor/Private/SCompositeRowEditor.h, строка 16 · function

```
SCompositeRowEditor::SLATE_BEGIN_ARGS(SRowEditor)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1025155"></a>

## SCompositeRowEditor::SCompositeRowEditor

Source/Editor/DataTableEditor/Private/SCompositeRowEditor.h, строка 19 · prototype

```
SLATE_END_ARGS () SCompositeRowEditor::SCompositeRowEditor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1025156"></a>

## SCompositeRowEditor::~SCompositeRowEditor

Source/Editor/DataTableEditor/Private/SCompositeRowEditor.h, строка 20 · prototype

```
SCompositeRowEditor::~SCompositeRowEditor()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025144)

<a id="sym-1025157"></a>

## SCompositeRowEditor::Construct

Source/Editor/DataTableEditor/Private/SCompositeRowEditor.h, строка 22 · prototype

```
void SCompositeRowEditor::Construct(const FArguments & InArgs,UDataTable * Changed)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025145)

<a id="sym-1025158"></a>

## SCompositeRowEditor::OnAddClicked

Source/Editor/DataTableEditor/Private/SCompositeRowEditor.h, строка 25 · prototype

```
FReply SCompositeRowEditor::OnAddClicked()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025146)

<a id="sym-1025159"></a>

## SCompositeRowEditor::OnRemoveClicked

Source/Editor/DataTableEditor/Private/SCompositeRowEditor.h, строка 26 · prototype

```
FReply SCompositeRowEditor::OnRemoveClicked()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025147)

<a id="sym-1025160"></a>

## SCompositeRowEditor::OnMoveRowClicked

Source/Editor/DataTableEditor/Private/SCompositeRowEditor.h, строка 27 · prototype

```
FReply SCompositeRowEditor::OnMoveRowClicked(FDataTableEditorUtils::ERowMoveDirection MoveDirection)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025148)

<a id="sym-1025161"></a>

## SCompositeRowEditor::IsMoveRowUpEnabled

Source/Editor/DataTableEditor/Private/SCompositeRowEditor.h, строка 29 · prototype

```
bool SCompositeRowEditor::IsMoveRowUpEnabled() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025149)

<a id="sym-1025162"></a>

## SCompositeRowEditor::IsMoveRowDownEnabled

Source/Editor/DataTableEditor/Private/SCompositeRowEditor.h, строка 30 · prototype

```
bool SCompositeRowEditor::IsMoveRowDownEnabled() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025150)

<a id="sym-1025163"></a>

## SCompositeRowEditor::IsAddRowEnabled

Source/Editor/DataTableEditor/Private/SCompositeRowEditor.h, строка 31 · prototype

```
bool SCompositeRowEditor::IsAddRowEnabled() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025151)

<a id="sym-1025164"></a>

## SCompositeRowEditor::IsRemoveRowEnabled

Source/Editor/DataTableEditor/Private/SCompositeRowEditor.h, строка 32 · prototype

```
bool SCompositeRowEditor::IsRemoveRowEnabled() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025152)

<a id="sym-1025165"></a>

## SCompositeRowEditor::GetRenameVisibility

Source/Editor/DataTableEditor/Private/SCompositeRowEditor.h, строка 33 · prototype

```
EVisibility SCompositeRowEditor::GetRenameVisibility() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025153)

<a id="sym-1025166"></a>

## SDataTableListViewRow::Construct

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.cpp, строка 54 · function

```
void SDataTableListViewRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 54–71

```
56 Записывает в RowDataPtr значение InArgs._RowDataPtr
57 Записывает в CurrentName значение MakeShareable(new FName(RowDataPtr->RowId))
58 Записывает в DataTableEditor значение InArgs._DataTableEditor
59 Записывает в IsEditable значение InArgs._IsEditable
60 Вызывает SMultiColumnTableRow<FDataTableEditorRowListViewDataPtr>::Construct( FSuperRowType::FArguments() .Style(FAppStyle::Get(), "DataTableEditor.CellListViewRow") .OnDrop(this, &SDataTableListViewRow::OnRowDrop) .OnDragEnter(this, &SDataTableListViewRow::OnRowDragEnter) .OnDragLeave(this, &SDataTableListViewRow::OnRowDragLeave), InOwnerTableView )
69 Вызывает SetBorderImage(TAttribute<const FSlateBrush*>(this, &SDataTableListViewRow::GetBorder))
```

<a id="sym-1025167"></a>

## SDataTableListViewRow::OnMouseButtonUp

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.cpp, строка 73 · function

```
FReply SDataTableListViewRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 73–87

```
75 Если (IsEditable && MouseEvent.GetEffectingButton() == EKeys::RightMouseButton && RowDataPtr.IsValid() && DataTableEditor.IsValid())
77   Вызывает FDataTableEditorUtils::SelectRow(DataTableEditor.Pin()->GetDataTable(), RowDataPtr->RowId)
79   Объявляет — TSharedRef<SWidget> MenuWidget = MakeRowActionsMenu();
81   Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
82   Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, MenuWidget, MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect::ContextMenu)
83   Возвращает FReply::Handled()
86 Возвращает STableRow::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-1025168"></a>

## SDataTableListViewRow::OnRowDrop

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.cpp, строка 90 · function

```
FReply SDataTableListViewRow::OnRowDrop(const FDragDropEvent & DragDropEvent)
```

AST · строки 90–134

```
92 Записывает в bIsHoveredDragTarget значение false
94 Объявляет — TSharedPtr<FDataTableRowDragDropOp> DataTableDropOp = DragDropEvent.GetOperationAs< FDataTableRowDragDropOp >();
95 Объявляет — TSharedPtr<SDataTableListViewRow> RowPtr = nullptr;
96 Если (DataTableDropOp.IsValid() && DataTableDropOp->Row.IsValid())
98   Записывает в RowPtr значение DataTableDropOp->Row.Pin()
100 Если (!RowPtr.IsValid())
102   Возвращает FReply::Unhandled()
105 Объявляет — int32 JumpCount = (RowPtr->RowDataPtr)->RowNum - RowDataPtr->RowNum;
107 Если (!JumpCount)
109   Возвращает FReply::Handled()
112 Объявляет — FDataTableEditorUtils::ERowMoveDirection Direction = JumpCount > 0 ? FDataTableEditorUtils::ERowMoveDirection::Up : FDataTableEditorUtils::ERowMoveDirection::Down;
114 Если (FDataTableEditor* DataTableEditorPtr = DataTableEditor.Pin().Get())
116   Объявляет — UDataTable* SourceDataTable = const_cast<UDataTable*>(DataTableEditorPtr->GetDataTable());
118   Если (SourceDataTable)
120     Объявляет — FName& RowId = (RowPtr->RowDataPtr)->RowId;
122     Вызывает FDataTableEditorUtils::MoveRow(SourceDataTable, RowId, Direction, FMath::Abs<int32>(JumpCount))
124     Вызывает FDataTableEditorUtils::SelectRow(SourceDataTable, RowId)
126     Записывает в DataTableEditorPtr->SortMode значение EColumnSortMode::Ascending
127     Записывает в DataTableEditorPtr->SortByColumn значение FDataTableEditor::RowNumberColumnId
129     Возвращает FReply::Handled()
133 Возвращает FReply::Unhandled()
```

<a id="sym-1025169"></a>

## SDataTableListViewRow::OnKeyDown

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.cpp, строка 136 · function

```
FReply SDataTableListViewRow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 136–147

```
138 Объявляет — FKey Key = InKeyEvent.GetKey();
140 Если (Key == EKeys::Escape && InlineEditableText->HasKeyboardFocus())
143   Возвращает FReply::Handled().SetUserFocus(SharedThis(this), EFocusCause::Cleared)
146 Возвращает FReply::Unhandled()
```

<a id="sym-1025170"></a>

## SDataTableListViewRow::OnRowRenamed

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.cpp, строка 149 · function

```
void SDataTableListViewRow::OnRowRenamed(const FText & Text,ETextCommit::Type CommitType)
```

AST · строки 149–202

```
151 Объявляет — UDataTable* DataTable = Cast<UDataTable>(DataTableEditor.Pin()->GetEditingObject());
153 Если (!GetCurrentNameAsText().EqualTo(Text) && DataTable)
155   Если (FDataTableEditor* DataTableEditorPtr = DataTableEditor.Pin().Get())
158     Объявляет — const TArray<FName> RowNames = DataTable->GetRowNames();
160     Если (Text.IsEmptyOrWhitespace() || !FName::IsValidXName(Text.ToString(), INVALID_NAME_CHARACTERS))
163       Если ((CommitType == ETextCommit::OnEnter) || (CommitType == ETextCommit::OnUserMovedFocus))
166         Объявляет — const FText Message = FText::Format(LOCTEXT("InvalidRowName", "'{0}' is not a valid row name"), Text);
167         Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message)
169       Завершает вызов без значения
171     Объявляет — const FName NewName = DataTableUtils::MakeValidName(Text.ToString());
172     Если (NewName == NAME_None)
175       Объявляет — const FText Message = FText::Format(LOCTEXT("InvalidRowName", "'{0}' is not a valid row name"), Text);
176       Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message)
178       Завершает вызов без значения
180     Перебор — for (const FName& Name : RowNames)
182       Если (Name.IsValid() && (Name == NewName))
186         Объявляет — const FText Message = FText::Format(LOCTEXT("DuplicateRowName", "'{0}' is already used as a row name in this table"), Text);
187         Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message)
188         Завершает вызов без значения
193     Объявляет — const FName OldName = GetCurrentName();
194     Вызывает FDataTableEditorUtils::RenameRow(DataTable, OldName, NewName)
195     Вызывает FDataTableEditorUtils::SelectRow(DataTable, NewName)
197     Вызывает DataTableEditorPtr->SetDefaultSort()
199     Записывает в *CurrentName значение NewName
```

<a id="sym-1025171"></a>

## SDataTableListViewRow::GenerateWidgetForColumn

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.cpp, строка 204 · function

```
TSharedRef<SWidget> SDataTableListViewRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 204–210

```
206 Объявляет — TSharedPtr<FDataTableEditor> DataTableEditorPtr = DataTableEditor.Pin();
207 Возвращает (DataTableEditorPtr.IsValid()) ? MakeCellWidget(IndexInList, ColumnName) : SNullWidget::NullWidget
```

<a id="sym-1025172"></a>

## SDataTableListViewRow::MakeCellWidget

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.cpp, строка 212 · function

```
TSharedRef<SWidget> SDataTableListViewRow::MakeCellWidget(const int32 InRowIndex,const FName & InColumnId)
```

AST · строки 212–293

```
214 Объявляет — const FName RowDragDropColumnId("RowDragDrop");
216 Объявляет — int32 ColumnIndex = 0;
218 Объявляет — FDataTableEditor* DataTableEdit = DataTableEditor.Pin().Get();
219 Объявляет — TArray<FDataTableEditorColumnHeaderDataPtr>& AvailableColumns = DataTableEdit->AvailableColumns;
221 Если (InColumnId.IsEqual(RowDragDropColumnId))
223   Возвращает SNew(SDataTableRowHandle) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(5.0f, 1.0f) [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("VerticalBoxDragIndicatorShort")) ] ] .ParentRow(SharedThis(this))
237 Объявляет — const FName RowNumberColumnId("RowNumber");
239 Если (InColumnId.IsEqual(RowNumberColumnId))
241   Возвращает SNew(SBox) .Padding(FMargin(4, 2, 4, 2)) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "DataTableEditor.CellText") .Text(FText::FromString(FString::FromInt(RowDataPtr->RowNum))) .ColorAndOpacity(DataTableEdit, &FDataTableEditor::GetRowTextColor, RowDataPtr->RowId) .HighlightText(DataTableEdit, &FDataTableEditor::GetFilterText) ]
252 Объявляет — const FName RowNameColumnId("RowName");
254 Если (InColumnId.IsEqual(RowNameColumnId))
256   Возвращает SNew(SBox) .Padding(FMargin(4, 2, 4, 2)) [ SAssignNew(InlineEditableText, SInlineEditableTextBlock) .Text(RowDataPtr->DisplayName) .OnTextCommitted(this, &SDataTableListViewRow::OnRowRenamed) .HighlightText(DataTableEdit, &FDataTableEditor::GetFilterText) .ColorAndOpacity(DataTableEdit, &FDataTableEditor::GetRowTextColor, RowDataPtr->RowId) .IsReadOnly(!IsEditable) ]
268 Цикл — for (; ColumnIndex < AvailableColumns.Num(); ++ColumnIndex)
270   Объявляет — const FDataTableEditorColumnHeaderDataPtr& ColumnData = AvailableColumns[ColumnIndex];
271   Если (ColumnData->ColumnId == InColumnId)
273     Выходит из ближайшего цикла или switch — break;
278 Если (AvailableColumns.IsValidIndex(ColumnIndex) && RowDataPtr->CellData.IsValidIndex(ColumnIndex))
280   Возвращает SNew(SBox) .Padding(FMargin(4, 2, 4, 2)) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "DataTableEditor.CellText") .ColorAndOpacity(DataTableEdit, &FDataTableEditor::GetRowTextColor, RowDataPtr->RowId) .Text(DataTableEdit, &FDataTableEditor::GetCellText, RowDataPtr, ColumnIndex) .HighlightText(DataTableEdit, &FDataTableEditor::GetFilterText) .ToolTipText(DataTableEdit, &FDataTableEditor::GetCellToolTipText, RowDataPtr, ColumnIndex) ]
292 Возвращает SNullWidget::NullWidget
```

<a id="sym-1025173"></a>

## SDataTableListViewRow::GetCurrentName

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.cpp, строка 295 · function

```
FName SDataTableListViewRow::GetCurrentName() const
```

AST · строки 295–299

```
297 Возвращает CurrentName.IsValid() ? *CurrentName : NAME_None
```

<a id="sym-1025174"></a>

## SDataTableListViewRow::GetCurrentIndex

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.cpp, строка 301 · function

```
uint32 SDataTableListViewRow::GetCurrentIndex() const
```

AST · строки 301–304

```
303 Возвращает RowDataPtr.IsValid() ? RowDataPtr->RowNum : -1
```

<a id="sym-1025175"></a>

## SDataTableListViewRow::GetCellValues

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.cpp, строка 306 · function

```
const TArray<FText> & SDataTableListViewRow::GetCellValues() const
```

Границы Ctags с фрагментами · строки 306–310

```
308 Вызывает check(RowDataPtr)
309 Возвращает RowDataPtr->CellData
```

<a id="sym-1025176"></a>

## SDataTableListViewRow::OnMouseButtonDoubleClick

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.cpp, строка 312 · function

```
FReply SDataTableListViewRow::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 312–320

```
314 Если (InlineEditableText->IsHovered())
316   Вызывает InlineEditableText->EnterEditingMode()
319 Возвращает FReply::Handled()
```

<a id="sym-1025177"></a>

## SDataTableListViewRow::SetRowForRename

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.cpp, строка 322 · function

```
void SDataTableListViewRow::SetRowForRename()
```

Передаёт управление InlineEditableText->EnterEditingMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 322–325

```
324 Вызывает InlineEditableText->EnterEditingMode()
```

<a id="sym-1025178"></a>

## SDataTableListViewRow::GetRowDataPtr

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.cpp, строка 327 · function

```
const FDataTableEditorRowListViewDataPtr & SDataTableListViewRow::GetRowDataPtr() const
```

Границы Ctags · строки 327–330

```
329 Возвращает RowDataPtr
```

<a id="sym-1025179"></a>

## SDataTableListViewRow::GetCurrentNameAsText

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.cpp, строка 332 · function

```
FText SDataTableListViewRow::GetCurrentNameAsText() const
```

AST · строки 332–335

```
334 Возвращает FText::FromName(GetCurrentName())
```

<a id="sym-1025180"></a>

## SDataTableRowHandle::Construct

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.cpp, строка 337 · function

```
void SDataTableRowHandle::Construct(const FArguments & InArgs)
```

AST · строки 337–345

```
339 Записывает в ParentRow значение InArgs._ParentRow
341 Операция — ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-1025181"></a>

## SDataTableRowHandle::OnDragDetected

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.cpp, строка 347 · function

```
FReply SDataTableRowHandle::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 347–360

```
349 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
351   Объявляет — TSharedPtr<FDragDropOperation> DragDropOp = CreateDragDropOperation(ParentRow.Pin());
352   Если (DragDropOp.IsValid())
354     Возвращает FReply::Handled().BeginDragDrop(DragDropOp.ToSharedRef())
358 Возвращает FReply::Unhandled()
```

<a id="sym-1025182"></a>

## SDataTableRowHandle::CreateDragDropOperation

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.cpp, строка 362 · function

```
TSharedPtr<FDataTableRowDragDropOp> SDataTableRowHandle::CreateDragDropOperation(TSharedPtr<SDataTableListViewRow> InRow)
```

AST · строки 362–367

```
364 Объявляет — TSharedPtr<FDataTableRowDragDropOp> Operation = MakeShareable(new FDataTableRowDragDropOp(InRow));
366 Возвращает Operation
```

<a id="sym-1025183"></a>

## SDataTableListViewRow::SetIsDragDrop

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.cpp, строка 369 · function

```
void SDataTableListViewRow::SetIsDragDrop(bool bInIsDragDrop)
```

Выполняет присваивание bIsDragDropObject из bInIsDragDrop. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 369–372

```
371 Записывает в bIsDragDropObject значение bInIsDragDrop
```

<a id="sym-1025184"></a>

## SDataTableListViewRow::OnRowDragEnter

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.cpp, строка 375 · function

```
void SDataTableListViewRow::OnRowDragEnter(const FDragDropEvent & DragDropEvent)
```

Выполняет присваивание bIsHoveredDragTarget из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 375–378

```
377 Записывает в bIsHoveredDragTarget значение true
```

<a id="sym-1025185"></a>

## SDataTableListViewRow::OnRowDragLeave

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.cpp, строка 380 · function

```
void SDataTableListViewRow::OnRowDragLeave(const FDragDropEvent & DragDropEvent)
```

Выполняет присваивание bIsHoveredDragTarget из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 380–383

```
382 Записывает в bIsHoveredDragTarget значение false
```

<a id="sym-1025186"></a>

## SDataTableListViewRow::GetBorder

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.cpp, строка 386 · function

```
const FSlateBrush * SDataTableListViewRow::GetBorder() const
```

AST · строки 386–400

```
388 Если (bIsDragDropObject)
390   Возвращает FAppStyle::GetBrush("DataTableEditor.DragDropObject")
392 Иначе
392   Если (bIsHoveredDragTarget)
394     Возвращает FAppStyle::GetBrush("DataTableEditor.DragDropHoveredTarget")
396   Иначе
398     Возвращает STableRow::GetBorder()
```

<a id="sym-1025187"></a>

## SDataTableListViewRow::MakeRowActionsMenu

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.cpp, строка 403 · function

```
TSharedRef<SWidget> SDataTableListViewRow::MakeRowActionsMenu()
```

AST · строки 403–560

```
405 Объявляет — static const FName MenuName = "DataTableEditor.RowContextMenu";
407 Если (!UToolMenus::Get()->IsMenuRegistered(MenuName))
409   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(MenuName);
410   Вызывает Menu->AddDynamicSection("DefaultRowActions", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { // Validate context. UDataTableRowMenuContext* Ctx = InMenu->FindContext<UDataTableRowMenuContext>(); if (!Ctx || !Ctx->Toolkit.IsValid() || !Ctx->RowDataPtr) { return; } // Get data table editor. TWeakPtr<FDataTableEditor> WeakEditor = StaticCastWeakPtr<FDataTableEditor>(Ctx->Toolkit); const FName RowId = Ctx->RowDataPtr->RowId; // Insert actions FToolMenuSection& InsertSection = InMenu->FindOrAddSection("InsertActions"); auto MakeInsertAction = [WeakEditor, RowId](ERowInsertionPosition InsertPos) -> FUIAction { return FUIAction(FExecuteAction::CreateLambda([WeakEditor, RowId, InsertPos]() { TSharedPtr<FDataTableEditor> Editor = WeakEditor.Pin(); if (!Editor.IsValid()) { return; } UDataTable* Table = Cast<UDataTable>(Editor->GetEditingObject()); if (!Table) { return; } FName NewName = DataTableUtils::MakeValidName(TEXT("NewRow")); while (Table->GetRowMap().Contains(NewName)) { NewName.SetNumber(NewName.GetNumber() + 1); } if (InsertPos == ERowInsertionPosition::Bottom) { FDataTableEditorUtils::AddRow(Table, NewName); } else { FDataTableEditorUtils::AddRowAboveOrBelowSelection(Table, RowId, NewName, InsertPos); } FDataTableEditorUtils::SelectRow(Table, NewName); Editor->SetDefaultSort(); })); }; InsertSection.AddMenuEntry("InsertNewRow", LOCTEXT("DataTableRowMenuActions_InsertNewRow", "Insert New Row"), LOCTEXT("DataTableRowMenuActions_InsertNewRowTooltip", "Insert a new row"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "DataTableEditor.Add"), MakeInsertAction(ERowInsertionPosition::Bottom) ); InsertSection.AddMenuEntry("InsertNewRowAbove", LOCTEXT("DataTableRowMenuActions_InsertNewRowAbove", "Insert New Row Above"), LOCTEXT("DataTableRowMenuActions_InsertNewRowAboveTooltip", "Insert a new Row above the current selection"), FSlateIcon(), MakeInsertAction(ERowInsertionPosition::Above) ); InsertSection.AddMenuEntry("InsertNewRowBelow", LOCTEXT("DataTableRowMenuActions_InsertNewRowBelow", "Insert New Row Below"), LOCTEXT("DataTableRowMenuActions_InsertNewRowBelowTooltip", "Insert a new Row below the current selection"), FSlateIcon(), MakeInsertAction(ERowInsertionPosition::Below) ); // Edit actions — actions are resolved from the command list appended to the context FToolMenuSection& EditSection = InMenu->FindOrAddSection("EditActions"); EditSection.AddEntry(FToolMenuEntry::InitMenuEntry(FGenericCommands::Get().Copy)); EditSection.AddEntry(FToolMenuEntry::InitMenuEntry(FGenericCommands::Get().Paste)); EditSection.AddEntry(FToolMenuEntry::InitMenuEntry(FGenericCommands::Get().Duplicate)); EditSection.AddEntry(FToolMenuEntry::InitMenuEntry(FGenericCommands::Get().Rename)); EditSection.AddEntry(FToolMenuEntry::InitMenuEntry(FGenericCommands::Get().Delete)); // Move actions FToolMenuSection& MoveSection = InMenu->FindOrAddSection("MoveActions"); MoveSection.AddSeparator("MoveActionsSeparator"); MoveSection.AddMenuEntry("MoveRowToTop", LOCTEXT("DataTableRowMenuActions_MoveToTopAction", "Move Row to Top"), LOCTEXT("DataTableRowMenuActions_MoveToTopActionTooltip", "Move selected Row to the top"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Symbols.DoubleUpArrow"), FUIAction(FExecuteAction::CreateLambda([WeakEditor]() { if (TSharedPtr<FDataTableEditor> Editor = WeakEditor.Pin()) { Editor->OnMoveToExtentClicked(FDataTableEditorUtils::ERowMoveDirection::Up); } })) ); MoveSection.AddMenuEntry("MoveRowToBottom", LOCTEXT("DataTableRowMenuActions_MoveToBottom", "Move Row To Bottom"), LOCTEXT("DataTableRowMenuActions_MoveToBottomTooltip", "Move selected Row to the bottom"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Symbols.DoubleDownArrow"), FUIAction(FExecuteAction::CreateLambda([WeakEditor]() { if (TSharedPtr<FDataTableEditor> Editor = WeakEditor.Pin()) { Editor->OnMoveToExtentClicked(FDataTableEditorUtils::ERowMoveDirection::Down); } })) ); // Reference actions FToolMenuSection& RefSection = InMenu->FindOrAddSection("ReferenceActions"); RefSection.AddSeparator("ReferenceActionsSeparator"); RefSection.AddMenuEntry("FindRowReferences", NSLOCTEXT("FDataTableRowUtils", "FDataTableRowUtils_SearchForReferences", "Find Row References"), NSLOCTEXT("FDataTableRowUtils", "FDataTableRowUtils_SearchForReferencesTooltip", "Find assets that reference this Row"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([WeakEditor, RowId]() { TSharedPtr<FDataTableEditor> Editor = WeakEditor.Pin(); if (!Editor.IsValid()) { return; } UDataTable* Table = Cast<UDataTable>(Editor->GetEditingObject()); if (!Table) { return; } TArray<FAssetIdentifier> AssetIdentifiers; AssetIdentifiers.Add(FAssetIdentifier(Table, RowId)); FEditorDelegates::OnOpenReferenceViewer.Broadcast(AssetIdentifiers, FReferenceViewerParams()); }), FCanExecuteAction::CreateLambda([]() { return FEditorDelegates::OnOpenReferenceViewer.IsBound(); }) ) ); }))
552 Объявляет — UDataTableRowMenuContext* RowContext = NewObject<UDataTableRowMenuContext>();
553 Записывает в RowContext->Toolkit значение DataTableEditor
554 Записывает в RowContext->RowDataPtr значение RowDataPtr
556 Объявляет — FToolMenuContext MenuContext(DataTableEditor.Pin()->GetToolkitCommands());
557 Вызывает MenuContext.AddObject(RowContext)
559 Возвращает UToolMenus::Get()->GenerateWidget(MenuName, MenuContext)
```

<a id="sym-1025188"></a>

## SDataTableListViewRow::MakeRowActionsMenu::__anon0653b7120102

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.cpp, строка 411 · function

```
SDataTableListViewRow::MakeRowActionsMenu::__anon0653b7120102(UToolMenu* InMenu)
```

Лямбда AST · строки 411–549

```
410 Захват лямбды — []
413 Объявляет — UDataTableRowMenuContext* Ctx = InMenu->FindContext<UDataTableRowMenuContext>();
414 Если (!Ctx || !Ctx->Toolkit.IsValid() || !Ctx->RowDataPtr)
416   Завершает вызов без значения
420 Объявляет — TWeakPtr<FDataTableEditor> WeakEditor = StaticCastWeakPtr<FDataTableEditor>(Ctx->Toolkit);
421 Объявляет — const FName RowId = Ctx->RowDataPtr->RowId;
424 Объявляет — FToolMenuSection& InsertSection = InMenu->FindOrAddSection("InsertActions");
426 Объявляет — auto MakeInsertAction = [WeakEditor, RowId](ERowInsertionPosition InsertPos) -> FUIAction { return FUIAction(FExecuteAction::CreateLambda([WeakEditor, RowId, InsertPos]() { TSharedPtr<FDataTableEditor> Editor = WeakEditor.Pin(); if (!Editor.IsValid()) { return; } UDataTable* Table = Cast<UDataTable>(Editor->GetEditingObject()); if (!Table) { return; } FName NewName = DataTableUtils::MakeValidName(TEXT("NewRow")); while (Table->GetRowMap().Contains(NewName)) { NewName.SetNumber(NewName.GetNumber() + 1); } if (InsertPos == ERowInsertionPosition::Bottom) { FDataTableEditorUtils::AddRow(Table, NewName); } else { FDataTableEditorUtils::AddRowAboveOrBelowSelection(Table, RowId, NewName, InsertPos); } FDataTableEditorUtils::SelectRow(Table, NewName); Editor->SetDefaultSort(); })); };
462 Вызывает InsertSection.AddMenuEntry("InsertNewRow", LOCTEXT("DataTableRowMenuActions_InsertNewRow", "Insert New Row"), LOCTEXT("DataTableRowMenuActions_InsertNewRowTooltip", "Insert a new row"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "DataTableEditor.Add"), MakeInsertAction(ERowInsertionPosition::Bottom) )
468 Вызывает InsertSection.AddMenuEntry("InsertNewRowAbove", LOCTEXT("DataTableRowMenuActions_InsertNewRowAbove", "Insert New Row Above"), LOCTEXT("DataTableRowMenuActions_InsertNewRowAboveTooltip", "Insert a new Row above the current selection"), FSlateIcon(), MakeInsertAction(ERowInsertionPosition::Above) )
474 Вызывает InsertSection.AddMenuEntry("InsertNewRowBelow", LOCTEXT("DataTableRowMenuActions_InsertNewRowBelow", "Insert New Row Below"), LOCTEXT("DataTableRowMenuActions_InsertNewRowBelowTooltip", "Insert a new Row below the current selection"), FSlateIcon(), MakeInsertAction(ERowInsertionPosition::Below) )
482 Объявляет — FToolMenuSection& EditSection = InMenu->FindOrAddSection("EditActions");
483 Вызывает EditSection.AddEntry(FToolMenuEntry::InitMenuEntry(FGenericCommands::Get().Copy))
484 Вызывает EditSection.AddEntry(FToolMenuEntry::InitMenuEntry(FGenericCommands::Get().Paste))
485 Вызывает EditSection.AddEntry(FToolMenuEntry::InitMenuEntry(FGenericCommands::Get().Duplicate))
486 Вызывает EditSection.AddEntry(FToolMenuEntry::InitMenuEntry(FGenericCommands::Get().Rename))
487 Вызывает EditSection.AddEntry(FToolMenuEntry::InitMenuEntry(FGenericCommands::Get().Delete))
490 Объявляет — FToolMenuSection& MoveSection = InMenu->FindOrAddSection("MoveActions");
491 Вызывает MoveSection.AddSeparator("MoveActionsSeparator")
492 Вызывает MoveSection.AddMenuEntry("MoveRowToTop", LOCTEXT("DataTableRowMenuActions_MoveToTopAction", "Move Row to Top"), LOCTEXT("DataTableRowMenuActions_MoveToTopActionTooltip", "Move selected Row to the top"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Symbols.DoubleUpArrow"), FUIAction(FExecuteAction::CreateLambda([WeakEditor]() { if (TSharedPtr<FDataTableEditor> Editor = WeakEditor.Pin()) { Editor->OnMoveToExtentClicked(FDataTableEditorUtils::ERowMoveDirection::Up); } })) )
504 Вызывает MoveSection.AddMenuEntry("MoveRowToBottom", LOCTEXT("DataTableRowMenuActions_MoveToBottom", "Move Row To Bottom"), LOCTEXT("DataTableRowMenuActions_MoveToBottomTooltip", "Move selected Row to the bottom"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Symbols.DoubleDownArrow"), FUIAction(FExecuteAction::CreateLambda([WeakEditor]() { if (TSharedPtr<FDataTableEditor> Editor = WeakEditor.Pin()) { Editor->OnMoveToExtentClicked(FDataTableEditorUtils::ERowMoveDirection::Down); } })) )
518 Объявляет — FToolMenuSection& RefSection = InMenu->FindOrAddSection("ReferenceActions");
519 Вызывает RefSection.AddSeparator("ReferenceActionsSeparator")
520 Вызывает RefSection.AddMenuEntry("FindRowReferences", NSLOCTEXT("FDataTableRowUtils", "FDataTableRowUtils_SearchForReferences", "Find Row References"), NSLOCTEXT("FDataTableRowUtils", "FDataTableRowUtils_SearchForReferencesTooltip", "Find assets that reference this Row"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([WeakEditor, RowId]() { TSharedPtr<FDataTableEditor> Editor = WeakEditor.Pin(); if (!Editor.IsValid()) { return; } UDataTable* Table = Cast<UDataTable>(Editor->GetEditingObject()); if (!Table) { return; } TArray<FAssetIdentifier> AssetIdentifiers; AssetIdentifiers.Add(FAssetIdentifier(Table, RowId)); FEditorDelegates::OnOpenReferenceViewer.Broadcast(AssetIdentifiers, FReferenceViewerParams()); }), FCanExecuteAction::CreateLambda([]() { return FEditorDelegates::OnOpenReferenceViewer.IsBound(); }) ) )
```

<a id="sym-1025189"></a>

## SDataTableListViewRow::MakeRowActionsMenu::__anon0653b7120102::__anon0653b7120202

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.cpp, строка 427 · function

```
FUIAction SDataTableListViewRow::MakeRowActionsMenu::__anon0653b7120102::__anon0653b7120202(ERowInsertionPosition InsertPos)
```

Лямбда AST · строки 427–460

```
426 Захват лямбды — [WeakEditor, RowId]
428 Возвращает FUIAction(FExecuteAction::CreateLambda([WeakEditor, RowId, InsertPos]() { TSharedPtr<FDataTableEditor> Editor = WeakEditor.Pin(); if (!Editor.IsValid()) { return; } UDataTable* Table = Cast<UDataTable>(Editor->GetEditingObject()); if (!Table) { return; } FName NewName = DataTableUtils::MakeValidName(TEXT("NewRow")); while (Table->GetRowMap().Contains(NewName)) { NewName.SetNumber(NewName.GetNumber() + 1); } if (InsertPos == ERowInsertionPosition::Bottom) { FDataTableEditorUtils::AddRow(Table, NewName); } else { FDataTableEditorUtils::AddRowAboveOrBelowSelection(Table, RowId, NewName, InsertPos); } FDataTableEditorUtils::SelectRow(Table, NewName); Editor->SetDefaultSort(); }))
```

<a id="sym-1025190"></a>

## SDataTableListViewRow::MakeRowActionsMenu::__anon0653b7120102::__anon0653b7120202::__anon0653b7120302

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.cpp, строка 429 · function

```
SDataTableListViewRow::MakeRowActionsMenu::__anon0653b7120102::__anon0653b7120202::__anon0653b7120302()
```

Лямбда AST · строки 429–459

```
428 Захват лямбды — [WeakEditor, RowId, InsertPos]
430 Объявляет — TSharedPtr<FDataTableEditor> Editor = WeakEditor.Pin();
431 Если (!Editor.IsValid())
433   Завершает вызов без значения
436 Объявляет — UDataTable* Table = Cast<UDataTable>(Editor->GetEditingObject());
437 Если (!Table)
439   Завершает вызов без значения
442 Объявляет — FName NewName = DataTableUtils::MakeValidName(TEXT("NewRow"));
443 Цикл с условием — while (Table->GetRowMap().Contains(NewName))
445   Вызывает NewName.SetNumber(NewName.GetNumber() + 1)
448 Если (InsertPos == ERowInsertionPosition::Bottom)
450   Вызывает FDataTableEditorUtils::AddRow(Table, NewName)
452 Иначе
454   Вызывает FDataTableEditorUtils::AddRowAboveOrBelowSelection(Table, RowId, NewName, InsertPos)
457 Вызывает FDataTableEditorUtils::SelectRow(Table, NewName)
458 Вызывает Editor->SetDefaultSort()
```

<a id="sym-1025191"></a>

## SDataTableListViewRow::MakeRowActionsMenu::__anon0653b7120102::__anon0653b7120402

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.cpp, строка 497 · function

```
SDataTableListViewRow::MakeRowActionsMenu::__anon0653b7120102::__anon0653b7120402()
```

Лямбда AST · строки 497–502

```
496 Захват лямбды — [WeakEditor]
498 Если (TSharedPtr<FDataTableEditor> Editor = WeakEditor.Pin())
500   Вызывает Editor->OnMoveToExtentClicked(FDataTableEditorUtils::ERowMoveDirection::Up)
```

<a id="sym-1025192"></a>

## SDataTableListViewRow::MakeRowActionsMenu::__anon0653b7120102::__anon0653b7120502

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.cpp, строка 509 · function

```
SDataTableListViewRow::MakeRowActionsMenu::__anon0653b7120102::__anon0653b7120502()
```

Лямбда AST · строки 509–514

```
508 Захват лямбды — [WeakEditor]
510 Если (TSharedPtr<FDataTableEditor> Editor = WeakEditor.Pin())
512   Вызывает Editor->OnMoveToExtentClicked(FDataTableEditorUtils::ERowMoveDirection::Down)
```

<a id="sym-1025193"></a>

## SDataTableListViewRow::MakeRowActionsMenu::__anon0653b7120102::__anon0653b7120602

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.cpp, строка 526 · function

```
SDataTableListViewRow::MakeRowActionsMenu::__anon0653b7120102::__anon0653b7120602()
```

Лямбда AST · строки 526–542

```
525 Захват лямбды — [WeakEditor, RowId]
527 Объявляет — TSharedPtr<FDataTableEditor> Editor = WeakEditor.Pin();
528 Если (!Editor.IsValid())
530   Завершает вызов без значения
533 Объявляет — UDataTable* Table = Cast<UDataTable>(Editor->GetEditingObject());
534 Если (!Table)
536   Завершает вызов без значения
539 Объявляет — TArray<FAssetIdentifier> AssetIdentifiers;
540 Вызывает AssetIdentifiers.Add(FAssetIdentifier(Table, RowId))
541 Вызывает FEditorDelegates::OnOpenReferenceViewer.Broadcast(AssetIdentifiers, FReferenceViewerParams())
```

<a id="sym-1025194"></a>

## SDataTableListViewRow::MakeRowActionsMenu::__anon0653b7120102::__anon0653b7120702

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.cpp, строка 544 · function

```
SDataTableListViewRow::MakeRowActionsMenu::__anon0653b7120102::__anon0653b7120702()
```

Лямбда AST · строки 544–546

```
543 Захват лямбды — []
545 Возвращает FEditorDelegates::OnOpenReferenceViewer.IsBound()
```

<a id="sym-1025195"></a>

## FDataTableRowDragDropOp::FDataTableRowDragDropOp

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.cpp, строка 562 · function

```
FDataTableRowDragDropOp::FDataTableRowDragDropOp(TSharedPtr<SDataTableListViewRow> InRow)
```

AST · строки 562–589

```
564 Записывает в Row значение InRow
566 Объявляет — TSharedPtr<SDataTableListViewRow> RowPtr = nullptr;
567 Если (Row.IsValid())
569   Записывает в RowPtr значение Row.Pin()
570   Вызывает RowPtr->SetIsDragDrop(true)
572   Записывает в DecoratorWidget значение SNew(SBorder) .Padding(8.f) .BorderImage(FAppStyle::GetBrush("Graph.ConnectorFeedback.Border")) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::Format(NSLOCTEXT("DataTableDragDrop", "PlaceRowHere", "Place Row {0} Here"), FText::AsNumber(InRow->GetCurrentIndex()))) ] ]
587   Вызывает Construct()
```

<a id="sym-1025196"></a>

## FDataTableRowDragDropOp::OnDrop

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.cpp, строка 591 · function

```
void FDataTableRowDragDropOp::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

AST · строки 591–601

```
593 Вызывает FDecoratedDragDropOp::OnDrop(bDropWasHandled, MouseEvent)
595 Объявляет — TSharedPtr<SDataTableListViewRow> RowPtr = nullptr;
596 Если (Row.IsValid())
598   Записывает в RowPtr значение Row.Pin()
599   Вызывает RowPtr->SetIsDragDrop(false)
```

<a id="sym-1025197"></a>

## SDataTableRowHandle::SLATE_BEGIN_ARGS

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.h, строка 38 · function

```
SDataTableRowHandle::SLATE_BEGIN_ARGS(SDataTableRowHandle)
```

AST · строки 38–39

```
39 Пустое тело функции.
```

<a id="sym-1025198"></a>

## SDataTableRowHandle::SLATE_DEFAULT_SLOT

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.h, строка 40 · prototype

```
SDataTableRowHandle::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-1025199"></a>

## SDataTableRowHandle::OnMouseButtonDown

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.h, строка 46 · function

```
FReply SDataTableRowHandle::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 46–49

```
48 Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
```

<a id="sym-1025200"></a>

## SDataTableRowHandle::OnDragDetected

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.h, строка 52 · prototype

```
FReply SDataTableRowHandle::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025181)

<a id="sym-1025201"></a>

## SDataTableRowHandle::CreateDragDropOperation

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.h, строка 53 · prototype

```
TSharedPtr<class FDataTableRowDragDropOp> SDataTableRowHandle::CreateDragDropOperation(TSharedPtr<SDataTableListViewRow> InRow)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025182)

<a id="sym-1025202"></a>

## SDataTableListViewRow::SLATE_BEGIN_ARGS

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.h, строка 67 · function

```
SDataTableListViewRow::SLATE_BEGIN_ARGS(SDataTableListViewRow)
```

AST · строки 67–70

```
68 Инициализирует — : _IsEditable(true)
69 Пустое тело функции.
```

<a id="sym-1025203"></a>

## SDataTableListViewRow::SLATE_ARGUMENT

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.h, строка 72 · prototype

```
SDataTableListViewRow::SLATE_ARGUMENT(TSharedPtr<FDataTableEditor>,DataTableEditor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The owning object. This allows us access to the actual data table being edited as well as some other API functions.
```

<a id="sym-1025204"></a>

## SDataTableListViewRow::OnMouseButtonUp

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.h, строка 80 · prototype

```
FReply SDataTableListViewRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025167)

<a id="sym-1025205"></a>

## SDataTableListViewRow::OnRowRenamed

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.h, строка 82 · prototype

```
void SDataTableListViewRow::OnRowRenamed(const FText & Text,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025170)

<a id="sym-1025206"></a>

## SDataTableListViewRow::OnKeyDown

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.h, строка 84 · prototype

```
FReply SDataTableListViewRow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025169)

<a id="sym-1025207"></a>

## SDataTableListViewRow::GenerateWidgetForColumn

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.h, строка 86 · prototype

```
TSharedRef<SWidget> SDataTableListViewRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025171)

<a id="sym-1025208"></a>

## SDataTableListViewRow::GetCurrentNameAsText

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.h, строка 88 · prototype

```
FText SDataTableListViewRow::GetCurrentNameAsText() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025179)

<a id="sym-1025209"></a>

## SDataTableListViewRow::GetCurrentName

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.h, строка 89 · prototype

```
FName SDataTableListViewRow::GetCurrentName() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025173)

<a id="sym-1025210"></a>

## SDataTableListViewRow::GetCurrentIndex

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.h, строка 90 · prototype

```
uint32 SDataTableListViewRow::GetCurrentIndex() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025174)

<a id="sym-1025211"></a>

## SDataTableListViewRow::GetCellValues

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.h, строка 92 · prototype

```
const TArray<FText> & SDataTableListViewRow::GetCellValues() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025175)

<a id="sym-1025212"></a>

## SDataTableListViewRow::OnMouseButtonDoubleClick

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.h, строка 94 · prototype

```
FReply SDataTableListViewRow::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025176)

<a id="sym-1025213"></a>

## SDataTableListViewRow::SetRowForRename

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.h, строка 96 · prototype

```
void SDataTableListViewRow::SetRowForRename()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025177)

<a id="sym-1025214"></a>

## SDataTableListViewRow::SetIsDragDrop

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.h, строка 98 · prototype

```
void SDataTableListViewRow::SetIsDragDrop(bool bInIsDragDrop)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025183)

<a id="sym-1025215"></a>

## SDataTableListViewRow::GetRowDataPtr

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.h, строка 100 · prototype

```
const FDataTableEditorRowListViewDataPtr & SDataTableListViewRow::GetRowDataPtr() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025178)

<a id="sym-1025216"></a>

## SDataTableListViewRow::OnRowDrop

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.h, строка 104 · prototype

```
FReply SDataTableListViewRow::OnRowDrop(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025168)

<a id="sym-1025217"></a>

## SDataTableListViewRow::MakeCellWidget

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.h, строка 106 · prototype

```
TSharedRef<SWidget> SDataTableListViewRow::MakeCellWidget(const int32 InRowIndex,const FName & InColumnId)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025172)

<a id="sym-1025218"></a>

## SDataTableListViewRow::OnRowDragEnter

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.h, строка 108 · prototype

```
void SDataTableListViewRow::OnRowDragEnter(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025184)

<a id="sym-1025219"></a>

## SDataTableListViewRow::OnRowDragLeave

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.h, строка 109 · prototype

```
void SDataTableListViewRow::OnRowDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025185)

<a id="sym-1025220"></a>

## SDataTableListViewRow::GetBorder

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.h, строка 111 · prototype

```
const FSlateBrush * SDataTableListViewRow::GetBorder() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025186)

<a id="sym-1025221"></a>

## SDataTableListViewRow::MakeRowActionsMenu

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.h, строка 113 · prototype

```
TSharedRef<SWidget> SDataTableListViewRow::MakeRowActionsMenu()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025187)

<a id="sym-1025222"></a>

## FDataTableRowDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.h, строка 130 · prototype

```
FDataTableRowDragDropOp::DRAG_DROP_OPERATOR_TYPE(FDataTableRowDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1025223"></a>

## FDataTableRowDragDropOp::OnDrop

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.h, строка 134 · prototype

```
void FDataTableRowDragDropOp::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025196)

<a id="sym-1025224"></a>

## FDataTableRowDragDropOp::GetDefaultDecorator

Source/Editor/DataTableEditor/Private/SDataTableListViewRow.h, строка 138 · function

```
TSharedPtr<SWidget> FDataTableRowDragDropOp::GetDefaultDecorator() const
```

AST · строки 138–141

```
140 Возвращает DecoratorWidget
```

<a id="sym-1025225"></a>

## FStructFromDataTable::FStructFromDataTable

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 50 · function

```
FStructFromDataTable::FStructFromDataTable(UDataTable * InDataTable,FName InRowName)
```

AST · строки 50–54

```
51 Инициализирует — : FStructOnScope() , DataTable(InDataTable) , RowName(InRowName)
54 Пустое тело функции.
```

<a id="sym-1025226"></a>

## FStructFromDataTable::GetStructMemory

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 56 · function

```
uint8 * FStructFromDataTable::GetStructMemory()
```

AST · строки 56–59

```
58 Возвращает (DataTable.IsValid() && !RowName.IsNone()) ? DataTable->FindRowUnchecked(RowName) : nullptr
```

<a id="sym-1025227"></a>

## FStructFromDataTable::GetStructMemory

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 61 · function

```
const uint8 * FStructFromDataTable::GetStructMemory() const
```

AST · строки 61–64

```
63 Возвращает (DataTable.IsValid() && !RowName.IsNone()) ? DataTable->FindRowUnchecked(RowName) : nullptr
```

<a id="sym-1025228"></a>

## FStructFromDataTable::GetStruct

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 66 · function

```
const UScriptStruct * FStructFromDataTable::GetStruct() const
```

AST · строки 66–69

```
68 Возвращает DataTable.IsValid() ? DataTable->GetRowStruct() : nullptr
```

<a id="sym-1025229"></a>

## FStructFromDataTable::GetPackage

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 71 · function

```
UPackage * FStructFromDataTable::GetPackage() const
```

AST · строки 71–74

```
73 Возвращает DataTable.IsValid() ? DataTable->GetOutermost() : nullptr
```

<a id="sym-1025230"></a>

## FStructFromDataTable::SetPackage

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 76 · function

```
void FStructFromDataTable::SetPackage(UPackage * InPackage)
```

AST · строки 76–78

```
77 Пустое тело функции.
```

<a id="sym-1025231"></a>

## FStructFromDataTable::IsValid

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 80 · function

```
bool FStructFromDataTable::IsValid() const
```

AST · строки 80–86

```
82 Возвращает !RowName.IsNone() && DataTable.IsValid() && DataTable->GetRowStruct() && DataTable->FindRowUnchecked(RowName)
```

<a id="sym-1025232"></a>

## FStructFromDataTable::Destroy

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 88 · function

```
void FStructFromDataTable::Destroy()
```

AST · строки 88–92

```
90 Записывает в DataTable значение nullptr
91 Записывает в RowName значение NAME_None
```

<a id="sym-1025233"></a>

## FStructFromDataTable::GetRowName

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 94 · function

```
FName FStructFromDataTable::GetRowName() const
```

AST · строки 94–97

```
96 Возвращает RowName
```

<a id="sym-1025234"></a>

## SRowEditor::SRowEditor

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 100 · function

```
SRowEditor::SRowEditor()
```

AST · строки 100–103

```
101 Инициализирует — : SCompoundWidget()
102 Пустое тело функции.
```

<a id="sym-1025235"></a>

## SRowEditor::~SRowEditor

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 105 · function

```
SRowEditor::~SRowEditor()
```

AST · строки 105–107

```
106 Пустое тело функции.
```

<a id="sym-1025236"></a>

## SRowEditor::NotifyPreChange

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 109 · function

```
void SRowEditor::NotifyPreChange(FProperty * PropertyAboutToChange)
```

AST · строки 109–115

```
111 Вызывает check(DataTable.IsValid())
112 Вызывает DataTable->Modify()
114 Вызывает FDataTableEditorUtils::BroadcastPreChange(DataTable.Get(), FDataTableEditorUtils::EDataTableChangeInfo::RowData)
```

<a id="sym-1025237"></a>

## SRowEditor::NotifyPostChange

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 117 · function

```
void SRowEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 117–131

```
119 Вызывает check(DataTable.IsValid())
121 Объявляет — FName RowName = NAME_None;
122 Если (SelectedName.IsValid())
124   Записывает в RowName значение *SelectedName.Get()
127 Вызывает DataTable->HandleDataTableChanged(RowName)
128 Вызывает DataTable->MarkPackageDirty()
130 Вызывает FDataTableEditorUtils::BroadcastPostChange(DataTable.Get(), FDataTableEditorUtils::EDataTableChangeInfo::RowData)
```

<a id="sym-1025238"></a>

## SRowEditor::PreChange

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 133 · function

```
void SRowEditor::PreChange(const class UUserDefinedStruct * Struct,FStructureEditorUtils::EStructureEditorChangeInfo Info)
```

AST · строки 133–139

```
135 Если (Struct && (GetScriptStruct() == Struct))
137   Вызывает CleanBeforeChange()
```

<a id="sym-1025239"></a>

## SRowEditor::PostChange

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 141 · function

```
void SRowEditor::PostChange(const class UUserDefinedStruct * Struct,FStructureEditorUtils::EStructureEditorChangeInfo Info)
```

AST · строки 141–148

```
143 Если (Struct && (GetScriptStruct() == Struct))
145   Вызывает RefreshNameList()
146   Вызывает Restore()
```

<a id="sym-1025240"></a>

## SRowEditor::PreChange

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 150 · function

```
void SRowEditor::PreChange(const UDataTable * Changed,FDataTableEditorUtils::EDataTableChangeInfo Info)
```

AST · строки 150–156

```
152 Если ((Changed == DataTable.Get()) && (FDataTableEditorUtils::EDataTableChangeInfo::RowList == Info))
154   Вызывает CleanBeforeChange()
```

<a id="sym-1025241"></a>

## SRowEditor::PostChange

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 158 · function

```
void SRowEditor::PostChange(const UDataTable * Changed,FDataTableEditorUtils::EDataTableChangeInfo Info)
```

AST · строки 158–165

```
160 Если ((Changed == DataTable.Get()) && (FDataTableEditorUtils::EDataTableChangeInfo::RowList == Info))
162   Вызывает RefreshNameList()
163   Вызывает Restore()
```

<a id="sym-1025242"></a>

## SRowEditor::CleanBeforeChange

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 167 · function

```
void SRowEditor::CleanBeforeChange()
```

AST · строки 167–178

```
169 Если (StructureDetailsView.IsValid())
171   Вызывает StructureDetailsView->SetStructureData(NULL)
173 Если (CurrentRow.IsValid())
175   Вызывает CurrentRow->Destroy()
176   Вызывает CurrentRow.Reset()
```

<a id="sym-1025243"></a>

## SRowEditor::RefreshNameList

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 180 · function

```
void SRowEditor::RefreshNameList()
```

AST · строки 180–191

```
182 Вызывает CachedRowNames.Empty()
183 Если (DataTable.IsValid())
185   Объявляет — auto RowNames = DataTable->GetRowNames();
186   Перебор — for (auto RowName : RowNames)
188     Вызывает CachedRowNames.Add(MakeShareable(new FName(RowName)))
```

<a id="sym-1025244"></a>

## SRowEditor::Restore

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 193 · function

```
void SRowEditor::Restore()
```

AST · строки 193–241

```
195 Если (!SelectedName.IsValid() || !SelectedName->IsNone())
197   Если (SelectedName.IsValid())
199     Объявляет — auto CurrentName = *SelectedName;
200     Записывает в SelectedName значение NULL
201     Перебор — for (auto Element : CachedRowNames)
203       Если (*Element == CurrentName)
205         Записывает в SelectedName значение Element
206         Выходит из ближайшего цикла или switch — break;
211   Если (!SelectedName.IsValid() && CachedRowNames.Num() && CachedRowNames[0].IsValid())
213     Записывает в SelectedName значение CachedRowNames[0]
216   Если (RowComboBox.IsValid())
218     Вызывает RowComboBox->SetSelectedItem(SelectedName)
221 Иначе
223   Если (RowComboBox.IsValid())
225     Вызывает RowComboBox->ClearSelection()
229 Объявляет — auto FinalName = SelectedName.IsValid() ? *SelectedName : NAME_None;
230 Записывает в CurrentRow значение MakeShareable(new FStructFromDataTable(DataTable.Get(), FinalName))
231 Если (StructureDetailsView.IsValid())
233   Вызывает StructureDetailsView->SetCustomName(FText::FromName(FinalName))
234   Если (!FinalName.IsNone())
236     Вызывает StructureDetailsView->SetStructureData(CurrentRow)
240 Вызывает RowSelectedCallback.ExecuteIfBound(FinalName)
```

<a id="sym-1025245"></a>

## SRowEditor::GetScriptStruct

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 243 · function

```
UScriptStruct * SRowEditor::GetScriptStruct() const
```

AST · строки 243–246

```
245 Возвращает DataTable.IsValid() ? DataTable->RowStruct : nullptr
```

<a id="sym-1025246"></a>

## SRowEditor::GetCurrentName

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 248 · function

```
FName SRowEditor::GetCurrentName() const
```

AST · строки 248–251

```
250 Возвращает SelectedName.IsValid() ? *SelectedName : NAME_None
```

<a id="sym-1025247"></a>

## SRowEditor::GetCurrentNameAsText

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 253 · function

```
FText SRowEditor::GetCurrentNameAsText() const
```

AST · строки 253–256

```
255 Возвращает FText::FromName(GetCurrentName())
```

<a id="sym-1025248"></a>

## SRowEditor::GetStructureDisplayName

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 258 · function

```
FString SRowEditor::GetStructureDisplayName() const
```

AST · строки 258–264

```
260 Объявляет — const auto Struct = DataTable.IsValid() ? DataTable->GetRowStruct() : nullptr;
261 Возвращает Struct ? Struct->GetDisplayNameText().ToString() : LOCTEXT("Error_UnknownStruct", "Error: Unknown Struct").ToString()
```

<a id="sym-1025249"></a>

## SRowEditor::OnGenerateWidget

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 266 · function

```
TSharedRef<SWidget> SRowEditor::OnGenerateWidget(TSharedPtr<FName> InItem)
```

AST · строки 266–269

```
268 Возвращает SNew(STextBlock).Text(FText::FromName(InItem.IsValid() ? *InItem : NAME_None))
```

<a id="sym-1025250"></a>

## SRowEditor::OnSelectionChanged

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 271 · function

```
void SRowEditor::OnSelectionChanged(TSharedPtr<FName> InItem,ESelectInfo::Type InSeletionInfo)
```

AST · строки 271–281

```
273 Если (InItem.IsValid() && InItem != SelectedName)
275   Вызывает CleanBeforeChange()
277   Записывает в SelectedName значение InItem
279   Вызывает Restore()
```

<a id="sym-1025251"></a>

## SRowEditor::SelectRow

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 283 · function

```
void SRowEditor::SelectRow(FName InName)
```

AST · строки 283–298

```
285 Объявляет — TSharedPtr<FName> NewSelectedName;
286 Перебор — for (auto Name : CachedRowNames)
288   Если (Name.IsValid() && (*Name == InName))
290     Записывает в NewSelectedName значение Name
293 Если (!NewSelectedName.IsValid())
295   Записывает в NewSelectedName значение MakeShareable(new FName(InName))
297 Вызывает OnSelectionChanged(NewSelectedName, ESelectInfo::Direct)
```

<a id="sym-1025252"></a>

## SRowEditor::HandleUndoRedo

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 300 · function

```
void SRowEditor::HandleUndoRedo()
```

AST · строки 300–304

```
302 Вызывает RefreshNameList()
303 Вызывает Restore()
```

<a id="sym-1025253"></a>

## SRowEditor::OnAddClicked

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 306 · function

```
FReply SRowEditor::OnAddClicked()
```

AST · строки 306–320

```
308 Если (DataTable.IsValid())
310   Объявляет — FName NewName = DataTableUtils::MakeValidName(TEXT("NewRow"));
311   Объявляет — const TArray<FName> ExisitngNames = DataTable->GetRowNames();
312   Цикл с условием — while (ExisitngNames.Contains(NewName))
314     Вызывает NewName.SetNumber(NewName.GetNumber() + 1)
316   Вызывает FDataTableEditorUtils::AddRow(DataTable.Get(), NewName)
317   Вызывает SelectRow(NewName)
319 Возвращает FReply::Handled()
```

<a id="sym-1025254"></a>

## SRowEditor::OnRemoveClicked

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 322 · function

```
FReply SRowEditor::OnRemoveClicked()
```

AST · строки 322–343

```
324 Если (DataTable.IsValid())
326   Объявляет — const FName RowToRemove = GetCurrentName();
327   Объявляет — const int32 RowToRemoveIndex = CachedRowNames.IndexOfByPredicate([&](const TSharedPtr<FName>& InRowName) -> bool { return *InRowName == RowToRemove; });
332   Если (FDataTableEditorUtils::RemoveRow(DataTable.Get(), RowToRemove))
335     Объявляет — const int32 RowIndexToSelect = FMath::Clamp(RowToRemoveIndex, 0, CachedRowNames.Num() - 1);
336     Если (CachedRowNames.IsValidIndex(RowIndexToSelect))
338       Вызывает SelectRow(*CachedRowNames[RowIndexToSelect])
342 Возвращает FReply::Handled()
```

<a id="sym-1025255"></a>

## SRowEditor::OnRemoveClicked::__anoncecf06c00102

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 328 · function

```
bool SRowEditor::OnRemoveClicked::__anoncecf06c00102(const TSharedPtr<FName>& InRowName)
```

Лямбда AST · строки 328–330

```
327 Захват лямбды — [&]
329 Возвращает *InRowName == RowToRemove
```

<a id="sym-1025256"></a>

## SRowEditor::OnMoveRowClicked

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 345 · function

```
FReply SRowEditor::OnMoveRowClicked(FDataTableEditorUtils::ERowMoveDirection MoveDirection)
```

AST · строки 345–353

```
347 Если (DataTable.IsValid())
349   Объявляет — const FName RowToMove = GetCurrentName();
350   Вызывает FDataTableEditorUtils::MoveRow(DataTable.Get(), RowToMove, MoveDirection)
352 Возвращает FReply::Handled()
```

<a id="sym-1025257"></a>

## SRowEditor::OnMoveToExtentClicked

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 355 · function

```
FReply SRowEditor::OnMoveToExtentClicked(FDataTableEditorUtils::ERowMoveDirection MoveDirection)
```

AST · строки 355–364

```
357 Если (DataTable.IsValid())
360   Объявляет — const FName RowToMove = GetCurrentName();
361   Вызывает FDataTableEditorUtils::MoveRow(DataTable.Get(), RowToMove, MoveDirection, DataTable->GetRowMap().Num())
363 Возвращает FReply::Handled()
```

<a id="sym-1025258"></a>

## SRowEditor::OnRowRenamed

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 366 · function

```
void SRowEditor::OnRowRenamed(const FText & Text,ETextCommit::Type CommitType)
```

AST · строки 366–406

```
368 Если (!GetCurrentNameAsText().EqualTo(Text) && DataTable.IsValid())
370   Если (Text.IsEmptyOrWhitespace() || !FName::IsValidXName(Text.ToString(), INVALID_NAME_CHARACTERS))
373     Если ((CommitType == ETextCommit::OnEnter) || (CommitType == ETextCommit::OnUserMovedFocus ))
376       Объявляет — const FText Message = FText::Format(LOCTEXT("InvalidRowName", "'{0}' is not a valid row name"), Text);
377       Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message)
379     Завершает вызов без значения
381   Объявляет — const FName NewName = DataTableUtils::MakeValidName(Text.ToString());
382   Если (NewName == NAME_None)
385     Объявляет — const FText Message = FText::Format(LOCTEXT("InvalidRowName", "'{0}' is not a valid row name"), Text);
386     Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message)
388     Завершает вызов без значения
390   Перебор — for (auto Name : CachedRowNames)
392     Если (Name.IsValid() && (*Name == NewName))
396       Объявляет — const FText Message = FText::Format(LOCTEXT("DuplicateRowName", "'{0}' is already used as a row name in this table"), Text);
397       Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message)
398       Завершает вызов без значения
402   Объявляет — const FName OldName = GetCurrentName();
403   Вызывает FDataTableEditorUtils::RenameRow(DataTable.Get(), OldName, NewName)
404   Вызывает SelectRow(NewName)
```

<a id="sym-1025259"></a>

## SRowEditor::OnResetToDefaultClicked

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 408 · function

```
FReply SRowEditor::OnResetToDefaultClicked()
```

AST · строки 408–416

```
410 Если (DataTable.IsValid() && SelectedName.IsValid())
412   Вызывает FDataTableEditorUtils::ResetToDefault(DataTable.Get(), *SelectedName.Get())
415 Возвращает FReply::Handled()
```

<a id="sym-1025260"></a>

## SRowEditor::GetResetToDefaultVisibility

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 418 · function

```
EVisibility SRowEditor::GetResetToDefaultVisibility() const
```

AST · строки 418–431

```
420 Объявляет — EVisibility VisibleState = EVisibility::Collapsed;
422 Если (DataTable.IsValid() && SelectedName.IsValid())
424   Если (FDataTableEditorUtils::DiffersFromDefault(DataTable.Get(), *SelectedName.Get()))
426     Записывает в VisibleState значение EVisibility::Visible
430 Возвращает VisibleState
```

<a id="sym-1025261"></a>

## SRowEditor::Construct

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 433 · function

```
void SRowEditor::Construct(const FArguments & InArgs,UDataTable * Changed)
```

Передаёт управление ConstructInternal с аргументами Changed. Сам вызов записан как отдельная инструкция.

AST · строки 433–436

```
435 Вызывает ConstructInternal(Changed)
```

<a id="sym-1025262"></a>

## SRowEditor::ConstructInternal

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 438 · function

```
void SRowEditor::ConstructInternal(UDataTable * Changed)
```

AST · строки 438–513

```
440 Записывает в DataTable значение Changed
442 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
443 Объявляет — FDetailsViewArgs ViewArgs;
444 Записывает в ViewArgs.bAllowSearch значение true
445 Записывает в ViewArgs.bHideSelectionTip значение false
446 Записывает в ViewArgs.bShowOptions значение false
447 Записывает в ViewArgs.bShowObjectLabel значение false
448 Записывает в ViewArgs.NotifyHook значение this
450 Объявляет — FStructureDetailsViewArgs StructureViewArgs;
451 Записывает в StructureViewArgs.bShowObjects значение false
452 Записывает в StructureViewArgs.bShowAssets значение true
453 Записывает в StructureViewArgs.bShowClasses значение true
454 Записывает в StructureViewArgs.bShowInterfaces значение false
456 Записывает в StructureDetailsView значение PropertyModule.CreateStructureDetailView(ViewArgs, StructureViewArgs, CurrentRow, LOCTEXT("RowValue", "Row Value"))
459 Вызывает RefreshNameList()
460 Вызывает Restore()
461 Объявляет — const float ButtonWidth = 85.0f;
462 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2) [ SNew(SBox) .WidthOverride(2 * ButtonWidth) .ToolTipText(LOCTEXT("SelectedRowTooltip", "Select a row to edit")) [ SAssignNew(RowComboBox, SComboBox<TSharedPtr<FName>>) .OptionsSource(&CachedRowNames) .OnSelectionChanged(this, &SRowEditor::OnSelectionChanged) .OnGenerateWidget(this, &SRowEditor::OnGenerateWidget) .Content() [ SNew(STextBlock).Text(this, &SRowEditor::GetCurrentNameAsText) ] ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2) [ SNew(SButton) .OnClicked(this, &SRowEditor::OnResetToDefaultClicked) .Visibility(this, &SRowEditor::GetResetToDefaultVisibility) .ContentPadding(FMargin(5.f, 0.f)) .ToolTipText(LOCTEXT("ResetToDefaultToolTip", "Reset to Default")) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ForegroundColor(FSlateColor::UseForeground()) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault")) ] ] ] + SVerticalBox::Slot() [ StructureDetailsView->GetWidget().ToSharedRef() ] ]
```

<a id="sym-1025263"></a>

## SRowEditor::IsMoveRowUpEnabled

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 515 · function

```
bool SRowEditor::IsMoveRowUpEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 515–518

```
517 Возвращает true
```

<a id="sym-1025264"></a>

## SRowEditor::IsMoveRowDownEnabled

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 520 · function

```
bool SRowEditor::IsMoveRowDownEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 520–523

```
522 Возвращает true
```

<a id="sym-1025265"></a>

## SRowEditor::IsAddRowEnabled

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 525 · function

```
bool SRowEditor::IsAddRowEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 525–528

```
527 Возвращает true
```

<a id="sym-1025266"></a>

## SRowEditor::IsRemoveRowEnabled

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 530 · function

```
bool SRowEditor::IsRemoveRowEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 530–533

```
532 Возвращает true
```

<a id="sym-1025267"></a>

## SRowEditor::GetRenameVisibility

Source/Editor/DataTableEditor/Private/SRowEditor.cpp, строка 535 · function

```
EVisibility SRowEditor::GetRenameVisibility() const
```

AST · строки 535–538

```
537 Возвращает EVisibility::Visible
```

<a id="sym-1025268"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 37 · prototype

```
DECLARE_DELEGATE_OneParam(FOnRowModified,FName)
```

Явное объявление · строки 37–37

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRowModified,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1025269"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 38 · prototype

```
DECLARE_DELEGATE_OneParam(FOnRowSelected,FName)
```

Явное объявление · строки 38–38

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRowSelected,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1025270"></a>

## SRowEditor::SLATE_BEGIN_ARGS

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 46 · function

```
SRowEditor::SLATE_BEGIN_ARGS(SRowEditor)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1025271"></a>

## SRowEditor::SRowEditor

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 49 · prototype

```
SLATE_END_ARGS () SRowEditor::SRowEditor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1025272"></a>

## SRowEditor::~SRowEditor

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 50 · prototype

```
SRowEditor::~SRowEditor()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025235)

<a id="sym-1025273"></a>

## SRowEditor::NotifyPreChange

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 53 · prototype

```
void SRowEditor::NotifyPreChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025236)

Комментарий исходника

```
FNotifyHook
```

<a id="sym-1025274"></a>

## SRowEditor::NotifyPostChange

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 54 · prototype

```
void SRowEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025237)

<a id="sym-1025275"></a>

## SRowEditor::PreChange

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 57 · prototype

```
void SRowEditor::PreChange(const class UUserDefinedStruct * Struct,FStructureEditorUtils::EStructureEditorChangeInfo Info)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025238)

Комментарий исходника

```
INotifyOnStructChanged
```

<a id="sym-1025276"></a>

## SRowEditor::PostChange

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 58 · prototype

```
void SRowEditor::PostChange(const class UUserDefinedStruct * Struct,FStructureEditorUtils::EStructureEditorChangeInfo Info)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025239)

<a id="sym-1025277"></a>

## SRowEditor::PreChange

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 61 · prototype

```
void SRowEditor::PreChange(const UDataTable * Changed,FDataTableEditorUtils::EDataTableChangeInfo Info)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025240)

Комментарий исходника

```
INotifyOnDataTableChanged
```

<a id="sym-1025278"></a>

## SRowEditor::PostChange

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 62 · prototype

```
void SRowEditor::PostChange(const UDataTable * Changed,FDataTableEditorUtils::EDataTableChangeInfo Info)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025241)

<a id="sym-1025279"></a>

## SRowEditor::RefreshNameList

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 75 · prototype

```
void SRowEditor::RefreshNameList()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025243)

<a id="sym-1025280"></a>

## SRowEditor::CleanBeforeChange

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 76 · prototype

```
void SRowEditor::CleanBeforeChange()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025242)

<a id="sym-1025281"></a>

## SRowEditor::Restore

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 77 · prototype

```
void SRowEditor::Restore()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025244)

<a id="sym-1025282"></a>

## SRowEditor::IsMoveRowUpEnabled

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 80 · prototype

```
bool SRowEditor::IsMoveRowUpEnabled() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025263)

Комментарий исходника

```
Functions for enabling, disabling, and hiding portions of the row editor
```

<a id="sym-1025283"></a>

## SRowEditor::IsMoveRowDownEnabled

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 81 · prototype

```
bool SRowEditor::IsMoveRowDownEnabled() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025264)

<a id="sym-1025284"></a>

## SRowEditor::IsAddRowEnabled

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 82 · prototype

```
bool SRowEditor::IsAddRowEnabled() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025265)

<a id="sym-1025285"></a>

## SRowEditor::IsRemoveRowEnabled

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 83 · prototype

```
bool SRowEditor::IsRemoveRowEnabled() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025266)

<a id="sym-1025286"></a>

## SRowEditor::GetRenameVisibility

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 84 · prototype

```
EVisibility SRowEditor::GetRenameVisibility() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025267)

<a id="sym-1025287"></a>

## SRowEditor::GetScriptStruct

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 86 · prototype

```
UScriptStruct * SRowEditor::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025245)

<a id="sym-1025288"></a>

## SRowEditor::GetCurrentName

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 88 · prototype

```
FName SRowEditor::GetCurrentName() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025246)

<a id="sym-1025289"></a>

## SRowEditor::GetCurrentNameAsText

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 89 · prototype

```
FText SRowEditor::GetCurrentNameAsText() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025247)

<a id="sym-1025290"></a>

## SRowEditor::GetStructureDisplayName

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 90 · prototype

```
FString SRowEditor::GetStructureDisplayName() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025248)

<a id="sym-1025291"></a>

## SRowEditor::OnGenerateWidget

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 91 · prototype

```
TSharedRef<SWidget> SRowEditor::OnGenerateWidget(TSharedPtr<FName> InItem)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025249)

<a id="sym-1025292"></a>

## SRowEditor::OnSelectionChanged

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 92 · prototype

```
void SRowEditor::OnSelectionChanged(TSharedPtr<FName> InItem,ESelectInfo::Type InSeletionInfo)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025250)

<a id="sym-1025293"></a>

## SRowEditor::OnAddClicked

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 94 · prototype

```
FReply SRowEditor::OnAddClicked()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025253)

<a id="sym-1025294"></a>

## SRowEditor::OnRemoveClicked

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 95 · prototype

```
FReply SRowEditor::OnRemoveClicked()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025254)

<a id="sym-1025295"></a>

## SRowEditor::OnMoveRowClicked

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 96 · prototype

```
FReply SRowEditor::OnMoveRowClicked(FDataTableEditorUtils::ERowMoveDirection MoveDirection)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025256)

<a id="sym-1025296"></a>

## SRowEditor::OnMoveToExtentClicked

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 97 · prototype

```
FReply SRowEditor::OnMoveToExtentClicked(FDataTableEditorUtils::ERowMoveDirection MoveDirection)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025257)

<a id="sym-1025297"></a>

## SRowEditor::OnRowRenamed

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 98 · prototype

```
void SRowEditor::OnRowRenamed(const FText & Text,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025258)

<a id="sym-1025298"></a>

## SRowEditor::OnResetToDefaultClicked

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 99 · prototype

```
FReply SRowEditor::OnResetToDefaultClicked()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025259)

<a id="sym-1025299"></a>

## SRowEditor::GetResetToDefaultVisibility

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 100 · prototype

```
EVisibility SRowEditor::GetResetToDefaultVisibility() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025260)

<a id="sym-1025300"></a>

## SRowEditor::ConstructInternal

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 102 · prototype

```
void SRowEditor::ConstructInternal(UDataTable * Changed)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025262)

<a id="sym-1025301"></a>

## SRowEditor::Construct

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 106 · prototype

```
void SRowEditor::Construct(const FArguments & InArgs,UDataTable * Changed)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025261)

<a id="sym-1025302"></a>

## SRowEditor::SelectRow

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 108 · prototype

```
void SRowEditor::SelectRow(FName Name)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025251)

<a id="sym-1025303"></a>

## SRowEditor::HandleUndoRedo

Source/Editor/DataTableEditor/Private/SRowEditor.h, строка 110 · prototype

```
void SRowEditor::HandleUndoRedo()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025252)

<a id="sym-1025304"></a>

## FDataTableEditorModule::StartupModule

Source/Editor/DataTableEditor/Public/DataTableEditorModule.h, строка 23 · prototype

```
void FDataTableEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025138)

Комментарий исходника

```
IModuleInterface
```

<a id="sym-1025305"></a>

## FDataTableEditorModule::ShutdownModule

Source/Editor/DataTableEditor/Public/DataTableEditorModule.h, строка 24 · prototype

```
void FDataTableEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025139)

<a id="sym-1025306"></a>

## FDataTableEditorModule::CreateDataTableEditor

Source/Editor/DataTableEditor/Public/DataTableEditorModule.h, строка 35 · prototype

```
TSharedRef<IDataTableEditor> FDataTableEditorModule::CreateDataTableEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UDataTable * Table)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025140)

Комментарий исходника

```
Creates an instance of table editor object.  Only virtual so that it can be called across the DLL boundary.

@param	Mode					Mode that this editor should operate in
@param	InitToolkitHost			When Mode is WorldCentric, this is the level editor instance to spawn this editor within
@param	Table					The table to start editing

@return	Interface to the new table editor
```

<a id="sym-1025307"></a>

## FDataTableEditorModule::GetMenuExtensibilityManager

Source/Editor/DataTableEditor/Public/DataTableEditorModule.h, строка 38 · function

```
TSharedPtr<FExtensibilityManager> FDataTableEditorModule::GetMenuExtensibilityManager()
```

AST · строки 38–38

```
38 Возвращает MenuExtensibilityManager
```

<a id="sym-1025308"></a>

## FDataTableEditorModule::GetToolBarExtensibilityManager

Source/Editor/DataTableEditor/Public/DataTableEditorModule.h, строка 40 · function

```
TSharedPtr<FExtensibilityManager> FDataTableEditorModule::GetToolBarExtensibilityManager()
```

AST · строки 40–40

```
40 Возвращает ToolBarExtensibilityManager
```

<a id="sym-1025309"></a>

## FDataTableEditorModule::CreateStandardDataTableEditor

Source/Editor/DataTableEditor/Public/DataTableEditorModule.h, строка 46 · prototype

```
TSharedRef<IDataTableEditor> FDataTableEditorModule::CreateStandardDataTableEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UDataTable * Table)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025141)

<a id="sym-1025310"></a>

## FDataTableEditorModule::CreateCompositeDataTableEditor

Source/Editor/DataTableEditor/Public/DataTableEditorModule.h, строка 48 · prototype

```
TSharedRef<IDataTableEditor> FDataTableEditorModule::CreateCompositeDataTableEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UDataTable * Table)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025142)

<a id="sym-1025311"></a>

## IMPLEMENT_MODULE

Source/Editor/DerivedDataEditor/Private/DerivedDataEditor.cpp, строка 17 · prototype

```
IMPLEMENT_MODULE(FDerivedDataEditor,DerivedDataEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1025312"></a>

## FDerivedDataEditor::StartupModule

Source/Editor/DerivedDataEditor/Private/DerivedDataEditor.cpp, строка 22 · function

```
void FDerivedDataEditor::StartupModule()
```

AST · строки 22–50

```
24 Объявляет — const FSlateIcon ResourceUsageIcon(FAppStyle::GetAppStyleSetName(), "DerivedData.ResourceUsage");
26 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(DerivedDataResourceUsageTabName, FOnSpawnTab::CreateRaw(this, &FDerivedDataEditor::CreateResourceUsageTab)) .SetDisplayName(LOCTEXT("DerivedDataResourceUsageTabTitle", "Resource Usage")) .SetTooltipText(LOCTEXT("DerivedDataResourceUsageTabToolTipText", "Derived Data Resource Usage")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetToolsCategory()) .SetIcon(ResourceUsageIcon)
32 Объявляет — const FSlateIcon CacheStatisticsIcon(FAppStyle::GetAppStyleSetName(), "DerivedData.Cache.Statistics");
34 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(DerivedDataCacheStatisticsTabName, FOnSpawnTab::CreateRaw(this, &FDerivedDataEditor::CreateCacheStatisticsTab)) .SetDisplayName(LOCTEXT("DerivedDataCacheStatisticsTabTitle", "Cache Statistics")) .SetTooltipText(LOCTEXT("DerivedDataCacheStatisticsTabToolTipText", "Derived Data Cache Statistics")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetToolsCategory()) .SetIcon(CacheStatisticsIcon)
40 Ветка препроцессора — #if WITH_RELOAD
42   Если (IsReloadActive() && FSlateApplication::IsInitialized())
44     Вызывает ShowCacheStatisticsTab()
45     Вызывает ShowResourceUsageTab()
49 Вызывает FDerivedDataEditorMenuCommands::Register()
```

<a id="sym-1025313"></a>

## FDerivedDataEditor::ShutdownModule

Source/Editor/DerivedDataEditor/Private/DerivedDataEditor.cpp, строка 52 · function

```
void FDerivedDataEditor::ShutdownModule()
```

AST · строки 52–72

```
54 Если (FSlateApplication::IsInitialized())
56   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(DerivedDataResourceUsageTabName)
58   Если (ResourceUsageTab.IsValid())
60     Вызывает ResourceUsageTab.Pin()->RequestCloseTab()
63   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(DerivedDataCacheStatisticsTabName)
65   Если (CacheStatisticsTab.IsValid())
67     Вызывает CacheStatisticsTab.Pin()->RequestCloseTab()
71 Вызывает FDerivedDataEditorMenuCommands::Unregister()
```

<a id="sym-1025314"></a>

## FDerivedDataEditor::CreateStatusBarWidget

Source/Editor/DerivedDataEditor/Private/DerivedDataEditor.cpp, строка 74 · function

```
TSharedRef<SWidget> FDerivedDataEditor::CreateStatusBarWidget()
```

Возвращает результат SNew с аргументами SDerivedDataStatusBarWidget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает SNew(SDerivedDataStatusBarWidget)
```

<a id="sym-1025315"></a>

## FDerivedDataEditor::CreateResourceUsageDialog

Source/Editor/DerivedDataEditor/Private/DerivedDataEditor.cpp, строка 79 · function

```
TSharedPtr<SWidget> FDerivedDataEditor::CreateResourceUsageDialog()
```

Возвращает результат SNew с аргументами SDerivedDataResourceUsageDialog. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает SNew(SDerivedDataResourceUsageDialog)
```

<a id="sym-1025316"></a>

## FDerivedDataEditor::CreateResourceUsageTab

Source/Editor/DerivedDataEditor/Private/DerivedDataEditor.cpp, строка 84 · function

```
TSharedRef<SDockTab> FDerivedDataEditor::CreateResourceUsageTab(const FSpawnTabArgs & Args)
```

AST · строки 84–91

```
86 Возвращает SAssignNew(ResourceUsageTab, SDockTab) .TabRole(ETabRole::NomadTab) [ CreateResourceUsageDialog().ToSharedRef() ]
```

<a id="sym-1025317"></a>

## FDerivedDataEditor::ShowResourceUsageTab

Source/Editor/DerivedDataEditor/Private/DerivedDataEditor.cpp, строка 93 · function

```
void FDerivedDataEditor::ShowResourceUsageTab()
```

AST · строки 93–96

```
95 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FTabId(DerivedDataResourceUsageTabName))
```

<a id="sym-1025318"></a>

## FDerivedDataEditor::CreateCacheStatisticsDialog

Source/Editor/DerivedDataEditor/Private/DerivedDataEditor.cpp, строка 99 · function

```
TSharedPtr<SWidget> FDerivedDataEditor::CreateCacheStatisticsDialog()
```

Возвращает результат SNew с аргументами SDerivedDataCacheStatisticsDialog. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает SNew(SDerivedDataCacheStatisticsDialog)
```

<a id="sym-1025319"></a>

## FDerivedDataEditor::CreateCacheStatisticsTab

Source/Editor/DerivedDataEditor/Private/DerivedDataEditor.cpp, строка 105 · function

```
TSharedRef<SDockTab> FDerivedDataEditor::CreateCacheStatisticsTab(const FSpawnTabArgs & Args)
```

AST · строки 105–112

```
107 Возвращает SAssignNew(CacheStatisticsTab, SDockTab) .TabRole(ETabRole::NomadTab) [ CreateCacheStatisticsDialog().ToSharedRef() ]
```

<a id="sym-1025320"></a>

## FDerivedDataEditor::ShowCacheStatisticsTab

Source/Editor/DerivedDataEditor/Private/DerivedDataEditor.cpp, строка 114 · function

```
void FDerivedDataEditor::ShowCacheStatisticsTab()
```

AST · строки 114–117

```
116 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FTabId(DerivedDataCacheStatisticsTabName))
```

<a id="sym-1025321"></a>

## FDerivedDataEditorMenuCommands::ActionList

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.cpp, строка 55 · prototype

```
TSharedRef<FUICommandList> FDerivedDataEditorMenuCommands::ActionList(new FUICommandList ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1025322"></a>

## FDerivedDataEditorMenuCommands::FDerivedDataEditorMenuCommands

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.cpp, строка 57 · function

```
FDerivedDataEditorMenuCommands::FDerivedDataEditorMenuCommands()
```

AST · строки 57–65

```
58 Инициализирует — : TCommands<FDerivedDataEditorMenuCommands> ( "DerivedDataSettings", NSLOCTEXT("Contexts", "Derived Data", "Derived Data"), "LevelEditor", FAppStyle::GetAppStyleSetName() )
65 Пустое тело функции.
```

<a id="sym-1025323"></a>

## FDerivedDataEditorMenuCommands::RegisterCommands

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.cpp, строка 67 · function

```
void FDerivedDataEditorMenuCommands::RegisterCommands()
```

AST · строки 67–88

```
69 Вызывает UI_COMMAND(ChangeSettings, "Change Cache Settings", "Opens a dialog to change Cache settings.", EUserInterfaceActionType::Button, FInputChord())
70 Вызывает UI_COMMAND(ViewCacheStatistics, "View Cache Statistics", "Opens the Cache Statistics panel.", EUserInterfaceActionType::Button, FInputChord())
71 Вызывает UI_COMMAND(ViewResourceUsage, "View Resource Usage", "Opens the Resource Usage panel.", EUserInterfaceActionType::Button, FInputChord())
72 Вызывает UI_COMMAND(LaunchZenDashboard, "Launch Zen Dashboard", "Launches the Zen Dashboard utility.", EUserInterfaceActionType::Button, FInputChord())
74 Вызывает ActionList->MapAction( ChangeSettings, FExecuteAction::CreateStatic(&FDerivedDataEditorMenuCommands::ChangeSettings_Clicked) )
79 Вызывает ActionList->MapAction( ViewCacheStatistics, FExecuteAction::CreateStatic(&FDerivedDataEditorMenuCommands::ViewCacheStatistics_Clicked) )
84 Вызывает ActionList->MapAction( ViewResourceUsage, FExecuteAction::CreateStatic(&FDerivedDataEditorMenuCommands::ViewResourceUsage_Clicked) )
```

<a id="sym-1025324"></a>

## FDerivedDataEditorMenuCommands::ChangeSettings_Clicked

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.cpp, строка 90 · function

```
void FDerivedDataEditorMenuCommands::ChangeSettings_Clicked()
```

AST · строки 90–93

```
92 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Editor", "General", "Global")
```

<a id="sym-1025325"></a>

## FDerivedDataEditorMenuCommands::ViewCacheStatistics_Clicked

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.cpp, строка 95 · function

```
void FDerivedDataEditorMenuCommands::ViewCacheStatistics_Clicked()
```

AST · строки 95–99

```
97 Объявляет — FDerivedDataEditor& DerivedDataStatusBar = FModuleManager::LoadModuleChecked<FDerivedDataEditor>("DerivedDataEditor");
98 Вызывает DerivedDataStatusBar.ShowCacheStatisticsTab()
```

<a id="sym-1025326"></a>

## FDerivedDataEditorMenuCommands::ViewResourceUsage_Clicked

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.cpp, строка 101 · function

```
void FDerivedDataEditorMenuCommands::ViewResourceUsage_Clicked()
```

AST · строки 101–105

```
103 Объявляет — FDerivedDataEditor& DerivedDataStatusBar = FModuleManager::LoadModuleChecked<FDerivedDataEditor>("DerivedDataEditor");
104 Вызывает DerivedDataStatusBar.ShowResourceUsageTab()
```

<a id="sym-1025327"></a>

## SDerivedDataStatusBarWidget::CreateStatusBarMenu

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.cpp, строка 107 · function

```
TSharedRef<SWidget> SDerivedDataStatusBarWidget::CreateStatusBarMenu()
```

AST · строки 107–141

```
109 Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu("StatusBar.ToolBar.DDC", NAME_None, EMultiBoxType::Menu, false);
112 Объявляет — FToolMenuSection& Section = Menu->AddSection("DDCMenuSettingsSection", LOCTEXT("DDCMenuSettingsSection", "Settings"));
114 Вызывает Section.AddMenuEntry( FDerivedDataEditorMenuCommands::Get().ChangeSettings, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "DerivedData.Cache.Settings") )
123 Объявляет — FToolMenuSection& Section = Menu->AddSection("DDCMenuStatisticsSection", LOCTEXT("DDCMenuStatisticsSection", "Statistics"));
125 Вызывает Section.AddMenuEntry( FDerivedDataEditorMenuCommands::Get().ViewCacheStatistics, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "DerivedData.Cache.Statistics") )
132 Вызывает Section.AddMenuEntry( FDerivedDataEditorMenuCommands::Get().ViewResourceUsage, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "DerivedData.ResourceUsage") )
140 Возвращает UToolMenus::Get()->GenerateWidget("StatusBar.ToolBar.DDC", FToolMenuContext(FDerivedDataEditorMenuCommands::ActionList))
```

<a id="sym-1025328"></a>

## SDerivedDataStatusBarWidget::Construct

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.cpp, строка 143 · function

```
void SDerivedDataStatusBarWidget::Construct(const FArguments & InArgs)
```

AST · строки 143–218

```
145 Операция — this->ChildSlot [ SNew(SComboButton) .ContentPadding(FMargin(6.0f, 0.0f)) .MenuPlacement(MenuPlacement_AboveAnchor) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 3, 0) [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Top) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image_Lambda([this] { return GetRemoteCacheStateBackgroundIcon(); }) .ToolTipText_Lambda([this] { return GetRemoteCacheToolTipText(); }) ] + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Top) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image_Lambda([this] { return GetRemoteCacheStateBadgeIcon(); }) .ToolTipText_Lambda([this] { return GetRemoteCacheToolTipText(); }) ] + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Top) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("DerivedData.RemoteCache.Uploading")) .ColorAndOpacity_Lambda([this] { return ( FDerivedDataInformation::IsUploading() && FDerivedDataInformation::GetRemoteCacheState() == ERemoteCacheState::Busy )? FLinearColor::White.CopyWithNewOpacity(FMath::MakePulsatingValue(ElapsedUploadTime, 2)) : FLinearColor(0,0,0,0); }) .ToolTipText_Lambda([this] { return GetRemoteCacheToolTipText(); }) ] + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Top) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("DerivedData.RemoteCache.Downloading")) .ColorAndOpacity_Lambda([this] { return ( FDerivedDataInformation::IsDownloading() && FDerivedDataInformation::GetRemoteCacheState()==ERemoteCacheState::Busy ) ? FLinearColor::White.CopyWithNewOpacity(FMath::MakePulsatingValue(ElapsedDownloadTime, 2)) : FLinearColor(0, 0, 0, 0); }) .ToolTipText_Lambda([this] { return GetRemoteCacheToolTipText(); }) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 10, 0) [ SNew(STextBlock) .Text_Lambda([this] { return GetTitleText(); }) .ToolTipText_Lambda([this] { return GetTitleToolTipText(); }) ] ] .OnGetMenuContent(FOnGetContent::CreateRaw(this, &SDerivedDataStatusBarWidget::CreateStatusBarMenu)) ]
216 Вызывает RegisterActiveTimer(0.2f, FWidgetActiveTimerDelegate::CreateSP(this, &SDerivedDataStatusBarWidget::UpdateBusyIndicator))
217 Вызывает RegisterActiveTimer(5.0f, FWidgetActiveTimerDelegate::CreateSP(this, &SDerivedDataStatusBarWidget::UpdateWarnings))
```

<a id="sym-1025329"></a>

## SDerivedDataStatusBarWidget::Construct::__anonb7860bd20102

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.cpp, строка 168 · function

```
SDerivedDataStatusBarWidget::Construct::__anonb7860bd20102
```

Лямбда AST · строки 168–168

```
168 Захват лямбды — [this]
168 Возвращает GetRemoteCacheStateBackgroundIcon()
```

<a id="sym-1025330"></a>

## SDerivedDataStatusBarWidget::Construct::__anonb7860bd20202

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.cpp, строка 169 · function

```
SDerivedDataStatusBarWidget::Construct::__anonb7860bd20202
```

Лямбда AST · строки 169–169

```
169 Захват лямбды — [this]
169 Возвращает GetRemoteCacheToolTipText()
```

<a id="sym-1025331"></a>

## SDerivedDataStatusBarWidget::Construct::__anonb7860bd20302

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.cpp, строка 178 · function

```
SDerivedDataStatusBarWidget::Construct::__anonb7860bd20302
```

Лямбда AST · строки 178–178

```
178 Захват лямбды — [this]
178 Возвращает GetRemoteCacheStateBadgeIcon()
```

<a id="sym-1025332"></a>

## SDerivedDataStatusBarWidget::Construct::__anonb7860bd20402

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.cpp, строка 179 · function

```
SDerivedDataStatusBarWidget::Construct::__anonb7860bd20402
```

Лямбда AST · строки 179–179

```
179 Захват лямбды — [this]
179 Возвращает GetRemoteCacheToolTipText()
```

<a id="sym-1025333"></a>

## SDerivedDataStatusBarWidget::Construct::__anonb7860bd20502

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.cpp, строка 188 · function

```
SDerivedDataStatusBarWidget::Construct::__anonb7860bd20502
```

Лямбда AST · строки 188–188

```
188 Захват лямбды — [this]
188 Возвращает ( FDerivedDataInformation::IsUploading() && FDerivedDataInformation::GetRemoteCacheState() == ERemoteCacheState::Busy )? FLinearColor::White.CopyWithNewOpacity(FMath::MakePulsatingValue(ElapsedUploadTime, 2)) : FLinearColor(0,0,0,0)
```

<a id="sym-1025334"></a>

## SDerivedDataStatusBarWidget::Construct::__anonb7860bd20602

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.cpp, строка 189 · function

```
SDerivedDataStatusBarWidget::Construct::__anonb7860bd20602
```

Лямбда AST · строки 189–189

```
189 Захват лямбды — [this]
189 Возвращает GetRemoteCacheToolTipText()
```

<a id="sym-1025335"></a>

## SDerivedDataStatusBarWidget::Construct::__anonb7860bd20702

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.cpp, строка 198 · function

```
SDerivedDataStatusBarWidget::Construct::__anonb7860bd20702
```

Лямбда AST · строки 198–198

```
198 Захват лямбды — [this]
198 Возвращает ( FDerivedDataInformation::IsDownloading() && FDerivedDataInformation::GetRemoteCacheState()==ERemoteCacheState::Busy ) ? FLinearColor::White.CopyWithNewOpacity(FMath::MakePulsatingValue(ElapsedDownloadTime, 2)) : FLinearColor(0, 0, 0, 0)
```

<a id="sym-1025336"></a>

## SDerivedDataStatusBarWidget::Construct::__anonb7860bd20802

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.cpp, строка 199 · function

```
SDerivedDataStatusBarWidget::Construct::__anonb7860bd20802
```

Лямбда AST · строки 199–199

```
199 Захват лямбды — [this]
199 Возвращает GetRemoteCacheToolTipText()
```

<a id="sym-1025337"></a>

## SDerivedDataStatusBarWidget::Construct::__anonb7860bd20902

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.cpp, строка 209 · function

```
SDerivedDataStatusBarWidget::Construct::__anonb7860bd20902
```

Лямбда AST · строки 209–209

```
209 Захват лямбды — [this]
209 Возвращает GetTitleText()
```

<a id="sym-1025338"></a>

## SDerivedDataStatusBarWidget::Construct::__anonb7860bd20a02

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.cpp, строка 210 · function

```
SDerivedDataStatusBarWidget::Construct::__anonb7860bd20a02
```

Лямбда AST · строки 210–210

```
210 Захват лямбды — [this]
210 Возвращает GetTitleToolTipText()
```

<a id="sym-1025339"></a>

## SDerivedDataStatusBarWidget::UpdateBusyIndicator

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.cpp, строка 220 · function

```
EActiveTimerReturnType SDerivedDataStatusBarWidget::UpdateBusyIndicator(double InCurrentTime,float InDeltaTime)
```

AST · строки 220–254

```
222 Вызывает FDerivedDataInformation::UpdateRemoteCacheState()
224 Записывает в bBusy значение GetDerivedDataCache()->AnyAsyncRequestsRemaining()
226 Если (FDerivedDataInformation::IsUploading())
228   Обновляет ElapsedUploadTime операцией += с fmod(InDeltaTime,3600.0)
230 Иначе
232   Записывает в ElapsedUploadTime значение 0.0
235 Если (FDerivedDataInformation::IsDownloading())
237   Обновляет ElapsedDownloadTime операцией += с fmod(InDeltaTime, 3600.0)
239 Иначе
241   Записывает в ElapsedDownloadTime значение 0.0
244 Если (bBusy)
246   Обновляет ElapsedBusyTime операцией += с fmod(InDeltaTime, 3600.0)
248 Иначе
250   Записывает в ElapsedBusyTime значение 0
253 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1025340"></a>

## SDerivedDataStatusBarWidget::UpdateWarnings

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.cpp, строка 256 · function

```
EActiveTimerReturnType SDerivedDataStatusBarWidget::UpdateWarnings(double InCurrentTime,float InDeltaTime)
```

AST · строки 256–304

```
258 Если ( FDerivedDataInformation::GetRemoteCacheState()== ERemoteCacheState::Warning )
260   Если ( NotificationItem.IsValid() == false || NotificationItem->GetCompletionState()== SNotificationItem::CS_None)
263     Объявляет — TPromise<TWeakPtr<SNotificationItem>> NotificationPromise;
265     Объявляет — FNotificationInfo Info(FDerivedDataInformation::GetRemoteCacheWarningMessage());
266     Записывает в Info.bUseSuccessFailIcons значение true
267     Записывает в Info.bFireAndForget значение false
268     Записывает в Info.bUseThrobber значение false
269     Записывает в Info.FadeOutDuration значение 0.0f
270     Записывает в Info.ExpireDuration значение 0.0f
272     Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(LOCTEXT("OpenSettings", "Open Settings"), FText(), FSimpleDelegate::CreateLambda([NotificationFuture = NotificationPromise.GetFuture().Share()]() { FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Editor", "General", "Global"); TWeakPtr<SNotificationItem> NotificationPtr = NotificationFuture.Get(); if (TSharedPtr<SNotificationItem> Notification = NotificationPtr.Pin()) { Notification->SetCompletionState(SNotificationItem::CS_None); Notification->ExpireAndFadeout(); } }), SNotificationItem::ECompletionState::CS_Fail))
284     Записывает в NotificationItem значение FSlateNotificationManager::Get().AddNotification(Info)
286     Если (NotificationItem.IsValid())
288       Вызывает NotificationPromise.SetValue(NotificationItem)
289       Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_Fail)
293 Иначе
296   Если (NotificationItem.IsValid())
298     Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_None)
299     Вызывает NotificationItem->ExpireAndFadeout()
303 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1025341"></a>

## SDerivedDataStatusBarWidget::UpdateWarnings::__anonb7860bd20b02

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.cpp, строка 272 · function

```
SDerivedDataStatusBarWidget::UpdateWarnings::__anonb7860bd20b02()
```

Лямбда AST · строки 272–281

```
272 Захват лямбды — [NotificationFuture = NotificationPromise.GetFuture().Share()]
273 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Editor", "General", "Global")
275 Объявляет — TWeakPtr<SNotificationItem> NotificationPtr = NotificationFuture.Get();
276 Если (TSharedPtr<SNotificationItem> Notification = NotificationPtr.Pin())
278   Вызывает Notification->SetCompletionState(SNotificationItem::CS_None)
279   Вызывает Notification->ExpireAndFadeout()
```

<a id="sym-1025342"></a>

## SDerivedDataStatusBarWidget::GetTitleToolTipText

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.cpp, строка 306 · function

```
FText SDerivedDataStatusBarWidget::GetTitleToolTipText() const
```

AST · строки 306–313

```
308 Объявляет — FTextBuilder DescBuilder;
310 Вызывает DescBuilder.AppendLineFormat(LOCTEXT("GraphNameText", "Graph : {0}"), FText::FromString(GetDerivedDataCache()->GetGraphName()))
312 Возвращает DescBuilder.ToText()
```

<a id="sym-1025343"></a>

## SDerivedDataStatusBarWidget::GetTitleText

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.cpp, строка 315 · function

```
FText SDerivedDataStatusBarWidget::GetTitleText() const
```

Возвращает результат LOCTEXT с аргументами "DerivedDataToolBarName", "Derived Data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–318

```
317 Возвращает LOCTEXT("DerivedDataToolBarName", "Derived Data")
```

<a id="sym-1025344"></a>

## SDerivedDataStatusBarWidget::GetRemoteCacheToolTipText

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.cpp, строка 320 · function

```
FText SDerivedDataStatusBarWidget::GetRemoteCacheToolTipText() const
```

AST · строки 320–340

```
322 Объявляет — FTextBuilder DescBuilder;
324 Если (FDerivedDataInformation::GetRemoteCacheState() == ERemoteCacheState::Warning)
326   Вызывает DescBuilder.AppendLineFormat(LOCTEXT("RemoteCacheErrorText", "WARNING\t: {0}\n"), FDerivedDataInformation::GetRemoteCacheWarningMessage())
329 Вызывает DescBuilder.AppendLine(LOCTEXT("RemoteCacheToolTipText", "Remote Cache\n"))
330 Вызывает DescBuilder.AppendLineFormat(LOCTEXT("RemoteCacheConnectedText", "Connected\t: {0}"), FText::FromString((FDerivedDataInformation::GetHasRemoteCache() ? TEXT("Yes") : TEXT("No"))))
331 Вызывает DescBuilder.AppendLineFormat(LOCTEXT("RemoteCacheStatusText", "Status\t: {0}"), FDerivedDataInformation::GetRemoteCacheStateAsText() )
333 Объявляет — const double DownloadedBytesMB = FUnitConversion::Convert(FDerivedDataInformation::GetCacheActivitySizeBytes(true, false), EUnit::Bytes, EUnit::Megabytes);
334 Объявляет — const double UploadedBytesMB = FUnitConversion::Convert(FDerivedDataInformation::GetCacheActivitySizeBytes(false, false), EUnit::Bytes, EUnit::Megabytes);
336 Вызывает DescBuilder.AppendLineFormat(LOCTEXT("RemoteCacheDownloaded", "Downloaded\t: {0} MB"), DownloadedBytesMB)
337 Вызывает DescBuilder.AppendLineFormat(LOCTEXT("RemoteCacheUploaded", "Uploaded\t: {0} MB"), UploadedBytesMB)
339 Возвращает DescBuilder.ToText()
```

<a id="sym-1025345"></a>

## SDerivedDataStatusBarWidget::GetRemoteCacheStateBackgroundIcon

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.cpp, строка 342 · function

```
const FSlateBrush * SDerivedDataStatusBarWidget::GetRemoteCacheStateBackgroundIcon() const
```

AST · строки 342–367

```
344 Выбор ветви — switch ( FDerivedDataInformation::GetRemoteCacheState())
346   Ветка ERemoteCacheState::Idle
348     Возвращает FAppStyle::Get().GetBrush("DerivedData.RemoteCache.IdleBG")
351   Ветка ERemoteCacheState::Busy
353     Возвращает FAppStyle::Get().GetBrush("DerivedData.RemoteCache.BusyBG")
356   Ветка ERemoteCacheState::Unavailable
358     Возвращает FAppStyle::Get().GetBrush("DerivedData.RemoteCache.UnavailableBG")
361   Ветка default
362   Ветка ERemoteCacheState::Warning
364     Возвращает FAppStyle::Get().GetBrush("DerivedData.RemoteCache.WarningBG")
```

<a id="sym-1025346"></a>

## SDerivedDataStatusBarWidget::GetRemoteCacheStateBadgeIcon

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.cpp, строка 369 · function

```
const FSlateBrush * SDerivedDataStatusBarWidget::GetRemoteCacheStateBadgeIcon() const
```

AST · строки 369–394

```
371 Выбор ветви — switch ( FDerivedDataInformation::GetRemoteCacheState())
373   Ветка ERemoteCacheState::Idle
375     Возвращает FAppStyle::Get().GetBrush("DerivedData.RemoteCache.Idle")
378   Ветка ERemoteCacheState::Busy
380     Возвращает FAppStyle::Get().GetBrush("DerivedData.RemoteCache.Busy")
383   Ветка ERemoteCacheState::Unavailable
385     Возвращает FAppStyle::Get().GetBrush("DerivedData.RemoteCache.Unavailable")
388   Ветка default
389   Ветка ERemoteCacheState::Warning
391     Возвращает FAppStyle::Get().GetBrush("DerivedData.RemoteCache.Warning")
```

<a id="sym-1025347"></a>

## FDerivedDataEditorMenuCommands::FDerivedDataEditorMenuCommands

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.h, строка 22 · prototype

```
FDerivedDataEditorMenuCommands::FDerivedDataEditorMenuCommands()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025322)

<a id="sym-1025348"></a>

## FDerivedDataEditorMenuCommands::RegisterCommands

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.h, строка 24 · prototype

```
void FDerivedDataEditorMenuCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025323)

<a id="sym-1025349"></a>

## FDerivedDataEditorMenuCommands::ChangeSettings_Clicked

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.h, строка 28 · prototype

```
void FDerivedDataEditorMenuCommands::ChangeSettings_Clicked()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025324)

<a id="sym-1025350"></a>

## FDerivedDataEditorMenuCommands::ViewCacheStatistics_Clicked

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.h, строка 29 · prototype

```
void FDerivedDataEditorMenuCommands::ViewCacheStatistics_Clicked()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025325)

<a id="sym-1025351"></a>

## FDerivedDataEditorMenuCommands::ViewResourceUsage_Clicked

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.h, строка 30 · prototype

```
void FDerivedDataEditorMenuCommands::ViewResourceUsage_Clicked()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025326)

<a id="sym-1025352"></a>

## SDerivedDataStatusBarWidget::SLATE_BEGIN_ARGS

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.h, строка 45 · function

```
SDerivedDataStatusBarWidget::SLATE_BEGIN_ARGS(SDerivedDataStatusBarWidget)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1025353"></a>

## SDerivedDataStatusBarWidget::SLATE_END_ARGS

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.h, строка 46 · prototype

```
SDerivedDataStatusBarWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1025354"></a>

## SDerivedDataStatusBarWidget::GetTitleToolTipText

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.h, строка 52 · prototype

```
FText SDerivedDataStatusBarWidget::GetTitleToolTipText() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025342)

<a id="sym-1025355"></a>

## SDerivedDataStatusBarWidget::GetRemoteCacheToolTipText

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.h, строка 53 · prototype

```
FText SDerivedDataStatusBarWidget::GetRemoteCacheToolTipText() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025344)

<a id="sym-1025356"></a>

## SDerivedDataStatusBarWidget::GetTitleText

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.h, строка 54 · prototype

```
FText SDerivedDataStatusBarWidget::GetTitleText() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025343)

<a id="sym-1025357"></a>

## SDerivedDataStatusBarWidget::GetRemoteCacheStateBackgroundIcon

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.h, строка 55 · prototype

```
const FSlateBrush * SDerivedDataStatusBarWidget::GetRemoteCacheStateBackgroundIcon() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025345)

<a id="sym-1025358"></a>

## SDerivedDataStatusBarWidget::GetRemoteCacheStateBadgeIcon

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.h, строка 56 · prototype

```
const FSlateBrush * SDerivedDataStatusBarWidget::GetRemoteCacheStateBadgeIcon() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025346)

<a id="sym-1025359"></a>

## SDerivedDataStatusBarWidget::CreateStatusBarMenu

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.h, строка 57 · prototype

```
TSharedRef<SWidget> SDerivedDataStatusBarWidget::CreateStatusBarMenu()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025327)

<a id="sym-1025360"></a>

## SDerivedDataStatusBarWidget::UpdateBusyIndicator

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.h, строка 58 · prototype

```
EActiveTimerReturnType SDerivedDataStatusBarWidget::UpdateBusyIndicator(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025339)

<a id="sym-1025361"></a>

## SDerivedDataStatusBarWidget::UpdateWarnings

Source/Editor/DerivedDataEditor/Private/SDerivedDataStatusBar.h, строка 59 · prototype

```
EActiveTimerReturnType SDerivedDataStatusBarWidget::UpdateWarnings(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025340)

<a id="sym-1025362"></a>

## FDerivedDataEditor::StartupModule

Source/Editor/DerivedDataEditor/Public/DerivedDataEditor.h, строка 30 · prototype

```
UE_API void FDerivedDataEditor::StartupModule()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025312)

Комментарий исходника

```
Called right after the module DLL has been loaded and the module object has been created
```

<a id="sym-1025363"></a>

## FDerivedDataEditor::ShutdownModule

Source/Editor/DerivedDataEditor/Public/DerivedDataEditor.h, строка 35 · prototype

```
UE_API void FDerivedDataEditor::ShutdownModule()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025313)

Комментарий исходника

```
Called before the module is unloaded, right before the module object is destroyed.
```

<a id="sym-1025364"></a>

## FDerivedDataEditor::CreateStatusBarWidget

Source/Editor/DerivedDataEditor/Public/DerivedDataEditor.h, строка 37 · prototype

```
UE_API TSharedRef<SWidget> FDerivedDataEditor::CreateStatusBarWidget()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025314)

<a id="sym-1025365"></a>

## FDerivedDataEditor::ShowResourceUsageTab

Source/Editor/DerivedDataEditor/Public/DerivedDataEditor.h, строка 39 · prototype

```
UE_API void FDerivedDataEditor::ShowResourceUsageTab()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025317)

<a id="sym-1025366"></a>

## FDerivedDataEditor::ShowCacheStatisticsTab

Source/Editor/DerivedDataEditor/Public/DerivedDataEditor.h, строка 40 · prototype

```
UE_API void FDerivedDataEditor::ShowCacheStatisticsTab()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025320)

<a id="sym-1025367"></a>

## FDerivedDataEditor::CreateResourceUsageDialog

Source/Editor/DerivedDataEditor/Public/DerivedDataEditor.h, строка 44 · prototype

```
UE_API TSharedPtr<SWidget> FDerivedDataEditor::CreateResourceUsageDialog()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025315)

<a id="sym-1025368"></a>

## FDerivedDataEditor::CreateCacheStatisticsDialog

Source/Editor/DerivedDataEditor/Public/DerivedDataEditor.h, строка 45 · prototype

```
UE_API TSharedPtr<SWidget> FDerivedDataEditor::CreateCacheStatisticsDialog()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025318)

<a id="sym-1025369"></a>

## FDerivedDataEditor::CreateResourceUsageTab

Source/Editor/DerivedDataEditor/Public/DerivedDataEditor.h, строка 47 · prototype

```
UE_API TSharedRef<SDockTab> FDerivedDataEditor::CreateResourceUsageTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025316)

<a id="sym-1025370"></a>

## FDerivedDataEditor::CreateCacheStatisticsTab

Source/Editor/DerivedDataEditor/Public/DerivedDataEditor.h, строка 48 · prototype

```
UE_API TSharedRef<SDockTab> FDerivedDataEditor::CreateCacheStatisticsTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025319)

<a id="sym-1025371"></a>

## GetCacheUsageStats

Source/Editor/DerivedDataWidgets/Private/DerivedDataInformation.cpp, строка 19 · function

```
TArray<TSharedRef<const FDerivedDataCacheStatsNode>> GetCacheUsageStats()
```

AST · строки 19–33

```
21 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
22 Объявляет — TSharedRef<FDerivedDataCacheStatsNode> RootUsage = GetDerivedDataCacheRef().GatherUsageStats();
23 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
24 Объявляет — TArray<TSharedRef<const FDerivedDataCacheStatsNode>> LeafUsageStats;
25 Вызывает RootUsage->ForEachDescendant([&LeafUsageStats](TSharedRef<const FDerivedDataCacheStatsNode> Node) { if (Node->Children.IsEmpty()) { LeafUsageStats.Add(Node); } })
32 Возвращает LeafUsageStats
```

<a id="sym-1025372"></a>

## GetCacheUsageStats::__anonb97fb15c0102

Source/Editor/DerivedDataWidgets/Private/DerivedDataInformation.cpp, строка 26 · function

```
GetCacheUsageStats::__anonb97fb15c0102(TSharedRef<const FDerivedDataCacheStatsNode> Node)
```

Лямбда AST · строки 26–31

```
25 Захват лямбды — [&LeafUsageStats]
27 Если (Node->Children.IsEmpty())
29   Вызывает LeafUsageStats.Add(Node)
```

<a id="sym-1025373"></a>

## FDerivedDataInformation::GetCacheActivitySizeBytes

Source/Editor/DerivedDataWidgets/Private/DerivedDataInformation.cpp, строка 35 · function

```
double FDerivedDataInformation::GetCacheActivitySizeBytes(bool bGet,bool bLocal)
```

AST · строки 35–64

```
37 Объявляет — int64 TotalBytes = 0;
39 Ветка препроцессора — #if ENABLE_COOK_STATS
40   Перебор — for (const TSharedRef<const FDerivedDataCacheStatsNode>& Usage : GetCacheUsageStats())
42     Если (Usage->IsLocal() != bLocal)
44       Переходит к следующей итерации — continue;
47     Перебор — for (const auto& KVP : Usage->UsageStats)
49       Объявляет — const FDerivedDataCacheUsageStats& Stats = KVP.Value;
51       Если (bGet)
53         Обновляет TotalBytes операцией += с Stats.GetStats.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Bytes)
55       Иначе
57         Обновляет TotalBytes операцией += с Stats.PutStats.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Bytes)
63 Возвращает (double)TotalBytes
```

<a id="sym-1025374"></a>

## FDerivedDataInformation::GetCacheActivityTimeSeconds

Source/Editor/DerivedDataWidgets/Private/DerivedDataInformation.cpp, строка 67 · function

```
double FDerivedDataInformation::GetCacheActivityTimeSeconds(bool bGet,bool bLocal)
```

AST · строки 67–104

```
69 Объявляет — int64 TotalCycles = 0;
71 Ветка препроцессора — #if ENABLE_COOK_STATS
72   Перебор — for (const TSharedRef<const FDerivedDataCacheStatsNode>& Usage : GetCacheUsageStats())
74     Если (Usage->IsLocal() != bLocal)
76       Переходит к следующей итерации — continue;
79     Перебор — for (const auto& KVP : Usage->UsageStats)
81       Объявляет — const FDerivedDataCacheUsageStats& Stats = KVP.Value;
83       Если (bGet)
85         Обновляет TotalCycles операцией += с (Stats.GetStats.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Cycles) + Stats.GetStats.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Miss, FCookStats::CallStats::EStatType::Cycles))
89         Обновляет TotalCycles операцией += с (Stats.PrefetchStats.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Cycles) + Stats.PrefetchStats.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Miss, FCookStats::CallStats::EStatType::Cycles))
93       Иначе
95         Обновляет TotalCycles операцией += с (Stats.PutStats.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Cycles) + Stats.PutStats.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Miss, FCookStats::CallStats::EStatType::Cycles))
103 Возвращает (double)TotalCycles * FPlatformTime::GetSecondsPerCycle()
```

<a id="sym-1025375"></a>

## FDerivedDataInformation::GetHasRemoteCache

Source/Editor/DerivedDataWidgets/Private/DerivedDataInformation.cpp, строка 106 · function

```
bool FDerivedDataInformation::GetHasRemoteCache()
```

AST · строки 106–116

```
108 Перебор — for (const TSharedRef<const FDerivedDataCacheStatsNode>& Usage : GetCacheUsageStats())
110   Если (!Usage->IsLocal())
112     Возвращает true
115 Возвращает false
```

<a id="sym-1025376"></a>

## FDerivedDataInformation::GetHasZenCache

Source/Editor/DerivedDataWidgets/Private/DerivedDataInformation.cpp, строка 118 · function

```
bool FDerivedDataInformation::GetHasZenCache()
```

AST · строки 118–128

```
120 Перебор — for (const TSharedRef<const FDerivedDataCacheStatsNode>& Usage : GetCacheUsageStats())
122   Если (Usage->GetCacheType().Equals(TEXT("Zen")))
124     Возвращает true
127 Возвращает false
```

<a id="sym-1025377"></a>

## FDerivedDataInformation::GetHasUnrealCloudCache

Source/Editor/DerivedDataWidgets/Private/DerivedDataInformation.cpp, строка 130 · function

```
bool FDerivedDataInformation::GetHasUnrealCloudCache()
```

AST · строки 130–140

```
132 Перебор — for (const TSharedRef<const FDerivedDataCacheStatsNode>& Usage : GetCacheUsageStats())
134   Если (Usage->GetCacheType().Equals(TEXT("Unreal Cloud DDC")))
136     Возвращает true
139 Возвращает false
```

<a id="sym-1025378"></a>

## FDerivedDataInformation::UpdateRemoteCacheState

Source/Editor/DerivedDataWidgets/Private/DerivedDataInformation.cpp, строка 142 · function

```
void FDerivedDataInformation::UpdateRemoteCacheState()
```

AST · строки 142–203

```
144 Записывает в RemoteCacheState значение ERemoteCacheState::Unavailable
146 Если ( GetHasRemoteCache() )
148   Объявляет — const double OldLastGetTime = LastGetTime;
149   Объявляет — const double OldLastPutTime = LastPutTime;
151   Записывает в LastGetTime значение FDerivedDataInformation::GetCacheActivityTimeSeconds(/*bGet*/ true, /*bLocal*/ false)
152   Записывает в LastPutTime значение FDerivedDataInformation::GetCacheActivityTimeSeconds(/*bGet*/ false, /*bLocal*/ false)
154   Если (OldLastGetTime != 0.0 && OldLastPutTime != 0.0)
156     Записывает в bIsDownloading значение OldLastGetTime != LastGetTime
157     Записывает в bIsUploading значение OldLastPutTime != LastPutTime
160   Если (bIsUploading || bIsDownloading)
162     Записывает в RemoteCacheState значение ERemoteCacheState::Busy
164   Иначе
166     Записывает в RemoteCacheState значение ERemoteCacheState::Idle
170 Если (const UDDCProjectSettings* DDCProjectSettings = GetDefault<UDDCProjectSettings>(); DDCProjectSettings && DDCProjectSettings->EnableWarnings)
172   Объявляет — const UEditorSettings* EditorSettings = GetDefault<UEditorSettings>();
174   Если (EditorSettings && EditorSettings->bEnableDDCNotifications)
176     Если (DDCProjectSettings->RecommendEveryoneUseUnrealCloudDDC && EditorSettings->bNotifyUseUnrealCloudDDC && !GetHasUnrealCloudCache())
178       Записывает в RemoteCacheState значение ERemoteCacheState::Warning
179       Записывает в RemoteCacheWarningMessage значение FText(LOCTEXT("UnrealCloudDDCWarning", "It is recommended that you use Unreal Cloud DDC.\nDisable this notification in the settings."))
181     Иначе
181       Если (DDCProjectSettings->RecommendEveryoneSetupAGlobalLocalDDCPath && EditorSettings->bNotifySetupDDCPath && EditorSettings->GlobalLocalDDCPath.Path.IsEmpty())
183         Записывает в RemoteCacheState значение ERemoteCacheState::Warning
184         Записывает в RemoteCacheWarningMessage значение FText(LOCTEXT("GlobalLocalDDCPathWarning", "It is recommended that you set up a valid Local DDC Path.\nDisable this notification or set up a valid Local DDC Path in the settings."))
186       Иначе
186         Если (DDCProjectSettings->RecommendEveryoneSetupAGlobalSharedDDCPath && EditorSettings->bNotifySetupDDCPath && EditorSettings->GlobalSharedDDCPath.Path.IsEmpty())
188           Записывает в RemoteCacheState значение ERemoteCacheState::Warning
189           Записывает в RemoteCacheWarningMessage значение FText(LOCTEXT("GlobalSharedDDCPathWarning", "It is recommended that you set up a valid Shared DDC Path.\nDisable this notification or set up a valid Shared DDC Path in the settings."))
191         Иначе
191           Если (DDCProjectSettings->RecommendEveryoneEnableS3DDC && EditorSettings->bNotifyEnableS3DD && !EditorSettings->bEnableS3DDC)
193             Записывает в RemoteCacheState значение ERemoteCacheState::Warning
194             Записывает в RemoteCacheWarningMessage значение FText(LOCTEXT("AWSS3CacheEnabledWarning", "It is recommended that you enable the AWS S3 Cache.\nDisable this notification or enable the AWS S3 Cache in the settings."))
196           Иначе
196             Если (DDCProjectSettings->RecommendEveryoneSetupAGlobalS3DDCPath && EditorSettings->bNotifySetupDDCPath && EditorSettings->GlobalS3DDCPath.Path.IsEmpty())
198               Записывает в RemoteCacheState значение ERemoteCacheState::Warning
199               Записывает в RemoteCacheWarningMessage значение FText(LOCTEXT("S3GloblaLocalPathWarning", "It is recommended that you set up a valid Local S3 DDC Path.\nDisable this notification or set up a valid Local S3 DDC Path in the settings."))
```

<a id="sym-1025379"></a>

## FDerivedDataInformation::GetRemoteCacheStateAsText

Source/Editor/DerivedDataWidgets/Private/DerivedDataInformation.cpp, строка 206 · function

```
FText FDerivedDataInformation::GetRemoteCacheStateAsText()
```

AST · строки 206–231

```
208 Выбор ветви — switch (FDerivedDataInformation::GetRemoteCacheState())
210   Ветка ERemoteCacheState::Idle
212     Возвращает FText(LOCTEXT("DDCStateIdle","Idle"))
215   Ветка ERemoteCacheState::Busy
217     Возвращает FText(LOCTEXT("DDCStateBusy", "Busy"))
220   Ветка ERemoteCacheState::Unavailable
222     Возвращает FText(LOCTEXT("DDCStateUnavailable", "Unavailable"))
225   Ветка default
226   Ветка ERemoteCacheState::Warning
228     Возвращает FText(LOCTEXT("DDCStateWarning", "Warning"))
```

<a id="sym-1025380"></a>

## ZeroDecimalFormat

Source/Editor/DerivedDataWidgets/Private/SDerivedDataDialogs.cpp, строка 23 · function

```
FString ZeroDecimalFormat(ValueType Value)
```

AST · строки 23–30

```
25 Объявляет — const FNumberFormattingOptions NumberFormattingOptions = FNumberFormattingOptions() .SetUseGrouping(true) .SetMinimumFractionalDigits(0) .SetMaximumFractionalDigits(0);
29 Возвращает FastDecimalFormat::NumberToString(Value, ExpressionParser::GetLocalizedNumberFormattingRules(), NumberFormattingOptions)
```

<a id="sym-1025381"></a>

## SingleDecimalFormat

Source/Editor/DerivedDataWidgets/Private/SDerivedDataDialogs.cpp, строка 32 · function

```
FString SingleDecimalFormat(double Value)
```

AST · строки 32–39

```
34 Объявляет — const FNumberFormattingOptions NumberFormattingOptions = FNumberFormattingOptions() .SetUseGrouping(true) .SetMinimumFractionalDigits(1) .SetMaximumFractionalDigits(1);
38 Возвращает FastDecimalFormat::NumberToString(Value, ExpressionParser::GetLocalizedNumberFormattingRules(), NumberFormattingOptions)
```

<a id="sym-1025382"></a>

## SDerivedDataRemoteStoreDialog::Construct

Source/Editor/DerivedDataWidgets/Private/SDerivedDataDialogs.cpp, строка 41 · function

```
void SDerivedDataRemoteStoreDialog::Construct(const FArguments & InArgs)
```

AST · строки 41–56

```
43 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0, 20, 0, 0) .Expose(GridSlot) [ GetGridPanel() ] ]
55 Вызывает RegisterActiveTimer(0.5f, FWidgetActiveTimerDelegate::CreateSP(this, &SDerivedDataRemoteStoreDialog::UpdateGridPanels))
```

<a id="sym-1025383"></a>

## SDerivedDataRemoteStoreDialog::UpdateGridPanels

Source/Editor/DerivedDataWidgets/Private/SDerivedDataDialogs.cpp, строка 58 · function

```
EActiveTimerReturnType SDerivedDataRemoteStoreDialog::UpdateGridPanels(double InCurrentTime,float InDeltaTime)
```

AST · строки 58–68

```
60 Операция — (*GridSlot) [ GetGridPanel() ]
65 Вызывает SlatePrepass(GetPrepassLayoutScaleMultiplier())
67 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1025384"></a>

## SDerivedDataRemoteStoreDialog::GetGridPanel

Source/Editor/DerivedDataWidgets/Private/SDerivedDataDialogs.cpp, строка 70 · function

```
TSharedRef<SWidget> SDerivedDataRemoteStoreDialog::GetGridPanel()
```

AST · строки 70–152

```
73 Объявляет — TArray<FDerivedDataCacheResourceStat> DDCResourceStats;
74 Вызывает GatherDerivedDataCacheResourceStats(DDCResourceStats)
76 Объявляет — FDerivedDataCacheResourceStat DDCResourceStatsTotal(TEXT("Total"));
79 Перебор — for (const FDerivedDataCacheResourceStat& Stat : DDCResourceStats)
81   Если (Stat.AssetType == TEXT("Total"))
83     Записывает в DDCResourceStatsTotal значение Stat
84     Выходит из ближайшего цикла или switch — break;
88 Объявляет — const double DownloadedBytesMB = FUnitConversion::Convert(FDerivedDataInformation::GetCacheActivitySizeBytes(true, false), EUnit::Bytes, EUnit::Megabytes);
89 Объявляет — const double UploadedBytesMB = FUnitConversion::Convert(FDerivedDataInformation::GetCacheActivitySizeBytes(false, false), EUnit::Bytes, EUnit::Megabytes);
91 Объявляет — TSharedRef<SGridPanel> Panel = SNew(SGridPanel);
94 Объявляет — int32 Row = 0;
96 Операция — Panel->AddSlot(0, Row) [ SNew(STextBlock) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 10)) .ColorAndOpacity(FStyleColors::Foreground) .Text(LOCTEXT("Remote Storage", "Remote Storage")) ]
104 Операция — Row++
106 Операция — Panel->AddSlot(0, Row) [ SNew(STextBlock) .Text(LOCTEXT("Connected", "Connected")) ]
112 Операция — Panel->AddSlot(1, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(FDerivedDataInformation::GetHasRemoteCache() ? LOCTEXT("True", "True") : LOCTEXT("False", "False")) ]
119 Операция — Row++
121 Операция — Panel->AddSlot(0, Row) [ SNew(STextBlock) .Text(LOCTEXT("Downloaded", "Downloaded")) ]
127 Операция — Panel->AddSlot(1, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(FText::FromString(SingleDecimalFormat(DownloadedBytesMB) + TEXT(" MiB"))) ]
134 Операция — Row++
136 Операция — Panel->AddSlot(0, Row) [ SNew(STextBlock) .Text(LOCTEXT("Uploaded", "Uploaded")) ]
142 Операция — Panel->AddSlot(1, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(FText::FromString(SingleDecimalFormat(UploadedBytesMB) + TEXT(" MiB"))) ]
149 Операция — Row++
151 Возвращает Panel
```

<a id="sym-1025385"></a>

## SDerivedDataResourceUsageDialog::Construct

Source/Editor/DerivedDataWidgets/Private/SDerivedDataDialogs.cpp, строка 156 · function

```
void SDerivedDataResourceUsageDialog::Construct(const FArguments & InArgs)
```

AST · строки 156–171

```
158 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0, 20, 0, 0) .Expose(GridSlot) [ GetGridPanel() ] ]
170 Вызывает RegisterActiveTimer(0.5f, FWidgetActiveTimerDelegate::CreateSP(this, &SDerivedDataResourceUsageDialog::UpdateGridPanels))
```

<a id="sym-1025386"></a>

## SDerivedDataResourceUsageDialog::UpdateGridPanels

Source/Editor/DerivedDataWidgets/Private/SDerivedDataDialogs.cpp, строка 173 · function

```
EActiveTimerReturnType SDerivedDataResourceUsageDialog::UpdateGridPanels(double InCurrentTime,float InDeltaTime)
```

AST · строки 173–183

```
175 Операция — (*GridSlot) [ GetGridPanel() ]
180 Вызывает SlatePrepass(GetPrepassLayoutScaleMultiplier())
182 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1025387"></a>

## SDerivedDataResourceUsageDialog::GetGridPanel

Source/Editor/DerivedDataWidgets/Private/SDerivedDataDialogs.cpp, строка 185 · function

```
TSharedRef<SWidget> SDerivedDataResourceUsageDialog::GetGridPanel()
```

AST · строки 185–490

```
188 Объявляет — TArray<FDerivedDataCacheResourceStat> DDCResourceStats;
189 Вызывает GatherDerivedDataCacheResourceStats(DDCResourceStats)
192 Объявляет — const auto CompareStats = [](const FDerivedDataCacheResourceStat& A, const FDerivedDataCacheResourceStat& B) { if (A.BuildCount != B.BuildCount) { return A.BuildCount > B.BuildCount; } if (A.LoadSizeMB != B.LoadSizeMB) { return A.LoadSizeMB > B.LoadSizeMB; } return A.AssetType.Compare(B.AssetType, ESearchCase::IgnoreCase) < 0; };
204 Вызывает Algo::Sort(DDCResourceStats, CompareStats)
206 Объявляет — FDerivedDataCacheResourceStat DDCResourceStatsTotal(TEXT("Total"));
209 Перебор — for (const FDerivedDataCacheResourceStat& Stat : DDCResourceStats)
211   Если (Stat.AssetType == TEXT("Total"))
213     Записывает в DDCResourceStatsTotal значение Stat
214     Выходит из ближайшего цикла или switch — break;
218 Объявляет — TSharedRef<SGridPanel> Panel = SNew(SGridPanel);
221 Объявляет — int32 Row = 0;
223 Объявляет — const float RowMargin = 0.0f;
224 Объявляет — const float ColumnMargin = 10.0f;
225 Объявляет — const FMargin TitleMargin(0.0f, 10.0f, ColumnMargin, 10.0f);
226 Объявляет — const FMargin TitleMarginFirstColumn(ColumnMargin, 10.0f);
227 Объявляет — const FSlateColor TitleColor = FStyleColors::AccentWhite;
228 Объявляет — const FSlateFontInfo TitleFont = FCoreStyle::GetDefaultFontStyle("Bold", 10);
229 Объявляет — const FMargin DefaultMargin(0.0f, RowMargin, ColumnMargin, RowMargin);
230 Объявляет — const FMargin DefaultMarginFirstColumn(ColumnMargin, RowMargin);
232 Операция — Panel->AddSlot(3, Row) .HAlign(HAlign_Center) [ SNew(STextBlock) .Margin(DefaultMargin) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("Loaded", "Loaded")) ]
242 Операция — Panel->AddSlot(6, Row) .HAlign(HAlign_Center) [ SNew(STextBlock) .Margin(DefaultMargin) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("Built", "Built")) ]
252 Операция — Row++
254 Операция — Panel->AddSlot(0, Row) [ SNew(STextBlock) .Margin(TitleMarginFirstColumn) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("ResourceType", "Resource Type")) ]
263 Операция — Panel->AddSlot(1, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(TitleMargin) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("Hit", "Hit%")) ]
273 Операция — Panel->AddSlot(2, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(TitleMargin) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("Count", "Count")) ]
283 Операция — Panel->AddSlot(3, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(TitleMargin) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("Time (Sec)", "Time (Sec)")) ]
293 Операция — Panel->AddSlot(4, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(TitleMargin) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("Size (MiB)", "Size (MiB)")) ]
303 Операция — Panel->AddSlot(5, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(TitleMargin) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("Count", "Count")) ]
313 Операция — Panel->AddSlot(6, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(TitleMargin) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("Time (Sec)", "Time (Sec)")) ]
323 Операция — Panel->AddSlot(7, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(TitleMargin) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("Size (MiB)", "Size (MiB)")) ]
333 Операция — Row++
335 Перебор — for (const FDerivedDataCacheResourceStat& Stat : DDCResourceStats)
337   Если (Stat.AssetType == TEXT("Total"))
339     Переходит к следующей итерации — continue;
342   Операция — Panel->AddSlot(0, Row) [ SNew(STextBlock) .Margin(DefaultMarginFirstColumn) .Text(FText::FromString(Stat.AssetType)) ]
349   Операция — Panel->AddSlot(1, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(DefaultMargin) .Text(FText::FromString(SingleDecimalFormat(Stat.Efficiency*100.0))) ]
358   Операция — Panel->AddSlot(2, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(DefaultMargin) .Text(FText::FromString(ZeroDecimalFormat(Stat.LoadCount))) ]
366   Операция — Panel->AddSlot(3, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(DefaultMargin) .Text(FText::FromString(SingleDecimalFormat(Stat.LoadTimeSec))) ]
374   Операция — Panel->AddSlot(4, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(DefaultMargin) .Text(FText::FromString(SingleDecimalFormat(Stat.LoadSizeMB))) ]
382   Операция — Panel->AddSlot(5, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(DefaultMargin) .Text(FText::FromString(ZeroDecimalFormat(Stat.BuildCount))) ]
390   Операция — Panel->AddSlot(6, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(DefaultMargin) .Text(FText::FromString(SingleDecimalFormat(Stat.BuildTimeSec))) ]
398   Операция — Panel->AddSlot(7, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(DefaultMargin) .Text(FText::FromString(SingleDecimalFormat(Stat.BuildSizeMB))) ]
406   Операция — Row++
409 Операция — Panel->AddSlot(0, Row) [ SNew(STextBlock) .Margin(TitleMarginFirstColumn) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(FText::FromString(DDCResourceStatsTotal.AssetType)) ]
418 Операция — Panel->AddSlot(1, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(TitleMargin) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(FText::FromString(SingleDecimalFormat(DDCResourceStatsTotal.Efficiency * 100.0))) ]
429 Операция — Panel->AddSlot(2, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(TitleMargin) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(FText::FromString(ZeroDecimalFormat(DDCResourceStatsTotal.LoadCount))) ]
439 Операция — Panel->AddSlot(3, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(TitleMargin) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(FText::FromString(SingleDecimalFormat(DDCResourceStatsTotal.LoadTimeSec))) ]
449 Операция — Panel->AddSlot(4, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(TitleMargin) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(FText::FromString(SingleDecimalFormat(DDCResourceStatsTotal.LoadSizeMB))) ]
459 Операция — Panel->AddSlot(5, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(TitleMargin) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(FText::FromString(ZeroDecimalFormat(DDCResourceStatsTotal.BuildCount))) ]
469 Операция — Panel->AddSlot(6, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(TitleMargin) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(FText::FromString(SingleDecimalFormat(DDCResourceStatsTotal.BuildTimeSec))) ]
479 Операция — Panel->AddSlot(7, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(TitleMargin) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(FText::FromString(SingleDecimalFormat(DDCResourceStatsTotal.BuildSizeMB))) ]
489 Возвращает Panel
```

<a id="sym-1025388"></a>

## SDerivedDataResourceUsageDialog::GetGridPanel::__anon618cef8c0102

Source/Editor/DerivedDataWidgets/Private/SDerivedDataDialogs.cpp, строка 193 · function

```
SDerivedDataResourceUsageDialog::GetGridPanel::__anon618cef8c0102(const FDerivedDataCacheResourceStat& A, const FDerivedDataCacheResourceStat& B)
```

Лямбда AST · строки 193–203

```
192 Захват лямбды — []
194 Если (A.BuildCount != B.BuildCount)
196   Возвращает A.BuildCount > B.BuildCount
198 Если (A.LoadSizeMB != B.LoadSizeMB)
200   Возвращает A.LoadSizeMB > B.LoadSizeMB
202 Возвращает A.AssetType.Compare(B.AssetType, ESearchCase::IgnoreCase) < 0
```

<a id="sym-1025389"></a>

## SDerivedDataCacheStatisticsDialog::Construct

Source/Editor/DerivedDataWidgets/Private/SDerivedDataDialogs.cpp, строка 494 · function

```
void SDerivedDataCacheStatisticsDialog::Construct(const FArguments & InArgs)
```

AST · строки 494–531

```
496 Объявляет — const float RowMargin = 0.0f;
497 Объявляет — const float TitleMargin = 10.0f;
498 Объявляет — const float ColumnMargin = 10.0f;
499 Объявляет — const FSlateColor TitleColor = FStyleColors::AccentWhite;
500 Объявляет — const FSlateFontInfo TitleFont = FCoreStyle::GetDefaultFontStyle("Bold", 10);
502 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0, 20, 0, 0) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(STextBlock) .Margin(TitleMargin) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Justification(ETextJustify::Left) .Text(FText::FromString(GetDerivedDataCache()->GetGraphName())) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0, 5, 0, 0) .Expose(GridSlot) [ GetGridPanel() ] ]
530 Вызывает RegisterActiveTimer(0.5f, FWidgetActiveTimerDelegate::CreateSP(this, &SDerivedDataCacheStatisticsDialog::UpdateGridPanels))
```

<a id="sym-1025390"></a>

## SDerivedDataCacheStatisticsDialog::UpdateGridPanels

Source/Editor/DerivedDataWidgets/Private/SDerivedDataDialogs.cpp, строка 533 · function

```
EActiveTimerReturnType SDerivedDataCacheStatisticsDialog::UpdateGridPanels(double InCurrentTime,float InDeltaTime)
```

AST · строки 533–543

```
535 Операция — (*GridSlot) [ GetGridPanel() ]
540 Вызывает SlatePrepass(GetPrepassLayoutScaleMultiplier())
542 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1025391"></a>

## SDerivedDataCacheStatisticsDialog::GetGridPanel

Source/Editor/DerivedDataWidgets/Private/SDerivedDataDialogs.cpp, строка 547 · function

```
TSharedRef<SWidget> SDerivedDataCacheStatisticsDialog::GetGridPanel()
```

AST · строки 547–921

```
549 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
550 Объявляет — TSharedRef<FDerivedDataCacheStatsNode> RootUsage = GetDerivedDataCache()->GatherUsageStats();
551 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
552 Объявляет — TArray<TSharedRef<const FDerivedDataCacheStatsNode>> LeafUsageStats;
553 Вызывает RootUsage->ForEachDescendant([&LeafUsageStats](TSharedRef<const FDerivedDataCacheStatsNode> Node) { if (Node->Children.IsEmpty()) { LeafUsageStats.Add(Node); } })
561 Объявляет — TSharedRef<SGridPanel> Panel = SNew(SGridPanel);
564 Объявляет — const float RowMargin = 0.0f;
565 Объявляет — const float ColumnMargin = 10.0f;
566 Объявляет — const FSlateColor TitleColor = FStyleColors::AccentWhite;
567 Объявляет — const FSlateFontInfo TitleFont = FCoreStyle::GetDefaultFontStyle("Bold", 10);
568 Объявляет — const FMargin DefaultMarginFirstColumn(ColumnMargin, RowMargin);
570 Ветка препроцессора — #if ENABLE_COOK_STATS
572   Объявляет — int32 Row = 0;
574   Объявляет — const FMargin TitleMargin(0.0f, 10.0f, ColumnMargin, 10.0f);
575   Объявляет — const FMargin TitleMarginFirstColumn(ColumnMargin, 10.0f);
576   Объявляет — const FMargin DefaultMargin(0.0f, RowMargin, ColumnMargin, RowMargin);
578   Операция — Panel->AddSlot(0, Row) [ SNew(STextBlock) ]
583   Операция — Panel->AddSlot(1, Row) [ SNew(STextBlock) .Margin(TitleMarginFirstColumn) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 10)) .ColorAndOpacity(TitleColor) .Text(LOCTEXT("CacheType", "Cache Type")) ]
592   Операция — Panel->AddSlot(2, Row) [ SNew(STextBlock) .Margin(TitleMargin) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("Location", "Location")) ]
601   Операция — Panel->AddSlot(3, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(TitleMargin) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("HitPercentage", "Hit%")) ]
611   Операция — Panel->AddSlot(4, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(TitleMargin) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("Read", "Read (MiB)")) .AutoWrapText(true) .WrapTextAt(66.0f) ]
623   Операция — Panel->AddSlot(5, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(TitleMargin) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("Write", "Write (MiB)")) .AutoWrapText(true) .WrapTextAt(66.0f) ]
635   Операция — Panel->AddSlot(6, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(TitleMargin) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("Latency", "Latency (ms)")) .AutoWrapText(true) .WrapTextAt(66.0f) ]
647   Операция — Panel->AddSlot(7, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(TitleMargin) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("Read Speed", "Read Speed (MiB/s)")) .AutoWrapText(true) .WrapTextAt(100.0f) ]
659   Операция — Panel->AddSlot(8, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(TitleMargin) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("Write Speed", "Write Speed (MiB/s)")) .AutoWrapText(true) .WrapTextAt(100.0f) ]
671   Операция — Panel->AddSlot(9, Row) [ SNew(STextBlock) .Margin(TitleMargin) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("Storage Size", "Storage Size")) ]
680   Операция — Panel->AddSlot(10, Row) [ SNew(STextBlock) .Margin(TitleMargin) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("Path", "Path")) ]
689   Операция — Row++
691   Объявляет — double SumTotalGetMB = 0.0;
692   Объявляет — double SumTotalPutMB = 0.0;
693   Объявляет — uint64 SumTotalPhysicalSize = ~0ull;
695   Перебор — for (TSharedRef<const FDerivedDataCacheStatsNode> Node : LeafUsageStats)
697     Объявляет — FDerivedDataCacheUsageStats Stats;
699     Перебор — for (const auto& KVP : Node->UsageStats)
701       Вызывает Stats.Combine(KVP.Value)
704     Объявляет — const int64 TotalGetBytes = Stats.GetStats.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Bytes);
705     Объявляет — const int64 TotalPutBytes = Stats.PutStats.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Bytes);
707     Объявляет — const int64 TotalGetHits = Stats.GetStats.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Hit, FCookStats::CallStats::EStatType::Counter);
708     Объявляет — const int64 TotalGetMisses = Stats.GetStats.GetAccumulatedValueAnyThread(FCookStats::CallStats::EHitOrMiss::Miss, FCookStats::CallStats::EStatType::Counter);
709     Объявляет — const int64 TotalRequests = TotalGetHits + TotalGetMisses;
710     Объявляет — const double HitRate = TotalRequests > 0 ? 100.0 * static_cast<double>(TotalGetHits) / static_cast<double>(TotalRequests) : 0.0;
712     Объявляет — const double TotalGetMB = FUnitConversion::Convert(static_cast<double>(TotalGetBytes), EUnit::Bytes, EUnit::Megabytes);
713     Объявляет — const double TotalPutMB = FUnitConversion::Convert(static_cast<double>(TotalPutBytes), EUnit::Bytes, EUnit::Megabytes);
715     Обновляет SumTotalGetMB операцией += с TotalGetMB
716     Обновляет SumTotalPutMB операцией += с TotalPutMB
718     Объявляет — const uint64 TotalPhysicalSize = Node->GetTotalPhysicalSize();
719     Если (TotalPhysicalSize != ~0ull)
721       Если (SumTotalPhysicalSize == ~0ull)
723         Записывает в SumTotalPhysicalSize значение TotalPhysicalSize
725       Иначе
727         Обновляет SumTotalPhysicalSize операцией += с TotalPhysicalSize
731     Объявляет — TSharedPtr<SImage> StatusIcon;
732     Выбор ветви — switch (Node->GetCacheStatus())
734       Ветка EDerivedDataCacheStatus::Information
735         Записывает в StatusIcon значение SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Help")) .ToolTipText(FText::FromString(Node->GetCacheStatusText()))
738         Выходит из ближайшего цикла или switch — break;
739       Ветка EDerivedDataCacheStatus::Warning
740         Записывает в StatusIcon значение SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Warning")) .ToolTipText(FText::FromString(Node->GetCacheStatusText()))
743         Выходит из ближайшего цикла или switch — break;
744       Ветка EDerivedDataCacheStatus::Error
745         Записывает в StatusIcon значение SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Error")) .ToolTipText(FText::FromString(Node->GetCacheStatusText()))
748         Выходит из ближайшего цикла или switch — break;
749       Ветка EDerivedDataCacheStatus::Deactivation
750         Записывает в StatusIcon значение SNew(SImage) .Image(FAppStyle::GetBrush("Icons.X")) .ToolTipText(FText::FromString(Node->GetCacheStatusText()))
753         Выходит из ближайшего цикла или switch — break;
757     Если (StatusIcon.IsValid())
759       Операция — Panel->AddSlot(0, Row) [ SNew(SHorizontalBox) .ToolTipText(FText::FromString(Node->GetCacheStatusText())) // Status icon +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ StatusIcon.ToSharedRef() ] ]
772     Иначе
774       Операция — Panel->AddSlot(0, Row) [ SNew(SHorizontalBox) ]
780     Операция — Panel->AddSlot(1, Row) [ SNew(STextBlock) .Margin(DefaultMarginFirstColumn) .Text(FText::FromString(Node->GetCacheType())) ]
787     Операция — Panel->AddSlot(2, Row) [ SNew(STextBlock) .Margin(DefaultMargin) .Text(Node->IsLocal() ? LOCTEXT("Local", "Local") : LOCTEXT("Remote", "Remote")) ]
794     Операция — Panel->AddSlot(3, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(DefaultMargin) .Text(FText::FromString(SingleDecimalFormat(HitRate))) ]
802     Операция — Panel->AddSlot(4, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(DefaultMargin) .Text(FText::FromString(SingleDecimalFormat(TotalGetMB))) ]
810     Операция — Panel->AddSlot(5, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(DefaultMargin) .Text(FText::FromString(SingleDecimalFormat(TotalPutMB))) ]
818     Если (Node->SpeedStats.LatencyMS != 0.0)
820       Операция — Panel->AddSlot(6, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(DefaultMargin) .Text(FText::FromString(SingleDecimalFormat(Node->SpeedStats.LatencyMS))) ]
829     Если (Node->SpeedStats.ReadSpeedMBs != 0.0)
831       Операция — Panel->AddSlot(7, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(DefaultMargin) .Text(FText::FromString(SingleDecimalFormat(Node->SpeedStats.ReadSpeedMBs))) ]
840     Если (Node->SpeedStats.WriteSpeedMBs != 0.0)
842       Операция — Panel->AddSlot(8, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(DefaultMargin) .Text(FText::FromString(SingleDecimalFormat(Node->SpeedStats.WriteSpeedMBs))) ]
851     Операция — Panel->AddSlot(9, Row) [ SNew(STextBlock) .Margin(DefaultMargin) .Text(Node->GetTotalPhysicalSize() == ~0ull ? LOCTEXT("N/A", "N/A") : FText::AsMemory(Node->GetTotalPhysicalSize(), EMemoryUnitStandard::IEC)) ]
858     Операция — Panel->AddSlot(10, Row) [ SNew(STextBlock) .Margin(DefaultMargin) .Text(FText::FromString(Node->GetCacheName())) ]
865     Операция — Row++
868   Операция — Panel->AddSlot(1, Row) [ SNew(STextBlock) .Margin(TitleMarginFirstColumn) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(LOCTEXT("Total", "Total")) ]
877   Операция — Panel->AddSlot(4, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(TitleMargin) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(FText::FromString(SingleDecimalFormat(SumTotalGetMB))) ]
887   Операция — Panel->AddSlot(5, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(TitleMargin) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(FText::FromString(SingleDecimalFormat(SumTotalPutMB))) ]
897   Операция — Panel->AddSlot(9, Row) .HAlign(HAlign_Right) [ SNew(STextBlock) .Margin(TitleMargin) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Text(SumTotalPhysicalSize == ~0ull ? LOCTEXT("N/A", "N/A") : FText::AsMemory(SumTotalPhysicalSize, EMemoryUnitStandard::IEC)) ]
907   Ветка препроцессора — #else
908     Операция — Panel->AddSlot(0, 0) [ SNew(STextBlock) .Margin(DefaultMarginFirstColumn) .ColorAndOpacity(TitleColor) .Font(TitleFont) .Justification(ETextJustify::Center) .Text(LOCTEXT("Disabled", "Cooking Stats Are Disabled For This Project")) ]
920 Возвращает Panel
```

<a id="sym-1025392"></a>

## SDerivedDataCacheStatisticsDialog::GetGridPanel::__anon618cef8c0202

Source/Editor/DerivedDataWidgets/Private/SDerivedDataDialogs.cpp, строка 554 · function

```
SDerivedDataCacheStatisticsDialog::GetGridPanel::__anon618cef8c0202(TSharedRef<const FDerivedDataCacheStatsNode> Node)
```

Лямбда AST · строки 554–559

```
553 Захват лямбды — [&LeafUsageStats]
555 Если (Node->Children.IsEmpty())
557   Вызывает LeafUsageStats.Add(Node)
```

<a id="sym-1025393"></a>

## FDerivedDataInformation::GetCacheActivityTimeSeconds

Source/Editor/DerivedDataWidgets/Public/DerivedDataInformation.h, строка 22 · prototype

```
UE_API double FDerivedDataInformation::GetCacheActivityTimeSeconds(bool bGet,bool bLocal)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025374)

<a id="sym-1025394"></a>

## FDerivedDataInformation::GetCacheActivitySizeBytes

Source/Editor/DerivedDataWidgets/Public/DerivedDataInformation.h, строка 23 · prototype

```
UE_API double FDerivedDataInformation::GetCacheActivitySizeBytes(bool bGet,bool bLocal)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025373)

<a id="sym-1025395"></a>

## FDerivedDataInformation::GetHasRemoteCache

Source/Editor/DerivedDataWidgets/Public/DerivedDataInformation.h, строка 24 · prototype

```
UE_API bool FDerivedDataInformation::GetHasRemoteCache()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025375)

<a id="sym-1025396"></a>

## FDerivedDataInformation::GetHasZenCache

Source/Editor/DerivedDataWidgets/Public/DerivedDataInformation.h, строка 25 · prototype

```
UE_API bool FDerivedDataInformation::GetHasZenCache()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025376)

<a id="sym-1025397"></a>

## FDerivedDataInformation::GetHasUnrealCloudCache

Source/Editor/DerivedDataWidgets/Public/DerivedDataInformation.h, строка 26 · prototype

```
UE_API bool FDerivedDataInformation::GetHasUnrealCloudCache()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025377)

<a id="sym-1025398"></a>

## FDerivedDataInformation::GetRemoteCacheState

Source/Editor/DerivedDataWidgets/Public/DerivedDataInformation.h, строка 27 · function

```
ERemoteCacheState FDerivedDataInformation::GetRemoteCacheState()
```

AST · строки 27–27

```
27 Возвращает RemoteCacheState
```

<a id="sym-1025399"></a>

## FDerivedDataInformation::GetRemoteCacheStateAsText

Source/Editor/DerivedDataWidgets/Public/DerivedDataInformation.h, строка 28 · prototype

```
UE_API FText FDerivedDataInformation::GetRemoteCacheStateAsText()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025379)

<a id="sym-1025400"></a>

## FDerivedDataInformation::GetRemoteCacheWarningMessage

Source/Editor/DerivedDataWidgets/Public/DerivedDataInformation.h, строка 29 · function

```
FText FDerivedDataInformation::GetRemoteCacheWarningMessage()
```

AST · строки 29–29

```
29 Возвращает RemoteCacheWarningMessage
```

<a id="sym-1025401"></a>

## FDerivedDataInformation::UpdateRemoteCacheState

Source/Editor/DerivedDataWidgets/Public/DerivedDataInformation.h, строка 30 · prototype

```
UE_API void FDerivedDataInformation::UpdateRemoteCacheState()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025378)

<a id="sym-1025402"></a>

## FDerivedDataInformation::IsUploading

Source/Editor/DerivedDataWidgets/Public/DerivedDataInformation.h, строка 31 · function

```
bool FDerivedDataInformation::IsUploading()
```

AST · строки 31–31

```
31 Возвращает bIsUploading
```

<a id="sym-1025403"></a>

## FDerivedDataInformation::IsDownloading

Source/Editor/DerivedDataWidgets/Public/DerivedDataInformation.h, строка 32 · function

```
bool FDerivedDataInformation::IsDownloading()
```

AST · строки 32–32

```
32 Возвращает bIsDownloading
```

<a id="sym-1025404"></a>

## SDerivedDataRemoteStoreDialog::SLATE_BEGIN_ARGS

Source/Editor/DerivedDataWidgets/Public/SDerivedDataDialogs.h, строка 17 · function

```
SDerivedDataRemoteStoreDialog::SLATE_BEGIN_ARGS(SDerivedDataRemoteStoreDialog)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1025405"></a>

## SDerivedDataRemoteStoreDialog::SLATE_END_ARGS

Source/Editor/DerivedDataWidgets/Public/SDerivedDataDialogs.h, строка 18 · prototype

```
SDerivedDataRemoteStoreDialog::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1025406"></a>

## SDerivedDataRemoteStoreDialog::GetGridPanel

Source/Editor/DerivedDataWidgets/Public/SDerivedDataDialogs.h, строка 24 · prototype

```
UE_API TSharedRef<SWidget> SDerivedDataRemoteStoreDialog::GetGridPanel()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025384)

<a id="sym-1025407"></a>

## SDerivedDataRemoteStoreDialog::UpdateGridPanels

Source/Editor/DerivedDataWidgets/Public/SDerivedDataDialogs.h, строка 26 · prototype

```
UE_API EActiveTimerReturnType SDerivedDataRemoteStoreDialog::UpdateGridPanels(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025383)

<a id="sym-1025408"></a>

## SDerivedDataCacheStatisticsDialog::SLATE_BEGIN_ARGS

Source/Editor/DerivedDataWidgets/Public/SDerivedDataDialogs.h, строка 33 · function

```
SDerivedDataCacheStatisticsDialog::SLATE_BEGIN_ARGS(SDerivedDataCacheStatisticsDialog)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1025409"></a>

## SDerivedDataCacheStatisticsDialog::SLATE_END_ARGS

Source/Editor/DerivedDataWidgets/Public/SDerivedDataDialogs.h, строка 34 · prototype

```
SDerivedDataCacheStatisticsDialog::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1025410"></a>

## SDerivedDataCacheStatisticsDialog::GetGridPanel

Source/Editor/DerivedDataWidgets/Public/SDerivedDataDialogs.h, строка 40 · prototype

```
UE_API TSharedRef<SWidget> SDerivedDataCacheStatisticsDialog::GetGridPanel()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025391)

<a id="sym-1025411"></a>

## SDerivedDataCacheStatisticsDialog::UpdateGridPanels

Source/Editor/DerivedDataWidgets/Public/SDerivedDataDialogs.h, строка 42 · prototype

```
UE_API EActiveTimerReturnType SDerivedDataCacheStatisticsDialog::UpdateGridPanels(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025390)

<a id="sym-1025412"></a>

## SDerivedDataResourceUsageDialog::SLATE_BEGIN_ARGS

Source/Editor/DerivedDataWidgets/Public/SDerivedDataDialogs.h, строка 49 · function

```
SDerivedDataResourceUsageDialog::SLATE_BEGIN_ARGS(SDerivedDataResourceUsageDialog)
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1025413"></a>

## SDerivedDataResourceUsageDialog::SLATE_END_ARGS

Source/Editor/DerivedDataWidgets/Public/SDerivedDataDialogs.h, строка 50 · prototype

```
SDerivedDataResourceUsageDialog::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1025414"></a>

## SDerivedDataResourceUsageDialog::GetGridPanel

Source/Editor/DerivedDataWidgets/Public/SDerivedDataDialogs.h, строка 56 · prototype

```
UE_API TSharedRef<SWidget> SDerivedDataResourceUsageDialog::GetGridPanel()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025387)

<a id="sym-1025415"></a>

## SDerivedDataResourceUsageDialog::UpdateGridPanels

Source/Editor/DerivedDataWidgets/Public/SDerivedDataDialogs.h, строка 58 · prototype

```
UE_API EActiveTimerReturnType SDerivedDataResourceUsageDialog::UpdateGridPanels(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025386)

<a id="sym-1025416"></a>

## FAIDataProviderValueDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/AIDataProviderValueDetails.cpp, строка 32 · function

```
TSharedRef<IPropertyTypeCustomization> FAIDataProviderValueDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FAIDataProviderValueDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает MakeShareable(new FAIDataProviderValueDetails)
```

<a id="sym-1025417"></a>

## FAIDataProviderValueDetails::CustomizeHeader

Source/Editor/DetailCustomizations/Private/AIDataProviderValueDetails.cpp, строка 38 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FAIDataProviderValueDetails::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 38–78

```
40 Записывает в DataBindingProperty значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAIDataProviderValue, DataBinding))
41 Записывает в DataFieldProperty значение StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAIDataProviderValue, DataField))
42 Записывает в DefaultValueProperty значение StructPropertyHandle->GetChildHandle(TEXT("DefaultValue"))
44 Вызывает DataBindingProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FAIDataProviderValueDetails::OnBindingChanged))
46 Объявляет — TArray<void*> StructPtrs;
47 Вызывает StructPropertyHandle->AccessRawData(StructPtrs)
48 Записывает в DataPtr значение (StructPtrs.Num() == 1) ? reinterpret_cast<FAIDataProviderValue*>(StructPtrs[0]) : nullptr
49 Вызывает OnBindingChanged()
51 Объявляет — TSharedRef<SWidget> DefPropWidget = DefaultValueProperty->CreatePropertyValueWidget();
52 Вызывает DefPropWidget->SetVisibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FAIDataProviderValueDetails::GetDefaultValueVisibility)))
54 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .VAlign(VAlign_Center) .MinDesiredWidth(300.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 2.0f, 5.0f, 2.0f) [ SNew(STextBlock) .Text(this, &FAIDataProviderValueDetails::GetValueDesc) .Font(IDetailLayoutBuilder::GetDetailFont()) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FAIDataProviderValueDetails::GetBindingDescVisibility))) ] + SHorizontalBox::Slot() .Padding(0.0f, 2.0f, 5.0f, 2.0f) [ DefPropWidget ] ]
```

<a id="sym-1025418"></a>

## FAIDataProviderValueDetails::CustomizeChildren

Source/Editor/DetailCustomizations/Private/AIDataProviderValueDetails.cpp, строка 81 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void FAIDataProviderValueDetails::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 81–106

```
83 Если (StructPropertyHandle->IsValidHandle())
85   Вызывает StructBuilder.AddProperty(DataBindingProperty.ToSharedRef())
87   Операция — StructBuilder.AddCustomRow(LOCTEXT("PropertyField", "Property")) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FAIDataProviderValueDetails::GetDataFieldVisibility))) .NameContent() [ DataFieldProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SComboButton) .OnGetMenuContent(this, &FAIDataProviderValueDetails::OnGetDataFieldContent) .ContentPadding(FMargin(2.0f, 2.0f)) .ButtonContent() [ SNew(STextBlock) .Text(this, &FAIDataProviderValueDetails::GetDataFieldDesc) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-1025419"></a>

## FAIDataProviderValueDetails::OnBindingChanged

Source/Editor/DetailCustomizations/Private/AIDataProviderValueDetails.cpp, строка 108 · function

```
void FAIDataProviderValueDetails::OnBindingChanged()
```

AST · строки 108–136

```
110 Вызывает MatchingProperties.Reset()
111 Если (DataPtr)
113   Вызывает DataPtr->GetMatchingProperties(MatchingProperties)
115   Объявляет — FName NameValue;
116   Вызывает DataFieldProperty->GetValue(NameValue)
119   Если (MatchingProperties.Num() && !MatchingProperties.Contains(NameValue))
121     Вызывает ensureAlwaysMsgf(false, TEXT("We expect UEnvQueryNode::PostEditChangeProperty to prevent " "copying an incompatible provider value on top of an existing one before calling NotifyAssetUpdate and refreshing the details."))
123     Вызывает OnDataFieldNameChange(0)
128   Иначе
128     Если (MatchingProperties.IsEmpty() && !NameValue.IsNone())
130       Вызывает ensureAlwaysMsgf(false, TEXT("We expect UEnvQueryNode::PostEditChangeProperty to prevent " "copying an incompatible provider value on top of an existing one before calling NotifyAssetUpdate and refreshing the details."))
132       Вызывает DataBindingProperty->ResetToDefault()
133       Вызывает DataFieldProperty->ResetToDefault()
```

<a id="sym-1025420"></a>

## FAIDataProviderValueDetails::OnGetDataFieldContent

Source/Editor/DetailCustomizations/Private/AIDataProviderValueDetails.cpp, строка 138 · function

```
TSharedRef<SWidget> FAIDataProviderValueDetails::OnGetDataFieldContent()
```

AST · строки 138–149

```
140 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
142 Цикл — for (int32 i = 0; i < MatchingProperties.Num(); i++)
144   Объявляет — FUIAction ItemAction(FExecuteAction::CreateSP(this, &FAIDataProviderValueDetails::OnDataFieldNameChange, i));
145   Вызывает MenuBuilder.AddMenuEntry(FText::FromName(MatchingProperties[i]), TAttribute<FText>(), FSlateIcon(), ItemAction)
148 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1025421"></a>

## FAIDataProviderValueDetails::OnDataFieldNameChange

Source/Editor/DetailCustomizations/Private/AIDataProviderValueDetails.cpp, строка 151 · function

```
void FAIDataProviderValueDetails::OnDataFieldNameChange(int32 Index)
```

AST · строки 151–155

```
153 Объявляет — FName NameValue = MatchingProperties[Index];
154 Вызывает DataFieldProperty->SetValue(NameValue)
```

<a id="sym-1025422"></a>

## FAIDataProviderValueDetails::GetDataFieldDesc

Source/Editor/DetailCustomizations/Private/AIDataProviderValueDetails.cpp, строка 157 · function

```
FText FAIDataProviderValueDetails::GetDataFieldDesc() const
```

AST · строки 157–163

```
159 Объявляет — FName NameValue;
160 Вызывает DataFieldProperty->GetValue(NameValue)
162 Возвращает FText::FromString(NameValue.ToString())
```

<a id="sym-1025423"></a>

## FAIDataProviderValueDetails::GetValueDesc

Source/Editor/DetailCustomizations/Private/AIDataProviderValueDetails.cpp, строка 165 · function

```
FText FAIDataProviderValueDetails::GetValueDesc() const
```

AST · строки 165–168

```
167 Возвращает DataPtr ? FText::FromString(DataPtr->ToString()) : LOCTEXT("EmptyValue", "empty")
```

<a id="sym-1025424"></a>

## FAIDataProviderValueDetails::GetDataFieldVisibility

Source/Editor/DetailCustomizations/Private/AIDataProviderValueDetails.cpp, строка 170 · function

```
EVisibility FAIDataProviderValueDetails::GetDataFieldVisibility() const
```

AST · строки 170–173

```
172 Возвращает (DataPtr && DataPtr->DataBinding && (MatchingProperties.Num() > 1)) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1025425"></a>

## FAIDataProviderValueDetails::GetBindingDescVisibility

Source/Editor/DetailCustomizations/Private/AIDataProviderValueDetails.cpp, строка 175 · function

```
EVisibility FAIDataProviderValueDetails::GetBindingDescVisibility() const
```

AST · строки 175–178

```
177 Возвращает (DataPtr && DataPtr->DataBinding) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1025426"></a>

## FAIDataProviderValueDetails::GetDefaultValueVisibility

Source/Editor/DetailCustomizations/Private/AIDataProviderValueDetails.cpp, строка 180 · function

```
EVisibility FAIDataProviderValueDetails::GetDefaultValueVisibility() const
```

AST · строки 180–183

```
182 Возвращает (!DataPtr || !DataPtr->DataBinding) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1025427"></a>

## FAIDataProviderValueDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/AIDataProviderValueDetails.h, строка 21 · prototype

```
TSharedRef<IPropertyTypeCustomization> FAIDataProviderValueDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025416)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1025428"></a>

## FAIDataProviderValueDetails::CustomizeHeader

Source/Editor/DetailCustomizations/Private/AIDataProviderValueDetails.h, строка 24 · prototype

```
void FAIDataProviderValueDetails::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1025429"></a>

## FAIDataProviderValueDetails::CustomizeChildren

Source/Editor/DetailCustomizations/Private/AIDataProviderValueDetails.h, строка 25 · prototype

```
void FAIDataProviderValueDetails::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

Реализация для этой записи пока не установлена.

<a id="sym-1025430"></a>

## FAIDataProviderValueDetails::OnBindingChanged

Source/Editor/DetailCustomizations/Private/AIDataProviderValueDetails.h, строка 36 · prototype

```
void FAIDataProviderValueDetails::OnBindingChanged()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025419)

<a id="sym-1025431"></a>

## FAIDataProviderValueDetails::OnGetDataFieldContent

Source/Editor/DetailCustomizations/Private/AIDataProviderValueDetails.h, строка 37 · prototype

```
TSharedRef<SWidget> FAIDataProviderValueDetails::OnGetDataFieldContent()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025420)

<a id="sym-1025432"></a>

## FAIDataProviderValueDetails::OnDataFieldNameChange

Source/Editor/DetailCustomizations/Private/AIDataProviderValueDetails.h, строка 38 · prototype

```
void FAIDataProviderValueDetails::OnDataFieldNameChange(int32 Index)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025421)

<a id="sym-1025433"></a>

## FAIDataProviderValueDetails::GetDataFieldDesc

Source/Editor/DetailCustomizations/Private/AIDataProviderValueDetails.h, строка 39 · prototype

```
FText FAIDataProviderValueDetails::GetDataFieldDesc() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025422)

<a id="sym-1025434"></a>

## FAIDataProviderValueDetails::GetValueDesc

Source/Editor/DetailCustomizations/Private/AIDataProviderValueDetails.h, строка 40 · prototype

```
FText FAIDataProviderValueDetails::GetValueDesc() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025423)

<a id="sym-1025435"></a>

## FAIDataProviderValueDetails::GetBindingDescVisibility

Source/Editor/DetailCustomizations/Private/AIDataProviderValueDetails.h, строка 41 · prototype

```
EVisibility FAIDataProviderValueDetails::GetBindingDescVisibility() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025425)

<a id="sym-1025436"></a>

## FAIDataProviderValueDetails::GetDataFieldVisibility

Source/Editor/DetailCustomizations/Private/AIDataProviderValueDetails.h, строка 42 · prototype

```
EVisibility FAIDataProviderValueDetails::GetDataFieldVisibility() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025424)

<a id="sym-1025437"></a>

## FAIDataProviderValueDetails::GetDefaultValueVisibility

Source/Editor/DetailCustomizations/Private/AIDataProviderValueDetails.h, строка 43 · prototype

```
EVisibility FAIDataProviderValueDetails::GetDefaultValueVisibility() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025426)

<a id="sym-1025438"></a>

## FActorComponentDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/ActorComponentDetails.cpp, строка 18 · function

```
TSharedRef<IDetailCustomization> FActorComponentDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FActorComponentDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает MakeShareable( new FActorComponentDetails )
```

<a id="sym-1025439"></a>

## FActorComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ActorComponentDetails.cpp, строка 23 · function

```
void FActorComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 23–70

```
25 Объявляет — TSharedPtr<IPropertyHandle> PrimaryTickProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UActorComponent, PrimaryComponentTick));
28 Если (PrimaryTickProperty->IsValidHandle() && DetailBuilder.HasClassDefaultObject())
30   Объявляет — IDetailCategoryBuilder& TickCategory = DetailBuilder.EditCategory("ComponentTick");
32   Вызывает TickCategory.AddProperty(PrimaryTickProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTickFunction, bStartWithTickEnabled)))
33   Вызывает TickCategory.AddProperty(PrimaryTickProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTickFunction, TickInterval)))
34   Вызывает TickCategory.AddProperty(PrimaryTickProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTickFunction, bTickEvenWhenPaused)), EPropertyLocation::Advanced)
35   Вызывает TickCategory.AddProperty(PrimaryTickProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTickFunction, bAllowTickOnDedicatedServer)), EPropertyLocation::Advanced)
36   Вызывает TickCategory.AddProperty(PrimaryTickProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTickFunction, TickGroup)), EPropertyLocation::Advanced)
39 Вызывает PrimaryTickProperty->MarkHiddenByCustomization()
41 Объявляет — TArray<TWeakObjectPtr<UObject>> WeakObjectsBeingCustomized;
42 Вызывает DetailBuilder.GetObjectsBeingCustomized(WeakObjectsBeingCustomized)
44 Объявляет — bool bHideReplicates = false;
45 Перебор — for (TWeakObjectPtr<UObject>& WeakObjectBeingCustomized : WeakObjectsBeingCustomized)
47   Если (UObject* ObjectBeingCustomized = WeakObjectBeingCustomized.Get())
49     Если (UActorComponent* Component = Cast<UActorComponent>(ObjectBeingCustomized))
51       Если (!Component->GetComponentClassCanReplicate())
53         Записывает в bHideReplicates значение true
54         Выходит из ближайшего цикла или switch — break;
57     Иначе
59       Записывает в bHideReplicates значение true
60       Выходит из ближайшего цикла или switch — break;
65 Если (bHideReplicates)
67   Объявляет — TSharedPtr<IPropertyHandle> ReplicatesProperty = DetailBuilder.GetProperty(UActorComponent::GetReplicatesPropertyName());
68   Вызывает ReplicatesProperty->MarkHiddenByCustomization()
```

<a id="sym-1025440"></a>

## FActorComponentDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/ActorComponentDetails.h, строка 14 · prototype

```
TSharedRef<IDetailCustomization> FActorComponentDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025438)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1025441"></a>

## FActorComponentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ActorComponentDetails.h, строка 17 · prototype

```
void FActorComponentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025439)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1025442"></a>

## FActorDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/ActorDetails.cpp, строка 70 · function

```
TSharedRef<IDetailCustomization> FActorDetails::MakeInstance()
```

AST · строки 70–73

```
72 Возвращает MakeShared<FActorDetails>()
```

<a id="sym-1025443"></a>

## FActorDetails::~FActorDetails

Source/Editor/DetailCustomizations/Private/ActorDetails.cpp, строка 75 · function

```
FActorDetails::~FActorDetails()
```

AST · строки 75–77

```
76 Пустое тело функции.
```

<a id="sym-1025444"></a>

## FActorDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ActorDetails.cpp, строка 79 · function

```
void FActorDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 79–191

```
82 Объявляет — TArray<FString> HideCategories;
83 Если (DetailLayout.GetBaseClass())
85   Вызывает FEditorCategoryUtils::GetClassHideCategories(DetailLayout.GetBaseClass(), HideCategories)
89 Если (TSharedPtr<IDetailsView> DetailsView = DetailLayout.GetDetailsViewSharedPtr(); !DetailLayout.HasClassDefaultObject() && DetailsView && DetailsView->GetSelectedActorInfo().NumSelected > 0)
92   Объявляет — TMap<UBlueprint*, UObject*> UniqueBlueprints;
95   Объявляет — TMap<ULevel*, int32> ActorsPerLevelCount;
97   Объявляет — bool bHasBillboardComponent = false;
98   Объявляет — const TArray< TWeakObjectPtr<UObject> >& SelectedObjects = DetailLayout.GetSelectedObjects();
99   Цикл — for (int32 ObjectIndex = 0; ObjectIndex < SelectedObjects.Num(); ++ObjectIndex)
101     Объявляет — AActor* Actor = Cast<AActor>( SelectedObjects[ObjectIndex].Get() );
103     Если (Actor != NULL)
107       Вызывает SelectedActors.Add( Actor )
110       Объявляет — ULevel* Level = Actor->GetLevel();
111       Если (Level != NULL)
113         Объявляет — int32& ActorCountForThisLevel = ActorsPerLevelCount.FindOrAdd(Level);
114         Операция — ++ActorCountForThisLevel
118       Если (UBlueprint* Blueprint = Cast<UBlueprint>(Actor->GetClass()->ClassGeneratedBy))
120         Если (!UniqueBlueprints.Find(Blueprint))
122           Вызывает UniqueBlueprints.Add(Blueprint, Actor)
126       Если (!bHasBillboardComponent)
128         Записывает в bHasBillboardComponent значение Actor->FindComponentByClass<UBillboardComponent>() != NULL
133   Если (!bHasBillboardComponent)
136     Вызывает DetailLayout.HideProperty( GET_MEMBER_NAME_CHECKED(AActor, SpriteScale) )
139   Если (!HideCategories.Contains(TEXT("Transform")))
141     Вызывает AddTransformCategory(DetailLayout)
144   Если (!HideCategories.Contains(TEXT("Actor")))
146     Вызывает AddActorCategory(DetailLayout, ActorsPerLevelCount)
150   Объявляет — const bool bShouldDisplayWorldPartitionProperties = Algo::AnyOf(SelectedActors, [](const TWeakObjectPtr<AActor> Actor) { UWorld* World = Actor.IsValid() ? Actor->GetTypedOuter<UWorld>() : nullptr; return UWorld::IsPartitionedWorld(World); });
156   Если (!bShouldDisplayWorldPartitionProperties)
158     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(AActor::GetRuntimeGridPropertyName(), AActor::StaticClass()))
159     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(AActor::GetDataLayerAssetsPropertyName(), AActor::StaticClass()))
160     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(AActor::GetExternalDataLayerAssetPropertyName(), AActor::StaticClass()))
161     Вызывает DetailLayout.HideProperty(DetailLayout.GetProperty(AActor::GetHLODLayerPropertyName(), AActor::StaticClass()))
164   Вызывает OnExtendActorDetails.Broadcast(DetailLayout, FGetSelectedActors::CreateSP(this, &FActorDetails::GetSelectedActors))
167 Объявляет — TSharedPtr<IPropertyHandle> PrimaryTickProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(AActor, PrimaryActorTick));
170 Если (DetailLayout.HasClassDefaultObject())
172   Если (!HideCategories.Contains(TEXT("Tick")))
175     Объявляет — IDetailCategoryBuilder& TickCategory = DetailLayout.EditCategory("Tick", LOCTEXT("TickCategoryName", "Actor Tick") );
177     Вызывает TickCategory.AddProperty(PrimaryTickProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTickFunction, bStartWithTickEnabled)))
178     Вызывает TickCategory.AddProperty(PrimaryTickProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTickFunction, TickInterval)))
179     Вызывает TickCategory.AddProperty(PrimaryTickProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTickFunction, bTickEvenWhenPaused)), EPropertyLocation::Advanced)
180     Вызывает TickCategory.AddProperty(PrimaryTickProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTickFunction, bAllowTickOnDedicatedServer)), EPropertyLocation::Advanced)
181     Вызывает TickCategory.AddProperty(PrimaryTickProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTickFunction, TickGroup)), EPropertyLocation::Advanced)
184   Если (!HideCategories.Contains(TEXT("Events")))
186     Вызывает AddEventsCategory(DetailLayout)
190 Вызывает PrimaryTickProperty->MarkHiddenByCustomization()
```

<a id="sym-1025445"></a>

## FActorDetails::CustomizeDetails::__anonabed70830102

Source/Editor/DetailCustomizations/Private/ActorDetails.cpp, строка 151 · function

```
FActorDetails::CustomizeDetails::__anonabed70830102(const TWeakObjectPtr<AActor> Actor)
```

Лямбда AST · строки 151–154

```
150 Захват лямбды — []
152 Объявляет — UWorld* World = Actor.IsValid() ? Actor->GetTypedOuter<UWorld>() : nullptr;
153 Возвращает UWorld::IsPartitionedWorld(World)
```

<a id="sym-1025446"></a>

## FActorDetails::OnConvertActor

Source/Editor/DetailCustomizations/Private/ActorDetails.cpp, строка 193 · function

```
void FActorDetails::OnConvertActor(UClass * ChosenClass)
```

AST · строки 193–217

```
195 Если (ChosenClass)
198   Объявляет — TArray<AActor*> SelectedActorsRaw;
199   Цикл — for (int32 i=0; i<SelectedActors.Num(); i++)
201     Если (SelectedActors[i].IsValid())
203       Вызывает SelectedActorsRaw.Add(SelectedActors[i].Get())
208   Если (SelectedActorsRaw.Num())
212     Вызывает FSlateApplication::Get().DismissAllMenus()
214     Вызывает UEditorActorSubsystem::ConvertActors(SelectedActorsRaw, ChosenClass, TSet<FString>(), true)
```

<a id="sym-1025447"></a>

## FConvertToClassFilter::IsClassAllowed

Source/Editor/DetailCustomizations/Private/ActorDetails.cpp, строка 231 · function

```
bool FConvertToClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 231–256

```
233 Объявляет — EFilterReturn::Type eState = InFilterFuncs->IfInClassesSet(AllowedClasses, InClass);
234 Если (eState == EFilterReturn::NoItems)
236   Записывает в eState значение InFilterFuncs->IfInChildOfClassesSet(AllowedChildOfRelationship, InClass)
240 Если (eState == EFilterReturn::Passed)
242   Записывает в eState значение InFilterFuncs->IfInClassesSet(DisallowedClasses, InClass)
245   Если (eState == EFilterReturn::Passed)
247     Возвращает false
249   Иначе
251     Возвращает true
255 Возвращает false
```

<a id="sym-1025448"></a>

## FConvertToClassFilter::IsUnloadedClassAllowed

Source/Editor/DetailCustomizations/Private/ActorDetails.cpp, строка 258 · function

```
bool FConvertToClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 258–283

```
260 Объявляет — EFilterReturn::Type eState = InFilterFuncs->IfInClassesSet(AllowedClasses, InUnloadedClassData);
261 Если (eState == EFilterReturn::NoItems)
263   Записывает в eState значение InFilterFuncs->IfInChildOfClassesSet(AllowedChildOfRelationship, InUnloadedClassData)
267 Если (eState == EFilterReturn::Passed)
269   Записывает в eState значение InFilterFuncs->IfInClassesSet(DisallowedClasses, InUnloadedClassData)
272   Если (eState == EFilterReturn::Passed)
274     Возвращает false
276   Иначе
278     Возвращает true
282 Возвращает false
```

<a id="sym-1025449"></a>

## FActorDetails::GetConversionRoot

Source/Editor/DetailCustomizations/Private/ActorDetails.cpp, строка 286 · function

```
UClass * FActorDetails::GetConversionRoot(UClass * InCurrentClass) const
```

AST · строки 286–300

```
288 Объявляет — UClass* ParentClass = InCurrentClass;
290 Цикл с условием — while(ParentClass)
292   Если ( ParentClass->GetBoolMetaData(FName(TEXT("IsConversionRoot"))) )
294     Выходит из ближайшего цикла или switch — break;
296   Записывает в ParentClass значение ParentClass->GetSuperClass()
299 Возвращает ParentClass
```

<a id="sym-1025450"></a>

## FActorDetails::CreateClassPickerConvertActorFilter

Source/Editor/DetailCustomizations/Private/ActorDetails.cpp, строка 302 · function

```
void FActorDetails::CreateClassPickerConvertActorFilter(const TWeakObjectPtr<AActor> ConvertActor,class FClassViewerInitializationOptions * ClassPickerOptions)
```

AST с фрагментами · строки 302–328

```
305 Вызывает check( ConvertActor.IsValid() )
306 Вызывает check( ClassPickerOptions != nullptr && ClassPickerOptions->ClassFilters.IsEmpty() )
307 Объявляет — TSharedRef<FConvertToClassFilter> Filter = MakeShared<FConvertToClassFilter>();
308 Вызывает ClassPickerOptions->ClassFilters.Add(Filter)
310 Объявляет — UClass* ConvertClass = ConvertActor->GetClass();
311 Объявляет — UClass* RootConversionClass = GetConversionRoot(ConvertClass);
313 Если (RootConversionClass)
315   Вызывает Filter->AllowedChildOfRelationship.Add(RootConversionClass)
319 Вызывает Filter->DisallowedClasses.Add(ConvertClass)
321 Если ( ConvertActor->IsA<ABrush>() )
324   Вызывает Filter->DisallowedClasses.Add(ABrush::StaticClass())
325   Вызывает Filter->DisallowedClasses.Add(ABrushShape::StaticClass())
326   Вызывает Filter->DisallowedClasses.Add(AVolume::StaticClass())
```

<a id="sym-1025451"></a>

## FActorDetails::OnGetConvertContent

Source/Editor/DetailCustomizations/Private/ActorDetails.cpp, строка 331 · function

```
TSharedRef<SWidget> FActorDetails::OnGetConvertContent()
```

AST · строки 331–360

```
336 Объявляет — FClassViewerInitializationOptions Options;
338 Записывает в Options.bShowUnloadedBlueprints значение true
339 Записывает в Options.bIsActorsOnly значение true
340 Записывает в Options.bIsPlaceableOnly значение true
343 Если ( SelectedActors.Num() > 0 )
345   Вызывает CreateClassPickerConvertActorFilter(SelectedActors.Top(), &Options)
348 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
349 Записывает в Options.DisplayMode значение EClassViewerDisplayMode::ListView
351 Объявляет — TSharedRef<SWidget> ClassPicker = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer").CreateClassViewer(Options, FOnClassPicked::CreateSP(this, &FActorDetails::OnConvertActor));
353 Возвращает SNew(SBox) .WidthOverride(280.f) .MaxDesiredHeight(500.f) [ ClassPicker ]
```

<a id="sym-1025452"></a>

## FActorDetails::GetConvertMenuVisibility

Source/Editor/DetailCustomizations/Private/ActorDetails.cpp, строка 362 · function

```
EVisibility FActorDetails::GetConvertMenuVisibility() const
```

AST · строки 362–365

```
364 Возвращает EVisibility::Visible
```

<a id="sym-1025453"></a>

## FActorDetails::MakeConvertMenu

Source/Editor/DetailCustomizations/Private/ActorDetails.cpp, строка 367 · function

```
TSharedRef<SWidget> FActorDetails::MakeConvertMenu(const FSelectedActorInfo & SelectedActorInfo)
```

AST · строки 367–383

```
369 Объявляет — UClass* RootConversionClass = GetConversionRoot(SelectedActorInfo.SelectionClass);
370 Возвращает SNew(SComboButton) .ContentPadding(2.f) .IsEnabled(RootConversionClass != NULL) .Visibility(this, &FActorDetails::GetConvertMenuVisibility) .OnGetMenuContent(this, &FActorDetails::OnGetConvertContent) .ButtonContent() [ SNew(STextBlock) .Text(LOCTEXT("SelectAType", "Select a Type")) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-1025454"></a>

## FActorDetails::OnNarrowSelectionSetToSpecificLevel

Source/Editor/DetailCustomizations/Private/ActorDetails.cpp, строка 385 · function

```
void FActorDetails::OnNarrowSelectionSetToSpecificLevel(TWeakObjectPtr<ULevel> LevelToNarrowInto)
```

AST · строки 385–412

```
387 Если (ULevel* RequiredLevel = LevelToNarrowInto.Get())
390   Объявляет — TArray<AActor*> ActorsToDeselect;
391   Цикл — for ( TArray< TWeakObjectPtr<AActor> >::TConstIterator Iter(SelectedActors); Iter; ++Iter)
393     Если ( (*Iter).IsValid() )
395       Объявляет — AActor* Actor = (*Iter).Get();
396       Если (!Actor->IsIn(RequiredLevel))
398         Вызывает ActorsToDeselect.Add(Actor)
403   Цикл — for (TArray<AActor*>::TIterator DeselectIt(ActorsToDeselect); DeselectIt; ++DeselectIt)
405     Объявляет — AActor* Actor = *DeselectIt;
406     Вызывает GEditor->SelectActor(Actor, /*bSelected=*/ false, /*bNotify=*/ false)
410   Вызывает GEditor->NoteSelectionChange()
```

<a id="sym-1025455"></a>

## FActorDetails::IsActorValidForLevelScript

Source/Editor/DetailCustomizations/Private/ActorDetails.cpp, строка 414 · function

```
bool FActorDetails::IsActorValidForLevelScript() const
```

AST · строки 414–418

```
416 Объявляет — AActor* Actor = GEditor->GetSelectedActors()->GetTop<AActor>();
417 Возвращает FKismetEditorUtilities::IsActorValidForLevelScript(Actor)
```

<a id="sym-1025456"></a>

## FActorDetails::FindSelectedActorsInLevelScript

Source/Editor/DetailCustomizations/Private/ActorDetails.cpp, строка 420 · function

```
FReply FActorDetails::FindSelectedActorsInLevelScript()
```

AST · строки 420–424

```
422 Вызывает GUnrealEd->FindSelectedActorsInLevelScript()
423 Возвращает FReply::Handled()
```

<a id="sym-1025457"></a>

## FActorDetails::AreAnySelectedActorsInLevelScript

Source/Editor/DetailCustomizations/Private/ActorDetails.cpp, строка 426 · function

```
bool FActorDetails::AreAnySelectedActorsInLevelScript() const
```

Возвращает результат GUnrealEd->AreAnySelectedActorsInLevelScript без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 426–429

```
428 Возвращает GUnrealEd->AreAnySelectedActorsInLevelScript()
```

<a id="sym-1025458"></a>

## FActorDetails::MakeEventOptionsWidgetFromSelection

Source/Editor/DetailCustomizations/Private/ActorDetails.cpp, строка 432 · function

```
TSharedRef<SWidget> FActorDetails::MakeEventOptionsWidgetFromSelection()
```

AST · строки 432–446

```
434 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
435 Объявляет — static const FName MenuName("DetailCustomizations.EventOptions");
436 Если (!ToolMenus->IsMenuRegistered(MenuName))
438   Вызывает ToolMenus->RegisterMenu(MenuName)
441 Объявляет — FToolMenuContext Context;
442 Объявляет — UToolMenu* Menu = ToolMenus->GenerateMenu(MenuName, Context);
443 Объявляет — AActor* Actor = SelectedActors[0].Get();
444 Вызывает FKismetEditorUtilities::AddLevelScriptEventOptionsForActor(Menu, SelectedActors[0], true, true, false)
445 Возвращает ToolMenus->GenerateWidget(Menu)
```

<a id="sym-1025459"></a>

## FActorDetails::AddLayersCategory

Source/Editor/DetailCustomizations/Private/ActorDetails.cpp, строка 449 · function

```
void FActorDetails::AddLayersCategory(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 449–465

```
451 Если ( !FModuleManager::Get().IsModuleLoaded( TEXT("Layers") ) )
453   Завершает вызов без значения
456 Объявляет — FLayersModule& LayersModule = FModuleManager::LoadModuleChecked< FLayersModule >( TEXT("Layers") );
458 Объявляет — const FText LayerCategory = LOCTEXT("LayersCategory", "Layers");
460 Операция — DetailBuilder.EditCategory( "Layers", LayerCategory, ECategoryPriority::Uncommon ) .AddCustomRow( FText::GetEmpty() ) [ LayersModule.CreateLayerCloud( SelectedActors ) ]
```

<a id="sym-1025460"></a>

## FActorDetails::AddTransformCategory

Source/Editor/DetailCustomizations/Private/ActorDetails.cpp, строка 467 · function

```
void FActorDetails::AddTransformCategory(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 467–486

```
469 Объявляет — const FSelectedActorInfo& SelectedActorInfo = DetailBuilder.GetDetailsViewSharedPtr()->GetSelectedActorInfo();
471 Объявляет — bool bAreBrushesSelected = SelectedActorInfo.bHaveBrush;
472 Объявляет — bool bIsOnlyWorldPropsSelected = SelectedActors.Num() == 1 && SelectedActors[0].IsValid() && SelectedActors[0]->IsA<AWorldSettings>();
473 Объявляет — bool bLacksRootComponent = SelectedActors[0].IsValid() && (SelectedActors[0]->GetRootComponent()==NULL);
476 Если ( bIsOnlyWorldPropsSelected || bLacksRootComponent )
478   Завершает вызов без значения
481 Объявляет — TSharedRef<FComponentTransformDetails> TransformDetails = MakeShared<FComponentTransformDetails>(DetailBuilder.GetSelectedObjects(), SelectedActorInfo, DetailBuilder);
483 Объявляет — IDetailCategoryBuilder& TransformCategory = DetailBuilder.EditCategory( "TransformCommon", LOCTEXT("TransformCommonCategory", "Transform"), ECategoryPriority::Transform );
485 Вызывает TransformCategory.AddCustomBuilder( TransformDetails )
```

<a id="sym-1025461"></a>

## FActorDetails::AddEventsCategory

Source/Editor/DetailCustomizations/Private/ActorDetails.cpp, строка 488 · function

```
void FActorDetails::AddEventsCategory(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 488–562

```
491 Объявляет — const TArray<TWeakObjectPtr<UObject>>& Selected = DetailBuilder.GetSelectedObjects();
492 Если (Selected.IsEmpty())
494   Завершает вызов без значения
497 Объявляет — AActor* Actor = Cast<AActor>(Selected[0].Get());
498 Объявляет — UBlueprint* Blueprint = Actor ? Cast<UBlueprint>(Actor->GetClass()->ClassGeneratedBy) : nullptr;
500 Если (!Actor || !Blueprint || !FBlueprintEditorUtils::DoesSupportEventGraphs(Blueprint))
502   Завершает вызов без значения
505 Объявляет — IDetailCategoryBuilder& EventsCategory = DetailBuilder.EditCategory("Events", FText::GetEmpty(), ECategoryPriority::Uncommon);
506 Объявляет — static const FName HideInDetailPanelName("HideInDetailPanel");
509 Цикл — for (TFieldIterator<FMulticastDelegateProperty> PropertyIt(Actor->GetClass(), EFieldIteratorFlags::IncludeSuper); PropertyIt; ++PropertyIt)
511   Объявляет — FMulticastDelegateProperty* Property = *PropertyIt;
514   Если (!Property->HasAnyPropertyFlags(CPF_Parm) && Property->HasAllPropertyFlags(CPF_BlueprintAssignable) && !Property->HasMetaData(HideInDetailPanelName))
516     Объявляет — const FName EventName = Property->GetFName();
517     Объявляет — FText EventText = Property->GetDisplayNameText();
519     Операция — EventsCategory.AddCustomRow(EventText) .WholeRowContent() [ SNew(SHorizontalBox) .ToolTipText(Property->GetToolTipText()) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 5.0f, 0.0f) [ SNew(SImage) .Image(FAppStyle::GetBrush("GraphEditor.Event_16x")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(EventText) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0.f) [ // A "Plus" button to add a binding. For dynamic delegates on the CDO, you can always // make a new binding, so always display the "Plus" SNew(SButton) .ContentPadding(FMargin(3.0f, 2.0f)) .HAlign(HAlign_Center) .OnClicked(this, &FActorDetails::HandleAddOrViewEventForVariable, Blueprint, Property) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Plus")) ] ] ]
```

<a id="sym-1025462"></a>

## FActorDetails::HandleAddOrViewEventForVariable

Source/Editor/DetailCustomizations/Private/ActorDetails.cpp, строка 564 · function

```
FReply FActorDetails::HandleAddOrViewEventForVariable(UBlueprint * BP,FMulticastDelegateProperty * Property)
```

AST · строки 564–582

```
566 Объявляет — const UFunction* SignatureFunction = Property ? Property->SignatureFunction.Get() : nullptr;
567 Объявляет — UEdGraph* EventGraph = BP ? FBlueprintEditorUtils::FindEventGraph(BP) : nullptr;
569 Если (EventGraph && SignatureFunction && Property)
571   Объявляет — const FVector2D SpawnPos = EventGraph->GetGoodPlaceForNewNode();
574   Объявляет — UK2Node_AddDelegate* TemplateNode = NewObject<UK2Node_AddDelegate>();
575   Вызывает TemplateNode->SetFromProperty(Property, /* bSelfContext */ true, Property->GetOwnerClass())
577   Объявляет — UEdGraphNode* SpawnedDelegate = FEdGraphSchemaAction_K2AssignDelegate::AssignDelegate(TemplateNode, EventGraph, nullptr, SpawnPos, true);
578   Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(SpawnedDelegate, false)
581 Возвращает FReply::Handled()
```

<a id="sym-1025463"></a>

## FActorDetails::AddActorCategory

Source/Editor/DetailCustomizations/Private/ActorDetails.cpp, строка 584 · function

```
void FActorDetails::AddActorCategory(IDetailLayoutBuilder & DetailBuilder,const TMap<ULevel *,int32> & ActorsPerLevelCount)
```

AST · строки 584–726

```
586 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>( TEXT("LevelEditor") );
588 Объявляет — const FLevelEditorCommands& Commands = LevelEditor.GetLevelEditorCommands();
589 Объявляет — TSharedRef<const FUICommandList> CommandBindings = LevelEditor.GetGlobalLevelEditorActions();
591 Объявляет — const FSelectedActorInfo& SelectedActorInfo = DetailBuilder.GetDetailsViewSharedPtr()->GetSelectedActorInfo();
592 Объявляет — TSharedPtr<SVerticalBox> LevelBox;
594 Объявляет — IDetailCategoryBuilder& ActorCategory = DetailBuilder.EditCategory("Actor", FText::GetEmpty(), ECategoryPriority::Uncommon );
596 Если (GetSelectedActors().Num() == 1)
598   Если (AActor* Actor = GEditor->GetSelectedActors()->GetTop<AActor>())
600     Если (Actor->GetActorGuid().IsValid())
602       Объявляет — const FText ActorGuidText = FText::FromString(Actor->GetActorGuid().ToString());
603       Операция — ActorCategory.AddCustomRow( LOCTEXT("ActorGuid", "ActorGuid") ) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("ActorGuid2", "Actor Guid")) .ToolTipText(LOCTEXT("ActorGuid_ToolTip", "Actor Guid")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(STextBlock) .Text(ActorGuidText) .Font(IDetailLayoutBuilder::GetDetailFont()) .IsEnabled(false) ]
619       Если (Actor->GetActorInstanceGuid() != Actor->GetActorGuid())
621         Объявляет — const FText ActorInstanceGuidText = FText::FromString(Actor->GetActorInstanceGuid().ToString());
622         Операция — ActorCategory.AddCustomRow( LOCTEXT("ActorInstanceGuid", "ActorInstanceGuid") ) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("ActorInstanceGuid2", "Actor Instance Guid")) .ToolTipText(LOCTEXT("ActorInstanceGuid_ToolTip", "Actor Instance Guid")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(STextBlock) .Text(ActorInstanceGuidText) .Font(IDetailLayoutBuilder::GetDetailFont()) .IsEnabled(false) ]
640     Если (Actor->GetContentBundleGuid().IsValid())
642       Объявляет — UWorldPartition* WorldPartition = Actor->GetWorld() ? Actor->GetWorld()->GetWorldPartition() : nullptr;
643       Если (WorldPartition && WorldPartition->IsContentBundleEnabled())
645         Объявляет — const FText ActorContentBundleGuidText = FText::FromString(Actor->GetContentBundleGuid().ToString());
646         Операция — ActorCategory.AddCustomRow( LOCTEXT("ContentBundleGuid", "ContentBundleGuid") ) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("ContentBundleGuid2", "Content Bundle Guid")) .ToolTipText(LOCTEXT("ActorContentBundleGuid_ToolTip", "Actor Content BundleGuid")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(STextBlock) .Text(ActorContentBundleGuidText) .Font(IDetailLayoutBuilder::GetDetailFont()) .IsEnabled(false) ]
664 Операция — ;
666 Ветка препроцессора — #if 1
668   Цикл — for ( auto LevelIt( ActorsPerLevelCount.CreateConstIterator() ); LevelIt; ++LevelIt)
670     Объявляет — ULevel* Level = LevelIt.Key();
671     Объявляет — int32 SelectedActorCountInLevel = LevelIt.Value();
674     Объявляет — FText LevelDescription = FText::FromString( FPackageName::GetShortName( Level->GetOutermost()->GetFName() ) );
675     Если (Level == Level->OwningWorld->PersistentLevel)
677       Записывает в LevelDescription значение NSLOCTEXT("UnrealEd", "PersistentLevel", "Persistent Level")
681     Объявляет — const FText ActorCountDescription = FText::Format( LOCTEXT("SelectedActorsInOneLevel", "{0} selected in"), FText::AsNumber( SelectedActorCountInLevel ) );
683     Объявляет — const FText Tooltip = FText::Format( LOCTEXT("SelectedActorsHyperlinkTooltip", "Narrow the selection set to just the actors in {0}"), LevelDescription);
686     Объявляет — TWeakObjectPtr<ULevel> WeakLevelPtr = Level;
688     Операция — ActorCategory.AddCustomRow( LOCTEXT("SelectionFilter", "Selected") ) .NameContent() [ SNew(SHyperlink) .Style(FAppStyle::Get(), "HoverOnlyHyperlink") .OnNavigate(this, &FActorDetails::OnNarrowSelectionSetToSpecificLevel, WeakLevelPtr) .Text(ActorCountDescription) .TextStyle(FAppStyle::Get(), "DetailsView.HyperlinkStyle") .ToolTipText(Tooltip) ] .ValueContent() .MaxDesiredWidth(0.f) [ SNew(STextBlock) .Text(LevelDescription) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
711 Если ( SelectedActorInfo.SelectionClass != AWorldSettings::StaticClass() && SelectedActorInfo.HasConvertableAsset() )
713   Операция — ActorCategory.AddCustomRow( LOCTEXT("ConvertMenu", "Convert") ) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("ConvertActor", "Convert Actor")) .ToolTipText(LOCTEXT("ConvertActor_ToolTip", "Convert actors to different types")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ MakeConvertMenu( SelectedActorInfo ) ]
```

<a id="sym-1025464"></a>

## FActorDetails::GetSelectedActors

Source/Editor/DetailCustomizations/Private/ActorDetails.cpp, строка 728 · function

```
const TArray<TWeakObjectPtr<AActor>> & FActorDetails::GetSelectedActors() const
```

Границы Ctags · строки 728–731

```
730 Возвращает SelectedActors
```

<a id="sym-1025465"></a>

## FActorDetails::~FActorDetails

Source/Editor/DetailCustomizations/Private/ActorDetails.h, строка 30 · prototype

```
FActorDetails::~FActorDetails()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025443)

<a id="sym-1025466"></a>

## FActorDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/ActorDetails.h, строка 33 · prototype

```
TSharedRef<IDetailCustomization> FActorDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025442)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1025467"></a>

## FActorDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/ActorDetails.h, строка 36 · prototype

```
void FActorDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025444)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1025468"></a>

## FActorDetails::DECLARE_DELEGATE_RetVal

Source/Editor/DetailCustomizations/Private/ActorDetails.h, строка 39 · prototype

```
FActorDetails::DECLARE_DELEGATE_RetVal(const FSlateBrush *,FGetBrushImage)
```

Явное объявление · строки 39–39

```
Объявляет одноадресный делегат. Аргументы объявления — (const FSlateBrush *,FGetBrushImage). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1025469"></a>

## FActorDetails::DECLARE_DELEGATE_RetVal

Source/Editor/DetailCustomizations/Private/ActorDetails.h, строка 42 · prototype

```
FActorDetails::DECLARE_DELEGATE_RetVal(FText,FGetText)
```

Явное объявление · строки 42–42

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FGetText). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1025470"></a>

## FActorDetails::GetConversionRoot

Source/Editor/DetailCustomizations/Private/ActorDetails.h, строка 51 · prototype

```
UClass * FActorDetails::GetConversionRoot(UClass * InCurrentClass) const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025449)

Комментарий исходника

```
Returns the conversion root class of the passed in class

@param InCurrentClass		The class to find the conversion root of

@return						Going up the class hierarchy, the first class found to have "IsConversionRoot" metadata (NULL if none is found)
```

<a id="sym-1025471"></a>

## FActorDetails::OnConvertActor

Source/Editor/DetailCustomizations/Private/ActorDetails.h, строка 58 · prototype

```
void FActorDetails::OnConvertActor(UClass * ChosenClass)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025446)

Комментарий исходника

```
Callback from the Class Picker when a class is picked.

@param ChosenClass		The class chosen to convert to
```

<a id="sym-1025472"></a>

## FActorDetails::CreateClassPickerConvertActorFilter

Source/Editor/DetailCustomizations/Private/ActorDetails.h, строка 66 · prototype

```
void FActorDetails::CreateClassPickerConvertActorFilter(const TWeakObjectPtr<AActor> ConvertActor,class FClassViewerInitializationOptions * ClassPickerOptions)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025450)

Комментарий исходника

```
Creates the filters for displaying valid classes to convert to

@param ConvertActor			The actor being converted
@param ClassPickerOptions	Options for the Class Picker being generated, to be given a newly created filter
```

<a id="sym-1025473"></a>

## FActorDetails::OnGetConvertContent

Source/Editor/DetailCustomizations/Private/ActorDetails.h, строка 69 · prototype

```
TSharedRef<SWidget> FActorDetails::OnGetConvertContent()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025451)

Комментарий исходника

```
Retrieves the content for the Convert combo button
```

<a id="sym-1025474"></a>

## FActorDetails::GetConvertMenuVisibility

Source/Editor/DetailCustomizations/Private/ActorDetails.h, строка 72 · prototype

```
EVisibility FActorDetails::GetConvertMenuVisibility() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025452)

Комментарий исходника

```
Returns the visibility of the Convert menu
```

<a id="sym-1025475"></a>

## FActorDetails::MakeConvertMenu

Source/Editor/DetailCustomizations/Private/ActorDetails.h, строка 75 · prototype

```
TSharedRef<SWidget> FActorDetails::MakeConvertMenu(const FSelectedActorInfo & SelectedActorInfo)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025453)

Комментарий исходника

```
Create the Convert combo button
```

<a id="sym-1025476"></a>

## FActorDetails::OnNarrowSelectionSetToSpecificLevel

Source/Editor/DetailCustomizations/Private/ActorDetails.h, строка 77 · prototype

```
void FActorDetails::OnNarrowSelectionSetToSpecificLevel(TWeakObjectPtr<ULevel> LevelToNarrowInto)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025454)

<a id="sym-1025477"></a>

## FActorDetails::IsActorValidForLevelScript

Source/Editor/DetailCustomizations/Private/ActorDetails.h, строка 79 · prototype

```
bool FActorDetails::IsActorValidForLevelScript() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025455)

<a id="sym-1025478"></a>

## FActorDetails::FindSelectedActorsInLevelScript

Source/Editor/DetailCustomizations/Private/ActorDetails.h, строка 81 · prototype

```
FReply FActorDetails::FindSelectedActorsInLevelScript()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025456)

<a id="sym-1025479"></a>

## FActorDetails::AreAnySelectedActorsInLevelScript

Source/Editor/DetailCustomizations/Private/ActorDetails.h, строка 83 · prototype

```
bool FActorDetails::AreAnySelectedActorsInLevelScript() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025457)

<a id="sym-1025480"></a>

## FActorDetails::MakeEventOptionsWidgetFromSelection

Source/Editor/DetailCustomizations/Private/ActorDetails.h, строка 86 · prototype

```
TSharedRef<SWidget> FActorDetails::MakeEventOptionsWidgetFromSelection()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025458)

Комментарий исходника

```
Util to create a menu for events we can add for the selected actor
```

<a id="sym-1025481"></a>

## FActorDetails::AddActorCategory

Source/Editor/DetailCustomizations/Private/ActorDetails.h, строка 88 · prototype

```
void FActorDetails::AddActorCategory(IDetailLayoutBuilder & DetailBuilder,const TMap<ULevel *,int32> & ActorsPerLevelCount)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025463)

<a id="sym-1025482"></a>

## FActorDetails::AddBlueprintCategory

Source/Editor/DetailCustomizations/Private/ActorDetails.h, строка 90 · prototype

```
void FActorDetails::AddBlueprintCategory(IDetailLayoutBuilder & DetailBuilder,const TMap<UBlueprint *,UObject * > & UniqueBlueprints)
```

Реализация для этой записи пока не установлена.

<a id="sym-1025483"></a>

## FActorDetails::AddLayersCategory

Source/Editor/DetailCustomizations/Private/ActorDetails.h, строка 92 · prototype

```
void FActorDetails::AddLayersCategory(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025459)

<a id="sym-1025484"></a>

## FActorDetails::AddTransformCategory

Source/Editor/DetailCustomizations/Private/ActorDetails.h, строка 94 · prototype

```
void FActorDetails::AddTransformCategory(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025460)

<a id="sym-1025485"></a>

## FActorDetails::AddEventsCategory

Source/Editor/DetailCustomizations/Private/ActorDetails.h, строка 97 · prototype

```
void FActorDetails::AddEventsCategory(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025461)

Комментарий исходника

```
Display a category with all dynamic delegates on a CDO
```

<a id="sym-1025486"></a>

## FActorDetails::HandleAddOrViewEventForVariable

Source/Editor/DetailCustomizations/Private/ActorDetails.h, строка 100 · prototype

```
FReply FActorDetails::HandleAddOrViewEventForVariable(UBlueprint * BP,class FMulticastDelegateProperty * Property)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025462)

Комментарий исходника

```
Handle the creation of a bound event from a dynamic delegate on a CDO
```

<a id="sym-1025487"></a>

## FActorDetails::GetSelectedActors

Source/Editor/DetailCustomizations/Private/ActorDetails.h, строка 102 · prototype

```
const TArray<TWeakObjectPtr<AActor>> & FActorDetails::GetSelectedActors() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025464)

<a id="sym-1025488"></a>

## FActorDetails::OnPickBlueprintPathClicked

Source/Editor/DetailCustomizations/Private/ActorDetails.h, строка 108 · prototype

```
FReply FActorDetails::OnPickBlueprintPathClicked(bool bHavest)
```

Комментарий исходника

```
Bring up the menu for user to select the path to create blueprint at
```

<a id="sym-1025489"></a>

## FActorDetails::OnSelectBlueprintPath

Source/Editor/DetailCustomizations/Private/ActorDetails.h, строка 111 · prototype

```
void FActorDetails::OnSelectBlueprintPath(const FString &)
```

Комментарий исходника

```
Bring up the menu for user to select the path to create blueprint at
```

<a id="sym-1025490"></a>

## FAmbientSoundDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/AmbientSoundDetails.cpp, строка 53 · function

```
TSharedRef<IDetailCustomization> FAmbientSoundDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FAmbientSoundDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает MakeShareable( new FAmbientSoundDetails )
```

<a id="sym-1025491"></a>

## FAmbientSoundDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/AmbientSoundDetails.cpp, строка 58 · function

```
void FAmbientSoundDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 58–139

```
60 Объявляет — const TArray< TWeakObjectPtr<UObject> >& SelectedObjects = DetailBuilder.GetSelectedObjects();
62 Цикл — for( int32 ObjectIndex = 0; !AmbientSound.IsValid() && ObjectIndex < SelectedObjects.Num(); ++ObjectIndex )
64   Объявляет — const TWeakObjectPtr<UObject>& CurrentObject = SelectedObjects[ObjectIndex];
65   Если ( CurrentObject.IsValid() )
67     Записывает в AmbientSound значение Cast<AAmbientSound>(CurrentObject.Get())
71 Операция — DetailBuilder.EditCategory( "Sound", FText::GetEmpty(), ECategoryPriority::Important ) .AddCustomRow( FText::GetEmpty() ) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding( 0.f, 2.0f, 0.f, 0.f) .FillHeight(1.0f) .VAlign( VAlign_Center ) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding( 2.0f, 0.0f ) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SButton) .VAlign(VAlign_Center) .OnClicked( this, &FAmbientSoundDetails::OnEditSoundCueClicked ) .IsEnabled( this, &FAmbientSoundDetails::IsEditSoundCueEnabled ) .Text( LOCTEXT("EditAsset", "Edit") ) .ToolTipText( LOCTEXT("EditAssetToolTip", "Edit this sound cue") ) ] +SHorizontalBox::Slot() .AutoWidth() .Padding( 2.0f, 0.0f ) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ // Add a menu for displaying all textures SNew( SComboButton ) .OnGetMenuContent( this, &FAmbientSoundDetails::OnGetSoundCueTemplates ) .VAlign( VAlign_Center ) .ContentPadding(2.f) .ButtonContent() [ SNew( STextBlock ) .ToolTipText( LOCTEXT("NewSoundCueToolTip", "Create a new sound cue with the desired template") ) .Text( LOCTEXT("NewSoundCue", "New") ) ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding( 2.0f, 0.0f ) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SButton) .VAlign(VAlign_Center) .OnClicked( this, &FAmbientSoundDetails::OnPlaySoundClicked ) .Text( LOCTEXT("PlaySoundCue", "Play") ) ] +SHorizontalBox::Slot() .AutoWidth() .Padding( 2.0f, 0.0f ) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SButton) .VAlign(VAlign_Center) .OnClicked( this, &FAmbientSoundDetails::OnStopSoundClicked ) .Text( LOCTEXT("StopSoundCue", "Stop") ) ] ] ]
137 Вызывает DetailBuilder.EditCategory("Attenuation", FText::GetEmpty(), ECategoryPriority::TypeSpecific)
138 Вызывает DetailBuilder.EditCategory("Modulation", FText::GetEmpty(), ECategoryPriority::TypeSpecific)
```

<a id="sym-1025492"></a>

## FAmbientSoundDetails::IsEditSoundCueEnabled

Source/Editor/DetailCustomizations/Private/AmbientSoundDetails.cpp, строка 141 · function

```
bool FAmbientSoundDetails::IsEditSoundCueEnabled() const
```

AST · строки 141–150

```
143 Если (AmbientSound.IsValid())
146   Объявляет — USoundCue* SoundCue = Cast<USoundCue>(AmbientSound.Get()->GetAudioComponent()->Sound);
147   Возвращает (SoundCue != NULL)
149 Возвращает false
```

<a id="sym-1025493"></a>

## FAmbientSoundDetails::OnEditSoundCueClicked

Source/Editor/DetailCustomizations/Private/AmbientSoundDetails.cpp, строка 152 · function

```
FReply FAmbientSoundDetails::OnEditSoundCueClicked()
```

AST · строки 152–164

```
154 Если ( AmbientSound.IsValid() )
156   Объявляет — USoundCue* SoundCue = Cast<USoundCue>(AmbientSound.Get()->GetAudioComponent()->Sound);
157   Если (SoundCue)
159     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(SoundCue)
163 Возвращает FReply::Handled()
```

<a id="sym-1025494"></a>

## FAmbientSoundDetails::OnGetSoundCueTemplates

Source/Editor/DetailCustomizations/Private/AmbientSoundDetails.cpp, строка 166 · function

```
TSharedRef<SWidget> FAmbientSoundDetails::OnGetSoundCueTemplates()
```

AST · строки 166–183

```
168 Объявляет — FMenuBuilder MenuBuilder( true, NULL );
170 Объявляет — FUIAction EmptyAction( FExecuteAction::CreateSP( this, &FAmbientSoundDetails::CreateNewSoundCue, SOUNDCUE_LAYOUT_EMPTY ) );
171 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SoundCue_EmptyLayout", "Blank"), LOCTEXT("SoundCue_EmptyLayout_Tooltip", "Create an empty SoundCue"), FSlateIcon(), EmptyAction )
173 Объявляет — FUIAction MixerAction( FExecuteAction::CreateSP( this, &FAmbientSoundDetails::CreateNewSoundCue, SOUNDCUE_LAYOUT_MIXER ) );
174 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SoundCue_MixerLayout", "Mixer"), LOCTEXT("SoundCue_MixerLayout_Tooltip", "Create a SoundCue with a Mixer"), FSlateIcon(), MixerAction )
176 Объявляет — FUIAction RandomLoopAction( FExecuteAction::CreateSP( this, &FAmbientSoundDetails::CreateNewSoundCue, SOUNDCUE_LAYOUT_RANDOM_LOOP ) );
177 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SoundCue_RandomLoopLayout", "Random Loop"), LOCTEXT("SoundCue_RandomLoopLayout_Tooltip", "Create a SoundCue with a Loop and a Random node"), FSlateIcon(), RandomLoopAction )
179 Объявляет — FUIAction RandomLoopWithDelayAction( FExecuteAction::CreateSP( this, &FAmbientSoundDetails::CreateNewSoundCue, SOUNDCUE_LAYOUT_RANDOM_LOOP_WITH_DELAY ) );
180 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SoundCue_RandomLoopWithDelayLayout", "Random Loop with Delay"), LOCTEXT("SoundCue_RandomLoopWithDelayLayout_Tooltip", "Create a SoundCue with a Loop, a Delay, and a Random node"), FSlateIcon(), RandomLoopWithDelayAction )
182 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1025495"></a>

## FAmbientSoundDetails::CreateNewSoundCue

Source/Editor/DetailCustomizations/Private/AmbientSoundDetails.cpp, строка 185 · function

```
void FAmbientSoundDetails::CreateNewSoundCue(ESoundCueLayouts Layout)
```

AST · строки 185–297

```
188 Если ( AmbientSound.IsValid() )
190   Вызывает OnStopSoundClicked()
192   Объявляет — AAmbientSound* AS = AmbientSound.Get();
195   Объявляет — USoundCue* SoundCue = Cast<USoundCue>(AmbientSound->GetAudioComponent()->Sound);
196   Если (SoundCue && SoundCue->GetOuter() == AS)
198     Вызывает SoundCue->Rename(*MakeUniqueObjectName( GetTransientPackage(), USoundCue::StaticClass() ).ToString(), GetTransientPackage(), REN_DontCreateRedirectors)
201   Объявляет — int32 NodeColumn = 0;
202   Объявляет — USoundNode* PrevNode = NULL;
204   Записывает в SoundCue значение NewObject<USoundCue>(AS, FName(*AS->GetInternalSoundCueName()))
205   Записывает в AS->GetAudioComponent()->Sound значение SoundCue
206   Вызывает AS->GetAudioComponent()->PostEditChange()
208   Если (Layout == SOUNDCUE_LAYOUT_RANDOM_LOOP || Layout == SOUNDCUE_LAYOUT_RANDOM_LOOP_WITH_DELAY)
210     Объявляет — USoundNodeLooping* LoopingNode = SoundCue->ConstructSoundNode<USoundNodeLooping>();
211     Вызывает LoopingNode->CreateStartingConnectors()
212     Вызывает LoopingNode->PlaceNode(NodeColumn++, 0, 1)
214     Если (!PrevNode)
216       Записывает в SoundCue->FirstNode значение LoopingNode
218     Иначе
220       Вызывает check(PrevNode->ChildNodes.Num() > 0)
221       Записывает в PrevNode->ChildNodes[0] значение LoopingNode
223     Записывает в PrevNode значение LoopingNode
225     Если (Layout == SOUNDCUE_LAYOUT_RANDOM_LOOP_WITH_DELAY)
227       Объявляет — USoundNodeDelay* DelayNode = SoundCue->ConstructSoundNode<USoundNodeDelay>();
228       Вызывает DelayNode->CreateStartingConnectors()
229       Вызывает DelayNode->PlaceNode(NodeColumn++,0,1)
231       Если (!PrevNode)
233         Записывает в SoundCue->FirstNode значение DelayNode
235       Иначе
237         Вызывает check(PrevNode->ChildNodes.Num() > 0)
238         Записывает в PrevNode->ChildNodes[0] значение DelayNode
240       Записывает в PrevNode значение DelayNode
243     Объявляет — USoundNodeRandom* RandomNode = SoundCue->ConstructSoundNode<USoundNodeRandom>();
244     Вызывает RandomNode->CreateStartingConnectors()
245     Вызывает RandomNode->PlaceNode(NodeColumn++,0,1)
247     Если (!PrevNode)
249       Записывает в SoundCue->FirstNode значение RandomNode
251     Иначе
253       Вызывает check(PrevNode->ChildNodes.Num() > 0)
254       Записывает в PrevNode->ChildNodes[0] значение RandomNode
256     Записывает в PrevNode значение RandomNode
258   Иначе
258     Если (Layout == SOUNDCUE_LAYOUT_MIXER)
260       Объявляет — USoundNodeMixer* MixerNode = SoundCue->ConstructSoundNode<USoundNodeMixer>();
261       Вызывает MixerNode->CreateStartingConnectors()
262       Вызывает MixerNode->PlaceNode(NodeColumn++,0,1)
264       Если (!PrevNode)
266         Записывает в SoundCue->FirstNode значение MixerNode
268       Иначе
270         Вызывает check(PrevNode->ChildNodes.Num() > 0)
271         Записывает в PrevNode->ChildNodes[0] значение MixerNode
273       Записывает в PrevNode значение MixerNode
276   Если (PrevNode)
278     Объявляет — const int32 ChildCount = PrevNode->ChildNodes.Num();
279     Цикл — for (int32 ChildIndex = 0; ChildIndex < ChildCount; ++ChildIndex)
281       Объявляет — USoundNodeWavePlayer* PlayerNode = SoundCue->ConstructSoundNode<USoundNodeWavePlayer>();
282       Вызывает PlayerNode->PlaceNode(NodeColumn,ChildIndex,ChildCount)
284       Если (Layout == SOUNDCUE_LAYOUT_MIXER)
286         Записывает в PlayerNode->bLooping значение true
289       Записывает в PrevNode->ChildNodes[ChildIndex] значение PlayerNode
293   Вызывает SoundCue->LinkGraphNodesFromSoundNodes()
295   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(SoundCue)
```

<a id="sym-1025496"></a>

## FAmbientSoundDetails::OnPlaySoundClicked

Source/Editor/DetailCustomizations/Private/AmbientSoundDetails.cpp, строка 300 · function

```
FReply FAmbientSoundDetails::OnPlaySoundClicked()
```

AST · строки 300–312

```
302 Если ( AmbientSound.IsValid() )
304   Объявляет — USoundBase* Sound = AmbientSound.Get()->GetAudioComponent()->Sound;
305   Если (Sound)
307     Вызывает GEditor->PlayPreviewSound(Sound)
311 Возвращает FReply::Handled()
```

<a id="sym-1025497"></a>

## FAmbientSoundDetails::OnStopSoundClicked

Source/Editor/DetailCustomizations/Private/AmbientSoundDetails.cpp, строка 314 · function

```
FReply FAmbientSoundDetails::OnStopSoundClicked()
```

AST · строки 314–319

```
316 Вызывает GEditor->ResetPreviewAudioComponent()
318 Возвращает FReply::Handled()
```

<a id="sym-1025498"></a>

## FAmbientSoundDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/AmbientSoundDetails.h, строка 18 · prototype

```
TSharedRef<IDetailCustomization> FAmbientSoundDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025490)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1025499"></a>

## FAmbientSoundDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/AmbientSoundDetails.h, строка 30 · prototype

```
void FAmbientSoundDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025491)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1025500"></a>

## FAmbientSoundDetails::IsEditSoundCueEnabled

Source/Editor/DetailCustomizations/Private/AmbientSoundDetails.h, строка 32 · prototype

```
bool FAmbientSoundDetails::IsEditSoundCueEnabled() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025492)

<a id="sym-1025501"></a>

## FAmbientSoundDetails::OnEditSoundCueClicked

Source/Editor/DetailCustomizations/Private/AmbientSoundDetails.h, строка 34 · prototype

```
FReply FAmbientSoundDetails::OnEditSoundCueClicked()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025493)

<a id="sym-1025502"></a>

## FAmbientSoundDetails::OnPlaySoundClicked

Source/Editor/DetailCustomizations/Private/AmbientSoundDetails.h, строка 35 · prototype

```
FReply FAmbientSoundDetails::OnPlaySoundClicked()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025496)

<a id="sym-1025503"></a>

## FAmbientSoundDetails::OnStopSoundClicked

Source/Editor/DetailCustomizations/Private/AmbientSoundDetails.h, строка 36 · prototype

```
FReply FAmbientSoundDetails::OnStopSoundClicked()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025497)

<a id="sym-1025504"></a>

## FAmbientSoundDetails::OnGetSoundCueTemplates

Source/Editor/DetailCustomizations/Private/AmbientSoundDetails.h, строка 38 · prototype

```
TSharedRef<SWidget> FAmbientSoundDetails::OnGetSoundCueTemplates()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025494)

<a id="sym-1025505"></a>

## FAmbientSoundDetails::CreateNewSoundCue

Source/Editor/DetailCustomizations/Private/AmbientSoundDetails.h, строка 40 · prototype

```
void FAmbientSoundDetails::CreateNewSoundCue(ESoundCueLayouts Layout)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025495)

<a id="sym-1025506"></a>

## FAnimationSegmentViewportClient::FAnimationSegmentViewportClient

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 71 · function

```
FAnimationSegmentViewportClient::FAnimationSegmentViewportClient(FAdvancedPreviewScene & InPreviewScene,const TWeakPtr<SEditorViewport> & InEditorViewportWidget)
```

AST · строки 71–91

```
72 Инициализирует — : FEditorViewportClient(nullptr, &InPreviewScene, InEditorViewportWidget)
74 Вызывает SetViewMode(VMI_Lit)
77 Вызывает EngineShowFlags.SetCompositeEditorPrimitives(true)
78 Вызывает EngineShowFlags.DisableAdvancedFeatures()
80 Вызывает UpdateLighting()
83 Записывает в DrawHelper.bDrawPivot значение false
84 Записывает в DrawHelper.bDrawWorldBox значение false
85 Записывает в DrawHelper.bDrawKillZ значение false
86 Записывает в DrawHelper.bDrawGrid значение true
87 Записывает в DrawHelper.GridColorAxis значение FColor(70, 70, 70)
88 Записывает в DrawHelper.GridColorMajor значение FColor(40, 40, 40)
89 Записывает в DrawHelper.GridColorMinor значение FColor(20, 20, 20)
90 Записывает в DrawHelper.PerspectiveGridSize значение UE_OLD_HALF_WORLD_MAX1
```

<a id="sym-1025507"></a>

## FAnimationSegmentViewportClient::Tick

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 94 · function

```
void FAnimationSegmentViewportClient::Tick(float DeltaSeconds)
```

AST · строки 94–103

```
96 Вызывает FEditorViewportClient::Tick(DeltaSeconds)
99 Если (PreviewScene)
101   Вызывает PreviewScene->GetWorld()->Tick(LEVELTICK_All, DeltaSeconds)
```

<a id="sym-1025508"></a>

## FAnimationSegmentViewportClient::UpdateLighting

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 105 · function

```
void FAnimationSegmentViewportClient::UpdateLighting()
```

AST · строки 105–112

```
107 Объявляет — const USkeletalMeshEditorSettings* Options = GetDefault<USkeletalMeshEditorSettings>();
109 Вызывает PreviewScene->SetLightDirection(Options->AnimPreviewLightingDirection)
110 Вызывает PreviewScene->SetLightColor(Options->AnimPreviewDirectionalColor)
111 Вызывает PreviewScene->SetLightBrightness(Options->AnimPreviewLightBrightness)
```

<a id="sym-1025509"></a>

## FAnimationSegmentViewportClient::GetScene

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 115 · function

```
FSceneInterface * FAnimationSegmentViewportClient::GetScene() const
```

Возвращает результат PreviewScene->GetScene без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает PreviewScene->GetScene()
```

<a id="sym-1025510"></a>

## FAnimMontageSegmentDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 126 · function

```
TSharedRef<IDetailCustomization> FAnimMontageSegmentDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FAnimMontageSegmentDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает MakeShareable( new FAnimMontageSegmentDetails )
```

<a id="sym-1025511"></a>

## FAnimMontageSegmentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 131 · function

```
void FAnimMontageSegmentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 131–425

```
133 Объявляет — IDetailCategoryBuilder& SegmentCategory = DetailBuilder.EditCategory("Animation Segment", LOCTEXT("AnimationSegmentCategoryTitle", "Animation Segment") );
135 Записывает в AnimSegmentHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UEditorAnimSegment, AnimSegment))
136 Объявляет — TSharedPtr<IPropertyHandle> TargetPropertyHandle = AnimSegmentHandle->GetChildHandle("AnimReference");
137 Объявляет — FProperty* TargetProperty = TargetPropertyHandle->GetProperty();
139 Объявляет — const FObjectPropertyBase* ObjectProperty = CastFieldChecked<const FObjectPropertyBase>(TargetProperty);
141 Объявляет — IDetailPropertyRow& PropertyRow = SegmentCategory.AddProperty(TargetPropertyHandle);
143 Объявляет — TSharedPtr<SWidget> NameWidget;
144 Объявляет — TSharedPtr<SWidget> ValueWidget;
145 Объявляет — FDetailWidgetRow Row;
146 Вызывает PropertyRow.GetDefaultWidgets(NameWidget, ValueWidget, Row)
147 Вызывает PropertyRow.OverrideResetToDefault(FResetToDefaultOverride::Hide())
149 Вызывает SAssignNew(ValueWidget, SObjectPropertyEntryBox) .PropertyHandle(TargetPropertyHandle) .AllowedClass(ObjectProperty->PropertyClass) .AllowClear(false) .OnObjectChanged(this, &FAnimMontageSegmentDetails::SetAnimationAsset) .OnShouldFilterAsset(FOnShouldFilterAsset::CreateSP(this, &FAnimMontageSegmentDetails::OnShouldFilterAnimAsset))
156 Операция — PropertyRow.CustomWidget() .NameContent() .MinDesiredWidth(Row.NameWidget.MinWidth) .MaxDesiredWidth(Row.NameWidget.MaxWidth) [ NameWidget.ToSharedRef() ] .ValueContent() .MinDesiredWidth(Row.ValueWidget.MinWidth) .MaxDesiredWidth(Row.ValueWidget.MaxWidth) [ ValueWidget.ToSharedRef() ]
170 Объявляет — TWeakPtr<FAnimMontageSegmentDetails> WeakDetails = TWeakPtr<FAnimMontageSegmentDetails>(StaticCastSharedRef<FAnimMontageSegmentDetails>(AsShared()));
171 Если (AnimSegmentHandle.IsValid())
173   Записывает в AnimStartTimeProperty значение AnimSegmentHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimSegment, AnimStartTime))
175   Объявляет — IDetailPropertyRow& StartPropertyRow = SegmentCategory.AddProperty(AnimStartTimeProperty);
176   Операция — StartPropertyRow.CustomWidget() .NameContent() [ AnimStartTimeProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SNumericEntryBox<float>) .Font(DetailBuilder.GetDetailFont()) .AllowSpin(true) .MinSliderValue(0.f) .MinValue(0.f) .MaxSliderValue(this, &FAnimMontageSegmentDetails::GetAnimationAssetPlayLength) .MaxValue(this, &FAnimMontageSegmentDetails::GetAnimationAssetPlayLength) .Value(this, &FAnimMontageSegmentDetails::GetStartTime) .OnValueChanged(this, &FAnimMontageSegmentDetails::OnStartTimeChanged, ETextCommit::Default, true) .OnValueCommitted(this, &FAnimMontageSegmentDetails::OnStartTimeChanged, false) ]
195   Объявляет — FResetToDefaultOverride Handler = FResetToDefaultOverride::Create ( FIsResetToDefaultVisible::CreateLambda([this](TSharedPtr<IPropertyHandle> InAnimEndTimeProperty) { float Value = 0.f; if (InAnimEndTimeProperty->GetValue(Value) == FPropertyAccess::Success) { return !FMath::IsNearlyEqual(Value, GetAnimationAssetPlayLength().Get(Value)); } return false; }), FResetToDefaultHandler::CreateLambda([this](TSharedPtr<IPropertyHandle> InAnimEndTimeProperty) { InAnimEndTimeProperty->SetValue(GetAnimationAssetPlayLength().Get(0.f)); }) );
213   Записывает в AnimEndTimeProperty значение AnimSegmentHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimSegment, AnimEndTime))
214   Операция — SegmentCategory.AddProperty(AnimEndTimeProperty).CustomWidget() .NameContent() [ AnimEndTimeProperty->CreatePropertyNameWidget() ] .OverrideResetToDefault(Handler) .ValueContent() [ SNew(SNumericEntryBox<float>) .Font(DetailBuilder.GetDetailFont()) .AllowSpin(true) .MinSliderValue(0.f) .MinValue(0.f) .MaxSliderValue(this, &FAnimMontageSegmentDetails::GetAnimationAssetPlayLength) .MaxValue(this, &FAnimMontageSegmentDetails::GetAnimationAssetPlayLength) .Value(this, &FAnimMontageSegmentDetails::GetEndTime) .OnValueChanged(this, &FAnimMontageSegmentDetails::OnEndTimeChanged, ETextCommit::Default, true) .OnValueCommitted(this, &FAnimMontageSegmentDetails::OnEndTimeChanged, false) ]
234   Объявляет — const TSharedPtr<IPropertyHandle> AnimPlayRateProperty = AnimSegmentHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimSegment, AnimPlayRate));
236   Объявляет — IDetailPropertyRow& PlayRatePropertyRow = SegmentCategory.AddProperty(AnimPlayRateProperty);
238   Операция — PlayRatePropertyRow.CustomWidget() .NameContent() [ AnimPlayRateProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SNumericEntryBox<float>) .Font(DetailBuilder.GetDetailFont()) .AllowSpin(true) .MinSliderValue(-1.f) .MinValue(-32.f) .MaxSliderValue(1.f) .MaxValue(32.f) .Value(this, &FAnimMontageSegmentDetails::GetPlayRate) .OnValueChanged_Lambda([AnimPlayRateProperty](float InValue) { if(AnimPlayRateProperty.IsValid() && !FMath::IsNearlyZero(InValue)) { AnimPlayRateProperty->SetValue(InValue, EPropertyValueSetFlags::InteractiveChange); } }) .OnValueCommitted_Lambda([AnimPlayRateProperty](float InValue, ETextCommit::Type InCommitType) { if(AnimPlayRateProperty.IsValid() && !FMath::IsNearlyZero(InValue)) { AnimPlayRateProperty->SetValue(InValue); } }) ]
269   Объявляет — const TSharedPtr<IPropertyHandle> LoopingCountProperty = AnimSegmentHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimSegment, LoopingCount));
271   Объявляет — IDetailPropertyRow& LoopingPropertyRow = SegmentCategory.AddProperty(LoopingCountProperty);
273   Операция — LoopingPropertyRow.CustomWidget() .NameContent() [ LoopingCountProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SNumericEntryBox<int32>) .Font(DetailBuilder.GetDetailFont()) .AllowSpin(true) .MinSliderValue(1) .MinValue(1) .MaxSliderValue(4) .MaxValue(32) .Value_Lambda([WeakDetails] { if (const TSharedPtr<FAnimMontageSegmentDetails> SegmentDetails = WeakDetails.Pin()) { if(const FAnimSegment* AnimSegmentPtr = SegmentDetails->GetAnimationSegment()) { return AnimSegmentPtr->LoopingCount; } } return 0; }) .OnValueChanged_Lambda([LoopingCountProperty](int32 InValue) { if(LoopingCountProperty.IsValid() && InValue != 0) { LoopingCountProperty->SetValue(InValue, EPropertyValueSetFlags::InteractiveChange); } }) .OnValueCommitted_Lambda([LoopingCountProperty](int32 InValue, ETextCommit::Type InCommitType) { if(LoopingCountProperty.IsValid() && InValue != 0) { LoopingCountProperty->SetValue(InValue); } }) ]
315 Вызывает SegmentCategory.AddProperty(AnimSegmentHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimSegment, StartPos)))
317 Объявляет — const UAnimSequenceBase* AnimRef = GetAnimationAsset();
318 Объявляет — const USkeleton* Skeleton = AnimRef ? AnimRef->GetSkeleton() : nullptr;
320 Операция — SegmentCategory.AddCustomRow(FText::GetEmpty(), false) [ SNew(SAnimationSegmentViewport) .AnimRef(this, &FAnimMontageSegmentDetails::GetAnimationAsset) .StartTime(this, &FAnimMontageSegmentDetails::GetStartTime) .EndTime(this, &FAnimMontageSegmentDetails::GetEndTime) .PlayRate(this, &FAnimMontageSegmentDetails::GetPlayRate) .OnStartTimeChanged_Lambda([WeakDetails](float InValue, bool bInteractive) { if (const TSharedPtr<FAnimMontageSegmentDetails> SegmentDetails = WeakDetails.Pin()) { SegmentDetails->OnStartTimeChanged(InValue, ETextCommit::Default, bInteractive); } }) .OnEndTimeChanged_Lambda([WeakDetails](float InValue, bool bInteractive) { if (const TSharedPtr<FAnimMontageSegmentDetails> SegmentDetails = WeakDetails.Pin()) { SegmentDetails->OnEndTimeChanged(InValue, ETextCommit::Default, bInteractive); } }) ]
343 Объявляет — const TSharedPtr<IPropertyHandle> PlayLengthHandle = AnimSegmentHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimSegment, CachedPlayLength));
344 Вызывает PlayLengthHandle->MarkHiddenByCustomization()
345 Объявляет — IDetailCategoryBuilder& WarningCategory = DetailBuilder.EditCategory(TEXT("Warning"), LOCTEXT("WarningCategoryDisplayName", "Warning"), ECategoryPriority::Transform);
346 Вызывает WarningCategory.AddCustomRow(LOCTEXT("WarningCategoryDisplayName", "Warning")) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.f, 4.f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Warning) .Message_Lambda([this]() -> FText { const FAnimSegment* Segment = GetAnimationSegment(); static const FNumberFormattingOptions FormatOptions = FNumberFormattingOptions() .SetMinimumFractionalDigits(2) .SetMaximumFractionalDigits(2); return FText::Format(LOCTEXT("AnimSegmentLengthMismatchWarning", "Referenced Animation length has changed and mismatches with set Segment length. Animation length: {0}. Segment length: {1}."), FText::AsNumber(Segment->GetAnimReference()->GetPlayLength(), &FormatOptions), FText::AsNumber(Segment->CachedPlayLength, &FormatOptions)); }) [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(SButton) .OnClicked_Lambda([this, PlayLengthHandle]() { if (PlayLengthHandle.IsValid()) { if (const FAnimSegment* AnimSegment = GetAnimationSegment()) { if(const IAnimationDataModel* DataModel = AnimSegment->GetAnimReference()->GetDataModel()) { const float NewPlayLength = static_cast<float>(DataModel->GetPlayLength()); PlayLengthHandle->SetValue(NewPlayLength); } } } return FReply::Handled(); }) .TextStyle(FAppStyle::Get(), "NormalText") .Text(LOCTEXT("KeepSegmentLengthButtonText", "Keep Segment Length")) .ToolTipText(LOCTEXT("KeepSegmentLengthButtonToolTip", "This will update the cached Animation Asset length with its current value while keeping the Segment Length the same.")) .HAlign(EHorizontalAlignment::HAlign_Center) ] +SVerticalBox::Slot() [ SNew(SButton) .OnClicked_Lambda([this]() { if (AnimEndTimeProperty.IsValid()) { if (const FAnimSegment* AnimSegment = GetAnimationSegment()) { if(const IAnimationDataModel* DataModel = AnimSegment->GetAnimReference()->GetDataModel()) { const float NewPlayLength = static_cast<float>(DataModel->GetPlayLength()); AnimEndTimeProperty->SetValue(NewPlayLength); } } } return FReply::Handled(); }) .TextStyle(FAppStyle::Get(), "NormalText") .Text(LOCTEXT("SyncWithAnimLengthButtonText", "Sync with Animation Length")) .ToolTipText(LOCTEXT("SyncWithAnimLengthButtonToolTip", "This will update the Segment Length to match the Animation Asset length its current value.")) .HAlign(EHorizontalAlignment::HAlign_Center) ] ] ] ] .Visibility(TAttribute<EVisibility>::CreateLambda([this]() -> EVisibility { if (GetAnimationSegment() && GetAnimationSegment()->IsPlayLengthOutOfDate()) { return EVisibility::Visible; } return EVisibility::Collapsed; }))
```

<a id="sym-1025512"></a>

## FAnimMontageSegmentDetails::CustomizeDetails::__anonecf9acad0102

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 198 · function

```
FAnimMontageSegmentDetails::CustomizeDetails::__anonecf9acad0102(TSharedPtr<IPropertyHandle> InAnimEndTimeProperty)
```

Лямбда AST · строки 198–206

```
197 Захват лямбды — [this]
199 Объявляет — float Value = 0.f;
200 Если (InAnimEndTimeProperty->GetValue(Value) == FPropertyAccess::Success)
202   Возвращает !FMath::IsNearlyEqual(Value, GetAnimationAssetPlayLength().Get(Value))
205 Возвращает false
```

<a id="sym-1025513"></a>

## FAnimMontageSegmentDetails::CustomizeDetails::__anonecf9acad0202

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 208 · function

```
FAnimMontageSegmentDetails::CustomizeDetails::__anonecf9acad0202(TSharedPtr<IPropertyHandle> InAnimEndTimeProperty)
```

Лямбда AST · строки 208–210

```
207 Захват лямбды — [this]
209 Вызывает InAnimEndTimeProperty->SetValue(GetAnimationAssetPlayLength().Get(0.f))
```

<a id="sym-1025514"></a>

## FAnimMontageSegmentDetails::CustomizeDetails::__anonecf9acad0302

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 254 · function

```
FAnimMontageSegmentDetails::CustomizeDetails::__anonecf9acad0302(float InValue)
```

Лямбда AST · строки 254–259

```
253 Захват лямбды — [AnimPlayRateProperty]
255 Если (AnimPlayRateProperty.IsValid() && !FMath::IsNearlyZero(InValue))
257   Вызывает AnimPlayRateProperty->SetValue(InValue, EPropertyValueSetFlags::InteractiveChange)
```

<a id="sym-1025515"></a>

## FAnimMontageSegmentDetails::CustomizeDetails::__anonecf9acad0402

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 261 · function

```
FAnimMontageSegmentDetails::CustomizeDetails::__anonecf9acad0402(float InValue, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 261–266

```
260 Захват лямбды — [AnimPlayRateProperty]
262 Если (AnimPlayRateProperty.IsValid() && !FMath::IsNearlyZero(InValue))
264   Вызывает AnimPlayRateProperty->SetValue(InValue)
```

<a id="sym-1025516"></a>

## FAnimMontageSegmentDetails::CustomizeDetails::__anonecf9acad0502

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 288 · function

```
FAnimMontageSegmentDetails::CustomizeDetails::__anonecf9acad0502
```

Лямбда AST · строки 288–297

```
287 Захват лямбды — [WeakDetails]
289 Если (const TSharedPtr<FAnimMontageSegmentDetails> SegmentDetails = WeakDetails.Pin())
291   Если (const FAnimSegment* AnimSegmentPtr = SegmentDetails->GetAnimationSegment())
293     Возвращает AnimSegmentPtr->LoopingCount
296 Возвращает 0
```

<a id="sym-1025517"></a>

## FAnimMontageSegmentDetails::CustomizeDetails::__anonecf9acad0602

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 299 · function

```
FAnimMontageSegmentDetails::CustomizeDetails::__anonecf9acad0602(int32 InValue)
```

Лямбда AST · строки 299–304

```
298 Захват лямбды — [LoopingCountProperty]
300 Если (LoopingCountProperty.IsValid() && InValue != 0)
302   Вызывает LoopingCountProperty->SetValue(InValue, EPropertyValueSetFlags::InteractiveChange)
```

<a id="sym-1025518"></a>

## FAnimMontageSegmentDetails::CustomizeDetails::__anonecf9acad0702

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 306 · function

```
FAnimMontageSegmentDetails::CustomizeDetails::__anonecf9acad0702(int32 InValue, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 306–311

```
305 Захват лямбды — [LoopingCountProperty]
307 Если (LoopingCountProperty.IsValid() && InValue != 0)
309   Вызывает LoopingCountProperty->SetValue(InValue)
```

<a id="sym-1025519"></a>

## FAnimMontageSegmentDetails::CustomizeDetails::__anonecf9acad0802

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 328 · function

```
FAnimMontageSegmentDetails::CustomizeDetails::__anonecf9acad0802(float InValue, bool bInteractive)
```

Лямбда AST · строки 328–333

```
327 Захват лямбды — [WeakDetails]
329 Если (const TSharedPtr<FAnimMontageSegmentDetails> SegmentDetails = WeakDetails.Pin())
331   Вызывает SegmentDetails->OnStartTimeChanged(InValue, ETextCommit::Default, bInteractive)
```

<a id="sym-1025520"></a>

## FAnimMontageSegmentDetails::CustomizeDetails::__anonecf9acad0902

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 335 · function

```
FAnimMontageSegmentDetails::CustomizeDetails::__anonecf9acad0902(float InValue, bool bInteractive)
```

Лямбда AST · строки 335–340

```
334 Захват лямбды — [WeakDetails]
336 Если (const TSharedPtr<FAnimMontageSegmentDetails> SegmentDetails = WeakDetails.Pin())
338   Вызывает SegmentDetails->OnEndTimeChanged(InValue, ETextCommit::Default, bInteractive)
```

<a id="sym-1025521"></a>

## FAnimMontageSegmentDetails::CustomizeDetails::__anonecf9acad0a02

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 355 · function

```
FText FAnimMontageSegmentDetails::CustomizeDetails::__anonecf9acad0a02()
```

Лямбда AST · строки 355–362

```
354 Захват лямбды — [this]
356 Объявляет — const FAnimSegment* Segment = GetAnimationSegment();
357 Объявляет — static const FNumberFormattingOptions FormatOptions = FNumberFormattingOptions() .SetMinimumFractionalDigits(2) .SetMaximumFractionalDigits(2);
361 Возвращает FText::Format(LOCTEXT("AnimSegmentLengthMismatchWarning", "Referenced Animation length has changed and mismatches with set Segment length. Animation length: {0}. Segment length: {1}."), FText::AsNumber(Segment->GetAnimReference()->GetPlayLength(), &FormatOptions), FText::AsNumber(Segment->CachedPlayLength, &FormatOptions))
```

<a id="sym-1025522"></a>

## FAnimMontageSegmentDetails::CustomizeDetails::__anonecf9acad0b02

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 369 · function

```
FAnimMontageSegmentDetails::CustomizeDetails::__anonecf9acad0b02()
```

Лямбда AST · строки 369–383

```
368 Захват лямбды — [this, PlayLengthHandle]
370 Если (PlayLengthHandle.IsValid())
372   Если (const FAnimSegment* AnimSegment = GetAnimationSegment())
374     Если (const IAnimationDataModel* DataModel = AnimSegment->GetAnimReference()->GetDataModel())
376       Объявляет — const float NewPlayLength = static_cast<float>(DataModel->GetPlayLength());
377       Вызывает PlayLengthHandle->SetValue(NewPlayLength)
382 Возвращает FReply::Handled()
```

<a id="sym-1025523"></a>

## FAnimMontageSegmentDetails::CustomizeDetails::__anonecf9acad0c02

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 393 · function

```
FAnimMontageSegmentDetails::CustomizeDetails::__anonecf9acad0c02()
```

Лямбда AST · строки 393–407

```
392 Захват лямбды — [this]
394 Если (AnimEndTimeProperty.IsValid())
396   Если (const FAnimSegment* AnimSegment = GetAnimationSegment())
398     Если (const IAnimationDataModel* DataModel = AnimSegment->GetAnimReference()->GetDataModel())
400       Объявляет — const float NewPlayLength = static_cast<float>(DataModel->GetPlayLength());
401       Вызывает AnimEndTimeProperty->SetValue(NewPlayLength)
406 Возвращает FReply::Handled()
```

<a id="sym-1025524"></a>

## FAnimMontageSegmentDetails::CustomizeDetails::__anonecf9acad0d02

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 417 · function

```
EVisibility FAnimMontageSegmentDetails::CustomizeDetails::__anonecf9acad0d02()
```

Лямбда AST · строки 417–424

```
416 Захват лямбды — [this]
418 Если (GetAnimationSegment() && GetAnimationSegment()->IsPlayLengthOutOfDate())
420   Возвращает EVisibility::Visible
423 Возвращает EVisibility::Collapsed
```

<a id="sym-1025525"></a>

## FAnimMontageSegmentDetails::OnShouldFilterAnimAsset

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 427 · function

```
bool FAnimMontageSegmentDetails::OnShouldFilterAnimAsset(const FAssetData & AssetData) const
```

AST · строки 427–430

```
429 Возвращает AssetData.GetClass() == UAnimMontage::StaticClass()
```

<a id="sym-1025526"></a>

## FAnimMontageSegmentDetails::GetAnimationAsset

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 432 · function

```
const UAnimSequenceBase * FAnimMontageSegmentDetails::GetAnimationAsset() const
```

AST · строки 432–440

```
434 Если (const FAnimSegment* AnimSegment = GetAnimationSegment())
436   Возвращает AnimSegment->GetAnimReference().Get()
439 Возвращает nullptr
```

<a id="sym-1025527"></a>

## FAnimMontageSegmentDetails::SetAnimationAsset

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 442 · function

```
void FAnimMontageSegmentDetails::SetAnimationAsset(const FAssetData & InAssetData)
```

AST · строки 442–449

```
444 Если (FAnimSegment* AnimSegment = GetAnimationSegment())
446   Объявляет — UAnimSequenceBase* AnimSequenceBase = Cast<UAnimSequenceBase>(InAssetData.GetAsset());
447   Вызывает AnimSegment->SetAnimReference(AnimSequenceBase)
```

<a id="sym-1025528"></a>

## FAnimMontageSegmentDetails::OnStartTimeChanged

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 451 · function

```
void FAnimMontageSegmentDetails::OnStartTimeChanged(float InValue,ETextCommit::Type InCommitType,bool bInteractive)
```

AST · строки 451–458

```
453 Если (FAnimSegment* AnimSegment = GetAnimationSegment())
455   Объявляет — const float ValueToSet = FMath::Min(AnimSegment->AnimEndTime, InValue);
456   Вызывает AnimStartTimeProperty->SetValue(ValueToSet, bInteractive ? EPropertyValueSetFlags::InteractiveChange : EPropertyValueSetFlags::DefaultFlags)
```

<a id="sym-1025529"></a>

## FAnimMontageSegmentDetails::GetStartTime

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 460 · function

```
TOptional<float> FAnimMontageSegmentDetails::GetStartTime() const
```

AST · строки 460–470

```
462 Объявляет — TOptional<float> TimeValue;
464 Если (const FAnimSegment* AnimSegment = GetAnimationSegment())
466   Записывает в TimeValue значение AnimSegment->AnimStartTime
469 Возвращает TimeValue
```

<a id="sym-1025530"></a>

## FAnimMontageSegmentDetails::OnEndTimeChanged

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 472 · function

```
void FAnimMontageSegmentDetails::OnEndTimeChanged(float InValue,ETextCommit::Type InCommitType,bool bInteractive)
```

AST · строки 472–479

```
474 Если (FAnimSegment* AnimSegment = GetAnimationSegment())
476   Объявляет — const float ValueToSet = FMath::Max(AnimSegment->AnimStartTime, InValue);
477   Вызывает AnimEndTimeProperty->SetValue(ValueToSet, bInteractive ? EPropertyValueSetFlags::InteractiveChange : EPropertyValueSetFlags::DefaultFlags)
```

<a id="sym-1025531"></a>

## FAnimMontageSegmentDetails::GetEndTime

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 481 · function

```
TOptional<float> FAnimMontageSegmentDetails::GetEndTime() const
```

AST · строки 481–490

```
483 Объявляет — TOptional<float> TimeValue;
484 Если (const FAnimSegment* AnimSegment = GetAnimationSegment())
486   Записывает в TimeValue значение AnimSegment->AnimEndTime
489 Возвращает TimeValue
```

<a id="sym-1025532"></a>

## FAnimMontageSegmentDetails::GetPlayRate

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 492 · function

```
TOptional<float> FAnimMontageSegmentDetails::GetPlayRate() const
```

AST · строки 492–501

```
494 Объявляет — TOptional<float> Value;
495 Если (const FAnimSegment* AnimSegment = GetAnimationSegment())
497   Записывает в Value значение AnimSegment->AnimPlayRate
500 Возвращает Value
```

<a id="sym-1025533"></a>

## FAnimMontageSegmentDetails::GetAnimationSegment

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 503 · function

```
FAnimSegment * FAnimMontageSegmentDetails::GetAnimationSegment() const
```

AST · строки 503–522

```
505 Если (AnimSegmentHandle.IsValid())
507   Объявляет — void* Data;
508   Объявляет — const FPropertyAccess::Result Result = AnimSegmentHandle->GetValueData(Data);
509   Если (Result == FPropertyAccess::MultipleValues)
511     Возвращает nullptr
514   Если (Result == FPropertyAccess::Success)
516     Объявляет — FAnimSegment* AnimSegment = reinterpret_cast<FAnimSegment*>(Data);
517     Возвращает AnimSegment
521 Возвращает nullptr
```

<a id="sym-1025534"></a>

## FAnimMontageSegmentDetails::CanEditSegmentProperties

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 524 · function

```
bool FAnimMontageSegmentDetails::CanEditSegmentProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 524–527

```
526 Возвращает true
```

<a id="sym-1025535"></a>

## FAnimMontageSegmentDetails::GetAnimationAssetPlayLength

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 529 · function

```
TOptional<float> FAnimMontageSegmentDetails::GetAnimationAssetPlayLength() const
```

AST · строки 529–539

```
531 Объявляет — TOptional<float> Value;
533 Если (const UAnimSequenceBase* SequenceBase = GetAnimationAsset())
535   Записывает в Value значение SequenceBase->GetPlayLength()
538 Возвращает Value
```

<a id="sym-1025536"></a>

## SAnimationSegmentViewport::~SAnimationSegmentViewport

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 544 · function

```
SAnimationSegmentViewport::~SAnimationSegmentViewport()
```

AST · строки 544–558

```
547 Если (PreviewComponent)
549   Цикл — for (int32 I=PreviewComponent->GetAttachChildren().Num()-1; I >= 0; --I) // Iterate backwards because CleanupComponent will remove from AttachChildren
554     Вызывает CleanupComponent(PreviewComponent->GetAttachChildren()[I])
556   Вызывает check(PreviewComponent->GetAttachChildren().Num() == 0)
```

<a id="sym-1025537"></a>

## SAnimationSegmentViewport::CleanupComponent

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 560 · function

```
void SAnimationSegmentViewport::CleanupComponent(USceneComponent * Component)
```

AST · строки 560–572

```
562 Если (Component)
564   Цикл — for (int32 I = Component->GetAttachChildren().Num() - 1; I >= 0; --I) // Iterate backwards because CleanupComponent will remove from AttachChildren
566     Вызывает CleanupComponent(Component->GetAttachChildren()[I])
568   Вызывает check(Component->GetAttachChildren().Num() == 0)
570   Вызывает Component->DestroyComponent()
```

<a id="sym-1025538"></a>

## SAnimationSegmentViewport::SAnimationSegmentViewport

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 574 · function

```
SAnimationSegmentViewport::SAnimationSegmentViewport()
```

AST · строки 574–577

```
575 Инициализирует — : CurrentAnimSequenceBase(nullptr), AdvancedPreviewScene(FPreviewScene::ConstructionValues())
576 Пустое тело функции.
```

<a id="sym-1025539"></a>

## SAnimationSegmentViewport::Construct

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 579 · function

```
void SAnimationSegmentViewport::Construct(const FArguments & InArgs)
```

AST · строки 579–645

```
581 Записывает в AnimationRefAttribute значение InArgs._AnimRef
582 Записывает в StartTimeAttribute значение InArgs._StartTime
583 Записывает в EndTimeAttribute значение InArgs._EndTime
584 Записывает в PlayRateAttribute значение InArgs._PlayRate
585 Записывает в OnStartTimeChanged значение InArgs._OnStartTimeChanged
586 Записывает в OnEndTimeChanged значение InArgs._OnEndTimeChanged
588 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .HAlign(HAlign_Center) .AutoHeight() [ SAssignNew(Description, STextBlock) .Text(LOCTEXT("DefaultViewportLabel", "Default View")) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] +SVerticalBox::Slot() .FillHeight(1) .HAlign(HAlign_Center) [ SNew( SBorder ) .HAlign(HAlign_Center) [ SAssignNew( ViewportWidget, SViewport ) .EnableGammaCorrection( false ) ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SAnimationSegmentScrubPanel) .ViewInputMin(this, &SAnimationSegmentViewport::GetViewMinInput) .ViewInputMax(this, &SAnimationSegmentViewport::GetViewMaxInput) .PreviewInstance(this, &SAnimationSegmentViewport::GetPreviewInstance) .DraggableBars(this, &SAnimationSegmentViewport::GetBars) .OnBarDrag(this, &SAnimationSegmentViewport::OnBarDrag, true) .OnBarCommit(this, &SAnimationSegmentViewport::OnBarDrag, false) .bAllowZoom(true) ] ]
628 Записывает в LevelViewportClient значение MakeShareable( new FAnimationSegmentViewportClient(AdvancedPreviewScene) )
630 Записывает в LevelViewportClient->ViewportType значение LVT_Perspective
631 Записывает в LevelViewportClient->bSetListenerPosition значение false
632 Вызывает LevelViewportClient->SetViewLocation( EditorViewportDefs::DefaultPerspectiveViewLocation )
633 Вызывает LevelViewportClient->SetViewRotation( EditorViewportDefs::DefaultPerspectiveViewRotation )
635 Записывает в SceneViewport значение FSceneViewport::Create(LevelViewportClient, ViewportWidget)
636 Вызывает LevelViewportClient->SetRealtime( true )
637 Вызывает LevelViewportClient->VisibilityDelegate.BindSP( this, &SAnimationSegmentViewport::IsVisible )
638 Вызывает LevelViewportClient->SetViewMode( VMI_Lit )
640 Записывает в PreviewComponent значение NewObject<UDebugSkelMeshComponent>()
641 Записывает в PreviewComponent->VisibilityBasedAnimTickOption значение EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones
642 Вызывает AdvancedPreviewScene.AddComponent(PreviewComponent, FTransform::Identity)
644 Вызывает InitSkeleton()
```

<a id="sym-1025540"></a>

## SAnimationSegmentViewport::InitSkeleton

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 647 · function

```
void SAnimationSegmentViewport::InitSkeleton()
```

AST · строки 647–674

```
649 Объявляет — UAnimSequenceBase* AnimSequenceBase = const_cast<UAnimSequenceBase*>(AnimationRefAttribute.Get());
650 Если (PreviewComponent && AnimSequenceBase && AnimSequenceBase != CurrentAnimSequenceBase)
652   Объявляет — USkeleton* Skeleton = AnimSequenceBase->GetSkeleton();
653   Объявляет — USkeletalMesh* PreviewMesh = Skeleton ? Skeleton->GetAssetPreviewMesh(AnimSequenceBase) : nullptr;
654   Если (Skeleton && PreviewMesh)
656     Объявляет — UAnimSingleNodeInstance* Preview = PreviewComponent->PreviewInstance;
657     Если ((Preview == nullptr || Preview->GetCurrentAsset() != AnimSequenceBase) || (PreviewComponent->GetSkeletalMeshAsset() != PreviewMesh))
659       Объявляет — const float PlayRate = PlayRateAttribute.Get().Get(1.f);
661       Вызывает PreviewComponent->SetSkeletalMesh(PreviewMesh)
662       Вызывает PreviewComponent->EnablePreview(true, AnimSequenceBase)
663       Вызывает PreviewComponent->PreviewInstance->SetLooping(true)
664       Вызывает PreviewComponent->SetPlayRate(PlayRate)
667       Объявляет — const FVector NewPosition = LevelViewportClient->GetViewLocation().GetSafeNormal();
668       Вызывает LevelViewportClient->SetViewLocation(NewPosition * (PreviewMesh->GetImportedBounds().SphereRadius*1.5f))
670       Записывает в CurrentAnimSequenceBase значение AnimSequenceBase
```

<a id="sym-1025541"></a>

## SAnimationSegmentViewport::Tick

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 676 · function

```
void SAnimationSegmentViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 676–718

```
678 Объявляет — class UDebugSkelMeshComponent* Component = PreviewComponent;
679 Объявляет — const FString TargetSkeletonName = CurrentAnimSequenceBase && CurrentAnimSequenceBase->GetSkeleton() ? CurrentAnimSequenceBase->GetSkeleton()->GetName() : TEXT("None");
680 Если (Component != nullptr)
683   Вызывает InitSkeleton()
685   Объявляет — const float Start = StartTimeAttribute.Get().Get(0.f);
686   Объявляет — const float End = EndTimeAttribute.Get().Get(0.f);
687   Объявляет — const float PlayRate = PlayRateAttribute.Get().Get(0.f);
689   Если (Component->PreviewInstance && (Component->PreviewInstance->GetCurrentTime() > End || Component->PreviewInstance->GetCurrentTime() < Start))
691     Объявляет — const float NewStart = PlayRate > 0.f ? Start : End;
692     Вызывает Component->PreviewInstance->SetPosition(NewStart, false)
695   Вызывает Component->SetPlayRate(PlayRate)
697   Если (Component->IsPreviewOn())
699     Вызывает Description->SetText(FText::Format( LOCTEXT("Previewing", "Previewing {0}"), FText::FromString(Component->GetPreviewText()) ))
701   Иначе
701     Если (Component->AnimClass)
703       Вызывает Description->SetText(FText::Format( LOCTEXT("Previewing", "Previewing {0}"), FText::FromString(Component->AnimClass->GetName()) ))
705     Иначе
705       Если (Component->GetSkeletalMeshAsset() == NULL)
707         Вызывает Description->SetText(FText::Format( LOCTEXT("NoMeshFound", "No skeletal mesh found for skeleton '{0}'"), FText::FromString(TargetSkeletonName) ))
709       Иначе
711         Вызывает Description->SetText(LOCTEXT("Default", "Default"))
714 Иначе
716   Вызывает Description->SetText(FText::Format( LOCTEXT("NoMeshFound", "No skeletal mesh found for skeleton '{0}'"), FText::FromString(TargetSkeletonName) ))
```

<a id="sym-1025542"></a>

## SAnimationSegmentViewport::RefreshViewport

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 720 · function

```
void SAnimationSegmentViewport::RefreshViewport()
```

AST · строки 720–722

```
721 Пустое тело функции.
```

<a id="sym-1025543"></a>

## SAnimationSegmentViewport::IsVisible

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 724 · function

```
bool SAnimationSegmentViewport::IsVisible() const
```

Возвращает результат ViewportWidget.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 724–727

```
726 Возвращает ViewportWidget.IsValid()
```

<a id="sym-1025544"></a>

## SAnimationSegmentViewport::GetViewMinInput

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 729 · function

```
float SAnimationSegmentViewport::GetViewMinInput() const
```

AST · строки 729–744

```
731 Если (PreviewComponent != NULL)
733   Если (PreviewComponent->PreviewInstance != NULL)
735     Возвращает 0.0f
737   Иначе
737     Если (PreviewComponent->GetAnimInstance() != NULL)
739       Возвращает FMath::Max(static_cast<float>(PreviewComponent->GetAnimInstance()->LifeTimer - 30.0), 0.0f)
743 Возвращает 0.f
```

<a id="sym-1025545"></a>

## SAnimationSegmentViewport::GetViewMaxInput

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 746 · function

```
float SAnimationSegmentViewport::GetViewMaxInput() const
```

AST · строки 746–761

```
748 Если (PreviewComponent != NULL)
750   Если (PreviewComponent->PreviewInstance != NULL)
752     Возвращает PreviewComponent->PreviewInstance->GetLength()
754   Иначе
754     Если (PreviewComponent->GetAnimInstance() != NULL)
756       Возвращает static_cast<float>(PreviewComponent->GetAnimInstance()->LifeTimer)
760 Возвращает 0.f
```

<a id="sym-1025546"></a>

## SAnimationSegmentViewport::GetBars

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 763 · function

```
TArray<float> SAnimationSegmentViewport::GetBars() const
```

AST · строки 763–773

```
765 Объявляет — const float Start = StartTimeAttribute.Get().Get(0.f);
766 Объявляет — const float End = EndTimeAttribute.Get().Get(0.f);
768 Объявляет — TArray<float> Bars;
769 Вызывает Bars.Add(Start)
770 Вызывает Bars.Add(End)
772 Возвращает Bars
```

<a id="sym-1025547"></a>

## SAnimationSegmentViewport::OnBarDrag

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 775 · function

```
void SAnimationSegmentViewport::OnBarDrag(int32 Index,float Position,bool bInteractive)
```

AST · строки 775–785

```
777 Если (Index==0)
779   Вызывает OnStartTimeChanged.ExecuteIfBound(Position, bInteractive)
781 Иначе
781   Если (Index==1)
783     Вызывает OnEndTimeChanged.ExecuteIfBound(Position, bInteractive)
```

<a id="sym-1025548"></a>

## SAnimationSegmentViewport::GetPreviewInstance

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 787 · function

```
UAnimSingleNodeInstance * SAnimationSegmentViewport::GetPreviewInstance() const
```

Выбирает возвращаемое выражение по условию PreviewComponent. При истинном условии вычисляется PreviewComponent->PreviewInstance, при ложном — NULL.

AST · строки 787–790

```
789 Возвращает PreviewComponent ? PreviewComponent->PreviewInstance : NULL
```

<a id="sym-1025549"></a>

## SAnimationSegmentScrubPanel::Construct

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 795 · function

```
void SAnimationSegmentScrubPanel::Construct(const SAnimationSegmentScrubPanel::FArguments & InArgs)
```

AST · строки 795–831

```
797 Записывает в bSliderBeingDragged значение false
798 Записывает в PreviewInstance значение InArgs._PreviewInstance
799 Записывает в LockedSequence значение InArgs._LockedSequence
801 Операция — this->ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .FillWidth(1) .Padding( FMargin( 3.0f, 0.0f) ) [ SAssignNew(ScrubControlPanel, SScrubControlPanel) .IsEnabled(true) .Value(this, &SAnimationSegmentScrubPanel::GetScrubValue) .NumOfKeys(this, &SAnimationSegmentScrubPanel::GetNumOfFrames) .SequenceLength(this, &SAnimationSegmentScrubPanel::GetSequenceLength) .OnValueChanged(this, &SAnimationSegmentScrubPanel::OnValueChanged) .OnBeginSliderMovement(this, &SAnimationSegmentScrubPanel::OnBeginSliderMovement) .OnEndSliderMovement(this, &SAnimationSegmentScrubPanel::OnEndSliderMovement) .OnClickedForwardPlay(this, &SAnimationSegmentScrubPanel::OnClick_Forward) .OnGetPlaybackMode(this, &SAnimationSegmentScrubPanel::GetPlaybackMode) .ViewInputMin(InArgs._ViewInputMin) .ViewInputMax(InArgs._ViewInputMax) .bAllowZoom(InArgs._bAllowZoom) .IsRealtimeStreamingMode(this, &SAnimationSegmentScrubPanel::IsRealtimeStreamingMode) .DraggableBars(InArgs._DraggableBars) .OnBarDrag(InArgs._OnBarDrag) .OnBarCommit(InArgs._OnBarCommit) .OnTickPlayback(InArgs._OnTickPlayback) ] ]
```

<a id="sym-1025550"></a>

## SAnimationSegmentScrubPanel::~SAnimationSegmentScrubPanel

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 833 · function

```
SAnimationSegmentScrubPanel::~SAnimationSegmentScrubPanel()
```

AST · строки 833–836

```
834 Пустое тело функции.
```

<a id="sym-1025551"></a>

## SAnimationSegmentScrubPanel::OnClick_Forward

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 838 · function

```
FReply SAnimationSegmentScrubPanel::OnClick_Forward()
```

AST · строки 838–864

```
840 Объявляет — UAnimSingleNodeInstance* PreviewInst = GetPreviewInstance();
841 Если (PreviewInst)
843   Объявляет — bool bIsReverse = PreviewInst->IsReverse();
844   Объявляет — bool bIsPlaying = PreviewInst->IsPlaying();
846   Если (bIsReverse && bIsPlaying)
848     Вызывает PreviewInst->SetReverse(false)
851   Иначе
851     Если (bIsPlaying)
853       Вызывает PreviewInst->SetPlaying(false)
856     Иначе
858       Вызывает PreviewInst->SetReverse(false)
859       Вызывает PreviewInst->SetPlaying(true)
863 Возвращает FReply::Handled()
```

<a id="sym-1025552"></a>

## SAnimationSegmentScrubPanel::GetPlaybackMode

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 866 · function

```
EPlaybackMode::Type SAnimationSegmentScrubPanel::GetPlaybackMode() const
```

AST · строки 866–874

```
868 Объявляет — UAnimSingleNodeInstance* PreviewInst = GetPreviewInstance();
869 Если (PreviewInst && PreviewInst->IsPlaying())
871   Возвращает PreviewInst->IsReverse() ? EPlaybackMode::PlayingReverse : EPlaybackMode::PlayingForward
873 Возвращает EPlaybackMode::Stopped
```

<a id="sym-1025553"></a>

## SAnimationSegmentScrubPanel::IsRealtimeStreamingMode

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 876 · function

```
bool SAnimationSegmentScrubPanel::IsRealtimeStreamingMode() const
```

AST · строки 876–879

```
878 Возвращает GetPreviewInstance() == NULL
```

<a id="sym-1025554"></a>

## SAnimationSegmentScrubPanel::OnValueChanged

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 881 · function

```
void SAnimationSegmentScrubPanel::OnValueChanged(float NewValue)
```

AST · строки 881–887

```
883 Если (UAnimSingleNodeInstance* PreviewInst = GetPreviewInstance())
885   Вызывает PreviewInst->SetPosition(NewValue)
```

<a id="sym-1025555"></a>

## SAnimationSegmentScrubPanel::OnBeginSliderMovement

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 890 · function

```
void SAnimationSegmentScrubPanel::OnBeginSliderMovement()
```

AST · строки 890–898

```
892 Записывает в bSliderBeingDragged значение true
894 Если (UAnimSingleNodeInstance* PreviewInst = GetPreviewInstance())
896   Вызывает PreviewInst->SetPlaying(false)
```

<a id="sym-1025556"></a>

## SAnimationSegmentScrubPanel::OnEndSliderMovement

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 900 · function

```
void SAnimationSegmentScrubPanel::OnEndSliderMovement(float NewValue)
```

Выполняет присваивание bSliderBeingDragged из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 900–903

```
902 Записывает в bSliderBeingDragged значение false
```

<a id="sym-1025557"></a>

## SAnimationSegmentScrubPanel::AnimChanged

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 905 · function

```
void SAnimationSegmentScrubPanel::AnimChanged(UAnimationAsset * AnimAsset)
```

AST · строки 905–907

```
906 Пустое тело функции.
```

<a id="sym-1025558"></a>

## SAnimationSegmentScrubPanel::GetNumOfFrames

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 909 · function

```
uint32 SAnimationSegmentScrubPanel::GetNumOfFrames() const
```

AST · строки 909–928

```
911 Если (DoesSyncViewport())
913   Объявляет — UAnimSingleNodeInstance* PreviewInst = GetPreviewInstance();
914   Объявляет — float Length = PreviewInst->GetLength();
916   Объявляет — int32 NumKeys = (int32) (Length/0.0333f);
917   Если (PreviewInst->GetCurrentAsset() && PreviewInst->GetCurrentAsset()->IsA(UAnimSequenceBase::StaticClass()))
919     Записывает в NumKeys значение CastChecked<UAnimSequenceBase>(PreviewInst->GetCurrentAsset())->GetNumberOfSampledKeys()
921   Возвращает NumKeys
923 Иначе
923   Если (LockedSequence)
925     Возвращает LockedSequence->GetNumberOfSampledKeys()
927 Возвращает 1
```

<a id="sym-1025559"></a>

## SAnimationSegmentScrubPanel::GetSequenceLength

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 930 · function

```
float SAnimationSegmentScrubPanel::GetSequenceLength() const
```

AST · строки 930–941

```
932 Если (DoesSyncViewport())
934   Возвращает GetPreviewInstance()->GetLength()
936 Иначе
936   Если (LockedSequence)
938     Возвращает LockedSequence->GetPlayLength()
940 Возвращает 0.f
```

<a id="sym-1025560"></a>

## SAnimationSegmentScrubPanel::DoesSyncViewport

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 943 · function

```
bool SAnimationSegmentScrubPanel::DoesSyncViewport() const
```

AST · строки 943–948

```
945 Объявляет — UAnimSingleNodeInstance* PreviewInst = GetPreviewInstance();
947 Возвращает (( LockedSequence==NULL && PreviewInst ) || ( LockedSequence && PreviewInst && PreviewInst->GetCurrentAsset() == LockedSequence ))
```

<a id="sym-1025561"></a>

## SAnimationSegmentScrubPanel::GetPreviewInstance

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 950 · function

```
class:UAnimSingleNodeInstance * SAnimationSegmentScrubPanel::GetPreviewInstance() const
```

Возвращает результат PreviewInstance.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 950–953

```
952 Возвращает PreviewInstance.Get()
```

<a id="sym-1025562"></a>

## SAnimationSegmentScrubPanel::GetScrubValue

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 955 · function

```
float SAnimationSegmentScrubPanel::GetScrubValue() const
```

AST · строки 955–966

```
957 Если (DoesSyncViewport())
959   Объявляет — UAnimSingleNodeInstance* PreviewInst = GetPreviewInstance();
960   Если (PreviewInst)
962     Возвращает PreviewInst->GetCurrentTime()
965 Возвращает 0.f
```

<a id="sym-1025563"></a>

## SAnimationSegmentScrubPanel::ReplaceLockedSequence

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.cpp, строка 968 · function

```
void SAnimationSegmentScrubPanel::ReplaceLockedSequence(class UAnimSequenceBase * NewLockedSequence)
```

Выполняет присваивание LockedSequence из NewLockedSequence. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 968–971

```
970 Записывает в LockedSequence значение NewLockedSequence
```

<a id="sym-1025564"></a>

## FAnimMontageSegmentDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 41 · prototype

```
TSharedRef<IDetailCustomization> FAnimMontageSegmentDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025510)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1025565"></a>

## FAnimMontageSegmentDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 44 · prototype

```
void FAnimMontageSegmentDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025511)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1025566"></a>

## FAnimMontageSegmentDetails::OnShouldFilterAnimAsset

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 46 · prototype

```
bool FAnimMontageSegmentDetails::OnShouldFilterAnimAsset(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025525)

<a id="sym-1025567"></a>

## FAnimMontageSegmentDetails::GetAnimationAsset

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 48 · prototype

```
const UAnimSequenceBase * FAnimMontageSegmentDetails::GetAnimationAsset() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025526)

<a id="sym-1025568"></a>

## FAnimMontageSegmentDetails::GetAnimationSegment

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 49 · prototype

```
FAnimSegment * FAnimMontageSegmentDetails::GetAnimationSegment() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025533)

<a id="sym-1025569"></a>

## FAnimMontageSegmentDetails::CanEditSegmentProperties

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 50 · prototype

```
bool FAnimMontageSegmentDetails::CanEditSegmentProperties() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025534)

<a id="sym-1025570"></a>

## FAnimMontageSegmentDetails::SetAnimationAsset

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 52 · prototype

```
void FAnimMontageSegmentDetails::SetAnimationAsset(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025527)

<a id="sym-1025571"></a>

## FAnimMontageSegmentDetails::OnStartTimeChanged

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 53 · prototype

```
void FAnimMontageSegmentDetails::OnStartTimeChanged(float InValue,ETextCommit::Type InCommitType,bool bInteractive=false)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025528)

<a id="sym-1025572"></a>

## FAnimMontageSegmentDetails::OnEndTimeChanged

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 54 · prototype

```
void FAnimMontageSegmentDetails::OnEndTimeChanged(float InValue,ETextCommit::Type InCommitType,bool bInteractive=false)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025530)

<a id="sym-1025573"></a>

## FAnimMontageSegmentDetails::GetStartTime

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 56 · prototype

```
TOptional<float> FAnimMontageSegmentDetails::GetStartTime() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025529)

<a id="sym-1025574"></a>

## FAnimMontageSegmentDetails::GetEndTime

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 57 · prototype

```
TOptional<float> FAnimMontageSegmentDetails::GetEndTime() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025531)

<a id="sym-1025575"></a>

## FAnimMontageSegmentDetails::GetAnimationAssetPlayLength

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 58 · prototype

```
TOptional<float> FAnimMontageSegmentDetails::GetAnimationAssetPlayLength() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025535)

<a id="sym-1025576"></a>

## FAnimMontageSegmentDetails::GetPlayRate

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 59 · prototype

```
TOptional<float> FAnimMontageSegmentDetails::GetPlayRate() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025532)

<a id="sym-1025577"></a>

## SAnimationSegmentViewport::DECLARE_DELEGATE_TwoParams

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 73 · prototype

```
SAnimationSegmentViewport::DECLARE_DELEGATE_TwoParams(FOnValueChanged,float,bool)
```

Явное объявление · строки 73–73

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnValueChanged,float,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1025578"></a>

## SAnimationSegmentViewport::SLATE_BEGIN_ARGS

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 75 · function

```
SAnimationSegmentViewport::SLATE_BEGIN_ARGS(SAnimationSegmentViewport)
```

AST · строки 75–76

```
76 Пустое тело функции.
```

<a id="sym-1025579"></a>

## SAnimationSegmentViewport::SAnimationSegmentViewport

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 86 · prototype

```
SAnimationSegmentViewport::SAnimationSegmentViewport()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025538)

<a id="sym-1025580"></a>

## SAnimationSegmentViewport::~SAnimationSegmentViewport

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 87 · prototype

```
SAnimationSegmentViewport::~SAnimationSegmentViewport()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025536)

<a id="sym-1025581"></a>

## SAnimationSegmentViewport::Construct

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 89 · prototype

```
void SAnimationSegmentViewport::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025539)

<a id="sym-1025582"></a>

## SAnimationSegmentViewport::Tick

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 91 · prototype

```
void SAnimationSegmentViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025541)

<a id="sym-1025583"></a>

## SAnimationSegmentViewport::RefreshViewport

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 92 · prototype

```
void SAnimationSegmentViewport::RefreshViewport()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025542)

<a id="sym-1025584"></a>

## SAnimationSegmentViewport::InitSkeleton

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 95 · prototype

```
void SAnimationSegmentViewport::InitSkeleton()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025540)

<a id="sym-1025585"></a>

## SAnimationSegmentViewport::CleanupComponent

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 118 · prototype

```
void SAnimationSegmentViewport::CleanupComponent(USceneComponent * Component)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025537)

<a id="sym-1025586"></a>

## SAnimationSegmentViewport::IsVisible

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 119 · prototype

```
bool SAnimationSegmentViewport::IsVisible() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025543)

<a id="sym-1025587"></a>

## SAnimationSegmentViewport::GetViewMinInput

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 124 · prototype

```
float SAnimationSegmentViewport::GetViewMinInput() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025544)

Комментарий исходника

```
Get Min/Max Input of value *
```

<a id="sym-1025588"></a>

## SAnimationSegmentViewport::GetViewMaxInput

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 125 · prototype

```
float SAnimationSegmentViewport::GetViewMaxInput() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025545)

<a id="sym-1025589"></a>

## SAnimationSegmentViewport::GetPreviewInstance

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 127 · prototype

```
class:UAnimSingleNodeInstance * SAnimationSegmentViewport::GetPreviewInstance() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025548)

<a id="sym-1025590"></a>

## SAnimationSegmentViewport::GetBars

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 130 · prototype

```
TArray<float> SAnimationSegmentViewport::GetBars() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025546)

Комментарий исходника

```
Optional, additional values to draw on the timeline *
```

<a id="sym-1025591"></a>

## SAnimationSegmentViewport::OnBarDrag

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 131 · prototype

```
void SAnimationSegmentViewport::OnBarDrag(int32 index,float newPos,bool bInteractive)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025547)

<a id="sym-1025592"></a>

## SAnimationSegmentScrubPanel::SLATE_BEGIN_ARGS

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 144 · function

```
SAnimationSegmentScrubPanel::SLATE_BEGIN_ARGS(SAnimationSegmentScrubPanel)
```

AST · строки 144–146

```
145 Инициализирует — : _LockedSequence()
146 Пустое тело функции.
```

<a id="sym-1025593"></a>

## SAnimationSegmentScrubPanel::SLATE_ARGUMENT

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 148 · prototype

```
SAnimationSegmentScrubPanel::SLATE_ARGUMENT(UAnimSequenceBase *,LockedSequence)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
If you'd like to lock to one asset for this scrub control, give this*
```

<a id="sym-1025594"></a>

## SAnimationSegmentScrubPanel::~SAnimationSegmentScrubPanel

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 161 · prototype

```
SAnimationSegmentScrubPanel::~SAnimationSegmentScrubPanel()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025550)

<a id="sym-1025595"></a>

## SAnimationSegmentScrubPanel::ReplaceLockedSequence

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 163 · prototype

```
void SAnimationSegmentScrubPanel::ReplaceLockedSequence(class UAnimSequenceBase * NewLockedSequence)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025563)

<a id="sym-1025596"></a>

## SAnimationSegmentScrubPanel::OnClick_Forward

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 167 · prototype

```
FReply SAnimationSegmentScrubPanel::OnClick_Forward()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025551)

<a id="sym-1025597"></a>

## SAnimationSegmentScrubPanel::AnimChanged

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 172 · prototype

```
void SAnimationSegmentScrubPanel::AnimChanged(UAnimationAsset * AnimAsset)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025557)

<a id="sym-1025598"></a>

## SAnimationSegmentScrubPanel::OnValueChanged

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 174 · prototype

```
void SAnimationSegmentScrubPanel::OnValueChanged(float NewValue)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025554)

<a id="sym-1025599"></a>

## SAnimationSegmentScrubPanel::OnBeginSliderMovement

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 176 · prototype

```
void SAnimationSegmentScrubPanel::OnBeginSliderMovement()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025555)

Комментарий исходника

```
make sure viewport is freshes
```

<a id="sym-1025600"></a>

## SAnimationSegmentScrubPanel::OnEndSliderMovement

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 177 · prototype

```
void SAnimationSegmentScrubPanel::OnEndSliderMovement(float NewValue)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025556)

<a id="sym-1025601"></a>

## SAnimationSegmentScrubPanel::GetPlaybackMode

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 180 · prototype

```
EPlaybackMode::Type SAnimationSegmentScrubPanel::GetPlaybackMode() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025552)

<a id="sym-1025602"></a>

## SAnimationSegmentScrubPanel::IsRealtimeStreamingMode

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 181 · prototype

```
bool SAnimationSegmentScrubPanel::IsRealtimeStreamingMode() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025553)

<a id="sym-1025603"></a>

## SAnimationSegmentScrubPanel::GetScrubValue

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 183 · prototype

```
float SAnimationSegmentScrubPanel::GetScrubValue() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025562)

<a id="sym-1025604"></a>

## SAnimationSegmentScrubPanel::GetPreviewInstance

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 184 · prototype

```
class:UAnimSingleNodeInstance * SAnimationSegmentScrubPanel::GetPreviewInstance() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025561)

<a id="sym-1025605"></a>

## SAnimationSegmentScrubPanel::DoesSyncViewport

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 190 · prototype

```
bool SAnimationSegmentScrubPanel::DoesSyncViewport() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025560)

Комментарий исходника

```
Do I need to sync with viewport? *
```

<a id="sym-1025606"></a>

## SAnimationSegmentScrubPanel::GetNumOfFrames

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 191 · prototype

```
uint32 SAnimationSegmentScrubPanel::GetNumOfFrames() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025558)

<a id="sym-1025607"></a>

## SAnimationSegmentScrubPanel::GetSequenceLength

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 192 · prototype

```
float SAnimationSegmentScrubPanel::GetSequenceLength() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025559)

<a id="sym-1025608"></a>

## FAnimationSegmentViewportClient::FAnimationSegmentViewportClient

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 199 · prototype

```
FAnimationSegmentViewportClient::FAnimationSegmentViewportClient(FAdvancedPreviewScene & InPreviewScene,const TWeakPtr<SEditorViewport> & InEditorViewportWidget=nullptr)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025506)

<a id="sym-1025609"></a>

## FAnimationSegmentViewportClient::GetScene

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 202 · prototype

```
FSceneInterface * FAnimationSegmentViewportClient::GetScene() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025509)

Комментарий исходника

```
FlEditorViewportClient interface
```

<a id="sym-1025610"></a>

## FAnimationSegmentViewportClient::GetBackgroundColor

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 203 · function

```
FLinearColor FAnimationSegmentViewportClient::GetBackgroundColor() const
```

AST · строки 203–203

```
203 Возвращает FLinearColor::Black
```

<a id="sym-1025611"></a>

## FAnimationSegmentViewportClient::Tick

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 204 · prototype

```
void FAnimationSegmentViewportClient::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025507)

<a id="sym-1025612"></a>

## FAnimationSegmentViewportClient::UpdateLighting

Source/Editor/DetailCustomizations/Private/AnimMontageSegmentDetails.h, строка 207 · prototype

```
void FAnimationSegmentViewportClient::UpdateLighting()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025508)

<a id="sym-1025613"></a>

## FAnimSequenceDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 73 · function

```
TSharedRef<IDetailCustomization> FAnimSequenceDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FAnimSequenceDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает MakeShareable(new FAnimSequenceDetails)
```

<a id="sym-1025614"></a>

## FAnimSequenceDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 79 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FAnimSequenceDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST с фрагментами · строки 79–338

```
84 Объявляет — IDetailCategoryBuilder& AnimationCategory = DetailBuilder.EditCategory("Animation");
87 Записывает в RetargetSourceNameHandler значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UAnimSequence, RetargetSource))
88 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS RetargetSourceAssetHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UAnimSequence, RetargetSourceAsset));
90 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // first create profile combo list RetargetSourceComboList.Empty();
95 Вызывает RetargetSourceComboList.Add( MakeShareable( new FString (DEFAULT_RETARGET_SOURCE_NAME) ))
98 Объявляет — TSharedPtr<IPropertyHandle> SkeletonHanlder = DetailBuilder.GetProperty(TEXT("Skeleton"));
99 Объявляет — FName CurrentPoseName;
100 Вызывает ensure (RetargetSourceNameHandler->GetValue(CurrentPoseName) != FPropertyAccess::Fail)
103 Объявляет — USkeleton* Skeleton = NULL;
104 Вызывает SelectedAnimSequences.Reset()
105 Объявляет — TArray< TWeakObjectPtr<UObject> > SelectedObjectsList = DetailBuilder.GetSelectedObjects();
106 Цикл — for (auto SelectionIt = SelectedObjectsList.CreateIterator(); SelectionIt; ++SelectionIt)
108   Если (UAnimSequence* TestAnimSequence = Cast<UAnimSequence>(SelectionIt->Get()))
110     Вызывает SelectedAnimSequences.Add(TestAnimSequence)
115 Перебор — for (auto& It : SelectedAnimSequences)
118   Если (Skeleton && Skeleton != It->GetSkeleton())
121     Записывает в Skeleton значение NULL
122     Выходит из ближайшего цикла или switch — break;
124   Записывает в Skeleton значение It->GetSkeleton()
128 Записывает в TargetSkeleton значение Skeleton
131 Объявляет — TSharedPtr<FString> InitialSelected;
132 Если (TargetSkeleton.IsValid())
134   Вызывает RegisterRetargetSourceChanged()
137   Объявляет — TArray<FName> RetargetSources;
138   Вызывает TargetSkeleton->GetRetargetSources(RetargetSources)
141   Перебор — for (FName& RetargetSource : RetargetSources)
143     Вызывает RetargetSourceComboList.Add( MakeShareable( new FString ( RetargetSource.ToString() )))
145     Если (RetargetSource == CurrentPoseName)
147       Записывает в InitialSelected значение RetargetSourceComboList.Last()
153 Операция — AnimationCategory .AddCustomRow(RetargetSourceNameHandler->GetPropertyDisplayName()) .RowTag(RetargetSourceNameHandler->GetProperty()->GetFName()) .NameContent() [ RetargetSourceNameHandler->CreatePropertyNameWidget() ] .ValueContent() [ SAssignNew(RetargetSourceComboBox, SSearchableComboBox) .OptionsSource(&RetargetSourceComboList) .OnGenerateWidget(this, &FAnimSequenceDetails::MakeRetargetSourceComboWidget) .OnSelectionChanged(this, &FAnimSequenceDetails::OnRetargetSourceChanged) .OnComboBoxOpening(this, &FAnimSequenceDetails::OnRetargetSourceComboOpening) .InitiallySelectedItem(InitialSelected) .IsEnabled( FSlateApplication::Get().GetNormalExecutionAttribute() ) .ContentPadding(0.f) .Content() [ SNew( STextBlock ) .Text(this, &FAnimSequenceDetails::GetRetargetSourceComboBoxContent) .Font( IDetailLayoutBuilder::GetDetailFont() ) .ToolTipText(this, &FAnimSequenceDetails::GetRetargetSourceComboBoxToolTip) ] ]
179 Операция — AnimationCategory .AddCustomRow(RetargetSourceAssetHandle->GetPropertyDisplayName()) .RowTag(RetargetSourceAssetHandle->GetProperty()->GetFName()) .NameContent() [ RetargetSourceAssetHandle->CreatePropertyNameWidget() ] .ValueContent() .HAlign(EHorizontalAlignment::HAlign_Fill) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(EHorizontalAlignment::HAlign_Left) [ RetargetSourceAssetHandle->CreatePropertyValueWidget() ] +SVerticalBox::Slot() .AutoHeight() .HAlign(EHorizontalAlignment::HAlign_Left) [ SNew(SButton) .Text(LOCTEXT("UpdateRetargetSourceAssetDataButton", "Update")) .ToolTipText(LOCTEXT("UpdateRetargetSourceAssetDataButtonToolTip", "Updates retargeting data for RetargetSourceAsset. This is updated automatically at save, but you can click here to update without saving.")) .Visibility(this, &FAnimSequenceDetails::UpdateRetargetSourceAssetDataVisibility) .OnClicked(this, &FAnimSequenceDetails::UpdateRetargetSourceAssetData) ] ]
208 Вызывает DetailBuilder.HideProperty(RetargetSourceNameHandler)
209 Вызывает DetailBuilder.HideProperty(RetargetSourceAssetHandle)
212 Объявляет — TArray<TWeakObjectPtr<UAnimSequence>> AnimSequences = DetailBuilder.GetSelectedObjectsOfType<UAnimSequence>();
213 Вызывает AnimationTrackNamesList.Empty()
214 Если (!AnimSequences.IsEmpty())
216   Перебор — for (const TWeakObjectPtr<UAnimSequence>& AnimSequenceWeak : AnimSequences)
218     Если (AnimSequenceWeak.IsValid())
220       Если (AnimSequenceWeak->IsDataModelValid())
222         Вызывает AnimSequenceWeak->GetDataModelInterface()->GetBoneTrackNames(AnimationTrackNamesList)
228 Если (AnimationTrackNamesList.Num())
230   Объявляет — const FName AnimTrackNamesGroupName("AnimationTrackNames");
232   Объявляет — const FText TrackNameDisplayText = LOCTEXT("AnimTrackNamesLabel", "Animation Track Names");
233   Объявляет — IDetailGroup& AnimTrackNamesGroup = AnimationCategory.AddGroup(AnimTrackNamesGroupName, TrackNameDisplayText);
234   Операция — AnimTrackNamesGroup.HeaderRow() .NameContent() [ SNew( SButton ) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .ContentPadding(FMargin(0,2,0,2)) .OnClicked_Lambda( [&AnimTrackNamesGroup]() { AnimTrackNamesGroup.ToggleExpansion(!AnimTrackNamesGroup.GetExpansionState()); return FReply::Handled(); } ) .ForegroundColor( FSlateColor::UseForeground() ) .Content() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(TrackNameDisplayText) ] ] .ValueWidget [ SNew(STextBlock) .Text_Lambda([NumTracks = AnimationTrackNamesList.Num()]() { return FText::Format(LOCTEXT("NumTracksFormat", "Number of Tracks: {0}"), FText::AsNumber(NumTracks)); }) .Font(DetailBuilder.GetDetailFont()) ]
258   Цикл — for (int32 Index = 0; Index < AnimationTrackNamesList.Num(); Index++)
260     Объявляет — FDetailWidgetRow& PropRow = AnimTrackNamesGroup.AddWidgetRow();
261     Вызывает PropRow.OverrideResetToDefault(FResetToDefaultOverride::Hide())
262     Операция — PropRow.WholeRowWidget [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .Padding(5, 0, 0, 0) .AutoWidth() [ SNew(STextBlock) .Text_Lambda([this, Index]() { if (AnimationTrackNamesList.IsValidIndex(Index)) { return FText::FromName(AnimationTrackNamesList[Index]); } return FText::GetEmpty(); }) .Font(DetailBuilder.GetDetailFont()) ] ]
288 Если (AnimSequences.Num() == 1)
290   Объявляет — IDetailCategoryBuilder& CompressionSettingsCategory = DetailBuilder.EditCategory("Compression");
291   Объявляет — UAnimSequence* AnimSequence = AnimSequences[0].Get();
292   Вызывает CompressionSettingsCategory.AddCustomBuilder(MakeShared<FCompressedAnimationDataNodeBuilder>(AnimSequence))
299 Объявляет — IDetailCategoryBuilder& AdditiveSettingsCategory = DetailBuilder.EditCategory("AdditiveSettings");
302 Записывает в AdditiveAnimTypeHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UAnimSequence, AdditiveAnimType))
303 Записывает в RefPoseTypeHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UAnimSequence, RefPoseType))
304 Записывает в RefPoseSeqHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UAnimSequence, RefPoseSeq))
305 Записывает в RefFrameIndexHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UAnimSequence, RefFrameIndex))
307 Вызывает CreateOverridenProperty(DetailBuilder, AdditiveSettingsCategory, AdditiveAnimTypeHandle, TAttribute<EVisibility>( EVisibility::Visible ))
308 Вызывает CreateOverridenProperty(DetailBuilder, AdditiveSettingsCategory, RefPoseTypeHandle, TAttribute<EVisibility>( this, &FAnimSequenceDetails::ShouldShowRefPoseType ))
310 Вызывает DetailBuilder.HideProperty(RefPoseSeqHandle)
312 Операция — AdditiveSettingsCategory.AddCustomRow(RefPoseSeqHandle->GetPropertyDisplayName()) .Visibility(TAttribute<EVisibility>( this, &FAnimSequenceDetails::ShouldShowRefAnimInfo )) .NameContent() [ RefPoseSeqHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ RefPoseSeqHandle->CreatePropertyValueWidget() ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SAnimationRefPoseViewport) .Skeleton(TargetSkeleton.Get()) .AnimRefPropertyHandle(RefPoseSeqHandle) .RefPoseTypeHandle(RefPoseTypeHandle) .RefFrameIndexPropertyHandle(RefFrameIndexHandle) ] ]
337 Вызывает CreateOverridenProperty(DetailBuilder, AdditiveSettingsCategory, RefFrameIndexHandle, TAttribute<EVisibility>( this, &FAnimSequenceDetails::ShouldShowRefFrameIndex ))
```

<a id="sym-1025615"></a>

## FAnimSequenceDetails::CustomizeDetails::__anon6d249b880102

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 240 · function

```
FAnimSequenceDetails::CustomizeDetails::__anon6d249b880102()
```

Лямбда AST · строки 240–240

```
240 Захват лямбды — [&AnimTrackNamesGroup]
240 Вызывает AnimTrackNamesGroup.ToggleExpansion(!AnimTrackNamesGroup.GetExpansionState())
240 Возвращает FReply::Handled()
```

<a id="sym-1025616"></a>

## FAnimSequenceDetails::CustomizeDetails::__anon6d249b880202

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 253 · function

```
FAnimSequenceDetails::CustomizeDetails::__anon6d249b880202()
```

Лямбда AST · строки 253–255

```
252 Захват лямбды — [NumTracks = AnimationTrackNamesList.Num()]
254 Возвращает FText::Format(LOCTEXT("NumTracksFormat", "Number of Tracks: {0}"), FText::AsNumber(NumTracks))
```

<a id="sym-1025617"></a>

## FAnimSequenceDetails::CustomizeDetails::__anon6d249b880302

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 273 · function

```
FAnimSequenceDetails::CustomizeDetails::__anon6d249b880302()
```

Лямбда AST · строки 273–280

```
272 Захват лямбды — [this, Index]
274 Если (AnimationTrackNamesList.IsValidIndex(Index))
276   Возвращает FText::FromName(AnimationTrackNamesList[Index])
279 Возвращает FText::GetEmpty()
```

<a id="sym-1025618"></a>

## FAnimSequenceDetails::GenerateAnimationTrackNameArrayElementWidget

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 341 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void FAnimSequenceDetails::GenerateAnimationTrackNameArrayElementWidget(TSharedRef<IPropertyHandle> PropertyHandle,int32 ArrayIndex,IDetailChildrenBuilder & ChildrenBuilder,IDetailLayoutBuilder * DetailLayout)
```

AST · строки 341–376

```
343 Объявляет — IDetailPropertyRow& PropRow = ChildrenBuilder.AddProperty(PropertyHandle);
344 Вызывает PropRow.ShowPropertyButtons(false)
345 Вызывает PropRow.OverrideResetToDefault(FResetToDefaultOverride::Hide())
347 Объявляет — FDetailWidgetRow& WidgetRow = PropRow.CustomWidget(true);
349 Операция — WidgetRow.NameContent() [ PropertyHandle->CreatePropertyNameWidget() ]
354 Операция — WidgetRow.ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .Padding(5, 0, 0, 0) .AutoWidth() [ SNew(SEditableTextBox) .Text_Lambda([this, ArrayIndex]() { if (AnimationTrackNamesList.IsValidIndex(ArrayIndex)) { return FText::FromName(AnimationTrackNamesList[ArrayIndex]); } return FText::GetEmpty(); }) .IsReadOnly(true) ] ]
```

<a id="sym-1025619"></a>

## FAnimSequenceDetails::GenerateAnimationTrackNameArrayElementWidget::__anon6d249b880402

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 365 · function

```
FAnimSequenceDetails::GenerateAnimationTrackNameArrayElementWidget::__anon6d249b880402()
```

Лямбда AST · строки 365–372

```
364 Захват лямбды — [this, ArrayIndex]
366 Если (AnimationTrackNamesList.IsValidIndex(ArrayIndex))
368   Возвращает FText::FromName(AnimationTrackNamesList[ArrayIndex])
371 Возвращает FText::GetEmpty()
```

<a id="sym-1025620"></a>

## FAnimSequenceDetails::CreateOverridenProperty

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 378 · function

```
void FAnimSequenceDetails::CreateOverridenProperty(IDetailLayoutBuilder & DetailBuilder,IDetailCategoryBuilder & AdditiveSettingsCategory,TSharedPtr<IPropertyHandle> PropertyHandle,TAttribute<EVisibility> VisibilityAttribute)
```

AST · строки 378–392

```
380 Вызывает DetailBuilder.HideProperty(PropertyHandle)
382 Операция — AdditiveSettingsCategory.AddCustomRow(PropertyHandle->GetPropertyDisplayName()) .Visibility(VisibilityAttribute) .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ PropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-1025621"></a>

## FAnimSequenceDetails::ShouldShowRefPoseType

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 394 · function

```
EVisibility FAnimSequenceDetails::ShouldShowRefPoseType() const
```

AST · строки 394–399

```
396 Объявляет — uint8 AdditiveAnimType = AAT_None;
397 Вызывает AdditiveAnimTypeHandle->GetValue(AdditiveAnimType)
398 Возвращает AdditiveAnimType != AAT_None? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1025622"></a>

## FAnimSequenceDetails::ShouldShowRefAnimInfo

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 401 · function

```
EVisibility FAnimSequenceDetails::ShouldShowRefAnimInfo() const
```

AST · строки 401–408

```
403 Объявляет — uint8 AdditiveAnimType = AAT_None;
404 Объявляет — uint8 RefPoseType = ABPT_None;
405 Вызывает AdditiveAnimTypeHandle->GetValue(AdditiveAnimType)
406 Вызывает RefPoseTypeHandle->GetValue(RefPoseType)
407 Возвращает TargetSkeleton.IsValid() && AdditiveAnimType != AAT_None && (RefPoseType == ABPT_AnimScaled || RefPoseType == ABPT_AnimFrame)? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1025623"></a>

## FAnimSequenceDetails::ShouldShowRefFrameIndex

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 410 · function

```
EVisibility FAnimSequenceDetails::ShouldShowRefFrameIndex() const
```

AST · строки 410–417

```
412 Объявляет — uint8 AdditiveAnimType = AAT_None;
413 Объявляет — uint8 RefPoseType = ABPT_None;
414 Вызывает AdditiveAnimTypeHandle->GetValue(AdditiveAnimType)
415 Вызывает RefPoseTypeHandle->GetValue(RefPoseType)
416 Возвращает TargetSkeleton.IsValid() && AdditiveAnimType != AAT_None && (RefPoseType == ABPT_AnimFrame || RefPoseType == ABPT_LocalAnimFrame)? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1025624"></a>

## FAnimSequenceDetails::MakeRetargetSourceComboWidget

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 420 · function

```
TSharedRef<SWidget> FAnimSequenceDetails::MakeRetargetSourceComboWidget(TSharedPtr<FString> InItem)
```

AST · строки 420–423

```
422 Возвращает SNew(STextBlock) .Text( FText::FromString(*InItem) ) .Font( IDetailLayoutBuilder::GetDetailFont() )
```

<a id="sym-1025625"></a>

## FAnimSequenceDetails::DelegateRetargetSourceChanged

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 425 · function

```
void FAnimSequenceDetails::DelegateRetargetSourceChanged()
```

AST · строки 425–442

```
427 Если (TargetSkeleton.IsValid())
430   Вызывает RetargetSourceComboList.Empty()
432   Вызывает RetargetSourceComboList.Add( MakeShareable( new FString (DEFAULT_RETARGET_SOURCE_NAME) ))
435   Цикл — for (auto Iter = TargetSkeleton->AnimRetargetSources.CreateConstIterator(); Iter; ++Iter)
437     Вызывает RetargetSourceComboList.Add( MakeShareable( new FString ( Iter.Key().ToString() )))
440   Вызывает RetargetSourceComboBox->RefreshOptions()
```

<a id="sym-1025626"></a>

## FAnimSequenceDetails::RegisterRetargetSourceChanged

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 444 · function

```
void FAnimSequenceDetails::RegisterRetargetSourceChanged()
```

AST · строки 444–451

```
446 Если (TargetSkeleton.IsValid() && !OnDelegateRetargetSourceChanged.IsBound())
448   Записывает в OnDelegateRetargetSourceChanged значение USkeleton::FOnRetargetSourceChanged::CreateSP( this, &FAnimSequenceDetails::DelegateRetargetSourceChanged )
449   Записывает в OnDelegateRetargetSourceChangedDelegateHandle значение TargetSkeleton->RegisterOnRetargetSourceChanged(OnDelegateRetargetSourceChanged)
```

<a id="sym-1025627"></a>

## FAnimSequenceDetails::~FAnimSequenceDetails

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 453 · function

```
FAnimSequenceDetails::~FAnimSequenceDetails()
```

AST · строки 453–459

```
455 Если (TargetSkeleton.IsValid() && OnDelegateRetargetSourceChanged.IsBound())
457   Вызывает TargetSkeleton->UnregisterOnRetargetSourceChanged(OnDelegateRetargetSourceChangedDelegateHandle)
```

<a id="sym-1025628"></a>

## FAnimSequenceDetails::OnRetargetSourceComboOpening

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 461 · function

```
void FAnimSequenceDetails::OnRetargetSourceComboOpening()
```

AST · строки 461–472

```
463 Объявляет — FName RetargetSourceName;
464 Если (RetargetSourceNameHandler->GetValue(RetargetSourceName) != FPropertyAccess::Result::MultipleValues)
466   Объявляет — TSharedPtr<FString> ComboStringPtr = GetRetargetSourceString(RetargetSourceName);
467   Если ( ComboStringPtr.IsValid() )
469     Вызывает RetargetSourceComboBox->SetSelectedItem(ComboStringPtr)
```

<a id="sym-1025629"></a>

## FAnimSequenceDetails::OnRetargetSourceChanged

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 474 · function

```
void FAnimSequenceDetails::OnRetargetSourceChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 474–488

```
477 Если (SelectInfo != ESelectInfo::Direct)
479   Объявляет — FString NewValue = *NewSelection.Get();
481   Если (NewValue == DEFAULT_RETARGET_SOURCE_NAME)
483     Записывает в NewValue значение TEXT("")
486   Вызывает ensure ( RetargetSourceNameHandler->SetValue(NewValue) == FPropertyAccess::Result::Success )
```

<a id="sym-1025630"></a>

## FAnimSequenceDetails::GetRetargetSourceComboBoxContent

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 490 · function

```
FText FAnimSequenceDetails::GetRetargetSourceComboBoxContent() const
```

AST · строки 490–499

```
492 Объявляет — FName RetargetSourceName;
493 Если (RetargetSourceNameHandler->GetValue(RetargetSourceName) == FPropertyAccess::Result::MultipleValues)
495   Возвращает LOCTEXT("MultipleValues", "Multiple Values")
498 Возвращает FText::FromString(*GetRetargetSourceString(RetargetSourceName).Get())
```

<a id="sym-1025631"></a>

## FAnimSequenceDetails::GetRetargetSourceComboBoxToolTip

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 501 · function

```
FText FAnimSequenceDetails::GetRetargetSourceComboBoxToolTip() const
```

Возвращает результат LOCTEXT с аргументами "RetargetSourceComboToolTip", "When retargeting, this pose will be used as a base of animation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 501–504

```
503 Возвращает LOCTEXT("RetargetSourceComboToolTip", "When retargeting, this pose will be used as a base of animation")
```

<a id="sym-1025632"></a>

## FAnimSequenceDetails::GetRetargetSourceString

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 506 · function

```
TSharedPtr<FString> FAnimSequenceDetails::GetRetargetSourceString(FName RetargetSourceName) const
```

AST · строки 506–520

```
508 Объявляет — FString RetargetSourceString = RetargetSourceName.ToString();
511 Цикл — for (int32 Index=1; Index<RetargetSourceComboList.Num(); ++Index)
513   Если (RetargetSourceString == *RetargetSourceComboList[Index])
515     Возвращает RetargetSourceComboList[Index]
519 Возвращает RetargetSourceComboList[0]
```

<a id="sym-1025633"></a>

## FAnimSequenceDetails::UpdateRetargetSourceAssetDataVisibility

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 522 · function

```
EVisibility FAnimSequenceDetails::UpdateRetargetSourceAssetDataVisibility() const
```

AST с фрагментами · строки 522–538

```
524 Перебор — for (const TWeakObjectPtr<UAnimSequence>& WeakAnimSequence : SelectedAnimSequences)
526   Если (UAnimSequence* AnimSequence = WeakAnimSequence.Get())
528     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!AnimSequence->RetargetSourceAsset.IsNull())
531     Возвращает EVisibility::Visible
533     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
537 Возвращает EVisibility::Collapsed
```

<a id="sym-1025634"></a>

## FAnimSequenceDetails::UpdateRetargetSourceAssetData

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 540 · function

```
FReply FAnimSequenceDetails::UpdateRetargetSourceAssetData()
```

AST · строки 540–544

```
542 Вызывает RetargetSourceAssetHandle->NotifyPostChange(EPropertyChangeType::Unspecified)
543 Возвращает FReply::Handled()
```

<a id="sym-1025635"></a>

## SAnimationRefPoseViewport::~SAnimationRefPoseViewport

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 548 · function

```
SAnimationRefPoseViewport::~SAnimationRefPoseViewport()
```

AST · строки 548–562

```
551 Если (PreviewComponent)
553   Цикл — for (int32 I=PreviewComponent->GetAttachChildren().Num()-1; I >= 0; --I) // Iterate backwards because CleanupComponent will remove from AttachChildren
558     Вызывает CleanupComponent(PreviewComponent->GetAttachChildren()[I])
560   Вызывает check(PreviewComponent->GetAttachChildren().Num() == 0)
```

<a id="sym-1025636"></a>

## SAnimationRefPoseViewport::CleanupComponent

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 564 · function

```
void SAnimationRefPoseViewport::CleanupComponent(USceneComponent * Component)
```

AST · строки 564–576

```
566 Если (Component)
568   Цикл — for (int32 I = Component->GetAttachChildren().Num() - 1; I >= 0; --I) // Iterate backwards because CleanupComponent will remove from AttachChildren
570     Вызывает CleanupComponent(Component->GetAttachChildren()[I])
572   Вызывает check(Component->GetAttachChildren().Num() == 0)
574   Вызывает Component->DestroyComponent()
```

<a id="sym-1025637"></a>

## SAnimationRefPoseViewport::SAnimationRefPoseViewport

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 578 · function

```
SAnimationRefPoseViewport::SAnimationRefPoseViewport()
```

AST · строки 578–582

```
579 Инициализирует — : PreviewScene(FPreviewScene::ConstructionValues()) , PreviewComponent(nullptr)
581 Пустое тело функции.
```

<a id="sym-1025638"></a>

## SAnimationRefPoseViewport::Construct

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 585 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SAnimationRefPoseViewport::Construct(const FArguments & InArgs)
```

AST · строки 585–645

```
587 Записывает в TargetSkeleton значение InArgs._Skeleton
588 Записывает в AnimRefPropertyHandle значение InArgs._AnimRefPropertyHandle
589 Записывает в RefPoseTypeHandle значение InArgs._RefPoseTypeHandle
590 Записывает в RefFrameIndexPropertyHandle значение InArgs._RefFrameIndexPropertyHandle
593 Записывает в PreviewComponent значение NewObject<UDebugSkelMeshComponent>()
594 Записывает в PreviewComponent->VisibilityBasedAnimTickOption значение EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones
595 Вызывает PreviewScene.AddComponent( PreviewComponent, FTransform::Identity )
597 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(Description, STextBlock) .Text(LOCTEXT("DefaultViewportLabel", "Default View")) .AutoWrapText(true) ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .HAlign(HAlign_Center) [ SAssignNew(ViewportWidget, SViewport) .EnableGammaCorrection(false) ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SAnimationSegmentScrubPanel) .ViewInputMin(this, &SAnimationRefPoseViewport::GetViewMinInput) .ViewInputMax(this, &SAnimationRefPoseViewport::GetViewMaxInput) .PreviewInstance(this, &SAnimationRefPoseViewport::GetPreviewInstance) .DraggableBars(this, &SAnimationRefPoseViewport::GetBars) .OnBarDrag(this, &SAnimationRefPoseViewport::OnBarDrag) .OnTickPlayback(this, &SAnimationRefPoseViewport::OnTickPreview) .bAllowZoom(true) ] ]
632 Записывает в LevelViewportClient значение MakeShareable( new FAnimationSegmentViewportClient( PreviewScene ) )
634 Записывает в LevelViewportClient->ViewportType значение LVT_Perspective
635 Записывает в LevelViewportClient->bSetListenerPosition значение false
636 Вызывает LevelViewportClient->SetViewLocation( EditorViewportDefs::DefaultPerspectiveViewLocation )
637 Вызывает LevelViewportClient->SetViewRotation( EditorViewportDefs::DefaultPerspectiveViewRotation )
639 Записывает в SceneViewport значение FSceneViewport::Create(LevelViewportClient, ViewportWidget)
640 Вызывает LevelViewportClient->SetRealtime( true )
641 Вызывает LevelViewportClient->VisibilityDelegate.BindSP( this, &SAnimationRefPoseViewport::IsVisible )
642 Вызывает LevelViewportClient->SetViewMode( VMI_Lit )
644 Вызывает InitSkeleton()
```

<a id="sym-1025639"></a>

## SAnimationRefPoseViewport::InitSkeleton

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 648 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SAnimationRefPoseViewport::InitSkeleton()
```

AST · строки 648–701

```
650 Объявляет — UObject *Object = nullptr;
651 Вызывает AnimRefPropertyHandle->GetValue(Object)
652 Записывает в PreviewAnimationSequence значение Cast<UAnimSequence>(Object)
653 Объявляет — const USkeleton* Skeleton = nullptr;
654 Если (PreviewAnimationSequence != nullptr)
656   Записывает в Skeleton значение PreviewAnimationSequence->GetSkeleton()
660 Если (PreviewComponent && Skeleton && (Skeleton == TargetSkeleton))
662   Объявляет — UAnimSingleNodeInstance* PreviewAnimInstance = PreviewComponent->PreviewInstance;
663   Объявляет — USkeletalMesh* PreviewSkeletalMesh = [Skeleton, this]() -> USkeletalMesh* { // Try preview mesh on Anim Sequence USkeletalMesh* Mesh = PreviewAnimationSequence->GetPreviewMesh(); // Otherwise try skeleton preview mesh if (Mesh == nullptr) { Mesh = Skeleton->GetPreviewMesh(); } // Last resort try to find a _any_ compatible mesh for the skeleton if (Mesh == nullptr) { Mesh = Skeleton->FindCompatibleMesh(); } return Mesh; }();
683   Объявляет — const bool bInvalidPreviewInstance = PreviewAnimInstance == nullptr || PreviewAnimInstance->GetCurrentAsset() != PreviewAnimationSequence;
684   Объявляет — const bool bPreviewMeshMismatch = PreviewComponent->GetSkeletalMeshAsset() != PreviewSkeletalMesh;
685   Если (bInvalidPreviewInstance || bPreviewMeshMismatch)
687     Вызывает PreviewComponent->SetSkeletalMesh(PreviewSkeletalMesh)
688     Вызывает PreviewComponent->EnablePreview(true, PreviewAnimationSequence)
689     Вызывает PreviewComponent->PreviewInstance->SetLooping(true)
692     Объявляет — FVector NewPosition = LevelViewportClient->GetViewLocation();
693     Вызывает NewPosition.Normalize()
694     Если (PreviewSkeletalMesh)
696       Обновляет NewPosition операцией *= с (PreviewSkeletalMesh->GetImportedBounds().SphereRadius*1.5f)
698     Вызывает LevelViewportClient->SetViewLocation( NewPosition )
```

<a id="sym-1025640"></a>

## SAnimationRefPoseViewport::InitSkeleton::__anon6d249b880502

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 664 · function

```
USkeletalMesh * SAnimationRefPoseViewport::InitSkeleton::__anon6d249b880502()
```

Лямбда AST · строки 664–681

```
663 Захват лямбды — [Skeleton, this]
666 Объявляет — USkeletalMesh* Mesh = PreviewAnimationSequence->GetPreviewMesh();
669 Если (Mesh == nullptr)
671   Записывает в Mesh значение Skeleton->GetPreviewMesh()
675 Если (Mesh == nullptr)
677   Записывает в Mesh значение Skeleton->FindCompatibleMesh()
680 Возвращает Mesh
```

<a id="sym-1025641"></a>

## SAnimationRefPoseViewport::OnTickPreview

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 703 · function

```
void SAnimationRefPoseViewport::OnTickPreview(double InCurrentTime,float InDeltaTime)
```

Передаёт управление LevelViewportClient->Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 703–706

```
705 Вызывает LevelViewportClient->Invalidate()
```

<a id="sym-1025642"></a>

## SAnimationRefPoseViewport::Tick

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 708 · function

```
void SAnimationRefPoseViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 708–762

```
710 Объявляет — class UDebugSkelMeshComponent* Component = PreviewComponent;
712 Объявляет — FString TargetSkeletonName = TargetSkeleton ? TargetSkeleton->GetName() : FName( NAME_None ).ToString();
714 Если ( Component != NULL )
717   Вызывает InitSkeleton()
719   Если ( Component->IsPreviewOn() && PreviewAnimationSequence != NULL )
721     Если ( PreviewComponent != NULL && PreviewComponent->PreviewInstance != NULL )
723       Объявляет — uint8 RefPoseType;
724       Вызывает RefPoseTypeHandle->GetValue( RefPoseType )
725       Если ( RefPoseType == ABPT_AnimFrame )
727         Объявляет — int RefFrameIndex;
728         Вызывает RefFrameIndexPropertyHandle->GetValue( RefFrameIndex )
729         Объявляет — float Fraction = ( PreviewAnimationSequence->GetNumberOfSampledKeys() > 0 ) ? FMath::Clamp<float>( (float)RefFrameIndex / (float)PreviewAnimationSequence->GetNumberOfSampledKeys(), 0.f, 1.f ) : 0.f;
730         Объявляет — float RefTime = PreviewAnimationSequence->GetPlayLength() * Fraction;
731         Вызывает PreviewComponent->PreviewInstance->SetPosition( RefTime, false )
732         Вызывает PreviewComponent->PreviewInstance->SetPlaying( false )
733         Вызывает LevelViewportClient->Invalidate()
737     Вызывает Description->SetText( FText::Format( LOCTEXT( "Previewing", "Previewing {0}" ), FText::FromString( Component->GetPreviewText() ) ) )
739   Иначе
739     Если ( Component->AnimClass )
741       Вызывает Description->SetText( FText::Format( LOCTEXT( "Previewing", "Previewing {0}" ), FText::FromString( Component->AnimClass->GetName() ) ) )
743     Иначе
743       Если ( PreviewAnimationSequence && !PreviewAnimationSequence->GetSkeleton()->IsCompatibleForEditor(TargetSkeleton) )
745         Вызывает Description->SetText( FText::Format( LOCTEXT( "IncorrectSkeleton", "The preview asset is incompatible with the skeleton '{0}'" ), FText::FromString( TargetSkeletonName ) ) )
747       Иначе
747         Если ( Component->GetSkeletalMeshAsset() == NULL )
749           Вызывает Description->SetText( FText::Format( LOCTEXT( "NoMeshFound", "No skeletal mesh found for skeleton '{0}'" ), FText::FromString( TargetSkeletonName ) ) )
751         Иначе
753           Вызывает Description->SetText( FText::Format( LOCTEXT( "SelectAnimation", "Select animation that works for skeleton '{0}'" ), FText::FromString( TargetSkeletonName ) ) )
756   Вызывает Component->GetScene()->GetWorld()->Tick( LEVELTICK_All, InDeltaTime )
758 Иначе
760   Вызывает Description->SetText( FText::Format( LOCTEXT( "NoMeshFound", "No skeletal mesh found for skeleton '{0}'" ), FText::FromString( TargetSkeletonName ) ) )
```

<a id="sym-1025643"></a>

## SAnimationRefPoseViewport::RefreshViewport

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 764 · function

```
void SAnimationRefPoseViewport::RefreshViewport()
```

AST · строки 764–766

```
765 Пустое тело функции.
```

<a id="sym-1025644"></a>

## SAnimationRefPoseViewport::IsVisible

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 768 · function

```
bool SAnimationRefPoseViewport::IsVisible() const
```

Возвращает результат ViewportWidget.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 768–771

```
770 Возвращает ViewportWidget.IsValid()
```

<a id="sym-1025645"></a>

## SAnimationRefPoseViewport::GetViewMinInput

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 773 · function

```
float SAnimationRefPoseViewport::GetViewMinInput() const
```

AST · строки 773–788

```
775 Если (PreviewComponent != NULL)
777   Если (PreviewComponent->PreviewInstance != NULL)
779     Возвращает 0.0f
781   Иначе
781     Если (PreviewComponent->GetAnimInstance() != NULL)
783       Возвращает FMath::Max<float>((float)(PreviewComponent->GetAnimInstance()->LifeTimer - 30.0), 0.0f)
787 Возвращает 0.f
```

<a id="sym-1025646"></a>

## SAnimationRefPoseViewport::GetViewMaxInput

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 790 · function

```
float SAnimationRefPoseViewport::GetViewMaxInput() const
```

AST · строки 790–805

```
792 Если (PreviewComponent != NULL)
794   Если (PreviewComponent->PreviewInstance != NULL)
796     Возвращает PreviewComponent->PreviewInstance->GetLength()
798   Иначе
798     Если (PreviewComponent->GetAnimInstance() != NULL)
800       Возвращает static_cast<float>(PreviewComponent->GetAnimInstance()->LifeTimer)
804 Возвращает 0.f
```

<a id="sym-1025647"></a>

## SAnimationRefPoseViewport::GetBars

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 807 · function

```
TArray<float> SAnimationRefPoseViewport::GetBars() const
```

AST · строки 807–822

```
809 Объявляет — TArray<float> Bars;
810 Если (PreviewAnimationSequence)
812   Объявляет — int32 RefFrameIndex;
813   Вызывает RefFrameIndexPropertyHandle->GetValue(RefFrameIndex)
814   Объявляет — float Fraction = (PreviewAnimationSequence->GetNumberOfSampledKeys() > 0)? FMath::Clamp((float)RefFrameIndex/(float)PreviewAnimationSequence->GetNumberOfSampledKeys(), 0.f, 1.f) : 0.f;
815   Вызывает Bars.Add(static_cast<float>(PreviewAnimationSequence->GetPlayLength() * Fraction))
817 Иначе
819   Вызывает Bars.Add(0.0f)
821 Возвращает Bars
```

<a id="sym-1025648"></a>

## SAnimationRefPoseViewport::OnBarDrag

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 824 · function

```
void SAnimationRefPoseViewport::OnBarDrag(int32 Index,float Position)
```

AST · строки 824–831

```
826 Если (PreviewAnimationSequence)
828   Объявляет — int RefFrameIndex = FMath::Clamp(PreviewAnimationSequence->GetPlayLength() > 0.0 ? (int)(Position * (float)PreviewAnimationSequence->GetNumberOfSampledKeys() / static_cast<float>(PreviewAnimationSequence->GetPlayLength()) + 0.5f) : static_cast<int>(0), static_cast<int>(0), static_cast<int>(PreviewAnimationSequence->GetNumberOfSampledKeys() - 1));
829   Вызывает RefFrameIndexPropertyHandle->SetValue(RefFrameIndex)
```

<a id="sym-1025649"></a>

## SAnimationRefPoseViewport::GetPreviewInstance

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.cpp, строка 833 · function

```
UAnimSingleNodeInstance * SAnimationRefPoseViewport::GetPreviewInstance() const
```

Выбирает возвращаемое выражение по условию PreviewComponent. При истинном условии вычисляется PreviewComponent->PreviewInstance, при ложном — NULL.

AST · строки 833–836

```
835 Возвращает PreviewComponent ? PreviewComponent->PreviewInstance : NULL
```

<a id="sym-1025650"></a>

## FAnimSequenceDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.h, строка 40 · prototype

```
TSharedRef<IDetailCustomization> FAnimSequenceDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025613)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1025651"></a>

## FAnimSequenceDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.h, строка 43 · prototype

```
void FAnimSequenceDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1025652"></a>

## FAnimSequenceDetails::CreateOverridenProperty

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.h, строка 46 · prototype

```
void FAnimSequenceDetails::CreateOverridenProperty(IDetailLayoutBuilder & DetailBuilder,IDetailCategoryBuilder & AdditiveSettingsCategory,TSharedPtr<IPropertyHandle> PropertyHandle,TAttribute<EVisibility> VisibilityAttribute)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025620)

Комментарий исходника

```
Create an override for the supplide Property
```

<a id="sym-1025653"></a>

## FAnimSequenceDetails::ShouldShowRefPoseType

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.h, строка 49 · prototype

```
EVisibility FAnimSequenceDetails::ShouldShowRefPoseType() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025621)

Комментарий исходника

```
Functions to control property visibility
```

<a id="sym-1025654"></a>

## FAnimSequenceDetails::ShouldShowRefAnimInfo

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.h, строка 50 · prototype

```
EVisibility FAnimSequenceDetails::ShouldShowRefAnimInfo() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025622)

<a id="sym-1025655"></a>

## FAnimSequenceDetails::ShouldShowRefFrameIndex

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.h, строка 51 · prototype

```
EVisibility FAnimSequenceDetails::ShouldShowRefFrameIndex() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025623)

<a id="sym-1025656"></a>

## FAnimSequenceDetails::~FAnimSequenceDetails

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.h, строка 53 · prototype

```
FAnimSequenceDetails::~FAnimSequenceDetails()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025627)

<a id="sym-1025657"></a>

## FAnimSequenceDetails::MakeRetargetSourceComboWidget

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.h, строка 72 · prototype

```
TSharedRef<SWidget> FAnimSequenceDetails::MakeRetargetSourceComboWidget(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025624)

<a id="sym-1025658"></a>

## FAnimSequenceDetails::OnRetargetSourceChanged

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.h, строка 73 · prototype

```
void FAnimSequenceDetails::OnRetargetSourceChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025629)

<a id="sym-1025659"></a>

## FAnimSequenceDetails::GetRetargetSourceComboBoxContent

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.h, строка 74 · prototype

```
FText FAnimSequenceDetails::GetRetargetSourceComboBoxContent() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025630)

<a id="sym-1025660"></a>

## FAnimSequenceDetails::GetRetargetSourceComboBoxToolTip

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.h, строка 75 · prototype

```
FText FAnimSequenceDetails::GetRetargetSourceComboBoxToolTip() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025631)

<a id="sym-1025661"></a>

## FAnimSequenceDetails::OnRetargetSourceComboOpening

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.h, строка 76 · prototype

```
void FAnimSequenceDetails::OnRetargetSourceComboOpening()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025628)

<a id="sym-1025662"></a>

## FAnimSequenceDetails::GetRetargetSourceString

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.h, строка 77 · prototype

```
TSharedPtr<FString> FAnimSequenceDetails::GetRetargetSourceString(FName RetargetSourceName) const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025632)

<a id="sym-1025663"></a>

## FAnimSequenceDetails::UpdateRetargetSourceAssetDataVisibility

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.h, строка 78 · prototype

```
EVisibility FAnimSequenceDetails::UpdateRetargetSourceAssetDataVisibility() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025633)

<a id="sym-1025664"></a>

## FAnimSequenceDetails::UpdateRetargetSourceAssetData

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.h, строка 79 · prototype

```
FReply FAnimSequenceDetails::UpdateRetargetSourceAssetData()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025634)

<a id="sym-1025665"></a>

## FAnimSequenceDetails::RegisterRetargetSourceChanged

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.h, строка 83 · prototype

```
void FAnimSequenceDetails::RegisterRetargetSourceChanged()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025626)

<a id="sym-1025666"></a>

## FAnimSequenceDetails::DelegateRetargetSourceChanged

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.h, строка 84 · prototype

```
void FAnimSequenceDetails::DelegateRetargetSourceChanged()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025625)

<a id="sym-1025667"></a>

## FAnimSequenceDetails::GenerateAnimationTrackNameArrayElementWidget

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.h, строка 89 · prototype

```
void FAnimSequenceDetails::GenerateAnimationTrackNameArrayElementWidget(TSharedRef<IPropertyHandle> PropertyHandle,int32 ArrayIndex,IDetailChildrenBuilder & ChildrenBuilder,IDetailLayoutBuilder * DetailLayout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1025668"></a>

## SAnimationRefPoseViewport::SLATE_BEGIN_ARGS

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.h, строка 101 · function

```
SAnimationRefPoseViewport::SLATE_BEGIN_ARGS(SAnimationRefPoseViewport)
```

AST · строки 101–102

```
102 Пустое тело функции.
```

<a id="sym-1025669"></a>

## SAnimationRefPoseViewport::SAnimationRefPoseViewport

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.h, строка 112 · prototype

```
SAnimationRefPoseViewport::SAnimationRefPoseViewport()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025637)

<a id="sym-1025670"></a>

## SAnimationRefPoseViewport::~SAnimationRefPoseViewport

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.h, строка 113 · prototype

```
SAnimationRefPoseViewport::~SAnimationRefPoseViewport()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025635)

<a id="sym-1025671"></a>

## SAnimationRefPoseViewport::Construct

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.h, строка 115 · prototype

```
void SAnimationRefPoseViewport::Construct(const FArguments & InArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1025672"></a>

## SAnimationRefPoseViewport::Tick

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.h, строка 117 · prototype

```
void SAnimationRefPoseViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025642)

<a id="sym-1025673"></a>

## SAnimationRefPoseViewport::RefreshViewport

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.h, строка 118 · prototype

```
void SAnimationRefPoseViewport::RefreshViewport()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025643)

<a id="sym-1025674"></a>

## SAnimationRefPoseViewport::OnTickPreview

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.h, строка 123 · prototype

```
void SAnimationRefPoseViewport::OnTickPreview(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025641)

Комментарий исходника

```
Called to tick the preview during playback
```

<a id="sym-1025675"></a>

## SAnimationRefPoseViewport::InitSkeleton

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.h, строка 125 · prototype

```
void SAnimationRefPoseViewport::InitSkeleton()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 644](symbols-1026.md#sym-1025638) · [строка 717](symbols-1026.md#sym-1025642)

<a id="sym-1025676"></a>

## SAnimationRefPoseViewport::CleanupComponent

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.h, строка 150 · prototype

```
void SAnimationRefPoseViewport::CleanupComponent(USceneComponent * Component)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025636)

<a id="sym-1025677"></a>

## SAnimationRefPoseViewport::IsVisible

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.h, строка 151 · prototype

```
bool SAnimationRefPoseViewport::IsVisible() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025644)

<a id="sym-1025678"></a>

## SAnimationRefPoseViewport::GetViewMinInput

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.h, строка 155 · prototype

```
float SAnimationRefPoseViewport::GetViewMinInput() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025645)

Комментарий исходника

```
Get Min/Max Input of value *
```

<a id="sym-1025679"></a>

## SAnimationRefPoseViewport::GetViewMaxInput

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.h, строка 156 · prototype

```
float SAnimationRefPoseViewport::GetViewMaxInput() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025646)

<a id="sym-1025680"></a>

## SAnimationRefPoseViewport::GetPreviewInstance

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.h, строка 158 · prototype

```
class:UAnimSingleNodeInstance * SAnimationRefPoseViewport::GetPreviewInstance() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025649)

<a id="sym-1025681"></a>

## SAnimationRefPoseViewport::GetBars

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.h, строка 161 · prototype

```
TArray<float> SAnimationRefPoseViewport::GetBars() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025647)

Комментарий исходника

```
Optional, additional values to draw on the timeline *
```

<a id="sym-1025682"></a>

## SAnimationRefPoseViewport::OnBarDrag

Source/Editor/DetailCustomizations/Private/AnimSequenceDetails.h, строка 162 · prototype

```
void SAnimationRefPoseViewport::OnBarDrag(int32 index,float newPos)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025648)

<a id="sym-1025683"></a>

## FAnimStateAliasNodeDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/AnimStateAliasNodeDetails.cpp, строка 40 · function

```
TSharedRef<IDetailCustomization> FAnimStateAliasNodeDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FAnimStateAliasNodeDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает MakeShareable( new FAnimStateAliasNodeDetails)
```

<a id="sym-1025684"></a>

## FAnimStateAliasNodeDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/AnimStateAliasNodeDetails.cpp, строка 45 · function

```
void FAnimStateAliasNodeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 45–67

```
48 Объявляет — const TArray< TWeakObjectPtr<UObject> >& SelectedObjects = DetailBuilder.GetSelectedObjects();
49 Если (SelectedObjects.Num() != 1)
51   Завершает вызов без значения
54 Объявляет — const TWeakObjectPtr<UObject>& CurrentObject = SelectedObjects[0];
55 Объявляет — UAnimStateAliasNode* StateAliasNode = nullptr;
56 Если (CurrentObject.IsValid())
58   Записывает в StateAliasNodeWeak значение StateAliasNode = Cast<UAnimStateAliasNode>(CurrentObject.Get())
61 Если (StateAliasNode == nullptr)
63   Завершает вызов без значения
66 Вызывает GenerateStatePickerDetails(*StateAliasNode, DetailBuilder)
```

<a id="sym-1025685"></a>

## FAnimStateAliasNodeDetails::GetReferenceableStates

Source/Editor/DetailCustomizations/Private/AnimStateAliasNodeDetails.cpp, строка 69 · function

```
void FAnimStateAliasNodeDetails::GetReferenceableStates(const UAnimStateAliasNode & OwningNode,TSet<TWeakObjectPtr<UAnimStateNodeBase>> & OutStates) const
```

AST · строки 69–85

```
71 Объявляет — UAnimationStateMachineGraph* StateMachine = CastChecked<UAnimationStateMachineGraph>(OwningNode.GetOuter());
73 Объявляет — TArray<UAnimStateNode*> Nodes;
74 Вызывает StateMachine->GetNodesOfClass<UAnimStateNode>(Nodes)
75 Цикл — for (auto NodeIt = Nodes.CreateIterator(); NodeIt; ++NodeIt)
77   Объявляет — auto Node = *NodeIt;
78   Вызывает OutStates.Add(Node)
81 Вызывает OutStates.Sort([](TWeakObjectPtr<UAnimStateNodeBase> InA, TWeakObjectPtr<UAnimStateNodeBase> InB) { return InA.Get()->GetStateName() < InB.Get()->GetStateName(); })
```

<a id="sym-1025686"></a>

## FAnimStateAliasNodeDetails::GetReferenceableStates::__anonf19e00400102

Source/Editor/DetailCustomizations/Private/AnimStateAliasNodeDetails.cpp, строка 82 · function

```
FAnimStateAliasNodeDetails::GetReferenceableStates::__anonf19e00400102(TWeakObjectPtr<UAnimStateNodeBase> InA, TWeakObjectPtr<UAnimStateNodeBase> InB)
```

Лямбда AST · строки 82–84

```
81 Захват лямбды — []
83 Возвращает InA.Get()->GetStateName() < InB.Get()->GetStateName()
```

<a id="sym-1025687"></a>

## FAnimStateAliasNodeDetails::IsGlobalAlias

Source/Editor/DetailCustomizations/Private/AnimStateAliasNodeDetails.cpp, строка 87 · function

```
bool FAnimStateAliasNodeDetails::IsGlobalAlias() const
```

AST · строки 87–95

```
89 Если (UAnimStateAliasNode* StateAliasNode = StateAliasNodeWeak.Get())
91   Возвращает StateAliasNode->bGlobalAlias
94 Возвращает false
```

<a id="sym-1025688"></a>

## FAnimStateAliasNodeDetails::OnPropertyAliasAllStatesCheckboxChanged

Source/Editor/DetailCustomizations/Private/AnimStateAliasNodeDetails.cpp, строка 97 · function

```
void FAnimStateAliasNodeDetails::OnPropertyAliasAllStatesCheckboxChanged(ECheckBoxState NewState)
```

AST · строки 97–118

```
99 Если (UAnimStateAliasNode* StateAliasNode = StateAliasNodeWeak.Get())
101   Объявляет — FScopedTransaction Transaction(LOCTEXT("Undo_SelectAllAliasState", "Select all state alias"));
103   Вызывает StateAliasNode->Modify()
104   Если (NewState == ECheckBoxState::Checked)
106     Записывает в StateAliasNode->GetAliasedStates() значение ReferenceableStates
108   Иначе
110     Вызывает StateAliasNode->GetAliasedStates().Reset()
113   Если (UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNodeChecked(StateAliasNode))
115     Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-1025689"></a>

## FAnimStateAliasNodeDetails::AreAllStatesAliased

Source/Editor/DetailCustomizations/Private/AnimStateAliasNodeDetails.cpp, строка 120 · function

```
ECheckBoxState FAnimStateAliasNodeDetails::AreAllStatesAliased() const
```

AST · строки 120–138

```
122 Если (const UAnimStateAliasNode* StateAliasNode = StateAliasNodeWeak.Get())
124   Объявляет — const int32 NumAlisedStates = StateAliasNode->GetAliasedStates().Num();
125   Объявляет — const int32 NumStates = ReferenceableStates.Num();
127   Если (NumAlisedStates == 0)
129     Возвращает ECheckBoxState::Unchecked
131   Иначе
131     Если (NumAlisedStates == NumStates)
133       Возвращает ECheckBoxState::Checked
137 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-1025690"></a>

## FAnimStateAliasNodeDetails::OnPropertyIsStateAliasedCheckboxChanged

Source/Editor/DetailCustomizations/Private/AnimStateAliasNodeDetails.cpp, строка 140 · function

```
void FAnimStateAliasNodeDetails::OnPropertyIsStateAliasedCheckboxChanged(ECheckBoxState NewState,const TWeakObjectPtr<UAnimStateNodeBase> StateNodeWeak)
```

AST · строки 140–165

```
143 Если (UAnimStateNodeBase* StateNode = StateNodeWeak.Get())
145   Если (UAnimStateAliasNode* StateAliasNode = StateAliasNodeWeak.Get())
147     Объявляет — FScopedTransaction Transaction(LOCTEXT("Undo_AliasState", "Select state alias"));
149     Вызывает StateAliasNode->Modify()
150     Если (NewState == ECheckBoxState::Checked)
152       Вызывает StateAliasNode->GetAliasedStates().FindOrAdd(StateNodeWeak)
154     Иначе
156       Вызывает StateAliasNode->GetAliasedStates().Remove(StateNodeWeak)
159     Если (UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNodeChecked(StateAliasNode))
161       Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-1025691"></a>

## FAnimStateAliasNodeDetails::IsStateAliased

Source/Editor/DetailCustomizations/Private/AnimStateAliasNodeDetails.cpp, строка 167 · function

```
ECheckBoxState FAnimStateAliasNodeDetails::IsStateAliased(const TWeakObjectPtr<UAnimStateNodeBase> StateNodeWeak) const
```

AST · строки 167–181

```
169 Если (const UAnimStateNodeBase* StateNode = StateNodeWeak.Get())
171   Если (const UAnimStateAliasNode* StateAliasNode = StateAliasNodeWeak.Get())
173     Если (StateAliasNode->GetAliasedStates().Find(StateNodeWeak))
175       Возвращает ECheckBoxState::Checked
180 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1025692"></a>

## FAnimStateAliasNodeDetails::GenerateStatePickerDetails

Source/Editor/DetailCustomizations/Private/AnimStateAliasNodeDetails.cpp, строка 183 · function

```
void FAnimStateAliasNodeDetails::GenerateStatePickerDetails(UAnimStateAliasNode & AliasNode,IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 183–266

```
185 Вызывает ReferenceableStates.Reset()
186 Вызывает GetReferenceableStates(AliasNode, ReferenceableStates)
188 Если (ReferenceableStates.Num() > 0)
190   Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(FName(TEXT("State Alias")));
191   Вызывает CategoryBuilder.AddProperty(GET_MEMBER_NAME_CHECKED(UAnimStateAliasNode, bGlobalAlias))
193   Объявляет — FDetailWidgetRow& HeaderWidgetRow = CategoryBuilder.AddCustomRow(LOCTEXT("SelectAll", "Select All"));
195   Операция — HeaderWidgetRow.NameContent() [ SNew(STextBlock) .Text(LOCTEXT("StateName", "Name")) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ]
202   Операция — HeaderWidgetRow.ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("SelectAllStatesPropertyValue", "Select All")) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked(this, &FAnimStateAliasNodeDetails::AreAllStatesAliased) .OnCheckStateChanged(this, &FAnimStateAliasNodeDetails::OnPropertyAliasAllStatesCheckboxChanged) .IsEnabled_Lambda([this]() -> bool { return !IsGlobalAlias(); }) ] ]
228   Цикл — for (auto StateIt = ReferenceableStates.CreateConstIterator(); StateIt; ++StateIt)
230     Объявляет — const TWeakObjectPtr<UAnimStateNodeBase>& StateNodeWeak = *StateIt;
231     Если (const UAnimStateNodeBase* StateNode = StateNodeWeak.Get())
233       Объявляет — FString StateName = StateNode->GetStateName();
234       Объявляет — FText StateText = FText::FromString(StateName);
236       Объявляет — FDetailWidgetRow& PropertyWidgetRow = CategoryBuilder.AddCustomRow(StateText);
238       Операция — PropertyWidgetRow.NameContent() [ SNew(STextBlock) .Text(StateText) .ToolTipText(StateText) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
246       Операция — PropertyWidgetRow.ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked(this, &FAnimStateAliasNodeDetails::IsStateAliased, StateNodeWeak) .OnCheckStateChanged(this, &FAnimStateAliasNodeDetails::OnPropertyIsStateAliasedCheckboxChanged, StateNodeWeak) .IsEnabled_Lambda([this]() -> bool { return !IsGlobalAlias(); }) ] ]
```

<a id="sym-1025693"></a>

## FAnimStateAliasNodeDetails::GenerateStatePickerDetails::__anonf19e00400202

Source/Editor/DetailCustomizations/Private/AnimStateAliasNodeDetails.cpp, строка 222 · function

```
bool FAnimStateAliasNodeDetails::GenerateStatePickerDetails::__anonf19e00400202()
```

Лямбда AST · строки 222–224

```
221 Захват лямбды — [this]
223 Возвращает !IsGlobalAlias()
```

<a id="sym-1025694"></a>

## FAnimStateAliasNodeDetails::GenerateStatePickerDetails::__anonf19e00400302

Source/Editor/DetailCustomizations/Private/AnimStateAliasNodeDetails.cpp, строка 258 · function

```
bool FAnimStateAliasNodeDetails::GenerateStatePickerDetails::__anonf19e00400302()
```

Лямбда AST · строки 258–260

```
257 Захват лямбды — [this]
259 Возвращает !IsGlobalAlias()
```

<a id="sym-1025695"></a>

## FAnimStateAliasNodeDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/AnimStateAliasNodeDetails.h, строка 20 · prototype

```
TSharedRef<IDetailCustomization> FAnimStateAliasNodeDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025683)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1025696"></a>

## FAnimStateAliasNodeDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/AnimStateAliasNodeDetails.h, строка 23 · prototype

```
void FAnimStateAliasNodeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025684)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1025697"></a>

## FAnimStateAliasNodeDetails::GetReferenceableStates

Source/Editor/DetailCustomizations/Private/AnimStateAliasNodeDetails.h, строка 27 · prototype

```
void FAnimStateAliasNodeDetails::GetReferenceableStates(const UAnimStateAliasNode & OwningNode,TSet<TWeakObjectPtr<UAnimStateNodeBase>> & OutStates) const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025685)

<a id="sym-1025698"></a>

## FAnimStateAliasNodeDetails::IsGlobalAlias

Source/Editor/DetailCustomizations/Private/AnimStateAliasNodeDetails.h, строка 29 · prototype

```
bool FAnimStateAliasNodeDetails::IsGlobalAlias() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025687)

<a id="sym-1025699"></a>

## FAnimStateAliasNodeDetails::OnPropertyAliasAllStatesCheckboxChanged

Source/Editor/DetailCustomizations/Private/AnimStateAliasNodeDetails.h, строка 30 · prototype

```
void FAnimStateAliasNodeDetails::OnPropertyAliasAllStatesCheckboxChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025688)

<a id="sym-1025700"></a>

## FAnimStateAliasNodeDetails::AreAllStatesAliased

Source/Editor/DetailCustomizations/Private/AnimStateAliasNodeDetails.h, строка 31 · prototype

```
ECheckBoxState FAnimStateAliasNodeDetails::AreAllStatesAliased() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025689)

<a id="sym-1025701"></a>

## FAnimStateAliasNodeDetails::OnPropertyIsStateAliasedCheckboxChanged

Source/Editor/DetailCustomizations/Private/AnimStateAliasNodeDetails.h, строка 32 · prototype

```
void FAnimStateAliasNodeDetails::OnPropertyIsStateAliasedCheckboxChanged(ECheckBoxState NewState,const TWeakObjectPtr<UAnimStateNodeBase> StateNodeWeak)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025690)

<a id="sym-1025702"></a>

## FAnimStateAliasNodeDetails::IsStateAliased

Source/Editor/DetailCustomizations/Private/AnimStateAliasNodeDetails.h, строка 33 · prototype

```
ECheckBoxState FAnimStateAliasNodeDetails::IsStateAliased(const TWeakObjectPtr<UAnimStateNodeBase> StateNodeWeak) const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025691)

<a id="sym-1025703"></a>

## FAnimStateAliasNodeDetails::GenerateStatePickerDetails

Source/Editor/DetailCustomizations/Private/AnimStateAliasNodeDetails.h, строка 35 · prototype

```
void FAnimStateAliasNodeDetails::GenerateStatePickerDetails(UAnimStateAliasNode & AliasNode,IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025692)

<a id="sym-1025704"></a>

## FAnimStateNodeDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/AnimStateNodeDetails.cpp, строка 29 · function

```
TSharedRef<IDetailCustomization> FAnimStateNodeDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FAnimStateNodeDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает MakeShareable( new FAnimStateNodeDetails )
```

<a id="sym-1025705"></a>

## FAnimStateNodeDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/AnimStateNodeDetails.cpp, строка 34 · function

```
void FAnimStateNodeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 34–76

```
37 Объявляет — TArray<TWeakObjectPtr<UAnimStateNode>> StateNodes = DetailBuilder.GetObjectsOfTypeBeingCustomized<UAnimStateNode>();
38 Объявляет — TArray<UObject*> StateResultNodes;
39 Перебор — for (TWeakObjectPtr<UAnimStateNode> WeakStateNode : StateNodes)
41   Объявляет — UAnimStateNode* StateNode = WeakStateNode.Get();
42   Если (StateNode == nullptr)
44     Переходит к следующей итерации — continue;
47   Объявляет — UAnimGraphNode_StateResult* StateResultNode = StateNode->GetResultNodeInsideState();
48   Если (StateResultNode == nullptr)
50     Переходит к следующей итерации — continue;
53   Вызывает StateResultNodes.Add(StateResultNode)
58 Объявляет — IDetailCategoryBuilder& AnimationStateCategory = DetailBuilder.EditCategory("Animation State", LOCTEXT("AnimationState", "Animation State"));
60 Объявляет — IDetailPropertyRow* Row = AnimationStateCategory.AddExternalObjects(StateResultNodes, EPropertyLocation::Default, FAddPropertyParams().HideRootObjectNode(true));
61 Если (Row != nullptr)
63   Вызывает Row->ShouldAutoExpand(true)
66 Объявляет — IDetailGroup& NotificationsGroup = AnimationStateCategory.AddGroup("Notifications", LOCTEXT("NotificationsGroupName", "Notifications"), false, true);
68 Вызывает AddAnimationStateEventField(AnimationStateCategory, NotificationsGroup, TEXT("StateEntered"))
69 Вызывает AddAnimationStateEventField(AnimationStateCategory, NotificationsGroup, TEXT("StateLeft"))
70 Вызывает AddAnimationStateEventField(AnimationStateCategory, NotificationsGroup, TEXT("StateFullyBlended"))
72 Вызывает DetailBuilder.HideProperty("StateEntered")
73 Вызывает DetailBuilder.HideProperty("StateLeft")
74 Вызывает DetailBuilder.HideProperty("StateFullyBlended")
```

<a id="sym-1025706"></a>

## FAnimStateNodeDetails::AddAnimationStateEventField

Source/Editor/DetailCustomizations/Private/AnimStateNodeDetails.cpp, строка 78 · function

```
void FAnimStateNodeDetails::AddAnimationStateEventField(const IDetailCategoryBuilder & AnimationStateCategory,IDetailGroup & AnimationStateGroup,const FString & TransitionName)
```

AST · строки 78–85

```
80 Объявляет — TSharedPtr<IPropertyHandle> NameProperty = GetTransitionEventProperty(AnimationStateCategory, TransitionName);
81 Объявляет — IDetailPropertyRow& Row = AnimationStateGroup.AddPropertyRow(NameProperty.ToSharedRef());
82 Объявляет — FText InfoText = LOCTEXT("AnimStateEventInfoTooltip", "These events are deferred and executed after the animation graph has been updated. Non-thread-safe code can safely be executed here. For thread-safe code that must run during the animation graph update, use the Anim Node function versions instead.");
84 Вызывает BuildTransitionEventRow(Row, NameProperty, InfoText)
```

<a id="sym-1025707"></a>

## FAnimStateNodeDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/AnimStateNodeDetails.h, строка 17 · prototype

```
TSharedRef<IDetailCustomization> FAnimStateNodeDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025704)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1025708"></a>

## FAnimStateNodeDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/AnimStateNodeDetails.h, строка 20 · prototype

```
void FAnimStateNodeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025705)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1025709"></a>

## FAnimStateNodeDetails::AddAnimationStateEventField

Source/Editor/DetailCustomizations/Private/AnimStateNodeDetails.h, строка 23 · prototype

```
void FAnimStateNodeDetails::AddAnimationStateEventField(const IDetailCategoryBuilder & AnimationStateCategory,IDetailGroup & AnimationStateGroup,const FString & TransitionName)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025706)

<a id="sym-1025710"></a>

## FAnimTrailNodeDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/AnimTrailNodeDetails.cpp, строка 30 · function

```
TSharedRef<IDetailCustomization> FAnimTrailNodeDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FAnimTrailNodeDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает MakeShareable( new FAnimTrailNodeDetails )
```

<a id="sym-1025711"></a>

## FAnimTrailNodeDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/AnimTrailNodeDetails.cpp, строка 35 · function

```
void FAnimTrailNodeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 35–82

```
37 Объявляет — TArray<TWeakObjectPtr<UObject> > SelectedObjects;
38 Вызывает DetailBuilder.GetObjectsBeingCustomized(SelectedObjects)
40 Объявляет — TSharedPtr<IPropertyHandle> TrailRelaxCurveHandle = DetailBuilder.GetProperty("Node.TrailRelaxationSpeed");
43 Если (SelectedObjects.Num() != 1)
45   Завершает вызов без значения
47 Иначе
47   Если (UAnimGraphNode_Trail* InGraphNode = Cast<UAnimGraphNode_Trail>(SelectedObjects[0].Get()))
49     Записывает в TrailRelaxCurveEditor значение FTrailRelaxCurveEditor(InGraphNode, TrailRelaxCurveHandle)
51   Иначе
53     Завершает вызов без значения
57 Объявляет — IDetailCategoryBuilder& TrailCategory = DetailBuilder.EditCategory("Trail");
59 Вызывает DetailBuilder.HideProperty(TrailRelaxCurveHandle)
61 Операция — TrailCategory.AddProperty(TrailRelaxCurveHandle).CustomWidget() .NameContent() [ TrailRelaxCurveHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(125.f * 3.f) [ SAssignNew(TrailRelaxCurveWidget, SCurveEditor) .ViewMinInput(0.f) .ViewMaxInput(70000.f) .ViewMinOutput(0.f) .ViewMaxOutput(1.f) .TimelineLength(7000.f) .HideUI(false) .DesiredSize(FVector2D(512, 128)) .ZoomToFitVertical(true) .ZoomToFitHorizontal(true) ]
81 Вызывает TrailRelaxCurveWidget->SetCurveOwner(&TrailRelaxCurveEditor)
```

<a id="sym-1025712"></a>

## FAnimTrailNodeDetails::PendingDelete

Source/Editor/DetailCustomizations/Private/AnimTrailNodeDetails.cpp, строка 84 · function

```
void FAnimTrailNodeDetails::PendingDelete()
```

AST · строки 84–90

```
86 Если (TrailRelaxCurveWidget.IsValid())
88   Вызывает TrailRelaxCurveWidget->SetCurveOwner(nullptr)
```

<a id="sym-1025713"></a>

## FAnimTrailNodeDetails::FTrailRelaxCurveEditor::GetCurves

Source/Editor/DetailCustomizations/Private/AnimTrailNodeDetails.cpp, строка 92 · function

```
TArray<FRichCurveEditInfoConst> FAnimTrailNodeDetails::FTrailRelaxCurveEditor::GetCurves() const
```

Границы Ctags · строки 92–98

```
94 Объявляет — TArray<FRichCurveEditInfoConst> Curves;
95 Вызывает Curves.Add(&GraphNodeOwner->Node.TrailRelaxationSpeed.EditorCurveData)
97 Возвращает Curves
```

<a id="sym-1025714"></a>

## FAnimTrailNodeDetails::FTrailRelaxCurveEditor::GetCurves

Source/Editor/DetailCustomizations/Private/AnimTrailNodeDetails.cpp, строка 100 · function

```
void FAnimTrailNodeDetails::FTrailRelaxCurveEditor::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> Curves) const
```

Передаёт управление Curves.Add с аргументами &GraphNodeOwner->Node.TrailRelaxationSpeed.EditorCurveData. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 100–103

```
102 Вызывает Curves.Add(&GraphNodeOwner->Node.TrailRelaxationSpeed.EditorCurveData)
```

<a id="sym-1025715"></a>

## FAnimTrailNodeDetails::FTrailRelaxCurveEditor::GetCurves

Source/Editor/DetailCustomizations/Private/AnimTrailNodeDetails.cpp, строка 105 · function

```
TArray<FRichCurveEditInfo> FAnimTrailNodeDetails::FTrailRelaxCurveEditor::GetCurves()
```

Границы Ctags · строки 105–111

```
107 Объявляет — TArray<FRichCurveEditInfo> Curves;
108 Вызывает Curves.Add(&GraphNodeOwner->Node.TrailRelaxationSpeed.EditorCurveData)
110 Возвращает Curves
```

<a id="sym-1025716"></a>

## FAnimTrailNodeDetails::FTrailRelaxCurveEditor::ModifyOwner

Source/Editor/DetailCustomizations/Private/AnimTrailNodeDetails.cpp, строка 113 · function

```
void FAnimTrailNodeDetails::FTrailRelaxCurveEditor::ModifyOwner()
```

Границы Ctags · строки 113–123

```
115 Если (GraphNodeOwner)
117   Вызывает GraphNodeOwner->Modify()
118   Если (TrailRelaxCurveHandle.IsValid())
120     Вызывает TrailRelaxCurveHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-1025717"></a>

## FAnimTrailNodeDetails::FTrailRelaxCurveEditor::GetOwners

Source/Editor/DetailCustomizations/Private/AnimTrailNodeDetails.cpp, строка 125 · function

```
TArray<const UObject * > FAnimTrailNodeDetails::FTrailRelaxCurveEditor::GetOwners() const
```

Границы Ctags · строки 125–134

```
127 Объявляет — TArray<const UObject*> Owners;
128 Если (GraphNodeOwner)
130   Вызывает Owners.Add(GraphNodeOwner)
133 Возвращает Owners
```

<a id="sym-1025718"></a>

## FAnimTrailNodeDetails::FTrailRelaxCurveEditor::MakeTransactional

Source/Editor/DetailCustomizations/Private/AnimTrailNodeDetails.cpp, строка 136 · function

```
void FAnimTrailNodeDetails::FTrailRelaxCurveEditor::MakeTransactional()
```

Границы Ctags · строки 136–142

```
138 Если (GraphNodeOwner)
140   Вызывает GraphNodeOwner->SetFlags(GraphNodeOwner->GetFlags() | RF_Transactional)
```

<a id="sym-1025719"></a>

## FAnimTrailNodeDetails::FTrailRelaxCurveEditor::IsValidCurve

Source/Editor/DetailCustomizations/Private/AnimTrailNodeDetails.cpp, строка 144 · function

```
bool FAnimTrailNodeDetails::FTrailRelaxCurveEditor::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

Границы Ctags · строки 144–147

```
146 Возвращает CurveInfo.CurveToEdit == &GraphNodeOwner->Node.TrailRelaxationSpeed.EditorCurveData
```

<a id="sym-1025720"></a>

## FAnimTrailNodeDetails::FTrailRelaxCurveEditor::FTrailRelaxCurveEditor

Source/Editor/DetailCustomizations/Private/AnimTrailNodeDetails.cpp, строка 149 · function

```
FAnimTrailNodeDetails::FTrailRelaxCurveEditor::FTrailRelaxCurveEditor(UAnimGraphNode_Trail * InGraphNode,TSharedPtr<IPropertyHandle> InTrailRelaxCurveHandle)
```

Границы Ctags · строки 149–153

```
151 Записывает в GraphNodeOwner значение InGraphNode
152 Записывает в TrailRelaxCurveHandle значение InTrailRelaxCurveHandle
```

<a id="sym-1025721"></a>

## FAnimTrailNodeDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/AnimTrailNodeDetails.h, строка 20 · prototype

```
TSharedRef<IDetailCustomization> FAnimTrailNodeDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025710)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1025722"></a>

## FAnimTrailNodeDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/AnimTrailNodeDetails.h, строка 23 · prototype

```
void FAnimTrailNodeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025711)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1025723"></a>

## FAnimTrailNodeDetails::PendingDelete

Source/Editor/DetailCustomizations/Private/AnimTrailNodeDetails.h, строка 24 · prototype

```
void FAnimTrailNodeDetails::PendingDelete()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025712)

<a id="sym-1025724"></a>

## FAnimTrailNodeDetails::FTrailRelaxCurveEditor::FTrailRelaxCurveEditor

Source/Editor/DetailCustomizations/Private/AnimTrailNodeDetails.h, строка 28 · prototype

```
FAnimTrailNodeDetails::FTrailRelaxCurveEditor::FTrailRelaxCurveEditor(UAnimGraphNode_Trail * InGraphNode=nullptr,TSharedPtr<IPropertyHandle> InTrailRelaxCurveHandle=TSharedPtr<IPropertyHandle> ())
```

[Разбор связанной реализации](symbols-1026.md#sym-1025720)

<a id="sym-1025725"></a>

## FAnimTrailNodeDetails::FTrailRelaxCurveEditor::GetCurves

Source/Editor/DetailCustomizations/Private/AnimTrailNodeDetails.h, строка 31 · prototype

```
TArray<FRichCurveEditInfoConst> FAnimTrailNodeDetails::FTrailRelaxCurveEditor::GetCurves() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025713)

Комментарий исходника

```
FCurveOwnerInterface interface
```

<a id="sym-1025726"></a>

## FAnimTrailNodeDetails::FTrailRelaxCurveEditor::GetCurves

Source/Editor/DetailCustomizations/Private/AnimTrailNodeDetails.h, строка 32 · prototype

```
void FAnimTrailNodeDetails::FTrailRelaxCurveEditor::GetCurves(TAdderReserverRef<FRichCurveEditInfoConst> Curves) const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025714)

<a id="sym-1025727"></a>

## FAnimTrailNodeDetails::FTrailRelaxCurveEditor::GetCurves

Source/Editor/DetailCustomizations/Private/AnimTrailNodeDetails.h, строка 33 · prototype

```
TArray<FRichCurveEditInfo> FAnimTrailNodeDetails::FTrailRelaxCurveEditor::GetCurves()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025715)

<a id="sym-1025728"></a>

## FAnimTrailNodeDetails::FTrailRelaxCurveEditor::ModifyOwner

Source/Editor/DetailCustomizations/Private/AnimTrailNodeDetails.h, строка 34 · prototype

```
void FAnimTrailNodeDetails::FTrailRelaxCurveEditor::ModifyOwner()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025716)

<a id="sym-1025729"></a>

## FAnimTrailNodeDetails::FTrailRelaxCurveEditor::GetOwners

Source/Editor/DetailCustomizations/Private/AnimTrailNodeDetails.h, строка 35 · prototype

```
TArray<const UObject * > FAnimTrailNodeDetails::FTrailRelaxCurveEditor::GetOwners() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025717)

<a id="sym-1025730"></a>

## FAnimTrailNodeDetails::FTrailRelaxCurveEditor::MakeTransactional

Source/Editor/DetailCustomizations/Private/AnimTrailNodeDetails.h, строка 36 · prototype

```
void FAnimTrailNodeDetails::FTrailRelaxCurveEditor::MakeTransactional()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025718)

<a id="sym-1025731"></a>

## FAnimTrailNodeDetails::FTrailRelaxCurveEditor::OnCurveChanged

Source/Editor/DetailCustomizations/Private/AnimTrailNodeDetails.h, строка 37 · function

```
void FAnimTrailNodeDetails::FTrailRelaxCurveEditor::OnCurveChanged(const TArray<FRichCurveEditInfo> & ChangedCurveEditInfos)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1025732"></a>

## FAnimTrailNodeDetails::FTrailRelaxCurveEditor::IsValidCurve

Source/Editor/DetailCustomizations/Private/AnimTrailNodeDetails.h, строка 38 · prototype

```
bool FAnimTrailNodeDetails::FTrailRelaxCurveEditor::IsValidCurve(FRichCurveEditInfo CurveInfo)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025719)

<a id="sym-1025733"></a>

## FAnimTransitionNodeDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.cpp, строка 65 · function

```
TSharedRef<IDetailCustomization> FAnimTransitionNodeDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FAnimTransitionNodeDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает MakeShareable( new FAnimTransitionNodeDetails )
```

<a id="sym-1025734"></a>

## FAnimTransitionNodeDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.cpp, строка 71 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FAnimTransitionNodeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 71–287

```
74 Объявляет — const TArray< TWeakObjectPtr<UObject> >& SelectedObjects = DetailBuilder.GetSelectedObjects();
75 Объявляет — bool bTransitionToConduit = false;
76 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < SelectedObjects.Num(); ++ObjectIndex)
78   Объявляет — const TWeakObjectPtr<UObject>& CurrentObject = SelectedObjects[ObjectIndex];
79   Если (CurrentObject.IsValid())
81     Если (UAnimStateTransitionNode* TransitionNodePtr = Cast<UAnimStateTransitionNode>(CurrentObject.Get()))
83       Если (!TransitionNode.IsValid())
85         Записывает в TransitionNode значение TransitionNodePtr
88       Объявляет — UAnimStateNodeBase* NextState = TransitionNodePtr->GetNextState();
89       Если ((NextState != NULL) && (NextState->IsA<UAnimStateConduitNode>()))
91         Записывает в bTransitionToConduit значение true
97 Объявляет — UAnimStateTransitionNode* TransNode = TransitionNode.Get();
98 Объявляет — IDetailCategoryBuilder& TransitionCategory = DetailBuilder.EditCategory("Transition", LOCTEXT("TransitionCategoryTitle", "Transition") );
100 Если (bTransitionToConduit)
104   Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UAnimStateTransitionNode, Bidirectional))
105   Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UAnimStateTransitionNode, CrossfadeDuration))
106   Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UAnimStateTransitionNode, BlendMode))
107   Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UAnimStateTransitionNode, CustomBlendCurve))
108   Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UAnimStateTransitionNode, LogicType))
109   Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UAnimStateTransitionNode, BlendProfileWrapper))
111 Иначе
113   Вызывает TransitionCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UAnimStateTransitionNode, PriorityOrder)).DisplayName(LOCTEXT("PriorityOrderLabel", "Priority Order"))
114   Вызывает TransitionCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UAnimStateTransitionNode, Bidirectional)).DisplayName(LOCTEXT("BidirectionalLabel", "Bidirectional"))
116   Объявляет — TSharedPtr<IPropertyHandle> LogicTypeHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UAnimStateTransitionNode, LogicType));
117   Операция — TransitionCategory.AddProperty(LogicTypeHandle) .DisplayName(LOCTEXT("BlendLogicLabel", "Blend Logic") ) .CustomWidget() .NameContent() [ LogicTypeHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(300.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ LogicTypeHandle->CreatePropertyValueWidget() ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .FillWidth(1.0f) .Padding(3.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .OnClicked(this, &FAnimTransitionNodeDetails::OnClickEditBlendGraph) .Visibility( this, &FAnimTransitionNodeDetails::GetBlendGraphButtonVisibility, SelectedObjects.Num() > 1) .Text(LOCTEXT("EditBlendGraph", "Edit Blend Graph")) .TextStyle(&FAppStyle::Get(), TEXT("TinyText")) ] ]
146   Если (TransitionNode != NULL && SelectedObjects.Num() == 1)
149     Операция — TransitionCategory.AddCustomRow( LOCTEXT("TransitionRuleSharingLabel", "Transition Rule Sharing") ) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("TransitionRuleSharingLabel", "Transition Rule Sharing")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MaxDesiredWidth(300.0f) [ GetWidgetForInlineShareMenu( TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateLambda([TransNode]() { return FText::FromString(TransNode->SharedRulesName); })), TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda([TransNode]() { return TransNode->bSharedRules; })), FOnClicked::CreateSP(this, &FAnimTransitionNodeDetails::OnPromoteToSharedClick, true), FOnClicked::CreateSP(this, &FAnimTransitionNodeDetails::OnUnshareClick, true), FOnGetContent::CreateSP(this, &FAnimTransitionNodeDetails::OnGetShareableNodesMenu, true)) ]
168     Объявляет — UEdGraphPin* CanExecPin = NULL;
169     Если (UAnimationTransitionGraph* TransGraph = Cast<UAnimationTransitionGraph>(TransNode->BoundGraph))
171       Если (UAnimGraphNode_TransitionResult* ResultNode = TransGraph->GetResultNode())
173         Записывает в CanExecPin значение ResultNode->FindPin(TEXT("bCanEnterTransition"))
177     Если (TransNode->bAutomaticRuleBasedOnSequencePlayerInState)
179       Если (CanExecPin != nullptr && CanExecPin->LinkedTo.Num() > 0)
181         Операция — TransitionCategory.AddCustomRow(LOCTEXT("AnimGraphNodeDetailsAutomaticRule_RowWarning", "Automatic Rule")) [ SNew(SBox) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("AnimGraphNodeDetailsAutomaticRule_Warning", "Warning : Automatic Rule Based Transition will override graph exit rule.")) .ColorAndOpacity(FCoreStyle::Get().GetColor("ErrorReporting.WarningBackgroundColor")) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] ]
194       Иначе
196         Операция — TransitionCategory.AddCustomRow(LOCTEXT("AnimGraphNodeDetailsAutomaticRule_Row", "Automatic Rule")) [ SNew(SBox) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("AnimGraphNodeDetailsAutomaticRule", "Automatic Rule Based Transition")) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] ]
209     Иначе
212       Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNodeChecked(TransitionNode.Get());
213       Если (Blueprint && Blueprint->ParentClass)
215         Объявляет — UAnimInstance* AnimInstance = CastChecked<UAnimInstance>(Blueprint->ParentClass->GetDefaultObject());
216         Если (AnimInstance)
218           Объявляет — UEdGraph* ParentGraph = TransitionNode->GetGraph();
219           Объявляет — UAnimStateNodeBase* PrevState = TransitionNode->GetPreviousState();
220           Объявляет — UAnimStateNodeBase* NextState = TransitionNode->GetNextState();
221           Если (PrevState != nullptr && NextState != nullptr && ParentGraph != nullptr)
223             Объявляет — FName FunctionName;
224             Если (AnimInstance->HasNativeTransitionBinding(ParentGraph->GetFName(), FName(*PrevState->GetStateName()), FName(*NextState->GetStateName()), FunctionName))
226               Операция — TransitionCategory.AddCustomRow( LOCTEXT("NativeBindingPresent_Filter", "Transition has native binding") ) [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("NativeBindingPresent", "Transition has native binding to {0}()"), FText::FromName(FunctionName))) .Font( IDetailLayoutBuilder::GetDetailFontBold() ) ]
237       Операция — TransitionCategory.AddCustomRow( CanExecPin ? CanExecPin->PinFriendlyName : FText::GetEmpty() ) [ SNew(SKismetLinearExpression, CanExecPin) ]
246   Объявляет — IDetailCategoryBuilder& CrossfadeCategory = DetailBuilder.EditCategory("BlendSettings", LOCTEXT("BlendSettingsCategoryTitle", "Blend Settings") );
247   Если (TransitionNode != NULL && SelectedObjects.Num() == 1)
250     Операция — CrossfadeCategory.AddCustomRow( LOCTEXT("TransitionCrossfadeSharingLabel", "Transition Crossfade Sharing") ) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("TransitionCrossfadeSharingLabel", "Transition Crossfade Sharing")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MaxDesiredWidth(300.0f) [ GetWidgetForInlineShareMenu( TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateLambda([TransNode]() { return FText::FromString(TransNode->SharedCrossfadeName); })), TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda([TransNode]() { return TransNode->bSharedCrossfade; })), FOnClicked::CreateSP(this, &FAnimTransitionNodeDetails::OnPromoteToSharedClick, false), FOnClicked::CreateSP(this, &FAnimTransitionNodeDetails::OnUnshareClick, false), FOnGetContent::CreateSP(this, &FAnimTransitionNodeDetails::OnGetShareableNodesMenu, false)) ]
270   Вызывает CrossfadeCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UAnimStateTransitionNode, CrossfadeDuration)).DisplayName( LOCTEXT("DurationLabel", "Duration") )
271   Вызывает CrossfadeCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UAnimStateTransitionNode, BlendMode)).DisplayName(LOCTEXT("ModeLabel", "Mode"))
272   Вызывает CrossfadeCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UAnimStateTransitionNode, CustomBlendCurve)).DisplayName(LOCTEXT("CurveLabel", "Custom Blend Curve"))
273   Вызывает CrossfadeCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UAnimStateTransitionNode, BlendProfileWrapper)).DisplayName(LOCTEXT("BlendProfileLabel", "Blend Profile"))
277   Объявляет — IDetailCategoryBuilder& NotificationCategory = DetailBuilder.EditCategory("Notifications", LOCTEXT("NotificationsCategoryTitle", "Notifications") );
279   Вызывает AddTransitionEventField(NotificationCategory, TEXT("TransitionStart"))
280   Вызывает AddTransitionEventField(NotificationCategory, TEXT("TransitionEnd"))
281   Вызывает AddTransitionEventField(NotificationCategory, TEXT("TransitionInterrupt"))
284 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UAnimStateTransitionNode, TransitionStart))
285 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UAnimStateTransitionNode, TransitionEnd))
286 Вызывает DetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(UAnimStateTransitionNode, TransitionInterrupt))
```

<a id="sym-1025735"></a>

## FAnimTransitionNodeDetails::CustomizeDetails::__anonf66268a00102

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.cpp, строка 160 · function

```
FAnimTransitionNodeDetails::CustomizeDetails::__anonf66268a00102()
```

Лямбда AST · строки 160–160

```
160 Захват лямбды — [TransNode]
160 Возвращает FText::FromString(TransNode->SharedRulesName)
```

<a id="sym-1025736"></a>

## FAnimTransitionNodeDetails::CustomizeDetails::__anonf66268a00202

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.cpp, строка 161 · function

```
FAnimTransitionNodeDetails::CustomizeDetails::__anonf66268a00202()
```

Лямбда AST · строки 161–161

```
161 Захват лямбды — [TransNode]
161 Возвращает TransNode->bSharedRules
```

<a id="sym-1025737"></a>

## FAnimTransitionNodeDetails::CustomizeDetails::__anonf66268a00302

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.cpp, строка 261 · function

```
FAnimTransitionNodeDetails::CustomizeDetails::__anonf66268a00302()
```

Лямбда AST · строки 261–261

```
261 Захват лямбды — [TransNode]
261 Возвращает FText::FromString(TransNode->SharedCrossfadeName)
```

<a id="sym-1025738"></a>

## FAnimTransitionNodeDetails::CustomizeDetails::__anonf66268a00402

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.cpp, строка 262 · function

```
FAnimTransitionNodeDetails::CustomizeDetails::__anonf66268a00402()
```

Лямбда AST · строки 262–262

```
262 Захват лямбды — [TransNode]
262 Возвращает TransNode->bSharedCrossfade
```

<a id="sym-1025739"></a>

## FAnimTransitionNodeDetails::OnPromoteToSharedClick

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.cpp, строка 291 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FReply FAnimTransitionNodeDetails::OnPromoteToSharedClick(bool RuleShare)
```

AST · строки 291–314

```
293 Объявляет — TSharedPtr< SWindow > Parent = FSlateApplication::Get().GetActiveTopLevelWindow();
294 Если ( Parent.IsValid() )
297   Объявляет — TSharedRef<STextEntryPopup> TextEntry = SNew(STextEntryPopup) .Label( LOCTEXT("PromoteAnimTransitionNodeToSharedLabel", "Shared Transition Name") ) .OnTextCommitted(this, &FAnimTransitionNodeDetails::PromoteToShared, RuleShare);
303   Вызывает FSlateApplication::Get().PushMenu( Parent.ToSharedRef(), FWidgetPath(), TextEntry, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect( FPopupTransitionEffect::TypeInPopup ) )
310   Записывает в TextEntryWidget значение TextEntry
313 Возвращает FReply::Handled()
```

<a id="sym-1025740"></a>

## FAnimTransitionNodeDetails::PromoteToShared

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.cpp, строка 316 · function

```
void FAnimTransitionNodeDetails::PromoteToShared(const FText & NewTransitionName,ETextCommit::Type CommitInfo,bool bRuleShare)
```

AST · строки 316–335

```
318 Если (CommitInfo == ETextCommit::OnEnter)
320   Если (UAnimStateTransitionNode* TransNode = TransitionNode.Get())
322     Если (bRuleShare)
324       Вызывает TransNode->MakeRulesShareable(NewTransitionName.ToString())
325       Вызывает AssignUniqueColorsToAllSharedNodes(TransNode->GetGraph())
327     Иначе
329       Вызывает TransNode->MakeCrossfadeShareable(NewTransitionName.ToString())
334 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1025741"></a>

## FAnimTransitionNodeDetails::OnUnshareClick

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.cpp, строка 337 · function

```
FReply FAnimTransitionNodeDetails::OnUnshareClick(bool bUnshareRule)
```

AST · строки 337–352

```
339 Если (UAnimStateTransitionNode* TransNode = TransitionNode.Get())
341   Если (bUnshareRule)
343     Вызывает TransNode->UnshareRules()
345   Иначе
347     Вызывает TransNode->UnshareCrossade()
351 Возвращает FReply::Handled()
```

<a id="sym-1025742"></a>

## FAnimTransitionNodeDetails::OnGetShareableNodesMenu

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.cpp, строка 354 · function

```
TSharedRef<SWidget> FAnimTransitionNodeDetails::OnGetShareableNodesMenu(bool bShareRules)
```

AST · строки 354–428

```
356 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
358 Объявляет — FText SectionText;
360 Если (bShareRules)
362   Записывает в SectionText значение LOCTEXT("PickSharedAnimTransition", "Shared Transition Rules")
364 Иначе
366   Записывает в SectionText значение LOCTEXT("PickSharedAnimCrossfadeSettings", "Shared Settings")
369 Вызывает MenuBuilder.BeginSection("AnimTransitionSharableNodes", SectionText)
371 Если (UAnimStateTransitionNode* RawTransitionNode = TransitionNode.Get())
373   Объявляет — const UEdGraph* CurrentGraph = RawTransitionNode->GetGraph();
376   Объявляет — TMultiMap<FString, UAnimStateTransitionNode*> SharedTransitions;
377   Если (UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(CurrentGraph))
379     Объявляет — TArray<UAnimStateNodeBase*> StateNodes;
380     Вызывает FBlueprintEditorUtils::GetAllNodesOfClassEx<UAnimStateNodeBase>(Blueprint, StateNodes)
382     Перебор — for (UAnimStateNodeBase* StateNodeBase : StateNodes)
384       Если (UAnimStateTransitionNode* GraphTransNode = Cast<UAnimStateTransitionNode>(StateNodeBase))
386         Если (bShareRules && !GraphTransNode->SharedRulesName.IsEmpty())
388           Вызывает SharedTransitions.Add(GraphTransNode->SharedRulesName, GraphTransNode)
391         Если (!bShareRules && !GraphTransNode->SharedCrossfadeName.IsEmpty())
393           Вызывает SharedTransitions.Add(GraphTransNode->SharedCrossfadeName, GraphTransNode)
400   Объявляет — TSet<FString> SharedTransitionKeys;
401   Вызывает SharedTransitions.GetKeys(SharedTransitionKeys)
404   Объявляет — TArray<UAnimStateTransitionNode*> UsedIn;
405   Перебор — for (const FString& Key : SharedTransitionKeys)
407     Вызывает UsedIn.Reset()
408     Вызывает SharedTransitions.MultiFind(Key, UsedIn, /*bMaintainOrder=*/true)
409     Если (UsedIn.IsEmpty())
411       Переходит к следующей итерации — continue;
414     Объявляет — FTextBuilder ToolTipBuilder;
415     Вызывает ToolTipBuilder.AppendLine(LOCTEXT("AnimTransitionUsedBy", "Used by:"))
416     Перебор — for (const UAnimStateTransitionNode* UsedInTransitionNode : UsedIn)
418       Вызывает ToolTipBuilder.AppendLine(UsedInTransitionNode->GetGraph()->GetName())
421     Объявляет — FUIAction Action = FUIAction( FExecuteAction::CreateSP(this, &FAnimTransitionNodeDetails::BecomeSharedWith, UsedIn[0], bShareRules));
422     Вызывает MenuBuilder.AddMenuEntry( FText::FromString(Key), ToolTipBuilder.ToText(), FSlateIcon(), Action)
425 Вызывает MenuBuilder.EndSection()
427 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1025743"></a>

## FAnimTransitionNodeDetails::BecomeSharedWith

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.cpp, строка 430 · function

```
void FAnimTransitionNodeDetails::BecomeSharedWith(UAnimStateTransitionNode * NewNode,bool bShareRules)
```

AST · строки 430–443

```
432 Если (UAnimStateTransitionNode* TransNode = TransitionNode.Get())
434   Если (bShareRules)
436     Вызывает TransNode->UseSharedRules(NewNode)
438   Иначе
440     Вызывает TransNode->UseSharedCrossfade(NewNode)
```

<a id="sym-1025744"></a>

## FAnimTransitionNodeDetails::AssignUniqueColorsToAllSharedNodes

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.cpp, строка 445 · function

```
void FAnimTransitionNodeDetails::AssignUniqueColorsToAllSharedNodes(UEdGraph * CurrentGraph)
```

AST · строки 445–468

```
447 Объявляет — TArray<UEdGraph*> SourceList;
448 Цикл — for (int32 idx=0; idx < CurrentGraph->Nodes.Num(); idx++)
450   Если (UAnimStateTransitionNode* Node = Cast<UAnimStateTransitionNode>(CurrentGraph->Nodes[idx]))
452     Если (Node->bSharedRules)
454       Объявляет — int32 colorIdx = SourceList.AddUnique(Node->BoundGraph)+1;
456       Объявляет — FLinearColor SharedColor;
457       Записывает в SharedColor.R значение (colorIdx & 1 ? 1.0f : 0.15f)
458       Записывает в SharedColor.G значение (colorIdx & 2 ? 1.0f : 0.15f)
459       Записывает в SharedColor.B значение (colorIdx & 4 ? 1.0f : 0.15f)
460       Записывает в SharedColor.A значение 1.0f
464       Записывает в Node->SharedColor значение SharedColor
```

<a id="sym-1025745"></a>

## FAnimTransitionNodeDetails::OnClickEditBlendGraph

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.cpp, строка 470 · function

```
FReply FAnimTransitionNodeDetails::OnClickEditBlendGraph()
```

AST · строки 470–481

```
472 Если (UAnimStateTransitionNode* TransitionNodePtr = TransitionNode.Get())
474   Если (TransitionNodePtr->CustomTransitionGraph != NULL)
476     Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(TransitionNodePtr->CustomTransitionGraph)
480 Возвращает FReply::Handled()
```

<a id="sym-1025746"></a>

## FAnimTransitionNodeDetails::GetBlendGraphButtonVisibility

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.cpp, строка 483 · function

```
EVisibility FAnimTransitionNodeDetails::GetBlendGraphButtonVisibility(bool bMultiSelect) const
```

AST · строки 483–497

```
485 Если (!bMultiSelect)
487   Если (UAnimStateTransitionNode* TransitionNodePtr = TransitionNode.Get())
489     Если (TransitionNodePtr->LogicType == ETransitionLogicType::TLT_Custom)
491       Возвращает EVisibility::Visible
496 Возвращает EVisibility::Hidden
```

<a id="sym-1025747"></a>

## FAnimTransitionNodeDetails::GetTransitionEventProperty

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.cpp, строка 499 · function

```
TSharedPtr<IPropertyHandle> FAnimTransitionNodeDetails::GetTransitionEventProperty(const IDetailCategoryBuilder & TransitionCategory,const FString & TransitionName)
```

AST · строки 499–503

```
501 Объявляет — TSharedPtr<IPropertyHandle> NameProperty = TransitionCategory.GetParentLayout().GetProperty(*(TransitionName + TEXT(".NotifyName")));
502 Возвращает NameProperty
```

<a id="sym-1025748"></a>

## FAnimTransitionNodeDetails::AddTransitionEventField

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.cpp, строка 505 · function

```
void FAnimTransitionNodeDetails::AddTransitionEventField(IDetailCategoryBuilder & TransitionCategory,const FString & TransitionName)
```

AST · строки 505–509

```
507 Объявляет — TSharedPtr<IPropertyHandle> Property = GetTransitionEventProperty(TransitionCategory, TransitionName);
508 Вызывает BuildTransitionEventRow(TransitionCategory.AddProperty(Property), Property)
```

<a id="sym-1025749"></a>

## FAnimTransitionNodeDetails::BuildTransitionEventRow

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.cpp, строка 511 · function

```
void FAnimTransitionNodeDetails::BuildTransitionEventRow(IDetailPropertyRow & Row,const TSharedPtr<IPropertyHandle> & NameProperty,const FText & InfoText)
```

AST · строки 511–546

```
513 Операция — Row.CustomWidget() .NameContent() [ SNew(SHorizontalBox) .ToolTipText(InfoText) .Visibility(EVisibility::Visible) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ NameProperty->GetParentHandle()->CreatePropertyNameWidget() ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .HAlign(HAlign_Right) .Padding(8.0f, 0.0f, 0.0f, 0.0f) [ SNew(SImage) .Visibility_Lambda([bShouldDisplay = !InfoText.IsEmpty()]() { return bShouldDisplay ? EVisibility::Visible : EVisibility::Hidden; }) .Image(FAppStyle::GetBrush("Icons.Info")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] ] .ValueContent() [ NameProperty->CreatePropertyValueWidget() ]
```

<a id="sym-1025750"></a>

## FAnimTransitionNodeDetails::BuildTransitionEventRow::__anonf66268a00502

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.cpp, строка 535 · function

```
FAnimTransitionNodeDetails::BuildTransitionEventRow::__anonf66268a00502()
```

Лямбда AST · строки 535–537

```
534 Захват лямбды — [bShouldDisplay = !InfoText.IsEmpty()]
536 Возвращает bShouldDisplay ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1025751"></a>

## FAnimTransitionNodeDetails::GetWidgetForInlineShareMenu

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.cpp, строка 548 · function

```
TSharedRef<SWidget> FAnimTransitionNodeDetails::GetWidgetForInlineShareMenu(const TAttribute<FText> & InSharedNameText,const TAttribute<bool> & bInIsCurrentlyShared,FOnClicked PromoteClick,FOnClicked DemoteClick,FOnGetContent GetContentMenu)
```

AST · строки 548–579

```
550 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew( SComboButton ) .ContentPadding(FMargin(4.0f, 2.0f)) .ToolTipText(LOCTEXT("UseSharedAnimationTransition_ToolTip", "Use Shared Transition")) .OnGetMenuContent( GetContentMenu ) .ButtonContent() [ SNew(STextBlock) .Text_Lambda( [bInIsCurrentlyShared, InSharedNameText]() { return bInIsCurrentlyShared.Get() ? InSharedNameText.Get() : LOCTEXT("SharedTransition", "Use Shared"); } ) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(3.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .ContentPadding(FMargin(4.0f, 2.0f)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Lambda([bInIsCurrentlyShared, DemoteClick, PromoteClick]() { return bInIsCurrentlyShared.Get() ? DemoteClick.Execute() : PromoteClick.Execute(); } ) .Text_Lambda([bInIsCurrentlyShared](){ return bInIsCurrentlyShared.Get() ? LOCTEXT("UnshareLabel", "Unshare") : LOCTEXT("ShareLabel", "Promote To Shared"); } ) .TextStyle(&FAppStyle::Get(), TEXT("TinyText")) ]
```

<a id="sym-1025752"></a>

## FAnimTransitionNodeDetails::GetWidgetForInlineShareMenu::__anonf66268a00602

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.cpp, строка 562 · function

```
FAnimTransitionNodeDetails::GetWidgetForInlineShareMenu::__anonf66268a00602()
```

Лямбда AST · строки 562–562

```
562 Захват лямбды — [bInIsCurrentlyShared, InSharedNameText]
562 Возвращает bInIsCurrentlyShared.Get() ? InSharedNameText.Get() : LOCTEXT("SharedTransition", "Use Shared")
```

<a id="sym-1025753"></a>

## FAnimTransitionNodeDetails::GetWidgetForInlineShareMenu::__anonf66268a00702

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.cpp, строка 575 · function

```
FAnimTransitionNodeDetails::GetWidgetForInlineShareMenu::__anonf66268a00702()
```

Лямбда AST · строки 575–575

```
575 Захват лямбды — [bInIsCurrentlyShared, DemoteClick, PromoteClick]
575 Возвращает bInIsCurrentlyShared.Get() ? DemoteClick.Execute() : PromoteClick.Execute()
```

<a id="sym-1025754"></a>

## FAnimTransitionNodeDetails::GetWidgetForInlineShareMenu::__anonf66268a00802

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.cpp, строка 576 · function

```
FAnimTransitionNodeDetails::GetWidgetForInlineShareMenu::__anonf66268a00802()
```

Лямбда AST · строки 576–576

```
576 Захват лямбды — [bInIsCurrentlyShared]
576 Возвращает bInIsCurrentlyShared.Get() ? LOCTEXT("UnshareLabel", "Unshare") : LOCTEXT("ShareLabel", "Promote To Shared")
```

<a id="sym-1025755"></a>

## FAnimTransitionNodeDetails::OnBlendProfileChanged

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.cpp, строка 581 · function

```
void FAnimTransitionNodeDetails::OnBlendProfileChanged(UBlendProfile * NewProfile,TSharedPtr<IPropertyHandle> ProfileProperty)
```

AST · строки 581–587

```
583 Если (ProfileProperty.IsValid())
585   Вызывает ProfileProperty->SetValue((const UObject*&)NewProfile)
```

<a id="sym-1025756"></a>

## FAnimTransitionNodeDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.h, строка 31 · prototype

```
TSharedRef<IDetailCustomization> FAnimTransitionNodeDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025733)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1025757"></a>

## FAnimTransitionNodeDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.h, строка 34 · prototype

```
void FAnimTransitionNodeDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1025758"></a>

## FAnimTransitionNodeDetails::GetTransitionEventProperty

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.h, строка 37 · prototype

```
TSharedPtr<IPropertyHandle> FAnimTransitionNodeDetails::GetTransitionEventProperty(const IDetailCategoryBuilder & TransitionCategory,const FString & TransitionName)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025747)

<a id="sym-1025759"></a>

## FAnimTransitionNodeDetails::AddTransitionEventField

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.h, строка 38 · prototype

```
void FAnimTransitionNodeDetails::AddTransitionEventField(IDetailCategoryBuilder & TransitionCategory,const FString & TransitionName)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025748)

<a id="sym-1025760"></a>

## FAnimTransitionNodeDetails::BuildTransitionEventRow

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.h, строка 39 · prototype

```
void FAnimTransitionNodeDetails::BuildTransitionEventRow(IDetailPropertyRow & Row,const TSharedPtr<IPropertyHandle> & NameProperty,const FText & InfoText=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-1026.md#sym-1025749)

<a id="sym-1025761"></a>

## FAnimTransitionNodeDetails::OnClickEditBlendGraph

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.h, строка 41 · prototype

```
FReply FAnimTransitionNodeDetails::OnClickEditBlendGraph()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025745)

<a id="sym-1025762"></a>

## FAnimTransitionNodeDetails::GetBlendGraphButtonVisibility

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.h, строка 42 · prototype

```
EVisibility FAnimTransitionNodeDetails::GetBlendGraphButtonVisibility(bool bMultiSelect) const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025746)

<a id="sym-1025763"></a>

## FAnimTransitionNodeDetails::GetWidgetForInlineShareMenu

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.h, строка 44 · prototype

```
TSharedRef<SWidget> FAnimTransitionNodeDetails::GetWidgetForInlineShareMenu(const TAttribute<FText> & InSharedNameText,const TAttribute<bool> & bInIsCurrentlyShared,FOnClicked PromoteClick,FOnClicked DemoteClick,FOnGetContent GetContentMenu)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025751)

<a id="sym-1025764"></a>

## FAnimTransitionNodeDetails::OnPromoteToSharedClick

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.h, строка 46 · prototype

```
FReply FAnimTransitionNodeDetails::OnPromoteToSharedClick(bool RuleShare)
```

Реализация для этой записи пока не установлена.

<a id="sym-1025765"></a>

## FAnimTransitionNodeDetails::PromoteToShared

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.h, строка 47 · prototype

```
void FAnimTransitionNodeDetails::PromoteToShared(const FText & NewTransitionName,ETextCommit::Type CommitInfo,bool bRuleShare)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025740)

<a id="sym-1025766"></a>

## FAnimTransitionNodeDetails::OnUnshareClick

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.h, строка 48 · prototype

```
FReply FAnimTransitionNodeDetails::OnUnshareClick(bool bUnshareRule)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025741)

<a id="sym-1025767"></a>

## FAnimTransitionNodeDetails::OnGetShareableNodesMenu

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.h, строка 49 · prototype

```
TSharedRef<SWidget> FAnimTransitionNodeDetails::OnGetShareableNodesMenu(bool bShareRules)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025742)

<a id="sym-1025768"></a>

## FAnimTransitionNodeDetails::BecomeSharedWith

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.h, строка 50 · prototype

```
void FAnimTransitionNodeDetails::BecomeSharedWith(UAnimStateTransitionNode * NewNode,bool bShareRules)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025743)

<a id="sym-1025769"></a>

## FAnimTransitionNodeDetails::AssignUniqueColorsToAllSharedNodes

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.h, строка 51 · prototype

```
void FAnimTransitionNodeDetails::AssignUniqueColorsToAllSharedNodes(UEdGraph * CurrentGraph)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025744)

<a id="sym-1025770"></a>

## FAnimTransitionNodeDetails::OnBlendProfileChanged

Source/Editor/DetailCustomizations/Private/AnimTransitionNodeDetails.h, строка 53 · prototype

```
void FAnimTransitionNodeDetails::OnBlendProfileChanged(UBlendProfile * NewProfile,TSharedPtr<IPropertyHandle> ProfileProperty)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025755)

<a id="sym-1025771"></a>

## FAnimationAssetDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/AnimationAssetDetail.cpp, строка 30 · function

```
TSharedRef<IDetailCustomization> FAnimationAssetDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FAnimationAssetDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает MakeShareable(new FAnimationAssetDetails)
```

<a id="sym-1025772"></a>

## FAnimationAssetDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/AnimationAssetDetail.cpp, строка 35 · function

```
void FAnimationAssetDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 35–78

```
37 Объявляет — const TArray< TWeakObjectPtr<UObject> >& SelectedObjectsList = DetailBuilder.GetSelectedObjects();
39 Цикл — for (auto SelectionIt = SelectedObjectsList.CreateConstIterator(); SelectionIt; ++SelectionIt)
41   Если (UAnimationAsset* TestAsset = Cast<UAnimationAsset>(SelectionIt->Get()))
43     Если (TargetSkeleton.IsValid() && !TestAsset->GetSkeleton()->IsCompatibleForEditor(TargetSkeleton.Get()))
45       Записывает в TargetSkeleton значение nullptr
46       Выходит из ближайшего цикла или switch — break;
48     Иначе
50       Записывает в TargetSkeleton значение TestAsset->GetSkeleton()
57 Записывает в PreviewPoseAssetHandler значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UAnimationAsset, PreviewPoseAsset))
60 Объявляет — IDetailCategoryBuilder& AnimationCategory = DetailBuilder.EditCategory("Animation");
61 Операция — AnimationCategory .AddCustomRow(PreviewPoseAssetHandler->GetPropertyDisplayName()) .RowTag(PreviewPoseAssetHandler->GetProperty()->GetFName()) .NameContent() [ PreviewPoseAssetHandler->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(200.f) [ SNew(SObjectPropertyEntryBox) .AllowedClass(UPoseAsset::StaticClass()) .OnShouldFilterAsset(this, &FAnimationAssetDetails::ShouldFilterAsset) .PropertyHandle(PreviewPoseAssetHandler) ]
77 Вызывает DetailBuilder.HideProperty(PreviewPoseAssetHandler)
```

<a id="sym-1025773"></a>

## FAnimationAssetDetails::OnPreviewPoseAssetChanged

Source/Editor/DetailCustomizations/Private/AnimationAssetDetail.cpp, строка 80 · function

```
void FAnimationAssetDetails::OnPreviewPoseAssetChanged(const FAssetData & AssetData)
```

AST · строки 80–83

```
82 Вызывает ensureAlways(PreviewPoseAssetHandler->SetValue(AssetData) == FPropertyAccess::Result::Success)
82 Операция — ;
```

<a id="sym-1025774"></a>

## FAnimationAssetDetails::ShouldFilterAsset

Source/Editor/DetailCustomizations/Private/AnimationAssetDetail.cpp, строка 85 · function

```
bool FAnimationAssetDetails::ShouldFilterAsset(const FAssetData & AssetData)
```

AST · строки 85–93

```
87 Если (TargetSkeleton.IsValid())
89   Возвращает !TargetSkeleton->IsCompatibleForEditor(AssetData)
92 Возвращает true
```

<a id="sym-1025775"></a>

## FAnimationAssetDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/AnimationAssetDetails.h, строка 18 · prototype

```
TSharedRef<IDetailCustomization> FAnimationAssetDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025771)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1025776"></a>

## FAnimationAssetDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/AnimationAssetDetails.h, строка 21 · prototype

```
void FAnimationAssetDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025772)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1025777"></a>

## FAnimationAssetDetails::OnPreviewPoseAssetChanged

Source/Editor/DetailCustomizations/Private/AnimationAssetDetails.h, строка 29 · prototype

```
void FAnimationAssetDetails::OnPreviewPoseAssetChanged(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025773)

Комментарий исходника

```
replacing source animation
```

<a id="sym-1025778"></a>

## FAnimationAssetDetails::ShouldFilterAsset

Source/Editor/DetailCustomizations/Private/AnimationAssetDetails.h, строка 30 · prototype

```
bool FAnimationAssetDetails::ShouldFilterAsset(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025774)

<a id="sym-1025779"></a>

## FAssetImportDataCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.cpp, строка 37 · function

```
TSharedRef<IPropertyTypeCustomization> FAssetImportDataCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FAssetImportDataCustomization . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает MakeShareable( new FAssetImportDataCustomization )
```

<a id="sym-1025780"></a>

## FAssetImportDataCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.cpp, строка 42 · function

```
void FAssetImportDataCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-1025781"></a>

## FAssetImportDataCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.cpp, строка 46 · function

```
void FAssetImportDataCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 46–194

```
48 Записывает в PropertyHandle значение InPropertyHandle
50 Объявляет — auto Font = IDetailLayoutBuilder::GetDetailFont();
52 Объявляет — FAssetImportInfo* Info = GetEditStruct();
53 Если (Info)
55   Объявляет — const FText SourceFileText = LOCTEXT("SourceFile", "Source File");
56   Объявляет — int32 NumSourceFiles = Info->SourceFiles.Num() ? Info->SourceFiles.Num() : 1;
58   Цикл — for (int32 Index = 0; Index < NumSourceFiles; ++Index)
60     Объявляет — FText SourceFileLabel = SourceFileText;
61     Если (Info->SourceFiles.IsValidIndex(Index) && Info->SourceFiles[Index].DisplayLabelName.Len() > 0)
63       Записывает в SourceFileLabel значение FText::FromString(SourceFileText.ToString() + TEXT(" (") + Info->SourceFiles[Index].DisplayLabelName + TEXT(")"))
66     Операция — ChildBuilder.AddCustomRow(SourceFileLabel) .NameContent() [ SNew(STextBlock) .Text(SourceFileLabel) .Font(Font) ] .ValueContent() .HAlign(HAlign_Fill) .MaxDesiredWidth(TOptional<float>()) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SEditableText) .IsReadOnly(true) .Text(this, &FAssetImportDataCustomization::GetFilenameText, Index) .ToolTipText(this, &FAssetImportDataCustomization::GetFilenameText, Index) .Font(Font) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .OnClicked(this, &FAssetImportDataCustomization::OnChangePathClicked, Index) .ToolTipText(LOCTEXT("ChangePath_Tooltip", "Browse for a new source file path")) [ SNew(STextBlock) .Text(LOCTEXT("...", "...")) .Font(Font) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(this, &FAssetImportDataCustomization::OnClearPathClicked, Index) .ToolTipText(LOCTEXT("ClearPath_Tooltip", "Clear this source file information from the asset")) [ SNew(SImage) .Image(FAppStyle::GetBrush("Cross")) ] ] ]
118     Операция — ChildBuilder.AddCustomRow(SourceFileText) .ValueContent() .HAlign(HAlign_Fill) .MaxDesiredWidth(TOptional<float>()) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0f) [ SNew(SEditableText) .IsReadOnly(true) .Text(this, &FAssetImportDataCustomization::GetTimestampText, Index) .Font(Font) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .IsEnabled(this, &FAssetImportDataCustomization::IsPropagateFromAbovePathEnable, Index) .OnClicked(this, &FAssetImportDataCustomization::OnPropagateFromAbovePathClicked, Index) .ToolTipText(LOCTEXT("PropagateFromAbovePath_Tooltip", "Use the above source path to set this path.")) [ SNew(SImage) .Image(FAppStyle::GetBrush("ArrowDown")) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .IsEnabled(this, &FAssetImportDataCustomization::IsPropagateFromBelowPathEnable, Index) .OnClicked(this, &FAssetImportDataCustomization::OnPropagateFromBelowPathClicked, Index) .ToolTipText(LOCTEXT("PropagateFromBelowPath_Tooltip", "Use the below source path to set this path.")) [ SNew(SImage) .Image(FAppStyle::GetBrush("ArrowUp")) ] ] ]
170 Иначе
172   Операция — ChildBuilder.AddCustomRow(FText::GetEmpty()) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("ClearAllSourceData", "Clear all the source file information from the asset.")) .Font(Font) ] .ValueContent() .HAlign(HAlign_Left) [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(this, &FAssetImportDataCustomization::OnClearAllPathsClicked) .ToolTipText(LOCTEXT("ClearAllSourceData_Tooltip", "Clear all the source file information from the asset.")) [ SNew(SImage) .Image(FAppStyle::GetBrush("Cross")) ] ]
```

<a id="sym-1025782"></a>

## FAssetImportDataCustomization::GetFilenameText

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.cpp, строка 196 · function

```
FText FAssetImportDataCustomization::GetFilenameText(int32 Index) const
```

AST · строки 196–207

```
198 Объявляет — FAssetImportInfo* Info = GetEditStruct();
199 Если (Info)
201   Если (Info->SourceFiles.IsValidIndex(Index))
203     Возвращает FText::FromString(Info->SourceFiles[Index].RelativeFilename)
206 Возвращает LOCTEXT("NoFilenameFound", "No Source Path Set")
```

<a id="sym-1025783"></a>

## FAssetImportDataCustomization::GetTimestampText

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.cpp, строка 209 · function

```
FText FAssetImportDataCustomization::GetTimestampText(int32 Index) const
```

AST · строки 209–220

```
211 Объявляет — FAssetImportInfo* Info = GetEditStruct();
212 Если (Info)
214   Если (Info->SourceFiles.IsValidIndex(Index))
216     Возвращает FText::FromString(Info->SourceFiles[Index].Timestamp.ToString())
219 Возвращает FText()
```

<a id="sym-1025784"></a>

## FAssetImportDataCustomization::GetEditStruct

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.cpp, строка 223 · function

```
FAssetImportInfo * FAssetImportDataCustomization::GetEditStruct() const
```

AST · строки 223–237

```
225 Объявляет — TArray<FAssetImportInfo*> AssetImportInfo;
227 Если (PropertyHandle->IsValidHandle())
229   Вызывает PropertyHandle->AccessRawData(reinterpret_cast<TArray<void*>&>(AssetImportInfo))
232 Если (AssetImportInfo.Num() == 1)
234   Возвращает AssetImportInfo[0]
236 Возвращает nullptr
```

<a id="sym-1025785"></a>

## FAssetImportDataCustomization::GetEditStructs

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.cpp, строка 239 · function

```
TArray<FAssetImportInfo * > FAssetImportDataCustomization::GetEditStructs() const
```

AST · строки 239–249

```
241 Объявляет — TArray<FAssetImportInfo*> AssetImportInfo;
243 Если (PropertyHandle->IsValidHandle())
245   Вызывает PropertyHandle->AccessRawData(reinterpret_cast<TArray<void*>&>(AssetImportInfo))
248 Возвращает AssetImportInfo
```

<a id="sym-1025786"></a>

## FAssetImportDataCustomization::GetOuterClass

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.cpp, строка 251 · function

```
UAssetImportData * FAssetImportDataCustomization::GetOuterClass() const
```

AST · строки 251–259

```
253 Объявляет — static TArray<UObject*> OuterObjects;
254 Вызывает OuterObjects.Reset()
256 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
258 Возвращает OuterObjects.Num() ? Cast<UAssetImportData>(OuterObjects[0]) : nullptr
```

<a id="sym-1025787"></a>

## FAssetImportDataCustomization::GetAllAssetImportData

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.cpp, строка 261 · function

```
TArray<UAssetImportData * > FAssetImportDataCustomization::GetAllAssetImportData() const
```

AST · строки 261–273

```
263 Объявляет — TArray<UObject*> OuterObjects;
264 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
266 Объявляет — TArray<UAssetImportData*> AllAssetImportData;
267 Перебор — for (UObject* Data : OuterObjects)
269   Вызывает AllAssetImportData.Add(Cast<UAssetImportData>(Data))
272 Возвращает AllAssetImportData
```

<a id="sym-1025788"></a>

## FImportDataSourceFileTransactionScope::FImportDataSourceFileTransactionScope

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.cpp, строка 278 · function

```
FImportDataSourceFileTransactionScope::FImportDataSourceFileTransactionScope(FText TransactionName,UAssetImportData * InImportData)
```

AST · строки 278–291

```
280 Вызывает check(InImportData)
281 Записывает в ImportData значение InImportData
282 Объявляет — FScopedTransaction Transaction(TransactionName);
284 Записывает в bIsTransactionnal значение (ImportData->GetFlags() & RF_Transactional) > 0
285 Если (!bIsTransactionnal)
287   Вызывает ImportData->SetFlags(RF_Transactional)
290 Вызывает ImportData->Modify()
```

<a id="sym-1025789"></a>

## FImportDataSourceFileTransactionScope::~FImportDataSourceFileTransactionScope

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.cpp, строка 293 · function

```
FImportDataSourceFileTransactionScope::~FImportDataSourceFileTransactionScope()
```

AST · строки 293–300

```
295 Если (!bIsTransactionnal)
297   Вызывает ImportData->ClearFlags(RF_Transactional)
299 Вызывает ImportData->MarkPackageDirty()
```

<a id="sym-1025790"></a>

## FAssetImportDataCustomization::OnChangePathClicked

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.cpp, строка 306 · function

```
FReply FAssetImportDataCustomization::OnChangePathClicked(int32 Index) const
```

AST · строки 306–333

```
308 Объявляет — UAssetImportData* ImportData = GetOuterClass();
309 Объявляет — UObject* Obj = ImportData ? ImportData->GetOuter() : nullptr;
311 Объявляет — FAssetImportInfo* Info = GetEditStruct();
313 Если (!Obj)
315   Возвращает FReply::Handled()
318 Объявляет — TArray<FString> OpenFilenames;
319 Вызывает FReimportManager::Instance()->GetNewReimportPath(Obj, OpenFilenames)
320 Если (OpenFilenames.Num() == 1 && !OpenFilenames[0].IsEmpty())
322   Объявляет — FImportDataSourceFileTransactionScope TransactionScope(LOCTEXT("SourceReimportChangePath", "Change source file path"), ImportData);
323   Если (!Info || !Info->SourceFiles.IsValidIndex(Index))
325     Вызывает ImportData->UpdateFilenameOnly(FPaths::ConvertRelativePathToFull(OpenFilenames[0]))
327   Иначе
329     Вызывает ImportData->UpdateFilenameOnly(FPaths::ConvertRelativePathToFull(OpenFilenames[0]), Index)
332 Возвращает FReply::Handled()
```

<a id="sym-1025791"></a>

## FAssetImportDataCustomization::OnClearPathClicked

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.cpp, строка 335 · function

```
FReply FAssetImportDataCustomization::OnClearPathClicked(int32 Index) const
```

AST · строки 335–348

```
337 Объявляет — UAssetImportData* ImportData = GetOuterClass();
338 Если (ImportData && ImportData->SourceData.SourceFiles.IsValidIndex(Index))
340   Объявляет — FImportDataSourceFileTransactionScope TransactionScope(LOCTEXT("SourceReimportClearPath", "Clear Source file path"), ImportData);
342   Записывает в ImportData->SourceData.SourceFiles[Index].RelativeFilename значение FString()
343   Записывает в ImportData->SourceData.SourceFiles[Index].FileHash значение FMD5Hash()
344   Записывает в ImportData->SourceData.SourceFiles[Index].Timestamp значение 0
347 Возвращает FReply::Handled()
```

<a id="sym-1025792"></a>

## FAssetImportDataCustomization::OnClearAllPathsClicked

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.cpp, строка 350 · function

```
FReply FAssetImportDataCustomization::OnClearAllPathsClicked() const
```

AST · строки 350–369

```
352 Объявляет — TArray<UAssetImportData*> ImportDatas = GetAllAssetImportData();
354 Объявляет — FScopedTransaction Transaction(LOCTEXT("ClearAllSourceFilePaths", "Clear all source file paths"));
355 Перебор — for (UAssetImportData* ImportData : ImportDatas)
357   Объявляет — FImportDataSourceFileTransactionScope TransactionScope(LOCTEXT("SourceReimportClearPath", "Clear Source file path"), ImportData);
360   Перебор — for (FAssetImportInfo::FSourceFile& SourceFile : ImportData->SourceData.SourceFiles)
362     Записывает в SourceFile.RelativeFilename значение FString()
363     Записывает в SourceFile.FileHash значение FMD5Hash()
364     Записывает в SourceFile.Timestamp значение 0
368 Возвращает FReply::Handled()
```

<a id="sym-1025793"></a>

## FAssetImportDataCustomization::IsPropagateFromAbovePathEnable

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.cpp, строка 371 · function

```
bool FAssetImportDataCustomization::IsPropagateFromAbovePathEnable(int32 Index) const
```

AST · строки 371–375

```
373 Объявляет — UAssetImportData* ImportData = GetOuterClass();
374 Возвращает (ImportData && ImportData->SourceData.SourceFiles.IsValidIndex(Index) && ImportData->SourceData.SourceFiles.IsValidIndex(Index - 1))
```

<a id="sym-1025794"></a>

## FAssetImportDataCustomization::IsPropagateFromBelowPathEnable

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.cpp, строка 377 · function

```
bool FAssetImportDataCustomization::IsPropagateFromBelowPathEnable(int32 Index) const
```

AST · строки 377–381

```
379 Объявляет — UAssetImportData* ImportData = GetOuterClass();
380 Возвращает (ImportData && ImportData->SourceData.SourceFiles.IsValidIndex(Index) && ImportData->SourceData.SourceFiles.IsValidIndex(Index + 1))
```

<a id="sym-1025795"></a>

## FAssetImportDataCustomization::PropagatePath

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.cpp, строка 383 · function

```
void FAssetImportDataCustomization::PropagatePath(int32 SrcIndex,int32 DstIndex) const
```

AST · строки 383–393

```
385 Объявляет — UAssetImportData* ImportData = GetOuterClass();
386 Если (ImportData && ImportData->SourceData.SourceFiles.IsValidIndex(DstIndex) && ImportData->SourceData.SourceFiles.IsValidIndex(SrcIndex))
388   Объявляет — FImportDataSourceFileTransactionScope TransactionScope(LOCTEXT("SourceReimportPropagateFromAbove", "Propagate source file path"), ImportData);
389   Объявляет — FString OriginalLabel = ImportData->SourceData.SourceFiles[DstIndex].DisplayLabelName;
390   Записывает в ImportData->SourceData.SourceFiles[DstIndex] значение ImportData->SourceData.SourceFiles[SrcIndex]
391   Записывает в ImportData->SourceData.SourceFiles[DstIndex].DisplayLabelName значение OriginalLabel
```

<a id="sym-1025796"></a>

## FAssetImportDataCustomization::OnPropagateFromAbovePathClicked

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.cpp, строка 395 · function

```
FReply FAssetImportDataCustomization::OnPropagateFromAbovePathClicked(int32 Index) const
```

AST · строки 395–399

```
397 Вызывает PropagatePath(Index - 1, Index)
398 Возвращает FReply::Handled()
```

<a id="sym-1025797"></a>

## FAssetImportDataCustomization::OnPropagateFromBelowPathClicked

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.cpp, строка 402 · function

```
FReply FAssetImportDataCustomization::OnPropagateFromBelowPathClicked(int32 Index) const
```

AST · строки 402–406

```
404 Вызывает PropagatePath(Index + 1, Index)
405 Возвращает FReply::Handled()
```

<a id="sym-1025798"></a>

## FAssetImportDataCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.h, строка 22 · prototype

```
TSharedRef<IPropertyTypeCustomization> FAssetImportDataCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025779)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1025799"></a>

## FAssetImportDataCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.h, строка 25 · prototype

```
void FAssetImportDataCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025780)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1025800"></a>

## FAssetImportDataCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.h, строка 26 · prototype

```
void FAssetImportDataCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025781)

<a id="sym-1025801"></a>

## FAssetImportDataCustomization::OnChangePathClicked

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.h, строка 31 · prototype

```
FReply FAssetImportDataCustomization::OnChangePathClicked(int32 Index) const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025790)

Комментарий исходника

```
Handle the user wanting to change a specific source path
```

<a id="sym-1025802"></a>

## FAssetImportDataCustomization::OnClearPathClicked

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.h, строка 34 · prototype

```
FReply FAssetImportDataCustomization::OnClearPathClicked(int32 Index) const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025791)

Комментарий исходника

```
Handle the user requesting that the specified index be cleared
```

<a id="sym-1025803"></a>

## FAssetImportDataCustomization::OnClearAllPathsClicked

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.h, строка 36 · prototype

```
FReply FAssetImportDataCustomization::OnClearAllPathsClicked() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025792)

<a id="sym-1025804"></a>

## FAssetImportDataCustomization::OnPropagateFromAbovePathClicked

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.h, строка 39 · prototype

```
FReply FAssetImportDataCustomization::OnPropagateFromAbovePathClicked(int32 Index) const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025796)

Комментарий исходника

```
Handle the user requesting that the Path use at Index - 1 will be replace the path at Index
```

<a id="sym-1025805"></a>

## FAssetImportDataCustomization::IsPropagateFromAbovePathEnable

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.h, строка 40 · prototype

```
bool FAssetImportDataCustomization::IsPropagateFromAbovePathEnable(int32 Index) const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025793)

<a id="sym-1025806"></a>

## FAssetImportDataCustomization::OnPropagateFromBelowPathClicked

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.h, строка 43 · prototype

```
FReply FAssetImportDataCustomization::OnPropagateFromBelowPathClicked(int32 Index) const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025797)

Комментарий исходника

```
Handle the user requesting that the Path use at Index + 1 will be replace the path at Index
```

<a id="sym-1025807"></a>

## FAssetImportDataCustomization::IsPropagateFromBelowPathEnable

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.h, строка 44 · prototype

```
bool FAssetImportDataCustomization::IsPropagateFromBelowPathEnable(int32 Index) const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025794)

<a id="sym-1025808"></a>

## FAssetImportDataCustomization::GetEditStruct

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.h, строка 47 · prototype

```
FAssetImportInfo * FAssetImportDataCustomization::GetEditStruct() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025784)

Комментарий исходника

```
Access the struct we are editing - returns null if we have more than one.
```

<a id="sym-1025809"></a>

## FAssetImportDataCustomization::GetEditStructs

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.h, строка 50 · prototype

```
TArray<FAssetImportInfo * > FAssetImportDataCustomization::GetEditStructs() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025785)

Комментарий исходника

```
Access all the structs we are editing
```

<a id="sym-1025810"></a>

## FAssetImportDataCustomization::GetOuterClass

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.h, строка 53 · prototype

```
UAssetImportData * FAssetImportDataCustomization::GetOuterClass() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025786)

Комментарий исходника

```
Access the outer class that contains this struct
```

<a id="sym-1025811"></a>

## FAssetImportDataCustomization::GetAllAssetImportData

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.h, строка 55 · prototype

```
TArray<UAssetImportData * > FAssetImportDataCustomization::GetAllAssetImportData() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025787)

<a id="sym-1025812"></a>

## FAssetImportDataCustomization::GetFilenameText

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.h, строка 58 · prototype

```
FText FAssetImportDataCustomization::GetFilenameText(int32 Index) const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025782)

Комментарий исходника

```
Get text for the UI
```

<a id="sym-1025813"></a>

## FAssetImportDataCustomization::GetTimestampText

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.h, строка 59 · prototype

```
FText FAssetImportDataCustomization::GetTimestampText(int32 Index) const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025783)

<a id="sym-1025814"></a>

## FAssetImportDataCustomization::PropagatePath

Source/Editor/DetailCustomizations/Private/AssetImportDataCustomization.h, строка 63 · prototype

```
void FAssetImportDataCustomization::PropagatePath(int32 SrcIndex,int32 DstIndex) const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025795)

<a id="sym-1025815"></a>

## FAssetViewerSettingsCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/AssetViewerSettingsCustomization.cpp, строка 33 · function

```
TSharedRef<IDetailCustomization> FAssetViewerSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FAssetViewerSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает MakeShareable(new FAssetViewerSettingsCustomization)
```

<a id="sym-1025816"></a>

## FAssetViewerSettingsCustomization::CustomizeDetails

Source/Editor/DetailCustomizations/Private/AssetViewerSettingsCustomization.cpp, строка 38 · function

```
void FAssetViewerSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 38–124

```
40 Записывает в ViewerSettings значение UAssetViewerSettings::Get()
43 Записывает в FileWatcherWidget значение SNew(SSettingsEditorCheckoutNotice) .ConfigFilePath(this, &FAssetViewerSettingsCustomization::SharedProfileConfigFilePath) .Visibility(this, &FAssetViewerSettingsCustomization::ShowFileWatcherWidget)
49 Объявляет — TSharedPtr<IPropertyHandle> ProfileHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UAssetViewerSettings, Profiles));
50 Вызывает check(ProfileHandle->IsValidHandle())
51 Вызывает ProfileHandle->MarkHiddenByCustomization()
54 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory("Settings", LOCTEXT("AssetViewerSettingsCategory", "Settings"), ECategoryPriority::Important);
56 Объявляет — const UEditorPerProjectUserSettings* PerProjectUserSettings = GetDefault<UEditorPerProjectUserSettings>();
57 Вызывает ensureMsgf(ViewerSettings && ViewerSettings->Profiles.IsValidIndex(PerProjectUserSettings->AssetViewerProfileIndex), TEXT("Invalid default settings pointer or current profile index"))
58 Вызывает check(ViewerSettings != nullptr)
59 Записывает в ProfileIndex значение ViewerSettings->Profiles.IsValidIndex(PerProjectUserSettings->AssetViewerProfileIndex) ? PerProjectUserSettings->AssetViewerProfileIndex : 0
62 Объявляет — TSharedPtr<IPropertyHandle> ProfilePropertyHandle = ProfileHandle->GetChildHandle(ProfileIndex);
63 Вызывает checkf(ProfileHandle->IsValidHandle(), TEXT("Invalid indexing into profiles child properties"))
64 Объявляет — uint32 PropertyCount = 0;
65 Вызывает ProfilePropertyHandle->GetNumChildren(PropertyCount)
67 Объявляет — TMap<FName, IDetailGroup*> SubcategoryToGroupMap;
69 Объявляет — FName NamePropertyName = GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, ProfileName);
70 Объявляет — FName SharedProfilePropertyName = GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, bSharedProfile);
71 Цикл — for (uint32 PropertyIndex = 0; PropertyIndex < PropertyCount; ++PropertyIndex)
73   Объявляет — TSharedPtr<IPropertyHandle> ProfileProperty = ProfilePropertyHandle->GetChildHandle(PropertyIndex);
75   Если (ProfileProperty->GetProperty()->GetFName() == NamePropertyName)
77     Записывает в NameProperty значение ProfileProperty
78     Операция — CategoryBuilder.AddCustomRow(LOCTEXT("PreviewSceneProfileDetails_ProfileNameLabel", "Profile Name")) .NameContent() [ ProfileProperty->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(250.0f) [ // PropertyHandle->CreatePropertyValueWidget() SAssignNew(NameEditTextBox, SEditableTextBox) .IsEnabled_Lambda([this]() { return !ViewerSettings->Profiles[ProfileIndex].bIsEngineDefaultProfile; }) .Text(this, &FAssetViewerSettingsCustomization::OnGetProfileName) .OnTextChanged(this, &FAssetViewerSettingsCustomization::OnProfileNameChanged) .OnTextCommitted(this, &FAssetViewerSettingsCustomization::OnProfileNameCommitted) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
98   Иначе
98     Если (ProfileProperty->GetProperty()->GetFName() == SharedProfilePropertyName)
100       Объявляет — IDetailPropertyRow& Row = CategoryBuilder.AddProperty(ProfileProperty);
101       Вызывает Row.EditCondition(TAttribute<bool>(this, &FAssetViewerSettingsCustomization::CanSetSharedProfile), nullptr)
103       Операция — CategoryBuilder.AddCustomRow(LOCTEXT("PreviewSceneProfileName_CheckoutRow", "Checkout Default Config")) .Visibility(TAttribute<EVisibility>(this, &FAssetViewerSettingsCustomization::ShowFileWatcherWidget)) [ FileWatcherWidget->AsShared() ]
110     Иначе
112       Объявляет — FName DefaultCategoryName = ProfileProperty->GetDefaultCategoryName();
114       Объявляет — IDetailGroup*& Group = SubcategoryToGroupMap.FindOrAdd(DefaultCategoryName);
116       Если (!Group)
118         Записывает в Group значение &CategoryBuilder.AddGroup(DefaultCategoryName, ProfileProperty->GetDefaultCategoryText())
121       Вызывает Group->AddPropertyRow(ProfileProperty.ToSharedRef())
```

<a id="sym-1025817"></a>

## FAssetViewerSettingsCustomization::CustomizeDetails::__anond6fdc2800102

Source/Editor/DetailCustomizations/Private/AssetViewerSettingsCustomization.cpp, строка 89 · function

```
FAssetViewerSettingsCustomization::CustomizeDetails::__anond6fdc2800102()
```

Лямбда AST · строки 89–91

```
88 Захват лямбды — [this]
90 Возвращает !ViewerSettings->Profiles[ProfileIndex].bIsEngineDefaultProfile
```

<a id="sym-1025818"></a>

## FAssetViewerSettingsCustomization::OnGetProfileName

Source/Editor/DetailCustomizations/Private/AssetViewerSettingsCustomization.cpp, строка 126 · function

```
FText FAssetViewerSettingsCustomization::OnGetProfileName() const
```

Возвращает результат FText::FromString с аргументами ViewerSettings->Profiles[ProfileIndex].ProfileName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает FText::FromString(ViewerSettings->Profiles[ProfileIndex].ProfileName)
```

<a id="sym-1025819"></a>

## FAssetViewerSettingsCustomization::OnProfileNameChanged

Source/Editor/DetailCustomizations/Private/AssetViewerSettingsCustomization.cpp, строка 131 · function

```
void FAssetViewerSettingsCustomization::OnProfileNameChanged(const FText & InNewText)
```

AST · строки 131–142

```
133 Записывает в bValidProfileName значение IsProfileNameValid(InNewText.ToString())
134 Если (!bValidProfileName)
136   Вызывает NameEditTextBox->SetError(LOCTEXT("PreviewSceneProfileName_NotValid", "This name is already in use"))
138 Иначе
140   Вызывает NameEditTextBox->SetError(FText::GetEmpty())
```

<a id="sym-1025820"></a>

## FAssetViewerSettingsCustomization::OnProfileNameCommitted

Source/Editor/DetailCustomizations/Private/AssetViewerSettingsCustomization.cpp, строка 144 · function

```
void FAssetViewerSettingsCustomization::OnProfileNameCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

AST · строки 144–158

```
146 Если (bValidProfileName && InTextCommit != ETextCommit::OnCleared)
148   Объявляет — const FScopedTransaction Transaction(LOCTEXT("RenameProfile", "Rename Profile"));
149   Вызывает ViewerSettings->Modify()
151   Записывает в ViewerSettings->Profiles[ProfileIndex].ProfileName значение InNewText.ToString()
152   Объявляет — FPropertyChangedEvent PropertyEvent(NameProperty->GetProperty());
153   Вызывает ViewerSettings->PostEditChangeProperty(PropertyEvent)
156 Записывает в bValidProfileName значение false
157 Вызывает NameEditTextBox->SetError(FText::GetEmpty())
```

<a id="sym-1025821"></a>

## FAssetViewerSettingsCustomization::IsProfileNameValid

Source/Editor/DetailCustomizations/Private/AssetViewerSettingsCustomization.cpp, строка 160 · function

```
const bool FAssetViewerSettingsCustomization::IsProfileNameValid(const FString & NewName)
```

AST · строки 160–171

```
162 Цикл — for (int32 CheckProfileIndex = 0; CheckProfileIndex < ViewerSettings->Profiles.Num(); ++CheckProfileIndex)
164   Если (ProfileIndex != CheckProfileIndex && ViewerSettings->Profiles[CheckProfileIndex].ProfileName == NewName)
166     Возвращает false
170 Возвращает true
```

<a id="sym-1025822"></a>

## FAssetViewerSettingsCustomization::CanSetSharedProfile

Source/Editor/DetailCustomizations/Private/AssetViewerSettingsCustomization.cpp, строка 173 · function

```
bool FAssetViewerSettingsCustomization::CanSetSharedProfile() const
```

AST · строки 173–178

```
175 Объявляет — const bool bIsEngineDefaultProfile = ViewerSettings->Profiles[ProfileIndex].bIsEngineDefaultProfile;
176 Объявляет — const bool bIsConfigWriteable = !FPlatformFileManager::Get().GetPlatformFile().IsReadOnly(*SharedProfileConfigFilePath());
177 Возвращает bIsConfigWriteable && !bIsEngineDefaultProfile
```

<a id="sym-1025823"></a>

## FAssetViewerSettingsCustomization::ShowFileWatcherWidget

Source/Editor/DetailCustomizations/Private/AssetViewerSettingsCustomization.cpp, строка 180 · function

```
EVisibility FAssetViewerSettingsCustomization::ShowFileWatcherWidget() const
```

AST · строки 180–183

```
182 Возвращает CanSetSharedProfile() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1025824"></a>

## FAssetViewerSettingsCustomization::SharedProfileConfigFilePath

Source/Editor/DetailCustomizations/Private/AssetViewerSettingsCustomization.cpp, строка 185 · function

```
FString FAssetViewerSettingsCustomization::SharedProfileConfigFilePath() const
```

AST · строки 185–193

```
187 Если (ViewerSettings != nullptr)
189   Возвращает ViewerSettings->GetDefaultConfigFilename()
192 Возвращает FString()
```

<a id="sym-1025825"></a>

## FAssetViewerSettingsCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/AssetViewerSettingsCustomization.h, строка 23 · prototype

```
TSharedRef<IDetailCustomization> FAssetViewerSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025815)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1025826"></a>

## FAssetViewerSettingsCustomization::CustomizeDetails

Source/Editor/DetailCustomizations/Private/AssetViewerSettingsCustomization.h, строка 26 · prototype

```
void FAssetViewerSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025816)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1025827"></a>

## FAssetViewerSettingsCustomization::OnGetProfileName

Source/Editor/DetailCustomizations/Private/AssetViewerSettingsCustomization.h, строка 30 · prototype

```
FText FAssetViewerSettingsCustomization::OnGetProfileName() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025818)

Комментарий исходника

```
Callbacks for customized SEditableTextBox
```

<a id="sym-1025828"></a>

## FAssetViewerSettingsCustomization::OnProfileNameChanged

Source/Editor/DetailCustomizations/Private/AssetViewerSettingsCustomization.h, строка 31 · prototype

```
void FAssetViewerSettingsCustomization::OnProfileNameChanged(const FText & InNewText)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025819)

<a id="sym-1025829"></a>

## FAssetViewerSettingsCustomization::OnProfileNameCommitted

Source/Editor/DetailCustomizations/Private/AssetViewerSettingsCustomization.h, строка 32 · prototype

```
void FAssetViewerSettingsCustomization::OnProfileNameCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025820)

<a id="sym-1025830"></a>

## FAssetViewerSettingsCustomization::IsProfileNameValid

Source/Editor/DetailCustomizations/Private/AssetViewerSettingsCustomization.h, строка 35 · prototype

```
const bool FAssetViewerSettingsCustomization::IsProfileNameValid(const FString & NewName)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025821)

Комментарий исходника

```
Check whether or not the given profile name is valid by cross-referencing it with existing names
```

<a id="sym-1025831"></a>

## FAssetViewerSettingsCustomization::CanSetSharedProfile

Source/Editor/DetailCustomizations/Private/AssetViewerSettingsCustomization.h, строка 36 · prototype

```
bool FAssetViewerSettingsCustomization::CanSetSharedProfile() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025822)

<a id="sym-1025832"></a>

## FAssetViewerSettingsCustomization::ShowFileWatcherWidget

Source/Editor/DetailCustomizations/Private/AssetViewerSettingsCustomization.h, строка 37 · prototype

```
EVisibility FAssetViewerSettingsCustomization::ShowFileWatcherWidget() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025823)

<a id="sym-1025833"></a>

## FAssetViewerSettingsCustomization::SharedProfileConfigFilePath

Source/Editor/DetailCustomizations/Private/AssetViewerSettingsCustomization.h, строка 38 · prototype

```
FString FAssetViewerSettingsCustomization::SharedProfileConfigFilePath() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025824)

<a id="sym-1025834"></a>

## AttenuationSettingsUtils::GetValue

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 35 · function

```
bool AttenuationSettingsUtils::GetValue(TSharedPtr<IPropertyHandle> InProp)
```

AST · строки 35–44

```
37 Если (InProp.IsValid())
39   Объявляет — bool Val;
40   Вызывает InProp->GetValue(Val)
41   Возвращает Val
43 Возвращает true
```

<a id="sym-1025835"></a>

## AttenuationSettingsUtils::SortCategories

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 46 · function

```
void AttenuationSettingsUtils::SortCategories(const TMap<FName,IDetailCategoryBuilder * > & AllCategoryMap)
```

AST · строки 46–102

```
48 Объявляет — int32 AttenuationSortIndexBase = 0;
49 Если (const IDetailCategoryBuilder* AttenuationBuilder = AllCategoryMap.FindRef("Attenuation"))
51   Записывает в AttenuationSortIndexBase значение AttenuationBuilder->GetSortOrder()
54 Объявляет — static const TArray<FName> OrderedCategories = { FName("AttenuationDistance"), FName("AttenuationSpatialization"), FName("AttenuationAirAbsorption"), FName("AttenuationListenerFocus"), FName("AttenuationOcclusion"), FName("AttenuationSubmixSend"), FName("AttenuationReverbSend"), FName("AttenuationPriority"), FName("AttenuationPluginSettings"), FName("AttenuationSourceDataOverride"), FName("AttenuationAudioLink"), };
67 Объявляет — static const int32 FirstNonAttenuationIndexOffsetFromBase = OrderedCategories.Num() + 1;
69 Перебор — for (const TPair<FName, IDetailCategoryBuilder*>& Pair : AllCategoryMap)
71   Объявляет — const FName CategoryName = Pair.Key;
74   Если (CategoryName == "Attenuation")
76     Переходит к следующей итерации — continue;
79   Объявляет — int32 CategoryNewSortIndex;
80   Объявляет — const int32 CategoryIndex = OrderedCategories.Find(CategoryName);
81   Если (CategoryIndex != INDEX_NONE)
83     Записывает в CategoryNewSortIndex значение AttenuationSortIndexBase + CategoryIndex + 1
85   Иначе
88     Объявляет — const int32 UnrelatedCategorySortIndex = Pair.Value->GetSortOrder();
89     Если (AttenuationSortIndexBase <= UnrelatedCategorySortIndex)
91       Записывает в CategoryNewSortIndex значение UnrelatedCategorySortIndex + FirstNonAttenuationIndexOffsetFromBase
94     Иначе
96       Переходит к следующей итерации — continue;
100   Вызывает Pair.Value->SetSortOrder(CategoryNewSortIndex)
```

<a id="sym-1025836"></a>

## FSoundAttenuationSettingsCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 105 · function

```
TSharedRef<IPropertyTypeCustomization> FSoundAttenuationSettingsCustomization::MakeInstance()
```

AST · строки 105–108

```
107 Возвращает MakeShared<FSoundAttenuationSettingsCustomization>()
```

<a id="sym-1025837"></a>

## FForceFeedbackAttenuationSettingsCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 110 · function

```
TSharedRef<IPropertyTypeCustomization> FForceFeedbackAttenuationSettingsCustomization::MakeInstance()
```

AST · строки 110–113

```
112 Возвращает MakeShared<FForceFeedbackAttenuationSettingsCustomization>()
```

<a id="sym-1025838"></a>

## FBaseAttenuationSettingsCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 115 · function

```
void FBaseAttenuationSettingsCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 115–122

```
117 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-1025839"></a>

## FBaseAttenuationSettingsCustomization::GetOverrideAttenuationHandle

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 124 · function

```
TSharedPtr<IPropertyHandle> FBaseAttenuationSettingsCustomization::GetOverrideAttenuationHandle(TSharedRef<IPropertyHandle> StructPropertyHandle)
```

AST · строки 124–132

```
126 Объявляет — TSharedPtr<IPropertyHandle> ParentHandle = StructPropertyHandle->GetParentHandle();
127 Если (TSharedPtr<IPropertyHandle> GrandParentHandle = ParentHandle->GetParentHandle())
129   Записывает в ParentHandle значение GrandParentHandle
131 Возвращает ParentHandle->GetChildHandle(TEXT("bOverrideAttenuation"), true)
```

<a id="sym-1025840"></a>

## FBaseAttenuationSettingsCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 134 · function

```
void FBaseAttenuationSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 134–406

```
136 Объявляет — uint32 NumChildren;
137 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
139 Объявляет — TMap<FName, TSharedPtr<IPropertyHandle>> PropertyHandles;
142 Записывает в bOverrideAttenuationHandle значение GetOverrideAttenuationHandle(StructPropertyHandle)
144 Цикл — for (uint32 ChildIndex = 0; ChildIndex <NumChildren; ++ChildIndex)
146   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
147   Объявляет — const FName PropertyName = ChildHandle->GetProperty()->GetFName();
149   Вызывает PropertyHandles.Add(PropertyName, ChildHandle)
152 Записывает в AttenuationShapeHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FBaseAttenuationSettings, AttenuationShape))
153 Записывает в DistanceAlgorithmHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FBaseAttenuationSettings, DistanceAlgorithm))
155 Объявляет — TSharedRef<IPropertyHandle> AttenuationExtentsHandle = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FBaseAttenuationSettings, AttenuationShapeExtents)).ToSharedRef();
157 Объявляет — uint32 NumExtentChildren;
158 Вызывает AttenuationExtentsHandle->GetNumChildren(NumExtentChildren)
160 Объявляет — TSharedPtr<IPropertyHandle> ExtentXHandle;
161 Объявляет — TSharedPtr<IPropertyHandle> ExtentYHandle;
162 Объявляет — TSharedPtr<IPropertyHandle> ExtentZHandle;
164 Цикл — for(uint32 ExtentChildIndex = 0; ExtentChildIndex <NumExtentChildren; ++ExtentChildIndex)
166   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = AttenuationExtentsHandle->GetChildHandle(ExtentChildIndex).ToSharedRef();
167   Объявляет — const FName PropertyName = ChildHandle->GetProperty()->GetFName();
169   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FVector, X))
171     Записывает в ExtentXHandle значение ChildHandle
173   Иначе
173     Если (PropertyName == GET_MEMBER_NAME_CHECKED(FVector, Y))
175       Записывает в ExtentYHandle значение ChildHandle
177     Иначе
179       Вызывает check(PropertyName == GET_MEMBER_NAME_CHECKED(FVector, Z))
180       Записывает в ExtentZHandle значение ChildHandle
185 Объявляет — IDetailLayoutBuilder& LayoutBuilder = ChildBuilder.GetParentCategory().GetParentLayout();
187 Вызывает LayoutBuilder.AddPropertyToCategory(DistanceAlgorithmHandle) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsAttenuationEnabledAttribute(), nullptr)
191 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FBaseAttenuationSettings, CustomAttenuationCurve))) .Visibility(TAttribute<EVisibility>(this, &FBaseAttenuationSettingsCustomization::IsCustomCurveSelected)) .EditCondition(GetIsAttenuationEnabledAttribute(), nullptr)
195 Записывает в DbAttenuationAtMaxHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FBaseAttenuationSettings, dBAttenuationAtMax))
196 Вызывает LayoutBuilder.AddPropertyToCategory(DbAttenuationAtMaxHandle) .Visibility(TAttribute<EVisibility>(this, &FBaseAttenuationSettingsCustomization::IsNaturalSoundSelected)) .EditCondition(GetIsAttenuationEnabledAttribute(), nullptr)
200 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FBaseAttenuationSettings, FalloffMode))) .Visibility(TAttribute<EVisibility>(this, &FBaseAttenuationSettingsCustomization::IsNaturalSoundSelected)) .EditCondition(GetIsFalloffModeEnabledAttribute(), nullptr)
204 Вызывает LayoutBuilder.AddPropertyToCategory(AttenuationShapeHandle) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsAttenuationEnabledAttribute(), nullptr)
209 Объявляет — IDetailCategoryBuilder& AttenuationCategory = LayoutBuilder.EditCategory("AttenuationDistance");
219 Объявляет — TAttribute<FText> ExtentXLabelAttribute = TAttribute<FText>::CreateSPLambda(this, [this]() { if (IsSphereSelected() == EVisibility::Visible) { return LOCTEXT("RadiusLabel", "Inner Radius"); } if (IsCapsuleSelected() == EVisibility::Visible) { return LOCTEXT("CapsuleHalfHeightLabel", "Capsule Half Height"); } if (IsConeSelected() == EVisibility::Visible) { return LOCTEXT("ConeRadiusLabel", "Cone Radius"); } if (IsBoxSelected() == EVisibility::Visible) { return LOCTEXT("BoxXLabel", "Extents X"); } return FText(); });
239 Объявляет — TAttribute<FText> ExtentXTooltipAttribute = TAttribute<FText>::CreateSPLambda(this, [this]() { if (IsSphereSelected() == EVisibility::Visible) { return LOCTEXT("RadiusToolTip", "The radius that defines when sound attenuation begins (or when a custom attenuation curve begins). Sounds played at a distance less than this will not be attenuated."); } if (IsCapsuleSelected() == EVisibility::Visible) { return LOCTEXT("CapsuleHalfHeightToolTip", "The attenuation capsule's half height."); } if (IsConeSelected() == EVisibility::Visible) { return LOCTEXT("ConeRadiusToolTip", "The attenuation cone's radius."); } if (IsBoxSelected() == EVisibility::Visible) { return LOCTEXT("BoxXTooltip", "The X dimension of the box"); } return FText(); });
260 Операция — AttenuationCategory.AddProperty(ExtentXHandle) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .IsEnabled(GetIsAttenuationEnabledAttribute()) .CustomWidget() .NameContent() [ SNew(STextBlock) .Text(ExtentXLabelAttribute) .ToolTipText(ExtentXTooltipAttribute) .Font(StructCustomizationUtils.GetRegularFont()) .IsEnabled(GetIsAttenuationEnabledAttribute()) ] .ValueContent() [ ExtentXHandle->CreatePropertyValueWidget() ]
280 Объявляет — TAttribute<FText> ExtentYLabelAttribute = TAttribute<FText>::CreateSPLambda(this, [this]() { if (IsCapsuleSelected() == EVisibility::Visible) { return LOCTEXT("CapsuleRadiusLabel", "Capsule Radius"); } if (IsConeSelected() == EVisibility::Visible) { return LOCTEXT("ConeAngleLabel", "Cone Angle"); } if (IsBoxSelected() == EVisibility::Visible) { return LOCTEXT("BoxYLabel", "Extents Y"); } return FText(); });
296 Объявляет — TAttribute<FText> ExtentYTooltipAttribute = TAttribute<FText>::CreateSPLambda(this, [this]() { if (IsCapsuleSelected() == EVisibility::Visible) { return LOCTEXT("CapsuleRadiusToolTip", "The attenuation capsule's radius."); } if (IsConeSelected() == EVisibility::Visible) { return LOCTEXT("ConeAngleToolTip", "The angle of the inner edge of the attenuation cone's falloff. Inside this angle sounds will be at full volume."); } if (IsBoxSelected() == EVisibility::Visible) { return LOCTEXT("BoxYTooltip", "The Y dimension of the box"); } return FText(); });
313 Операция — AttenuationCategory.AddProperty(ExtentYHandle) .IsEnabled(GetIsAttenuationEnabledAttribute()) .Visibility(TAttribute<EVisibility>::CreateSPLambda(this, [this]() { return !AttenuationSettingsUtils::GetValue(bOverrideAttenuationHandle) ? EVisibility::Hidden : IsSphereSelected() == EVisibility::Hidden ? EVisibility::Visible : EVisibility::Hidden; })) .CustomWidget() .NameContent() [ SNew(STextBlock) .Text(ExtentYLabelAttribute) .ToolTipText(ExtentYTooltipAttribute) .Font(StructCustomizationUtils.GetRegularFont()) .IsEnabled(GetIsAttenuationEnabledAttribute()) ] .ValueContent() [ ExtentYHandle->CreatePropertyValueWidget() ]
341 Объявляет — TAttribute<FText> ExtentZLabelAttribute = TAttribute<FText>::CreateSPLambda(this, [this]() { if (IsConeSelected() == EVisibility::Visible) { return LOCTEXT("ConeFalloffAngleLabel", "Cone Falloff Angle"); } if (IsBoxSelected() == EVisibility::Visible) { return LOCTEXT("BoxZLabel", "Extents Z"); } return FText(); });
353 Объявляет — TAttribute<FText> ExtentZTooltipAttribute = TAttribute<FText>::CreateSPLambda(this, [this]() { if (IsConeSelected() == EVisibility::Visible) { return LOCTEXT("ConeFalloffAngleToolTip", "The angle of the outer edge of the attenuation cone's falloff. Outside this angle sounds will be inaudible."); } if (IsBoxSelected() == EVisibility::Visible) { return LOCTEXT("BoxZTooltip", "The Z dimension of the box"); } return FText(); });
366 Операция — AttenuationCategory.AddProperty(ExtentZHandle) .IsEnabled(GetIsAttenuationEnabledAttribute()) .Visibility(TAttribute<EVisibility>::CreateSPLambda(this, [this]() { if (IsConeSelected() == EVisibility::Visible || IsBoxSelected() == EVisibility::Visible) { return EVisibility::Visible; } return EVisibility::Hidden; })) .CustomWidget() .NameContent() [ SNew(STextBlock) .Text(ExtentZLabelAttribute) .ToolTipText(ExtentZTooltipAttribute) .Font(StructCustomizationUtils.GetRegularFont()) .IsEnabled(GetIsAttenuationEnabledAttribute()) ] .ValueContent() [ ExtentZHandle->CreatePropertyValueWidget() ]
391 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FBaseAttenuationSettings, ConeOffset))) .Visibility(TAttribute<EVisibility>(this, &FBaseAttenuationSettingsCustomization::IsConeSelected)) .EditCondition(GetIsAttenuationEnabledAttribute(), nullptr)
395 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FBaseAttenuationSettings, FalloffDistance))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsAttenuationEnabledAttribute(), nullptr)
399 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FBaseAttenuationSettings, ConeSphereRadius))) .Visibility(TAttribute<EVisibility>(this, &FBaseAttenuationSettingsCustomization::IsConeSelected)) .EditCondition(GetIsAttenuationEnabledAttribute(), nullptr)
403 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FBaseAttenuationSettings, ConeSphereFalloffDistance))) .Visibility(TAttribute<EVisibility>(this, &FBaseAttenuationSettingsCustomization::IsConeSelected)) .EditCondition(GetIsAttenuationEnabledAttribute(), nullptr)
```

<a id="sym-1025841"></a>

## FBaseAttenuationSettingsCustomization::CustomizeChildren::__anon8eb2374d0102

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 220 · function

```
FBaseAttenuationSettingsCustomization::CustomizeChildren::__anon8eb2374d0102()
```

Лямбда AST · строки 220–238

```
219 Захват лямбды — [this]
221 Если (IsSphereSelected() == EVisibility::Visible)
223   Возвращает LOCTEXT("RadiusLabel", "Inner Radius")
225 Если (IsCapsuleSelected() == EVisibility::Visible)
227   Возвращает LOCTEXT("CapsuleHalfHeightLabel", "Capsule Half Height")
229 Если (IsConeSelected() == EVisibility::Visible)
231   Возвращает LOCTEXT("ConeRadiusLabel", "Cone Radius")
233 Если (IsBoxSelected() == EVisibility::Visible)
235   Возвращает LOCTEXT("BoxXLabel", "Extents X")
237 Возвращает FText()
```

<a id="sym-1025842"></a>

## FBaseAttenuationSettingsCustomization::CustomizeChildren::__anon8eb2374d0202

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 240 · function

```
FBaseAttenuationSettingsCustomization::CustomizeChildren::__anon8eb2374d0202()
```

Лямбда AST · строки 240–258

```
239 Захват лямбды — [this]
241 Если (IsSphereSelected() == EVisibility::Visible)
243   Возвращает LOCTEXT("RadiusToolTip", "The radius that defines when sound attenuation begins (or when a custom attenuation curve begins). Sounds played at a distance less than this will not be attenuated.")
245 Если (IsCapsuleSelected() == EVisibility::Visible)
247   Возвращает LOCTEXT("CapsuleHalfHeightToolTip", "The attenuation capsule's half height.")
249 Если (IsConeSelected() == EVisibility::Visible)
251   Возвращает LOCTEXT("ConeRadiusToolTip", "The attenuation cone's radius.")
253 Если (IsBoxSelected() == EVisibility::Visible)
255   Возвращает LOCTEXT("BoxXTooltip", "The X dimension of the box")
257 Возвращает FText()
```

<a id="sym-1025843"></a>

## FBaseAttenuationSettingsCustomization::CustomizeChildren::__anon8eb2374d0302

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 281 · function

```
FBaseAttenuationSettingsCustomization::CustomizeChildren::__anon8eb2374d0302()
```

Лямбда AST · строки 281–295

```
280 Захват лямбды — [this]
282 Если (IsCapsuleSelected() == EVisibility::Visible)
284   Возвращает LOCTEXT("CapsuleRadiusLabel", "Capsule Radius")
286 Если (IsConeSelected() == EVisibility::Visible)
288   Возвращает LOCTEXT("ConeAngleLabel", "Cone Angle")
290 Если (IsBoxSelected() == EVisibility::Visible)
292   Возвращает LOCTEXT("BoxYLabel", "Extents Y")
294 Возвращает FText()
```

<a id="sym-1025844"></a>

## FBaseAttenuationSettingsCustomization::CustomizeChildren::__anon8eb2374d0402

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 297 · function

```
FBaseAttenuationSettingsCustomization::CustomizeChildren::__anon8eb2374d0402()
```

Лямбда AST · строки 297–311

```
296 Захват лямбды — [this]
298 Если (IsCapsuleSelected() == EVisibility::Visible)
300   Возвращает LOCTEXT("CapsuleRadiusToolTip", "The attenuation capsule's radius.")
302 Если (IsConeSelected() == EVisibility::Visible)
304   Возвращает LOCTEXT("ConeAngleToolTip", "The angle of the inner edge of the attenuation cone's falloff. Inside this angle sounds will be at full volume.")
306 Если (IsBoxSelected() == EVisibility::Visible)
308   Возвращает LOCTEXT("BoxYTooltip", "The Y dimension of the box")
310 Возвращает FText()
```

<a id="sym-1025845"></a>

## FBaseAttenuationSettingsCustomization::CustomizeChildren::__anon8eb2374d0502

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 316 · function

```
FBaseAttenuationSettingsCustomization::CustomizeChildren::__anon8eb2374d0502()
```

Лямбда AST · строки 316–323

```
315 Захват лямбды — [this]
317 Возвращает !AttenuationSettingsUtils::GetValue(bOverrideAttenuationHandle) ? EVisibility::Hidden : IsSphereSelected() == EVisibility::Hidden ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1025846"></a>

## FBaseAttenuationSettingsCustomization::CustomizeChildren::__anon8eb2374d0602

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 342 · function

```
FBaseAttenuationSettingsCustomization::CustomizeChildren::__anon8eb2374d0602()
```

Лямбда AST · строки 342–352

```
341 Захват лямбды — [this]
343 Если (IsConeSelected() == EVisibility::Visible)
345   Возвращает LOCTEXT("ConeFalloffAngleLabel", "Cone Falloff Angle")
347 Если (IsBoxSelected() == EVisibility::Visible)
349   Возвращает LOCTEXT("BoxZLabel", "Extents Z")
351 Возвращает FText()
```

<a id="sym-1025847"></a>

## FBaseAttenuationSettingsCustomization::CustomizeChildren::__anon8eb2374d0702

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 354 · function

```
FBaseAttenuationSettingsCustomization::CustomizeChildren::__anon8eb2374d0702()
```

Лямбда AST · строки 354–364

```
353 Захват лямбды — [this]
355 Если (IsConeSelected() == EVisibility::Visible)
357   Возвращает LOCTEXT("ConeFalloffAngleToolTip", "The angle of the outer edge of the attenuation cone's falloff. Outside this angle sounds will be inaudible.")
359 Если (IsBoxSelected() == EVisibility::Visible)
361   Возвращает LOCTEXT("BoxZTooltip", "The Z dimension of the box")
363 Возвращает FText()
```

<a id="sym-1025848"></a>

## FBaseAttenuationSettingsCustomization::CustomizeChildren::__anon8eb2374d0802

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 369 · function

```
FBaseAttenuationSettingsCustomization::CustomizeChildren::__anon8eb2374d0802()
```

Лямбда AST · строки 369–375

```
368 Захват лямбды — [this]
370 Если (IsConeSelected() == EVisibility::Visible || IsBoxSelected() == EVisibility::Visible)
372   Возвращает EVisibility::Visible
374 Возвращает EVisibility::Hidden
```

<a id="sym-1025849"></a>

## FBaseAttenuationSettingsCustomization::IsAttenuationOverriddenAttribute

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 408 · function

```
TAttribute<bool> FBaseAttenuationSettingsCustomization::IsAttenuationOverriddenAttribute() const
```

AST · строки 408–415

```
410 Возвращает TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda([bInOverrideAttenuationHandle = bOverrideAttenuationHandle]() { return AttenuationSettingsUtils::GetValue(bInOverrideAttenuationHandle); } ))
```

<a id="sym-1025850"></a>

## FBaseAttenuationSettingsCustomization::IsAttenuationOverriddenAttribute::__anon8eb2374d0902

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 411 · function

```
FBaseAttenuationSettingsCustomization::IsAttenuationOverriddenAttribute::__anon8eb2374d0902()
```

Лямбда AST · строки 411–413

```
410 Захват лямбды — [bInOverrideAttenuationHandle = bOverrideAttenuationHandle]
412 Возвращает AttenuationSettingsUtils::GetValue(bInOverrideAttenuationHandle)
```

<a id="sym-1025851"></a>

## FBaseAttenuationSettingsCustomization::IsAttenuationOverriddenVisibleAttribute

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 417 · function

```
TAttribute<EVisibility> FBaseAttenuationSettingsCustomization::IsAttenuationOverriddenVisibleAttribute() const
```

AST · строки 417–426

```
419 Возвращает TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateLambda([bInOverrideAttenuationHandle = bOverrideAttenuationHandle]() { return AttenuationSettingsUtils::GetValue(bInOverrideAttenuationHandle) ? EVisibility::Visible : EVisibility::Hidden; } ))
```

<a id="sym-1025852"></a>

## FBaseAttenuationSettingsCustomization::IsAttenuationOverriddenVisibleAttribute::__anon8eb2374d0a02

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 420 · function

```
FBaseAttenuationSettingsCustomization::IsAttenuationOverriddenVisibleAttribute::__anon8eb2374d0a02()
```

Лямбда AST · строки 420–424

```
419 Захват лямбды — [bInOverrideAttenuationHandle = bOverrideAttenuationHandle]
421 Возвращает AttenuationSettingsUtils::GetValue(bInOverrideAttenuationHandle) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1025853"></a>

## FBaseAttenuationSettingsCustomization::GetIsAttenuationEnabledAttribute

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 428 · function

```
TAttribute<bool> FBaseAttenuationSettingsCustomization::GetIsAttenuationEnabledAttribute() const
```

AST · строки 428–444

```
430 Объявляет — TWeakPtr<IPropertyHandle> bOverrideAttenuationPropertyWeakPtr = bOverrideAttenuationHandle;
431 Объявляет — TWeakPtr<IPropertyHandle> bIsAttenuatedPropertyWeakPtr = bIsAttenuatedHandle;
433 Объявляет — auto Lambda = [bOverrideAttenuationPropertyWeakPtr, bIsAttenuatedPropertyWeakPtr]() { TSharedPtr<IPropertyHandle> bOverrideAttenuationPropertyWeakHandle = bOverrideAttenuationPropertyWeakPtr.Pin(); TSharedPtr<IPropertyHandle> bIsAttenuatedPropertyWeakHandle = bIsAttenuatedPropertyWeakPtr.Pin(); bool Value = AttenuationSettingsUtils::GetValue(bOverrideAttenuationPropertyWeakHandle); Value &= AttenuationSettingsUtils::GetValue(bIsAttenuatedPropertyWeakHandle); return Value; };
443 Возвращает TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda(Lambda))
```

<a id="sym-1025854"></a>

## FBaseAttenuationSettingsCustomization::GetIsAttenuationEnabledAttribute::__anon8eb2374d0b02

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 434 · function

```
FBaseAttenuationSettingsCustomization::GetIsAttenuationEnabledAttribute::__anon8eb2374d0b02()
```

Лямбда AST · строки 434–441

```
433 Захват лямбды — [bOverrideAttenuationPropertyWeakPtr, bIsAttenuatedPropertyWeakPtr]
435 Объявляет — TSharedPtr<IPropertyHandle> bOverrideAttenuationPropertyWeakHandle = bOverrideAttenuationPropertyWeakPtr.Pin();
436 Объявляет — TSharedPtr<IPropertyHandle> bIsAttenuatedPropertyWeakHandle = bIsAttenuatedPropertyWeakPtr.Pin();
438 Объявляет — bool Value = AttenuationSettingsUtils::GetValue(bOverrideAttenuationPropertyWeakHandle);
439 Обновляет Value операцией &= с AttenuationSettingsUtils::GetValue(bIsAttenuatedPropertyWeakHandle)
440 Возвращает Value
```

<a id="sym-1025855"></a>

## FBaseAttenuationSettingsCustomization::GetIsFalloffModeEnabledAttribute

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 446 · function

```
TAttribute<bool> FBaseAttenuationSettingsCustomization::GetIsFalloffModeEnabledAttribute() const
```

AST · строки 446–471

```
448 Объявляет — TWeakPtr<IPropertyHandle> bOverrideAttenuationPropertyWeakPtr = bOverrideAttenuationHandle;
449 Объявляет — TWeakPtr<IPropertyHandle> bIsAttenuatedPropertyWeakPtr = bIsAttenuatedHandle;
450 Объявляет — TWeakPtr<IPropertyHandle> DbAttenuationAtMaxHandleWeakPtr = DbAttenuationAtMaxHandle;
452 Объявляет — auto Lambda = [bOverrideAttenuationPropertyWeakPtr, bIsAttenuatedPropertyWeakPtr, DbAttenuationAtMaxHandleWeakPtr]() { TSharedPtr<IPropertyHandle> bOverrideAttenuationPropertyPtr = bOverrideAttenuationPropertyWeakPtr.Pin(); TSharedPtr<IPropertyHandle> bIsAttenuatedPropertyPtr = bIsAttenuatedPropertyWeakPtr.Pin(); TSharedPtr<IPropertyHandle> DbAttenuationAtMaxHandlePtr = DbAttenuationAtMaxHandleWeakPtr.Pin(); float AttenuationValue = -60.f; if (DbAttenuationAtMaxHandlePtr.IsValid()) { DbAttenuationAtMaxHandlePtr->GetValue(AttenuationValue); } bool Value = AttenuationSettingsUtils::GetValue(bOverrideAttenuationPropertyPtr); Value &= AttenuationSettingsUtils::GetValue(bIsAttenuatedPropertyPtr); Value &= AttenuationValue> -60.f; return Value; };
470 Возвращает TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda(Lambda))
```

<a id="sym-1025856"></a>

## FBaseAttenuationSettingsCustomization::GetIsFalloffModeEnabledAttribute::__anon8eb2374d0c02

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 453 · function

```
FBaseAttenuationSettingsCustomization::GetIsFalloffModeEnabledAttribute::__anon8eb2374d0c02()
```

Лямбда AST · строки 453–468

```
452 Захват лямбды — [bOverrideAttenuationPropertyWeakPtr, bIsAttenuatedPropertyWeakPtr, DbAttenuationAtMaxHandleWeakPtr]
454 Объявляет — TSharedPtr<IPropertyHandle> bOverrideAttenuationPropertyPtr = bOverrideAttenuationPropertyWeakPtr.Pin();
455 Объявляет — TSharedPtr<IPropertyHandle> bIsAttenuatedPropertyPtr = bIsAttenuatedPropertyWeakPtr.Pin();
456 Объявляет — TSharedPtr<IPropertyHandle> DbAttenuationAtMaxHandlePtr = DbAttenuationAtMaxHandleWeakPtr.Pin();
458 Объявляет — float AttenuationValue = -60.f;
459 Если (DbAttenuationAtMaxHandlePtr.IsValid())
461   Вызывает DbAttenuationAtMaxHandlePtr->GetValue(AttenuationValue)
464 Объявляет — bool Value = AttenuationSettingsUtils::GetValue(bOverrideAttenuationPropertyPtr);
465 Обновляет Value операцией &= с AttenuationSettingsUtils::GetValue(bIsAttenuatedPropertyPtr)
466 Обновляет Value операцией &= с AttenuationValue> -60.f
467 Возвращает Value
```

<a id="sym-1025857"></a>

## FSoundAttenuationSettingsCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 473 · function

```
void FSoundAttenuationSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

Передаёт управление PropertyHandle->MarkHiddenByCustomization без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 473–477

```
476 Вызывает PropertyHandle->MarkHiddenByCustomization()
```

<a id="sym-1025858"></a>

## FSoundAttenuationSettingsCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 479 · function

```
void FSoundAttenuationSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 479–798

```
482 Объявляет — IDetailLayoutBuilder& LayoutBuilder = ChildBuilder.GetParentCategory().GetParentLayout();
484 Объявляет — uint32 NumChildren;
485 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
487 Объявляет — TMap<FName, TSharedPtr<IPropertyHandle>> PropertyHandles;
488 Цикл — for(uint32 ChildIndex = 0; ChildIndex <NumChildren; ++ChildIndex)
490   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
491   Объявляет — const FName PropertyName = ChildHandle->GetProperty()->GetFName();
492   Вызывает PropertyHandles.Add(PropertyName, ChildHandle)
496 Записывает в bOverrideAttenuationHandle значение GetOverrideAttenuationHandle(StructPropertyHandle)
498 Записывает в bIsOcclusionEnabledHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, bEnableOcclusion)).ToSharedRef()
499 Записывает в bIsSpatializedHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, bSpatialize)).ToSharedRef()
500 Записывает в bIsAirAbsorptionEnabledHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, bAttenuateWithLPF)).ToSharedRef()
501 Записывает в bIsReverbSendEnabledHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, bEnableReverbSend)).ToSharedRef()
502 Записывает в bIsPriorityAttenuationEnabledHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, bEnablePriorityAttenuation)).ToSharedRef()
503 Записывает в bIsSubmixSendAttenuationEnabledHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, bEnableSubmixSends)).ToSharedRef()
504 Записывает в bIsSourceDataOverrideEnabledHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, bEnableSourceDataOverride)).ToSharedRef()
505 Записывает в bIsSendToAudioLinkEnabledHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, bEnableSendToAudioLink)).ToSharedRef()
506 Записывает в ReverbSendMethodHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, ReverbSendMethod)).ToSharedRef()
507 Записывает в PriorityAttenuationMethodHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, PriorityAttenuationMethod)).ToSharedRef()
508 Записывает в AbsorptionMethodHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, AbsorptionMethod)).ToSharedRef()
510 Записывает в bIsFocusedHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, bEnableListenerFocus)).ToSharedRef()
513 Записывает в bIsAttenuatedHandle значение PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, bAttenuate)).ToSharedRef()
515 Вызывает LayoutBuilder.AddPropertyToCategory(bIsAttenuatedHandle) .Visibility(IsAttenuationOverriddenVisibleAttribute())
518 Вызывает FBaseAttenuationSettingsCustomization::CustomizeChildren(StructPropertyHandle, ChildBuilder, StructCustomizationUtils)
520 Вызывает LayoutBuilder.AddPropertyToCategory(bIsSpatializedHandle) .Visibility(IsAttenuationOverriddenVisibleAttribute())
524 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, SpatializationAlgorithm))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsSpatializationEnabledAttribute(), nullptr)
528 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, BinauralRadius))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsSpatializationEnabledAttribute(), nullptr)
532 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, NonSpatializedRadiusMode))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsSpatializationEnabledAttribute(), nullptr)
536 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, NonSpatializedRadiusEnd))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsSpatializationEnabledAttribute(), nullptr)
540 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, NonSpatializedRadiusStart))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsSpatializationEnabledAttribute(), nullptr)
544 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, StereoSpread))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsSpatializationEnabledAttribute(), nullptr)
548 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, bApplyNormalizationToStereoSounds))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsSpatializationEnabledAttribute(), nullptr)
552 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, bAttenuateWithLPF))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(IsAttenuationOverriddenAttribute(), nullptr)
556 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, bEnableListenerFocus))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(IsAttenuationOverriddenAttribute(), nullptr)
560 Вызывает LayoutBuilder.AddPropertyToCategory(AbsorptionMethodHandle) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsAirAbsorptionEnabledAttribute(), nullptr)
564 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, LPFRadiusMin))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsAirAbsorptionEnabledAttribute(), nullptr)
568 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, LPFRadiusMax))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsAirAbsorptionEnabledAttribute(), nullptr)
572 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, LPFFrequencyAtMin))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsAirAbsorptionEnabledAttribute(), nullptr)
576 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, LPFFrequencyAtMax))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsAirAbsorptionEnabledAttribute(), nullptr)
580 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, HPFFrequencyAtMin))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsAirAbsorptionEnabledAttribute(), nullptr)
584 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, HPFFrequencyAtMax))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsAirAbsorptionEnabledAttribute(), nullptr)
588 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, bEnableLogFrequencyScaling))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsAirAbsorptionEnabledAttribute(), nullptr)
592 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, CustomLowpassAirAbsorptionCurve))) .Visibility(TAttribute<EVisibility>(this, &FSoundAttenuationSettingsCustomization::IsCustomAirAbsorptionCurveSelected)) .EditCondition(GetIsAirAbsorptionEnabledAttribute(), nullptr)
596 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, CustomHighpassAirAbsorptionCurve))) .Visibility(TAttribute<EVisibility>(this, &FSoundAttenuationSettingsCustomization::IsCustomAirAbsorptionCurveSelected)) .EditCondition(GetIsAirAbsorptionEnabledAttribute(), nullptr)
601 Вызывает LayoutBuilder.AddPropertyToCategory(bIsReverbSendEnabledHandle) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(IsAttenuationOverriddenAttribute(), nullptr)
605 Вызывает LayoutBuilder.AddPropertyToCategory(ReverbSendMethodHandle) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsReverbSendEnabledAttribute(), nullptr)
609 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, ReverbWetLevelMin))) .Visibility(TAttribute<EVisibility>(this, &FSoundAttenuationSettingsCustomization::IsLinearMethodSelected)) .EditCondition(GetIsReverbSendEnabledAttribute(), nullptr)
613 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, ReverbWetLevelMax))) .Visibility(TAttribute<EVisibility>(this, &FSoundAttenuationSettingsCustomization::IsLinearMethodSelected)) .EditCondition(GetIsReverbSendEnabledAttribute(), nullptr)
617 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, CustomReverbSendCurve))) .Visibility(TAttribute<EVisibility>(this, &FSoundAttenuationSettingsCustomization::IsCustomReverbSendCurveSelected)) .EditCondition(GetIsReverbSendEnabledAttribute(), nullptr)
621 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, ReverbDistanceMin))) .Visibility(TAttribute<EVisibility>(this, &FSoundAttenuationSettingsCustomization::IsLinearOrCustomReverbMethodSelected)) .EditCondition(GetIsReverbSendEnabledAttribute(), nullptr)
625 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, ReverbDistanceMax))) .Visibility(TAttribute<EVisibility>(this, &FSoundAttenuationSettingsCustomization::IsLinearOrCustomReverbMethodSelected)) .EditCondition(GetIsReverbSendEnabledAttribute(), nullptr)
629 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, ManualReverbSendLevel))) .Visibility(TAttribute<EVisibility>(this, &FSoundAttenuationSettingsCustomization::IsManualReverbSendSelected)) .EditCondition(GetIsReverbSendEnabledAttribute(), nullptr)
633 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, FocusAzimuth))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsFocusEnabledAttribute(), nullptr)
637 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, NonFocusAzimuth))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsFocusEnabledAttribute(), nullptr)
641 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, FocusDistanceScale))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsFocusEnabledAttribute(), nullptr)
645 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, NonFocusDistanceScale))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsFocusEnabledAttribute(), nullptr)
649 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, FocusPriorityScale))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsFocusEnabledAttribute(), nullptr)
653 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, NonFocusPriorityScale))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsFocusEnabledAttribute(), nullptr)
657 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, FocusVolumeAttenuation))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsFocusEnabledAttribute(), nullptr)
661 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, NonFocusVolumeAttenuation))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsFocusEnabledAttribute(), nullptr)
665 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, bEnableFocusInterpolation))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsFocusEnabledAttribute(), nullptr)
669 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, FocusAttackInterpSpeed))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsFocusEnabledAttribute(), nullptr)
673 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, FocusReleaseInterpSpeed))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsFocusEnabledAttribute(), nullptr)
677 Вызывает LayoutBuilder.AddPropertyToCategory(bIsOcclusionEnabledHandle) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(IsAttenuationOverriddenAttribute(), nullptr)
681 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, OcclusionTraceChannel))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsOcclusionEnabledAttribute(), nullptr)
685 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, OcclusionLowPassFilterFrequency))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsOcclusionEnabledAttribute(), nullptr)
689 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, OcclusionVolumeAttenuation))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsOcclusionEnabledAttribute(), nullptr)
693 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, OcclusionInterpolationTime))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsOcclusionEnabledAttribute(), nullptr)
697 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, bUseComplexCollisionForOcclusion))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsOcclusionEnabledAttribute(), nullptr)
702 Вызывает LayoutBuilder.AddPropertyToCategory(bIsPriorityAttenuationEnabledHandle) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(IsAttenuationOverriddenAttribute(), nullptr)
706 Вызывает LayoutBuilder.AddPropertyToCategory(PriorityAttenuationMethodHandle) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsPriorityAttenuationEnabledAttribute(), nullptr)
710 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, PriorityAttenuationMin))) .Visibility(TAttribute<EVisibility>(this, &FSoundAttenuationSettingsCustomization::IsPriorityAttenuationLinearMethodSelected)) .EditCondition(GetIsPriorityAttenuationEnabledAttribute(), nullptr)
714 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, PriorityAttenuationMax))) .Visibility(TAttribute<EVisibility>(this, &FSoundAttenuationSettingsCustomization::IsPriorityAttenuationLinearMethodSelected)) .EditCondition(GetIsPriorityAttenuationEnabledAttribute(), nullptr)
718 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, CustomPriorityAttenuationCurve))) .Visibility(TAttribute<EVisibility>(this, &FSoundAttenuationSettingsCustomization::IsCustomPriorityAttenuationCurveSelected)) .EditCondition(GetIsPriorityAttenuationEnabledAttribute(), nullptr)
722 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, PriorityAttenuationDistanceMin))) .Visibility(TAttribute<EVisibility>(this, &FSoundAttenuationSettingsCustomization::IsLinearOrCustomPriorityAttenuationSelected)) .EditCondition(GetIsPriorityAttenuationEnabledAttribute(), nullptr)
726 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, PriorityAttenuationDistanceMax))) .Visibility(TAttribute<EVisibility>(this, &FSoundAttenuationSettingsCustomization::IsLinearOrCustomPriorityAttenuationSelected)) .EditCondition(GetIsPriorityAttenuationEnabledAttribute(), nullptr)
730 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, ManualPriorityAttenuation))) .Visibility(TAttribute<EVisibility>(this, &FSoundAttenuationSettingsCustomization::IsManualPriorityAttenuationSelected)) .EditCondition(GetIsPriorityAttenuationEnabledAttribute(), nullptr)
735 Вызывает LayoutBuilder.AddPropertyToCategory(bIsSubmixSendAttenuationEnabledHandle) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(IsAttenuationOverriddenAttribute(), nullptr)
739 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, SubmixSendSettings))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(GetIsSubmixSendAttenuationEnabledAttribute(), nullptr)
743 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, bEnableSourceDataOverride))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(IsAttenuationOverriddenAttribute(), nullptr)
747 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, bEnableSendToAudioLink))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(IsAttenuationOverriddenAttribute(), nullptr)
751 Вызывает LayoutBuilder.AddPropertyToCategory(PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, AudioLinkSettingsOverride))) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(IsAttenuationOverriddenAttribute(), nullptr)
755 Объявляет — TSharedPtr<IPropertyHandle> PluginProperty = PropertyHandles.FindChecked(GET_MEMBER_NAME_CHECKED(FSoundAttenuationSettings, PluginSettings));
756 Объявляет — uint32 NumPluginChildren = 0;
757 Вызывает PluginProperty->GetNumChildren(NumPluginChildren)
758 Цикл — for (uint32 i = 0; i < NumPluginChildren; ++i)
760   Вызывает LayoutBuilder.AddPropertyToCategory(PluginProperty->GetChildHandle(i)) .Visibility(IsAttenuationOverriddenVisibleAttribute()) .EditCondition(IsAttenuationOverriddenAttribute(), nullptr)
767 Объявляет — constexpr FLinearColor CategoryColors[] = { FLinearColor(FColor(51, 34, 136)), // #332288 indigo FLinearColor(FColor(221, 204, 119)), // #DDCC77 sand FLinearColor(FColor(17, 119, 51)), // #117733 green FLinearColor(FColor(170, 68, 153)), // #AA4499 purple FLinearColor(FColor(136, 204, 238)), // #88CCEE cyan FLinearColor(FColor(136, 34, 85)), // #882255 wine FLinearColor(FColor(153, 153, 51)), // #999933 olive FLinearColor(FColor(204, 102, 119)), // #CC6677 rose };
778 Объявляет — constexpr FLinearColor DefaultColor(FColor(221, 221, 221));
781 Вызывает LayoutBuilder.EditCategory("AttenuationDistance", LOCTEXT("AttenuationVolume", "Attenuation (Volume)")).SetColor(CategoryColors[0])
782 Вызывает LayoutBuilder.EditCategory("AttenuationSpatialization", LOCTEXT("AttenuationSpatialization", "Attenuation (Spatialization)")).SetColor(CategoryColors[1])
783 Вызывает LayoutBuilder.EditCategory("AttenuationAirAbsorption", LOCTEXT("AttenuationAirAbsorption", "Attenuation (Air Absorption)")).SetColor(CategoryColors[2])
784 Вызывает LayoutBuilder.EditCategory("AttenuationListenerFocus", LOCTEXT("AttenuationListenerFocus", "Attenuation (Focus)")).SetColor(CategoryColors[3])
785 Вызывает LayoutBuilder.EditCategory("AttenuationOcclusion", LOCTEXT("AttenuationOcclusion", "Attenuation (Occlusion)")).SetColor(CategoryColors[4])
786 Вызывает LayoutBuilder.EditCategory("AttenuationSubmixSend", LOCTEXT("AttenuationSubmixSend", "Attenuation (Submix)")).SetColor(CategoryColors[5])
787 Вызывает LayoutBuilder.EditCategory("AttenuationReverbSend", LOCTEXT("AttenuationReverbSend", "Attenuation (Reverb)")).SetColor(CategoryColors[6])
788 Вызывает LayoutBuilder.EditCategory("AttenuationPriority", LOCTEXT("AttenuationPriority", "Attenuation (Priority)")).SetColor(CategoryColors[7])
789 Вызывает LayoutBuilder.EditCategory("AttenuationPluginSettings", LOCTEXT("AttenuationPluginSettings", "Attenuation (Plugin Settings)")).SetColor(DefaultColor)
790 Вызывает LayoutBuilder.EditCategory("AttenuationSourceDataOverride", LOCTEXT("AttenuationSourceDataOverride", "Attenuation (Source Data Override)")).SetColor(DefaultColor)
791 Вызывает LayoutBuilder.EditCategory("AttenuationAudioLink", LOCTEXT("AttenuationAudioLink", "Attenuation (AudioLink)")).SetColor(DefaultColor)
792 Вызывает LayoutBuilder.SortCategories(AttenuationSettingsUtils::SortCategories)
794 Если (PropertyHandles.Num() != 70)
796   Вызывает ensureMsgf(false, TEXT("Unexpected property handle(s) customizing FSoundAttenuationSettings. %d handles found"), PropertyHandles.Num())
```

<a id="sym-1025859"></a>

## FForceFeedbackAttenuationSettingsCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 800 · function

```
void FForceFeedbackAttenuationSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

Передаёт управление PropertyHandle->MarkHiddenByCustomization без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 800–804

```
803 Вызывает PropertyHandle->MarkHiddenByCustomization()
```

<a id="sym-1025860"></a>

## FForceFeedbackAttenuationSettingsCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 806 · function

```
void FForceFeedbackAttenuationSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 806–838

```
808 Вызывает FBaseAttenuationSettingsCustomization::CustomizeChildren(StructPropertyHandle, ChildBuilder, StructCustomizationUtils)
810 Объявляет — uint32 NumChildren;
811 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
813 Объявляет — TMap<FName, TSharedPtr<IPropertyHandle>> PropertyHandles;
815 Цикл — for(uint32 ChildIndex = 0; ChildIndex <NumChildren; ++ChildIndex)
817   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
818   Объявляет — const FName PropertyName = ChildHandle->GetProperty()->GetFName();
820   Вызывает PropertyHandles.Add(PropertyName, ChildHandle)
823 Объявляет — TSharedPtr<FPropertyRestriction> EnumRestriction = MakeShareable(new FPropertyRestriction(LOCTEXT("NoNaturalSound", "Natural Sound is only available for Sound Attenuation")));
824 Объявляет — const UEnum* const AttenuationDistanceModelEnum = StaticEnum<EAttenuationDistanceModel>();
825 Вызывает EnumRestriction->AddHiddenValue(AttenuationDistanceModelEnum->GetNameStringByValue((uint8)EAttenuationDistanceModel::NaturalSound))
826 Вызывает DistanceAlgorithmHandle->AddRestriction(EnumRestriction.ToSharedRef())
828 Если (PropertyHandles.Num() != 10)
830   Объявляет — FString PropertyList;
831   Цикл — for (auto It(PropertyHandles.CreateConstIterator()); It; ++It)
833     Обновляет PropertyList операцией += с It.Key().ToString() + TEXT(", ")
835   Вызывает ensureMsgf(false, TEXT("Unexpected property handle(s) customizing FForceFeedbackAttenuationSettings: %s"), *PropertyList)
```

<a id="sym-1025861"></a>

## FSoundAttenuationSettingsCustomization::GetIsFocusEnabledAttribute

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 840 · function

```
TAttribute<bool> FSoundAttenuationSettingsCustomization::GetIsFocusEnabledAttribute() const
```

AST · строки 840–856

```
842 Объявляет — TWeakPtr<IPropertyHandle> bOverrideAttenuationPropertyWeakPtr = bOverrideAttenuationHandle;
843 Объявляет — TWeakPtr<IPropertyHandle> bIsFocusedPropertyWeakPtr = bIsFocusedHandle;
845 Объявляет — auto Lambda = [bOverrideAttenuationPropertyWeakPtr, bIsFocusedPropertyWeakPtr]() { TSharedPtr<IPropertyHandle> bOverrideAttenuationProperty = bOverrideAttenuationPropertyWeakPtr.Pin(); TSharedPtr<IPropertyHandle> bIsFocusedProperty = bIsFocusedPropertyWeakPtr.Pin(); bool Value = AttenuationSettingsUtils::GetValue(bOverrideAttenuationProperty); Value &= AttenuationSettingsUtils::GetValue(bIsFocusedProperty); return Value; };
855 Возвращает TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda(Lambda))
```

<a id="sym-1025862"></a>

## FSoundAttenuationSettingsCustomization::GetIsFocusEnabledAttribute::__anon8eb2374d0d02

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 846 · function

```
FSoundAttenuationSettingsCustomization::GetIsFocusEnabledAttribute::__anon8eb2374d0d02()
```

Лямбда AST · строки 846–853

```
845 Захват лямбды — [bOverrideAttenuationPropertyWeakPtr, bIsFocusedPropertyWeakPtr]
847 Объявляет — TSharedPtr<IPropertyHandle> bOverrideAttenuationProperty = bOverrideAttenuationPropertyWeakPtr.Pin();
848 Объявляет — TSharedPtr<IPropertyHandle> bIsFocusedProperty = bIsFocusedPropertyWeakPtr.Pin();
850 Объявляет — bool Value = AttenuationSettingsUtils::GetValue(bOverrideAttenuationProperty);
851 Обновляет Value операцией &= с AttenuationSettingsUtils::GetValue(bIsFocusedProperty)
852 Возвращает Value
```

<a id="sym-1025863"></a>

## FSoundAttenuationSettingsCustomization::GetIsOcclusionEnabledAttribute

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 858 · function

```
TAttribute<bool> FSoundAttenuationSettingsCustomization::GetIsOcclusionEnabledAttribute() const
```

AST · строки 858–874

```
860 Объявляет — TWeakPtr<IPropertyHandle> bOverrideAttenuationPropertyWeakPtr = bOverrideAttenuationHandle;
861 Объявляет — TWeakPtr<IPropertyHandle> bIsOcclusionPropertyWeakPtr = bIsOcclusionEnabledHandle;
863 Объявляет — auto Lambda = [bOverrideAttenuationPropertyWeakPtr, bIsOcclusionPropertyWeakPtr]() { TSharedPtr<IPropertyHandle> bOverrideAttenuationProperty = bOverrideAttenuationPropertyWeakPtr.Pin(); TSharedPtr<IPropertyHandle> bOcclusionProperty = bIsOcclusionPropertyWeakPtr.Pin(); bool Value = AttenuationSettingsUtils::GetValue(bOverrideAttenuationProperty); Value &= AttenuationSettingsUtils::GetValue(bOcclusionProperty); return Value; };
873 Возвращает TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda(Lambda))
```

<a id="sym-1025864"></a>

## FSoundAttenuationSettingsCustomization::GetIsOcclusionEnabledAttribute::__anon8eb2374d0e02

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 864 · function

```
FSoundAttenuationSettingsCustomization::GetIsOcclusionEnabledAttribute::__anon8eb2374d0e02()
```

Лямбда AST · строки 864–871

```
863 Захват лямбды — [bOverrideAttenuationPropertyWeakPtr, bIsOcclusionPropertyWeakPtr]
865 Объявляет — TSharedPtr<IPropertyHandle> bOverrideAttenuationProperty = bOverrideAttenuationPropertyWeakPtr.Pin();
866 Объявляет — TSharedPtr<IPropertyHandle> bOcclusionProperty = bIsOcclusionPropertyWeakPtr.Pin();
868 Объявляет — bool Value = AttenuationSettingsUtils::GetValue(bOverrideAttenuationProperty);
869 Обновляет Value операцией &= с AttenuationSettingsUtils::GetValue(bOcclusionProperty)
870 Возвращает Value
```

<a id="sym-1025865"></a>

## FSoundAttenuationSettingsCustomization::GetIsSpatializationEnabledAttribute

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 876 · function

```
TAttribute<bool> FSoundAttenuationSettingsCustomization::GetIsSpatializationEnabledAttribute() const
```

AST · строки 876–892

```
878 Объявляет — TWeakPtr<IPropertyHandle> bOverrideAttenuationPropertyWeakPtr = bOverrideAttenuationHandle;
879 Объявляет — TWeakPtr<IPropertyHandle> bIsSpatializedHandleWeakPtr = bIsSpatializedHandle;
881 Объявляет — auto Lambda = [bOverrideAttenuationPropertyWeakPtr, bIsSpatializedHandleWeakPtr]() { TSharedPtr<IPropertyHandle> bOverrideAttenuationProperty = bOverrideAttenuationPropertyWeakPtr.Pin(); TSharedPtr<IPropertyHandle> bIsSpatializedProperty = bIsSpatializedHandleWeakPtr.Pin(); bool Value = AttenuationSettingsUtils::GetValue(bOverrideAttenuationProperty); Value &= AttenuationSettingsUtils::GetValue(bIsSpatializedProperty); return Value; };
891 Возвращает TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda(Lambda))
```

<a id="sym-1025866"></a>

## FSoundAttenuationSettingsCustomization::GetIsSpatializationEnabledAttribute::__anon8eb2374d0f02

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 882 · function

```
FSoundAttenuationSettingsCustomization::GetIsSpatializationEnabledAttribute::__anon8eb2374d0f02()
```

Лямбда AST · строки 882–889

```
881 Захват лямбды — [bOverrideAttenuationPropertyWeakPtr, bIsSpatializedHandleWeakPtr]
883 Объявляет — TSharedPtr<IPropertyHandle> bOverrideAttenuationProperty = bOverrideAttenuationPropertyWeakPtr.Pin();
884 Объявляет — TSharedPtr<IPropertyHandle> bIsSpatializedProperty = bIsSpatializedHandleWeakPtr.Pin();
886 Объявляет — bool Value = AttenuationSettingsUtils::GetValue(bOverrideAttenuationProperty);
887 Обновляет Value операцией &= с AttenuationSettingsUtils::GetValue(bIsSpatializedProperty)
888 Возвращает Value
```

<a id="sym-1025867"></a>

## FSoundAttenuationSettingsCustomization::GetIsAirAbsorptionEnabledAttribute

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 894 · function

```
TAttribute<bool> FSoundAttenuationSettingsCustomization::GetIsAirAbsorptionEnabledAttribute() const
```

AST · строки 894–910

```
896 Объявляет — TWeakPtr<IPropertyHandle> bOverrideAttenuationPropertyWeakPtr = bOverrideAttenuationHandle;
897 Объявляет — TWeakPtr<IPropertyHandle> bIsAirAbsorptionHandleWeakPtr = bIsAirAbsorptionEnabledHandle;
899 Объявляет — auto Lambda = [bOverrideAttenuationPropertyWeakPtr, bIsAirAbsorptionHandleWeakPtr]() { TSharedPtr<IPropertyHandle> bOverrideAttenuationProperty = bOverrideAttenuationPropertyWeakPtr.Pin(); TSharedPtr<IPropertyHandle> bIsAirAbsorptionProperty = bIsAirAbsorptionHandleWeakPtr.Pin(); bool Value = AttenuationSettingsUtils::GetValue(bOverrideAttenuationProperty); Value &= AttenuationSettingsUtils::GetValue(bIsAirAbsorptionProperty); return Value; };
909 Возвращает TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda(Lambda))
```

<a id="sym-1025868"></a>

## FSoundAttenuationSettingsCustomization::GetIsAirAbsorptionEnabledAttribute::__anon8eb2374d1002

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 900 · function

```
FSoundAttenuationSettingsCustomization::GetIsAirAbsorptionEnabledAttribute::__anon8eb2374d1002()
```

Лямбда AST · строки 900–907

```
899 Захват лямбды — [bOverrideAttenuationPropertyWeakPtr, bIsAirAbsorptionHandleWeakPtr]
901 Объявляет — TSharedPtr<IPropertyHandle> bOverrideAttenuationProperty = bOverrideAttenuationPropertyWeakPtr.Pin();
902 Объявляет — TSharedPtr<IPropertyHandle> bIsAirAbsorptionProperty = bIsAirAbsorptionHandleWeakPtr.Pin();
904 Объявляет — bool Value = AttenuationSettingsUtils::GetValue(bOverrideAttenuationProperty);
905 Обновляет Value операцией &= с AttenuationSettingsUtils::GetValue(bIsAirAbsorptionProperty)
906 Возвращает Value
```

<a id="sym-1025869"></a>

## FSoundAttenuationSettingsCustomization::GetIsReverbSendEnabledAttribute

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 912 · function

```
TAttribute<bool> FSoundAttenuationSettingsCustomization::GetIsReverbSendEnabledAttribute() const
```

AST · строки 912–928

```
914 Объявляет — TWeakPtr<IPropertyHandle> bOverrideAttenuationPropertyWeakPtr = bOverrideAttenuationHandle;
915 Объявляет — TWeakPtr<IPropertyHandle> bIsReverbSendWeakPtr = bIsReverbSendEnabledHandle;
917 Объявляет — auto Lambda = [bOverrideAttenuationPropertyWeakPtr, bIsReverbSendWeakPtr]() { TSharedPtr<IPropertyHandle> bOverrideAttenuationProperty = bOverrideAttenuationPropertyWeakPtr.Pin(); TSharedPtr<IPropertyHandle> bIsReverbSendProperty = bIsReverbSendWeakPtr.Pin(); bool Value = AttenuationSettingsUtils::GetValue(bOverrideAttenuationProperty); Value &= AttenuationSettingsUtils::GetValue(bIsReverbSendProperty); return Value; };
927 Возвращает TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda(Lambda))
```

<a id="sym-1025870"></a>

## FSoundAttenuationSettingsCustomization::GetIsReverbSendEnabledAttribute::__anon8eb2374d1102

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 918 · function

```
FSoundAttenuationSettingsCustomization::GetIsReverbSendEnabledAttribute::__anon8eb2374d1102()
```

Лямбда AST · строки 918–925

```
917 Захват лямбды — [bOverrideAttenuationPropertyWeakPtr, bIsReverbSendWeakPtr]
919 Объявляет — TSharedPtr<IPropertyHandle> bOverrideAttenuationProperty = bOverrideAttenuationPropertyWeakPtr.Pin();
920 Объявляет — TSharedPtr<IPropertyHandle> bIsReverbSendProperty = bIsReverbSendWeakPtr.Pin();
922 Объявляет — bool Value = AttenuationSettingsUtils::GetValue(bOverrideAttenuationProperty);
923 Обновляет Value операцией &= с AttenuationSettingsUtils::GetValue(bIsReverbSendProperty)
924 Возвращает Value
```

<a id="sym-1025871"></a>

## FSoundAttenuationSettingsCustomization::GetIsPriorityAttenuationEnabledAttribute

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 930 · function

```
TAttribute<bool> FSoundAttenuationSettingsCustomization::GetIsPriorityAttenuationEnabledAttribute() const
```

AST · строки 930–946

```
932 Объявляет — TWeakPtr<IPropertyHandle> bOverrideAttenuationPropertyWeakPtr = bOverrideAttenuationHandle;
933 Объявляет — TWeakPtr<IPropertyHandle> bIsPriorityAttenuationEnabledWeakPtr = bIsPriorityAttenuationEnabledHandle;
935 Объявляет — auto Lambda = [bOverrideAttenuationPropertyWeakPtr, bIsPriorityAttenuationEnabledWeakPtr]() { TSharedPtr<IPropertyHandle> bOverrideAttenuationProperty = bOverrideAttenuationPropertyWeakPtr.Pin(); TSharedPtr<IPropertyHandle> bIsPriorityAttenuationEnabledProperty = bIsPriorityAttenuationEnabledWeakPtr.Pin(); bool Value = AttenuationSettingsUtils::GetValue(bOverrideAttenuationProperty); Value &= AttenuationSettingsUtils::GetValue(bIsPriorityAttenuationEnabledProperty); return Value; };
945 Возвращает TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda(Lambda))
```

<a id="sym-1025872"></a>

## FSoundAttenuationSettingsCustomization::GetIsPriorityAttenuationEnabledAttribute::__anon8eb2374d1202

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 936 · function

```
FSoundAttenuationSettingsCustomization::GetIsPriorityAttenuationEnabledAttribute::__anon8eb2374d1202()
```

Лямбда AST · строки 936–943

```
935 Захват лямбды — [bOverrideAttenuationPropertyWeakPtr, bIsPriorityAttenuationEnabledWeakPtr]
937 Объявляет — TSharedPtr<IPropertyHandle> bOverrideAttenuationProperty = bOverrideAttenuationPropertyWeakPtr.Pin();
938 Объявляет — TSharedPtr<IPropertyHandle> bIsPriorityAttenuationEnabledProperty = bIsPriorityAttenuationEnabledWeakPtr.Pin();
940 Объявляет — bool Value = AttenuationSettingsUtils::GetValue(bOverrideAttenuationProperty);
941 Обновляет Value операцией &= с AttenuationSettingsUtils::GetValue(bIsPriorityAttenuationEnabledProperty)
942 Возвращает Value
```

<a id="sym-1025873"></a>

## FSoundAttenuationSettingsCustomization::GetIsSubmixSendAttenuationEnabledAttribute

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 948 · function

```
TAttribute<bool> FSoundAttenuationSettingsCustomization::GetIsSubmixSendAttenuationEnabledAttribute() const
```

AST · строки 948–964

```
950 Объявляет — TWeakPtr<IPropertyHandle> bOverrideAttenuationPropertyWeakPtr = bOverrideAttenuationHandle;
951 Объявляет — TWeakPtr<IPropertyHandle> bIsSubmixSendWeakPtr = bIsSubmixSendAttenuationEnabledHandle;
953 Объявляет — auto Lambda = [bOverrideAttenuationPropertyWeakPtr, bIsSubmixSendWeakPtr]() { TSharedPtr<IPropertyHandle> bOverrideAttenuationProperty = bOverrideAttenuationPropertyWeakPtr.Pin(); TSharedPtr<IPropertyHandle> bIsSubmixSendAttenuationEnabledProperty = bIsSubmixSendWeakPtr.Pin(); bool Value = AttenuationSettingsUtils::GetValue(bOverrideAttenuationProperty); Value &= AttenuationSettingsUtils::GetValue(bIsSubmixSendAttenuationEnabledProperty); return Value; };
963 Возвращает TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateLambda(Lambda))
```

<a id="sym-1025874"></a>

## FSoundAttenuationSettingsCustomization::GetIsSubmixSendAttenuationEnabledAttribute::__anon8eb2374d1302

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 954 · function

```
FSoundAttenuationSettingsCustomization::GetIsSubmixSendAttenuationEnabledAttribute::__anon8eb2374d1302()
```

Лямбда AST · строки 954–961

```
953 Захват лямбды — [bOverrideAttenuationPropertyWeakPtr, bIsSubmixSendWeakPtr]
955 Объявляет — TSharedPtr<IPropertyHandle> bOverrideAttenuationProperty = bOverrideAttenuationPropertyWeakPtr.Pin();
956 Объявляет — TSharedPtr<IPropertyHandle> bIsSubmixSendAttenuationEnabledProperty = bIsSubmixSendWeakPtr.Pin();
958 Объявляет — bool Value = AttenuationSettingsUtils::GetValue(bOverrideAttenuationProperty);
959 Обновляет Value операцией &= с AttenuationSettingsUtils::GetValue(bIsSubmixSendAttenuationEnabledProperty)
960 Возвращает Value
```

<a id="sym-1025875"></a>

## FSoundAttenuationSettingsCustomization::IsLinearMethodSelected

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 966 · function

```
EVisibility FSoundAttenuationSettingsCustomization::IsLinearMethodSelected() const
```

AST · строки 966–979

```
968 Если (!AttenuationSettingsUtils::GetValue(bOverrideAttenuationHandle))
970   Возвращает EVisibility::Hidden
973 Объявляет — uint8 SendMethodValue;
974 Вызывает ReverbSendMethodHandle->GetValue(SendMethodValue)
976 Объявляет — const EReverbSendMethod SendMethodType = (EReverbSendMethod)SendMethodValue;
978 Возвращает (SendMethodType == EReverbSendMethod::Linear ? EVisibility::Visible : EVisibility::Hidden)
```

<a id="sym-1025876"></a>

## FSoundAttenuationSettingsCustomization::IsCustomReverbSendCurveSelected

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 981 · function

```
EVisibility FSoundAttenuationSettingsCustomization::IsCustomReverbSendCurveSelected() const
```

AST · строки 981–994

```
983 Если (!AttenuationSettingsUtils::GetValue(bOverrideAttenuationHandle))
985   Возвращает EVisibility::Hidden
988 Объявляет — uint8 SendMethodValue;
989 Вызывает ReverbSendMethodHandle->GetValue(SendMethodValue)
991 Объявляет — const EReverbSendMethod SendMethodType = (EReverbSendMethod)SendMethodValue;
993 Возвращает (SendMethodType == EReverbSendMethod::CustomCurve ? EVisibility::Visible : EVisibility::Hidden)
```

<a id="sym-1025877"></a>

## FSoundAttenuationSettingsCustomization::IsCustomAirAbsorptionCurveSelected

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 996 · function

```
EVisibility FSoundAttenuationSettingsCustomization::IsCustomAirAbsorptionCurveSelected() const
```

AST · строки 996–1009

```
998 Если (!AttenuationSettingsUtils::GetValue(bOverrideAttenuationHandle))
1000   Возвращает EVisibility::Hidden
1003 Объявляет — uint8 MethodValue;
1004 Вызывает AbsorptionMethodHandle->GetValue(MethodValue)
1006 Объявляет — const EAirAbsorptionMethod MethodType = (EAirAbsorptionMethod)MethodValue;
1008 Возвращает (MethodType == EAirAbsorptionMethod::CustomCurve ? EVisibility::Visible : EVisibility::Hidden)
```

<a id="sym-1025878"></a>

## FSoundAttenuationSettingsCustomization::IsLinearOrCustomReverbMethodSelected

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 1011 · function

```
EVisibility FSoundAttenuationSettingsCustomization::IsLinearOrCustomReverbMethodSelected() const
```

AST · строки 1011–1024

```
1013 Если (!AttenuationSettingsUtils::GetValue(bOverrideAttenuationHandle))
1015   Возвращает EVisibility::Hidden
1018 Объявляет — uint8 SendMethodValue;
1019 Вызывает ReverbSendMethodHandle->GetValue(SendMethodValue)
1021 Объявляет — const EReverbSendMethod SendMethodType = (EReverbSendMethod)SendMethodValue;
1023 Возвращает (SendMethodType != EReverbSendMethod::Manual ? EVisibility::Visible : EVisibility::Hidden)
```

<a id="sym-1025879"></a>

## FSoundAttenuationSettingsCustomization::IsManualReverbSendSelected

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 1026 · function

```
EVisibility FSoundAttenuationSettingsCustomization::IsManualReverbSendSelected() const
```

AST · строки 1026–1039

```
1028 Если (!AttenuationSettingsUtils::GetValue(bOverrideAttenuationHandle))
1030   Возвращает EVisibility::Hidden
1033 Объявляет — uint8 SendMethodValue;
1034 Вызывает ReverbSendMethodHandle->GetValue(SendMethodValue)
1036 Объявляет — const EReverbSendMethod SendMethodType = (EReverbSendMethod)SendMethodValue;
1038 Возвращает (SendMethodType == EReverbSendMethod::Manual ? EVisibility::Visible : EVisibility::Hidden)
```

<a id="sym-1025880"></a>

## FSoundAttenuationSettingsCustomization::IsPriorityAttenuationLinearMethodSelected

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 1041 · function

```
EVisibility FSoundAttenuationSettingsCustomization::IsPriorityAttenuationLinearMethodSelected() const
```

AST · строки 1041–1054

```
1043 Если (!AttenuationSettingsUtils::GetValue(bOverrideAttenuationHandle))
1045   Возвращает EVisibility::Hidden
1048 Объявляет — uint8 Value;
1049 Вызывает PriorityAttenuationMethodHandle->GetValue(Value)
1051 Объявляет — const EPriorityAttenuationMethod MethodType = (EPriorityAttenuationMethod)Value;
1053 Возвращает (MethodType == EPriorityAttenuationMethod::Linear ? EVisibility::Visible : EVisibility::Hidden)
```

<a id="sym-1025881"></a>

## FSoundAttenuationSettingsCustomization::IsCustomPriorityAttenuationCurveSelected

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 1056 · function

```
EVisibility FSoundAttenuationSettingsCustomization::IsCustomPriorityAttenuationCurveSelected() const
```

AST · строки 1056–1069

```
1058 Если (!AttenuationSettingsUtils::GetValue(bOverrideAttenuationHandle))
1060   Возвращает EVisibility::Hidden
1063 Объявляет — uint8 Value;
1064 Вызывает PriorityAttenuationMethodHandle->GetValue(Value)
1066 Объявляет — const EPriorityAttenuationMethod MethodType = (EPriorityAttenuationMethod)Value;
1068 Возвращает (MethodType == EPriorityAttenuationMethod::CustomCurve ? EVisibility::Visible : EVisibility::Hidden)
```

<a id="sym-1025882"></a>

## FSoundAttenuationSettingsCustomization::IsLinearOrCustomPriorityAttenuationSelected

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 1071 · function

```
EVisibility FSoundAttenuationSettingsCustomization::IsLinearOrCustomPriorityAttenuationSelected() const
```

AST · строки 1071–1084

```
1073 Если (!AttenuationSettingsUtils::GetValue(bOverrideAttenuationHandle))
1075   Возвращает EVisibility::Hidden
1078 Объявляет — uint8 Value;
1079 Вызывает PriorityAttenuationMethodHandle->GetValue(Value)
1081 Объявляет — const EPriorityAttenuationMethod MethodType = (EPriorityAttenuationMethod)Value;
1083 Возвращает (MethodType != EPriorityAttenuationMethod::Manual ? EVisibility::Visible : EVisibility::Hidden)
```

<a id="sym-1025883"></a>

## FSoundAttenuationSettingsCustomization::IsManualPriorityAttenuationSelected

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 1086 · function

```
EVisibility FSoundAttenuationSettingsCustomization::IsManualPriorityAttenuationSelected() const
```

AST · строки 1086–1099

```
1088 Если (!AttenuationSettingsUtils::GetValue(bOverrideAttenuationHandle))
1090   Возвращает EVisibility::Hidden
1093 Объявляет — uint8 Value;
1094 Вызывает PriorityAttenuationMethodHandle->GetValue(Value)
1096 Объявляет — const EPriorityAttenuationMethod MethodType = (EPriorityAttenuationMethod)Value;
1098 Возвращает (MethodType == EPriorityAttenuationMethod::Manual ? EVisibility::Visible : EVisibility::Hidden)
```

<a id="sym-1025884"></a>

## FBaseAttenuationSettingsCustomization::IsConeSelected

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 1101 · function

```
EVisibility FBaseAttenuationSettingsCustomization::IsConeSelected() const
```

AST · строки 1101–1114

```
1103 Если (!AttenuationSettingsUtils::GetValue(bOverrideAttenuationHandle))
1105   Возвращает EVisibility::Hidden
1108 Объявляет — uint8 AttenuationShapeValue;
1109 Вызывает AttenuationShapeHandle->GetValue(AttenuationShapeValue)
1111 Объявляет — const EAttenuationShape::Type AttenuationShape = (EAttenuationShape::Type)AttenuationShapeValue;
1113 Возвращает (AttenuationShape == EAttenuationShape::Cone ? EVisibility::Visible : EVisibility::Hidden)
```

<a id="sym-1025885"></a>

## FBaseAttenuationSettingsCustomization::IsSphereSelected

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 1116 · function

```
EVisibility FBaseAttenuationSettingsCustomization::IsSphereSelected() const
```

AST · строки 1116–1129

```
1118 Если (!AttenuationSettingsUtils::GetValue(bOverrideAttenuationHandle))
1120   Возвращает EVisibility::Hidden
1123 Объявляет — uint8 AttenuationShapeValue;
1124 Вызывает AttenuationShapeHandle->GetValue(AttenuationShapeValue)
1126 Объявляет — const EAttenuationShape::Type AttenuationShape = (EAttenuationShape::Type)AttenuationShapeValue;
1128 Возвращает (AttenuationShape == EAttenuationShape::Sphere ? EVisibility::Visible : EVisibility::Hidden)
```

<a id="sym-1025886"></a>

## FBaseAttenuationSettingsCustomization::IsBoxSelected

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 1131 · function

```
EVisibility FBaseAttenuationSettingsCustomization::IsBoxSelected() const
```

AST · строки 1131–1144

```
1133 Если (!AttenuationSettingsUtils::GetValue(bOverrideAttenuationHandle))
1135   Возвращает EVisibility::Hidden
1138 Объявляет — uint8 AttenuationShapeValue;
1139 Вызывает AttenuationShapeHandle->GetValue(AttenuationShapeValue)
1141 Объявляет — const EAttenuationShape::Type AttenuationShape = (EAttenuationShape::Type)AttenuationShapeValue;
1143 Возвращает (AttenuationShape == EAttenuationShape::Box ? EVisibility::Visible : EVisibility::Hidden)
```

<a id="sym-1025887"></a>

## FBaseAttenuationSettingsCustomization::IsCapsuleSelected

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 1146 · function

```
EVisibility FBaseAttenuationSettingsCustomization::IsCapsuleSelected() const
```

AST · строки 1146–1159

```
1148 Если (!AttenuationSettingsUtils::GetValue(bOverrideAttenuationHandle))
1150   Возвращает EVisibility::Hidden
1153 Объявляет — uint8 AttenuationShapeValue;
1154 Вызывает AttenuationShapeHandle->GetValue(AttenuationShapeValue)
1156 Объявляет — const EAttenuationShape::Type AttenuationShape = (EAttenuationShape::Type)AttenuationShapeValue;
1158 Возвращает (AttenuationShape == EAttenuationShape::Capsule ? EVisibility::Visible : EVisibility::Hidden)
```

<a id="sym-1025888"></a>

## FBaseAttenuationSettingsCustomization::IsNaturalSoundSelected

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 1161 · function

```
EVisibility FBaseAttenuationSettingsCustomization::IsNaturalSoundSelected() const
```

AST · строки 1161–1174

```
1163 Если (!AttenuationSettingsUtils::GetValue(bOverrideAttenuationHandle))
1165   Возвращает EVisibility::Hidden
1168 Объявляет — uint8 DistanceAlgorithmValue;
1169 Вызывает DistanceAlgorithmHandle->GetValue(DistanceAlgorithmValue)
1171 Объявляет — const EAttenuationDistanceModel DistanceAlgorithm = (EAttenuationDistanceModel)DistanceAlgorithmValue;
1173 Возвращает (DistanceAlgorithm == EAttenuationDistanceModel::NaturalSound ? EVisibility::Visible : EVisibility::Hidden)
```

<a id="sym-1025889"></a>

## FBaseAttenuationSettingsCustomization::IsCustomCurveSelected

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.cpp, строка 1176 · function

```
EVisibility FBaseAttenuationSettingsCustomization::IsCustomCurveSelected() const
```

AST · строки 1176–1189

```
1178 Если (!AttenuationSettingsUtils::GetValue(bOverrideAttenuationHandle))
1180   Возвращает EVisibility::Hidden
1183 Объявляет — uint8 DistanceAlgorithmValue;
1184 Вызывает DistanceAlgorithmHandle->GetValue(DistanceAlgorithmValue)
1186 Объявляет — const EAttenuationDistanceModel DistanceAlgorithm = (EAttenuationDistanceModel)DistanceAlgorithmValue;
1188 Возвращает (DistanceAlgorithm == EAttenuationDistanceModel::Custom ? EVisibility::Visible : EVisibility::Hidden)
```

<a id="sym-1025890"></a>

## FBaseAttenuationSettingsCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.h, строка 16 · prototype

```
void FBaseAttenuationSettingsCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025838)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-1025891"></a>

## FBaseAttenuationSettingsCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.h, строка 17 · prototype

```
void FBaseAttenuationSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025840)

<a id="sym-1025892"></a>

## FBaseAttenuationSettingsCustomization::IsAttenuationOverriddenAttribute

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.h, строка 20 · prototype

```
TAttribute<bool> FBaseAttenuationSettingsCustomization::IsAttenuationOverriddenAttribute() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025849)

<a id="sym-1025893"></a>

## FBaseAttenuationSettingsCustomization::IsAttenuationOverriddenVisibleAttribute

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.h, строка 21 · prototype

```
TAttribute<EVisibility> FBaseAttenuationSettingsCustomization::IsAttenuationOverriddenVisibleAttribute() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025851)

<a id="sym-1025894"></a>

## FBaseAttenuationSettingsCustomization::IsSphereSelected

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.h, строка 25 · prototype

```
EVisibility FBaseAttenuationSettingsCustomization::IsSphereSelected() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025885)

<a id="sym-1025895"></a>

## FBaseAttenuationSettingsCustomization::IsBoxSelected

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.h, строка 26 · prototype

```
EVisibility FBaseAttenuationSettingsCustomization::IsBoxSelected() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025886)

<a id="sym-1025896"></a>

## FBaseAttenuationSettingsCustomization::IsCapsuleSelected

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.h, строка 27 · prototype

```
EVisibility FBaseAttenuationSettingsCustomization::IsCapsuleSelected() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025887)

<a id="sym-1025897"></a>

## FBaseAttenuationSettingsCustomization::IsConeSelected

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.h, строка 28 · prototype

```
EVisibility FBaseAttenuationSettingsCustomization::IsConeSelected() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025884)

<a id="sym-1025898"></a>

## FBaseAttenuationSettingsCustomization::IsNaturalSoundSelected

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.h, строка 29 · prototype

```
EVisibility FBaseAttenuationSettingsCustomization::IsNaturalSoundSelected() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025888)

<a id="sym-1025899"></a>

## FBaseAttenuationSettingsCustomization::IsCustomCurveSelected

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.h, строка 30 · prototype

```
EVisibility FBaseAttenuationSettingsCustomization::IsCustomCurveSelected() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025889)

<a id="sym-1025900"></a>

## FBaseAttenuationSettingsCustomization::GetIsAttenuationEnabledAttribute

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.h, строка 32 · prototype

```
TAttribute<bool> FBaseAttenuationSettingsCustomization::GetIsAttenuationEnabledAttribute() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025853)

<a id="sym-1025901"></a>

## FBaseAttenuationSettingsCustomization::GetIsFalloffModeEnabledAttribute

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.h, строка 33 · prototype

```
TAttribute<bool> FBaseAttenuationSettingsCustomization::GetIsFalloffModeEnabledAttribute() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025855)

<a id="sym-1025902"></a>

## FBaseAttenuationSettingsCustomization::GetOverrideAttenuationHandle

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.h, строка 34 · prototype

```
TSharedPtr<IPropertyHandle> FBaseAttenuationSettingsCustomization::GetOverrideAttenuationHandle(TSharedRef<IPropertyHandle> StructPropertyHandle)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025839)

<a id="sym-1025903"></a>

## FSoundAttenuationSettingsCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.h, строка 46 · prototype

```
TSharedRef<IPropertyTypeCustomization> FSoundAttenuationSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025836)

<a id="sym-1025904"></a>

## FSoundAttenuationSettingsCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.h, строка 49 · prototype

```
void FSoundAttenuationSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025857)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-1025905"></a>

## FSoundAttenuationSettingsCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.h, строка 50 · prototype

```
void FSoundAttenuationSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025858)

<a id="sym-1025906"></a>

## FSoundAttenuationSettingsCustomization::GetIsFocusEnabledAttribute

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.h, строка 71 · prototype

```
TAttribute<bool> FSoundAttenuationSettingsCustomization::GetIsFocusEnabledAttribute() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025861)

<a id="sym-1025907"></a>

## FSoundAttenuationSettingsCustomization::GetIsOcclusionEnabledAttribute

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.h, строка 72 · prototype

```
TAttribute<bool> FSoundAttenuationSettingsCustomization::GetIsOcclusionEnabledAttribute() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025863)

<a id="sym-1025908"></a>

## FSoundAttenuationSettingsCustomization::GetIsSpatializationEnabledAttribute

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.h, строка 73 · prototype

```
TAttribute<bool> FSoundAttenuationSettingsCustomization::GetIsSpatializationEnabledAttribute() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025865)

<a id="sym-1025909"></a>

## FSoundAttenuationSettingsCustomization::GetIsAirAbsorptionEnabledAttribute

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.h, строка 74 · prototype

```
TAttribute<bool> FSoundAttenuationSettingsCustomization::GetIsAirAbsorptionEnabledAttribute() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025867)

<a id="sym-1025910"></a>

## FSoundAttenuationSettingsCustomization::GetIsReverbSendEnabledAttribute

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.h, строка 75 · prototype

```
TAttribute<bool> FSoundAttenuationSettingsCustomization::GetIsReverbSendEnabledAttribute() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025869)

<a id="sym-1025911"></a>

## FSoundAttenuationSettingsCustomization::GetIsPriorityAttenuationEnabledAttribute

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.h, строка 76 · prototype

```
TAttribute<bool> FSoundAttenuationSettingsCustomization::GetIsPriorityAttenuationEnabledAttribute() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025871)

<a id="sym-1025912"></a>

## FSoundAttenuationSettingsCustomization::GetIsSubmixSendAttenuationEnabledAttribute

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.h, строка 77 · prototype

```
TAttribute<bool> FSoundAttenuationSettingsCustomization::GetIsSubmixSendAttenuationEnabledAttribute() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025873)

<a id="sym-1025913"></a>

## FSoundAttenuationSettingsCustomization::IsLinearMethodSelected

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.h, строка 79 · prototype

```
EVisibility FSoundAttenuationSettingsCustomization::IsLinearMethodSelected() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025875)

<a id="sym-1025914"></a>

## FSoundAttenuationSettingsCustomization::IsCustomReverbSendCurveSelected

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.h, строка 80 · prototype

```
EVisibility FSoundAttenuationSettingsCustomization::IsCustomReverbSendCurveSelected() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025876)

<a id="sym-1025915"></a>

## FSoundAttenuationSettingsCustomization::IsLinearOrCustomReverbMethodSelected

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.h, строка 81 · prototype

```
EVisibility FSoundAttenuationSettingsCustomization::IsLinearOrCustomReverbMethodSelected() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025878)

<a id="sym-1025916"></a>

## FSoundAttenuationSettingsCustomization::IsManualReverbSendSelected

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.h, строка 82 · prototype

```
EVisibility FSoundAttenuationSettingsCustomization::IsManualReverbSendSelected() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025879)

<a id="sym-1025917"></a>

## FSoundAttenuationSettingsCustomization::IsCustomAirAbsorptionCurveSelected

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.h, строка 83 · prototype

```
EVisibility FSoundAttenuationSettingsCustomization::IsCustomAirAbsorptionCurveSelected() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025877)

<a id="sym-1025918"></a>

## FSoundAttenuationSettingsCustomization::IsPriorityAttenuationLinearMethodSelected

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.h, строка 84 · prototype

```
EVisibility FSoundAttenuationSettingsCustomization::IsPriorityAttenuationLinearMethodSelected() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025880)

<a id="sym-1025919"></a>

## FSoundAttenuationSettingsCustomization::IsCustomPriorityAttenuationCurveSelected

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.h, строка 85 · prototype

```
EVisibility FSoundAttenuationSettingsCustomization::IsCustomPriorityAttenuationCurveSelected() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025881)

<a id="sym-1025920"></a>

## FSoundAttenuationSettingsCustomization::IsLinearOrCustomPriorityAttenuationSelected

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.h, строка 86 · prototype

```
EVisibility FSoundAttenuationSettingsCustomization::IsLinearOrCustomPriorityAttenuationSelected() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025882)

<a id="sym-1025921"></a>

## FSoundAttenuationSettingsCustomization::IsManualPriorityAttenuationSelected

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.h, строка 87 · prototype

```
EVisibility FSoundAttenuationSettingsCustomization::IsManualPriorityAttenuationSelected() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025883)

<a id="sym-1025922"></a>

## FForceFeedbackAttenuationSettingsCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.h, строка 93 · prototype

```
TSharedRef<IPropertyTypeCustomization> FForceFeedbackAttenuationSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025837)

<a id="sym-1025923"></a>

## FForceFeedbackAttenuationSettingsCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.h, строка 96 · prototype

```
void FForceFeedbackAttenuationSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025859)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-1025924"></a>

## FForceFeedbackAttenuationSettingsCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/AttenuationSettingsCustomizations.h, строка 97 · prototype

```
void FForceFeedbackAttenuationSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025860)

<a id="sym-1025925"></a>

## FAudioSettingsDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/AudioSettingsDetails.cpp, строка 28 · function

```
TSharedRef<IDetailCustomization> FAudioSettingsDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FAudioSettingsDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает MakeShareable(new FAudioSettingsDetails)
```

<a id="sym-1025926"></a>

## FAudioSettingsDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/AudioSettingsDetails.cpp, строка 33 · function

```
void FAudioSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 33–66

```
35 Записывает в DialogueFilenameFormatProperty значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UAudioSettings, DialogueFilenameFormat))
36 Вызывает DialogueFilenameFormatProperty->MarkHiddenByCustomization()
38 Объявляет — IDetailCategoryBuilder& DialogueCategoryBuilder = DetailBuilder.EditCategory("Dialogue", LOCTEXT("DialogueCategoryLabel", "Dialogue"));
39 Операция — DialogueCategoryBuilder.AddCustomRow(DialogueFilenameFormatProperty->GetPropertyDisplayName()) .NameContent() [ DialogueFilenameFormatProperty->CreatePropertyNameWidget() ] .ValueContent() .HAlign(HAlign_Fill) .MaxDesiredWidth(TOptional<float>()) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ DialogueFilenameFormatProperty->CreatePropertyValueWidget() ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(FMargin(4.0f, 0.0f, 30.0f, 0.0f)) [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text(this, &FAudioSettingsDetails::GetExampleDialogueFilename) ] ]
```

<a id="sym-1025927"></a>

## FAudioSettingsDetails::GetExampleDialogueFilename

Source/Editor/DetailCustomizations/Private/AudioSettingsDetails.cpp, строка 68 · function

```
FText FAudioSettingsDetails::GetExampleDialogueFilename() const
```

AST · строки 68–78

```
70 Объявляет — static const FGuid DummyGuid(0xa05875c2, 0xc7ca4601, 0x92e03564, 0x532674a3);
71 Объявляет — static const FString DummyAssetName = TEXT("Bob_CannotDo_Dialogue");
72 Объявляет — static const FString DummyContextId = TEXT("C174FFF6B897CD21");
74 Объявляет — FString FormatString;
75 Вызывает DialogueFilenameFormatProperty->GetValue(FormatString)
77 Возвращает FText::FromString(UDialogueWave::BuildRecordedAudioFilename(FormatString, DummyGuid, DummyAssetName, DummyContextId, 2))
```

<a id="sym-1025928"></a>

## FAudioSettingsDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/AudioSettingsDetails.h, строка 16 · prototype

```
TSharedRef<IDetailCustomization> FAudioSettingsDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025925)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1025929"></a>

## FAudioSettingsDetails::CustomizeDetails

Source/Editor/DetailCustomizations/Private/AudioSettingsDetails.h, строка 20 · prototype

```
void FAudioSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025926)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1025930"></a>

## FAudioSettingsDetails::GetExampleDialogueFilename

Source/Editor/DetailCustomizations/Private/AudioSettingsDetails.h, строка 22 · prototype

```
FText FAudioSettingsDetails::GetExampleDialogueFilename() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025927)

<a id="sym-1025931"></a>

## FAutoReimportWildcardCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.cpp, строка 44 · function

```
void FAutoReimportWildcardCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

AST · строки 44–87

```
46 Записывает в PropertyHandle значение InPropertyHandle
48 Записывает в WildcardProperty значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAutoReimportWildcard, Wildcard))
49 Записывает в IncludeProperty значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAutoReimportWildcard, bInclude))
51 Операция — InHeaderRow .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(150.0f) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(0.f,0.f,4.f,0.f)) [ SNew(SEditableTextBox) .Text(this, &FAutoReimportWildcardCustomization::GetWildcardText) .OnTextChanged(this, &FAutoReimportWildcardCustomization::OnWildcardChanged) .OnTextCommitted(this, &FAutoReimportWildcardCustomization::OnWildcardCommitted) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &FAutoReimportWildcardCustomization::GetCheckState) .OnCheckStateChanged(this, &FAutoReimportWildcardCustomization::OnCheckStateChanged) .Content() [ SNew(STextBlock) .Text(LOCTEXT("Include_Label", "Include?")) .ToolTipText(LOCTEXT("Include_ToolTip", "When checked, files that match the wildcard will be included, otherwise files that match will be excluded from the monitor.")) ] ] ]
```

<a id="sym-1025932"></a>

## FAutoReimportWildcardCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.cpp, строка 89 · function

```
void FAutoReimportWildcardCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & InStructBuilder,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

AST · строки 89–91

```
90 Пустое тело функции.
```

<a id="sym-1025933"></a>

## FAutoReimportWildcardCustomization::GetWildcardText

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.cpp, строка 93 · function

```
FText FAutoReimportWildcardCustomization::GetWildcardText() const
```

AST · строки 93–98

```
95 Объявляет — FText Ret;
96 Вызывает WildcardProperty->GetValueAsFormattedText(Ret)
97 Возвращает Ret
```

<a id="sym-1025934"></a>

## FAutoReimportWildcardCustomization::OnWildcardCommitted

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.cpp, строка 100 · function

```
void FAutoReimportWildcardCustomization::OnWildcardCommitted(const FText & InValue,ETextCommit::Type CommitType)
```

AST · строки 100–103

```
102 Вызывает WildcardProperty->SetValue(InValue.ToString())
```

<a id="sym-1025935"></a>

## FAutoReimportWildcardCustomization::OnWildcardChanged

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.cpp, строка 105 · function

```
void FAutoReimportWildcardCustomization::OnWildcardChanged(const FText & InValue)
```

AST · строки 105–108

```
107 Вызывает WildcardProperty->SetValue(InValue.ToString())
```

<a id="sym-1025936"></a>

## FAutoReimportWildcardCustomization::GetCheckState

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.cpp, строка 110 · function

```
ECheckBoxState FAutoReimportWildcardCustomization::GetCheckState() const
```

AST · строки 110–115

```
112 Объявляет — bool bChecked = true;
113 Вызывает IncludeProperty->GetValue(bChecked)
114 Возвращает bChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1025937"></a>

## FAutoReimportWildcardCustomization::OnCheckStateChanged

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.cpp, строка 117 · function

```
void FAutoReimportWildcardCustomization::OnCheckStateChanged(ECheckBoxState InState)
```

Передаёт управление IncludeProperty->SetValue с аргументами InState == ECheckBoxState::Checked. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает IncludeProperty->SetValue(InState == ECheckBoxState::Checked)
```

<a id="sym-1025938"></a>

## FAutoReimportDirectoryCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.cpp, строка 122 · function

```
void FAutoReimportDirectoryCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

AST · строки 122–167

```
124 Записывает в PropertyHandle значение InPropertyHandle
126 Записывает в SourceDirProperty значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAutoReimportDirectoryConfig, SourceDirectory))
127 Записывает в MountPointProperty значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAutoReimportDirectoryConfig, MountPoint))
128 Записывает в WildcardsProperty значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAutoReimportDirectoryConfig, Wildcards))
131 Объявляет — FString SourceDirectory;
132 Вызывает SourceDirProperty->GetValueAsFormattedString(SourceDirectory)
133 Записывает в MountPathVisibility значение SourceDirectory.Compare(TEXT("/Game/")) != 0 ? EVisibility::Visible : EVisibility::Collapsed
135 Операция — InHeaderRow .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(150.0f) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(0.f,0.f,4.f,0.f)) [ SNew(SEditableTextBox) .Text(this, &FAutoReimportDirectoryCustomization::GetDirectoryText) .OnTextChanged(this, &FAutoReimportDirectoryCustomization::OnDirectoryChanged) .OnTextCommitted(this, &FAutoReimportDirectoryCustomization::OnDirectoryCommitted) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ContentPadding(FMargin(4.0f, 2.0f)) .OnClicked(this, &FAutoReimportDirectoryCustomization::BrowseForFolder) .ToolTipText(LOCTEXT("BrowseForDirectory", "Browse for a directory")) .Text(LOCTEXT("Browse", "Browse")) ] ]
```

<a id="sym-1025939"></a>

## FAutoReimportDirectoryCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.cpp, строка 169 · function

```
void FAutoReimportDirectoryCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & InStructBuilder,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

AST · строки 169–218

```
172 Объявляет — FDetailWidgetRow& DetailRow = InStructBuilder.AddCustomRow(LOCTEXT("MountPathName", "Mount Path"));
174 Вызывает DetailRow.Visibility(TAttribute<EVisibility>(this, &FAutoReimportDirectoryCustomization::GetMountPathVisibility))
176 Операция — DetailRow.NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("MountPath_Label", "Map Directory To")) .ToolTipText(LOCTEXT("MountPathToolTip", "Specify a mount path to which this physical directory relates. Any new files added on disk will be imported into this virtual path.")) ]
184 Операция — DetailRow.ValueContent() .MaxDesiredWidth(150.0f) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 4.0f, 0.0f)) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &FAutoReimportDirectoryCustomization::GetMountPointText) ] +SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(PathPickerButton, SComboButton) .HasDownArrow(false) .ToolTipText(LOCTEXT("BrowseForMountPoint", "Choose a path")) .OnGetMenuContent(this, &FAutoReimportDirectoryCustomization::GetPathPickerContent) .ContentPadding(FMargin(4.0f, 2.0f)) .ButtonContent() [ SNew(STextBlock) .Text(LOCTEXT("Browse", "Browse")) ] ] ]
217 Вызывает InStructBuilder.AddProperty(WildcardsProperty.ToSharedRef())
```

<a id="sym-1025940"></a>

## FAutoReimportDirectoryCustomization::GetPathPickerContent

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.cpp, строка 220 · function

```
TSharedRef<SWidget> FAutoReimportDirectoryCustomization::GetPathPickerContent()
```

AST · строки 220–248

```
222 Объявляет — FPathPickerConfig PathPickerConfig;
224 Вызывает MountPointProperty->GetValueAsFormattedString(PathPickerConfig.DefaultPath)
225 Вызывает PathPickerConfig.DefaultPath.ReplaceInline(TEXT("\\"), TEXT("/"))
227 Записывает в PathPickerConfig.OnPathSelected значение FOnPathSelected::CreateSP(this, &FAutoReimportDirectoryCustomization::PathPickerPathSelected)
228 Записывает в PathPickerConfig.bAllowClassesFolder значение false
229 Записывает в PathPickerConfig.bAddDefaultPath значение false
230 Записывает в PathPickerConfig.bAllowContextMenu значение false
231 Записывает в PathPickerConfig.bFocusSearchBoxWhenOpened значение false
233 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
235 Возвращает SNew(SBox) .WidthOverride(300.f) .HeightOverride(500.f) .Padding(4.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.f) [ ContentBrowserModule.Get().CreatePathPicker(PathPickerConfig) ] ]
```

<a id="sym-1025941"></a>

## FAutoReimportDirectoryCustomization::PathPickerPathSelected

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.cpp, строка 250 · function

```
void FAutoReimportDirectoryCustomization::PathPickerPathSelected(const FString & FolderPath)
```

AST · строки 250–272

```
253 Объявляет — FString ApplyFolderPath = FolderPath;
254 Если (FPackageName::GetPackageMountPoint(FolderPath).IsNone())
256   Объявляет — TArray<FString> OutRootContentPaths;
257   Вызывает FPackageName::QueryRootContentPaths(OutRootContentPaths)
258   Перебор — for (const FString &RootMount : OutRootContentPaths)
260     Если (RootMount.Len() - FolderPath.Len() == 1 && RootMount.StartsWith(FolderPath))
262       Если (RootMount.EndsWith(TEXT("/")))
264         Записывает в ApplyFolderPath значение RootMount
265         Выходит из ближайшего цикла или switch — break;
270 Вызывает PathPickerButton->SetIsOpen(false)
271 Вызывает MountPointProperty->SetValue(ApplyFolderPath)
```

<a id="sym-1025942"></a>

## FAutoReimportDirectoryCustomization::GetMountPathVisibility

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.cpp, строка 274 · function

```
EVisibility FAutoReimportDirectoryCustomization::GetMountPathVisibility() const
```

AST · строки 274–277

```
276 Возвращает MountPathVisibility
```

<a id="sym-1025943"></a>

## FAutoReimportDirectoryCustomization::GetDirectoryText

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.cpp, строка 279 · function

```
FText FAutoReimportDirectoryCustomization::GetDirectoryText() const
```

AST · строки 279–284

```
281 Объявляет — FText Ret;
282 Вызывает SourceDirProperty->GetValueAsFormattedText(Ret)
283 Возвращает Ret
```

<a id="sym-1025944"></a>

## FAutoReimportDirectoryCustomization::OnDirectoryCommitted

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.cpp, строка 286 · function

```
void FAutoReimportDirectoryCustomization::OnDirectoryCommitted(const FText & InValue,ETextCommit::Type CommitType)
```

AST · строки 286–289

```
288 Вызывает SetSourcePath(InValue.ToString())
```

<a id="sym-1025945"></a>

## FAutoReimportDirectoryCustomization::OnDirectoryChanged

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.cpp, строка 291 · function

```
void FAutoReimportDirectoryCustomization::OnDirectoryChanged(const FText & InValue)
```

AST · строки 291–294

```
293 Вызывает SetSourcePath(InValue.ToString())
```

<a id="sym-1025946"></a>

## FAutoReimportDirectoryCustomization::GetMountPointText

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.cpp, строка 296 · function

```
FText FAutoReimportDirectoryCustomization::GetMountPointText() const
```

AST · строки 296–301

```
298 Объявляет — FText Ret;
299 Вызывает MountPointProperty->GetValueAsFormattedText(Ret)
300 Возвращает Ret
```

<a id="sym-1025947"></a>

## FAutoReimportDirectoryCustomization::BrowseForFolder

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.cpp, строка 303 · function

```
FReply FAutoReimportDirectoryCustomization::BrowseForFolder()
```

AST · строки 303–331

```
305 Объявляет — FString InitialDir;
306 Вызывает SourceDirProperty->GetValue(InitialDir)
308 Если (InitialDir.IsEmpty())
310   Записывает в InitialDir значение FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir())
312 Иначе
312   Если (!FPackageName::GetPackageMountPoint(InitialDir).IsNone())
314     Записывает в InitialDir значение FPaths::ConvertRelativePathToFull(FPackageName::LongPackageNameToFilename(InitialDir))
317 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
318 Если ( DesktopPlatform )
320   Объявляет — FString FolderName;
321   Объявляет — const FString Title = LOCTEXT("BrowseForFolderTitle", "Choose a directory to monitor").ToString();
322   Объявляет — const bool bFolderSelected = DesktopPlatform->OpenDirectoryDialog(FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), Title, InitialDir, FolderName);
323   Если (bFolderSelected)
325     Обновляет FolderName операцией /= с TEXT("")
326     Вызывает SetSourcePath(FolderName)
330 Возвращает FReply::Handled()
```

<a id="sym-1025948"></a>

## FAutoReimportDirectoryCustomization::SetSourcePath

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.cpp, строка 333 · function

```
void FAutoReimportDirectoryCustomization::SetSourcePath(const FString & InSourceDir)
```

AST · строки 333–364

```
335 Записывает в MountPathVisibility значение EVisibility::Visible
338 Объявляет — FAutoReimportDirectoryConfig::FParseContext Context(false);
341 Объявляет — FString ExistingMountPath, ExisitingSourceDir, DerivedMountPoint, ParseSourceDir = InSourceDir;
342 Вызывает SourceDirProperty->GetValue(ExisitingSourceDir)
343 Вызывает MountPointProperty->GetValue(ExistingMountPath)
344 Объявляет — FString MountPoint(ExistingMountPath);
347 Если (FAutoReimportDirectoryConfig::ParseSourceDirectoryAndMountPoint(ParseSourceDir, MountPoint, Context))
350   Если (FAutoReimportDirectoryConfig::ParseSourceDirectoryAndMountPoint(ExisitingSourceDir, DerivedMountPoint, Context))
354     Если (ExistingMountPath == DerivedMountPoint)
356       Вызывает MountPointProperty->SetValue(FString())
363 Вызывает SourceDirProperty->SetValue(InSourceDir)
```

<a id="sym-1025949"></a>

## FAutoReimportWildcardCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.h, строка 25 · prototype

```
void FAutoReimportWildcardCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025931)

<a id="sym-1025950"></a>

## FAutoReimportWildcardCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.h, строка 26 · prototype

```
void FAutoReimportWildcardCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & InStructBuilder,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025932)

<a id="sym-1025951"></a>

## FAutoReimportWildcardCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.h, строка 31 · function

```
TSharedRef<IPropertyTypeCustomization> FAutoReimportWildcardCustomization::MakeInstance()
```

AST · строки 31–34

```
33 Возвращает MakeShareable(new FAutoReimportWildcardCustomization())
```

<a id="sym-1025952"></a>

## FAutoReimportWildcardCustomization::GetWildcardText

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.h, строка 38 · prototype

```
FText FAutoReimportWildcardCustomization::GetWildcardText() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025933)

<a id="sym-1025953"></a>

## FAutoReimportWildcardCustomization::OnWildcardCommitted

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.h, строка 39 · prototype

```
void FAutoReimportWildcardCustomization::OnWildcardCommitted(const FText & InValue,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025934)

<a id="sym-1025954"></a>

## FAutoReimportWildcardCustomization::OnWildcardChanged

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.h, строка 40 · prototype

```
void FAutoReimportWildcardCustomization::OnWildcardChanged(const FText & InValue)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025935)

<a id="sym-1025955"></a>

## FAutoReimportWildcardCustomization::OnCheckStateChanged

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.h, строка 42 · prototype

```
void FAutoReimportWildcardCustomization::OnCheckStateChanged(ECheckBoxState InState)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025937)

<a id="sym-1025956"></a>

## FAutoReimportWildcardCustomization::GetCheckState

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.h, строка 43 · prototype

```
ECheckBoxState FAutoReimportWildcardCustomization::GetCheckState() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025936)

<a id="sym-1025957"></a>

## FAutoReimportDirectoryCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.h, строка 57 · prototype

```
void FAutoReimportDirectoryCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025938)

<a id="sym-1025958"></a>

## FAutoReimportDirectoryCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.h, строка 58 · prototype

```
void FAutoReimportDirectoryCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & InStructBuilder,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025939)

<a id="sym-1025959"></a>

## FAutoReimportDirectoryCustomization::MakeInstance

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.h, строка 63 · function

```
TSharedRef<IPropertyTypeCustomization> FAutoReimportDirectoryCustomization::MakeInstance()
```

AST · строки 63–66

```
65 Возвращает MakeShareable(new FAutoReimportDirectoryCustomization())
```

<a id="sym-1025960"></a>

## FAutoReimportDirectoryCustomization::GetMountPathVisibility

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.h, строка 71 · prototype

```
EVisibility FAutoReimportDirectoryCustomization::GetMountPathVisibility() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025942)

<a id="sym-1025961"></a>

## FAutoReimportDirectoryCustomization::GetDirectoryText

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.h, строка 73 · prototype

```
FText FAutoReimportDirectoryCustomization::GetDirectoryText() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025943)

<a id="sym-1025962"></a>

## FAutoReimportDirectoryCustomization::OnDirectoryCommitted

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.h, строка 74 · prototype

```
void FAutoReimportDirectoryCustomization::OnDirectoryCommitted(const FText & InValue,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025944)

<a id="sym-1025963"></a>

## FAutoReimportDirectoryCustomization::OnDirectoryChanged

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.h, строка 75 · prototype

```
void FAutoReimportDirectoryCustomization::OnDirectoryChanged(const FText & InValue)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025945)

<a id="sym-1025964"></a>

## FAutoReimportDirectoryCustomization::GetMountPointText

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.h, строка 77 · prototype

```
FText FAutoReimportDirectoryCustomization::GetMountPointText() const
```

[Разбор связанной реализации](symbols-1026.md#sym-1025946)

<a id="sym-1025965"></a>

## FAutoReimportDirectoryCustomization::SetSourcePath

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.h, строка 79 · prototype

```
void FAutoReimportDirectoryCustomization::SetSourcePath(const FString & InSourceDir)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025948)

<a id="sym-1025966"></a>

## FAutoReimportDirectoryCustomization::BrowseForFolder

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.h, строка 80 · prototype

```
FReply FAutoReimportDirectoryCustomization::BrowseForFolder()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025947)

<a id="sym-1025967"></a>

## FAutoReimportDirectoryCustomization::GetPathPickerContent

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.h, строка 82 · prototype

```
TSharedRef<class SWidget> FAutoReimportDirectoryCustomization::GetPathPickerContent()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025940)

<a id="sym-1025968"></a>

## FAutoReimportDirectoryCustomization::PathPickerPathSelected

Source/Editor/DetailCustomizations/Private/AutoReimportDirectoryCustomization.h, строка 83 · prototype

```
void FAutoReimportDirectoryCustomization::PathPickerPathSelected(const FString & FolderPath)
```

[Разбор связанной реализации](symbols-1026.md#sym-1025941)

<a id="sym-1025969"></a>

## FBlackboardEntryDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/BlackboardEntryDetails.cpp, строка 14 · function

```
TSharedRef<IPropertyTypeCustomization> FBlackboardEntryDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FBlackboardEntryDetails . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает MakeShareable( new FBlackboardEntryDetails )
```

<a id="sym-1025970"></a>

## FBlackboardEntryDetails::CustomizeHeader

Source/Editor/DetailCustomizations/Private/BlackboardEntryDetails.cpp, строка 20 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FBlackboardEntryDetails::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 20–31

```
22 Записывает в MyNameProperty значение StructPropertyHandle->GetChildHandle(TEXT("EntryName"))
23 Записывает в MyDescriptionProperty значение StructPropertyHandle->GetChildHandle(TEXT("EntryDescription"))
24 Записывает в MyValueProperty значение StructPropertyHandle->GetChildHandle(TEXT("KeyType"))
27 Операция — HeaderRow.WholeRowContent() [ SNullWidget::NullWidget ]
```

<a id="sym-1025971"></a>

## FBlackboardEntryDetails::CustomizeChildren

Source/Editor/DetailCustomizations/Private/BlackboardEntryDetails.cpp, строка 34 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void FBlackboardEntryDetails::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 34–42

```
36 Если (StructPropertyHandle->IsValidHandle())
38   Вызывает StructBuilder.AddProperty(MyNameProperty.ToSharedRef())
39   Вызывает StructBuilder.AddProperty(MyDescriptionProperty.ToSharedRef())
40   Вызывает StructBuilder.AddProperty(MyValueProperty.ToSharedRef())
```

<a id="sym-1025972"></a>

## FBlackboardEntryDetails::MakeInstance

Source/Editor/DetailCustomizations/Private/BlackboardEntryDetails.h, строка 14 · prototype

```
TSharedRef<IPropertyTypeCustomization> FBlackboardEntryDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1026.md#sym-1025969)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1025973"></a>

## FBlackboardEntryDetails::CustomizeHeader

Source/Editor/DetailCustomizations/Private/BlackboardEntryDetails.h, строка 17 · prototype

```
void FBlackboardEntryDetails::CustomizeHeader(TSharedRef<class IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-1025974"></a>

## FBlackboardEntryDetails::CustomizeChildren

Source/Editor/DetailCustomizations/Private/BlackboardEntryDetails.h, строка 18 · prototype

```
void FBlackboardEntryDetails::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

Реализация для этой записи пока не установлена.

<a id="sym-1025975"></a>

## FBodyInstanceCustomization::FBodyInstanceCustomization

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 61 · function

```
FBodyInstanceCustomization::FBodyInstanceCustomization()
```

AST · строки 61–66

```
63 Записывает в CollisionProfile значение UCollisionProfile::Get()
65 Вызывает RefreshCollisionProfiles()
```

<a id="sym-1025976"></a>

## FBodyInstanceCustomization::GetDefaultCollisionProvider

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 68 · function

```
UStaticMeshComponent * FBodyInstanceCustomization::GetDefaultCollisionProvider(const FBodyInstance * BI) const
```

AST · строки 68–84

```
70 Если (!BI)
72   Возвращает nullptr
75 Объявляет — UPrimitiveComponent* OwnerComp = BI->OwnerComponent.Get();
76 Если (!OwnerComp)
78   Объявляет — TWeakObjectPtr<UPrimitiveComponent> FoundComp = BodyInstanceToPrimComponent.FindRef(BI);
79   Записывает в OwnerComp значение FoundComp.Get()
82 Объявляет — UStaticMeshComponent* SMC = Cast<UStaticMeshComponent>(OwnerComp);
83 Возвращает SMC && SMC->SupportsDefaultCollision() ? SMC : nullptr
```

<a id="sym-1025977"></a>

## FBodyInstanceCustomization::CanUseDefaultCollision

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 86 · function

```
bool FBodyInstanceCustomization::CanUseDefaultCollision() const
```

AST · строки 86–95

```
88 Объявляет — bool bResult = BodyInstances.Num() > 0;
89 Перебор — for (const FBodyInstance* BI : BodyInstances)
91   Обновляет bResult операцией &= с GetDefaultCollisionProvider(BI) != nullptr
94 Возвращает bResult
```

<a id="sym-1025978"></a>

## FBodyInstanceCustomization::RefreshCollisionProfiles

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 97 · function

```
void FBodyInstanceCustomization::RefreshCollisionProfiles()
```

AST · строки 97–124

```
99 Объявляет — int32 NumProfiles = CollisionProfile->GetNumOfProfiles();
101 Объявляет — bool bCanUseDefaultCollision = CanUseDefaultCollision();
104 Вызывает CollisionProfileComboList.Empty(NumProfiles + (bCanUseDefaultCollision ? 2 : 1))
107 Если (bCanUseDefaultCollision)
109   Вызывает CollisionProfileComboList.Add(MakeShareable(new FString(TEXT("Default"))))
112 Вызывает CollisionProfileComboList.Add(MakeShareable(new FString(TEXT("Custom..."))))
115 Цикл — for (int32 ProfileId = 0; ProfileId < NumProfiles; ++ProfileId)
117   Вызывает CollisionProfileComboList.Add(MakeShareable(new FString(CollisionProfile->GetProfileByIndex(ProfileId)->Name.ToString())))
120 Если (CollisionProfileComboBox.IsValid())
122   Вызывает CollisionProfileComboBox->RefreshOptions()
```

<a id="sym-1025979"></a>

## FBodyInstanceCustomization::CustomizeHeader

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 127 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FBodyInstanceCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 127–261

```
129 Записывает в BodyInstanceHandle значение StructPropertyHandle
132 Объявляет — TArray<void*> StructPtrs;
133 Вызывает StructPropertyHandle->AccessRawData(StructPtrs)
134 Вызывает check(StructPtrs.Num() != 0)
136 Вызывает BodyInstances.AddZeroed(StructPtrs.Num())
137 Цикл — for (auto Iter = StructPtrs.CreateIterator(); Iter; ++Iter)
139   Вызывает check(*Iter)
140   Записывает в BodyInstances[Iter.GetIndex()] значение (FBodyInstance*)(*Iter)
143 Объявляет — TArray<UObject*> OwningObjects;
144 Вызывает StructPropertyHandle->GetOuterObjects(OwningObjects)
146 Вызывает PrimComponents.Empty(OwningObjects.Num())
147 Перебор — for (UObject* Obj : OwningObjects)
149   Если (UPrimitiveComponent* PrimComponent = Cast<UPrimitiveComponent>(Obj))
151     Вызывает PrimComponents.Add(PrimComponent)
153     Если (FBodyInstance* BI = PrimComponent->GetBodyInstance())
155       Вызывает BodyInstanceToPrimComponent.Add(BI, PrimComponent)
161 Объявляет — TSharedPtr<IPropertyHandle> CollisionCategoryHandle = StructPropertyHandle->GetParentHandle();
162 Объявляет — TSharedPtr<IPropertyHandle> StaticMeshComponentHandle = CollisionCategoryHandle->GetParentHandle();
164 Если (CollisionCategoryHandle.IsValid())
166   Записывает в UseDefaultCollisionHandle значение CollisionCategoryHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(UStaticMeshComponent, bUseDefaultCollision))
169 Если (StaticMeshComponentHandle.IsValid())
171   Записывает в StaticMeshHandle значение StaticMeshComponentHandle->GetChildHandle(UStaticMeshComponent::GetMemberNameChecked_StaticMesh())
172   Если (StaticMeshHandle.IsValid())
174     Объявляет — FSimpleDelegate OnStaticMeshChangedDelegate = FSimpleDelegate::CreateSP(this, &FBodyInstanceCustomization::RefreshCollisionProfiles);
175     Вызывает StaticMeshHandle->SetOnPropertyValueChanged(OnStaticMeshChangedDelegate)
179 Объявляет — TSharedPtr<IPropertyHandle> SimulatePhysicsPropertyHandle = BodyInstanceHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FBodyInstance, bSimulatePhysics));
180 Если (SimulatePhysicsPropertyHandle.IsValid())
182   Объявляет — FSimpleDelegate OnSimulatePhysicsChangedDelegate = FSimpleDelegate::CreateSP(this, &FBodyInstanceCustomization::OnSimulatePhysicsChanged);
183   Вызывает SimulatePhysicsPropertyHandle->SetOnPropertyValueChanged(OnSimulatePhysicsChangedDelegate)
187 Вызывает RefreshCollisionProfiles()
189 Записывает в CollisionProfileNameHandle значение StructPropertyHandle->GetChildHandle(TEXT("CollisionProfileName"))
190 Вызывает check(CollisionProfileNameHandle.IsValid())
192 Записывает в CollisionEnabledHandle значение StructPropertyHandle->GetChildHandle(TEXT("CollisionEnabled"))
193 Вызывает check(CollisionEnabledHandle.IsValid())
195 Записывает в ObjectTypeHandle значение StructPropertyHandle->GetChildHandle(TEXT("ObjectType"))
196 Вызывает check(ObjectTypeHandle.IsValid())
198 Записывает в CollisionResponsesHandle значение StructPropertyHandle->GetChildHandle(TEXT("CollisionResponses"))
199 Вызывает check (CollisionResponsesHandle.IsValid())
204 Вызывает CollisionResponsesHandle->SetIgnoreValidation(true)
207 Объявляет — FName ProfileName;
208 Объявляет — TSharedPtr< FString > DisplayName = CollisionProfileComboList[0];
209 Объявляет — bool bDisplayAdvancedCollisionSettings = true;
212 Если (!AreAllCollisionUsingDefault() && CollisionProfileNameHandle->GetValue(ProfileName) == FPropertyAccess::Result::Success && FBodyInstance::IsValidCollisionProfileName(ProfileName) )
214   Записывает в DisplayName значение GetProfileString(ProfileName)
215   Записывает в bDisplayAdvancedCollisionSettings значение false
218 Объявляет — const FString PresetsDocLink = TEXT("Shared/Collision");
219 Объявляет — TSharedPtr<SToolTip> ProfileTooltip = IDocumentation::Get()->CreateToolTip(LOCTEXT("SelectCollisionPreset", "Select collision presets. You can set this data in Project settings."), NULL, PresetsDocLink, TEXT("PresetDetail"));
221 Вызывает HeaderRow .OverrideResetToDefault(FResetToDefaultOverride::Create( TAttribute<bool>::Create([this]() { return ShouldShowResetToDefaultProfile(); }), FSimpleDelegate::CreateLambda([this]() { SetToDefaultProfile(); }) )) .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("CollisionPresetsLabel", "Collision Presets")) .ToolTip(ProfileTooltip) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] .ValueContent() [ SNew(SHorizontalBox) .IsEnabled(this, &FBodyInstanceCustomization::IsCollisionEnabled) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SAssignNew(CollisionProfileComboBox, SComboBox< TSharedPtr<FString> >) .OptionsSource(&CollisionProfileComboList) .OnGenerateWidget(this, &FBodyInstanceCustomization::MakeCollisionProfileComboWidget) .OnSelectionChanged(this, &FBodyInstanceCustomization::OnCollisionProfileChanged) .OnComboBoxOpening(this, &FBodyInstanceCustomization::OnCollisionProfileComboOpening) .InitiallySelectedItem(DisplayName) .Content() [ SNew(STextBlock) .Text(this, &FBodyInstanceCustomization::GetCollisionProfileComboBoxContent) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(this, &FBodyInstanceCustomization::GetCollisionProfileComboBoxToolTip) ] ] ] .ShouldAutoExpand(bDisplayAdvancedCollisionSettings)
```

<a id="sym-1025980"></a>

## FBodyInstanceCustomization::CustomizeHeader::__anon6950be400102

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 223 · function

```
FBodyInstanceCustomization::CustomizeHeader::__anon6950be400102()
```

Лямбда AST · строки 223–223

```
223 Захват лямбды — [this]
223 Возвращает ShouldShowResetToDefaultProfile()
```

<a id="sym-1025981"></a>

## FBodyInstanceCustomization::CustomizeHeader::__anon6950be400202

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 224 · function

```
FBodyInstanceCustomization::CustomizeHeader::__anon6950be400202()
```

Лямбда AST · строки 224–224

```
224 Захват лямбды — [this]
224 Вызывает SetToDefaultProfile()
```

<a id="sym-1025982"></a>

## FBodyInstanceCustomization::CustomizeChildren

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 263 · function

```
void FBodyInstanceCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 263–270

```
265 Объявляет — IDetailCategoryBuilder& CatBuilder = StructBuilder.GetParentCategory();
266 Записывает в DetailBuilder значение &CatBuilder.GetParentLayout()
269 Вызывает CreateCustomCollisionSetup(StructPropertyHandle, StructBuilder)
```

<a id="sym-1025983"></a>

## FBodyInstanceCustomization::InitializeObjectTypeComboList

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 273 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION int32 FBodyInstanceCustomization::InitializeObjectTypeComboList()
```

AST · строки 273–321

```
275 Вызывает ObjectTypeComboList.Empty()
276 Вызывает ObjectTypeValues.Empty()
278 Объявляет — UEnum * Enum = StaticEnum<ECollisionChannel>();
279 Объявляет — const FString KeyName = TEXT("DisplayName");
280 Объявляет — const FString QueryType = TEXT("TraceQuery");
282 Объявляет — int32 NumEnum = Enum->NumEnums();
283 Объявляет — int32 Selected = 0;
284 Объявляет — uint8 ObjectTypeIndex = 0;
285 Если (ObjectTypeHandle->GetValue(ObjectTypeIndex) != FPropertyAccess::Result::Success)
287   Записывает в ObjectTypeIndex значение 0
291 Цикл — for (int32 EnumIndex = 0; EnumIndex < NumEnum; ++EnumIndex)
294   Объявляет — const FString& QueryTypeMetaData = Enum->GetMetaData(*QueryType, EnumIndex);
296   Если (QueryTypeMetaData.Len() == 0 || QueryTypeMetaData[0] == '0')
298     Объявляет — const FString& KeyNameMetaData = Enum->GetMetaData(*KeyName, EnumIndex);
300     Если ( KeyNameMetaData.Len() > 0 )
302       Объявляет — int32 NewIndex = ObjectTypeComboList.Add( MakeShareable( new FString (KeyNameMetaData) ));
305       Вызывает ObjectTypeValues.Add((ECollisionChannel)EnumIndex)
309       Если (ObjectTypeIndex == EnumIndex)
311         Записывает в Selected значение NewIndex
318 Вызывает check ( ObjectTypeComboList.Num() > 0 )
320 Возвращает Selected
```

<a id="sym-1025984"></a>

## FBodyInstanceCustomization::GetNumberOfSpecialProfiles

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 323 · function

```
int32 FBodyInstanceCustomization::GetNumberOfSpecialProfiles() const
```

AST · строки 323–326

```
325 Возвращает CanUseDefaultCollision() ? 2 : 1
```

<a id="sym-1025985"></a>

## FBodyInstanceCustomization::GetCustomIndex

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 328 · function

```
int32 FBodyInstanceCustomization::GetCustomIndex() const
```

AST · строки 328–331

```
330 Возвращает CanUseDefaultCollision() ? 1 : 0
```

<a id="sym-1025986"></a>

## FBodyInstanceCustomization::GetDefaultIndex

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 333 · function

```
int32 FBodyInstanceCustomization::GetDefaultIndex() const
```

AST · строки 333–337

```
335 Вызывает ensure(CanUseDefaultCollision())
336 Возвращает 0
```

<a id="sym-1025987"></a>

## FBodyInstanceCustomization::GetProfileString

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 339 · function

```
TSharedPtr<FString> FBodyInstanceCustomization::GetProfileString(FName ProfileName) const
```

AST · строки 339–358

```
341 Объявляет — FString ProfileNameString = ProfileName.ToString();
344 Объявляет — int32 NumProfiles = CollisionProfile->GetNumOfProfiles();
346 Если ( NumProfiles + GetNumberOfSpecialProfiles() == CollisionProfileComboList.Num() )
348   Цикл — for(int32 ProfileId = 0; ProfileId < NumProfiles; ++ProfileId)
350     Если (*CollisionProfileComboList[ProfileId+GetNumberOfSpecialProfiles()].Get() == ProfileNameString)
352       Возвращает CollisionProfileComboList[ProfileId+GetNumberOfSpecialProfiles()]
357 Возвращает CollisionProfileComboList[GetCustomIndex()]
```

<a id="sym-1025988"></a>

## FBodyInstanceCustomization::UpdateValidCollisionChannels

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 363 · function

```
void FBodyInstanceCustomization::UpdateValidCollisionChannels()
```

AST · строки 363–397

```
366 Объявляет — UEnum * Enum = StaticEnum<ECollisionChannel>();
368 Вызывает check (Enum)
369 Объявляет — const FString KeyName = TEXT("DisplayName");
370 Объявляет — const FString TraceType = TEXT("TraceQuery");
373 Объявляет — int32 NumEnum = Enum->NumEnums();
374 Вызывает ValidCollisionChannels.Empty(NumEnum)
377 Цикл — for ( int32 EnumIndex=0; EnumIndex<NumEnum; ++EnumIndex )
379   Объявляет — const FString& MetaData = Enum->GetMetaData(*KeyName, EnumIndex);
380   Если ( MetaData.Len() > 0 )
382     Объявляет — FCollisionChannelInfo Info;
383     Записывает в Info.DisplayName значение MetaData
384     Записывает в Info.CollisionChannel значение (ECollisionChannel)EnumIndex
385     Если (Enum->GetMetaData(*TraceType, EnumIndex) == TEXT("1"))
387       Записывает в Info.TraceType значение true
389     Иначе
391       Записывает в Info.TraceType значение false
394     Вызывает ValidCollisionChannels.Add(Info)
```

<a id="sym-1025989"></a>

## FBodyInstanceCustomization::CreateCustomCollisionSetup

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 400 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FBodyInstanceCustomization::CreateCustomCollisionSetup(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder)
```

AST · строки 400–727

```
402 Вызывает UpdateValidCollisionChannels()
404 Если (ValidCollisionChannels.Num() == 0)
406   Завершает вызов без значения
409 Объявляет — int32 TotalNumChildren = ValidCollisionChannels.Num();
410 Объявляет — TAttribute<bool> CollisionEnabled(this, &FBodyInstanceCustomization::IsCollisionEnabled );
411 Объявляет — TAttribute<bool> CustomCollisionEnabled( this, &FBodyInstanceCustomization::ShouldEnableCustomCollisionSetup );
412 Объявляет — TAttribute<EVisibility> CustomCollisionVisibility(this, &FBodyInstanceCustomization::ShouldShowCustomCollisionSetup);
416 Объявляет — int32 IndexSelected = InitializeObjectTypeComboList();
417 Вызывает StructBuilder.AddProperty(CollisionEnabledHandle.ToSharedRef()) .IsEnabled(CustomCollisionEnabled) .Visibility(CustomCollisionVisibility)
421 Если (!StructPropertyHandle->GetProperty()->GetBoolMetaData(TEXT("HideObjectType")))
423   Операция — StructBuilder.AddCustomRow(LOCTEXT("ObjectType", "Object Type")) .Visibility(CustomCollisionVisibility) .IsEnabled(CustomCollisionEnabled) .NameContent() [ ObjectTypeHandle->CreatePropertyNameWidget() ] .ValueContent() [ SAssignNew(ObjectTypeComboBox, SComboBox<TSharedPtr<FString>>) .OptionsSource(&ObjectTypeComboList) .OnGenerateWidget(this, &FBodyInstanceCustomization::MakeObjectTypeComboWidget) .OnSelectionChanged(this, &FBodyInstanceCustomization::OnObjectTypeChanged) .InitiallySelectedItem(ObjectTypeComboList[IndexSelected]) .ContentPadding(2.f) .Content() [ SNew(STextBlock) .Text(this, &FBodyInstanceCustomization::GetObjectTypeComboBoxContent) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
448 Операция — StructBuilder.AddCustomRow(LOCTEXT("CustomCollision", "Custom Collision")) .IsEnabled(CustomCollisionEnabled) .Visibility(CustomCollisionVisibility) .ValueContent() .MaxDesiredWidth(0.f) .MinDesiredWidth(0.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(RowWidth_Customization) .HAlign( HAlign_Left ) .Content() [ SNew(STextBlock) .Text(LOCTEXT("IgnoreCollisionLabel", "Ignore")) .Font( IDetailLayoutBuilder::GetDetailFontBold() ) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .HAlign( HAlign_Left ) .WidthOverride(RowWidth_Customization) .Content() [ SNew(STextBlock) .Text(LOCTEXT("OverlapCollisionLabel", "Overlap")) .Font( IDetailLayoutBuilder::GetDetailFontBold() ) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("BlockCollisionLabel", "Block")) .Font( IDetailLayoutBuilder::GetDetailFontBold() ) ] ]
492 Операция — StructBuilder.AddCustomRow(LOCTEXT("All", "All")) .IsEnabled(CustomCollisionEnabled) .Visibility(CustomCollisionVisibility) .NameContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding( 2.0f ) .VAlign(VAlign_Center) .AutoWidth() [ SNew( STextBlock ) .Text(LOCTEXT("CollisionResponsesLabel", "Collision Responses")) .Font( IDetailLayoutBuilder::GetDetailFontBold() ) .ToolTipText(LOCTEXT("CollsionResponse_ToolTip", "When trace by channel, this information will be used for filtering.")) ] +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ IDocumentation::Get()->CreateAnchor( TEXT("Engine/Physics/Collision") ) ] ] .ValueContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(RowWidth_Customization) .Content() [ SNew(SCheckBox) .OnCheckStateChanged( this, &FBodyInstanceCustomization::OnAllCollisionChannelChanged, ECR_Ignore ) .IsChecked( this, &FBodyInstanceCustomization::IsAllCollisionChannelChecked, ECR_Ignore ) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(RowWidth_Customization) .Content() [ SNew(SCheckBox) .OnCheckStateChanged( this, &FBodyInstanceCustomization::OnAllCollisionChannelChanged, ECR_Overlap ) .IsChecked( this, &FBodyInstanceCustomization::IsAllCollisionChannelChecked, ECR_Overlap ) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(RowWidth_Customization) .Content() [ SNew(SCheckBox) .OnCheckStateChanged( this, &FBodyInstanceCustomization::OnAllCollisionChannelChanged, ECR_Block ) .IsChecked( this, &FBodyInstanceCustomization::IsAllCollisionChannelChecked, ECR_Block ) ] ] ]
560 Операция — StructBuilder.AddCustomRow(LOCTEXT("TraceResponses", "Trace Responses")) .IsEnabled(CustomCollisionEnabled) .Visibility(CustomCollisionVisibility) .NameContent() [ SNew(SBox) .Padding(FMargin(10, 0)) .Content() [ SNew(STextBlock) .Text(LOCTEXT("CollisionTraceResponsesLabel", "Trace Responses")) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] ]
576 Объявляет — FName MetaData(TEXT("DisplayName"));
578 Цикл — for ( int32 Index=0; Index<TotalNumChildren; ++Index )
580   Если (ValidCollisionChannels[Index].TraceType)
582     Объявляет — FString DisplayName = ValidCollisionChannels[Index].DisplayName;
583     Объявляет — EVisibility Visibility = EVisibility::Visible;
585     Операция — StructBuilder.AddCustomRow(LOCTEXT("CollisionChannel", "Collision Channel")) .IsEnabled(CustomCollisionEnabled) .Visibility(CustomCollisionVisibility) .OverrideResetToDefault(FResetToDefaultOverride::Create( TAttribute<bool>::Create([this, Index]() { return ShouldShowResetToDefaultResponse(Index); }), FSimpleDelegate::CreateLambda([this, Index]() { SetToDefaultResponse(Index); }) )) .NameContent() [ SNew(SBox) .Padding(FMargin(15, 0)) .Content() [ SNew(STextBlock) .Text(FText::FromString(DisplayName)) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] ] .ValueContent() [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(RowWidth_Customization) .Content() [ SNew(SCheckBox) .OnCheckStateChanged( this, &FBodyInstanceCustomization::OnCollisionChannelChanged, Index, ECR_Ignore ) .IsChecked( this, &FBodyInstanceCustomization::IsCollisionChannelChecked, Index, ECR_Ignore ) ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(RowWidth_Customization) .Content() [ SNew(SCheckBox) .OnCheckStateChanged( this, &FBodyInstanceCustomization::OnCollisionChannelChanged, Index, ECR_Overlap ) .IsChecked( this, &FBodyInstanceCustomization::IsCollisionChannelChecked, Index, ECR_Overlap ) ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SCheckBox) .OnCheckStateChanged( this, &FBodyInstanceCustomization::OnCollisionChannelChanged, Index, ECR_Block ) .IsChecked( this, &FBodyInstanceCustomization::IsCollisionChannelChecked, Index, ECR_Block ) ] ]
646 Операция — StructBuilder.AddCustomRow(LOCTEXT("ObjectResponses", "Object Responses")) .IsEnabled(CustomCollisionEnabled) .Visibility(CustomCollisionVisibility) .NameContent() [ SNew(SBox) .Padding(FMargin(10, 0)) .Content() [ SNew( STextBlock ) .Text(LOCTEXT("CollisionObjectResponses", "Object Responses")) .Font( IDetailLayoutBuilder::GetDetailFontBold() ) ] ]
661 Цикл — for ( int32 Index=0; Index<TotalNumChildren; ++Index )
663   Если (!ValidCollisionChannels[Index].TraceType)
665     Объявляет — FString DisplayName = ValidCollisionChannels[Index].DisplayName;
666     Объявляет — EVisibility Visibility = EVisibility::Visible;
668     Операция — StructBuilder.AddCustomRow(LOCTEXT("CollisionChannel", "Collision Channel")) .IsEnabled(CustomCollisionEnabled) .Visibility(CustomCollisionVisibility) .OverrideResetToDefault(FResetToDefaultOverride::Create( TAttribute<bool>::Create([this, Index]() { return ShouldShowResetToDefaultResponse(Index); }), FSimpleDelegate::CreateLambda([this, Index]() { SetToDefaultResponse(Index); }) )) .NameContent() [ SNew(SBox) .Padding(FMargin(15, 0)) .Content() [ SNew(STextBlock) .Text(FText::FromString(DisplayName)) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] ] .ValueContent() [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(RowWidth_Customization) .Content() [ SNew(SCheckBox) .OnCheckStateChanged( this, &FBodyInstanceCustomization::OnCollisionChannelChanged, Index, ECR_Ignore ) .IsChecked( this, &FBodyInstanceCustomization::IsCollisionChannelChecked, Index, ECR_Ignore ) ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(RowWidth_Customization) .Content() [ SNew(SCheckBox) .OnCheckStateChanged( this, &FBodyInstanceCustomization::OnCollisionChannelChanged, Index, ECR_Overlap ) .IsChecked( this, &FBodyInstanceCustomization::IsCollisionChannelChecked, Index, ECR_Overlap ) ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SCheckBox) .OnCheckStateChanged( this, &FBodyInstanceCustomization::OnCollisionChannelChanged, Index, ECR_Block ) .IsChecked( this, &FBodyInstanceCustomization::IsCollisionChannelChecked, Index, ECR_Block ) ] ]
```

<a id="sym-1025990"></a>

## FBodyInstanceCustomization::CreateCustomCollisionSetup::__anon6950be400302

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 589 · function

```
FBodyInstanceCustomization::CreateCustomCollisionSetup::__anon6950be400302()
```

Лямбда AST · строки 589–589

```
589 Захват лямбды — [this, Index]
589 Возвращает ShouldShowResetToDefaultResponse(Index)
```

<a id="sym-1025991"></a>

## FBodyInstanceCustomization::CreateCustomCollisionSetup::__anon6950be400402

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 590 · function

```
FBodyInstanceCustomization::CreateCustomCollisionSetup::__anon6950be400402()
```

Лямбда AST · строки 590–590

```
590 Захват лямбды — [this, Index]
590 Вызывает SetToDefaultResponse(Index)
```

<a id="sym-1025992"></a>

## FBodyInstanceCustomization::CreateCustomCollisionSetup::__anon6950be400502

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 672 · function

```
FBodyInstanceCustomization::CreateCustomCollisionSetup::__anon6950be400502()
```

Лямбда AST · строки 672–672

```
672 Захват лямбды — [this, Index]
672 Возвращает ShouldShowResetToDefaultResponse(Index)
```

<a id="sym-1025993"></a>

## FBodyInstanceCustomization::CreateCustomCollisionSetup::__anon6950be400602

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 673 · function

```
FBodyInstanceCustomization::CreateCustomCollisionSetup::__anon6950be400602()
```

Лямбда AST · строки 673–673

```
673 Захват лямбды — [this, Index]
673 Вызывает SetToDefaultResponse(Index)
```

<a id="sym-1025994"></a>

## FBodyInstanceCustomization::MakeObjectTypeComboWidget

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 730 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> FBodyInstanceCustomization::MakeObjectTypeComboWidget(TSharedPtr<FString> InItem)
```

AST · строки 730–733

```
732 Возвращает SNew(STextBlock) .Text( FText::FromString(*InItem) ) .Font( IDetailLayoutBuilder::GetDetailFont() )
```

<a id="sym-1025995"></a>

## FBodyInstanceCustomization::OnObjectTypeChanged

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 735 · function

```
void FBodyInstanceCustomization::OnObjectTypeChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 735–753

```
738 Если (SelectInfo != ESelectInfo::Direct)
740   Объявляет — FString NewValue = *NewSelection.Get();
741   Объявляет — ECollisionChannel NewEnumVal = ECC_WorldStatic;
743   Цикл — for (auto Iter = ObjectTypeComboList.CreateConstIterator(); Iter; ++Iter)
746     Если (*(Iter->Get()) == NewValue)
748       Записывает в NewEnumVal значение ObjectTypeValues[Iter.GetIndex()]
751   Вызывает ensure(ObjectTypeHandle->SetValue((uint8)NewEnumVal) == FPropertyAccess::Result::Success)
```

<a id="sym-1025996"></a>

## FBodyInstanceCustomization::GetObjectTypeComboBoxContent

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 755 · function

```
FText FBodyInstanceCustomization::GetObjectTypeComboBoxContent() const
```

AST · строки 755–764

```
757 Объявляет — FName ObjectTypeName;
758 Если (ObjectTypeHandle->GetValue(ObjectTypeName) == FPropertyAccess::Result::MultipleValues)
760   Возвращает LOCTEXT("MultipleValues", "Multiple Values")
763 Возвращает FText::FromString(*ObjectTypeComboBox.Get()->GetSelectedItem().Get())
```

<a id="sym-1025997"></a>

## FBodyInstanceCustomization::MakeCollisionProfileComboWidget

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 766 · function

```
TSharedRef<SWidget> FBodyInstanceCustomization::MakeCollisionProfileComboWidget(TSharedPtr<FString> InItem)
```

AST · строки 766–781

```
768 Объявляет — FString ProfileMessage;
770 Объявляет — FCollisionResponseTemplate ProfileData;
771 Если (CollisionProfile->GetProfileTemplate(FName(**InItem), ProfileData))
773   Записывает в ProfileMessage значение ProfileData.HelpMessage
776 Возвращает SNew(STextBlock) .Text(FText::FromString(*InItem)) .ToolTipText(FText::FromString(ProfileMessage)) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-1025998"></a>

## FBodyInstanceCustomization::OnSimulatePhysicsChanged

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 783 · function

```
void FBodyInstanceCustomization::OnSimulatePhysicsChanged()
```

Передаёт управление UpdateCollisionProfile без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 783–786

```
785 Вызывает UpdateCollisionProfile()
```

<a id="sym-1025999"></a>

## FBodyInstanceCustomization::OnCollisionProfileComboOpening

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 793 · function

```
void FBodyInstanceCustomization::OnCollisionProfileComboOpening()
```

AST · строки 793–814

```
795 Если (AreAllCollisionUsingDefault())
797   Объявляет — TSharedPtr<FString> ComboStringPtr = CollisionProfileComboList[GetDefaultIndex()];
798   Если (ComboStringPtr.IsValid())
800     Вызывает CollisionProfileComboBox->SetSelectedItem(ComboStringPtr)
801     Завершает вызов без значения
805 Объявляет — FName ProfileName;
806 Если (CollisionProfileNameHandle->GetValue(ProfileName) != FPropertyAccess::Result::MultipleValues)
808   Объявляет — TSharedPtr<FString> ComboStringPtr = GetProfileString(ProfileName);
809   Если ( ComboStringPtr.IsValid() )
811     Вызывает CollisionProfileComboBox->SetSelectedItem(ComboStringPtr)
```

<a id="sym-1026000"></a>

## FBodyInstanceCustomization::MarkAllBodiesDefaultCollision

Source/Editor/DetailCustomizations/Private/BodyInstanceCustomization.cpp, строка 816 · function

```
void FBodyInstanceCustomization::MarkAllBodiesDefaultCollision(bool bUseDefaultCollision)
```

AST · строки 816–844

```
818 Если (PrimComponents.Num() && UseDefaultCollisionHandle.IsValid())
820   Перебор — for(UPrimitiveComponent* PrimComp : PrimComponents)
822     Если (UStaticMeshComponent* SMC = Cast<UStaticMeshComponent>(PrimComp))
824       Объявляет — const bool bOldDefault = SMC->bUseDefaultCollision;
825       Объявляет — const bool bNewDefault = bUseDefaultCollision;
827       Объявляет — TSet<USceneComponent*> UpdatedInstances;
828       Вызывает FComponentEditorUtils::PropagateDefaultValueChange(SMC, UseDefaultCollisionHandle->GetProperty(), bOldDefault, bNewDefault, UpdatedInstances)
830       Записывает в SMC->bUseDefaultCollision значение bNewDefault
834 Иначе
836   Перебор — for (const FBodyInstance* BI : BodyInstances)
838     Если (UStaticMeshComponent* SMC = GetDefaultCollisionProvider(BI))
840       Записывает в SMC->bUseDefaultCollision значение bUseDefaultCollision
```

