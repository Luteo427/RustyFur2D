# Записи 1132001–1133000

[По модулям](README.md) · [Предыдущий том](symbols-1132.md) · [Следующий том](symbols-1134.md)

<a id="sym-1132001"></a>

## SAssetThumbnailEditModeTools::ResetToDefault

Source/Editor/UnrealEd/Private/SAssetThumbnailEditModeTools.h, строка 64 · prototype

```
FReply SAssetThumbnailEditModeTools::ResetToDefault()
```

[Разбор связанной реализации](symbols-1132.md#sym-1131981)

Комментарий исходника

```
Resets the primitive to default
```

<a id="sym-1132002"></a>

## SAssetThumbnailEditModeTools::GetSceneThumbnailInfo

Source/Editor/UnrealEd/Private/SAssetThumbnailEditModeTools.h, строка 67 · prototype

```
USceneThumbnailInfo * SAssetThumbnailEditModeTools::GetSceneThumbnailInfo() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131987)

Комментарий исходника

```
Helper accessors for ThumbnailInfo objects
```

<a id="sym-1132003"></a>

## SAssetThumbnailEditModeTools::GetSceneThumbnailInfoWithPrimitive

Source/Editor/UnrealEd/Private/SAssetThumbnailEditModeTools.h, строка 68 · prototype

```
USceneThumbnailInfoWithPrimitive * SAssetThumbnailEditModeTools::GetSceneThumbnailInfoWithPrimitive() const
```

[Разбор связанной реализации](symbols-1132.md#sym-1131988)

<a id="sym-1132004"></a>

## SCSVImportOptions::Construct

Source/Editor/UnrealEd/Private/SCSVImportOptions.cpp, строка 37 · function

```
void SCSVImportOptions::Construct(const FArguments & InArgs)
```

AST · строки 37–224

```
39 Записывает в WidgetWindow значение InArgs._WidgetWindow
40 Записывает в TempImportDataTable значение InArgs._TempImportDataTable
41 Записывает в bReimportingCurveTable значение InArgs._bReimportingCurveTable
44 Объявляет — TSharedPtr<ECSVImportType> DataTableTypePtr = MakeShareable(new ECSVImportType(ECSVImportType::ECSV_DataTable));
45 Вызывает ImportTypes.Add( DataTableTypePtr )
46 Объявляет — TSharedPtr<ECSVImportType> CurveTableTypePtr = MakeShareable(new ECSVImportType(ECSVImportType::ECSV_CurveTable));
47 Вызывает ImportTypes.Add(CurveTableTypePtr)
48 Вызывает ImportTypes.Add(MakeShareable(new ECSVImportType(ECSVImportType::ECSV_CurveFloat)))
49 Вызывает ImportTypes.Add(MakeShareable(new ECSVImportType(ECSVImportType::ECSV_CurveVector)))
50 Вызывает ImportTypes.Add(MakeShareable(new ECSVImportType(ECSVImportType::ECSV_CurveLinearColor)))
53 Вызывает CurveInterpModes.Add( MakeShareable( new ERichCurveInterpMode(ERichCurveInterpMode::RCIM_Constant) ) )
54 Вызывает CurveInterpModes.Add( MakeShareable( new ERichCurveInterpMode(ERichCurveInterpMode::RCIM_Linear) ) )
55 Вызывает CurveInterpModes.Add( MakeShareable( new ERichCurveInterpMode(ERichCurveInterpMode::RCIM_Cubic) ) )
58 Объявляет — FPropertyEditorModule & EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
59 Объявляет — FDetailsViewArgs DetailsViewArgs;
60 Записывает в DetailsViewArgs.bAllowSearch значение false
61 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
62 Записывает в DetailsViewArgs.bHideSelectionTip значение true
63 Записывает в PropertyView значение EditModule.CreateDetailView(DetailsViewArgs)
65 Вызывает PropertyView->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateLambda([](const FPropertyAndParent& InPropertyAndParent) { static FName ImportOptions = FName(TEXT("ImportOptions")); // Only show import options FName CategoryName = FObjectEditorUtils::GetCategoryFName(&InPropertyAndParent.Property); if (CategoryName == ImportOptions) { return true; } return false; }))
80 Записывает в RowStructCombo значение FDataTableEditorUtils::MakeRowStructureComboBox(FDataTableEditorUtils::FOnDataTableStructSelected::CreateSP(this, &SCSVImportOptions::OnStructSelected))
81 Вызывает RowStructCombo->SetVisibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &SCSVImportOptions::GetTableRowOptionVis)))
84 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush(TEXT("Brushes.Panel"))) .Padding(10) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .Padding(FMargin(3)) .Visibility( InArgs._FullPath.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible ) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("Import_CurrentFileTitle", "Current File ")) ] +SHorizontalBox::Slot() .Padding(5, 0, 0, 0) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(InArgs._FullPath) ] ] ] // Import type +SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(STextBlock) .Text( LOCTEXT("ChooseAssetType", "Import As") ) ] +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(ImportTypeCombo, SComboBox< TSharedPtr<ECSVImportType> >) .OptionsSource( &ImportTypes ) // If we are reimporting a curve table, we do not want to let the user pick a different import type .IsEnabled(!bReimportingCurveTable) .OnGenerateWidget( this, &SCSVImportOptions::MakeImportTypeItemWidget ) .OnSelectionChanged( this, &SCSVImportOptions::OnImportTypeSelected) [ SNew(STextBlock) .Text(this, &SCSVImportOptions::GetSelectedItemText) ] ] // Data row struct +SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(STextBlock) .Text( LOCTEXT("ChooseRowType", "Choose DataTable Row Type") ) .Visibility( this, &SCSVImportOptions::GetTableRowOptionVis ) ] +SVerticalBox::Slot() .AutoHeight() [ RowStructCombo.ToSharedRef() ] // Curve interpolation +SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(STextBlock) .Text( LOCTEXT("ChooseCurveType", "Choose Curve Interpolation Type") ) .Visibility( this, &SCSVImportOptions::GetCurveTypeVis ) ] +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(CurveInterpCombo, SComboBox<CurveInterpModePtr>) .OptionsSource( &CurveInterpModes ) .OnGenerateWidget( this, &SCSVImportOptions::MakeCurveTypeWidget ) .InitiallySelectedItem( CurveInterpModes[0] ) .Visibility( this, &SCSVImportOptions::GetCurveTypeVis ) [ SNew(STextBlock) .Text(this, &SCSVImportOptions::GetSelectedCurveTypeText) ] ] // Details panel + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SBox) .WidthOverride(400.0f) .Visibility(this, &SCSVImportOptions::GetDetailsPanelVis) [ PropertyView.ToSharedRef() ] ] // Apply/Apply to All/Cancel +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Right) .Padding(2) [ SNew(SPrimaryButton) .Text(LOCTEXT("Import", "Apply")) .OnClicked( this, &SCSVImportOptions::OnImport ) .IsEnabled( this, &SCSVImportOptions::CanImport ) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2) [ SNew(SButton) .Text(LOCTEXT("ImportAll", "Apply to All")) .OnClicked( this, &SCSVImportOptions::OnImportAll ) .IsEnabled( this, &SCSVImportOptions::CanImport ) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2) [ SNew(SButton) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked( this, &SCSVImportOptions::OnCancel ) ] ] ] ]
222 Вызывает ImportTypeCombo->SetSelectedItem(bReimportingCurveTable ? CurveTableTypePtr : DataTableTypePtr)
223 Вызывает PropertyView->SetObject(TempImportDataTable.Get())
```

<a id="sym-1132005"></a>

## SCSVImportOptions::Construct::__anona26fb4fb0102

Source/Editor/UnrealEd/Private/SCSVImportOptions.cpp, строка 66 · function

```
SCSVImportOptions::Construct::__anona26fb4fb0102(const FPropertyAndParent& InPropertyAndParent)
```

Лямбда AST · строки 66–78

```
65 Захват лямбды — []
67 Объявляет — static FName ImportOptions = FName(TEXT("ImportOptions"));
70 Объявляет — FName CategoryName = FObjectEditorUtils::GetCategoryFName(&InPropertyAndParent.Property);
72 Если (CategoryName == ImportOptions)
74   Возвращает true
77 Возвращает false
```

<a id="sym-1132006"></a>

## SCSVImportOptions::ShouldImport

Source/Editor/UnrealEd/Private/SCSVImportOptions.cpp, строка 227 · function

```
bool SCSVImportOptions::ShouldImport()
```

AST · строки 227–230

```
229 Возвращает ((SelectedStruct != nullptr) || GetSelectedImportType() != ECSVImportType::ECSV_DataTable) && (UserDlgResponse != ECSVImportOptionDlgResponse::Cancel)
```

<a id="sym-1132007"></a>

## SCSVImportOptions::ShouldImportAll

Source/Editor/UnrealEd/Private/SCSVImportOptions.cpp, строка 232 · function

```
bool SCSVImportOptions::ShouldImportAll()
```

Результат определяет оператор == для левого операнда UserDlgResponse и правого операнда ECSVImportOptionDlgResponse::ImportAll.

AST · строки 232–235

```
234 Возвращает UserDlgResponse == ECSVImportOptionDlgResponse::ImportAll
```

<a id="sym-1132008"></a>

## SCSVImportOptions::GetSelectedRowStruct

Source/Editor/UnrealEd/Private/SCSVImportOptions.cpp, строка 238 · function

```
UScriptStruct * SCSVImportOptions::GetSelectedRowStruct()
```

AST · строки 238–241

```
240 Возвращает SelectedStruct
```

<a id="sym-1132009"></a>

## SCSVImportOptions::GetSelectedImportType

Source/Editor/UnrealEd/Private/SCSVImportOptions.cpp, строка 244 · function

```
ECSVImportType SCSVImportOptions::GetSelectedImportType()
```

AST · строки 244–247

```
246 Возвращает SelectedImportType
```

<a id="sym-1132010"></a>

## SCSVImportOptions::GetSelectedCurveIterpMode

Source/Editor/UnrealEd/Private/SCSVImportOptions.cpp, строка 250 · function

```
ERichCurveInterpMode SCSVImportOptions::GetSelectedCurveIterpMode()
```

AST · строки 250–253

```
252 Возвращает SelectedCurveInterpMode
```

<a id="sym-1132011"></a>

## SCSVImportOptions::GetTableRowOptionVis

Source/Editor/UnrealEd/Private/SCSVImportOptions.cpp, строка 256 · function

```
EVisibility SCSVImportOptions::GetTableRowOptionVis() const
```

AST · строки 256–259

```
258 Возвращает (ImportTypeCombo.IsValid() && *ImportTypeCombo->GetSelectedItem() == ECSVImportType::ECSV_DataTable) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1132012"></a>

## SCSVImportOptions::GetCurveTypeVis

Source/Editor/UnrealEd/Private/SCSVImportOptions.cpp, строка 262 · function

```
EVisibility SCSVImportOptions::GetCurveTypeVis() const
```

AST · строки 262–265

```
264 Возвращает (ImportTypeCombo.IsValid() && *ImportTypeCombo->GetSelectedItem() == ECSVImportType::ECSV_CurveTable) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1132013"></a>

## SCSVImportOptions::GetDetailsPanelVis

Source/Editor/UnrealEd/Private/SCSVImportOptions.cpp, строка 267 · function

```
EVisibility SCSVImportOptions::GetDetailsPanelVis() const
```

AST · строки 267–270

```
269 Возвращает (ImportTypeCombo.IsValid() && *ImportTypeCombo->GetSelectedItem() == ECSVImportType::ECSV_DataTable) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1132014"></a>

## SCSVImportOptions::GetImportTypeText

Source/Editor/UnrealEd/Private/SCSVImportOptions.cpp, строка 272 · function

```
FString SCSVImportOptions::GetImportTypeText(TSharedPtr<ECSVImportType> Type) const
```

AST · строки 272–296

```
274 Объявляет — FString EnumString;
275 Если (*Type == ECSVImportType::ECSV_DataTable)
277   Записывает в EnumString значение TEXT("DataTable")
279 Иначе
279   Если (*Type == ECSVImportType::ECSV_CurveTable)
281     Записывает в EnumString значение TEXT("CurveTable")
283   Иначе
283     Если (*Type == ECSVImportType::ECSV_CurveFloat)
285       Записывает в EnumString значение TEXT("Float Curve")
287     Иначе
287       Если (*Type == ECSVImportType::ECSV_CurveVector)
289         Записывает в EnumString значение TEXT("Vector Curve")
291       Иначе
291         Если (*Type == ECSVImportType::ECSV_CurveLinearColor)
293           Записывает в EnumString значение TEXT("Linear Color Curve")
295 Возвращает EnumString
```

<a id="sym-1132015"></a>

## SCSVImportOptions::MakeImportTypeItemWidget

Source/Editor/UnrealEd/Private/SCSVImportOptions.cpp, строка 299 · function

```
TSharedRef<SWidget> SCSVImportOptions::MakeImportTypeItemWidget(TSharedPtr<ECSVImportType> Type)
```

AST · строки 299–303

```
301 Возвращает SNew(STextBlock) .Text(FText::FromString(GetImportTypeText(Type)))
```

<a id="sym-1132016"></a>

## SCSVImportOptions::OnImportTypeSelected

Source/Editor/UnrealEd/Private/SCSVImportOptions.cpp, строка 305 · function

```
void SCSVImportOptions::OnImportTypeSelected(TSharedPtr<ECSVImportType> Selection,ESelectInfo::Type SelectionType)
```

AST · строки 305–315

```
307 Если (Selection.IsValid() && *Selection == ECSVImportType::ECSV_DataTable)
309   Вызывает PropertyView->SetObject(TempImportDataTable.Get())
311 Иначе
313   Вызывает PropertyView->SetObject(nullptr)
```

<a id="sym-1132017"></a>

## SCSVImportOptions::OnStructSelected

Source/Editor/UnrealEd/Private/SCSVImportOptions.cpp, строка 317 · function

```
void SCSVImportOptions::OnStructSelected(UScriptStruct * NewStruct)
```

Выполняет присваивание SelectedStruct из NewStruct. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 317–320

```
319 Записывает в SelectedStruct значение NewStruct
```

<a id="sym-1132018"></a>

## SCSVImportOptions::GetCurveTypeText

Source/Editor/UnrealEd/Private/SCSVImportOptions.cpp, строка 322 · function

```
FString SCSVImportOptions::GetCurveTypeText(CurveInterpModePtr InterpMode) const
```

AST · строки 322–341

```
324 Объявляет — FString EnumString;
326 Выбор ветви — switch(*InterpMode)
328   Ветка ERichCurveInterpMode::RCIM_Constant
329     Записывает в EnumString значение TEXT("Constant")
330     Выходит из ближайшего цикла или switch — break;
332   Ветка ERichCurveInterpMode::RCIM_Linear
333     Записывает в EnumString значение TEXT("Linear")
334     Выходит из ближайшего цикла или switch — break;
336   Ветка ERichCurveInterpMode::RCIM_Cubic
337     Записывает в EnumString значение TEXT("Cubic")
338     Выходит из ближайшего цикла или switch — break;
340 Возвращает EnumString
```

<a id="sym-1132019"></a>

## SCSVImportOptions::MakeCurveTypeWidget

Source/Editor/UnrealEd/Private/SCSVImportOptions.cpp, строка 344 · function

```
TSharedRef<SWidget> SCSVImportOptions::MakeCurveTypeWidget(CurveInterpModePtr InterpMode)
```

AST · строки 344–348

```
346 Объявляет — FString Label = GetCurveTypeText(InterpMode);
347 Возвращает SNew(STextBlock) .Text( FText::FromString(Label) )
```

<a id="sym-1132020"></a>

## SCSVImportOptions::OnImport

Source/Editor/UnrealEd/Private/SCSVImportOptions.cpp, строка 351 · function

```
FReply SCSVImportOptions::OnImport()
```

AST · строки 351–355

```
353 Записывает в UserDlgResponse значение ECSVImportOptionDlgResponse::Import
354 Возвращает HandleImport()
```

<a id="sym-1132021"></a>

## SCSVImportOptions::CanImport

Source/Editor/UnrealEd/Private/SCSVImportOptions.cpp, строка 357 · function

```
bool SCSVImportOptions::CanImport() const
```

AST · строки 357–374

```
359 Объявляет — ECSVImportType ImportType = *ImportTypeCombo->GetSelectedItem();
361 Выбор ветви — switch (ImportType)
363   Ветка ECSVImportType::ECSV_DataTable
364     Возвращает SelectedStruct != nullptr
365   Ветка ECSVImportType::ECSV_CurveTable
366     Возвращает CurveInterpCombo->GetSelectedItem().IsValid()
367   Ветка ECSVImportType::ECSV_CurveFloat
368   Ветка ECSVImportType::ECSV_CurveVector
369   Ветка ECSVImportType::ECSV_CurveLinearColor
370     Возвращает true
373 Возвращает false
```

<a id="sym-1132022"></a>

## SCSVImportOptions::OnCancel

Source/Editor/UnrealEd/Private/SCSVImportOptions.cpp, строка 377 · function

```
FReply SCSVImportOptions::OnCancel()
```

AST · строки 377–385

```
379 Записывает в UserDlgResponse значение ECSVImportOptionDlgResponse::Cancel
380 Если (WidgetWindow.IsValid())
382   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
384 Возвращает FReply::Handled()
```

<a id="sym-1132023"></a>

## SCSVImportOptions::GetSelectedItemText

Source/Editor/UnrealEd/Private/SCSVImportOptions.cpp, строка 387 · function

```
FText SCSVImportOptions::GetSelectedItemText() const
```

AST · строки 387–394

```
389 Объявляет — TSharedPtr<ECSVImportType> SelectedType = ImportTypeCombo->GetSelectedItem();
391 Возвращает (SelectedType.IsValid()) ? FText::FromString(GetImportTypeText(SelectedType)) : FText::GetEmpty()
```

<a id="sym-1132024"></a>

## SCSVImportOptions::GetSelectedCurveTypeText

Source/Editor/UnrealEd/Private/SCSVImportOptions.cpp, строка 396 · function

```
FText SCSVImportOptions::GetSelectedCurveTypeText() const
```

AST · строки 396–402

```
398 Объявляет — CurveInterpModePtr CurveModePtr = CurveInterpCombo->GetSelectedItem();
399 Возвращает (CurveModePtr.IsValid()) ? FText::FromString(GetCurveTypeText(CurveModePtr)) : FText::GetEmpty()
```

<a id="sym-1132025"></a>

## SCSVImportOptions::HandleImport

Source/Editor/UnrealEd/Private/SCSVImportOptions.cpp, строка 404 · function

```
FReply SCSVImportOptions::HandleImport()
```

AST · строки 404–416

```
406 Записывает в SelectedImportType значение *ImportTypeCombo->GetSelectedItem()
407 Если (CurveInterpCombo->GetSelectedItem().IsValid())
409   Записывает в SelectedCurveInterpMode значение *CurveInterpCombo->GetSelectedItem()
411 Если (WidgetWindow.IsValid())
413   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
415 Возвращает FReply::Handled()
```

<a id="sym-1132026"></a>

## SCSVImportOptions::OnImportAll

Source/Editor/UnrealEd/Private/SCSVImportOptions.cpp, строка 418 · function

```
FReply SCSVImportOptions::OnImportAll()
```

AST · строки 418–422

```
420 Записывает в UserDlgResponse значение ECSVImportOptionDlgResponse::ImportAll
421 Возвращает HandleImport()
```

<a id="sym-1132027"></a>

## SClassPickerDialog::Construct

Source/Editor/UnrealEd/Private/SClassPickerDialog.cpp, строка 34 · function

```
void SClassPickerDialog::Construct(const FArguments & InArgs)
```

AST · строки 34–226

```
36 Записывает в WeakParentWindow значение InArgs._ParentWindow
37 Записывает в bAllowNone значение InArgs._Options.bShowNoneOption
39 Записывает в bPressedOk значение false
40 Записывает в ChosenClass значение NULL
42 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
44 Если (InArgs._Options.bShowClassesViewer)
46   Записывает в ClassViewer значение StaticCastSharedRef<SClassViewer>(ClassViewerModule.CreateClassViewer(InArgs._Options, FOnClassPicked::CreateSP(this, &SClassPickerDialog::OnClassPicked)))
49 Если (InArgs._Options.bShowDefaultClasses)
51   Объявляет — const TSharedPtr<IClassViewerFilter>& GlobalClassFilter = ClassViewerModule.GetGlobalClassViewerFilter();
52   Объявляет — TSharedRef<FClassViewerFilterFuncs> ClassFilterFuncs = ClassViewerModule.CreateFilterFuncs();
55   Перебор — for (const FClassPickerDefaults& DefaultObj : GUnrealEd->GetUnrealEdOptions()->GetNewAssetDefaultClasses())
58     Объявляет — UClass* AssetType = LoadClass<UObject>(NULL, *DefaultObj.AssetClass, NULL, LOAD_None, NULL);
60     Если (!InArgs._AssetType->IsChildOf(AssetType))
62       Переходит к следующей итерации — continue;
65     Если (InArgs._Options.bEditorClassesOnly && !IsEditorOnlyObject(AssetType))
68       Переходит к следующей итерации — continue;
73     Объявляет — UClass* Class = LoadClass<UObject>(NULL, *DefaultObj.ClassName, NULL, LOAD_None, NULL);
75     Если (Class && GlobalClassFilter && !GlobalClassFilter->IsClassAllowed(InArgs._Options, Class, ClassFilterFuncs))
77       Переходит к следующей итерации — continue;
81     Вызывает AssetDefaultClasses.Add(MakeShareable(new FClassPickerDefaults(DefaultObj)))
84   Перебор — for (UClass* CommonClass : InArgs._Options.ExtraPickerCommonClasses)
86     Если (GlobalClassFilter && !GlobalClassFilter->IsClassAllowed(InArgs._Options, CommonClass, ClassFilterFuncs))
88       Переходит к следующей итерации — continue;
91     Объявляет — TSharedPtr<FClassPickerDefaults> PickerDefault = MakeShareable(new FClassPickerDefaults());
92     Записывает в PickerDefault->AssetClass значение InArgs._AssetType->GetPathName()
93     Записывает в PickerDefault->ClassName значение CommonClass->GetPathName()
95     Вызывает AssetDefaultClasses.Add(PickerDefault)
99 Объявляет — const bool bHasDefaultClasses = AssetDefaultClasses.Num() > 0;
101 Объявляет — TSharedPtr<SListView<TSharedPtr<FClassPickerDefaults>>> DefaultClassViewer;
102 Если (bHasDefaultClasses)
104   Вызывает SAssignNew(DefaultClassViewer, SListView < TSharedPtr<FClassPickerDefaults> >) .SelectionMode(ESelectionMode::None) .ListItemsSource(&AssetDefaultClasses) .OnGenerateRow(this, &SClassPickerDialog::GenerateListRow)
110 Объявляет — bool bExpandDefaultClassPicker = true;
111 Объявляет — bool bExpandCustomClassPicker = !bHasDefaultClasses;
112 Если (bHasDefaultClasses && ClassViewer)
114   Вызывает GConfig->GetBool(TEXT("/Script/UnrealEd.UnrealEdOptions"), TEXT("bExpandClassPickerDefaultClassList"), bExpandDefaultClassPicker, GEditorIni)
115   Вызывает GConfig->GetBool(TEXT("/Script/UnrealEd.UnrealEdOptions"), TEXT("bExpandCustomClassPickerClassList"), bExpandCustomClassPicker, GEditorIni)
118 Вызывает ensureMsgf(ClassViewer || DefaultClassViewer, TEXT("Either ClassViewer or DefaultClassViewer should be used."))
120 Объявляет — TSharedRef<SVerticalBox> Container = SNew(SVerticalBox);
122 Если (DefaultClassViewer)
124   Операция — Container->AddSlot() .AutoHeight() [ SNew(SExpandableArea) .BorderImage(FStyleDefaults::GetNoBrush()) .BodyBorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .HeaderPadding(FMargin(5.0f, 3.0f)) .AllowAnimatedTransition(false) .InitiallyCollapsed(!bExpandDefaultClassPicker) .OnAreaExpansionChanged(this, &SClassPickerDialog::OnDefaultAreaExpansionChanged) .HeaderContent() [ SNew(STextBlock) .Text(NSLOCTEXT("SClassPickerDialog", "CommonClassesAreaTitle", "Common")) .TextStyle(FAppStyle::Get(), "ButtonText") .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) .TransformPolicy(ETextTransformPolicy::ToUpper) ] .BodyContent() [ DefaultClassViewer.ToSharedRef() ] ]
149 Если (ClassViewer)
151   Объявляет — FMargin Padding = DefaultClassViewer ? FMargin(0.0f, 10.0f, 0.0f, 0.0f) : FMargin();
152   Операция — Container->AddSlot() .AutoHeight() .Padding(Padding) [ SNew(SExpandableArea) .BorderImage(FStyleDefaults::GetNoBrush()) .BodyBorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .HeaderPadding(FMargin(5.0f, 3.0f)) .AllowAnimatedTransition(false) .MaxHeight(320.f) .InitiallyCollapsed(!bExpandCustomClassPicker) .OnAreaExpansionChanged(this, &SClassPickerDialog::OnCustomAreaExpansionChanged) .HeaderContent() [ SNew(STextBlock) .Text(NSLOCTEXT("SClassPickerDialog", "AllClassesAreaTitle", "All Classes")) .TextStyle(FAppStyle::Get(), "ButtonText") .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) .TransformPolicy(ETextTransformPolicy::ToUpper) ] .BodyContent() [ ClassViewer.ToSharedRef() ] ]
179 Операция — Container->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(8.f) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) +SUniformGridPanel::Slot(0,0) [ SNew(SPrimaryButton) .Text(NSLOCTEXT("SClassPickerDialog", "ClassPickerSelectButton", "Select")) .Visibility( this, &SClassPickerDialog::GetSelectButtonVisibility ) .OnClicked(this, &SClassPickerDialog::OnClassPickerConfirmed) ] +SUniformGridPanel::Slot(1,0) [ SNew(SButton) .Text(NSLOCTEXT("SClassPickerDialog", "ClassPickerCancelButton", "Cancel")) .HAlign(HAlign_Center) .OnClicked(this, &SClassPickerDialog::OnClassPickerCanceled) ] ]
202 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Brushes.Panel")) [ SNew(SBox) .WidthOverride(610.0f) [ Container ] ] ]
215 Если (WeakParentWindow.IsValid())
217   Если (bExpandCustomClassPicker && ClassViewer)
219     Вызывает WeakParentWindow.Pin().Get()->SetWidgetToFocusOnActivate(ClassViewer)
221   Иначе
221     Если (DefaultClassViewer)
223       Вызывает WeakParentWindow.Pin().Get()->SetWidgetToFocusOnActivate(DefaultClassViewer)
```

<a id="sym-1132028"></a>

## SClassPickerDialog::PickClass

Source/Editor/UnrealEd/Private/SClassPickerDialog.cpp, строка 228 · function

```
bool SClassPickerDialog::PickClass(const FText & TitleText,const FClassViewerInitializationOptions & ClassViewerOptions,UClass * & OutChosenClass,UClass * AssetType)
```

AST · строки 228–258

```
231 Объявляет — TSharedRef<SWindow> PickerWindow = SNew(SWindow) .Title(TitleText) .SizingRule( ESizingRule::Autosized ) .ClientSize( FVector2D( 0.f, 300.f )) .SupportsMaximize(false) .SupportsMinimize(false);
238 Объявляет — TSharedRef<SClassPickerDialog> ClassPickerDialog = SNew(SClassPickerDialog) .ParentWindow(PickerWindow) .Options(ClassViewerOptions) .AssetType(AssetType);
243 Вызывает PickerWindow->SetContent(ClassPickerDialog)
245 Вызывает GEditor->EditorAddModalWindow(PickerWindow)
247 Если (ClassPickerDialog->bPressedOk)
249   Записывает в OutChosenClass значение ClassPickerDialog->ChosenClass
250   Возвращает true
252 Иначе
255   Записывает в OutChosenClass значение NULL
256   Возвращает false
```

<a id="sym-1132029"></a>

## SClassPickerDialog::OnClassPicked

Source/Editor/UnrealEd/Private/SClassPickerDialog.cpp, строка 260 · function

```
void SClassPickerDialog::OnClassPicked(UClass * InChosenClass)
```

Выполняет присваивание ChosenClass из InChosenClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 260–263

```
262 Записывает в ChosenClass значение InChosenClass
```

<a id="sym-1132030"></a>

## SClassPickerDialog::GenerateListRow

Source/Editor/UnrealEd/Private/SClassPickerDialog.cpp, строка 265 · function

```
TSharedRef<ITableRow> SClassPickerDialog::GenerateListRow(TSharedPtr<FClassPickerDefaults> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 265–332

```
267 Объявляет — FClassPickerDefaults* Obj = InItem.Get();
268 Объявляет — UClass* ItemClass = LoadClass<UObject>(NULL, *Obj->ClassName, NULL, LOAD_None, NULL);
269 Объявляет — const FSlateBrush* ItemBrush = FSlateIconFinder::FindIconBrushForClass(ItemClass);
271 Объявляет — TSharedRef<SWidget> DocumentationWidget = FEditorClassUtils::GetDocumentationLinkWidget(ItemClass);
273 Возвращает SNew(STableRow< TSharedPtr<FClassPickerDefaults> >, OwnerTable) [ SNew(SVerticalBox) +SVerticalBox::Slot() .MaxHeight(30.0f) .Padding(10.0f, 6.0f, 0.0f, 4.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(0.34f) [ SNew(SButton) .OnClicked(this, &SClassPickerDialog::OnDefaultClassPicked, ItemClass) .ToolTipText(Obj->GetName()) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(ItemBrush) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(STextBlock) .Text(Obj->GetName()) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ] ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(10.0f, 0.0f, 4.0f, 0.0f) .FillWidth(0.59f) [ SNew(STextBlock) .Text(Obj->GetDescription()) .ToolTipText(Obj->GetDescription()) .AutoWrapText(true) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .FillWidth(0.07f) [ SNew(SBox) [ DocumentationWidget ] ] ] ]
```

<a id="sym-1132031"></a>

## SClassPickerDialog::OnDefaultClassPicked

Source/Editor/UnrealEd/Private/SClassPickerDialog.cpp, строка 334 · function

```
FReply SClassPickerDialog::OnDefaultClassPicked(UClass * InChosenClass)
```

AST · строки 334–343

```
336 Записывает в ChosenClass значение InChosenClass
337 Записывает в bPressedOk значение true
338 Если (WeakParentWindow.IsValid())
340   Вызывает WeakParentWindow.Pin()->RequestDestroyWindow()
342 Возвращает FReply::Handled()
```

<a id="sym-1132032"></a>

## SClassPickerDialog::OnClassPickerConfirmed

Source/Editor/UnrealEd/Private/SClassPickerDialog.cpp, строка 345 · function

```
FReply SClassPickerDialog::OnClassPickerConfirmed()
```

AST · строки 345–361

```
347 Если (!bAllowNone && ChosenClass == NULL)
349   Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("EditorFactories", "MustChooseClassWarning", "You must choose a class."))
351 Иначе
353   Записывает в bPressedOk значение true
355   Если (WeakParentWindow.IsValid())
357     Вызывает WeakParentWindow.Pin()->RequestDestroyWindow()
360 Возвращает FReply::Handled()
```

<a id="sym-1132033"></a>

## SClassPickerDialog::OnClassPickerCanceled

Source/Editor/UnrealEd/Private/SClassPickerDialog.cpp, строка 363 · function

```
FReply SClassPickerDialog::OnClassPickerCanceled()
```

AST · строки 363–370

```
365 Если (WeakParentWindow.IsValid())
367   Вызывает WeakParentWindow.Pin()->RequestDestroyWindow()
369 Возвращает FReply::Handled()
```

<a id="sym-1132034"></a>

## SClassPickerDialog::OnDefaultAreaExpansionChanged

Source/Editor/UnrealEd/Private/SClassPickerDialog.cpp, строка 372 · function

```
void SClassPickerDialog::OnDefaultAreaExpansionChanged(bool bExpanded)
```

AST · строки 372–383

```
374 Если (bExpanded && WeakParentWindow.IsValid() && ClassViewer)
376   Вызывает WeakParentWindow.Pin().Get()->SetWidgetToFocusOnActivate(ClassViewer)
379 Если (AssetDefaultClasses.Num() > 0)
381   Вызывает GConfig->SetBool(TEXT("/Script/UnrealEd.UnrealEdOptions"), TEXT("bExpandClassPickerDefaultClassList"), bExpanded, GEditorIni)
```

<a id="sym-1132035"></a>

## SClassPickerDialog::OnCustomAreaExpansionChanged

Source/Editor/UnrealEd/Private/SClassPickerDialog.cpp, строка 385 · function

```
void SClassPickerDialog::OnCustomAreaExpansionChanged(bool bExpanded)
```

AST · строки 385–397

```
387 Вызывает check(ClassViewer)
388 Если (bExpanded && WeakParentWindow.IsValid())
390   Вызывает WeakParentWindow.Pin().Get()->SetWidgetToFocusOnActivate(ClassViewer)
393 Если (AssetDefaultClasses.Num() > 0)
395   Вызывает GConfig->SetBool(TEXT("/Script/UnrealEd.UnrealEdOptions"), TEXT("bExpandCustomClassPickerClassList"), bExpanded, GEditorIni)
```

<a id="sym-1132036"></a>

## SClassPickerDialog::GetSelectButtonVisibility

Source/Editor/UnrealEd/Private/SClassPickerDialog.cpp, строка 399 · function

```
EVisibility SClassPickerDialog::GetSelectButtonVisibility() const
```

AST · строки 399–407

```
401 Объявляет — EVisibility ButtonVisibility = EVisibility::Hidden;
402 Если (bAllowNone || ChosenClass != nullptr )
404   Записывает в ButtonVisibility значение EVisibility::Visible
406 Возвращает ButtonVisibility
```

<a id="sym-1132037"></a>

## SClassPickerDialog::OnKeyDown

Source/Editor/UnrealEd/Private/SClassPickerDialog.cpp, строка 410 · function

```
FReply SClassPickerDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 410–430

```
412 Если (ClassViewer)
414   Вызывает WeakParentWindow.Pin().Get()->SetWidgetToFocusOnActivate(ClassViewer)
417 Если (InKeyEvent.GetKey() == EKeys::Escape)
419   Возвращает OnClassPickerCanceled()
421 Иначе
421   Если (InKeyEvent.GetKey() == EKeys::Enter)
423     Вызывает OnClassPickerConfirmed()
425   Иначе
425     Если (ClassViewer)
427       Возвращает ClassViewer->OnKeyDown(MyGeometry, InKeyEvent)
429 Возвращает FReply::Handled()
```

<a id="sym-1132038"></a>

## FColorGradientEditorGeometrySolver::FColorGradientEditorGeometrySolver

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 34 · function

```
FColorGradientEditorGeometrySolver::FColorGradientEditorGeometrySolver(const bool bInWithAlphaChannel)
```

AST · строки 34–36

```
35 Инициализирует — : bWithAlphaChannel(bInWithAlphaChannel)
36 Пустое тело функции.
```

<a id="sym-1132039"></a>

## FColorGradientEditorGeometrySolver::GetColorMarkAreaPaintGeometry

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 52 · function

```
FGeometry FColorGradientEditorGeometrySolver::GetColorMarkAreaPaintGeometry(const FGeometry & WidgetGeometry)
```

AST · строки 52–59

```
54 Объявляет — const float ClampedHandleWidth = FMath::Max(WidgetGeometry.GetLocalSize().X - HandleWidth, 0.f);
56 Возвращает WidgetGeometry.MakeChild( FVector2D(ClampedHandleWidth, HandleHeight), FSlateLayoutTransform(FVector2D(HandleWidth / 2, 0)))
```

<a id="sym-1132040"></a>

## FColorGradientEditorGeometrySolver::GetColorMarkAreaMouseGeometry

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 61 · function

```
FGeometry FColorGradientEditorGeometrySolver::GetColorMarkAreaMouseGeometry(const FGeometry & WidgetGeometry)
```

AST · строки 61–66

```
63 Возвращает WidgetGeometry.MakeChild( FVector2D(WidgetGeometry.GetLocalSize().X, HandleHeight), FSlateLayoutTransform())
```

<a id="sym-1132041"></a>

## FColorGradientEditorGeometrySolver::GetAlphaMarkAreaPaintGeometry

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 68 · function

```
TOptional<FGeometry> FColorGradientEditorGeometrySolver::GetAlphaMarkAreaPaintGeometry(const FGeometry & WidgetGeometry)
```

AST · строки 68–78

```
70 Если (bWithAlphaChannel)
72   Возвращает WidgetGeometry.MakeChild( FVector2D(WidgetGeometry.GetLocalSize().X - HandleWidth, HandleHeight), FSlateLayoutTransform(FVector2D(HandleWidth / 2, WidgetGeometry.GetLocalSize().Y - HandleHeight)))
77 Возвращает TOptional<FGeometry>()
```

<a id="sym-1132042"></a>

## FColorGradientEditorGeometrySolver::GetAlphaMarkAreaMouseGeometry

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 80 · function

```
TOptional<FGeometry> FColorGradientEditorGeometrySolver::GetAlphaMarkAreaMouseGeometry(const FGeometry & WidgetGeometry)
```

AST · строки 80–90

```
82 Если (bWithAlphaChannel)
84   Возвращает WidgetGeometry.MakeChild( FVector2D(WidgetGeometry.GetLocalSize().X, HandleHeight), FSlateLayoutTransform(FVector2D(0.0f, WidgetGeometry.GetLocalSize().Y - HandleHeight)))
89 Возвращает TOptional<FGeometry>()
```

<a id="sym-1132043"></a>

## FColorGradientEditorGeometrySolver::GetGradientAreaPaintGeometry

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 92 · function

```
FGeometry FColorGradientEditorGeometrySolver::GetGradientAreaPaintGeometry(const FGeometry & WidgetGeometry,const bool bHideStops)
```

AST · строки 92–104

```
94 Объявляет — const float HandleWith = bHideStops ? 0.f : HandleWidth;
95 Объявляет — const float GradientWidth = WidgetGeometry.GetLocalSize().X - HandleWith;
97 Объявляет — const float HandlesHeight = bHideStops ? 0.f : bWithAlphaChannel ? 2.f * HandleHeight : HandleHeight;
98 Объявляет — const float GradientHeight = WidgetGeometry.GetLocalSize().Y - HandlesHeight;
100 Возвращает WidgetGeometry.MakeChild( FVector2D(GradientWidth, GradientHeight), bHideStops ? FSlateLayoutTransform() : FSlateLayoutTransform(FVector2D(HandleWidth / 2, HandleHeight)) )
```

<a id="sym-1132044"></a>

## FColorGradientEditorGeometrySolver::GetTimeScaleForWidgetGeometry

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 106 · function

```
FTrackScaleInfo FColorGradientEditorGeometrySolver::GetTimeScaleForWidgetGeometry(const FGeometry & WidgetGeometry,const float ViewMinInput,const float ViewMaxInput,const bool bHideStops)
```

AST · строки 106–109

```
108 Возвращает FTrackScaleInfo(ViewMinInput, ViewMaxInput, 0.0f, 1.0f, GetGradientAreaPaintGeometry(WidgetGeometry, bHideStops).GetLocalSize())
```

<a id="sym-1132045"></a>

## FColorGradientEditorGeometrySolver::GetTimeScaleForAreaPaintGeomtry

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 111 · function

```
FTrackScaleInfo FColorGradientEditorGeometrySolver::GetTimeScaleForAreaPaintGeomtry(const FGeometry & AreaGeometry,float ViewMinInput,float ViewMaxInput)
```

AST · строки 111–114

```
113 Возвращает FTrackScaleInfo(ViewMinInput, ViewMaxInput, 0.0f, 1.0f, AreaGeometry.GetLocalSize())
```

<a id="sym-1132046"></a>

## FColorGradientEditorGeometrySolver::GetTimeForAbsolutePosition

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 116 · function

```
float FColorGradientEditorGeometrySolver::GetTimeForAbsolutePosition(const FGeometry & WidgetGeometry,const float ViewMinInput,const float ViewMaxInput,bool bHideStops,const FVector2D & AbsolutePosition)
```

AST · строки 116–121

```
118 Объявляет — FGeometry GradientAreaPaintGeometry = GetGradientAreaPaintGeometry(WidgetGeometry, bHideStops);
119 Объявляет — FTrackScaleInfo TimeScaleInfo = FTrackScaleInfo(ViewMinInput, ViewMaxInput, 0.0f, 1.0f, GradientAreaPaintGeometry.GetLocalSize());
120 Возвращает TimeScaleInfo.LocalXToInput(GradientAreaPaintGeometry.AbsoluteToLocal(AbsolutePosition).X)
```

<a id="sym-1132047"></a>

## FGradientStopMark::FGradientStopMark

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 127 · function

```
FGradientStopMark::FGradientStopMark()
```

AST · строки 127–128

```
128 Пустое тело функции.
```

<a id="sym-1132048"></a>

## FGradientStopMark::FGradientStopMark

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 130 · function

```
FGradientStopMark::FGradientStopMark(float InTime,FKeyHandle InRedKeyHandle,FKeyHandle InGreenKeyHandle,FKeyHandle InBlueKeyHandle,FKeyHandle InAlphaKeyHandle)
```

AST · строки 130–136

```
131 Инициализирует — : Time( InTime ) , RedKeyHandle( InRedKeyHandle ) , GreenKeyHandle( InGreenKeyHandle ) , BlueKeyHandle( InBlueKeyHandle ) , AlphaKeyHandle( InAlphaKeyHandle )
136 Пустое тело функции.
```

<a id="sym-1132049"></a>

## FGradientStopMark::operator ==

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 138 · function

```
bool FGradientStopMark::operator ==(const FGradientStopMark & Other) const
```

AST · строки 138–143

```
140 Возвращает Time == Other.Time && ( (RedKeyHandle == Other.RedKeyHandle && GreenKeyHandle == Other.GreenKeyHandle && BlueKeyHandle == Other.BlueKeyHandle ) || ( AlphaKeyHandle == Other.AlphaKeyHandle ) )
```

<a id="sym-1132050"></a>

## FGradientStopMark::IsValid

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 145 · function

```
bool FGradientStopMark::IsValid(FCurveOwnerInterface & CurveOwner)
```

AST · строки 145–150

```
147 Объявляет — TArray<FRichCurveEditInfo> Curves = CurveOwner.GetCurves();
149 Возвращает IsValidColorMark( Curves ) || IsValidAlphaMark( Curves )
```

<a id="sym-1132051"></a>

## FGradientStopMark::IsValidAlphaMark

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 152 · function

```
bool FGradientStopMark::IsValidAlphaMark(const TArray<FRichCurveEditInfo> & Curves) const
```

AST · строки 152–157

```
154 Объявляет — const FRealCurve* AlphaCurve = Curves[3].CurveToEdit;
156 Возвращает AlphaCurve->IsKeyHandleValid( AlphaKeyHandle ) && AlphaCurve->GetKeyTime( AlphaKeyHandle ) == Time
```

<a id="sym-1132052"></a>

## FGradientStopMark::IsValidColorMark

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 159 · function

```
bool FGradientStopMark::IsValidColorMark(const TArray<FRichCurveEditInfo> & Curves) const
```

AST · строки 159–169

```
161 Объявляет — const FRealCurve* RedCurve = Curves[0].CurveToEdit;
162 Объявляет — const FRealCurve* GreenCurve = Curves[1].CurveToEdit;
163 Объявляет — const FRealCurve* BlueCurve = Curves[2].CurveToEdit;
165 Возвращает RedCurve->IsKeyHandleValid( RedKeyHandle ) && RedCurve->GetKeyTime( RedKeyHandle ) == Time && GreenCurve->IsKeyHandleValid( GreenKeyHandle ) && GreenCurve->GetKeyTime( GreenKeyHandle ) == Time && BlueCurve->IsKeyHandleValid( BlueKeyHandle ) && BlueCurve->GetKeyTime( BlueKeyHandle ) == Time
```

<a id="sym-1132053"></a>

## FGradientStopMark::GetColor

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 171 · function

```
FLinearColor FGradientStopMark::GetColor(FCurveOwnerInterface & CurveOwner) const
```

Возвращает результат CurveOwner.GetLinearColorValue с аргументами Time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает CurveOwner.GetLinearColorValue(Time)
```

<a id="sym-1132054"></a>

## FGradientStopMark::GetTime

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 176 · function

```
float FGradientStopMark::GetTime(FCurveOwnerInterface & CurveOwner) const
```

AST · строки 176–179

```
178 Возвращает Time
```

<a id="sym-1132055"></a>

## FGradientStopMark::SetColor

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 181 · function

```
void FGradientStopMark::SetColor(const FLinearColor & InColor,FCurveOwnerInterface & CurveOwner)
```

AST · строки 181–202

```
183 Объявляет — TArray<FRichCurveEditInfo> Curves = CurveOwner.GetCurves();
186 Если ( IsValidColorMark(Curves) )
188   Объявляет — FRealCurve* RedCurve = Curves[0].CurveToEdit;
189   Объявляет — FRealCurve* GreenCurve = Curves[1].CurveToEdit;
190   Объявляет — FRealCurve* BlueCurve = Curves[2].CurveToEdit;
192   Вызывает RedCurve->SetKeyValue( RedKeyHandle, InColor.R )
193   Вызывает GreenCurve->SetKeyValue( GreenKeyHandle, InColor.G )
194   Вызывает BlueCurve->SetKeyValue( BlueKeyHandle, InColor.B )
196 Иначе
196   Если ( IsValidAlphaMark(Curves) )
198     Объявляет — FRealCurve* AlphaCurve = Curves[3].CurveToEdit;
200     Вызывает AlphaCurve->SetKeyValue( AlphaKeyHandle, InColor.A )
```

<a id="sym-1132056"></a>

## FGradientStopMark::SetTime

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 204 · function

```
void FGradientStopMark::SetTime(float NewTime,FCurveOwnerInterface & CurveOwner)
```

AST · строки 204–227

```
206 Объявляет — TArray<FRichCurveEditInfo> Curves = CurveOwner.GetCurves();
209 Если ( IsValidColorMark(Curves) )
211   Объявляет — FRealCurve* RedCurve = Curves[0].CurveToEdit;
212   Объявляет — FRealCurve* GreenCurve = Curves[1].CurveToEdit;
213   Объявляет — FRealCurve* BlueCurve = Curves[2].CurveToEdit;
215   Вызывает RedCurve->SetKeyTime( RedKeyHandle, NewTime )
216   Вызывает GreenCurve->SetKeyTime( GreenKeyHandle, NewTime )
217   Вызывает BlueCurve->SetKeyTime( BlueKeyHandle, NewTime )
219 Иначе
219   Если ( IsValidAlphaMark(Curves) )
221     Объявляет — FRealCurve* AlphaCurve = Curves[3].CurveToEdit;
223     Вызывает AlphaCurve->SetKeyTime( AlphaKeyHandle, NewTime )
226 Записывает в Time значение NewTime
```

<a id="sym-1132057"></a>

## SColorGradientEditor::SColorGradientEditor

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 229 · function

```
SColorGradientEditor::SColorGradientEditor()
```

AST · строки 229–231

```
230 Инициализирует — : DesiredSizeOverride(*this)
231 Пустое тело функции.
```

<a id="sym-1132058"></a>

## SColorGradientEditor::ShouldHideStops

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 233 · function

```
bool SColorGradientEditor::ShouldHideStops() const
```

AST · строки 233–236

```
235 Возвращает (bRequestHideStops.Get() && !IsEditingEnabled.Get())
```

<a id="sym-1132059"></a>

## SColorGradientEditor::Construct

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 238 · function

```
void SColorGradientEditor::Construct(const FArguments & InArgs)
```

AST · строки 238–254

```
240 Записывает в IsEditingEnabled значение InArgs._IsEditingEnabled
241 Записывает в CurveOwner значение NULL
242 Записывает в ViewMinInput значение InArgs._ViewMinInput
243 Записывает в ViewMaxInput значение InArgs._ViewMaxInput
244 Записывает в bClampStopsToViewRange значение InArgs._ClampStopsToViewRange
245 Записывает в bDraggingAlphaValue значение false
246 Записывает в bDrawColorAndAlphaSeparate значение InArgs._WithAlphaChannel && InArgs._DrawColorAndAlphaSeparate
247 Записывает в bDraggingStop значение false
248 Записывает в DistanceDragged значение 0.0f
249 Записывает в ContextMenuPosition значение FVector2D::ZeroVector
250 Вызывает DesiredSizeOverride.Assign(*this, InArgs._DesiredSizeOverride)
251 Записывает в bRequestHideStops значение InArgs._HideStops
253 Записывает в GeometrySolver значение MakePimpl<FColorGradientEditorGeometrySolver>(InArgs._WithAlphaChannel)
```

<a id="sym-1132060"></a>

## SColorGradientEditor::OnPaint

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 256 · function

```
int32 SColorGradientEditor::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 256–490

```
258 Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
260 Если ( CurveOwner )
262   Объявляет — const bool bHideStops = ShouldHideStops();
265   Объявляет — const FGeometry ColorMarkAreaGeometry = GeometrySolver->GetColorMarkAreaPaintGeometry( AllottedGeometry );
266   Объявляет — const FGeometry GradientAreaGeometry = GeometrySolver->GetGradientAreaPaintGeometry(AllottedGeometry, bHideStops);
267   Объявляет — const TOptional<FGeometry> AlphaMarkAreaGeometry = GeometrySolver->GetAlphaMarkAreaPaintGeometry( AllottedGeometry );
269   Объявляет — bool bEnabled = ShouldBeEnabled( bParentEnabled );
270   Объявляет — ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
273   Объявляет — constexpr bool bWithHideStops = false;
274   Объявляет — const FTrackScaleInfo ScaleInfo = GeometrySolver->GetTimeScaleForWidgetGeometry(AllottedGeometry, ViewMinInput.Get(), ViewMaxInput.Get(), bWithHideStops);
277   Объявляет — int32 Start = 0;
278   Объявляет — int32 Finish = FMath::TruncToInt( GradientAreaGeometry.GetLocalSize().X );
280   Объявляет — TArray<FSlateGradientStop> ColorStops;
281   Объявляет — TArray<FSlateGradientStop> AlphaStops;
284   Объявляет — const bool bHasAnyAlphaKeys = CurveOwner->HasAnyAlphaKeys();
287   Объявляет — bool bHasTransparency = false;
288   Объявляет — static const FSlateBrush* WhiteBrush = FAppStyle::GetBrush("WhiteBrush");
290   Если (bColorAreaHovered)
293     Вызывает FSlateDrawElement::MakeBox ( OutDrawElements, LayerId, ColorMarkAreaGeometry.ToPaintGeometry(), WhiteBrush, DrawEffects, FLinearColor(.5f, .5f, .5f, .15f) )
302     Операция — ++LayerId
304   Иначе
304     Если (AlphaMarkAreaGeometry.IsSet() && bAlphaAreaHovered)
307       Вызывает FSlateDrawElement::MakeBox ( OutDrawElements, LayerId, AlphaMarkAreaGeometry.GetValue().ToPaintGeometry(), WhiteBrush, DrawEffects, FLinearColor(.5f, .5f, .5f, .15f) )
316       Операция — ++LayerId
320   Цикл — for (int32 CurrentStep = Start; CurrentStep < Finish; CurrentStep += 2)
323     Объявляет — const float Time = ScaleInfo.LocalXToInput(CurrentStep);
326     Объявляет — FLinearColor Color = CurveOwner->GetLinearColorValue(Time);
327     Если (!bHasAnyAlphaKeys)
330       Записывает в Color.A значение 1.0f
331       Записывает в bHasTransparency значение false
333     Иначе
335       Обновляет bHasTransparency операцией |= с (Color.A < 1.0f)
338     Если (bDrawColorAndAlphaSeparate)
340       Вызывает ColorStops.Emplace(FVector2D(CurrentStep, 0.0f), FLinearColor(Color.R, Color.G, Color.B))
341       Вызывает AlphaStops.Emplace(FVector2D(CurrentStep, 0.0f), FLinearColor(Color.A, Color.A, Color.A))
343     Иначе
345       Вызывает ColorStops.Emplace(FVector2D(CurrentStep, 0.0f), Color)
349   Если (ColorStops.Num() > 0)
352     Если (bDrawColorAndAlphaSeparate)
354       Объявляет — const FVector2D GradientLocalSize = GradientAreaGeometry.GetLocalSize();
355       Объявляет — const FGeometry ColorGradientAreaGeometry = GradientAreaGeometry.MakeChild(FVector2D(GradientLocalSize.X, GradientLocalSize.Y * 0.70f), FSlateLayoutTransform(FVector2D(0.0f, 0.0f)));
356       Объявляет — const FGeometry AlphaGradientAreaGeometry = GradientAreaGeometry.MakeChild(FVector2D(GradientLocalSize.X, GradientLocalSize.Y * 0.30f), FSlateLayoutTransform(FVector2D(0.0f, GradientLocalSize.Y * 0.70f)));
358       Вызывает FSlateDrawElement::MakeGradient ( OutDrawElements, LayerId, ColorGradientAreaGeometry.ToPaintGeometry(), ColorStops, Orient_Vertical, DrawEffects )
367       Вызывает FSlateDrawElement::MakeGradient ( OutDrawElements, LayerId, AlphaGradientAreaGeometry.ToPaintGeometry(), AlphaStops, Orient_Vertical, DrawEffects )
377     Иначе
379       Если (bHasTransparency)
382         Вызывает FSlateDrawElement::MakeBox ( OutDrawElements, LayerId, GradientAreaGeometry.ToPaintGeometry(), FAppStyle::GetBrush("Checkerboard"), DrawEffects )
392       Вызывает FSlateDrawElement::MakeGradient ( OutDrawElements, LayerId, GradientAreaGeometry.ToPaintGeometry(), ColorStops, Orient_Vertical, DrawEffects )
404   Если (!bHideStops)
407     Объявляет — TArray<FGradientStopMark> ColorMarks;
408     Объявляет — TArray<FGradientStopMark> AlphaMarks;
409     Вызывает GetGradientStopMarks(ColorMarks, AlphaMarks)
412     Цикл — for (int32 ColorIndex = 0; ColorIndex < ColorMarks.Num(); ++ColorIndex)
414       Объявляет — const FGradientStopMark& Mark = ColorMarks[ColorIndex];
416       Объявляет — float XVal = ScaleInfo.InputToLocalX(Mark.Time);
419       Если (XVal >= 0 && XVal <= ColorMarkAreaGeometry.GetLocalSize().X)
421         Объявляет — FLinearColor Color = CurveOwner->GetLinearColorValue(Mark.Time);
422         Записывает в Color.A значение 1.0f
423         Вызывает DrawGradientStopMark(Mark, ColorMarkAreaGeometry, XVal, Color, OutDrawElements, LayerId, MyCullingRect, DrawEffects, true, InWidgetStyle)
427     Если (AlphaMarkAreaGeometry.IsSet())
430       Цикл — for (int32 ColorIndex = 0; ColorIndex < AlphaMarks.Num(); ++ColorIndex)
432         Объявляет — const FGradientStopMark& Mark = AlphaMarks[ColorIndex];
434         Объявляет — float XVal = ScaleInfo.InputToLocalX(Mark.Time);
437         Если (XVal >= 0 && XVal <= AlphaMarkAreaGeometry.GetValue().GetLocalSize().X)
439           Объявляет — float Alpha = CurveOwner->GetLinearColorValue(Mark.Time).A;
440           Вызывает DrawGradientStopMark(Mark, AlphaMarkAreaGeometry.GetValue(), XVal, FLinearColor(Alpha, Alpha, Alpha, 1.0f), OutDrawElements, LayerId, MyCullingRect, DrawEffects, false, InWidgetStyle)
446     Если (ColorMarks.Num() == 0 && AlphaMarks.Num() == 0 && IsEditingEnabled.Get() == true)
448       Объявляет — static FString GradientColorMessage(LOCTEXT("ClickToAddColorStop", "Click in this area add color stops").ToString());
449       Объявляет — static FString GradientAlphaMessage(LOCTEXT("ClickToAddAlphaStop", "Click in this area add opacity stops").ToString());
453       Объявляет — FVector2D StringSize = FontMeasureService->Measure(GradientColorMessage, FCoreStyle::GetDefaultFontStyle("Regular", 8));
454       Объявляет — FPaintGeometry PaintGeom = ColorMarkAreaGeometry.ToPaintGeometry(FSlateLayoutTransform(FVector2D((ColorMarkAreaGeometry.GetLocalSize().X - StringSize.X) * 0.5f, 1.0f)));
456       Вызывает FSlateDrawElement::MakeText ( OutDrawElements, LayerId, PaintGeom, GradientColorMessage, FCoreStyle::GetDefaultFontStyle("Regular", 8), DrawEffects, FLinearColor(.5f, .5f, .5f, .85f) )
469       Если (AlphaMarkAreaGeometry.IsSet())
471         Объявляет — FVector2D StringSize = FontMeasureService->Measure(GradientAlphaMessage, FCoreStyle::GetDefaultFontStyle("Regular", 8));
472         Объявляет — const FPaintGeometry PaintGeom = AlphaMarkAreaGeometry.GetValue().ToPaintGeometry(FSlateLayoutTransform(FVector2D((AlphaMarkAreaGeometry.GetValue().GetLocalSize().X - StringSize.X) * 0.5f, 1.0f)));
474         Вызывает FSlateDrawElement::MakeText ( OutDrawElements, LayerId, PaintGeom, GradientAlphaMessage, FCoreStyle::GetDefaultFontStyle("Regular", 8), DrawEffects, FLinearColor(.5f, .5f, .5f, .85f) )
489 Возвращает LayerId
```

<a id="sym-1132061"></a>

## SColorGradientEditor::OnMouseButtonDown

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 492 · function

```
FReply SColorGradientEditor::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 492–518

```
494 Если ( IsEditingEnabled.Get() == true )
497   Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && !MouseEvent.IsShiftDown() )
500     Записывает в SelectedStop значение GetGradientStopAtPoint( MouseEvent.GetScreenSpacePosition(), MyGeometry )
501     Возвращает FReply::Handled().CaptureMouse( SharedThis(this) )
503   Иначе
503     Если ( MouseEvent.GetEffectingButton() == EKeys::RightMouseButton )
505       Объявляет — FGradientStopMark PossibleSelectedStop = GetGradientStopAtPoint( MouseEvent.GetScreenSpacePosition(), MyGeometry );
506       Если ( PossibleSelectedStop.IsValid( *CurveOwner ) )
509         Записывает в SelectedStop значение PossibleSelectedStop
511         Возвращает FReply::Handled().CaptureMouse( SharedThis( this ) )
517 Возвращает FReply::Unhandled()
```

<a id="sym-1132062"></a>

## SColorGradientEditor::OnMouseButtonDoubleClick

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 520 · function

```
FReply SColorGradientEditor::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 520–536

```
522 Если ( IsEditingEnabled.Get() == true )
525   Записывает в SelectedStop значение GetGradientStopAtPoint( InMouseEvent.GetScreenSpacePosition(), InMyGeometry )
526   Если ( SelectedStop.IsValid( *CurveOwner ) )
528     Записывает в ContextMenuPosition значение InMouseEvent.GetScreenSpacePosition()
529     Вызывает OpenGradientStopColorPicker()
531     Возвращает FReply::Handled()
535 Возвращает FReply::Unhandled()
```

<a id="sym-1132063"></a>

## SColorGradientEditor::OnMouseMove

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 538 · function

```
FReply SColorGradientEditor::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 538–609

```
540 Объявляет — const FGeometry ColorMarkAreaMouseGeometry = GeometrySolver->GetColorMarkAreaMouseGeometry(MyGeometry);
541 Объявляет — const TOptional<FGeometry> AlphaMarkAreaMouseGeometry = GeometrySolver->GetAlphaMarkAreaMouseGeometry(MyGeometry);
543 Если (ColorMarkAreaMouseGeometry.IsUnderLocation(MouseEvent.GetScreenSpacePosition()))
545   Записывает в bColorAreaHovered значение true
546   Записывает в bAlphaAreaHovered значение false
548 Иначе
548   Если (AlphaMarkAreaMouseGeometry.IsSet() && AlphaMarkAreaMouseGeometry.GetValue().IsUnderLocation(MouseEvent.GetScreenSpacePosition()))
551     Записывает в bColorAreaHovered значение false
552     Записывает в bAlphaAreaHovered значение true
554   Иначе
556     Записывает в bColorAreaHovered значение false
557     Записывает в bAlphaAreaHovered значение false
560 Если ( HasMouseCapture() && IsEditingEnabled.Get() == true )
562   Обновляет DistanceDragged операцией += с FMath::Abs( MouseEvent.GetCursorDelta().X )
564   Если ( MouseEvent.IsMouseButtonDown( EKeys::LeftMouseButton ) && SelectedStop.IsValid( *CurveOwner ) )
566     Объявляет — const float DragThresholdDist = 5.0f;
567     Если ( !bDraggingStop )
569       Если ( DistanceDragged >= DragThresholdDist )
572         Записывает в bDraggingStop значение true
573         Вызывает GEditor->BeginTransaction( LOCTEXT("MoveGradientStop", "Move Gradient Stop") )
574         Вызывает CurveOwner->ModifyOwner()
577       Возвращает FReply::Handled()
579     Иначе
581       Объявляет — const float MouseTime = [&]() { // Already dragging a stop, move it const bool bHideStops = ShouldHideStops(); float Result = GeometrySolver->GetTimeForAbsolutePosition( MyGeometry, ViewMinInput.Get(), ViewMaxInput.Get(), bHideStops, MouseEvent.GetScreenSpacePosition()); if (bClampStopsToViewRange) { Result = FMath::Clamp(Result, ViewMinInput.Get(), ViewMaxInput.Get()); } return Result; }();
601       Вызывает MoveStop( SelectedStop, MouseTime )
603       Возвращает FReply::Handled()
608 Возвращает FReply::Unhandled()
```

<a id="sym-1132064"></a>

## SColorGradientEditor::OnMouseMove::__anon6254f19c0102

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 582 · function

```
SColorGradientEditor::OnMouseMove::__anon6254f19c0102()
```

Лямбда AST · строки 582–599

```
581 Захват лямбды — [&]
584 Объявляет — const bool bHideStops = ShouldHideStops();
586 Объявляет — float Result = GeometrySolver->GetTimeForAbsolutePosition( MyGeometry, ViewMinInput.Get(), ViewMaxInput.Get(), bHideStops, MouseEvent.GetScreenSpacePosition());
593 Если (bClampStopsToViewRange)
595   Записывает в Result значение FMath::Clamp(Result, ViewMinInput.Get(), ViewMaxInput.Get())
598 Возвращает Result
```

<a id="sym-1132065"></a>

## SColorGradientEditor::OnMouseButtonUp

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 611 · function

```
FReply SColorGradientEditor::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 611–692

```
613 Объявляет — const float DragThresholdDist = 5.0f;
615 Если ( IsEditingEnabled.Get() == true )
617   Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
619     Если ( bDraggingStop == true )
622       Вызывает GEditor->EndTransaction()
624     Иначе
624       Если ( DistanceDragged < DragThresholdDist && !SelectedStop.IsValid( *CurveOwner ) )
626         Объявляет — const FGeometry ColorMarkAreaMouseGeometry = GeometrySolver->GetColorMarkAreaMouseGeometry( MyGeometry );
627         Объявляет — const TOptional<FGeometry> AlphaMarkAreaMouseGeometry = GeometrySolver->GetAlphaMarkAreaMouseGeometry( MyGeometry );
629         Объявляет — TOptional<FLinearColor> StopColor;
630         Если (MouseEvent.IsControlDown())
632           Записывает в StopColor значение FLinearColor::White
634         Иначе
634           Если (MouseEvent.IsAltDown())
636             Записывает в StopColor значение FLinearColor::Transparent
639         Если ( ColorMarkAreaMouseGeometry.IsUnderLocation( MouseEvent.GetScreenSpacePosition() ) )
642           Объявляет — bool bColorStop = true;
643           Записывает в SelectedStop значение AddStop( MouseEvent.GetScreenSpacePosition(), MyGeometry, bColorStop, StopColor)
645           Возвращает FReply::Handled().CaptureMouse( SharedThis(this) )
648         Иначе
648           Если ( AlphaMarkAreaMouseGeometry.IsSet() && AlphaMarkAreaMouseGeometry.GetValue().IsUnderLocation(MouseEvent.GetScreenSpacePosition()))
653             Объявляет — bool bColorStop = false;
654             Записывает в SelectedStop значение AddStop( MouseEvent.GetScreenSpacePosition(), MyGeometry, bColorStop, StopColor)
656             Возвращает FReply::Handled().CaptureMouse( SharedThis(this) )
659     Записывает в DistanceDragged значение 0
660     Записывает в bDraggingStop значение false
663     Вызывает CurveOwner->OnCurveChanged(CurveOwner->GetCurves())
664     Возвращает FReply::Handled().ReleaseMouseCapture()
666   Иначе
666     Если ( MouseEvent.GetEffectingButton() == EKeys::RightMouseButton && !bDraggingStop)
669       Если ( DistanceDragged < DragThresholdDist )
671         Если (SelectedStop.IsValid(*CurveOwner))
673           Вызывает OpenGradientStopContextMenu(MouseEvent)
675         Иначе
677           Объявляет — const bool bHideStops = ShouldHideStops();
678           Объявляет — const FGeometry GradientAreaPaintGeometry = GeometrySolver->GetGradientAreaPaintGeometry(MyGeometry, bHideStops);
679           Если (GradientAreaPaintGeometry.IsUnderLocation(MouseEvent.GetScreenSpacePosition()))
681             Вызывает OpenGradientOptionsMenu(MouseEvent)
686       Записывает в DistanceDragged значение 0
687       Возвращает FReply::Handled().ReleaseMouseCapture()
691 Возвращает FReply::Unhandled()
```

<a id="sym-1132066"></a>

## SColorGradientEditor::OnMouseCaptureLost

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 694 · function

```
void SColorGradientEditor::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

AST · строки 694–704

```
696 Если (bDraggingStop == true)
698   Вызывает GEditor->EndTransaction()
699   Записывает в DistanceDragged значение 0
700   Записывает в bDraggingStop значение false
701   Вызывает CurveOwner->OnCurveChanged(CurveOwner->GetCurves())
```

<a id="sym-1132067"></a>

## SColorGradientEditor::OnKeyDown

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 706 · function

```
FReply SColorGradientEditor::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 706–715

```
708 Если ( IsEditingEnabled.Get() == true && InKeyEvent.GetKey() == EKeys::Platform_Delete )
710   Вызывает DeleteStop( SelectedStop )
711   Возвращает FReply::Handled()
714 Возвращает FReply::Unhandled()
```

<a id="sym-1132068"></a>

## SColorGradientEditor::OnMouseLeave

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 717 · function

```
void SColorGradientEditor::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 717–721

```
719 Записывает в bColorAreaHovered значение false
720 Записывает в bAlphaAreaHovered значение false
```

<a id="sym-1132069"></a>

## SColorGradientEditor::ComputeDesiredSize

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 723 · function

```
FVector2D SColorGradientEditor::ComputeDesiredSize(float) const
```

AST · строки 723–731

```
725 Объявляет — const TOptional<FVector2D>& CurrentSizeOverride = DesiredSizeOverride.Get();
726 Если (CurrentSizeOverride.IsSet())
728   Возвращает CurrentSizeOverride.GetValue()
730 Возвращает FVector2D( 1000, 75 )
```

<a id="sym-1132070"></a>

## SColorGradientEditor::SetCurveOwner

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 734 · function

```
void SColorGradientEditor::SetCurveOwner(FCurveOwnerInterface * InCurveOwner)
```

Выполняет присваивание CurveOwner из InCurveOwner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 734–737

```
736 Записывает в CurveOwner значение InCurveOwner
```

<a id="sym-1132071"></a>

## SColorGradientEditor::OpenGradientOptionsMenu

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 740 · function

```
void SColorGradientEditor::OpenGradientOptionsMenu(const FPointerEvent & MouseEvent)
```

AST · строки 740–761

```
742 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
744 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DrawColorAndAlphaSeparate", "Draw Color And Alpha Separate"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { bDrawColorAndAlphaSeparate = !bDrawColorAndAlphaSeparate; }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return bDrawColorAndAlphaSeparate; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
757 Записывает в ContextMenuPosition значение MouseEvent.GetScreenSpacePosition()
759 Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
760 Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, MenuBuilder.MakeWidget(), ContextMenuPosition, FPopupTransitionEffect::ContextMenu)
```

<a id="sym-1132072"></a>

## SColorGradientEditor::OpenGradientOptionsMenu::__anon6254f19c0202

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 749 · function

```
SColorGradientEditor::OpenGradientOptionsMenu::__anon6254f19c0202()
```

Лямбда AST · строки 749–749

```
749 Захват лямбды — [this]
749 Записывает в bDrawColorAndAlphaSeparate значение !bDrawColorAndAlphaSeparate
```

<a id="sym-1132073"></a>

## SColorGradientEditor::OpenGradientOptionsMenu::__anon6254f19c0302

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 751 · function

```
SColorGradientEditor::OpenGradientOptionsMenu::__anon6254f19c0302()
```

Лямбда AST · строки 751–751

```
751 Захват лямбды — [this]
751 Возвращает bDrawColorAndAlphaSeparate
```

<a id="sym-1132074"></a>

## SColorGradientEditor::OpenGradientStopContextMenu

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 763 · function

```
void SColorGradientEditor::OpenGradientStopContextMenu(const FPointerEvent & MouseEvent)
```

AST · строки 763–840

```
765 Объявляет — const FVector2D& Location = MouseEvent.GetScreenSpacePosition();
767 Объявляет — FMenuBuilder GradientStopMenu( true, NULL );
770 Объявляет — FUIAction RemoveStopAction( FExecuteAction::CreateSP( this, &SColorGradientEditor::OnRemoveSelectedGradientStop ) );
772 Объявляет — TSharedPtr<SWidget> WidgetToFocus;
775 Если ( SelectedStop.IsValidColorMark( CurveOwner->GetCurves() ) )
777   Вызывает GradientStopMenu.BeginSection( NAME_None, LOCTEXT("ColorMenuSecton", "Color") )
779   Объявляет — FUIAction SetColorAction( FExecuteAction::CreateSP( this, &SColorGradientEditor::OpenGradientStopColorPicker ) );
781   Вызывает GradientStopMenu.AddMenuEntry( LOCTEXT("SetColorMenuItem", "Choose Color..."), LOCTEXT("SetColorMenuItem_ToolTip", "Opens a color picker to change the color of the stop"), FSlateIcon(), SetColorAction )
783   Вызывает GradientStopMenu.EndSection()
785 Иначе
787   Вызывает GradientStopMenu.BeginSection( NAME_None, LOCTEXT("AlphaMenuSection", "Opacity") )
790   Объявляет — TSharedRef<SWidget> Widget = SNew( SBox ) .WidthOverride( 100.0f ) [ SNew( SSpinBox<float> ) .MinSliderValue(0.0f) .MaxSliderValue(1.0f) .MinValue(-FLT_MAX) .MaxValue(FLT_MAX) .Value( SelectedStop.GetColor( *CurveOwner ).A ) .OnBeginSliderMovement( this, &SColorGradientEditor::OnBeginChangeAlphaValue ) .OnEndSliderMovement( this, &SColorGradientEditor::OnEndChangeAlphaValue ) .OnValueChanged( this, &SColorGradientEditor::OnAlphaValueChanged ) .OnValueCommitted( this, &SColorGradientEditor::OnAlphaValueCommitted ) ];
806   Вызывает GradientStopMenu.AddWidget( Widget, FText::GetEmpty() )
808   Вызывает GradientStopMenu.EndSection()
813 Объявляет — TSharedRef<SSpinBox<float>> TimeWidget = SNew(SSpinBox<float>) .Value( SelectedStop.GetTime(*CurveOwner) ) .OnValueCommitted(this, &SColorGradientEditor::OnTimeValueCommited);
818 Вызывает GradientStopMenu.BeginSection( NAME_None, LOCTEXT("TimeMenuSection", "Time") )
820 Вызывает GradientStopMenu.AddWidget(TimeWidget, FText::GetEmpty() )
822 Вызывает GradientStopMenu.EndSection()
824 Записывает в WidgetToFocus значение TimeWidget.ToSharedPtr()
828 Вызывает GradientStopMenu.AddMenuSeparator()
831 Вызывает GradientStopMenu.AddMenuEntry( LOCTEXT("RemoveGradientStop", "Remove Stop"), LOCTEXT("RemoveGradientStopTooltip", "Removes the selected gradient stop"), FSlateIcon(), RemoveStopAction )
833 Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
834 Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, GradientStopMenu.MakeWidget(), Location, FPopupTransitionEffect::ContextMenu)
836 Вызывает FSlateApplication::Get().SetKeyboardFocus( WidgetToFocus.ToSharedRef() )
839 Записывает в ContextMenuPosition значение Location
```

<a id="sym-1132075"></a>

## SColorGradientEditor::OpenGradientStopColorPicker

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 842 · function

```
void SColorGradientEditor::OpenGradientStopColorPicker()
```

AST · строки 842–897

```
844 Объявляет — TArray<FRichCurveEditInfo> Curves = CurveOwner->GetCurves();
846 Если ( SelectedStop.IsValidAlphaMark( Curves ) )
849   Объявляет — TSharedRef<SWidget> AlphaSlider = SNew( SBorder ) .BorderImage( FAppStyle::GetBrush("Menu.Background") ) [ SNew( SVerticalBox ) + SVerticalBox::Slot() [ SNew( STextBlock ) .Text( LOCTEXT("AlphaLabel","Opacity") ) .TextStyle( FAppStyle::Get(), "Menu.Heading" ) ] + SVerticalBox::Slot() .Padding( 3.0f, 2.0f, 3.0f, 5.0f ) .AutoHeight() [ SNew( SBox ) .WidthOverride( 100.0f ) [ SNew( SSpinBox<float> ) .MinSliderValue(0.0f) .MaxSliderValue(1.0f) .MinValue(-FLT_MAX) .MaxValue(FLT_MAX) .Value( SelectedStop.GetColor( *CurveOwner ).A ) .OnBeginSliderMovement( this, &SColorGradientEditor::OnBeginChangeAlphaValue ) .OnEndSliderMovement( this, &SColorGradientEditor::OnEndChangeAlphaValue ) .OnValueChanged( this, &SColorGradientEditor::OnAlphaValueChanged ) .OnValueCommitted( this, &SColorGradientEditor::OnAlphaValueCommitted ) ] ] ];
881   Вызывает FSlateApplication::Get().PushMenu( SharedThis( this ), FWidgetPath(), AlphaSlider, ContextMenuPosition, FPopupTransitionEffect::TypeInPopup )
883 Иначе
886   Объявляет — FColorPickerArgs ColorPickerArgs;
888   Записывает в ColorPickerArgs.bOnlyRefreshOnMouseUp значение true
889   Записывает в ColorPickerArgs.bIsModal значение false
890   Записывает в ColorPickerArgs.ParentWidget значение SharedThis( this )
891   Записывает в ColorPickerArgs.bUseAlpha значение false
892   Записывает в ColorPickerArgs.InitialColor значение SelectedStop.GetColor( *CurveOwner )
893   Записывает в ColorPickerArgs.OnColorCommitted значение FOnLinearColorValueChanged::CreateSP( this, &SColorGradientEditor::OnSelectedStopColorChanged )
894   Записывает в ColorPickerArgs.OnColorPickerCancelled значение FOnColorPickerCancelled::CreateSP( this, &SColorGradientEditor::OnCancelSelectedStopColorChange )
895   Вызывает OpenColorPicker( ColorPickerArgs )
```

<a id="sym-1132076"></a>

## SColorGradientEditor::OnSelectedStopColorChanged

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 899 · function

```
void SColorGradientEditor::OnSelectedStopColorChanged(FLinearColor InNewColor)
```

AST · строки 899–912

```
902 Если (SelectedStop.GetColor(*CurveOwner).Equals(InNewColor))
904   Завершает вызов без значения
907 Объявляет — FScopedTransaction ColorChange( LOCTEXT("ChangeGradientStopColor", "Change Gradient Stop Color") );
908 Вызывает CurveOwner->ModifyOwner()
909 Вызывает SelectedStop.SetColor( InNewColor, *CurveOwner )
910 Объявляет — TArray<FRichCurveEditInfo> ChangedCurves{ CurveOwner->GetCurves()[0], CurveOwner->GetCurves()[1], CurveOwner->GetCurves()[2] };
911 Вызывает CurveOwner->OnCurveChanged(ChangedCurves)
```

<a id="sym-1132077"></a>

## SColorGradientEditor::OnCancelSelectedStopColorChange

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 914 · function

```
void SColorGradientEditor::OnCancelSelectedStopColorChange(FLinearColor PreviousColor)
```

AST · строки 914–920

```
916 Вызывает CurveOwner->ModifyOwner()
917 Вызывает SelectedStop.SetColor( PreviousColor, *CurveOwner )
918 Объявляет — TArray<FRichCurveEditInfo> ChangedCurves{ CurveOwner->GetCurves()[0], CurveOwner->GetCurves()[1], CurveOwner->GetCurves()[2] };
919 Вызывает CurveOwner->OnCurveChanged(ChangedCurves)
```

<a id="sym-1132078"></a>

## SColorGradientEditor::OnBeginChangeAlphaValue

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 922 · function

```
void SColorGradientEditor::OnBeginChangeAlphaValue()
```

AST · строки 922–928

```
924 Вызывает GEditor->BeginTransaction( LOCTEXT("ChangeGradientStopAlpha", "Change Gradient Stop Alpha") )
925 Вызывает CurveOwner->ModifyOwner()
927 Записывает в bDraggingAlphaValue значение true
```

<a id="sym-1132079"></a>

## SColorGradientEditor::OnEndChangeAlphaValue

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 930 · function

```
void SColorGradientEditor::OnEndChangeAlphaValue(float NewValue)
```

AST · строки 930–938

```
932 Если ( bDraggingAlphaValue )
934   Вызывает GEditor->EndTransaction()
937 Записывает в bDraggingAlphaValue значение false
```

<a id="sym-1132080"></a>

## SColorGradientEditor::OnAlphaValueChanged

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 941 · function

```
void SColorGradientEditor::OnAlphaValueChanged(float NewValue)
```

AST · строки 941–950

```
943 Если ( bDraggingAlphaValue )
946   Вызывает SelectedStop.SetColor( FLinearColor( 0,0,0, NewValue ), *CurveOwner )
947   Объявляет — TArray<FRichCurveEditInfo> ChangedCurves{ CurveOwner->GetCurves()[3] };
948   Вызывает CurveOwner->OnCurveChanged(ChangedCurves)
```

<a id="sym-1132081"></a>

## SColorGradientEditor::OnAlphaValueCommitted

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 952 · function

```
void SColorGradientEditor::OnAlphaValueCommitted(float NewValue,ETextCommit::Type)
```

AST · строки 952–975

```
954 Если ( !GEditor->IsTransactionActive() )
957   Если (FMath::IsNearlyEqual(SelectedStop.GetColor(*CurveOwner).A, NewValue))
959     Завершает вызов без значения
963   Объявляет — FScopedTransaction ChangeAlphaTransaction( LOCTEXT("ChangeGradientStopAlpha", "Change Gradient Stop Alpha") );
964   Вызывает CurveOwner->ModifyOwner()
965   Вызывает SelectedStop.SetColor( FLinearColor( 0,0,0, NewValue ), *CurveOwner )
966   Объявляет — TArray<FRichCurveEditInfo> ChangedCurves{ CurveOwner->GetCurves()[3] };
967   Вызывает CurveOwner->OnCurveChanged(ChangedCurves)
969 Иначе
971   Вызывает SelectedStop.SetColor( FLinearColor( 0,0,0, NewValue ), *CurveOwner )
972   Объявляет — TArray<FRichCurveEditInfo> ChangedCurves{ CurveOwner->GetCurves()[3] };
973   Вызывает CurveOwner->OnCurveChanged(ChangedCurves)
```

<a id="sym-1132082"></a>

## SColorGradientEditor::OnRemoveSelectedGradientStop

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 977 · function

```
void SColorGradientEditor::OnRemoveSelectedGradientStop()
```

Передаёт управление DeleteStop с аргументами  SelectedStop . Сам вызов записан как отдельная инструкция.

AST · строки 977–980

```
979 Вызывает DeleteStop( SelectedStop )
```

<a id="sym-1132083"></a>

## SColorGradientEditor::OnTimeValueCommited

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 982 · function

```
void SColorGradientEditor::OnTimeValueCommited(float NewValue,ETextCommit::Type Type)
```

AST · строки 982–991

```
984 Если (NewValue != SelectedStop.GetTime(*CurveOwner) )
986   Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeGradientStopTime", "Change Gradient Stop Time"));
987   Вызывает CurveOwner->ModifyOwner()
988   Вызывает SelectedStop.SetTime(NewValue, *CurveOwner)
989   Вызывает CurveOwner->OnCurveChanged(CurveOwner->GetCurves())
```

<a id="sym-1132084"></a>

## SColorGradientEditor::DrawGradientStopMark

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 993 · function

```
void SColorGradientEditor::DrawGradientStopMark(const FGradientStopMark & Mark,const FGeometry & Geometry,float XPos,const FLinearColor & Color,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FSlateRect & InClippingRect,ESlateDrawEffect DrawEffects,bool bColor,const FWidgetStyle & InWidgetStyle) const
```

AST · строки 993–1037

```
995 Объявляет — static const FSlateBrush* WhiteBrush = FAppStyle::GetBrush("WhiteBrush");
996 Объявляет — static const FSlateBrush* ColorStopBrush = FAppStyle::GetBrush("CurveEditor.Gradient.HandleDown");
997 Объявляет — static const FSlateBrush* AlphaStopBrush = FAppStyle::GetBrush("CurveEditor.Gradient.HandleUp");
998 Объявляет — static const FLinearColor SelectionColor = FAppStyle::GetSlateColor("SelectionColor").GetColor( InWidgetStyle );
1000 Объявляет — bool bSelected = Mark == SelectedStop;
1001 Если ( bSelected )
1004   Операция — ++LayerId
1008 Объявляет — const FVector2f HandleSize = GeometrySolver->HandleRect.GetSize();
1009 Объявляет — const FVector2f HandlePosition = GeometrySolver->HandleRect.GetTopLeft2f() + FVector2f(XPos, 0);
1010 Вызывает FSlateDrawElement::MakeBox ( OutDrawElements, LayerId, Geometry.ToPaintGeometry( HandleSize, FSlateLayoutTransform(HandlePosition) ), bColor ? ColorStopBrush : AlphaStopBrush, DrawEffects, bSelected ? SelectionColor : FLinearColor::White )
1022 Объявляет — const FVector2f HandleColorSize = FVector2f(GeometrySolver->HandleColorWidth, GeometrySolver->HandleColorHeight);
1023 Объявляет — const FVector2f HandleColorPosition = HandlePosition + FVector2f( GeometrySolver->HandleColorXOffset, bColor ? GeometrySolver->HandleColorYOffsetForColor : GeometrySolver->HandleColorYOffsetForAlpha);
1028 Вызывает FSlateDrawElement::MakeBox ( OutDrawElements, LayerId+1, Geometry.ToPaintGeometry( HandleColorSize, FSlateLayoutTransform(HandleColorPosition) ), WhiteBrush, DrawEffects, Color.ToFColor(true) )
```

<a id="sym-1132085"></a>

## SColorGradientEditor::GetGradientStopAtPoint

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 1039 · function

```
FGradientStopMark SColorGradientEditor::GetGradientStopAtPoint(const FVector2D & MousePos,const FGeometry & MyGeometry)
```

AST · строки 1039–1092

```
1041 Объявляет — FGradientStopMark StopUnderMouse;
1042 Объявляет — const FGeometry ColorMarkAreaMouseGeometry = GeometrySolver->GetColorMarkAreaMouseGeometry( MyGeometry );
1043 Объявляет — const TOptional<FGeometry> AlphaMarkAreaMouseGeometry = GeometrySolver->GetAlphaMarkAreaMouseGeometry( MyGeometry );
1044 Объявляет — const bool bUnderColorMarkAreaGeometry = ColorMarkAreaMouseGeometry.IsUnderLocation(MousePos);
1045 Объявляет — const bool bUnderAlphaMarkAreaGeometry = AlphaMarkAreaMouseGeometry.IsSet() && AlphaMarkAreaMouseGeometry.GetValue().IsUnderLocation(MousePos);
1047 Если ( bUnderColorMarkAreaGeometry || bUnderAlphaMarkAreaGeometry )
1049   Объявляет — TArray<FGradientStopMark> ColorMarks;
1050   Объявляет — TArray<FGradientStopMark> AlphaMarks;
1051   Вызывает GetGradientStopMarks( ColorMarks, AlphaMarks )
1053   Объявляет — auto GetMarkUnderMouse = [this](const FVector2D& MousePos, const TArray<FGradientStopMark>& Marks, const FGeometry& AreaPaintGeometry) { const FTrackScaleInfo TimeScaleInfo = GeometrySolver->GetTimeScaleForAreaPaintGeomtry(AreaPaintGeometry, ViewMinInput.Get(), ViewMaxInput.Get()); for (int32 MarkIndex = 0; MarkIndex < Marks.Num(); ++MarkIndex) { const FGradientStopMark& Mark = Marks[MarkIndex]; // Convert the time to a screen coordinate float XVal = TimeScaleInfo.InputToLocalX(Mark.Time); if (XVal >= 0) { const FVector2f HandleSize = GeometrySolver->HandleRect.GetSize2f(); const FVector2f HandlePosition = GeometrySolver->HandleRect.GetTopLeft2f() + FVector2f(XVal, 0.0f); const FGeometry HandleGeometry = AreaPaintGeometry.MakeChild(HandleSize, FSlateLayoutTransform(HandlePosition)); if (HandleGeometry.IsUnderLocation(MousePos)) { return Mark; } } } return FGradientStopMark(); };
1077   Если (bUnderColorMarkAreaGeometry)
1079     Объявляет — const FGeometry ColorMarkAreaPaintGeometry = GeometrySolver->GetColorMarkAreaPaintGeometry(MyGeometry);
1080     Записывает в StopUnderMouse значение GetMarkUnderMouse(MousePos, ColorMarks, ColorMarkAreaPaintGeometry)
1082   Иначе
1084     Объявляет — const TOptional<FGeometry> AlphaMarkAreaPaintGeometry = GeometrySolver->GetAlphaMarkAreaPaintGeometry(MyGeometry);
1085     Если (AlphaMarkAreaPaintGeometry.IsSet())
1087       Записывает в StopUnderMouse значение GetMarkUnderMouse(MousePos, AlphaMarks, AlphaMarkAreaPaintGeometry.GetValue())
1091 Возвращает StopUnderMouse
```

<a id="sym-1132086"></a>

## SColorGradientEditor::GetGradientStopAtPoint::__anon6254f19c0402

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 1054 · function

```
SColorGradientEditor::GetGradientStopAtPoint::__anon6254f19c0402(const FVector2D& MousePos, const TArray<FGradientStopMark>& Marks, const FGeometry& AreaPaintGeometry)
```

Лямбда AST · строки 1054–1075

```
1053 Захват лямбды — [this]
1055 Объявляет — const FTrackScaleInfo TimeScaleInfo = GeometrySolver->GetTimeScaleForAreaPaintGeomtry(AreaPaintGeometry, ViewMinInput.Get(), ViewMaxInput.Get());
1056 Цикл — for (int32 MarkIndex = 0; MarkIndex < Marks.Num(); ++MarkIndex)
1058   Объявляет — const FGradientStopMark& Mark = Marks[MarkIndex];
1061   Объявляет — float XVal = TimeScaleInfo.InputToLocalX(Mark.Time);
1063   Если (XVal >= 0)
1065     Объявляет — const FVector2f HandleSize = GeometrySolver->HandleRect.GetSize2f();
1066     Объявляет — const FVector2f HandlePosition = GeometrySolver->HandleRect.GetTopLeft2f() + FVector2f(XVal, 0.0f);
1067     Объявляет — const FGeometry HandleGeometry = AreaPaintGeometry.MakeChild(HandleSize, FSlateLayoutTransform(HandlePosition));
1068     Если (HandleGeometry.IsUnderLocation(MousePos))
1070       Возвращает Mark
1074 Возвращает FGradientStopMark()
```

<a id="sym-1132087"></a>

## SColorGradientEditor::GetGradientStopMarks

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 1094 · function

```
void SColorGradientEditor::GetGradientStopMarks(TArray<FGradientStopMark> & OutColorMarks,TArray<FGradientStopMark> & OutAlphaMarks) const
```

AST · строки 1094–1136

```
1096 Объявляет — TArray<FRichCurveEditInfo> Curves = CurveOwner->GetCurves();
1098 Вызывает check( Curves.Num() == 4 )
1103 Объявляет — const FRealCurve* RedCurve = Curves[0].CurveToEdit;
1104 Объявляет — const FRealCurve* GreenCurve = Curves[1].CurveToEdit;
1105 Объявляет — const FRealCurve* BlueCurve = Curves[2].CurveToEdit;
1106 Объявляет — const FRealCurve* AlphaCurve = Curves[3].CurveToEdit;
1110 Цикл — for( auto It = RedCurve->GetKeyHandleIterator(); It; ++It )
1112   Объявляет — FKeyHandle RedKeyHandle = *It;
1113   Объявляет — float Time = RedCurve->GetKeyTime( RedKeyHandle );
1115   Объявляет — FKeyHandle GreenKeyHandle = GreenCurve->FindKey( Time );
1117   Объявляет — FKeyHandle BlueKeyHandle = BlueCurve->FindKey( Time );
1119   Если ( GreenCurve->IsKeyHandleValid( GreenKeyHandle ) && BlueCurve->IsKeyHandleValid( BlueKeyHandle ) )
1122     Вызывает FGradientStopMark( Time, RedKeyHandle, GreenKeyHandle, BlueKeyHandle )
1123     Вызывает OutColorMarks.Add( FGradientStopMark( Time, RedKeyHandle, GreenKeyHandle, BlueKeyHandle ) )
1129 Цикл — for( auto It = AlphaCurve->GetKeyHandleIterator(); It; ++It )
1131   Объявляет — FKeyHandle KeyHandle = *It;
1132   Объявляет — float Time = AlphaCurve->GetKeyTime( KeyHandle );
1133   Вызывает OutAlphaMarks.Add( FGradientStopMark( Time, FKeyHandle(), FKeyHandle(), FKeyHandle(), KeyHandle ) )
```

<a id="sym-1132088"></a>

## SColorGradientEditor::DeleteStop

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 1138 · function

```
void SColorGradientEditor::DeleteStop(const FGradientStopMark & InMark)
```

AST · строки 1138–1162

```
1140 Объявляет — FScopedTransaction DeleteStopTrans( LOCTEXT("DeleteGradientStop", "Delete Gradient Stop") );
1141 Вызывает CurveOwner->ModifyOwner()
1143 Объявляет — TArray<FRichCurveEditInfo> Curves = CurveOwner->GetCurves();
1145 Объявляет — FRealCurve* RedCurve = Curves[0].CurveToEdit;
1146 Объявляет — FRealCurve* GreenCurve = Curves[1].CurveToEdit;
1147 Объявляет — FRealCurve* BlueCurve = Curves[2].CurveToEdit;
1148 Объявляет — FRealCurve* AlphaCurve = Curves[3].CurveToEdit;
1150 Если ( InMark.IsValidAlphaMark( Curves ) )
1152   Вызывает AlphaCurve->DeleteKey( InMark.AlphaKeyHandle )
1154 Иначе
1154   Если ( InMark.IsValidColorMark( Curves ) )
1156     Вызывает RedCurve->DeleteKey( InMark.RedKeyHandle )
1157     Вызывает GreenCurve->DeleteKey( InMark.GreenKeyHandle )
1158     Вызывает BlueCurve->DeleteKey( InMark.BlueKeyHandle )
1161 Вызывает CurveOwner->OnCurveChanged(CurveOwner->GetCurves())
```

<a id="sym-1132089"></a>

## SColorGradientEditor::AddStop

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 1164 · function

```
FGradientStopMark SColorGradientEditor::AddStop(const FVector2D & Position,const FGeometry & MyGeometry,bool bColorStop,TOptional<FLinearColor> OptionalColor)
```

AST · строки 1164–1202

```
1166 Объявляет — FScopedTransaction AddStopTrans( LOCTEXT("AddGradientStop", "Add Gradient Stop") );
1168 Вызывает CurveOwner->ModifyOwner()
1170 Объявляет — const bool bHideStops = ShouldHideStops();
1171 Объявляет — const float NewStopTime = GeometrySolver->GetTimeForAbsolutePosition(MyGeometry, ViewMinInput.Get(), ViewMaxInput.Get(), bHideStops, Position);
1173 Объявляет — TArray<FRichCurveEditInfo> Curves = CurveOwner->GetCurves();
1175 Объявляет — FGradientStopMark NewStop;
1176 Записывает в NewStop.Time значение NewStopTime
1178 Если ( bColorStop )
1180   Объявляет — FRealCurve* RedCurve = Curves[0].CurveToEdit;
1181   Объявляет — FRealCurve* GreenCurve = Curves[1].CurveToEdit;
1182   Объявляет — FRealCurve* BlueCurve = Curves[2].CurveToEdit;
1184   Объявляет — const float RValue = OptionalColor.IsSet() ? OptionalColor.GetValue().R : RedCurve->Eval(NewStopTime, 1.0f);
1185   Объявляет — const float GValue = OptionalColor.IsSet() ? OptionalColor.GetValue().G : GreenCurve->Eval(NewStopTime, 1.0f);
1186   Объявляет — const float BValue = OptionalColor.IsSet() ? OptionalColor.GetValue().B : BlueCurve->Eval(NewStopTime, 1.0f);
1188   Записывает в NewStop.RedKeyHandle значение RedCurve->AddKey( NewStopTime, RValue )
1189   Записывает в NewStop.GreenKeyHandle значение GreenCurve->AddKey( NewStopTime, GValue )
1190   Записывает в NewStop.BlueKeyHandle значение BlueCurve->AddKey( NewStopTime, BValue )
1192 Иначе
1194   Объявляет — FRealCurve* AlphaCurve = Curves[3].CurveToEdit;
1195   Объявляет — const float AlphaValue = OptionalColor.IsSet() ? OptionalColor.GetValue().A : AlphaCurve->Eval(NewStopTime, 1.0f);
1196   Записывает в NewStop.AlphaKeyHandle значение AlphaCurve->AddKey( NewStopTime, AlphaValue )
1199 Вызывает CurveOwner->OnCurveChanged(CurveOwner->GetCurves())
1201 Возвращает NewStop
```

<a id="sym-1132090"></a>

## SColorGradientEditor::MoveStop

Source/Editor/UnrealEd/Private/SColorGradientEditor.cpp, строка 1204 · function

```
void SColorGradientEditor::MoveStop(FGradientStopMark & Mark,float NewTime)
```

AST · строки 1204–1215

```
1206 Вызывает CurveOwner->ModifyOwner()
1207 Вызывает Mark.SetTime( NewTime, *CurveOwner )
1208 Объявляет — EPropertyChangeType::Type ChangeType = bDraggingStop ? EPropertyChangeType::Interactive : EPropertyChangeType::ValueSet;
1212 Вызывает CurveOwner->SetOnCurveChangedIsInteractive(bDraggingStop)
1213 Вызывает CurveOwner->OnCurveChanged(CurveOwner->GetCurves())
1214 Вызывает CurveOwner->SetOnCurveChangedIsInteractive(false)
```

<a id="sym-1132091"></a>

## UE::UnrealEd::Private::AddScreenPercentageMenu

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 39 · function

```
void UE::UnrealEd::Private::AddScreenPercentageMenu(FMenuBuilder & InMenuBuilder,const FEditorViewportClient * InViewportClient)
```

AST · строки 39–76

```
41 Если (!InViewportClient)
43   Завершает вызов без значения
46 Объявляет — TSharedPtr<SEditorViewport> EditorViewport = InViewportClient->GetEditorViewportWidget();
47 Если (!EditorViewport)
49   Завершает вызов без значения
52 Объявляет — FName OldScreenPercentageMenuName = "CommonEditorViewport.OldViewportToolbar.ScreenPercentage";
53 Если (!UToolMenus::Get()->IsMenuRegistered(OldScreenPercentageMenuName))
55   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(OldScreenPercentageMenuName, NAME_None, EMultiBoxType::Menu, false);
58   Объявляет — FToolMenuSection& UnnamedSection = Menu->FindOrAddSection(NAME_None);
59   Вызывает UnnamedSection.AddEntry(CreateScreenPercentageSubmenu())
62 Объявляет — FToolMenuContext MenuContext;
64 Вызывает MenuContext.AppendCommandList(EditorViewport->GetCommandList())
68 Объявляет — UUnrealEdViewportToolbarContext* const ContextObject = UE::UnrealEd::CreateViewportToolbarDefaultContext(EditorViewport);
71 Вызывает MenuContext.AddObject(ContextObject)
75 Вызывает InMenuBuilder.AddWidget(UToolMenus::Get()->GenerateWidget(OldScreenPercentageMenuName, MenuContext), FText())
```

<a id="sym-1132092"></a>

## UE::UnrealEd::Private::FindToolbarWidget

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 78 · function

```
TSharedPtr<const SCommonEditorViewportToolbarBase> UE::UnrealEd::Private::FindToolbarWidget(UToolMenu * ToolMenu)
```

AST · строки 78–88

```
80 Если (const UCommonViewportToolbarBaseMenuContext* Context = ToolMenu->FindContext<UCommonViewportToolbarBaseMenuContext>())
82   Если (TSharedPtr<const SCommonEditorViewportToolbarBase> ToolbarWidget = Context->ToolbarWidget.Pin())
84     Возвращает ToolbarWidget
87 Возвращает nullptr
```

<a id="sym-1132093"></a>

## UE::UnrealEd::Private::FindToolbarWidget

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 90 · function

```
TSharedPtr<const SCommonEditorViewportToolbarBase> UE::UnrealEd::Private::FindToolbarWidget(const FToolMenuSection & ToolSection)
```

AST · строки 90–100

```
92 Если (const UCommonViewportToolbarBaseMenuContext* Context = ToolSection.FindContext<UCommonViewportToolbarBaseMenuContext>())
94   Если (TSharedPtr<const SCommonEditorViewportToolbarBase> ToolbarWidget = Context->ToolbarWidget.Pin())
96     Возвращает ToolbarWidget
99 Возвращает nullptr
```

<a id="sym-1132094"></a>

## UCommonViewportToolbarBaseMenuContext::GetPreviewProfileController

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 104 · function

```
TSharedPtr<IPreviewProfileController> UCommonViewportToolbarBaseMenuContext::GetPreviewProfileController() const
```

AST · строки 104–114

```
106 Если (TSharedPtr<const SCommonEditorViewportToolbarBase> Toolbar = ToolbarWidget.Pin())
108   Если (TSharedPtr<IPreviewProfileController> Controller = Toolbar->GetPreviewProfileController())
110     Возвращает Controller
113 Возвращает UUnrealEdViewportToolbarContext::GetPreviewProfileController()
```

<a id="sym-1132095"></a>

## SPreviewSceneProfileSelector::Construct

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 119 · function

```
void SPreviewSceneProfileSelector::Construct(const FArguments & InArgs)
```

AST · строки 119–171

```
121 Записывает в PreviewProfileController значение InArgs._PreviewProfileController
124 Объявляет — TSharedRef<SHorizontalBox> ButtonContent = SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .AutoWidth() .Padding(4.0f, 0.0f, 4.f, 0.0f) [ SNew(SImage) .Image(FAppStyle::GetBrush("AssetEditor.PreviewSceneSettings")) .ColorAndOpacity(FSlateColor::UseForeground()) ] +SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 4.f, 0.0f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Margin(FMargin(0)) .Text_Lambda( [this]() -> FText { return FText::FromString(PreviewProfileController->GetActiveProfile()); } ) ];
153 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(AssetViewerProfileComboButton, SComboButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("EditorViewportToolBar.Button")) .ContentPadding(FMargin(0)) .HasDownArrow(false) .OnGetMenuContent(this, &SPreviewSceneProfileSelector::BuildComboMenu) .ButtonContent() [ ButtonContent ] ] ]
```

<a id="sym-1132096"></a>

## SPreviewSceneProfileSelector::Construct::__anonbd6a1f460102

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 145 · function

```
FText SPreviewSceneProfileSelector::Construct::__anonbd6a1f460102()
```

Лямбда AST · строки 145–147

```
144 Захват лямбды — [this]
146 Возвращает FText::FromString(PreviewProfileController->GetActiveProfile())
```

<a id="sym-1132097"></a>

## SPreviewSceneProfileSelector::BuildComboMenu

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 173 · function

```
TSharedRef<SWidget> SPreviewSceneProfileSelector::BuildComboMenu()
```

AST · строки 173–221

```
175 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
176 Объявляет — TSharedPtr<const FUICommandList> CommandList = nullptr;
177 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CommandList);
179 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("PreviewSceneProfilesSectionLabel", "Preview Scene Profiles"))
181 Объявляет — int32 UnusedActiveIndex;
182 Объявляет — const FName UnusedExtensionHook = NAME_None;
183 Объявляет — const TArray<FString> PreviewProfiles = PreviewProfileController->GetPreviewProfiles(UnusedActiveIndex);
184 Перебор — for (const FString& ProfileName : PreviewProfiles)
186   Вызывает MenuBuilder.AddMenuEntry( FText::FromString(ProfileName), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [this, WeakController = PreviewProfileController.ToWeakPtr(), ProfileName]() { if (TSharedPtr<IPreviewProfileController> PinnedController = WeakController.Pin()) { PinnedController->SetActiveProfile(ProfileName); } } ), FCanExecuteAction(), FIsActionChecked::CreateLambda( [WeakController = PreviewProfileController.ToWeakPtr(), ProfileName]() { if (TSharedPtr<IPreviewProfileController> PinnedController = WeakController.Pin()) { return ProfileName == PinnedController->GetActiveProfile(); } return false; } ) ), UnusedExtensionHook, EUserInterfaceActionType::RadioButton )
218 Вызывает MenuBuilder.EndSection()
220 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1132098"></a>

## SPreviewSceneProfileSelector::BuildComboMenu::__anonbd6a1f460202

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 193 · function

```
SPreviewSceneProfileSelector::BuildComboMenu::__anonbd6a1f460202()
```

Лямбда AST · строки 193–198

```
192 Захват лямбды — [this, WeakController = PreviewProfileController.ToWeakPtr(), ProfileName]
194 Если (TSharedPtr<IPreviewProfileController> PinnedController = WeakController.Pin())
196   Вызывает PinnedController->SetActiveProfile(ProfileName)
```

<a id="sym-1132099"></a>

## SPreviewSceneProfileSelector::BuildComboMenu::__anonbd6a1f460302

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 203 · function

```
SPreviewSceneProfileSelector::BuildComboMenu::__anonbd6a1f460302()
```

Лямбда AST · строки 203–210

```
202 Захват лямбды — [WeakController = PreviewProfileController.ToWeakPtr(), ProfileName]
204 Если (TSharedPtr<IPreviewProfileController> PinnedController = WeakController.Pin())
206   Возвращает ProfileName == PinnedController->GetActiveProfile()
209 Возвращает false
```

<a id="sym-1132100"></a>

## SCommonEditorViewportToolbarBase::Construct

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 227 · function

```
void SCommonEditorViewportToolbarBase::Construct(const FArguments & InArgs,TSharedPtr<class ICommonEditorViewportToolbarInfoProvider> InInfoProvider)
```

AST с фрагментами · строки 227–579

```
229 Записывает в InfoProviderPtr значение InInfoProvider
232 Записывает в BlankViewMenu значение MakeShared<SEditorViewportViewMenu>()
234 Объявляет — const FMargin ToolbarSlotPadding(4.0f, 1.0f);
235 Объявляет — const FMargin ToolbarButtonPadding(4.0f, 0.0f);
237 Объявляет — TSharedRef<SEditorViewport> ViewportRef = GetInfoProvider().GetViewportWidget();
238 Объявляет — TSharedRef<SHorizontalBox> MainBox = SNew(SHorizontalBox);
241 Операция — MainBox->AddSlot() .AutoWidth() .Padding(ToolbarSlotPadding) [ SNew(SEditorViewportToolbarMenu) .ParentToolBar(SharedThis(this)) .Cursor(EMouseCursor::Default) .Image("EditorViewportToolBar.OptionsDropdown") .OnGetMenuContent(this, &SCommonEditorViewportToolbarBase::GenerateOptionsMenu) ]
253 Операция — MainBox->AddSlot() .AutoWidth() .Padding(ToolbarSlotPadding) [ SNew(SEditorViewportToolbarMenu) .ParentToolBar(SharedThis(this)) .Cursor(EMouseCursor::Default) .Label(this, &SCommonEditorViewportToolbarBase::GetCameraMenuLabel) .OnGetMenuContent(this, &SCommonEditorViewportToolbarBase::GenerateCameraMenu) ]
265 Операция — MainBox->AddSlot() .AutoWidth() .Padding(ToolbarSlotPadding) [ MakeViewMenu() ]
273 Операция — MainBox->AddSlot() .AutoWidth() .Padding(ToolbarSlotPadding) [ SNew(SEditorViewportToolbarMenu) .Label(LOCTEXT("ShowMenuTitle", "Show")) .Cursor(EMouseCursor::Default) .ParentToolBar(SharedThis(this)) .OnGetMenuContent(this, &SCommonEditorViewportToolbarBase::GenerateShowMenu) ]
285 Если (InArgs._PreviewProfileController)
287   Записывает в PreviewProfileController значение InArgs._PreviewProfileController
288   Операция — MainBox->AddSlot() .AutoWidth() .Padding(ToolbarSlotPadding) [ SNew(SPreviewSceneProfileSelector).PreviewProfileController(PreviewProfileController) ]
297 Если (InArgs._AddRealtimeButton)
299   Операция — MainBox->AddSlot() .AutoWidth() .Padding(ToolbarSlotPadding) [ SNew(SEditorViewportToolBarButton) .Cursor(EMouseCursor::Default) .ButtonType(EUserInterfaceActionType::Button) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("EditorViewportToolBar.WarningButton")) .OnClicked(this, &SCommonEditorViewportToolbarBase::OnRealtimeWarningClicked) .Visibility(this, &SCommonEditorViewportToolbarBase::GetRealtimeWarningVisibility) .ToolTipText(LOCTEXT("RealtimeOff_ToolTip", "This viewport is not updating in realtime.  Click to turn on realtime mode.")) .Content() [ SNew(STextBlock) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("SmallText")) .Text(LOCTEXT("RealtimeOff", "Realtime Off")) ] ]
319 Операция — MainBox->AddSlot() .AutoWidth() .Padding(ToolbarSlotPadding) [ SNew(SEditorViewportToolbarMenu) .Label(LOCTEXT("ViewParamMenuTitle", "View Mode Options")) .Cursor(EMouseCursor::Default) .ParentToolBar(SharedThis(this)) .Visibility(this, &SCommonEditorViewportToolbarBase::GetViewModeOptionsVisibility) .OnGetMenuContent(this, &SCommonEditorViewportToolbarBase::GenerateViewModeOptionsMenu) ]
331 Операция — MainBox->AddSlot() .AutoWidth() .Padding(ToolbarSlotPadding) [ // Button to show scalability warnings SNew(SEditorViewportToolbarMenu) .ParentToolBar(SharedThis(this)) .Label_Static(&UE::UnrealEd::GetScalabilityWarningLabel) .MenuStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("EditorViewportToolBar.WarningButton")) .OnGetMenuContent(this, &SCommonEditorViewportToolbarBase::GetScalabilityWarningMenuContent) .Visibility(this, &SCommonEditorViewportToolbarBase::GetScalabilityWarningVisibility) .ToolTipText_Static(&UE::UnrealEd::GetScalabilityWarningTooltip) ]
346 Вызывает ExtendLeftAlignedToolbarSlots(MainBox, SharedThis(this))
349 Операция — MainBox->AddSlot() .Padding(ToolbarSlotPadding) .HAlign(HAlign_Right) [ SNew(STransformViewportToolBar) .Viewport(ViewportRef) .CommandList(ViewportRef->GetCommandList()) .Extenders(GetInfoProvider().GetExtenders()) .Visibility(ViewportRef, &SEditorViewport::GetTransformToolbarVisibility) ]
366 Объявляет — const bool bUseUpgradedToolbar = !bHasExtendedLeftSide && bUsesDefaultViewMenu;
367 Если (bUseUpgradedToolbar)
369   Объявляет — const FName ViewportToolbarName = "UnrealEd.ViewportToolbar";
371   Если (!UToolMenus::Get()->IsMenuRegistered(ViewportToolbarName))
373     Объявляет — UToolMenu* const ViewportToolbarMenu = UToolMenus::Get()->RegisterMenu( ViewportToolbarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar );
377     Записывает в ViewportToolbarMenu->StyleName значение "ViewportToolbar"
379     Объявляет — FToolMenuSection& LeftSection = ViewportToolbarMenu->AddSection("Left");
381     Вызывает LeftSection.AddEntry(UE::UnrealEd::CreateTransformsSubmenu())
382     Вызывает LeftSection.AddEntry(UE::UnrealEd::CreateSnappingSubmenu())
385     Объявляет — FToolMenuSection& RightSection = ViewportToolbarMenu->AddSection("Right");
386     Записывает в RightSection.Alignment значение EToolMenuSectionAlign::Last
389     Вызывает RightSection.AddEntry(UE::UnrealEd::CreateCameraSubmenu(UE::UnrealEd::FViewportCameraMenuOptions().ShowAll()))
395     Если (!UToolMenus::Get()->IsMenuRegistered("UnrealEd.ViewportToolbar.View"))
397       Вызывает UToolMenus::Get()->RegisterMenu("UnrealEd.ViewportToolbar.View")
401     Вызывает UToolMenus::Get()->RegisterMenu( "UnrealEd.ViewportToolbar.ViewModes", "UnrealEd.ViewportToolbar.View" )
405     Вызывает RightSection.AddEntry(UE::UnrealEd::CreateViewModesSubmenu())
411     Если (!UToolMenus::Get()->IsMenuRegistered("ViewportToolbarBase.Show"))
413       Вызывает UToolMenus::Get()->RegisterMenu("ViewportToolbarBase.Show")
415     Вызывает UToolMenus::Get()->RegisterMenu(UToolMenus::JoinMenuPaths(ViewportToolbarName, "Show"), "ViewportToolbarBase.Show")
417     Вызывает RightSection.AddEntry(UE::UnrealEd::CreateShowSubmenu( FNewToolMenuDelegate::CreateLambda([](UToolMenu* Submenu) { Submenu->AddDynamicSection("Flags", FNewToolMenuDelegate::CreateLambda([](UToolMenu* Menu) { TSharedPtr<const SCommonEditorViewportToolbarBase> ToolbarWidget = UE::UnrealEd::Private::FindToolbarWidget(Menu); if (!ToolbarWidget) { return; } if (!ToolbarWidget->bIsGeneratingToolMenuWidget) { if (TSharedPtr<SWidget> LegacyWidget = ToolbarWidget->MakeLegacyShowMenu()) { // Display legacy menu Menu->AddSection("LegacyWidget").AddEntry(FToolMenuEntry::InitWidget( "LegacyWidget", LegacyWidget.ToSharedRef(), FText::GetEmpty(), // No label true, // No indent true, // Searchable true // No padding )); } else { ToolbarWidget->FillShowFlagsMenu(Menu); } } })); }) ))
452     Вызывает RightSection.AddEntry(UE::UnrealEd::CreatePerformanceAndScalabilitySubmenu())
454     Вызывает RightSection.AddEntry(UE::UnrealEd::CreateAssetViewerProfileSubmenu())
456     Вызывает RightSection.AddDynamicEntry("LegacyOptionsMenu", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& Section) { TSharedPtr<const SCommonEditorViewportToolbarBase> ToolbarWidget = UE::UnrealEd::Private::FindToolbarWidget(Section); if (!ToolbarWidget) { return; } if (ToolbarWidget->ShouldCreateOptionsMenu()) { Section.AddSubMenu( "Settings", LOCTEXT("SettingsSubmenuLabel", "Settings"), LOCTEXT("SettingsSubmenuTooltip", "Viewport-related settings"), FNewToolMenuDelegate::CreateLambda([](UToolMenu* Submenu) { Submenu->AddDynamicSection("Settings", FNewToolMenuDelegate::CreateLambda([](UToolMenu* Menu) { TSharedPtr<const SCommonEditorViewportToolbarBase> Toolbar = UE::UnrealEd::Private::FindToolbarWidget(Menu); if (!Toolbar) { return; } FToolMenuSection& Section = Menu->FindOrAddSection("Settings", LOCTEXT("SettingsSectionLabel", "Settings")); FMenuBuilder LegacyMenuBuilder(true, nullptr); Toolbar->ExtendOptionsMenu(LegacyMenuBuilder); Section.AddEntry(FToolMenuEntry::InitWidget( "LegacySettingsMenus", LegacyMenuBuilder.MakeWidget(), FText::GetEmpty(), // No label true, // No indent true, // Searchable true // No padding )); })); }) ); } }))
499   Объявляет — FToolMenuContext ViewportToolbarContext;
501   Вызывает ViewportToolbarContext.AppendCommandList(GetInfoProvider().GetViewportWidget()->GetCommandList())
503   Объявляет — UCommonViewportToolbarBaseMenuContext* Context = NewObject<UCommonViewportToolbarBaseMenuContext>();
504   Записывает в Context->ToolbarWidget значение SharedThis(this)
506   Записывает в Context->Viewport значение GetInfoProvider().GetViewportWidget()
507   Вызывает Context->IsViewModeSupported.BindSP(this, &SCommonEditorViewportToolbarBase::IsViewModeSupported)
509   Вызывает ViewportToolbarContext.AddObject(Context)
510   Вызывает ViewportToolbarContext.AddExtender(GetViewMenuExtender())
513   Записывает в bIsGeneratingToolMenuWidget значение true
514   Объявляет — TSharedRef<SWidget> ToolMenuWidget = UToolMenus::Get()->GenerateWidget(ViewportToolbarName, ViewportToolbarContext);
515   Записывает в bIsGeneratingToolMenuWidget значение false
518   Операция — ChildSlot [ SNew( SBorder ) .BorderImage(FAppStyle::Get().GetBrush("EditorViewportToolBar.Background")) .Cursor(EMouseCursor::Default) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .Visibility_Lambda([] { PRAGMA_DISABLE_DEPRECATION_WARNINGS return UE::UnrealEd::ShowNewViewportToolbars() ? EVisibility::Visible: EVisibility::Collapsed; PRAGMA_ENABLE_DEPRECATION_WARNINGS }) [ ToolMenuWidget ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .Visibility_Lambda([] { PRAGMA_DISABLE_DEPRECATION_WARNINGS return UE::UnrealEd::ShowOldViewportToolbars() ? EVisibility::Visible: EVisibility::Collapsed; PRAGMA_ENABLE_DEPRECATION_WARNINGS }) [ MainBox ] ] ] ]
557   Если (InInfoProvider)
559     Если (TSharedPtr<SEditorViewport> Viewport = InInfoProvider->GetViewportWidget())
561       Вызывает Viewport->MarkLegacyToolbarChildAsAutomaticallyUpgradable(ChildSlot.GetWidget())
565 Иначе
567   Операция — ChildSlot [ SNew( SBorder ) .BorderImage(FAppStyle::Get().GetBrush("EditorViewportToolBar.Background")) .Cursor(EMouseCursor::Default) [ MainBox ] ]
578 Вызывает SViewportToolBar::Construct(SViewportToolBar::FArguments())
```

<a id="sym-1132101"></a>

## SCommonEditorViewportToolbarBase::Construct::__anonbd6a1f460402

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 419 · function

```
SCommonEditorViewportToolbarBase::Construct::__anonbd6a1f460402(UToolMenu* Submenu)
```

Лямбда AST · строки 419–448

```
418 Захват лямбды — []
420 Вызывает Submenu->AddDynamicSection("Flags", FNewToolMenuDelegate::CreateLambda([](UToolMenu* Menu) { TSharedPtr<const SCommonEditorViewportToolbarBase> ToolbarWidget = UE::UnrealEd::Private::FindToolbarWidget(Menu); if (!ToolbarWidget) { return; } if (!ToolbarWidget->bIsGeneratingToolMenuWidget) { if (TSharedPtr<SWidget> LegacyWidget = ToolbarWidget->MakeLegacyShowMenu()) { // Display legacy menu Menu->AddSection("LegacyWidget").AddEntry(FToolMenuEntry::InitWidget( "LegacyWidget", LegacyWidget.ToSharedRef(), FText::GetEmpty(), // No label true, // No indent true, // Searchable true // No padding )); } else { ToolbarWidget->FillShowFlagsMenu(Menu); } } }))
```

<a id="sym-1132102"></a>

## SCommonEditorViewportToolbarBase::Construct::__anonbd6a1f460402::__anonbd6a1f460502

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 421 · function

```
SCommonEditorViewportToolbarBase::Construct::__anonbd6a1f460402::__anonbd6a1f460502(UToolMenu* Menu)
```

Лямбда AST · строки 421–447

```
420 Захват лямбды — []
422 Объявляет — TSharedPtr<const SCommonEditorViewportToolbarBase> ToolbarWidget = UE::UnrealEd::Private::FindToolbarWidget(Menu);
423 Если (!ToolbarWidget)
425   Завершает вызов без значения
428 Если (!ToolbarWidget->bIsGeneratingToolMenuWidget)
430   Если (TSharedPtr<SWidget> LegacyWidget = ToolbarWidget->MakeLegacyShowMenu())
433     Вызывает Menu->AddSection("LegacyWidget").AddEntry(FToolMenuEntry::InitWidget( "LegacyWidget", LegacyWidget.ToSharedRef(), FText::GetEmpty(), // No label true, // No indent true, // Searchable true // No padding ))
442   Иначе
444     Вызывает ToolbarWidget->FillShowFlagsMenu(Menu)
```

<a id="sym-1132103"></a>

## SCommonEditorViewportToolbarBase::Construct::__anonbd6a1f460602

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 457 · function

```
SCommonEditorViewportToolbarBase::Construct::__anonbd6a1f460602(FToolMenuSection& Section)
```

Лямбда AST · строки 457–495

```
456 Захват лямбды — []
458 Объявляет — TSharedPtr<const SCommonEditorViewportToolbarBase> ToolbarWidget = UE::UnrealEd::Private::FindToolbarWidget(Section);
459 Если (!ToolbarWidget)
461   Завершает вызов без значения
464 Если (ToolbarWidget->ShouldCreateOptionsMenu())
466   Вызывает Section.AddSubMenu( "Settings", LOCTEXT("SettingsSubmenuLabel", "Settings"), LOCTEXT("SettingsSubmenuTooltip", "Viewport-related settings"), FNewToolMenuDelegate::CreateLambda([](UToolMenu* Submenu) { Submenu->AddDynamicSection("Settings", FNewToolMenuDelegate::CreateLambda([](UToolMenu* Menu) { TSharedPtr<const SCommonEditorViewportToolbarBase> Toolbar = UE::UnrealEd::Private::FindToolbarWidget(Menu); if (!Toolbar) { return; } FToolMenuSection& Section = Menu->FindOrAddSection("Settings", LOCTEXT("SettingsSectionLabel", "Settings")); FMenuBuilder LegacyMenuBuilder(true, nullptr); Toolbar->ExtendOptionsMenu(LegacyMenuBuilder); Section.AddEntry(FToolMenuEntry::InitWidget( "LegacySettingsMenus", LegacyMenuBuilder.MakeWidget(), FText::GetEmpty(), // No label true, // No indent true, // Searchable true // No padding )); })); }) )
```

<a id="sym-1132104"></a>

## SCommonEditorViewportToolbarBase::Construct::__anonbd6a1f460602::__anonbd6a1f460702

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 471 · function

```
SCommonEditorViewportToolbarBase::Construct::__anonbd6a1f460602::__anonbd6a1f460702(UToolMenu* Submenu)
```

Лямбда AST · строки 471–492

```
470 Захват лямбды — []
472 Вызывает Submenu->AddDynamicSection("Settings", FNewToolMenuDelegate::CreateLambda([](UToolMenu* Menu) { TSharedPtr<const SCommonEditorViewportToolbarBase> Toolbar = UE::UnrealEd::Private::FindToolbarWidget(Menu); if (!Toolbar) { return; } FToolMenuSection& Section = Menu->FindOrAddSection("Settings", LOCTEXT("SettingsSectionLabel", "Settings")); FMenuBuilder LegacyMenuBuilder(true, nullptr); Toolbar->ExtendOptionsMenu(LegacyMenuBuilder); Section.AddEntry(FToolMenuEntry::InitWidget( "LegacySettingsMenus", LegacyMenuBuilder.MakeWidget(), FText::GetEmpty(), // No label true, // No indent true, // Searchable true // No padding )); }))
```

<a id="sym-1132105"></a>

## SCommonEditorViewportToolbarBase::Construct::__anonbd6a1f460602::__anonbd6a1f460702::__anonbd6a1f460802

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 473 · function

```
SCommonEditorViewportToolbarBase::Construct::__anonbd6a1f460602::__anonbd6a1f460702::__anonbd6a1f460802(UToolMenu* Menu)
```

Лямбда AST · строки 473–491

```
472 Захват лямбды — []
474 Объявляет — TSharedPtr<const SCommonEditorViewportToolbarBase> Toolbar = UE::UnrealEd::Private::FindToolbarWidget(Menu);
475 Если (!Toolbar)
477   Завершает вызов без значения
480 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("Settings", LOCTEXT("SettingsSectionLabel", "Settings"));
481 Объявляет — FMenuBuilder LegacyMenuBuilder(true, nullptr);
482 Вызывает Toolbar->ExtendOptionsMenu(LegacyMenuBuilder)
483 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget( "LegacySettingsMenus", LegacyMenuBuilder.MakeWidget(), FText::GetEmpty(), // No label true, // No indent true, // Searchable true // No padding ))
```

<a id="sym-1132106"></a>

## SCommonEditorViewportToolbarBase::Construct::__anonbd6a1f460902

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 530 · function

```
SCommonEditorViewportToolbarBase::Construct::__anonbd6a1f460902
```

Лямбда AST с фрагментами · строки 530–534

```
529 Захват лямбды — []
531 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return UE::UnrealEd::ShowNewViewportToolbars() ? EVisibility::Visible: EVisibility::Collapsed;
533 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1132107"></a>

## SCommonEditorViewportToolbarBase::Construct::__anonbd6a1f460a02

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 544 · function

```
SCommonEditorViewportToolbarBase::Construct::__anonbd6a1f460a02
```

Лямбда AST с фрагментами · строки 544–548

```
543 Захват лямбды — []
545 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return UE::UnrealEd::ShowOldViewportToolbars() ? EVisibility::Visible: EVisibility::Collapsed;
547 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1132108"></a>

## SCommonEditorViewportToolbarBase::ConstructScreenPercentageMenu

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 581 · function

```
void SCommonEditorViewportToolbarBase::ConstructScreenPercentageMenu(FMenuBuilder & MenuBuilder,FEditorViewportClient * InViewportClient)
```

Передаёт управление UE::UnrealEd::Private::AddScreenPercentageMenu с аргументами MenuBuilder, InViewportClient. Сам вызов записан как отдельная инструкция.

AST · строки 581–584

```
583 Вызывает UE::UnrealEd::Private::AddScreenPercentageMenu(MenuBuilder, InViewportClient)
```

<a id="sym-1132109"></a>

## SCommonEditorViewportToolbarBase::GetCameraMenuLabel

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 586 · function

```
FText SCommonEditorViewportToolbarBase::GetCameraMenuLabel() const
```

AST · строки 586–589

```
588 Возвращает UE::UnrealEd::GetCameraSubmenuLabelFromViewportType(GetViewportClient().GetViewportType())
```

<a id="sym-1132110"></a>

## SCommonEditorViewportToolbarBase::GetCameraMenuIcon

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 591 · function

```
FSlateIcon SCommonEditorViewportToolbarBase::GetCameraMenuIcon() const
```

AST · строки 591–594

```
593 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), UE::UnrealEd::GetCameraSubmenuIconFNameFromViewportType(GetViewportClient().GetViewportType()))
```

<a id="sym-1132111"></a>

## SCommonEditorViewportToolbarBase::GetViewModeOptionsVisibility

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 596 · function

```
EVisibility SCommonEditorViewportToolbarBase::GetViewModeOptionsVisibility() const
```

AST · строки 596–607

```
598 Объявляет — const FEditorViewportClient& ViewClient = GetViewportClient();
599 Если (ViewClient.GetViewMode() == VMI_MeshUVDensityAccuracy || ViewClient.GetViewMode() == VMI_MaterialTextureScaleAccuracy || ViewClient.GetViewMode() == VMI_RequiredTextureResolution)
601   Возвращает EVisibility::SelfHitTestInvisible
603 Иначе
605   Возвращает EVisibility::Collapsed
```

<a id="sym-1132112"></a>

## SCommonEditorViewportToolbarBase::GenerateViewModeOptionsMenu

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 609 · function

```
TSharedRef<SWidget> SCommonEditorViewportToolbarBase::GenerateViewModeOptionsMenu() const
```

AST · строки 609–626

```
611 Вызывает GetInfoProvider().OnFloatingButtonClicked()
612 Объявляет — TSharedRef<SEditorViewport> ViewportRef = GetInfoProvider().GetViewportWidget();
613 Объявляет — TSharedRef<FEditorViewportClient> ViewClient = GetInfoProvider().GetViewportWidget()->GetViewportClient().ToSharedRef();
614 Объявляет — const UWorld* World = ViewClient->GetWorld();
616 Объявляет — FMenuBuilder MenuBuilder( true, ViewportRef->GetCommandList() );
617 Объявляет — const UE::UnrealEd::FViewModeOptionsArgs ViewModeArgs { .ViewModeIndex = ViewClient->GetViewMode(), .FeatureLevel = World ? World->GetFeatureLevel() : GMaxRHIFeatureLevel, .ParamNameMap = ViewClient->GetViewModeParamNameMap(), .ViewportClient = ViewClient };
624 Вызывает BuildViewModeOptionsMenu(MenuBuilder, ViewModeArgs)
625 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1132113"></a>

## SCommonEditorViewportToolbarBase::GenerateOptionsMenu

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 629 · function

```
TSharedRef<SWidget> SCommonEditorViewportToolbarBase::GenerateOptionsMenu() const
```

AST · строки 629–672

```
631 Вызывает GetInfoProvider().OnFloatingButtonClicked()
632 Объявляет — TSharedRef<SEditorViewport> ViewportRef = GetInfoProvider().GetViewportWidget();
634 Объявляет — const bool bIsPerspective = GetViewportClient().GetViewportType() == LVT_Perspective;
636 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
637 Объявляет — FMenuBuilder OptionsMenuBuilder(bInShouldCloseWindowAfterMenuSelection, ViewportRef->GetCommandList());
639 Вызывает OptionsMenuBuilder.BeginSection("LevelViewportViewportOptions", LOCTEXT("OptionsMenuHeader", "Viewport Options") )
641 Вызывает OptionsMenuBuilder.AddMenuEntry( FEditorViewportCommands::Get().ToggleRealTime )
642 Вызывает OptionsMenuBuilder.AddMenuEntry( FEditorViewportCommands::Get().ToggleStats )
643 Вызывает OptionsMenuBuilder.AddMenuEntry( FEditorViewportCommands::Get().ToggleFPS )
645 Если (bIsPerspective)
647   Вызывает OptionsMenuBuilder.AddWidget( UE::UnrealEd::CreateFOVMenuWidget(ViewportRef), LOCTEXT("FOVAngle", "Field of View (H)") )
648   Вызывает OptionsMenuBuilder.AddWidget( UE::UnrealEd::CreateFarViewPlaneMenuWidget(ViewportRef), LOCTEXT("FarViewPlane", "Far View Plane") )
651 Вызывает UE::UnrealEd::Private::AddScreenPercentageMenu(OptionsMenuBuilder, &GetViewportClient())
653 Вызывает OptionsMenuBuilder.EndSection()
655 Объявляет — TSharedPtr<SAssetEditorViewport> AssetEditorViewportPtr = StaticCastSharedRef<SAssetEditorViewport>(ViewportRef);
656 Если (AssetEditorViewportPtr.IsValid())
658   Вызывает OptionsMenuBuilder.BeginSection("EditorViewportLayouts")
660   Вызывает OptionsMenuBuilder.AddSubMenu( LOCTEXT("ConfigsSubMenu", "Layouts"), FText::GetEmpty(), FNewMenuDelegate::CreateSP(AssetEditorViewportPtr.Get(), &SAssetEditorViewport::GenerateLayoutMenu))
665   Вызывает OptionsMenuBuilder.EndSection()
668 Вызывает ExtendOptionsMenu(OptionsMenuBuilder)
671 Возвращает OptionsMenuBuilder.MakeWidget()
```

<a id="sym-1132114"></a>

## SCommonEditorViewportToolbarBase::GenerateCameraMenu

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 674 · function

```
TSharedRef<SWidget> SCommonEditorViewportToolbarBase::GenerateCameraMenu() const
```

AST · строки 674–680

```
676 Вызывает GetInfoProvider().OnFloatingButtonClicked()
677 Объявляет — TSharedRef<SEditorViewport> ViewportRef = GetInfoProvider().GetViewportWidget();
679 Возвращает UE::UnrealEd::CreateCameraMenuWidget(ViewportRef)
```

<a id="sym-1132115"></a>

## SCommonEditorViewportToolbarBase::GenerateShowMenu

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 682 · function

```
TSharedRef<SWidget> SCommonEditorViewportToolbarBase::GenerateShowMenu() const
```

AST · строки 682–717

```
684 Если (bIsBuildingToolMenu)
687   Возвращает SNullWidget::NullWidget
690 Вызывает GetInfoProvider().OnFloatingButtonClicked()
692 Объявляет — static const FName MenuName("ViewportToolbarBase.Show");
693 Если (!UToolMenus::Get()->IsMenuRegistered(MenuName))
695   Объявляет — UToolMenu* ShowMenu = UToolMenus::Get()->RegisterMenu(MenuName);
696   Вызывает ShowMenu->AddDynamicSection("Flags", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { if (UCommonViewportToolbarBaseMenuContext* ContextObject = InMenu->FindContext<UCommonViewportToolbarBaseMenuContext>()) { if (TSharedPtr<const SCommonEditorViewportToolbarBase> ToolbarWidgetPin = ContextObject->ToolbarWidget.Pin()) { ToolbarWidgetPin->FillShowFlagsMenu(InMenu); } } }))
708 Объявляет — FToolMenuContext NewMenuContext;
709 Объявляет — UCommonViewportToolbarBaseMenuContext* ContextObject = NewObject<UCommonViewportToolbarBaseMenuContext>();
710 Записывает в ContextObject->ToolbarWidget значение SharedThis(this)
711 Вызывает NewMenuContext.AddObject(ContextObject)
712 Если (TSharedPtr<SEditorViewport> ViewportWidget = GetInfoProvider().GetViewportWidget())
714   Вызывает NewMenuContext.AppendCommandList(GetInfoProvider().GetViewportWidget()->GetCommandList())
716 Возвращает UToolMenus::Get()->GenerateWidget(MenuName, NewMenuContext)
```

<a id="sym-1132116"></a>

## SCommonEditorViewportToolbarBase::GenerateShowMenu::__anonbd6a1f460b02

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 697 · function

```
SCommonEditorViewportToolbarBase::GenerateShowMenu::__anonbd6a1f460b02(UToolMenu* InMenu)
```

Лямбда AST · строки 697–705

```
696 Захват лямбды — []
698 Если (UCommonViewportToolbarBaseMenuContext* ContextObject = InMenu->FindContext<UCommonViewportToolbarBaseMenuContext>())
700   Если (TSharedPtr<const SCommonEditorViewportToolbarBase> ToolbarWidgetPin = ContextObject->ToolbarWidget.Pin())
702     Вызывает ToolbarWidgetPin->FillShowFlagsMenu(InMenu)
```

<a id="sym-1132117"></a>

## SCommonEditorViewportToolbarBase::FillShowFlagsMenu

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 719 · function

```
void SCommonEditorViewportToolbarBase::FillShowFlagsMenu(UToolMenu * InMenu) const
```

AST · строки 719–722

```
721 Вызывает FShowFlagMenuCommands::Get().BuildShowFlagsMenu(InMenu)
```

<a id="sym-1132118"></a>

## SCommonEditorViewportToolbarBase::GenerateFOVMenu

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 724 · function

```
TSharedRef<SWidget> SCommonEditorViewportToolbarBase::GenerateFOVMenu() const
```

AST · строки 724–751

```
726 Объявляет — const float FOVMin = 5.f;
727 Объявляет — const float FOVMax = 170.f;
729 Возвращает SNew( SBox ) .HAlign( HAlign_Right ) [ SNew( SBox ) .Padding( FMargin(4.0f, 0.0f, 0.0f, 0.0f) ) .WidthOverride( 100.0f ) [ SNew ( SBorder ) .BorderImage(FAppStyle::Get().GetBrush("Menu.WidgetBorder")) .Padding(FMargin(1.0f)) [ SNew(SSpinBox<float>) .Style(&FAppStyle::Get(), "Menu.SpinBox") .Font( FAppStyle::GetFontStyle( TEXT( "MenuItem.Font" ) ) ) .MinValue(FOVMin) .MaxValue(FOVMax) .Value(this, &SCommonEditorViewportToolbarBase::OnGetFOVValue) .OnValueChanged(this, &SCommonEditorViewportToolbarBase::OnFOVValueChanged) ] ] ]
```

<a id="sym-1132119"></a>

## SCommonEditorViewportToolbarBase::OnGetFOVValue

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 753 · function

```
float SCommonEditorViewportToolbarBase::OnGetFOVValue() const
```

AST · строки 753–756

```
755 Возвращает GetViewportClient().ViewFOV
```

<a id="sym-1132120"></a>

## SCommonEditorViewportToolbarBase::OnFOVValueChanged

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 758 · function

```
void SCommonEditorViewportToolbarBase::OnFOVValueChanged(float NewValue) const
```

AST · строки 758–764

```
760 Объявляет — FEditorViewportClient& ViewportClient = GetViewportClient();
761 Записывает в ViewportClient.FOVAngle значение NewValue
762 Записывает в ViewportClient.ViewFOV значение NewValue
763 Вызывает ViewportClient.Invalidate()
```

<a id="sym-1132121"></a>

## SCommonEditorViewportToolbarBase::GenerateFarViewPlaneMenu

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 766 · function

```
TSharedRef<SWidget> SCommonEditorViewportToolbarBase::GenerateFarViewPlaneMenu() const
```

AST · строки 766–791

```
768 Возвращает SNew(SBox) .HAlign(HAlign_Right) [ SNew(SBox) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .WidthOverride(100.0f) [ SNew ( SBorder ) .BorderImage(FAppStyle::Get().GetBrush("Menu.WidgetBorder")) .Padding(FMargin(1.0f)) [ SNew(SSpinBox<float>) .Style(&FAppStyle::Get(), "Menu.SpinBox") .ToolTipText(LOCTEXT("FarViewPlaneTooltip", "Distance to use as the far view plane, or zero to enable an infinite far view plane")) .MinValue(0.0f) .MaxValue(100000.0f) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .Value(this, &SCommonEditorViewportToolbarBase::OnGetFarViewPlaneValue) .OnValueChanged(const_cast<SCommonEditorViewportToolbarBase*>(this), &SCommonEditorViewportToolbarBase::OnFarViewPlaneValueChanged) ] ] ]
```

<a id="sym-1132122"></a>

## SCommonEditorViewportToolbarBase::OnGetFarViewPlaneValue

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 793 · function

```
float SCommonEditorViewportToolbarBase::OnGetFarViewPlaneValue() const
```

AST · строки 793–796

```
795 Возвращает GetViewportClient().GetFarClipPlaneOverride()
```

<a id="sym-1132123"></a>

## SCommonEditorViewportToolbarBase::OnFarViewPlaneValueChanged

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 798 · function

```
void SCommonEditorViewportToolbarBase::OnFarViewPlaneValueChanged(float NewValue)
```

AST · строки 798–803

```
800 Объявляет — FEditorViewportClient& ViewportClient = GetViewportClient();
801 Вызывает ViewportClient.OverrideFarClipPlane(NewValue)
802 Вызывает ViewportClient.Invalidate()
```

<a id="sym-1132124"></a>

## SCommonEditorViewportToolbarBase::OnRealtimeWarningClicked

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 805 · function

```
FReply SCommonEditorViewportToolbarBase::OnRealtimeWarningClicked()
```

AST · строки 805–811

```
807 Объявляет — FEditorViewportClient& ViewportClient = GetViewportClient();
808 Вызывает ViewportClient.SetRealtime(true)
810 Возвращает FReply::Handled()
```

<a id="sym-1132125"></a>

## SCommonEditorViewportToolbarBase::GetRealtimeWarningVisibility

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 813 · function

```
EVisibility SCommonEditorViewportToolbarBase::GetRealtimeWarningVisibility() const
```

AST · строки 813–818

```
815 Объявляет — FEditorViewportClient& ViewportClient = GetViewportClient();
817 Возвращает !ViewportClient.IsRealtime() && !ViewportClient.IsRealtimeOverrideSet() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1132126"></a>

## SCommonEditorViewportToolbarBase::GetCombinedExtenderList

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 820 · function

```
TSharedPtr<FExtender> SCommonEditorViewportToolbarBase::GetCombinedExtenderList(TSharedRef<FExtender> MenuExtender) const
```

AST · строки 820–830

```
822 Объявляет — TSharedPtr<FExtender> HostEditorExtenders = GetInfoProvider().GetExtenders();
824 Объявляет — TArray<TSharedPtr<FExtender>> Extenders;
825 Вызывает Extenders.Reserve(2)
826 Вызывает Extenders.Add(HostEditorExtenders)
827 Вызывает Extenders.Add(MenuExtender)
829 Возвращает FExtender::Combine(Extenders)
```

<a id="sym-1132127"></a>

## SCommonEditorViewportToolbarBase::GetViewMenuExtender

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 832 · function

```
TSharedPtr<FExtender> SCommonEditorViewportToolbarBase::GetViewMenuExtender() const
```

AST · строки 832–842

```
834 Объявляет — TSharedRef<FExtender> ViewModeExtender(new FExtender());
835 Вызывает ViewModeExtender->AddMenuExtension( TEXT("ViewMode"), EExtensionHook::After, GetInfoProvider().GetViewportWidget()->GetCommandList(), FMenuExtensionDelegate::CreateSP(const_cast<SCommonEditorViewportToolbarBase*>(this), &SCommonEditorViewportToolbarBase::CreateViewMenuExtensions))
841 Возвращает GetCombinedExtenderList(ViewModeExtender)
```

<a id="sym-1132128"></a>

## SCommonEditorViewportToolbarBase::CreateViewMenuExtensions

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 844 · function

```
void SCommonEditorViewportToolbarBase::CreateViewMenuExtensions(FMenuBuilder & MenuBuilder)
```

AST · строки 844–855

```
846 Вызывает MenuBuilder.BeginSection("LevelViewportDeferredRendering", LOCTEXT("DeferredRenderingHeader", "Deferred Rendering") )
847 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1132129"></a>

## SCommonEditorViewportToolbarBase::GetInfoProvider

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 857 · function

```
ICommonEditorViewportToolbarInfoProvider & SCommonEditorViewportToolbarBase::GetInfoProvider() const
```

Границы Ctags · строки 857–860

```
859 Возвращает *InfoProviderPtr.Pin().Get()
```

<a id="sym-1132130"></a>

## SCommonEditorViewportToolbarBase::GetViewportClient

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 862 · function

```
FEditorViewportClient & SCommonEditorViewportToolbarBase::GetViewportClient() const
```

Границы Ctags · строки 862–865

```
864 Возвращает *GetInfoProvider().GetViewportWidget()->GetViewportClient().Get()
```

<a id="sym-1132131"></a>

## SCommonEditorViewportToolbarBase::MakeViewMenu

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 867 · function

```
TSharedRef<SEditorViewportViewMenu> SCommonEditorViewportToolbarBase::MakeViewMenu()
```

AST · строки 867–877

```
870 Записывает в bUsesDefaultViewMenu значение true
872 Объявляет — TSharedRef<SEditorViewport> ViewportRef = GetInfoProvider().GetViewportWidget();
874 Возвращает SNew(SEditorViewportViewMenu, ViewportRef, SharedThis(this)) .Cursor(EMouseCursor::Default) .MenuExtenders(GetViewMenuExtender())
```

<a id="sym-1132132"></a>

## SCommonEditorViewportToolbarBase::GetScalabilityWarningLabel

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 879 · function

```
FText SCommonEditorViewportToolbarBase::GetScalabilityWarningLabel() const
```

AST · строки 879–888

```
881 Объявляет — const int32 QualityLevel = Scalability::GetQualityLevels().GetMinQualityLevel();
882 Если (QualityLevel >= 0)
884   Возвращает FText::Format(LOCTEXT("ScalabilityWarning", "Scalability: {0}"), Scalability::GetScalabilityNameFromQualityLevel(QualityLevel))
887 Возвращает FText::GetEmpty()
```

<a id="sym-1132133"></a>

## SCommonEditorViewportToolbarBase::GetScalabilityWarningVisibility

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 890 · function

```
EVisibility SCommonEditorViewportToolbarBase::GetScalabilityWarningVisibility() const
```

AST · строки 890–894

```
892 Возвращает UE::UnrealEd::IsScalabilityWarningVisible() && GetShowScalabilityMenu() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1132134"></a>

## SCommonEditorViewportToolbarBase::GetScalabilityWarningMenuContent

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 896 · function

```
TSharedRef<SWidget> SCommonEditorViewportToolbarBase::GetScalabilityWarningMenuContent() const
```

AST · строки 896–904

```
898 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SNew(SScalabilitySettings) ]
```

<a id="sym-1132135"></a>

## SCommonEditorViewportToolbarBase::MakeLegacyShowMenu

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 912 · function

```
TSharedPtr<SWidget> SCommonEditorViewportToolbarBase::MakeLegacyShowMenu() const
```

AST · строки 912–919

```
914 Записывает в bIsBuildingToolMenu значение true
915 Объявляет — const TSharedRef<SWidget> Menu = GenerateShowMenu();
916 Записывает в bIsBuildingToolMenu значение false
918 Возвращает Menu == SNullWidget::NullWidget ? TSharedPtr<SWidget>(nullptr) : Menu.ToSharedPtr()
```

<a id="sym-1132136"></a>

## SCommonEditorViewportToolbarBase::ExtendOptionsMenu

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 921 · function

```
void SCommonEditorViewportToolbarBase::ExtendOptionsMenu(FMenuBuilder & OptionsMenuBuilder) const
```

Выполняет присваивание bHasExtendedSettingsMenu из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 921–925

```
924 Записывает в bHasExtendedSettingsMenu значение false
```

<a id="sym-1132137"></a>

## SCommonEditorViewportToolbarBase::ExtendLeftAlignedToolbarSlots

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 927 · function

```
void SCommonEditorViewportToolbarBase::ExtendLeftAlignedToolbarSlots(TSharedPtr<SHorizontalBox> MainBoxPtr,TSharedPtr<SViewportToolBar> ParentToolBarPtr) const
```

Выполняет присваивание bHasExtendedLeftSide из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 927–931

```
930 Записывает в bHasExtendedLeftSide значение false
```

<a id="sym-1132138"></a>

## SCommonEditorViewportToolbarBase::ShouldCreateOptionsMenu

Source/Editor/UnrealEd/Private/SCommonEditorViewportToolbarBase.cpp, строка 933 · function

```
bool SCommonEditorViewportToolbarBase::ShouldCreateOptionsMenu() const
```

AST · строки 933–938

```
935 Объявляет — FMenuBuilder LegacyMenuBuilder(true, nullptr);
936 Вызывает ExtendOptionsMenu(LegacyMenuBuilder)
937 Возвращает bHasExtendedSettingsMenu
```

<a id="sym-1132139"></a>

## FComponentClassComboEntry::GetClassDisplayName

Source/Editor/UnrealEd/Private/SComponentClassCombo.cpp, строка 30 · function

```
FString FComponentClassComboEntry::GetClassDisplayName() const
```

AST · строки 30–33

```
32 Возвращает ComponentClass != nullptr ? ComponentClass->GetDisplayNameText().ToString() : ComponentName
```

<a id="sym-1132140"></a>

## FComponentClassComboEntry::GetClassName

Source/Editor/UnrealEd/Private/SComponentClassCombo.cpp, строка 35 · function

```
FString FComponentClassComboEntry::GetClassName() const
```

AST · строки 35–38

```
37 Возвращает ComponentClass != nullptr ? ComponentClass->GetName() : ComponentName
```

<a id="sym-1132141"></a>

## FComponentClassComboEntry::AddReferencedObjects

Source/Editor/UnrealEd/Private/SComponentClassCombo.cpp, строка 40 · function

```
void FComponentClassComboEntry::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 40–54

```
42 Вызывает Collector.AddReferencedObject(ComponentClass.GetGCPtr())
43 Объявляет — UClass* RawClass = ComponentClass;
44 Если (RawClass && RawClass->IsChildOf(UActorComponent::StaticClass()))
46   Записывает в ComponentClass значение RawClass
48 Иначе
50   Записывает в ComponentClass значение nullptr
53 Вызывает Collector.AddReferencedObject(IconClass)
```

<a id="sym-1132142"></a>

## FComponentClassComboEntry::OnBlueprintGeneratedClassUnloaded

Source/Editor/UnrealEd/Private/SComponentClassCombo.cpp, строка 56 · function

```
bool FComponentClassComboEntry::OnBlueprintGeneratedClassUnloaded(UBlueprintGeneratedClass * BlueprintGeneratedClass)
```

AST · строки 56–73

```
58 Объявляет — bool bModified = false;
60 Если (BlueprintGeneratedClass == ComponentClass)
62   Записывает в ComponentClass значение nullptr
63   Записывает в bModified значение true
66 Если (BlueprintGeneratedClass == IconClass)
68   Записывает в IconClass значение nullptr
69   Записывает в bModified значение true
72 Возвращает bModified
```

<a id="sym-1132143"></a>

## SComponentClassCombo::Construct

Source/Editor/UnrealEd/Private/SComponentClassCombo.cpp, строка 75 · function

```
void SComponentClassCombo::Construct(const FArguments & InArgs)
```

AST · строки 75–166

```
77 Записывает в PrevSelectedIndex значение INDEX_NONE
78 Записывает в OnComponentClassSelected значение InArgs._OnComponentClassSelected
79 Записывает в OnSubobjectClassSelected значение InArgs._OnSubobjectClassSelected
80 Записывает в TextFilter значение MakeShared<FTextFilterExpressionEvaluator>(ETextFilterExpressionEvaluatorMode::BasicString)
82 Записывает в ComponentClassFilterData.InitOptions значение MakeShared<FClassViewerInitializationOptions>()
83 Вызывает ComponentClassFilterData.InitOptions->ClassFilters.Append(InArgs._CustomClassFilters)
84 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
85 Записывает в ComponentClassFilterData.ClassFilter значение ClassViewerModule.CreateClassFilter(*ComponentClassFilterData.InitOptions)
86 Записывает в ComponentClassFilterData.FilterFuncs значение ClassViewerModule.CreateFilterFuncs()
87 Вызывает ClassViewerModule.GetOnGlobalClassViewerFilterModified().AddRaw(this, &SComponentClassCombo::UpdateComponentClassList)
89 Вызывает FComponentTypeRegistry::Get().SubscribeToComponentList(ComponentClassList).AddRaw(this, &SComponentClassCombo::UpdateComponentClassList)
91 Вызывает UpdateComponentClassList()
93 Вызывает SAssignNew(ComponentClassListView, SListView<FComponentClassComboEntryPtr>) .ListItemsSource(&FilteredComponentClassList) .OnSelectionChanged( this, &SComponentClassCombo::OnAddComponentSelectionChanged ) .OnGenerateRow( this, &SComponentClassCombo::GenerateAddComponentRow ) .SelectionMode(ESelectionMode::Single)
99 Вызывает SAssignNew(SearchBox, SSearchBox) .HintText( LOCTEXT( "BlueprintAddComponentSearchBoxHint", "Search Components" ) ) .OnTextChanged( this, &SComponentClassCombo::OnSearchBoxTextChanged ) .OnTextCommitted( this, &SComponentClassCombo::OnSearchBoxTextCommitted )
104 Операция — ChildSlot [ SAssignNew(AddNewButton, SPositiveActionButton) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .Text(LOCTEXT("Add", "Add")) .OnComboBoxOpened(this, &SComponentClassCombo::ClearSelection) .MenuContent() [ SNew(SListViewSelectorDropdownMenu<FComponentClassComboEntryPtr>, SearchBox, ComponentClassListView) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(2.0f) [ SNew(SBox) .WidthOverride(250.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(1.f) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SearchBox.ToSharedRef() ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 2.0f) [ SNew(SComboButton) .ContentPadding(0.0f) .ForegroundColor(FSlateColor::UseForeground()) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .HasDownArrow(false) .Visibility(this, &SComponentClassCombo::GetFilterOptionsButtonVisibility) .OnGetMenuContent(this, &SComponentClassCombo::GetFilterOptionsMenuContent) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Settings")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] +SVerticalBox::Slot() .MaxHeight(400) [ ComponentClassListView.ToSharedRef() ] ] ] ] ] ]
163 Вызывает ComponentClassListView->EnableToolTipForceField( true )
165 Вызывает AddNewButton->SetMenuContentWidgetToFocus( SearchBox )
```

<a id="sym-1132144"></a>

## SComponentClassCombo::~SComponentClassCombo

Source/Editor/UnrealEd/Private/SComponentClassCombo.cpp, строка 168 · function

```
SComponentClassCombo::~SComponentClassCombo()
```

AST · строки 168–176

```
170 Вызывает FComponentTypeRegistry::Get().GetOnComponentTypeListChanged().RemoveAll(this)
172 Если (FClassViewerModule* ClassViewerModule = FModuleManager::Get().GetModulePtr<FClassViewerModule>("ClassViewer"))
174   Вызывает ClassViewerModule->GetOnGlobalClassViewerFilterModified().RemoveAll(this)
```

<a id="sym-1132145"></a>

## SComponentClassCombo::ClearSelection

Source/Editor/UnrealEd/Private/SComponentClassCombo.cpp, строка 178 · function

```
void SComponentClassCombo::ClearSelection()
```

AST · строки 178–192

```
180 Вызывает SearchBox->SetText(FText::GetEmpty())
182 Записывает в PrevSelectedIndex значение INDEX_NONE
185 Вызывает ComponentClassListView->SetSelection(NULL, ESelectInfo::OnNavigation)
188 Если (ComponentClassList->Num() > 0)
190   Вызывает ComponentClassListView->RequestScrollIntoView((*ComponentClassList)[0])
```

<a id="sym-1132146"></a>

## SComponentClassCombo::GenerateFilteredComponentList

Source/Editor/UnrealEd/Private/SComponentClassCombo.cpp, строка 194 · function

```
void SComponentClassCombo::GenerateFilteredComponentList()
```

AST · строки 194–277

```
196 Вызывает FilteredComponentClassList.Reset()
198 Объявляет — int32 LastHeadingIndex = INDEX_NONE;
199 Объявляет — FComponentClassComboEntryPtr* LastHeadingPtr = nullptr;
201 Объявляет — int32 LastSeparatorIndex = INDEX_NONE;
202 Объявляет — FComponentClassComboEntryPtr* LastSeparatorPtr = nullptr;
204 Объявляет — const bool bHasFilterText = !TextFilter->GetFilterText().IsEmpty();
206 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < ComponentClassList->Num(); ComponentIndex++)
208   Объявляет — FComponentClassComboEntryPtr& CurrentEntry = (*ComponentClassList)[ComponentIndex];
210   Если (CurrentEntry->IsHeading())
212     Записывает в LastHeadingIndex значение FilteredComponentClassList.Num()
213     Записывает в LastHeadingPtr значение &CurrentEntry
215   Иначе
215     Если (CurrentEntry->IsSeparator())
217       Записывает в LastSeparatorIndex значение FilteredComponentClassList.Num()
218       Записывает в LastSeparatorPtr значение &CurrentEntry
220     Иначе
220       Если (CurrentEntry->IsClass())
223         Объявляет — bool bAllowEntry = !bHasFilterText || CurrentEntry->IsIncludedInFilter();
224         Если (bAllowEntry)
227           Записывает в bAllowEntry значение IsComponentClassAllowed(CurrentEntry)
228           Если (bAllowEntry && bHasFilterText)
231             Объявляет — const FString ComponentName = CurrentEntry->GetClassName();
232             Записывает в bAllowEntry значение TextFilter->TestTextFilter(FBasicStringFilterExpressionContext(ComponentName))
233             Если (!bAllowEntry)
235               Объявляет — const FString FriendlyComponentName = GetSanitizedComponentName(CurrentEntry);
236               Записывает в bAllowEntry значение TextFilter->TestTextFilter(FBasicStringFilterExpressionContext(FriendlyComponentName))
241         Если (bAllowEntry)
244           Если (LastHeadingPtr && LastHeadingIndex != INDEX_NONE)
246             Вызывает FilteredComponentClassList.Insert(*LastHeadingPtr, LastHeadingIndex)
247             Записывает в LastHeadingIndex значение INDEX_NONE
248             Записывает в LastHeadingPtr значение nullptr
252           Если (LastSeparatorPtr && LastSeparatorIndex != INDEX_NONE)
254             Вызывает FilteredComponentClassList.Insert(*LastSeparatorPtr, LastSeparatorIndex)
255             Записывает в LastSeparatorIndex значение INDEX_NONE
256             Записывает в LastSeparatorPtr значение nullptr
260           Вызывает FilteredComponentClassList.Add(CurrentEntry)
265 Если (ComponentClassListView.IsValid())
268   Перебор — for (FComponentClassComboEntryPtr& TestEntry : FilteredComponentClassList)
270     Если (TestEntry->IsClass())
272       Вызывает ComponentClassListView->SetSelection(TestEntry, ESelectInfo::OnNavigation)
273       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1132147"></a>

## SComponentClassCombo::GetCurrentSearchString

Source/Editor/UnrealEd/Private/SComponentClassCombo.cpp, строка 279 · function

```
FText SComponentClassCombo::GetCurrentSearchString() const
```

Возвращает результат TextFilter->GetFilterText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–282

```
281 Возвращает TextFilter->GetFilterText()
```

<a id="sym-1132148"></a>

## SComponentClassCombo::OnSearchBoxTextChanged

Source/Editor/UnrealEd/Private/SComponentClassCombo.cpp, строка 284 · function

```
void SComponentClassCombo::OnSearchBoxTextChanged(const FText & InSearchText)
```

AST · строки 284–290

```
286 Вызывает TextFilter->SetFilterText(InSearchText)
287 Вызывает SearchBox->SetError(TextFilter->GetFilterErrorText())
289 Вызывает UpdateComponentClassList()
```

<a id="sym-1132149"></a>

## SComponentClassCombo::OnSearchBoxTextCommitted

Source/Editor/UnrealEd/Private/SComponentClassCombo.cpp, строка 292 · function

```
void SComponentClassCombo::OnSearchBoxTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 292–302

```
294 Если (CommitInfo == ETextCommit::OnEnter)
296   Объявляет — auto SelectedItems = ComponentClassListView->GetSelectedItems();
297   Если (SelectedItems.Num() > 0)
299     Вызывает ComponentClassListView->SetSelection(SelectedItems[0])
```

<a id="sym-1132150"></a>

## GetAuthoritativeBlueprintClass

Source/Editor/UnrealEd/Private/SComponentClassCombo.cpp, строка 305 · function

```
UClass * GetAuthoritativeBlueprintClass(UBlueprint const * const Blueprint)
```

AST · строки 305–321

```
307 Объявляет — UClass* BpClass = (Blueprint->SkeletonGeneratedClass != nullptr) ? Blueprint->SkeletonGeneratedClass : Blueprint->GeneratedClass;
310 Если (BpClass == nullptr)
312   Записывает в BpClass значение Blueprint->ParentClass
315 Объявляет — UClass* AuthoritativeClass = BpClass;
316 Если (BpClass != nullptr)
318   Записывает в AuthoritativeClass значение BpClass->GetAuthoritativeClass()
320 Возвращает AuthoritativeClass
```

<a id="sym-1132151"></a>

## SComponentClassCombo::OnAddComponentSelectionChanged

Source/Editor/UnrealEd/Private/SComponentClassCombo.cpp, строка 323 · function

```
void SComponentClassCombo::OnAddComponentSelectionChanged(FComponentClassComboEntryPtr InItem,ESelectInfo::Type SelectInfo)
```

AST · строки 323–396

```
325 Если ( InItem.IsValid() && InItem->IsClass() && SelectInfo != ESelectInfo::OnNavigation)
328   Вызывает ClearSelection()
330   Если ( InItem->IsClass() )
333     Вызывает AddNewButton->SetIsMenuOpen(false, false)
335     Если ( OnComponentClassSelected.IsBound() || OnSubobjectClassSelected.IsBound() )
337       Объявляет — UClass* ComponentClass = InItem->GetComponentClass();
338       Если (ComponentClass == nullptr)
341         Если (UObject* LoadedObject = LoadObject<UObject>(nullptr, *InItem->GetComponentPath()))
343           Если (UClass* LoadedClass = Cast<UClass>(LoadedObject))
345             Записывает в ComponentClass значение LoadedClass
347           Иначе
347             Если (UBlueprint* LoadedBP = Cast<UBlueprint>(LoadedObject))
349               Записывает в ComponentClass значение GetAuthoritativeBlueprintClass(LoadedBP)
354       Объявляет — FSubobjectDataHandle NewActorCompHandle = OnSubobjectClassSelected.IsBound() ? OnSubobjectClassSelected.Execute(ComponentClass, InItem->GetComponentCreateAction(), InItem->GetAssetOverride()) : FSubobjectDataHandle::InvalidHandle;
359       Если (NewActorCompHandle.IsValid())
361         Вызывает InItem->GetOnSubobjectCreated().ExecuteIfBound(NewActorCompHandle)
366 Иначе
366   Если ( InItem.IsValid() && SelectInfo != ESelectInfo::OnMouseClick )
368     Объявляет — int32 SelectedIdx = INDEX_NONE;
369     Если (FilteredComponentClassList.Find(InItem, /*out*/ SelectedIdx))
371       Если (!InItem->IsClass())
373         Объявляет — int32 SelectionDirection = SelectedIdx - PrevSelectedIndex;
376         Записывает в PrevSelectedIndex значение SelectedIdx
379         Если (SelectionDirection == 0)
381           Записывает в SelectionDirection значение 1
384         Если (SelectedIdx + SelectionDirection >= 0 && SelectedIdx + SelectionDirection < FilteredComponentClassList.Num())
386           Вызывает ComponentClassListView->SetSelection(FilteredComponentClassList[SelectedIdx + SelectionDirection], ESelectInfo::OnNavigation)
389       Иначе
392         Записывает в PrevSelectedIndex значение SelectedIdx
```

<a id="sym-1132152"></a>

## SComponentClassCombo::GenerateAddComponentRow

Source/Editor/UnrealEd/Private/SComponentClassCombo.cpp, строка 398 · function

```
TSharedRef<ITableRow> SComponentClassCombo::GenerateAddComponentRow(FComponentClassComboEntryPtr Entry,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 398–469

```
400 Вызывает check( Entry->IsHeading() || Entry->IsSeparator() || Entry->IsClass() )
402 Если ( Entry->IsHeading() )
404   Возвращает SNew( STableRow< TSharedPtr<FString> >, OwnerTable ) .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.NoHoverTableRow")) .ShowSelection(false) [ SNew(SBox) .Padding(1.f) [ SNew(STextBlock) .Text(FText::FromString(Entry->GetHeadingText())) .TextStyle(FAppStyle::Get(), TEXT("Menu.Heading")) ] ]
418 Иначе
418   Если ( Entry->IsSeparator() )
420     Возвращает SNew( STableRow< TSharedPtr<FString> >, OwnerTable ) .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.NoHoverTableRow")) .ShowSelection(false) [ SNew(SSeparator) .SeparatorImage(FAppStyle::Get().GetBrush("Menu.Separator")) .Thickness(1.0f) ]
430   Иначе
433     Возвращает SNew( SComboRow< TSharedPtr<FString> >, OwnerTable ) .ToolTip( GetComponentToolTip(Entry) ) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SSpacer) .Size(FVector2D(8.0f,1.0f)) ] +SHorizontalBox::Slot() .Padding(1.0f) .AutoWidth() [ SNew(SImage) .Image( FSlateIconFinder::FindIconBrushForClass( Entry->GetIconOverrideBrushName() == NAME_None ? Entry->GetIconClass() : nullptr, Entry->GetIconOverrideBrushName() ) ) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SSpacer) .Size(FVector2D(3.0f,1.0f)) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .HighlightText(this, &SComponentClassCombo::GetCurrentSearchString) .Text(this, &SComponentClassCombo::GetFriendlyComponentName, Entry) ] ]
```

<a id="sym-1132153"></a>

## SComponentClassCombo::UpdateComponentClassList

Source/Editor/UnrealEd/Private/SComponentClassCombo.cpp, строка 471 · function

```
void SComponentClassCombo::UpdateComponentClassList()
```

AST · строки 471–481

```
474 Вызывает GenerateFilteredComponentList()
477 Если (ComponentClassListView.IsValid())
479   Вызывает ComponentClassListView->RequestListRefresh()
```

<a id="sym-1132154"></a>

## SComponentClassCombo::GetFriendlyComponentName

Source/Editor/UnrealEd/Private/SComponentClassCombo.cpp, строка 483 · function

```
FText SComponentClassCombo::GetFriendlyComponentName(FComponentClassComboEntryPtr Entry) const
```

AST · строки 483–548

```
486 Объявляет — FString FriendlyComponentName;
488 Если ( Entry->GetComponentCreateAction() == EComponentCreateAction::CreateNewCPPClass )
490   Записывает в FriendlyComponentName значение LOCTEXT("NewCPPComponentFriendlyName", "New C++ Component...").ToString()
492 Иначе
492   Если (Entry->GetComponentCreateAction() == EComponentCreateAction::CreateNewBlueprintClass )
494     Записывает в FriendlyComponentName значение LOCTEXT("NewBlueprintComponentFriendlyName", "New Blueprint Script Component...").ToString()
496   Иначе
498     Записывает в FriendlyComponentName значение GetSanitizedComponentName(Entry)
501     Если (Entry->GetComponentClass() != USceneComponent::StaticClass() && Entry->GetComponentNameOverride().IsEmpty())
505       Объявляет — FString AssetName;
506       Объявляет — UObject* PreviousMatchingAsset = NULL;
508       Вызывает FEditorDelegates::LoadSelectedAssetsIfNeeded.Broadcast()
509       Объявляет — USelection* Selection = GEditor->GetSelectedObjects();
510       Цикл — for(FSelectionIterator ObjectIter(*Selection); ObjectIter; ++ObjectIter)
512         Объявляет — UObject* Object = *ObjectIter;
513         Вызывает check(Object)
514         Объявляет — UClass* Class = Object->GetClass();
516         Объявляет — TArray<TSubclassOf<UActorComponent> > ComponentClasses = FComponentAssetBrokerage::GetComponentsForAsset(Object);
517         Цикл — for(int32 ComponentIndex = 0; ComponentIndex < ComponentClasses.Num(); ComponentIndex++)
519           Если (ComponentClasses[ComponentIndex]->IsChildOf(Entry->GetComponentClass()))
521             Если (AssetName.IsEmpty())
524               Записывает в AssetName значение Object->GetName()
525               Записывает в PreviousMatchingAsset значение Object
527             Иначе
531               Если (PreviousMatchingAsset != Object)
533                 Записывает в AssetName значение LOCTEXT("MultipleAssetsForComponentAnnotation", "Multiple Assets").ToString()
534                 Записывает в PreviousMatchingAsset значение Object
541       Если (!AssetName.IsEmpty())
543         Обновляет FriendlyComponentName операцией += с FString(" (") + AssetName + FString(")")
547 Возвращает FText::FromString(FriendlyComponentName)
```

<a id="sym-1132155"></a>

## SComponentClassCombo::GetSanitizedComponentName

Source/Editor/UnrealEd/Private/SComponentClassCombo.cpp, строка 550 · function

```
FString SComponentClassCombo::GetSanitizedComponentName(FComponentClassComboEntryPtr Entry)
```

AST · строки 550–577

```
552 Объявляет — FString DisplayName;
553 Если (Entry->GetComponentNameOverride() != FString())
555   Записывает в DisplayName значение Entry->GetComponentNameOverride()
557 Иначе
557   Если (UClass* ComponentClass = Entry->GetComponentClass())
559     Если (ComponentClass->HasMetaData(TEXT("DisplayName")))
561       Записывает в DisplayName значение ComponentClass->GetMetaData(TEXT("DisplayName"))
563     Иначе
565       Записывает в DisplayName значение ComponentClass->GetDisplayNameText().ToString()
566       Если (!ComponentClass->HasAnyClassFlags(CLASS_CompiledFromBlueprint))
568         Вызывает DisplayName.RemoveFromEnd(TEXT("Component"), ESearchCase::IgnoreCase)
572   Иначе
574     Записывает в DisplayName значение Entry->GetClassDisplayName()
576 Возвращает FName::NameToDisplayString(DisplayName, false)
```

<a id="sym-1132156"></a>

## SComponentClassCombo::GetComponentToolTip

Source/Editor/UnrealEd/Private/SComponentClassCombo.cpp, строка 579 · function

```
TSharedRef<SToolTip> SComponentClassCombo::GetComponentToolTip(FComponentClassComboEntryPtr Entry) const
```

AST · строки 579–602

```
582 Если (Entry->GetComponentCreateAction() == EComponentCreateAction::CreateNewCPPClass)
584   Возвращает SNew(SToolTip) .Text(LOCTEXT("NewCPPComponentToolTip", "Create a custom actor component using C++"))
587 Иначе
587   Если (Entry->GetComponentCreateAction() == EComponentCreateAction::CreateNewBlueprintClass)
589     Возвращает SNew(SToolTip) .Text(LOCTEXT("NewBlueprintComponentToolTip", "Create a custom actor component using Blueprints"))
594 Если (const UClass* ComponentClass = Entry->GetComponentClass())
596   Возвращает FEditorClassUtils::GetTooltip(ComponentClass)
600 Возвращает SNew(SToolTip) .Text(FText::FromString(Entry->GetClassDisplayName()))
```

<a id="sym-1132157"></a>

## SComponentClassCombo::IsComponentClassAllowed

Source/Editor/UnrealEd/Private/SComponentClassCombo.cpp, строка 604 · function

```
bool SComponentClassCombo::IsComponentClassAllowed(FComponentClassComboEntryPtr Entry) const
```

AST · строки 604–628

```
606 Если (Entry.IsValid() && Entry->IsClass())
608   Вызывает check(ComponentClassFilterData.InitOptions.IsValid())
609   Вызывает check(ComponentClassFilterData.ClassFilter.IsValid())
610   Вызывает check(ComponentClassFilterData.FilterFuncs.IsValid())
612   Если (const UClass* ComponentClass = Entry->GetComponentClass())
614     Возвращает ComponentClassFilterData.ClassFilter->IsClassAllowed(*ComponentClassFilterData.InitOptions, ComponentClass, ComponentClassFilterData.FilterFuncs.ToSharedRef())
616   Иначе
618     Объявляет — TSharedPtr<IUnloadedBlueprintData> UnloadedBlueprintData = Entry->GetUnloadedBlueprintData();
619     Если (UnloadedBlueprintData.IsValid())
621       Возвращает ComponentClassFilterData.ClassFilter->IsUnloadedClassAllowed(*ComponentClassFilterData.InitOptions, UnloadedBlueprintData.ToSharedRef(), ComponentClassFilterData.FilterFuncs.ToSharedRef())
627 Возвращает true
```

<a id="sym-1132158"></a>

## SComponentClassCombo::GetComponentClassFilterOptions

Source/Editor/UnrealEd/Private/SComponentClassCombo.cpp, строка 630 · function

```
void SComponentClassCombo::GetComponentClassFilterOptions(TArray<TSharedRef<FClassViewerFilterOption>> & OutFilterOptions) const
```

AST · строки 630–649

```
632 Если (ComponentClassFilterData.InitOptions.IsValid())
634   Объявляет — TArray<TSharedRef<FClassViewerFilterOption>> FilterOptions;
635   Если (ComponentClassFilterData.ClassFilter.IsValid())
637     Вызывает ComponentClassFilterData.ClassFilter->GetFilterOptions(FilterOptions)
638     Вызывает OutFilterOptions.Append(FilterOptions)
641   Перебор — for (const TSharedRef<IClassViewerFilter>& ClassFilter : ComponentClassFilterData.InitOptions->ClassFilters)
643     Вызывает FilterOptions.Reset()
644     Вызывает ClassFilter->GetFilterOptions(FilterOptions)
646     Вызывает OutFilterOptions.Append(FilterOptions)
```

<a id="sym-1132159"></a>

## SComponentClassCombo::GetFilterOptionsMenuContent

Source/Editor/UnrealEd/Private/SComponentClassCombo.cpp, строка 651 · function

```
TSharedRef<SWidget> SComponentClassCombo::GetFilterOptionsMenuContent()
```

AST · строки 651–684

```
653 Объявляет — const bool bCloseSelfOnly = true;
654 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
655 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, /* InCommandList = */nullptr, /* InExtender = */nullptr, bCloseSelfOnly);
657 Объявляет — TArray<TSharedRef<FClassViewerFilterOption>> ClassFilterOptions;
658 Вызывает GetComponentClassFilterOptions(ClassFilterOptions)
660 Если (ClassFilterOptions.Num() > 0)
662   Вызывает MenuBuilder.BeginSection("ClassFilterOptions", LOCTEXT("ClassFilterOptionsHeading", "Class Filters"))
664   Перебор — for (const TSharedRef<FClassViewerFilterOption>& ClassFilterOption : ClassFilterOptions)
666     Вызывает MenuBuilder.AddMenuEntry( ClassFilterOption->LabelText, ClassFilterOption->ToolTipText, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SComponentClassCombo::ToggleFilterOption, ClassFilterOption), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SComponentClassCombo::IsFilterOptionEnabled, ClassFilterOption) ), NAME_None, EUserInterfaceActionType::ToggleButton )
680   Вызывает MenuBuilder.EndSection()
683 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1132160"></a>

## SComponentClassCombo::ToggleFilterOption

Source/Editor/UnrealEd/Private/SComponentClassCombo.cpp, строка 686 · function

```
void SComponentClassCombo::ToggleFilterOption(TSharedRef<FClassViewerFilterOption> FilterOption)
```

AST · строки 686–696

```
688 Записывает в FilterOption->bEnabled значение !FilterOption->bEnabled
690 Если (FilterOption->OnOptionChanged.IsBound())
692   Вызывает FilterOption->OnOptionChanged.Execute(FilterOption->bEnabled)
695 Вызывает UpdateComponentClassList()
```

<a id="sym-1132161"></a>

## SComponentClassCombo::IsFilterOptionEnabled

Source/Editor/UnrealEd/Private/SComponentClassCombo.cpp, строка 698 · function

```
bool SComponentClassCombo::IsFilterOptionEnabled(TSharedRef<FClassViewerFilterOption> FilterOption) const
```

AST · строки 698–701

```
700 Возвращает FilterOption->bEnabled
```

<a id="sym-1132162"></a>

## SComponentClassCombo::GetFilterOptionsButtonVisibility

Source/Editor/UnrealEd/Private/SComponentClassCombo.cpp, строка 703 · function

```
EVisibility SComponentClassCombo::GetFilterOptionsButtonVisibility() const
```

AST · строки 703–709

```
705 Объявляет — TArray<TSharedRef<FClassViewerFilterOption>> FilterOptions;
706 Вызывает GetComponentClassFilterOptions(FilterOptions)
708 Возвращает FilterOptions.Num() > 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1132163"></a>

## SCreateAssetFromObject::Construct

Source/Editor/UnrealEd/Private/SCreateAssetFromObject.cpp, строка 25 · function

```
void SCreateAssetFromObject::Construct(const FArguments & InArgs,TSharedPtr<SWindow> InParentWindow)
```

AST · строки 25–150

```
27 Записывает в AssetFilenameSuffix значение InArgs._AssetFilenameSuffix
28 Записывает в HeadingText значение InArgs._HeadingText
29 Записывает в CreateButtonText значение InArgs._CreateButtonText
30 Записывает в OnCreateAssetAction значение InArgs._OnCreateAssetAction
32 Если (InArgs._AssetPath.IsEmpty())
34   Записывает в AssetPath значение FString("/Game")
36 Иначе
38   Записывает в AssetPath значение InArgs._AssetPath
41 Записывает в bIsReportingError значение false
43 Объявляет — FPathPickerConfig PathPickerConfig;
44 Записывает в PathPickerConfig.DefaultPath значение AssetPath
45 Записывает в PathPickerConfig.OnPathSelected значение FOnPathSelected::CreateRaw(this, &SCreateAssetFromObject::OnSelectAssetPath)
47 Записывает в SelectionDelegateHandle значение USelection::SelectionChangedEvent.AddSP(this, &SCreateAssetFromObject::OnLevelSelectionChanged)
50 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
52 Записывает в ParentWindow значение InParentWindow
54 Объявляет — FString PackageName;
55 Вызывает ActorInstanceLabel.Empty()
57 Если ( InArgs._DefaultNameOverride.IsEmpty() )
59   Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
60   Цикл — for(FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
62     Объявляет — AActor* Actor = Cast<AActor>(*Iter);
63     Если (Actor)
65       Обновляет ActorInstanceLabel операцией += с Actor->GetActorLabel()
66       Обновляет ActorInstanceLabel операцией += с TEXT("_")
67       Выходит из ближайшего цикла или switch — break;
71 Иначе
73   Записывает в ActorInstanceLabel значение InArgs._DefaultNameOverride.ToString()
76 Записывает в ActorInstanceLabel значение UPackageTools::SanitizePackageName(ActorInstanceLabel + AssetFilenameSuffix)
78 Объявляет — FString AssetName = ActorInstanceLabel;
79 Объявляет — FString BasePath = AssetPath / AssetName;
80 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
81 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(BasePath, TEXT(""), PackageName, AssetName)
83 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ ContentBrowserModule.Get().CreatePathPicker(PathPickerConfig) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(16.f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 8.0f, 0.0f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(HeadingText) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(FileNameWidget, SEditableTextBox) .Text(FText::FromString(AssetName)) .OnTextChanged(this, &SCreateAssetFromObject::OnFilenameChanged) ] ] + SVerticalBox::Slot() .HAlign(HAlign_Right) .AutoHeight() .Padding(0.f, 16.f, 0.f, 0.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SPrimaryButton) .OnClicked(this, &SCreateAssetFromObject::OnCreateAssetFromActorClicked) .Text(CreateButtonText) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(16.f, 0.f, 0.f, 0.f) [ SNew(SButton) .Text(LOCTEXT("CancelButtonText", "Cancel")) .OnClicked(this, &SCreateAssetFromObject::OnCancelCreateAssetFromActor) ] ] ] ] ]
149 Вызывает OnFilenameChanged(FText::FromString(AssetName))
```

<a id="sym-1132164"></a>

## SCreateAssetFromObject::RequestDestroyParentWindow

Source/Editor/UnrealEd/Private/SCreateAssetFromObject.cpp, строка 152 · function

```
void SCreateAssetFromObject::RequestDestroyParentWindow()
```

AST · строки 152–160

```
154 Вызывает USelection::SelectionChangedEvent.Remove(SelectionDelegateHandle)
156 Если (ParentWindow.IsValid())
158   Вызывает ParentWindow.Pin()->RequestDestroyWindow()
```

<a id="sym-1132165"></a>

## SCreateAssetFromObject::OnCreateAssetFromActorClicked

Source/Editor/UnrealEd/Private/SCreateAssetFromObject.cpp, строка 162 · function

```
FReply SCreateAssetFromObject::OnCreateAssetFromActorClicked()
```

AST · строки 162–167

```
164 Вызывает RequestDestroyParentWindow()
165 Вызывает OnCreateAssetAction.ExecuteIfBound(AssetPath / FileNameWidget->GetText().ToString())
166 Возвращает FReply::Handled()
```

<a id="sym-1132166"></a>

## SCreateAssetFromObject::OnCancelCreateAssetFromActor

Source/Editor/UnrealEd/Private/SCreateAssetFromObject.cpp, строка 169 · function

```
FReply SCreateAssetFromObject::OnCancelCreateAssetFromActor()
```

AST · строки 169–173

```
171 Вызывает RequestDestroyParentWindow()
172 Возвращает FReply::Handled()
```

<a id="sym-1132167"></a>

## SCreateAssetFromObject::OnSelectAssetPath

Source/Editor/UnrealEd/Private/SCreateAssetFromObject.cpp, строка 175 · function

```
void SCreateAssetFromObject::OnSelectAssetPath(const FString & Path)
```

AST · строки 175–179

```
177 Записывает в AssetPath значение Path
178 Вызывает OnFilenameChanged(FileNameWidget->GetText())
```

<a id="sym-1132168"></a>

## SCreateAssetFromObject::OnLevelSelectionChanged

Source/Editor/UnrealEd/Private/SCreateAssetFromObject.cpp, строка 181 · function

```
void SCreateAssetFromObject::OnLevelSelectionChanged(UObject * InObjectSelected)
```

Передаёт управление RequestDestroyParentWindow без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 181–185

```
184 Вызывает RequestDestroyParentWindow()
```

<a id="sym-1132169"></a>

## SCreateAssetFromObject::OnFilenameChanged

Source/Editor/UnrealEd/Private/SCreateAssetFromObject.cpp, строка 187 · function

```
void SCreateAssetFromObject::OnFilenameChanged(const FText & InNewName)
```

AST · строки 187–216

```
189 Объявляет — TArray<FAssetData> AssetData;
190 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
191 Вызывает AssetRegistryModule.Get().GetAssetsByPath(FName(*AssetPath), AssetData)
193 Объявляет — FText ErrorText;
194 Если (!FFileHelper::IsFilenameValidForSaving(InNewName.ToString(), ErrorText) || !FName(*InNewName.ToString()).IsValidObjectName(ErrorText))
196   Вызывает FileNameWidget->SetError(ErrorText)
197   Записывает в bIsReportingError значение true
198   Завершает вызов без значения
200 Иначе
203   Цикл — for (auto Iter = AssetData.CreateConstIterator(); Iter; ++Iter)
205     Если (Iter->AssetName.ToString() == InNewName.ToString())
207       Вызывает FileNameWidget->SetError(LOCTEXT("AssetInUseError", "Asset name already in use!"))
208       Записывает в bIsReportingError значение true
209       Завершает вызов без значения
214 Вызывает FileNameWidget->SetError(FText::FromString(TEXT("")))
215 Записывает в bIsReportingError значение false
```

<a id="sym-1132170"></a>

## SCreateAssetFromObject::IsCreateAssetFromActorEnabled

Source/Editor/UnrealEd/Private/SCreateAssetFromObject.cpp, строка 218 · function

```
bool SCreateAssetFromObject::IsCreateAssetFromActorEnabled() const
```

Возвращает результат применения оператора ! к bIsReportingError.

AST · строки 218–221

```
220 Возвращает !bIsReportingError
```

<a id="sym-1132171"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 44 · prototype

```
DEFINE_LOG_CATEGORY(LogCurveEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1132172"></a>

## SCurveEditor::Construct

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 59 · function

```
void SCurveEditor::Construct(const FArguments & InArgs)
```

AST · строки 59–480

```
61 Записывает в CurveFactory значение NULL
62 Записывает в Commands значение TSharedPtr< FUICommandList >(new FUICommandList)
63 Записывает в CurveOwner значение NULL
66 Записывает в ViewMinInput значение InArgs._ViewMinInput
67 Записывает в ViewMaxInput значение InArgs._ViewMaxInput
69 Записывает в DataMinInput значение InArgs._DataMinInput
70 Записывает в DataMaxInput значение InArgs._DataMaxInput
72 Записывает в ViewMinOutput значение InArgs._ViewMinOutput
73 Записывает в ViewMaxOutput значение InArgs._ViewMaxOutput
75 Записывает в InputSnap значение InArgs._InputSnap
76 Записывает в OutputSnap значение InArgs._OutputSnap
77 Записывает в bInputSnappingEnabled значение InArgs._InputSnappingEnabled
78 Записывает в bOutputSnappingEnabled значение InArgs._OutputSnappingEnabled
79 Записывает в bShowTimeInFrames значение InArgs._ShowTimeInFrames
81 Записывает в bZoomToFitVertical значение InArgs._ZoomToFitVertical
82 Записывает в bZoomToFitHorizontal значение InArgs._ZoomToFitHorizontal
83 Записывает в DesiredSize значение InArgs._DesiredSize
85 Записывает в GridColor значение InArgs._GridColor
87 Записывает в bIsUsingSlider значение false
88 Записывает в bAllowAutoFrame значение true
89 Записывает в bRequireFocusToZoom значение false
91 Записывает в bIsPendingRebuilt значение false
94 Если (DesiredSize.Get().IsZero())
96   Вызывает DesiredSize.Set(FVector2D(128, 64))
99 Записывает в TimelineLength значение InArgs._TimelineLength
100 Записывает в SetInputViewRangeHandler значение InArgs._OnSetInputViewRange
101 Записывает в SetOutputViewRangeHandler значение InArgs._OnSetOutputViewRange
102 Записывает в bDrawCurve значение InArgs._DrawCurve
103 Записывает в bHideUI значение InArgs._HideUI
104 Записывает в bAllowZoomOutput значение InArgs._AllowZoomOutput
105 Записывает в bAlwaysDisplayColorCurves значение InArgs._AlwaysDisplayColorCurves
106 Записывает в bAlwaysHideGradientEditor значение InArgs._AlwaysHideGradientEditor
107 Записывает в bShowZoomButtons значение InArgs._ShowZoomButtons
108 Записывает в bShowCurveSelector значение InArgs._ShowCurveSelector
109 Записывает в bDrawInputGridNumbers значение InArgs._ShowInputGridNumbers
110 Записывает в bDrawOutputGridNumbers значение InArgs._ShowOutputGridNumbers
111 Записывает в bAreCurvesVisible значение InArgs._AreCurvesVisible
112 Записывает в SetAreCurvesVisibleHandler значение InArgs._OnSetAreCurvesVisible
114 Записывает в OnCreateAsset значение InArgs._OnCreateAsset
116 Записывает в DragState значение EDragState::None
117 Записывает в DragThreshold значение 4
119 Записывает в MovementAxisLock значение EMovementAxisLock::None
121 Записывает в TransactionIndex значение -1
123 Записывает в ReduceTolerance значение 0.001f
125 Записывает в Settings значение GetMutableDefault<UCurveEditorSettings>()
127 Вызывает Commands->MapAction(FGenericCommands::Get().Undo, FExecuteAction::CreateSP(this, &SCurveEditor::UndoAction))
130 Вызывает Commands->MapAction(FGenericCommands::Get().Redo, FExecuteAction::CreateSP(this, &SCurveEditor::RedoAction))
133 Вызывает Commands->MapAction(FCurveEditorCommands::Get().ZoomToFitHorizontal, FExecuteAction::CreateSP(this, &SCurveEditor::ZoomToFitHorizontal, false))
136 Вызывает Commands->MapAction(FCurveEditorCommands::Get().ZoomToFitVertical, FExecuteAction::CreateSP(this, &SCurveEditor::ZoomToFitVertical, false))
139 Вызывает Commands->MapAction(FCurveEditorCommands::Get().ZoomToFit, FExecuteAction::CreateSP(this, &SCurveEditor::ZoomToFit, false))
142 Вызывает Commands->MapAction(FCurveEditorCommands::Get().ZoomToFitAll, FExecuteAction::CreateSP(this, &SCurveEditor::ZoomToFit, true))
145 Вызывает Commands->MapAction(FCurveEditorCommands::Get().ToggleInputSnapping, FExecuteAction::CreateSP(this, &SCurveEditor::ToggleInputSnapping), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SCurveEditor::IsInputSnappingEnabled))
150 Вызывает Commands->MapAction(FCurveEditorCommands::Get().ToggleOutputSnapping, FExecuteAction::CreateSP(this, &SCurveEditor::ToggleOutputSnapping), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SCurveEditor::IsOutputSnappingEnabled))
156 Вызывает Commands->MapAction(FCurveEditorCommands::Get().InterpolationConstant, FExecuteAction::CreateSP(this, &SCurveEditor::OnSelectInterpolationMode, RCIM_Constant, RCTM_Auto), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SCurveEditor::IsInterpolationModeSelected, RCIM_Constant, RCTM_Auto))
161 Вызывает Commands->MapAction(FCurveEditorCommands::Get().InterpolationLinear, FExecuteAction::CreateSP(this, &SCurveEditor::OnSelectInterpolationMode, RCIM_Linear, RCTM_Auto), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SCurveEditor::IsInterpolationModeSelected, RCIM_Linear, RCTM_Auto))
166 Вызывает Commands->MapAction(FCurveEditorCommands::Get().InterpolationCubicAuto, FExecuteAction::CreateSP(this, &SCurveEditor::OnSelectInterpolationMode, RCIM_Cubic, RCTM_Auto), FCanExecuteAction::CreateSP(this, &SCurveEditor::HasRichCurves), FIsActionChecked::CreateSP(this, &SCurveEditor::IsInterpolationModeSelected, RCIM_Cubic, RCTM_Auto))
171 Вызывает Commands->MapAction(FCurveEditorCommands::Get().InterpolationCubicSmartAuto, FExecuteAction::CreateSP(this, &SCurveEditor::OnSelectInterpolationMode, RCIM_Cubic, RCTM_SmartAuto), FCanExecuteAction::CreateSP(this, &SCurveEditor::HasRichCurves), FIsActionChecked::CreateSP(this, &SCurveEditor::IsInterpolationModeSelected, RCIM_Cubic, RCTM_SmartAuto))
176 Вызывает Commands->MapAction(FCurveEditorCommands::Get().InterpolationCubicUser, FExecuteAction::CreateSP(this, &SCurveEditor::OnSelectInterpolationMode, RCIM_Cubic, RCTM_User), FCanExecuteAction::CreateSP(this, &SCurveEditor::HasRichCurves), FIsActionChecked::CreateSP(this, &SCurveEditor::IsInterpolationModeSelected, RCIM_Cubic, RCTM_User))
181 Вызывает Commands->MapAction(FCurveEditorCommands::Get().InterpolationCubicBreak, FExecuteAction::CreateSP(this, &SCurveEditor::OnSelectInterpolationMode, RCIM_Cubic, RCTM_Break), FCanExecuteAction::CreateSP(this, &SCurveEditor::HasRichCurves), FIsActionChecked::CreateSP(this, &SCurveEditor::IsInterpolationModeSelected, RCIM_Cubic, RCTM_Break))
187 Вызывает Commands->MapAction(FCurveEditorCommands::Get().FlattenTangents, FExecuteAction::CreateSP(this, &SCurveEditor::OnFlattenOrStraightenTangents, true), FCanExecuteAction::CreateSP(this, &SCurveEditor::HasRichCurves))
191 Вызывает Commands->MapAction(FCurveEditorCommands::Get().StraightenTangents, FExecuteAction::CreateSP(this, &SCurveEditor::OnFlattenOrStraightenTangents, false), FCanExecuteAction::CreateSP(this, &SCurveEditor::HasRichCurves))
196 Вызывает Commands->MapAction(FCurveEditorCommands::Get().BakeCurve, FExecuteAction::CreateSP(this, &SCurveEditor::OnBakeCurve))
199 Вызывает Commands->MapAction(FCurveEditorCommands::Get().ReduceCurve, FExecuteAction::CreateSP(this, &SCurveEditor::OnReduceCurve))
203 Вызывает Commands->MapAction(FCurveEditorCommands::Get().SetPreInfinityExtrapCycle, FExecuteAction::CreateSP(this, &SCurveEditor::OnSelectPreInfinityExtrap, RCCE_Cycle), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SCurveEditor::IsPreInfinityExtrapSelected, RCCE_Cycle))
208 Вызывает Commands->MapAction(FCurveEditorCommands::Get().SetPreInfinityExtrapCycleWithOffset, FExecuteAction::CreateSP(this, &SCurveEditor::OnSelectPreInfinityExtrap, RCCE_CycleWithOffset), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SCurveEditor::IsPreInfinityExtrapSelected, RCCE_CycleWithOffset))
213 Вызывает Commands->MapAction(FCurveEditorCommands::Get().SetPreInfinityExtrapOscillate, FExecuteAction::CreateSP(this, &SCurveEditor::OnSelectPreInfinityExtrap, RCCE_Oscillate), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SCurveEditor::IsPreInfinityExtrapSelected, RCCE_Oscillate))
218 Вызывает Commands->MapAction(FCurveEditorCommands::Get().SetPreInfinityExtrapLinear, FExecuteAction::CreateSP(this, &SCurveEditor::OnSelectPreInfinityExtrap, RCCE_Linear), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SCurveEditor::IsPreInfinityExtrapSelected, RCCE_Linear))
223 Вызывает Commands->MapAction(FCurveEditorCommands::Get().SetPreInfinityExtrapConstant, FExecuteAction::CreateSP(this, &SCurveEditor::OnSelectPreInfinityExtrap, RCCE_Constant), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SCurveEditor::IsPreInfinityExtrapSelected, RCCE_Constant))
229 Вызывает Commands->MapAction(FCurveEditorCommands::Get().SetPostInfinityExtrapCycle, FExecuteAction::CreateSP(this, &SCurveEditor::OnSelectPostInfinityExtrap, RCCE_Cycle), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SCurveEditor::IsPostInfinityExtrapSelected, RCCE_Cycle))
234 Вызывает Commands->MapAction(FCurveEditorCommands::Get().SetPostInfinityExtrapCycleWithOffset, FExecuteAction::CreateSP(this, &SCurveEditor::OnSelectPostInfinityExtrap, RCCE_CycleWithOffset), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SCurveEditor::IsPostInfinityExtrapSelected, RCCE_CycleWithOffset))
239 Вызывает Commands->MapAction(FCurveEditorCommands::Get().SetPostInfinityExtrapOscillate, FExecuteAction::CreateSP(this, &SCurveEditor::OnSelectPostInfinityExtrap, RCCE_Oscillate), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SCurveEditor::IsPostInfinityExtrapSelected, RCCE_Oscillate))
244 Вызывает Commands->MapAction(FCurveEditorCommands::Get().SetPostInfinityExtrapLinear, FExecuteAction::CreateSP(this, &SCurveEditor::OnSelectPostInfinityExtrap, RCCE_Linear), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SCurveEditor::IsPostInfinityExtrapSelected, RCCE_Linear))
249 Вызывает Commands->MapAction(FCurveEditorCommands::Get().SetPostInfinityExtrapConstant, FExecuteAction::CreateSP(this, &SCurveEditor::OnSelectPostInfinityExtrap, RCCE_Constant), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SCurveEditor::IsPostInfinityExtrapSelected, RCCE_Constant))
255 Вызывает Commands->MapAction(FCurveEditorCommands::Get().SetAllTangentsVisibility, FExecuteAction::CreateLambda( [this]{ Settings->SetTangentVisibility( ECurveEditorTangentVisibility::AllTangents ); } ), FCanExecuteAction::CreateLambda( []{ return true; } ), FIsActionChecked::CreateLambda( [this]{ return Settings->GetTangentVisibility() == ECurveEditorTangentVisibility::AllTangents; } ) )
260 Вызывает Commands->MapAction(FCurveEditorCommands::Get().SetUserTangentsVisibility, FExecuteAction::CreateLambda( [this]{ Settings->SetTangentVisibility( ECurveEditorTangentVisibility::UserTangents ); } ), FCanExecuteAction::CreateLambda( []{ return true; } ), FIsActionChecked::CreateLambda( [this]{ return Settings->GetTangentVisibility() == ECurveEditorTangentVisibility::UserTangents; } ) )
265 Вызывает Commands->MapAction(FCurveEditorCommands::Get().SetSelectedKeysTangentVisibility, FExecuteAction::CreateLambda( [this]{ Settings->SetTangentVisibility( ECurveEditorTangentVisibility::SelectedKeys ); } ), FCanExecuteAction::CreateLambda( []{ return true; } ), FIsActionChecked::CreateLambda( [this]{ return Settings->GetTangentVisibility() == ECurveEditorTangentVisibility::SelectedKeys; } ) )
270 Вызывает Commands->MapAction(FCurveEditorCommands::Get().SetNoTangentsVisibility, FExecuteAction::CreateLambda( [this]{ Settings->SetTangentVisibility( ECurveEditorTangentVisibility::NoTangents ); } ), FCanExecuteAction::CreateLambda( []{ return true; } ), FIsActionChecked::CreateLambda( [this]{ return Settings->GetTangentVisibility() == ECurveEditorTangentVisibility::NoTangents; } ) )
275 Вызывает Commands->MapAction(FCurveEditorCommands::Get().ToggleAutoFrameCurveEditor, FExecuteAction::CreateLambda( [this]{ Settings->SetAutoFrameCurveEditor( !Settings->GetAutoFrameCurveEditor() ); } ), FCanExecuteAction::CreateLambda( []{ return true; } ), FIsActionChecked::CreateLambda( [this]{ return Settings->GetAutoFrameCurveEditor(); } ) )
280 Вызывает Commands->MapAction(FCurveEditorCommands::Get().ToggleShowCurveEditorCurveToolTips, FExecuteAction::CreateLambda( [this]{ Settings->SetShowCurveEditorCurveToolTips( !Settings->GetShowCurveEditorCurveToolTips() ); if (!Settings->GetShowCurveEditorCurveToolTips()) { CurveToolTip.Reset(); SetToolTip(CurveToolTip); } } ), FCanExecuteAction::CreateLambda( []{ return true; } ), FIsActionChecked::CreateLambda( [this]{ return Settings->GetShowCurveEditorCurveToolTips(); } ) )
291 Вызывает FCoreUObjectDelegates::OnPackageReloaded.AddSP(this, &SCurveEditor::HandlePackageReloaded)
293 Вызывает SAssignNew(WarningMessageText, SErrorText)
295 Объявляет — TSharedRef<SBox> CurveSelector = SNew(SBox) .VAlign(VAlign_Top) .Visibility(this, &SCurveEditor::GetCurveSelectorVisibility) [ CreateCurveSelectionWidget() ];
302 Записывает в CurveSelectionWidget значение CurveSelector
304 Записывает в InputAxisName значение InArgs._XAxisName.IsSet() ? FText::FromString(InArgs._XAxisName.GetValue()) : LOCTEXT("Time", "Time")
305 Записывает в InputFrameAxisName значение InArgs._XAxisName.IsSet() ? FText::FromString(InArgs._XAxisName.GetValue()) : LOCTEXT("Frame", "Frame")
306 Записывает в OutputAxisName значение InArgs._YAxisName.IsSet() ? FText::FromString(InArgs._YAxisName.GetValue()) : LOCTEXT("Value", "Value")
308 Операция — ChildSlot [ SNew( SVerticalBox ) + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SHorizontalBox) .Visibility( this, &SCurveEditor::GetCurveAreaVisibility ) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(30, 12, 0, 0)) [ CurveSelector ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBorder) .VAlign(VAlign_Top) .HAlign(HAlign_Left) .BorderImage( FAppStyle::GetBrush("NoBorder") ) .DesiredSizeScale(FVector2D(256.0f,32.0f)) .Padding(FMargin(2, 12, 0, 0)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ToolTipText(LOCTEXT("ZoomToFitHorizontal", "Zoom To Fit Horizontal")) .Visibility(this, &SCurveEditor::GetZoomButtonVisibility) .OnClicked(this, &SCurveEditor::ZoomToFitHorizontalClicked) .ContentPadding(1) [ SNew(SImage) .Image( FAppStyle::GetBrush("CurveEd.FitHorizontal") ) .ColorAndOpacity( FSlateColor::UseForeground() ) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ToolTipText(LOCTEXT("ZoomToFitVertical", "Zoom To Fit Vertical")) .Visibility(this, &SCurveEditor::GetZoomButtonVisibility) .OnClicked(this, &SCurveEditor::ZoomToFitVerticalClicked) .ContentPadding(1) [ SNew(SImage) .Image( FAppStyle::GetBrush("CurveEd.FitVertical") ) .ColorAndOpacity( FSlateColor::UseForeground() ) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(6.0f, 0.0, 3.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Visibility(this, &SCurveEditor::GetEditVisibility) .Text(this, &SCurveEditor::GetInputAxisName) .ShadowOffset(FVector2D(1,1)) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SNumericEntryBox<float>) .IsEnabled(this, &SCurveEditor::GetInputEditEnabled) .Value(this, &SCurveEditor::OnGetTime) .UndeterminedString(LOCTEXT("MultipleValues", "Multiple Values")) .OnValueCommitted(this, &SCurveEditor::OnTimeComitted) .OnValueChanged(this, &SCurveEditor::OnTimeChanged) .OnBeginSliderMovement(this, &SCurveEditor::OnBeginSliderMovement, LOCTEXT("SetTime", "Set New Time")) .OnEndSliderMovement(this, &SCurveEditor::OnEndSliderMovement) .AllowSpin(true) .MinValue(TOptional<float>()) .MaxValue(TOptional<float>()) .MaxSliderValue(TOptional<float>()) .MinSliderValue(TOptional<float>()) .Delta(this, &SCurveEditor::GetInputNumericEntryBoxDelta) .MinDesiredValueWidth(60.0f) .Visibility(this, &SCurveEditor::GetTimeEditVisibility) ] + SHorizontalBox::Slot() .Padding(3.0f, 0.0f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SNumericEntryBox<int32>) .IsEnabled(this, &SCurveEditor::GetInputEditEnabled) .Value(this, &SCurveEditor::OnGetTimeInFrames) .UndeterminedString(LOCTEXT("MultipleValues", "Multiple Values")) .OnValueCommitted(this, &SCurveEditor::OnTimeInFramesComitted) .OnValueChanged(this, &SCurveEditor::OnTimeInFramesChanged) .OnBeginSliderMovement(this, &SCurveEditor::OnBeginSliderMovement, LOCTEXT("SetFrame", "Set New Frame")) .OnEndSliderMovement(this, &SCurveEditor::OnEndSliderMovement) .LabelVAlign(VAlign_Center) .AllowSpin(true) .MinValue(TOptional<int32>()) .MaxValue(TOptional<int32>()) .MaxSliderValue(TOptional<int32>()) .MinSliderValue(TOptional<int32>()) .Delta(1) .MinDesiredValueWidth(60.0f) .Visibility(this, &SCurveEditor::GetFrameEditVisibility) ] ] + SHorizontalBox::Slot() .Padding(3.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Visibility(this, &SCurveEditor::GetEditVisibility) .Text(OutputAxisName) .ShadowOffset(FVector2D(1, 1)) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SNumericEntryBox<float>) .Visibility(this, &SCurveEditor::GetEditVisibility) .Value(this, &SCurveEditor::OnGetValue) .UndeterminedString(LOCTEXT("MultipleValues", "Multiple Values")) .OnValueCommitted(this, &SCurveEditor::OnValueComitted) .OnValueChanged(this, &SCurveEditor::OnValueChanged) .OnBeginSliderMovement(this, &SCurveEditor::OnBeginSliderMovement, LOCTEXT("SetValue", "Set New Value")) .OnEndSliderMovement(this, &SCurveEditor::OnEndSliderMovement) .AllowSpin(true) .MinValue(TOptional<float>()) .MaxValue(TOptional<float>()) .MaxSliderValue(TOptional<float>()) .MinSliderValue(TOptional<float>()) .Delta(this, &SCurveEditor::GetOutputNumericEntryBoxDelta) .MinDesiredValueWidth(60.0f) ] ] ] ] + SVerticalBox::Slot() .VAlign(VAlign_Bottom) .FillHeight(.75f) [ SNew( SBorder ) .Visibility( this, &SCurveEditor::GetColorGradientVisibility ) .BorderImage( FAppStyle::GetBrush("ToolPanel.GroupBorder") ) .BorderBackgroundColor( FLinearColor( .8f, .8f, .8f, .60f ) ) .Padding(1.0f) [ SAssignNew( GradientViewer, SColorGradientEditor ) .ViewMinInput( ViewMinInput ) .ViewMaxInput( ViewMaxInput ) .IsEditingEnabled( this, &SCurveEditor::IsEditingEnabled ) ] ] ]
474 Если (GEditor != NULL)
476   Вызывает GEditor->RegisterForUndo(this)
479 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP(this, &SCurveEditor::OnObjectPropertyChanged)
```

<a id="sym-1132173"></a>

## SCurveEditor::Construct::__anonf4f6ae740102

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 256 · function

```
SCurveEditor::Construct::__anonf4f6ae740102
```

Лямбда AST · строки 256–256

```
256 Захват лямбды — [this]
256 Вызывает Settings->SetTangentVisibility( ECurveEditorTangentVisibility::AllTangents )
```

<a id="sym-1132174"></a>

## SCurveEditor::Construct::__anonf4f6ae740202

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 257 · function

```
SCurveEditor::Construct::__anonf4f6ae740202
```

Лямбда AST · строки 257–257

```
257 Захват лямбды — []
257 Возвращает true
```

<a id="sym-1132175"></a>

## SCurveEditor::Construct::__anonf4f6ae740302

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 258 · function

```
SCurveEditor::Construct::__anonf4f6ae740302
```

Лямбда AST · строки 258–258

```
258 Захват лямбды — [this]
258 Возвращает Settings->GetTangentVisibility() == ECurveEditorTangentVisibility::AllTangents
```

<a id="sym-1132176"></a>

## SCurveEditor::Construct::__anonf4f6ae740402

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 261 · function

```
SCurveEditor::Construct::__anonf4f6ae740402
```

Лямбда AST · строки 261–261

```
261 Захват лямбды — [this]
261 Вызывает Settings->SetTangentVisibility( ECurveEditorTangentVisibility::UserTangents )
```

<a id="sym-1132177"></a>

## SCurveEditor::Construct::__anonf4f6ae740502

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 262 · function

```
SCurveEditor::Construct::__anonf4f6ae740502
```

Лямбда AST · строки 262–262

```
262 Захват лямбды — []
262 Возвращает true
```

<a id="sym-1132178"></a>

## SCurveEditor::Construct::__anonf4f6ae740602

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 263 · function

```
SCurveEditor::Construct::__anonf4f6ae740602
```

Лямбда AST · строки 263–263

```
263 Захват лямбды — [this]
263 Возвращает Settings->GetTangentVisibility() == ECurveEditorTangentVisibility::UserTangents
```

<a id="sym-1132179"></a>

## SCurveEditor::Construct::__anonf4f6ae740702

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 266 · function

```
SCurveEditor::Construct::__anonf4f6ae740702
```

Лямбда AST · строки 266–266

```
266 Захват лямбды — [this]
266 Вызывает Settings->SetTangentVisibility( ECurveEditorTangentVisibility::SelectedKeys )
```

<a id="sym-1132180"></a>

## SCurveEditor::Construct::__anonf4f6ae740802

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 267 · function

```
SCurveEditor::Construct::__anonf4f6ae740802
```

Лямбда AST · строки 267–267

```
267 Захват лямбды — []
267 Возвращает true
```

<a id="sym-1132181"></a>

## SCurveEditor::Construct::__anonf4f6ae740902

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 268 · function

```
SCurveEditor::Construct::__anonf4f6ae740902
```

Лямбда AST · строки 268–268

```
268 Захват лямбды — [this]
268 Возвращает Settings->GetTangentVisibility() == ECurveEditorTangentVisibility::SelectedKeys
```

<a id="sym-1132182"></a>

## SCurveEditor::Construct::__anonf4f6ae740a02

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 271 · function

```
SCurveEditor::Construct::__anonf4f6ae740a02
```

Лямбда AST · строки 271–271

```
271 Захват лямбды — [this]
271 Вызывает Settings->SetTangentVisibility( ECurveEditorTangentVisibility::NoTangents )
```

<a id="sym-1132183"></a>

## SCurveEditor::Construct::__anonf4f6ae740b02

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 272 · function

```
SCurveEditor::Construct::__anonf4f6ae740b02
```

Лямбда AST · строки 272–272

```
272 Захват лямбды — []
272 Возвращает true
```

<a id="sym-1132184"></a>

## SCurveEditor::Construct::__anonf4f6ae740c02

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 273 · function

```
SCurveEditor::Construct::__anonf4f6ae740c02
```

Лямбда AST · строки 273–273

```
273 Захват лямбды — [this]
273 Возвращает Settings->GetTangentVisibility() == ECurveEditorTangentVisibility::NoTangents
```

<a id="sym-1132185"></a>

## SCurveEditor::Construct::__anonf4f6ae740d02

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 276 · function

```
SCurveEditor::Construct::__anonf4f6ae740d02
```

Лямбда AST · строки 276–276

```
276 Захват лямбды — [this]
276 Вызывает Settings->SetAutoFrameCurveEditor( !Settings->GetAutoFrameCurveEditor() )
```

<a id="sym-1132186"></a>

## SCurveEditor::Construct::__anonf4f6ae740e02

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 277 · function

```
SCurveEditor::Construct::__anonf4f6ae740e02
```

Лямбда AST · строки 277–277

```
277 Захват лямбды — []
277 Возвращает true
```

<a id="sym-1132187"></a>

## SCurveEditor::Construct::__anonf4f6ae740f02

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 278 · function

```
SCurveEditor::Construct::__anonf4f6ae740f02
```

Лямбда AST · строки 278–278

```
278 Захват лямбды — [this]
278 Возвращает Settings->GetAutoFrameCurveEditor()
```

<a id="sym-1132188"></a>

## SCurveEditor::Construct::__anonf4f6ae741002

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 281 · function

```
SCurveEditor::Construct::__anonf4f6ae741002
```

Лямбда AST · строки 281–287

```
281 Захват лямбды — [this]
282 Вызывает Settings->SetShowCurveEditorCurveToolTips( !Settings->GetShowCurveEditorCurveToolTips() )
283 Если (!Settings->GetShowCurveEditorCurveToolTips())
285   Вызывает CurveToolTip.Reset()
286   Вызывает SetToolTip(CurveToolTip)
```

<a id="sym-1132189"></a>

## SCurveEditor::Construct::__anonf4f6ae741102

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 288 · function

```
SCurveEditor::Construct::__anonf4f6ae741102
```

Лямбда AST · строки 288–288

```
288 Захват лямбды — []
288 Возвращает true
```

<a id="sym-1132190"></a>

## SCurveEditor::Construct::__anonf4f6ae741202

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 289 · function

```
SCurveEditor::Construct::__anonf4f6ae741202
```

Лямбда AST · строки 289–289

```
289 Захват лямбды — [this]
289 Возвращает Settings->GetShowCurveEditorCurveToolTips()
```

<a id="sym-1132191"></a>

## SCurveEditor::GetIsCurveVisibleToolTip

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 482 · function

```
FText SCurveEditor::GetIsCurveVisibleToolTip(TSharedPtr<FCurveViewModel> CurveViewModel) const
```

AST · строки 482–487

```
484 Возвращает CurveViewModel->bIsVisible ? FText::Format(LOCTEXT("HideFormat", "Hide {0} curve"), FText::FromName(CurveViewModel->CurveInfo.CurveName)) : FText::Format(LOCTEXT("ShowFormat", "Show {0} curve"), FText::FromName(CurveViewModel->CurveInfo.CurveName))
```

<a id="sym-1132192"></a>

## SCurveEditor::IsCurveVisible

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 489 · function

```
ECheckBoxState SCurveEditor::IsCurveVisible(TSharedPtr<FCurveViewModel> CurveViewModel) const
```

Выбирает возвращаемое выражение по условию CurveViewModel->bIsVisible. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 489–492

```
491 Возвращает CurveViewModel->bIsVisible ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1132193"></a>

## SCurveEditor::OnCurveIsVisibleChanged

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 494 · function

```
void SCurveEditor::OnCurveIsVisibleChanged(ECheckBoxState NewCheckboxState,TSharedPtr<FCurveViewModel> CurveViewModel)
```

AST · строки 494–505

```
496 Если (NewCheckboxState == ECheckBoxState::Checked)
498   Записывает в CurveViewModel->bIsVisible значение true
500 Иначе
502   Записывает в CurveViewModel->bIsVisible значение false
503   Вызывает RemoveCurveKeysFromSelection(CurveViewModel)
```

<a id="sym-1132194"></a>

## SCurveEditor::GetIsCurveLockedToolTip

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 507 · function

```
FText SCurveEditor::GetIsCurveLockedToolTip(TSharedPtr<FCurveViewModel> CurveViewModel) const
```

AST · строки 507–512

```
509 Возвращает CurveViewModel->bIsLocked ? FText::Format(LOCTEXT("UnlockFormat", "Unlock {0} curve for editing"), FText::FromName(CurveViewModel->CurveInfo.CurveName)) : FText::Format(LOCTEXT("LockFormat", "Lock {0} curve for editing"), FText::FromName(CurveViewModel->CurveInfo.CurveName))
```

<a id="sym-1132195"></a>

## SCurveEditor::IsCurveLocked

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 514 · function

```
ECheckBoxState SCurveEditor::IsCurveLocked(TSharedPtr<FCurveViewModel> CurveViewModel) const
```

Выбирает возвращаемое выражение по условию CurveViewModel->bIsLocked. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 514–517

```
516 Возвращает CurveViewModel->bIsLocked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1132196"></a>

## SCurveEditor::OnCurveIsLockedChanged

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 519 · function

```
void SCurveEditor::OnCurveIsLockedChanged(ECheckBoxState NewCheckboxState,TSharedPtr<FCurveViewModel> CurveViewModel)
```

AST · строки 519–530

```
521 Если (NewCheckboxState == ECheckBoxState::Checked)
523   Записывает в CurveViewModel->bIsLocked значение true
524   Вызывает RemoveCurveKeysFromSelection(CurveViewModel)
526 Иначе
528   Записывает в CurveViewModel->bIsLocked значение false
```

<a id="sym-1132197"></a>

## SCurveEditor::RemoveCurveKeysFromSelection

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 532 · function

```
void SCurveEditor::RemoveCurveKeysFromSelection(TSharedPtr<FCurveViewModel> CurveViewModel)
```

AST · строки 532–546

```
534 Объявляет — TArray<FSelectedCurveKey> SelectedKeysForLockedCurve;
535 Перебор — for (auto SelectedKey : SelectedKeys)
537   Если (SelectedKey.Curve == CurveViewModel->CurveInfo.CurveToEdit)
539     Вызывает SelectedKeysForLockedCurve.Add(SelectedKey)
542 Перебор — for (auto KeyToDeselect : SelectedKeysForLockedCurve)
544   Вызывает RemoveFromKeySelection(KeyToDeselect)
```

<a id="sym-1132198"></a>

## SCurveEditor::GetCurveToolTipNameText

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 548 · function

```
FText SCurveEditor::GetCurveToolTipNameText() const
```

AST · строки 548–551

```
550 Возвращает CurveToolTipNameText
```

<a id="sym-1132199"></a>

## SCurveEditor::GetCurveToolTipInputText

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 553 · function

```
FText SCurveEditor::GetCurveToolTipInputText() const
```

AST · строки 553–556

```
555 Возвращает CurveToolTipInputText
```

<a id="sym-1132200"></a>

## SCurveEditor::GetCurveToolTipOutputText

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 558 · function

```
FText SCurveEditor::GetCurveToolTipOutputText() const
```

AST · строки 558–561

```
560 Возвращает CurveToolTipOutputText
```

<a id="sym-1132201"></a>

## SCurveEditor::GetInputAxisName

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 563 · function

```
FText SCurveEditor::GetInputAxisName() const
```

AST · строки 563–566

```
565 Возвращает ShowTimeInFrames() ? InputFrameAxisName : InputAxisName
```

<a id="sym-1132202"></a>

## SCurveEditor::~SCurveEditor

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 568 · function

```
SCurveEditor::~SCurveEditor()
```

AST · строки 568–576

```
570 Если (GEditor != NULL)
572   Вызывает GEditor->UnregisterForUndo(this)
575 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
```

<a id="sym-1132203"></a>

## SCurveEditor::CreateCurveSelectionWidget

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 578 · function

```
TSharedRef<SWidget> SCurveEditor::CreateCurveSelectionWidget() const
```

AST · строки 578–651

```
580 Объявляет — TSharedRef<SVerticalBox> CurveBox = SNew(SVerticalBox);
581 Если (CurveViewModels.Num() > 1)
584   Перебор — for (auto CurveViewModel : CurveViewModels)
586     Операция — CurveBox->AddSlot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0, 0, 5, 0) .FillWidth(1.0f) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("CurveEd.LabelFont")) .ColorAndOpacity(CurveViewModel->Color) .Text(FText::FromName(CurveViewModel->CurveInfo.CurveName)) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Fill) [ SNew(SCheckBox) .Style(&FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckbox")) .IsChecked(this, &SCurveEditor::IsCurveVisible, CurveViewModel) .OnCheckStateChanged(const_cast<SCurveEditor*>(this), &SCurveEditor::OnCurveIsVisibleChanged, CurveViewModel) .ToolTipText(this, &SCurveEditor::GetIsCurveVisibleToolTip, CurveViewModel) .CheckedImage(FAppStyle::Get().GetBrush("Icons.Visible")) .CheckedHoveredImage(FAppStyle::Get().GetBrush("Icons.Visible")) .CheckedPressedImage(FAppStyle::Get().GetBrush("Icons.Visible")) .UncheckedImage(FAppStyle::Get().GetBrush("Icons.Hidden")) .UncheckedHoveredImage(FAppStyle::Get().GetBrush("Icons.Hidden")) .UncheckedPressedImage(FAppStyle::Get().GetBrush("Icons.Hidden")) .Padding(8.0f) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Fill) .Padding(2, 0, 0, 0) [ SNew(SCheckBox) .Style(&FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckbox")) .IsChecked(this, &SCurveEditor::IsCurveLocked, CurveViewModel) .OnCheckStateChanged(const_cast<SCurveEditor*>(this), &SCurveEditor::OnCurveIsLockedChanged, CurveViewModel) .ToolTipText(this, &SCurveEditor::GetIsCurveLockedToolTip, CurveViewModel) .CheckedImage(FAppStyle::Get().GetBrush("Icons.Lock")) .CheckedHoveredImage(FAppStyle::Get().GetBrush("Icons.Lock")) .CheckedPressedImage(FAppStyle::Get().GetBrush("Icons.Lock")) .UncheckedImage(FAppStyle::Get().GetBrush("Icons.Unlock")) .UncheckedHoveredImage(FAppStyle::Get().GetBrush("Icons.Unlock")) .UncheckedPressedImage(FAppStyle::Get().GetBrush("Icons.Unlock")) .Padding(8.0f) .Visibility(bCanEditTrack ? EVisibility::Visible : EVisibility::Collapsed) ] ]
642 Объявляет — TSharedRef<SBorder> Border = SNew(SBorder) .Padding(FMargin(3, 2, 2, 2)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .BorderBackgroundColor(FLinearColor(0.0f, 0.0f, 0.0f, 0.3f)) [ CurveBox ];
650 Возвращает Border
```

<a id="sym-1132204"></a>

## SCurveEditor::PushWarningMenu

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 653 · function

```
void SCurveEditor::PushWarningMenu(FVector2D Position,const FText & Message)
```

AST · строки 653–663

```
655 Вызывает WarningMessageText->SetError(Message)
657 Вызывает FSlateApplication::Get().PushMenu( SharedThis( this ), FWidgetPath(), WarningMessageText->AsWidget(), Position, FPopupTransitionEffect( FPopupTransitionEffect::ContextMenu))
```

<a id="sym-1132205"></a>

## SCurveEditor::PushKeyMenu

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 665 · function

```
void SCurveEditor::PushKeyMenu(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 665–693

```
667 Объявляет — FMenuBuilder MenuBuilder(true, Commands.ToSharedRef());
668 Вызывает MenuBuilder.BeginSection("CurveEditorInterpolation", LOCTEXT("KeyInterpolationMode", "Key Interpolation"))
670 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().InterpolationCubicAuto)
671 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().InterpolationCubicUser)
672 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().InterpolationCubicBreak)
673 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().InterpolationLinear)
674 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().InterpolationConstant)
676 Вызывает MenuBuilder.EndSection()
678 Вызывает MenuBuilder.BeginSection("CurveEditorTangents", LOCTEXT("Tangents", "Tangents"))
680 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().FlattenTangents)
681 Вызывает MenuBuilder.AddMenuEntry(FCurveEditorCommands::Get().StraightenTangents)
683 Вызывает MenuBuilder.EndSection()
685 Объявляет — FWidgetPath WidgetPath = InMouseEvent.GetEventPath() != nullptr ? *InMouseEvent.GetEventPath() : FWidgetPath();
686 Объявляет — FVector2D Position = InMouseEvent.GetScreenSpacePosition();
687 Вызывает FSlateApplication::Get().PushMenu( SharedThis( this ), WidgetPath, MenuBuilder.MakeWidget(), Position, FPopupTransitionEffect( FPopupTransitionEffect::ContextMenu))
```

<a id="sym-1132206"></a>

## SCurveEditor::ComputeDesiredSize

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 696 · function

```
FVector2D SCurveEditor::ComputeDesiredSize(float) const
```

Возвращает результат DesiredSize.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 696–699

```
698 Возвращает DesiredSize.Get()
```

<a id="sym-1132207"></a>

## SCurveEditor::GetCurveAreaVisibility

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 701 · function

```
EVisibility SCurveEditor::GetCurveAreaVisibility() const
```

AST · строки 701–704

```
703 Возвращает AreCurvesVisible() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1132208"></a>

## SCurveEditor::GetCurveSelectorVisibility

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 706 · function

```
EVisibility SCurveEditor::GetCurveSelectorVisibility() const
```

AST · строки 706–709

```
708 Возвращает (IsHovered() || (false == bHideUI)) && bShowCurveSelector ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1132209"></a>

## SCurveEditor::GetEditVisibility

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 711 · function

```
EVisibility SCurveEditor::GetEditVisibility() const
```

AST · строки 711–714

```
713 Возвращает (SelectedKeys.Num() > 0) && (IsHovered() || (false == bHideUI)) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1132210"></a>

## SCurveEditor::GetColorGradientVisibility

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 716 · function

```
EVisibility SCurveEditor::GetColorGradientVisibility() const
```

AST · строки 716–719

```
718 Возвращает IsGradientEditorVisible() && IsLinearColorCurve() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1132211"></a>

## SCurveEditor::GetZoomButtonVisibility

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 721 · function

```
EVisibility SCurveEditor::GetZoomButtonVisibility() const
```

AST · строки 721–724

```
723 Возвращает (IsHovered() || (false == bHideUI)) && bShowZoomButtons ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1132212"></a>

## SCurveEditor::GetTimeEditVisibility

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 726 · function

```
EVisibility SCurveEditor::GetTimeEditVisibility() const
```

AST · строки 726–733

```
728 Если (GetEditVisibility().IsVisible())
730   Возвращает ShowTimeInFrames() ? EVisibility::Collapsed : EVisibility::Visible
732 Возвращает EVisibility::Collapsed
```

<a id="sym-1132213"></a>

## SCurveEditor::GetFrameEditVisibility

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 735 · function

```
EVisibility SCurveEditor::GetFrameEditVisibility() const
```

AST · строки 735–742

```
737 Если (GetEditVisibility().IsVisible())
739   Возвращает ShowTimeInFrames() ? EVisibility::Visible : EVisibility::Collapsed
741 Возвращает EVisibility::Collapsed
```

<a id="sym-1132214"></a>

## SCurveEditor::GetInputEditEnabled

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 744 · function

```
bool SCurveEditor::GetInputEditEnabled() const
```

AST · строки 744–759

```
746 Объявляет — bool bKeysOnSameCurves = false;
747 Цикл — for (int32 SelectedIndex = 0; SelectedIndex < SelectedKeys.Num() - 1; SelectedIndex++)
749   Цикл — for (int32 CompareIndex = SelectedIndex + 1; CompareIndex < SelectedKeys.Num(); CompareIndex++)
751     Если (SelectedKeys[SelectedIndex].Curve == SelectedKeys[CompareIndex].Curve)
753       Записывает в bKeysOnSameCurves значение true
754       Выходит из ближайшего цикла или switch — break;
758 Возвращает (SelectedKeys.Num() == 1) || !bKeysOnSameCurves
```

<a id="sym-1132215"></a>

## SCurveEditor::OnPaint

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 761 · function

```
int32 SCurveEditor::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 761–868

```
764 Объявляет — bool bEnabled = ShouldBeEnabled( bParentEnabled );
765 Объявляет — ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
766 Объявляет — const FSlateBrush* TimelineAreaBrush = FAppStyle::GetBrush("CurveEd.TimelineArea");
767 Объявляет — const FSlateBrush* WhiteBrush = FAppStyle::GetBrush("WhiteTexture");
769 Объявляет — FGeometry CurveAreaGeometry = AllottedGeometry;
772 Объявляет — FTrackScaleInfo ScaleInfo(ViewMinInput.Get(), ViewMaxInput.Get(), ViewMinOutput.Get(), ViewMaxOutput.Get(), CurveAreaGeometry.GetLocalSize());
774 Если (FMath::IsNearlyEqual(ViewMinInput.Get(), ViewMaxInput.Get()) || FMath::IsNearlyEqual(ViewMinOutput.Get(), ViewMaxOutput.Get()))
776   Возвращает 0
780 Объявляет — float ZeroInputX = ScaleInfo.InputToLocalX(0.f);
781 Объявляет — float ZeroOutputY = ScaleInfo.OutputToLocalY(0.f);
784 Объявляет — int32 BackgroundLayerId = LayerId;
785 Объявляет — float TimelineMaxX = ScaleInfo.InputToLocalX(TimelineLength.Get());
786 Вызывает FSlateDrawElement::MakeBox ( OutDrawElements, BackgroundLayerId, CurveAreaGeometry.ToPaintGeometry(FVector2D(TimelineMaxX - ZeroInputX, CurveAreaGeometry.GetLocalSize().Y), FSlateLayoutTransform(FVector2D(ZeroInputX, 0.f))), TimelineAreaBrush, DrawEffects, TimelineAreaBrush->GetTint(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() )
797 Объявляет — int32 GridLineLayerId = BackgroundLayerId + 1;
798 Вызывает PaintGridLines(CurveAreaGeometry, ScaleInfo, OutDrawElements, GridLineLayerId, MyCullingRect, DrawEffects)
801 Объявляет — int32 ZeroLineLayerId = GridLineLayerId + 1;
802 Объявляет — TArray<FVector2D> ZeroLinePoints;
803 Вызывает ZeroLinePoints.Add( FVector2D( ZeroInputX, 0 ) )
804 Вызывает ZeroLinePoints.Add( FVector2D( ZeroInputX, CurveAreaGeometry.GetLocalSize().Y ) )
805 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, ZeroLineLayerId, AllottedGeometry.ToPaintGeometry(), ZeroLinePoints, DrawEffects, FLinearColor::White, false )
815 Если ( AreCurvesVisible() )
817   Вызывает FSlateDrawElement::MakeBox ( OutDrawElements, ZeroLineLayerId, CurveAreaGeometry.ToPaintGeometry( FVector2D(CurveAreaGeometry.Size.X, 1), FSlateLayoutTransform(FVector2D(0.f, ZeroOutputY)) ), WhiteBrush, DrawEffects, WhiteBrush->GetTint( InWidgetStyle ) * InWidgetStyle.GetColorAndOpacityTint() )
828 Объявляет — int32 LockedCurveLayerID = ZeroLineLayerId + 1;
829 Объявляет — int32 CurveLayerId = LockedCurveLayerID + 1;
831 Объявляет — int32 KeyLayerId = CurveLayerId + 1;
832 Объявляет — int32 SelectedKeyLayerId = KeyLayerId + 1;
834 Объявляет — bool bAnyCurveViewModelsSelected = AnyCurveViewModelsSelected();
836 Если ( AreCurvesVisible() )
839   Перебор — for ( auto CurveViewModel : CurveViewModels )
841     Если (CurveViewModel->bIsVisible)
843       Вызывает PaintCurve(CurveViewModel, CurveAreaGeometry, ScaleInfo, OutDrawElements, CurveViewModel->bIsLocked ? LockedCurveLayerID : CurveLayerId, MyCullingRect, DrawEffects, InWidgetStyle, bAnyCurveViewModelsSelected)
848   Перебор — for (auto CurveViewModel : CurveViewModels)
850     Если (CurveViewModel->bIsVisible)
852       Вызывает PaintKeys(CurveViewModel, ScaleInfo, OutDrawElements, KeyLayerId, SelectedKeyLayerId, CurveAreaGeometry, MyCullingRect, DrawEffects, InWidgetStyle, bAnyCurveViewModelsSelected)
858 Объявляет — int32 ChildrenLayerId = SelectedKeyLayerId + 1;
859 Объявляет — int32 MarqueeLayerId = SCompoundWidget::OnPaint(Args, CurveAreaGeometry, MyCullingRect, OutDrawElements, ChildrenLayerId, InWidgetStyle, bParentEnabled);
862 Если (DragState == EDragState::MarqueeSelect)
864   Вызывает PaintMarquee(AllottedGeometry, MyCullingRect, OutDrawElements, MarqueeLayerId)
867 Возвращает MarqueeLayerId + 1
```

<a id="sym-1132216"></a>

## SCurveEditor::PaintCurve

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 870 · function

```
void SCurveEditor::PaintCurve(TSharedPtr<FCurveViewModel> CurveViewModel,const FGeometry & AllottedGeometry,FTrackScaleInfo & ScaleInfo,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FSlateRect & MyCullingRect,ESlateDrawEffect DrawEffects,const FWidgetStyle & InWidgetStyle,bool bAnyCurveViewModelsSelected) const
```

AST · строки 870–953

```
873 Если (CurveViewModel.IsValid())
875   Если (bDrawCurve)
877     Объявляет — FLinearColor Color = InWidgetStyle.GetColorAndOpacityTint() * CurveViewModel->Color;
880     Если (!CurveViewModel->bIsSelected && bAnyCurveViewModelsSelected)
882       Обновляет Color операцией *= с FLinearColor(1.0f,1.0f,1.0f,0.2f)
886     Если (CurveViewModel->bIsLocked)
888       Обновляет Color операцией *= с FLinearColor(1.0f,1.0f,1.0f,0.35f)
891     Объявляет — TArray<FVector2D> LinePoints;
892     Объявляет — int32 CurveDrawInterval = 1;
894     Объявляет — FRealCurve* Curve = CurveViewModel->CurveInfo.CurveToEdit;
895     Объявляет — const float NumKeys = Curve->GetNumKeys();
897     Если (NumKeys < 2)
900       Объявляет — float Value = Curve->Eval(0.0f);
901       Объявляет — float Y = ScaleInfo.OutputToLocalY(Value);
902       Вызывает LinePoints.Add(FVector2D(0.0f, Y))
903       Вызывает LinePoints.Add(FVector2D(AllottedGeometry.GetLocalSize().X, Y))
905       Вызывает FSlateDrawElement::MakeLines(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, DrawEffects, Color)
906       Вызывает LinePoints.Empty()
908     Иначе
910       Объявляет — TArray<FKeyHandle> KeyHandles;
911       Объявляет — TArray<TPair<float,float>> Key_TimeValuePairs;
912       Вызывает KeyHandles.Reserve(NumKeys)
913       Вызывает Key_TimeValuePairs.Reserve(NumKeys)
914       Цикл — for (auto It = Curve->GetKeyHandleIterator(); It; ++It)
916         Объявляет — const FKeyHandle& KeyHandle = *It;
918         Вызывает KeyHandles.Add(KeyHandle)
919         Вызывает Key_TimeValuePairs.Emplace(Curve->GetKeyTimeValuePair(KeyHandle))
924       Объявляет — float ArriveX = ScaleInfo.InputToLocalX(Key_TimeValuePairs[0].Key);
925       Объявляет — float ArriveY = ScaleInfo.OutputToLocalY(Key_TimeValuePairs[0].Value);
926       Объявляет — float LeaveY = ScaleInfo.OutputToLocalY(Key_TimeValuePairs.Last().Value);
927       Объявляет — float LeaveX = ScaleInfo.InputToLocalX(Key_TimeValuePairs.Last().Key);
930       Вызывает LinePoints.Add(FVector2D(0.0f, ArriveY))
931       Вызывает LinePoints.Add(FVector2D(ArriveX, ArriveY))
932       Вызывает FSlateDrawElement::MakeLines(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, DrawEffects, Color)
933       Вызывает LinePoints.Empty()
936       Вызывает LinePoints.Add(FVector2D(AllottedGeometry.GetLocalSize().X, LeaveY))
937       Вызывает LinePoints.Add(FVector2D(LeaveX, LeaveY))
938       Вызывает FSlateDrawElement::MakeLines(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, DrawEffects, Color)
939       Вызывает LinePoints.Empty()
944       Цикл — for (int32 i = 0;i<NumKeys-1;++i)
946         Вызывает CreateLinesForSegment(Curve, Curve->GetKeyInterpMode(KeyHandles[i]), Key_TimeValuePairs[i], Key_TimeValuePairs[i+1], LinePoints, ScaleInfo)
947         Вызывает FSlateDrawElement::MakeLines(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, DrawEffects, Color)
948         Вызывает LinePoints.Empty()
```

<a id="sym-1132217"></a>

## SCurveEditor::CreateLinesForSegment

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 956 · function

```
void SCurveEditor::CreateLinesForSegment(FRealCurve * Curve,ERichCurveInterpMode InterpMode,const TPair<float,float> & Key1_TimeValue,const TPair<float,float> & Key2_TimeValue,TArray<FVector2D> & Points,FTrackScaleInfo & ScaleInfo) const
```

AST · строки 956–999

```
958 Выбор ветви — switch(InterpMode)
960   Ветка RCIM_Constant
963     Вызывает Points.Add(FVector2D(Key1_TimeValue.Key, Key1_TimeValue.Value))
964     Вызывает Points.Add(FVector2D(Key2_TimeValue.Key, Key1_TimeValue.Value))
965     Вызывает Points.Add(FVector2D(Key2_TimeValue.Key, Key1_TimeValue.Value))
966     Вызывает Points.Add(FVector2D(Key2_TimeValue.Key, Key2_TimeValue.Value))
967     Вызывает Points.Add(FVector2D(Key2_TimeValue.Key, Key1_TimeValue.Value))
968     Выходит из ближайшего цикла или switch — break;
969   Ветка RCIM_Linear
971     Вызывает Points.Add(FVector2D(Key1_TimeValue.Key, Key1_TimeValue.Value))
972     Вызывает Points.Add(FVector2D(Key2_TimeValue.Key, Key2_TimeValue.Value))
973     Выходит из ближайшего цикла или switch — break;
974   Ветка RCIM_Cubic
976     Объявляет — const float StepSize = 1.0f;
978     Объявляет — float StartX = FMath::Max(ScaleInfo.InputToLocalX(Key1_TimeValue.Key), 0.0f) ;
979     Объявляет — float EndX = FMath::Min(ScaleInfo.InputToLocalX(Key2_TimeValue.Key),ScaleInfo.WidgetSize.X);
980     Цикл — for(;StartX<EndX; StartX += StepSize)
982       Объявляет — float CurveIn = ScaleInfo.LocalXToInput(FMath::Min(StartX,EndX));
983       Объявляет — float CurveOut = Curve->Eval(CurveIn);
984       Вызывает Points.Add(FVector2D(CurveIn,CurveOut))
986     Вызывает Points.Add(FVector2D(Key2_TimeValue.Key,Key2_TimeValue.Value))
988     Выходит из ближайшего цикла или switch — break;
992 Цикл — for(auto It = Points.CreateIterator();It;++It)
994   Объявляет — FVector2D Vec2D = *It;
995   Записывает в Vec2D.X значение ScaleInfo.InputToLocalX(Vec2D.X)
996   Записывает в Vec2D.Y значение ScaleInfo.OutputToLocalY(Vec2D.Y)
997   Записывает в *It значение Vec2D
```

<a id="sym-1132218"></a>

## SCurveEditor::PaintKeys

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 1001 · function

```
void SCurveEditor::PaintKeys(TSharedPtr<FCurveViewModel> CurveViewModel,FTrackScaleInfo & ScaleInfo,FSlateWindowElementList & OutDrawElements,int32 LayerId,int32 SelectedLayerId,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,ESlateDrawEffect DrawEffects,const FWidgetStyle & InWidgetStyle,bool bAnyCurveViewModelsSelected) const
```

AST · строки 1001–1052

```
1003 Объявляет — FLinearColor KeyColor = CurveViewModel->bIsLocked ? FLinearColor(0.1f,0.1f,0.1f,1.f) : InWidgetStyle.GetColorAndOpacityTint();
1005 Объявляет — const bool bHasRichCurves = CurveOwner->HasRichCurves();
1008 Объявляет — ERichCurveInterpMode LastInterpMode = RCIM_Linear;
1009 Объявляет — FRealCurve* Curve = CurveViewModel->CurveInfo.CurveToEdit;
1010 Цикл — for (auto It(Curve->GetKeyHandleIterator()); It; ++It)
1012   Объявляет — FKeyHandle KeyHandle = *It;
1015   Объявляет — FVector2D KeyLocation( ScaleInfo.InputToLocalX(Curve->GetKeyTime(KeyHandle)), ScaleInfo.OutputToLocalY(Curve->GetKeyValue(KeyHandle)));
1018   Объявляет — FVector2D KeyIconLocation = KeyLocation - (CONST_KeySize / 2);
1021   Объявляет — bool IsSelected = IsKeySelected(FSelectedCurveKey(Curve,KeyHandle));
1022   Объявляет — const FSlateBrush* KeyBrush = IsSelected ? FAppStyle::GetBrush("CurveEd.CurveKeySelected") : FAppStyle::GetBrush("CurveEd.CurveKey");
1023   Объявляет — int32 LayerToUse = IsSelected ? SelectedLayerId: LayerId;
1026   Объявляет — FLinearColor SelectionTint = !CurveViewModel->bIsSelected && !IsSelected && bAnyCurveViewModelsSelected ? FLinearColor(1.0f,1.0f,1.0f,0.2f) : FLinearColor(1.0f,1.0f,1.0f,1.0f);
1028   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerToUse, AllottedGeometry.ToPaintGeometry( CONST_KeySize, FSlateLayoutTransform(KeyIconLocation) ), KeyBrush, DrawEffects, KeyBrush->GetTint( InWidgetStyle ) * InWidgetStyle.GetColorAndOpacityTint() * KeyColor * SelectionTint )
1038   Объявляет — bool bIsTangentSelected = false;
1039   Объявляет — bool bIsArrivalSelected = false;
1040   Объявляет — bool bIsLeaveSelected = false;
1041   Если (bHasRichCurves)
1043     Объявляет — FRichCurve* RichCurve = (FRichCurve*)Curve;
1044     Если (IsTangentVisible(RichCurve, KeyHandle, bIsTangentSelected, bIsArrivalSelected, bIsLeaveSelected) && (RichCurve->GetKeyInterpMode(KeyHandle) == RCIM_Cubic || LastInterpMode == RCIM_Cubic))
1046       Вызывает PaintTangent(CurveViewModel, ScaleInfo, RichCurve, KeyHandle, KeyLocation, OutDrawElements, LayerId, AllottedGeometry, MyCullingRect, DrawEffects, LayerToUse, InWidgetStyle, bIsTangentSelected, bIsArrivalSelected, bIsLeaveSelected, bAnyCurveViewModelsSelected)
1050   Записывает в LastInterpMode значение Curve->GetKeyInterpMode(KeyHandle)
```

<a id="sym-1132219"></a>

## SCurveEditor::PaintTangent

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 1055 · function

```
void SCurveEditor::PaintTangent(TSharedPtr<FCurveViewModel> CurveViewModel,FTrackScaleInfo & ScaleInfo,FRichCurve * Curve,FKeyHandle KeyHandle,FVector2D KeyLocation,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,ESlateDrawEffect DrawEffects,int32 LayerToUse,const FWidgetStyle & InWidgetStyle,bool bTangentSelected,bool bIsArrivalSelected,bool bIsLeaveSelected,bool bAnyCurveViewModelsSelected) const
```

AST · строки 1055–1117

```
1057 Объявляет — FVector2D ArriveTangentLocation, LeaveTangentLocation;
1058 Вызывает GetTangentPoints(ScaleInfo, FSelectedCurveKey(Curve,KeyHandle), ArriveTangentLocation, LeaveTangentLocation)
1060 Объявляет — FVector2D ArriveTangentIconLocation = ArriveTangentLocation - (CONST_TangentSize / 2);
1061 Объявляет — FVector2D LeaveTangentIconLocation = LeaveTangentLocation - (CONST_TangentSize / 2);
1063 Объявляет — const FSlateBrush* TangentBrush = FAppStyle::GetBrush("CurveEd.Tangent");
1064 Объявляет — const FSlateBrush* TangentBrushSelected = FAppStyle::GetBrush("CurveEd.TangentSelected");
1065 Объявляет — const FLinearColor TangentColor = FAppStyle::GetColor("CurveEd.TangentColor");
1066 Объявляет — const FLinearColor TangentColorSelected = FAppStyle::GetColor("CurveEd.TangentColorSelected");
1068 Объявляет — bool LeaveTangentSelected = bTangentSelected && bIsLeaveSelected;
1069 Объявляет — bool ArriveTangentSelected = bTangentSelected && bIsArrivalSelected;
1071 Объявляет — FLinearColor LeaveSelectionTint = !CurveViewModel->bIsSelected && !LeaveTangentSelected && bAnyCurveViewModelsSelected ? FLinearColor(1.0f,1.0f,1.0f,0.2f) : FLinearColor(1.0f,1.0f,1.0f,1.0f);
1072 Объявляет — FLinearColor ArriveSelectionTint = !CurveViewModel->bIsSelected && !ArriveTangentSelected && bAnyCurveViewModelsSelected ? FLinearColor(1.0f,1.0f,1.0f,0.2f) : FLinearColor(1.0f,1.0f,1.0f,1.0f);
1075 Объявляет — TArray<FVector2D> LinePoints;
1076 Вызывает LinePoints.Add(FVector2D(KeyLocation))
1077 Вызывает LinePoints.Add(FVector2D(ArriveTangentLocation))
1078 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, DrawEffects, ArriveTangentSelected ? TangentColorSelected * ArriveSelectionTint : TangentColor * ArriveSelectionTint )
1087 Вызывает LinePoints.Empty()
1088 Вызывает LinePoints.Add(FVector2D(KeyLocation))
1089 Вызывает LinePoints.Add(FVector2D(LeaveTangentLocation))
1090 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, DrawEffects, LeaveTangentSelected ? TangentColorSelected * LeaveSelectionTint : TangentColor * LeaveSelectionTint )
1100 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerToUse, AllottedGeometry.ToPaintGeometry( CONST_TangentSize, FSlateLayoutTransform(ArriveTangentIconLocation) ), ArriveTangentSelected ? TangentBrushSelected : TangentBrush, DrawEffects, ArriveTangentSelected ? TangentBrushSelected->GetTint( InWidgetStyle ) * ArriveSelectionTint : TangentBrush->GetTint( InWidgetStyle ) * InWidgetStyle.GetColorAndOpacityTint() * ArriveSelectionTint )
1109 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerToUse, AllottedGeometry.ToPaintGeometry( CONST_TangentSize, FSlateLayoutTransform(LeaveTangentIconLocation) ), LeaveTangentSelected ? TangentBrushSelected : TangentBrush, DrawEffects, LeaveTangentSelected ? TangentBrushSelected->GetTint( InWidgetStyle ) * LeaveSelectionTint : TangentBrush->GetTint( InWidgetStyle ) * InWidgetStyle.GetColorAndOpacityTint() * LeaveSelectionTint )
```

<a id="sym-1132220"></a>

## SCurveEditor::CalcGridLineStepDistancePow2

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 1120 · function

```
float SCurveEditor::CalcGridLineStepDistancePow2(double RawValue)
```

AST · строки 1120–1123

```
1122 Возвращает float(double(FMath::RoundUpToPowerOfTwo(uint32(RawValue*1024.0))>>1)/1024.0)
```

<a id="sym-1132221"></a>

## SCurveEditor::GetTimeStep

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 1125 · function

```
float SCurveEditor::GetTimeStep(FTrackScaleInfo & ScaleInfo) const
```

AST · строки 1125–1134

```
1127 Объявляет — const float MaxGridPixelSpacing = 150.0f;
1129 Объявляет — const float GridPixelSpacing = FMath::Min(ScaleInfo.WidgetSize.GetMin()/1.5f, MaxGridPixelSpacing);
1131 Объявляет — double MaxTimeStep = ScaleInfo.LocalXToInput(ViewMinInput.Get() + GridPixelSpacing) - ScaleInfo.LocalXToInput(ViewMinInput.Get());
1133 Возвращает CalcGridLineStepDistancePow2(MaxTimeStep)
```

<a id="sym-1132222"></a>

## SCurveEditor::PaintGridLines

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 1136 · function

```
void SCurveEditor::PaintGridLines(const FGeometry & AllottedGeometry,FTrackScaleInfo & ScaleInfo,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FSlateRect & MyCullingRect,ESlateDrawEffect DrawEffects) const
```

AST · строки 1136–1242

```
1139 Объявляет — const float MaxGridPixelSpacing = 150.0f;
1141 Объявляет — const float GridPixelSpacing = FMath::Min(ScaleInfo.WidgetSize.GetMin()/1.5f, MaxGridPixelSpacing);
1143 Объявляет — const FLinearColor GridTextColor = FLinearColor(1.0f,1.0f,1.0f, 0.75f) ;
1147 Объявляет — float TimeStep = GetTimeStep(ScaleInfo);
1148 Объявляет — float ScreenStepTime = ScaleInfo.InputToLocalX(TimeStep) - ScaleInfo.InputToLocalX(0.0f);
1150 Если (ScreenStepTime >= 1.0f)
1152   Объявляет — float StartTime = ScaleInfo.LocalXToInput(0.0f);
1153   Объявляет — TArray<FVector2D> LinePoints;
1154   Объявляет — float ScaleX = (TimeStep)/(AllottedGeometry.GetLocalSize().X);
1157   Объявляет — float StartOffset = -FMath::Fractional(StartTime / TimeStep)*ScreenStepTime;
1158   Объявляет — float Time = ScaleInfo.LocalXToInput(StartOffset);
1159   Цикл — for(float X = StartOffset;X< AllottedGeometry.GetLocalSize().X;X+= ScreenStepTime, Time += TimeStep)
1161     Если (SMALL_NUMBER < FMath::Abs(X))
1163       Вызывает LinePoints.Add(FVector2D(X, 0.0))
1164       Вызывает LinePoints.Add(FVector2D(X, AllottedGeometry.GetLocalSize().Y))
1165       Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, DrawEffects, GridColor, false)
1175       Если (bDrawInputGridNumbers)
1177         Объявляет — FString TimeStr = FString::Printf(TEXT("%.2f"), Time);
1178         Вызывает FSlateDrawElement::MakeText(OutDrawElements,LayerId,AllottedGeometry.MakeChild(FVector2D(1.0f, ScaleX ), FSlateLayoutTransform(FVector2D(X, 0.0))).ToPaintGeometry(),TimeStr, FAppStyle::GetFontStyle("CurveEd.InfoFont"), DrawEffects, GridTextColor )
1182       Вызывает LinePoints.Empty()
1190 Если ( AreCurvesVisible() )
1192   Объявляет — double MaxValueStep = ScaleInfo.LocalYToOutput(0) - ScaleInfo.LocalYToOutput(GridPixelSpacing) ;
1193   Объявляет — float ValueStep = CalcGridLineStepDistancePow2(MaxValueStep);
1194   Объявляет — float ScreenStepValue = ScaleInfo.OutputToLocalY(0.0f) - ScaleInfo.OutputToLocalY(ValueStep);
1195   Если (ScreenStepValue >= 1.0f)
1197     Объявляет — float StartValue = ScaleInfo.LocalYToOutput(0.0f);
1198     Объявляет — TArray<FVector2D> LinePoints;
1200     Объявляет — float StartOffset = FMath::Fractional(StartValue / ValueStep)*ScreenStepValue;
1201     Объявляет — float Value = ScaleInfo.LocalYToOutput(StartOffset);
1202     Объявляет — float ScaleY = (ValueStep)/(AllottedGeometry.GetLocalSize().Y);
1204     Цикл — for(float Y = StartOffset;Y< AllottedGeometry.GetLocalSize().Y;Y+= ScreenStepValue, Value-=ValueStep)
1206       Если (SMALL_NUMBER < FMath::Abs(Y))
1208         Вызывает LinePoints.Add(FVector2D(0.0f, Y))
1209         Вызывает LinePoints.Add(FVector2D(AllottedGeometry.GetLocalSize().X,Y))
1210         Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, DrawEffects, GridColor, false)
1220         Если (bDrawOutputGridNumbers)
1222           Объявляет — FString ValueStr = FString::Printf(TEXT("%.2f"), Value);
1223           Объявляет — FSlateFontInfo Font = FAppStyle::GetFontStyle("CurveEd.InfoFont");
1225           Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
1226           Объявляет — FVector2D DrawSize = FontMeasureService->Measure(ValueStr, Font);
1229           Вызывает FSlateDrawElement::MakeText(OutDrawElements,LayerId,AllottedGeometry.MakeChild(FVector2D(ScaleY, 1.0f ), FSlateLayoutTransform(FVector2D(0.0f, Y))).ToPaintGeometry(), ValueStr, Font, DrawEffects, GridTextColor )
1233           Вызывает FSlateDrawElement::MakeText(OutDrawElements,LayerId,AllottedGeometry.MakeChild(FVector2D(ScaleY, 1.0f ), FSlateLayoutTransform(FVector2D(AllottedGeometry.GetLocalSize().X-DrawSize.X, Y))).ToPaintGeometry(), ValueStr, Font, DrawEffects, GridTextColor )
1237         Вызывает LinePoints.Empty()
```

<a id="sym-1132223"></a>

## SCurveEditor::PaintMarquee

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 1244 · function

```
void SCurveEditor::PaintMarquee(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 1244–1262

```
1246 Объявляет — FVector2D MarqueTopLeft( FMath::Min(MouseDownLocation.X, MouseMoveLocation.X), FMath::Min(MouseDownLocation.Y, MouseMoveLocation.Y) );
1251 Объявляет — FVector2D MarqueBottomRight( FMath::Max(MouseDownLocation.X, MouseMoveLocation.X), FMath::Max(MouseDownLocation.Y, MouseMoveLocation.Y) );
1256 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(MarqueBottomRight - MarqueTopLeft, FSlateLayoutTransform(MarqueTopLeft)), FAppStyle::GetBrush(TEXT("MarqueeSelection")) )
```

<a id="sym-1132224"></a>

## SCurveEditor::GetInputNumericEntryBoxDelta

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 1264 · function

```
float SCurveEditor::GetInputNumericEntryBoxDelta() const
```

AST · строки 1264–1267

```
1266 Возвращает bInputSnappingEnabled.Get() ? InputSnap.Get() : 0
```

<a id="sym-1132225"></a>

## SCurveEditor::GetOutputNumericEntryBoxDelta

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 1269 · function

```
float SCurveEditor::GetOutputNumericEntryBoxDelta() const
```

AST · строки 1269–1272

```
1271 Возвращает bOutputSnappingEnabled.Get() ? OutputSnap.Get() : 0
```

<a id="sym-1132226"></a>

## SCurveEditor::SetCurveOwner

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 1274 · function

```
void SCurveEditor::SetCurveOwner(FCurveOwnerInterface * InCurveOwner,bool bCanEdit)
```

AST · строки 1274–1322

```
1276 Если (InCurveOwner != CurveOwner)
1278   Вызывает EmptyAllSelection()
1281 Вызывает GradientViewer->SetCurveOwner(InCurveOwner)
1283 Записывает в CurveOwner значение InCurveOwner
1284 Записывает в bCanEditTrack значение bCanEdit
1286 Если (bAreCurvesVisible.IsBound() == false || SetAreCurvesVisibleHandler.IsBound() == false)
1288   Записывает в bAreCurvesVisible значение !IsLinearColorCurve()
1291 Записывает в bIsGradientEditorVisible значение IsLinearColorCurve()
1293 Вызывает CurveViewModels.Empty()
1294 Если (CurveOwner != NULL)
1296   Перебор — for (const FRichCurveEditInfo& CurveInfo : CurveOwner->GetCurves())
1298     Вызывает CurveViewModels.Add(TSharedPtr<FCurveViewModel>(new FCurveViewModel(CurveInfo, CurveOwner->GetCurveColor(CurveInfo), !bCanEdit)))
1300   Если (bCanEdit)
1302     Вызывает CurveOwner->MakeTransactional()
1306 Вызывает ValidateSelection()
1308 Если (GetAutoFrame())
1310   Если ( bZoomToFitVertical )
1312     Вызывает ZoomToFitVertical()
1315   Если ( bZoomToFitHorizontal )
1317     Вызывает ZoomToFitHorizontal()
1321 Вызывает CurveSelectionWidget.Pin()->SetContent(CreateCurveSelectionWidget())
```

<a id="sym-1132227"></a>

## SCurveEditor::RegisterToPropertyChangedEvent

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 1324 · function

```
void SCurveEditor::RegisterToPropertyChangedEvent(const TSharedPtr<IPropertyHandle> & InRootPropertyHandle)
```

AST · строки 1324–1333

```
1326 Записывает в RootPropertyHandleWeak значение InRootPropertyHandle.ToWeakPtr()
1327 Объявляет — const auto OnChildPropertyChanged = TDelegate<void(const FPropertyChangedEvent&)>::CreateSP(this, &SCurveEditor::OnRootPropertyChanged);
1329 Если (const TSharedPtr<IPropertyHandle> RootPropertyHandle = RootPropertyHandleWeak.Pin())
1331   Вызывает RootPropertyHandle->SetOnChildPropertyValueChangedWithData(OnChildPropertyChanged)
```

<a id="sym-1132228"></a>

## SCurveEditor::SetZoomToFit

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 1335 · function

```
void SCurveEditor::SetZoomToFit(bool bNewZoomToFitVertical,bool bNewZoomToFitHorizontal)
```

AST · строки 1335–1339

```
1337 Записывает в bZoomToFitVertical значение bNewZoomToFitVertical
1338 Записывает в bZoomToFitHorizontal значение bNewZoomToFitHorizontal
```

<a id="sym-1132229"></a>

## SCurveEditor::SetRequireFocusToZoom

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 1341 · function

```
void SCurveEditor::SetRequireFocusToZoom(bool bInRequireFocusToZoom)
```

Выполняет присваивание bRequireFocusToZoom из bInRequireFocusToZoom. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1341–1344

```
1343 Записывает в bRequireFocusToZoom значение bInRequireFocusToZoom
```

<a id="sym-1132230"></a>

## SCurveEditor::OnQueryShowFocus

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 1346 · function

```
TOptional<bool> SCurveEditor::OnQueryShowFocus(const EFocusCause InFocusCause) const
```

AST · строки 1346–1354

```
1348 Если (bRequireFocusToZoom)
1351   Возвращает TOptional<bool>(true)
1353 Возвращает TOptional<bool>()
```

<a id="sym-1132231"></a>

## SCurveEditor::GetCurveOwner

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 1356 · function

```
FCurveOwnerInterface * SCurveEditor::GetCurveOwner() const
```

AST · строки 1356–1359

```
1358 Возвращает CurveOwner
```

<a id="sym-1132232"></a>

## SCurveEditor::GetCurve

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 1361 · function

```
FRealCurve * SCurveEditor::GetCurve(int32 CurveIndex) const
```

AST · строки 1361–1368

```
1363 Если (CurveIndex < CurveViewModels.Num())
1365   Возвращает CurveViewModels[CurveIndex]->CurveInfo.CurveToEdit
1367 Возвращает NULL
```

<a id="sym-1132233"></a>

## SCurveEditor::DeleteSelectedKeys

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 1370 · function

```
void SCurveEditor::DeleteSelectedKeys()
```

AST · строки 1370–1399

```
1372 Объявляет — const FScopedTransaction Transaction(LOCTEXT("CurveEditor_RemoveKeys", "Delete Key(s)"));
1373 Вызывает CurveOwner->ModifyOwner()
1374 Объявляет — TSet<FRealCurve*> ChangedCurves;
1377 Цикл с условием — while(SelectedKeys.Num() > 0)
1380   Объявляет — FSelectedCurveKey Key = SelectedKeys.Pop();
1381   Если (IsValidCurve(Key.Curve))
1384     Вызывает Key.Curve->DeleteKey(Key.KeyHandle)
1385     Вызывает ChangedCurves.Add(Key.Curve)
1389 Объявляет — TArray<FRichCurveEditInfo> ChangedCurveEditInfos;
1390 Перебор — for (auto CurveViewModel : CurveViewModels)
1392   Если (ChangedCurves.Contains(CurveViewModel->CurveInfo.CurveToEdit))
1394     Вызывает ChangedCurveEditInfos.Add(CurveViewModel->CurveInfo)
1398 Вызывает CurveOwner->OnCurveChanged(ChangedCurveEditInfos)
```

<a id="sym-1132234"></a>

## SCurveEditor::OnMouseButtonDown

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 1401 · function

```
FReply SCurveEditor::OnMouseButtonDown(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 1401–1428

```
1404 Вызывает EndDragTransaction()
1406 Объявляет — const bool bLeftMouseButton = InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton;
1407 Объявляет — const bool bMiddleMouseButton = InMouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton;
1408 Объявляет — const bool bRightMouseButton = InMouseEvent.GetEffectingButton() == EKeys::RightMouseButton;
1410 Записывает в DragState значение EDragState::PreDrag
1411 Записывает в MovementAxisLock значение EMovementAxisLock::None
1413 Если (bLeftMouseButton || bMiddleMouseButton || bRightMouseButton)
1415   Записывает в MouseDownLocation значение InMyGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition())
1418   Если (!HasKeyboardFocus())
1420     Вызывает FSlateApplication::Get().SetKeyboardFocus(SharedThis(this), EFocusCause::SetDirectly)
1424   Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
1427 Возвращает FReply::Unhandled()
```

<a id="sym-1132235"></a>

## SCurveEditor::AddNewKey

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 1430 · function

```
void SCurveEditor::AddNewKey(FGeometry InMyGeometry,FVector2D ScreenPosition,TSharedPtr<TArray<TSharedPtr<FCurveViewModel>>> CurvesToAddKeysTo,bool bAddKeysInline)
```

AST · строки 1430–1470

```
1432 Объявляет — const FScopedTransaction Transaction(LOCTEXT("CurveEditor_AddKey", "Add Key(s)"));
1433 Вызывает CurveOwner->ModifyOwner()
1434 Объявляет — TArray<FRichCurveEditInfo> ChangedCurveEditInfos;
1435 Перебор — for (TSharedPtr<FCurveViewModel> CurveViewModel : *CurvesToAddKeysTo)
1437   Если (!CurveViewModel->bIsLocked)
1439     Объявляет — FRealCurve* SelectedCurve = CurveViewModel->CurveInfo.CurveToEdit;
1440     Если (IsValidCurve(SelectedCurve))
1442       Объявляет — FTrackScaleInfo ScaleInfo(ViewMinInput.Get(), ViewMaxInput.Get(), ViewMinOutput.Get(), ViewMaxOutput.Get(), InMyGeometry.GetLocalSize());
1444       Объявляет — FVector2D LocalClickPos = InMyGeometry.AbsoluteToLocal(ScreenPosition);
1446       Объявляет — float Input = ScaleInfo.LocalXToInput(LocalClickPos.X);
1447       Объявляет — float Output;
1448       Если (bAddKeysInline)
1450         Записывает в Output значение SelectedCurve->Eval(Input)
1452       Иначе
1454         Записывает в Output значение ScaleInfo.LocalYToOutput(LocalClickPos.Y)
1456       Объявляет — FVector2D NewKeyLocation = SnapLocation(FVector2D(Input, Output));
1457       Объявляет — FKeyHandle NewKeyHandle = SelectedCurve->AddKey(NewKeyLocation.X, NewKeyLocation.Y);
1459       Вызывает EmptyAllSelection()
1460       Вызывает AddToKeySelection(FSelectedCurveKey(SelectedCurve, NewKeyHandle))
1461       Вызывает ChangedCurveEditInfos.Add(CurveViewModel->CurveInfo)
1466 Если (ChangedCurveEditInfos.Num() > 0)
1468   Вызывает CurveOwner->OnCurveChanged(ChangedCurveEditInfos)
```

<a id="sym-1132236"></a>

## SCurveEditor::OnMouseCaptureLost

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 1472 · function

```
void SCurveEditor::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

AST · строки 1472–1480

```
1475 Если (DragState == EDragState::DragKey || DragState == EDragState::FreeDrag || DragState == EDragState::DragTangent)
1477   Вызывает EndDragTransaction()
1479 Записывает в DragState значение EDragState::None
```

<a id="sym-1132237"></a>

## SCurveEditor::OnMouseButtonUp

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 1482 · function

```
FReply SCurveEditor::OnMouseButtonUp(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 1482–1498

```
1484 Если (this->HasMouseCapture())
1486   Если (DragState == EDragState::PreDrag)
1489     Вызывает ProcessClick(InMyGeometry, InMouseEvent)
1491   Иначе
1493     Вызывает EndDrag(InMyGeometry, InMouseEvent)
1495   Возвращает FReply::Handled().ReleaseMouseCapture()
1497 Возвращает FReply::Unhandled()
```

<a id="sym-1132238"></a>

## ClampViewRangeToDataIfBound

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 1500 · function

```
void ClampViewRangeToDataIfBound(float & NewViewMin,float & NewViewMax,const TAttribute<TOptional<float>> & DataMin,const TAttribute<TOptional<float>> & DataMax,const float ViewRange)
```

AST · строки 1500–1517

```
1503 Объявляет — const TOptional<float> & Min = DataMin.Get();
1504 Объявляет — const TOptional<float> & Max = DataMax.Get();
1505 Если ( Min.IsSet() && NewViewMin < Min.GetValue())
1508   Записывает в NewViewMin значение Min.GetValue()
1509   Записывает в NewViewMax значение ViewRange
1511 Иначе
1511   Если ( Max.IsSet() && NewViewMax > Max.GetValue() )
1514     Записывает в NewViewMin значение Max.GetValue() - ViewRange
1515     Записывает в NewViewMax значение Max.GetValue()
```

<a id="sym-1132239"></a>

## SCurveEditor::OnMouseMove

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 1519 · function

```
FReply SCurveEditor::OnMouseMove(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 1519–1538

```
1521 Вызывает UpdateCurveToolTip(InMyGeometry, InMouseEvent)
1523 Объявляет — FRealCurve* Curve = GetCurve(0);
1524 Если ( Curve != NULL && this->HasMouseCapture())
1526   Если (DragState == EDragState::PreDrag)
1528     Вызывает TryStartDrag(InMyGeometry, InMouseEvent)
1530   Если (DragState != EDragState::None)
1532     Вызывает ProcessDrag(InMyGeometry, InMouseEvent)
1534   Записывает в MouseMoveLocation значение InMyGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition())
1535   Возвращает FReply::Handled()
1537 Возвращает FReply::Unhandled()
```

<a id="sym-1132240"></a>

## SCurveEditor::UpdateCurveToolTip

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 1540 · function

```
void SCurveEditor::UpdateCurveToolTip(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 1540–1604

```
1542 Если (Settings->GetShowCurveEditorCurveToolTips())
1544   Объявляет — TSharedPtr<FCurveViewModel> HoveredCurve = HitTestCurves(InMyGeometry, InMouseEvent);
1546   Если (HoveredCurve.IsValid() && HoveredCurve->bIsVisible)
1548     Объявляет — FTrackScaleInfo ScaleInfo(ViewMinInput.Get(), ViewMaxInput.Get(), ViewMinOutput.Get(), ViewMaxOutput.Get(), InMyGeometry.GetLocalSize());
1549     Объявляет — const FVector2D HitPosition = InMyGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition());
1550     Объявляет — float Time = ScaleInfo.LocalXToInput(HitPosition.X);
1551     Объявляет — float Value = HoveredCurve->CurveInfo.CurveToEdit->Eval(Time);
1553     Объявляет — FNumberFormattingOptions FormattingOptions;
1554     Записывает в FormattingOptions.MaximumFractionalDigits значение 2
1555     Записывает в CurveToolTipNameText значение FText::FromName(HoveredCurve->CurveInfo.CurveName)
1556     Записывает в CurveToolTipOutputText значение FText::Format(LOCTEXT("CurveToolTipValueFormat", "{0}: {1}"), OutputAxisName, FText::AsNumber(Value, &FormattingOptions))
1558     Если (ShowTimeInFrames())
1560       Записывает в CurveToolTipInputText значение FText::Format(LOCTEXT("CurveToolTipFrameFormat", "{0}: {1}"), GetInputAxisName(), FText::AsNumber(TimeToFrame(Time)))
1562     Иначе
1564       Записывает в CurveToolTipInputText значение FText::Format(LOCTEXT("CurveToolTipTimeFormat", "{0}: {1}"), GetInputAxisName(), FText::AsNumber(Time, &FormattingOptions))
1567     Если (CurveToolTip.IsValid() == false)
1569       Вызывает SetToolTip( SAssignNew(CurveToolTip, SToolTip) .BorderImage( FCoreStyle::Get().GetBrush( "ToolTip.BrightBackground" ) ) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(STextBlock) .Text(this, &SCurveEditor::GetCurveToolTipNameText) .Font(FCoreStyle::Get().GetFontStyle("ToolTip.LargerFont")) .ColorAndOpacity( FLinearColor::Black) ] + SVerticalBox::Slot() [ SNew(STextBlock) .Text(this, &SCurveEditor::GetCurveToolTipInputText) .Font(FCoreStyle::Get().GetFontStyle("ToolTip.LargerFont")) .ColorAndOpacity(FLinearColor::Black) ] + SVerticalBox::Slot() [ SNew(STextBlock) .Text(this, &SCurveEditor::GetCurveToolTipOutputText) .Font(FCoreStyle::Get().GetFontStyle("ToolTip.LargerFont")) .ColorAndOpacity(FLinearColor::Black) ] ])
1598   Иначе
1600     Вызывает CurveToolTip.Reset()
1601     Вызывает SetToolTip(CurveToolTip)
```

<a id="sym-1132241"></a>

## SCurveEditor::OnMouseWheel

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 1606 · function

```
FReply SCurveEditor::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1606–1614

```
1608 Если (!bRequireFocusToZoom || HasKeyboardFocus())
1610   Вызывает ZoomView(FVector2D(MouseEvent.GetWheelDelta(), MouseEvent.GetWheelDelta()))
1611   Возвращает FReply::Handled()
1613 Возвращает FReply::Unhandled()
```

<a id="sym-1132242"></a>

## SCurveEditor::ZoomView

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 1616 · function

```
void SCurveEditor::ZoomView(FVector2D Delta)
```

AST · строки 1616–1640

```
1618 Объявляет — const FVector2D ZoomDelta = -0.1f * Delta;
1620 Если (bAllowZoomOutput)
1622   Объявляет — const float OutputViewSize = ViewMaxOutput.Get() - ViewMinOutput.Get();
1623   Объявляет — const float OutputChange = OutputViewSize * ZoomDelta.Y;
1625   Объявляет — const float NewMinOutput = (ViewMinOutput.Get() - (OutputChange * 0.5f));
1626   Объявляет — const float NewMaxOutput = (ViewMaxOutput.Get() + (OutputChange * 0.5f));
1628   Вызывает SetOutputMinMax(NewMinOutput, NewMaxOutput)
1632 Объявляет — const float InputViewSize = ViewMaxInput.Get() - ViewMinInput.Get();
1633 Объявляет — const float InputChange = InputViewSize * ZoomDelta.X;
1635 Объявляет — const float NewMinInput = ViewMinInput.Get() - (InputChange * 0.5f);
1636 Объявляет — const float NewMaxInput = ViewMaxInput.Get() + (InputChange * 0.5f);
1638 Вызывает SetInputMinMax(NewMinInput, NewMaxInput)
```

<a id="sym-1132243"></a>

## SCurveEditor::OnKeyDown

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 1642 · function

```
FReply SCurveEditor::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1642–1657

```
1644 Если (InKeyEvent.GetKey() == EKeys::Platform_Delete && SelectedKeys.Num() != 0)
1646   Вызывает DeleteSelectedKeys()
1647   Возвращает FReply::Handled()
1649 Иначе
1651   Если ( Commands->ProcessCommandBindings( InKeyEvent ) )
1653     Возвращает FReply::Handled()
1655   Возвращает FReply::Unhandled()
```

<a id="sym-1132244"></a>

## SCurveEditor::TryStartDrag

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 1659 · function

```
void SCurveEditor::TryStartDrag(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 1659–1805

```
1661 Объявляет — const bool bLeftMouseButton = InMouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton);
1662 Объявляет — const bool bMiddleMouseButton = InMouseEvent.IsMouseButtonDown(EKeys::MiddleMouseButton);
1663 Объявляет — const bool bRightMouseButton = InMouseEvent.IsMouseButtonDown(EKeys::RightMouseButton);
1664 Объявляет — const bool bControlDown = InMouseEvent.IsControlDown();
1665 Объявляет — const bool bShiftDown = InMouseEvent.IsShiftDown();
1666 Объявляет — const bool bAltDown = InMouseEvent.IsAltDown();
1668 Объявляет — FVector2D MousePosition = InMyGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition());
1669 Объявляет — FVector2D DragVector = MousePosition - MouseDownLocation;
1670 Если (DragVector.SizeSquared() >= FMath::Square(DragThreshold))
1672   Если (bShiftDown)
1674     Если (FMath::Abs(MousePosition.X - MouseDownLocation.X) > FMath::Abs(MousePosition.Y - MouseDownLocation.Y))
1676       Записывает в MovementAxisLock значение EMovementAxisLock::AxisLock_Horizontal
1678     Иначе
1680       Записывает в MovementAxisLock значение EMovementAxisLock::AxisLock_Vertical
1684   Если (bLeftMouseButton)
1687     Объявляет — FSelectedCurveKey HitKey = HitTestKeys(InMyGeometry, InMyGeometry.LocalToAbsolute(MouseDownLocation));
1688     Если (HitKey.IsValid())
1690       Вызывает EmptyTangentSelection()
1692       Если (!IsKeySelected(HitKey))
1694         Если (!bControlDown)
1696           Вызывает EmptyKeySelection()
1698         Вызывает AddToKeySelection(HitKey)
1701       Вызывает BeginDragTransaction()
1702       Записывает в DragState значение EDragState::DragKey
1703       Записывает в DraggedKeyHandle значение HitKey.KeyHandle
1704       Вызывает PreDragKeyLocations.Empty()
1705       Перебор — for (auto SelectedKey : SelectedKeys)
1707         Вызывает PreDragKeyLocations.Add(SelectedKey.KeyHandle, FVector2D ( SelectedKey.Curve->GetKeyTime(SelectedKey.KeyHandle), SelectedKey.Curve->GetKeyValue(SelectedKey.KeyHandle) ))
1714     Иначе
1717       Объявляет — FSelectedTangent Tangent = HitTestCubicTangents(InMyGeometry, InMyGeometry.LocalToAbsolute(MouseDownLocation));
1718       Если (Tangent.IsValid())
1720         Вызывает EmptyKeySelection()
1722         Если (!IsTangentSelected(Tangent))
1724           Если (!bControlDown)
1726             Вызывает EmptyTangentSelection()
1728           Вызывает AddToTangentSelection(Tangent)
1731         Вызывает BeginDragTransaction()
1732         Записывает в DragState значение EDragState::DragTangent
1733         Вызывает PreDragTangents.Empty()
1734         Перебор — for (auto SelectedTangent : SelectedTangents)
1736           Объявляет — FRichCurve* Curve = (FRichCurve*)SelectedTangent.Key.Curve;
1737           Объявляет — FKeyHandle KeyHandle = SelectedTangent.Key.KeyHandle;
1739           Объявляет — float ArriveTangent = Curve->GetKey(KeyHandle).ArriveTangent;
1740           Объявляет — float LeaveTangent = Curve->GetKey(KeyHandle).LeaveTangent;
1742           Вызывает PreDragTangents.Add(KeyHandle, FVector2D(ArriveTangent, LeaveTangent))
1745       Иначе
1748         Записывает в DragState значение EDragState::MarqueeSelect
1752   Иначе
1752     Если (bMiddleMouseButton)
1754       Если (bAltDown)
1756         Записывает в DragState значение EDragState::Pan
1758       Иначе
1758         Если (SelectedTangents.Num())
1760           Вызывает BeginDragTransaction()
1761           Записывает в DragState значение EDragState::DragTangent
1762           Вызывает PreDragTangents.Empty()
1763           Перебор — for (auto SelectedTangent : SelectedTangents)
1765             Объявляет — FRichCurve* Curve = (FRichCurve*)SelectedTangent.Key.Curve;
1766             Объявляет — FKeyHandle KeyHandle = SelectedTangent.Key.KeyHandle;
1768             Объявляет — float ArriveTangent = Curve->GetKey(KeyHandle).ArriveTangent;
1769             Объявляет — float LeaveTangent = Curve->GetKey(KeyHandle).LeaveTangent;
1771             Вызывает PreDragTangents.Add(KeyHandle, FVector2D(ArriveTangent, LeaveTangent))
1774         Иначе
1774           Если (SelectedKeys.Num())
1776             Вызывает BeginDragTransaction()
1777             Записывает в DragState значение EDragState::FreeDrag
1778             Вызывает PreDragKeyLocations.Empty()
1779             Перебор — for (auto selectedKey : SelectedKeys)
1781               Вызывает PreDragKeyLocations.Add(selectedKey.KeyHandle, FVector2D ( selectedKey.Curve->GetKeyTime(selectedKey.KeyHandle), selectedKey.Curve->GetKeyValue(selectedKey.KeyHandle) ))
1789     Иначе
1789       Если (bRightMouseButton)
1791         Если (bAltDown)
1793           Записывает в DragState значение EDragState::Zoom
1795         Иначе
1797           Записывает в DragState значение EDragState::Pan
1800       Иначе
1802         Записывает в DragState значение EDragState::None
```

<a id="sym-1132245"></a>

## CalcTangentDir

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 1808 · function

```
FVector2D CalcTangentDir(float Tangent)
```

AST · строки 1808–1812

```
1810 Объявляет — const float Angle = FMath::Atan(Tangent);
1811 Возвращает FVector2D( FMath::Cos(Angle), -FMath::Sin(Angle) )
```

<a id="sym-1132246"></a>

## CalcTangent

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 1815 · function

```
float CalcTangent(const FVector2D & HandleDelta)
```

AST · строки 1815–1820

```
1819 Возвращает HandleDelta.Y / FMath::Max<double>(HandleDelta.X, KINDA_SMALL_NUMBER)
```

<a id="sym-1132247"></a>

## SCurveEditor::ProcessDrag

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 1822 · function

```
void SCurveEditor::ProcessDrag(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 1822–1894

```
1824 Объявляет — FTrackScaleInfo ScaleInfo(ViewMinInput.Get(), ViewMaxInput.Get(), ViewMinOutput.Get(), ViewMaxOutput.Get(), InMyGeometry.GetLocalSize());
1825 Объявляет — FVector2D ScreenDelta = InMouseEvent.GetCursorDelta();
1827 Объявляет — FVector2D InputDelta;
1828 Записывает в InputDelta.X значение ScreenDelta.X / ScaleInfo.PixelsPerInput
1829 Записывает в InputDelta.Y значение -ScreenDelta.Y / ScaleInfo.PixelsPerOutput
1831 Если (DragState == EDragState::DragKey)
1833   Объявляет — FVector2D MousePosition = InMyGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition());
1834   Объявляет — FVector2D NewLocation = FVector2D(ScaleInfo.LocalXToInput(MousePosition.X), ScaleInfo.LocalYToOutput(MousePosition.Y));
1835   Объявляет — FVector2D SnappedNewLocation = SnapLocation(NewLocation);
1836   Объявляет — FVector2D Delta = SnappedNewLocation - PreDragKeyLocations[DraggedKeyHandle];
1838   Вызывает MoveSelectedKeys(Delta)
1840 Иначе
1840   Если (DragState == EDragState::FreeDrag)
1842     Объявляет — FVector2D MousePosition = InMyGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition());
1843     Объявляет — FVector2D NewLocation = FVector2D(ScaleInfo.LocalXToInput(MousePosition.X), ScaleInfo.LocalYToOutput(MousePosition.Y));
1844     Объявляет — FVector2D Delta = NewLocation - FVector2D(ScaleInfo.LocalXToInput(MouseDownLocation.X), ScaleInfo.LocalYToOutput(MouseDownLocation.Y));
1846     Вызывает MoveSelectedKeys(Delta)
1848   Иначе
1848     Если (DragState == EDragState::DragTangent)
1850       Объявляет — FVector2D MousePositionScreen = InMyGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition());
1851       Объявляет — FVector2D MouseDownPositionScreen = MouseDownLocation;
1852       Вызывает MoveTangents(ScaleInfo, MousePositionScreen - MouseDownPositionScreen)
1854     Иначе
1854       Если (DragState == EDragState::Pan)
1856         Если (MovementAxisLock == EMovementAxisLock::AxisLock_Horizontal)
1858           Записывает в InputDelta.Y значение 0
1860         Иначе
1860           Если (MovementAxisLock == EMovementAxisLock::AxisLock_Vertical)
1862             Записывает в InputDelta.X значение 0
1866         Объявляет — const float NewMinOutput = (ViewMinOutput.Get() - InputDelta.Y);
1867         Объявляет — const float NewMaxOutput = (ViewMaxOutput.Get() - InputDelta.Y);
1869         Вызывает SetOutputMinMax(NewMinOutput, NewMaxOutput)
1872         Объявляет — float NewMinInput = ViewMinInput.Get() - InputDelta.X;
1873         Объявляет — float NewMaxInput = ViewMaxInput.Get() - InputDelta.X;
1874         Вызывает ClampViewRangeToDataIfBound(NewMinInput, NewMaxInput, DataMinInput, DataMaxInput, ScaleInfo.ViewInputRange)
1876         Вызывает SetInputMinMax(NewMinInput, NewMaxInput)
1878       Иначе
1878         Если (DragState == EDragState::Zoom)
1880           Объявляет — FVector2D Delta = FVector2D(ScreenDelta.X * 0.05f, ScreenDelta.X * 0.05f);
1882           Если (MovementAxisLock == EMovementAxisLock::AxisLock_Horizontal)
1884             Записывает в Delta.Y значение 0
1886           Иначе
1886             Если (MovementAxisLock == EMovementAxisLock::AxisLock_Vertical)
1888               Записывает в Delta.X значение 0
1889               Записывает в Delta.Y значение -ScreenDelta.Y * 0.1f
1892           Вызывает ZoomView(Delta)
```

<a id="sym-1132248"></a>

## SCurveEditor::EndDrag

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 1896 · function

```
void SCurveEditor::EndDrag(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 1896–1964

```
1898 Объявляет — const bool bControlDown = InMouseEvent.IsControlDown();
1899 Объявляет — const bool bShiftDown = InMouseEvent.IsShiftDown();
1901 Если (DragState == EDragState::DragKey || DragState == EDragState::FreeDrag || DragState == EDragState::DragTangent)
1903   Вызывает EndDragTransaction()
1905 Иначе
1905   Если (DragState == EDragState::MarqueeSelect)
1907     Объявляет — FVector2D MarqueTopLeft ( FMath::Min(MouseDownLocation.X, MouseMoveLocation.X), FMath::Min(MouseDownLocation.Y, MouseMoveLocation.Y) );
1913     Объявляет — FVector2D MarqueBottomRight ( FMath::Max(MouseDownLocation.X, MouseMoveLocation.X), FMath::Max(MouseDownLocation.Y, MouseMoveLocation.Y) );
1919     Объявляет — TArray<FSelectedTangent> SelectedCurveTangents = GetEditableTangentsWithinMarquee(InMyGeometry, MarqueTopLeft, MarqueBottomRight);
1921     Объявляет — TArray<FSelectedCurveKey> SelectedCurveKeys = GetEditableKeysWithinMarquee(InMyGeometry, MarqueTopLeft, MarqueBottomRight);
1923     Если (!bControlDown && !bShiftDown)
1925       Вызывает EmptyAllSelection()
1928     Если (SelectedCurveKeys.Num())
1930       Вызывает EmptyTangentSelection()
1932       Перебор — for (auto SelectedCurveKey : SelectedCurveKeys)
1934         Если (IsKeySelected(SelectedCurveKey))
1936           Вызывает RemoveFromKeySelection(SelectedCurveKey)
1938         Иначе
1940           Вызывает AddToKeySelection(SelectedCurveKey)
1945     Если (!SelectedCurveKeys.Num())
1947       Вызывает EmptyKeySelection()
1949       Перебор — for (auto SelectedCurveTangent : SelectedCurveTangents)
1951         Если (IsTangentSelected(SelectedCurveTangent))
1953           Вызывает RemoveFromTangentSelection(SelectedCurveTangent)
1955         Иначе
1957           Вызывает AddToTangentSelection(SelectedCurveTangent)
1962 Записывает в DragState значение EDragState::None
1963 Записывает в MovementAxisLock значение EMovementAxisLock::None
```

<a id="sym-1132249"></a>

## SCurveEditor::ProcessClick

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 1966 · function

```
void SCurveEditor::ProcessClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 1966–2085

```
1968 Объявляет — const bool bLeftMouseButton = InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton;
1969 Объявляет — const bool bRightMouseButton = InMouseEvent.GetEffectingButton() == EKeys::RightMouseButton;
1970 Объявляет — const bool bControlDown = InMouseEvent.IsControlDown();
1971 Объявляет — const bool bShiftDown = InMouseEvent.IsShiftDown();
1973 Объявляет — FSelectedCurveKey HitKey = HitTestKeys(InMyGeometry, InMouseEvent.GetScreenSpacePosition());
1974 Объявляет — FSelectedTangent HitTangent = HitTestCubicTangents(InMyGeometry, InMouseEvent.GetScreenSpacePosition());
1976 Если (bLeftMouseButton)
1979   Если (HitKey.IsValid())
1981     Вызывает EmptyTangentSelection()
1983     Если (!IsKeySelected(HitKey))
1985       Если (!bControlDown && !bShiftDown)
1987         Вызывает EmptyAllSelection()
1989       Вызывает AddToKeySelection(HitKey)
1991     Иначе
1991       Если (bControlDown)
1993         Вызывает RemoveFromKeySelection(HitKey)
1996   Иначе
1996     Если (HitTangent.IsValid())
1998       Вызывает EmptyKeySelection()
2000       Если (!IsTangentSelected(HitTangent))
2002         Если (!bControlDown && !bShiftDown)
2004           Вызывает EmptyAllSelection()
2006         Вызывает AddToTangentSelection(HitTangent)
2008       Иначе
2008         Если (bControlDown)
2010           Вызывает RemoveFromTangentSelection(HitTangent)
2013     Иначе
2016       Если (bShiftDown && IsEditingEnabled())
2018         Объявляет — TSharedPtr<TArray<TSharedPtr<FCurveViewModel>>> CurvesToAddKeysTo = MakeShareable(new TArray<TSharedPtr<FCurveViewModel>>());
2019         Объявляет — TSharedPtr<FCurveViewModel> HoveredCurve = HitTestCurves(InMyGeometry, InMouseEvent);
2020         Объявляет — bool bAddKeysInline;
2022         Если (HoveredCurve.IsValid() && !HoveredCurve->bIsLocked && HoveredCurve->bIsVisible)
2024           Вызывает CurvesToAddKeysTo->Add(HoveredCurve)
2025           Записывает в bAddKeysInline значение true
2027         Иначе
2030           Перебор — for (auto CurveViewModel : CurveViewModels)
2032             Если (!CurveViewModel->bIsLocked)
2034               Вызывает CurvesToAddKeysTo->Add(CurveViewModel)
2042           Записывает в bAddKeysInline значение (IsLinearColorCurve() && !bAreCurvesVisible.Get()) || ((!bControlDown) && (CurvesToAddKeysTo->Num() != 1))
2044         Вызывает AddNewKey(InMyGeometry, InMouseEvent.GetScreenSpacePosition(), CurvesToAddKeysTo, bAddKeysInline)
2046       Иначе
2049         Вызывает EmptyAllSelection()
2053 Иначе
2053   Если (bRightMouseButton)
2056     Если (HitKey.IsValid())
2059       Вызывает EmptyTangentSelection()
2061       Если (!IsKeySelected(HitKey))
2063         Вызывает EmptyAllSelection()
2064         Вызывает AddToKeySelection(HitKey)
2066       Вызывает PushKeyMenu(InMyGeometry, InMouseEvent)
2068     Иначе
2068       Если (HitTangent.IsValid())
2071         Вызывает EmptyKeySelection()
2073         Если (!IsTangentSelected(HitTangent))
2075           Вызывает EmptyAllSelection()
2076           Вызывает AddToTangentSelection(HitTangent)
2078         Вызывает PushKeyMenu(InMyGeometry, InMouseEvent)
2080       Иначе
2082         Вызывает CreateContextMenu(InMyGeometry, InMouseEvent)
```

<a id="sym-1132250"></a>

## SCurveEditor::OnGetTime

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2087 · function

```
TOptional<float> SCurveEditor::OnGetTime() const
```

AST · строки 2087–2107

```
2089 Объявляет — TOptional<float> Time;
2092 Если (SelectedKeys.Num() > 0)
2094   Записывает в Time значение GetKeyTime(SelectedKeys[0])
2095   Цикл — for (int32 i = 1; i < SelectedKeys.Num(); i++)
2097     Объявляет — TOptional<float> NewTime = GetKeyTime(SelectedKeys[i]);
2098     Объявляет — bool bAreEqual = ((!Time.IsSet() && !NewTime.IsSet()) || (Time.IsSet() && NewTime.IsSet() && Time.GetValue() == NewTime.GetValue()));
2099     Если (!bAreEqual)
2101       Возвращает TOptional<float>()
2106 Возвращает Time
```

<a id="sym-1132251"></a>

## SCurveEditor::OnTimeComitted

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2109 · function

```
void SCurveEditor::OnTimeComitted(float NewTime,ETextCommit::Type CommitType)
```

AST · строки 2109–2121

```
2112 Если ( !bIsUsingSlider && ((CommitType == ETextCommit::OnEnter) || ( CommitType == ETextCommit::OnUserMovedFocus )) )
2114   Перебор — for(FSelectedCurveKey Key : SelectedKeys)
2116     Вызывает UpdateCurveTimeSingleKey(Key, NewTime)
2119   Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1132252"></a>

## SCurveEditor::OnTimeChanged

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2123 · function

```
void SCurveEditor::OnTimeChanged(float NewTime)
```

AST · строки 2123–2132

```
2125 Если ( bIsUsingSlider )
2127   Перебор — for (FSelectedCurveKey Key : SelectedKeys)
2129     Вызывает UpdateCurveTimeSingleKey(Key, NewTime)
```

<a id="sym-1132253"></a>

## SCurveEditor::OnGetTimeInFrames

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2134 · function

```
TOptional<int32> SCurveEditor::OnGetTimeInFrames() const
```

AST · строки 2134–2159

```
2136 Объявляет — TOptional<float> Time;
2139 Если (SelectedKeys.Num() > 0)
2141   Записывает в Time значение GetKeyTime(SelectedKeys[0])
2142   Цикл — for (int32 i = 1; i < SelectedKeys.Num(); i++)
2144     Объявляет — TOptional<float> NewTime = GetKeyTime(SelectedKeys[i]);
2145     Объявляет — bool bAreEqual = ((!Time.IsSet() && !NewTime.IsSet()) || (Time.IsSet() && NewTime.IsSet() && Time.GetValue() == NewTime.GetValue()));
2146     Если (!bAreEqual)
2148       Возвращает TOptional<int32>()
2153 Если (Time.IsSet())
2155   Возвращает TOptional<int32>(TimeToFrame(Time.GetValue()))
2158 Возвращает TOptional<int32>()
```

<a id="sym-1132254"></a>

## SCurveEditor::OnTimeInFramesComitted

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2161 · function

```
void SCurveEditor::OnTimeInFramesComitted(int32 NewFrame,ETextCommit::Type CommitType)
```

AST · строки 2161–2173

```
2164 Если ( !bIsUsingSlider && ((CommitType == ETextCommit::OnEnter) || ( CommitType == ETextCommit::OnUserMovedFocus )) )
2166   Перебор — for (FSelectedCurveKey Key : SelectedKeys)
2168     Вызывает UpdateCurveTimeSingleKey(Key, NewFrame)
2171   Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1132255"></a>

## SCurveEditor::OnTimeInFramesChanged

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2175 · function

```
void SCurveEditor::OnTimeInFramesChanged(int32 NewFrame)
```

AST · строки 2175–2184

```
2177 Если ( bIsUsingSlider )
2179   Перебор — for (FSelectedCurveKey Key : SelectedKeys)
2181     Вызывает UpdateCurveTimeSingleKey(Key, NewFrame)
```

<a id="sym-1132256"></a>

## SCurveEditor::UpdateCurveTimeSingleKey

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2186 · function

```
void SCurveEditor::UpdateCurveTimeSingleKey(FSelectedCurveKey Key,float NewTime,bool bSetFromFrame)
```

AST · строки 2186–2207

```
2189 Если (IsValidCurve(Key.Curve))
2191   Если (!Key.Curve->KeyExistsAtTime(NewTime))
2193     Объявляет — FText TransactionText = bSetFromFrame ? LOCTEXT("CurveEditor_NewFrame", "New Frame Entered") : LOCTEXT("CurveEditor_NewTime", "New Time Entered");
2194     Объявляет — const FScopedTransaction Transaction(TransactionText);
2195     Вызывает CurveOwner->ModifyOwner()
2196     Вызывает Key.Curve->SetKeyTime(Key.KeyHandle, NewTime)
2197     Объявляет — TArray<FRichCurveEditInfo> ChangedCurveEditInfos;
2198     Вызывает ChangedCurveEditInfos.Add(GetViewModelForCurve(Key.Curve)->CurveInfo)
2199     Вызывает CurveOwner->OnCurveChanged(ChangedCurveEditInfos)
2202   Иначе
2202     Если (Key.Curve->FindKey(NewTime) != Key.KeyHandle)
2204       Вызывает LogAndToastCurveTimeWarning(Key.Curve)
```

<a id="sym-1132257"></a>

## SCurveEditor::UpdateCurveTimeSingleKey

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2209 · function

```
void SCurveEditor::UpdateCurveTimeSingleKey(FSelectedCurveKey Key,int32 NewFrame)
```

AST · строки 2209–2212

```
2211 Вызывает UpdateCurveTimeSingleKey(Key, FrameToTime(NewFrame), true)
```

<a id="sym-1132258"></a>

## SCurveEditor::LogAndToastCurveTimeWarning

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2214 · function

```
void SCurveEditor::LogAndToastCurveTimeWarning(FRealCurve * Curve)
```

AST · строки 2214–2222

```
2216 Объявляет — FText Error = FText::Format(LOCTEXT("KeyTimeCollision","A key on {0} could not be moved because there was already a key at that time."), FText::FromName(GetViewModelForCurve(Curve)->CurveInfo.CurveName));
2217 Объявляет — FNotificationInfo Info(Error);
2218 Записывает в Info.ExpireDuration значение 5.0f
2219 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
2221 Вызывает UE_LOGF(LogCurveEditor, Warning, "%ls", *Error.ToString())
```

<a id="sym-1132259"></a>

## SCurveEditor::OnGetValue

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2224 · function

```
TOptional<float> SCurveEditor::OnGetValue() const
```

AST · строки 2224–2244

```
2226 Объявляет — TOptional<float> Value;
2229 Если ( SelectedKeys.Num() > 0 )
2231   Записывает в Value значение GetKeyValue(SelectedKeys[0])
2232   Цикл — for ( int32 i=1; i < SelectedKeys.Num(); i++ )
2234     Объявляет — TOptional<float> NewValue = GetKeyValue(SelectedKeys[i]);
2235     Объявляет — bool bAreEqual = ( ( !Value.IsSet() && !NewValue.IsSet() ) || ( Value.IsSet() && NewValue.IsSet() && Value.GetValue() == NewValue.GetValue() ) );
2236     Если ( !bAreEqual )
2238       Возвращает TOptional<float>()
2243 Возвращает Value
```

<a id="sym-1132260"></a>

## SCurveEditor::OnValueComitted

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2246 · function

```
void SCurveEditor::OnValueComitted(float NewValue,ETextCommit::Type CommitType)
```

AST · строки 2246–2279

```
2249 Если ( !bIsUsingSlider && ((CommitType == ETextCommit::OnEnter) || ( CommitType == ETextCommit::OnUserMovedFocus )) )
2251   Объявляет — const FScopedTransaction Transaction( LOCTEXT( "CurveEditor_NewValue", "New Value Entered" ) );
2252   Вызывает CurveOwner->ModifyOwner()
2253   Объявляет — TSet<FRealCurve*> ChangedCurves;
2256   Цикл — for ( int32 i=0; i < SelectedKeys.Num(); i++ )
2258     Объявляет — auto Key = SelectedKeys[i];
2259     Если ( IsValidCurve(Key.Curve) )
2262       Вызывает Key.Curve->SetKeyValue(Key.KeyHandle, NewValue)
2263       Вызывает ChangedCurves.Add(Key.Curve)
2267   Объявляет — TArray<FRichCurveEditInfo> ChangedCurveEditInfos;
2268   Перебор — for (auto CurveViewModel : CurveViewModels)
2270     Если (ChangedCurves.Contains(CurveViewModel->CurveInfo.CurveToEdit))
2272       Вызывает ChangedCurveEditInfos.Add(CurveViewModel->CurveInfo)
2275   Вызывает CurveOwner->OnCurveChanged(ChangedCurveEditInfos)
2277   Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1132261"></a>

## SCurveEditor::OnValueChanged

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2281 · function

```
void SCurveEditor::OnValueChanged(float NewValue)
```

AST · строки 2281–2312

```
2283 Если ( bIsUsingSlider )
2285   Объявляет — const FScopedTransaction Transaction(LOCTEXT("CurveEditor_NewValue", "New Value Entered"));
2286   Объявляет — TSet<FRealCurve*> ChangedCurves;
2289   Цикл — for ( int32 i=0; i < SelectedKeys.Num(); i++ )
2291     Объявляет — auto Key = SelectedKeys[i];
2292     Если ( IsValidCurve(Key.Curve) )
2294       Вызывает CurveOwner->ModifyOwner()
2297       Вызывает Key.Curve->SetKeyValue(Key.KeyHandle, NewValue)
2298       Вызывает ChangedCurves.Add(Key.Curve)
2302   Объявляет — TArray<FRichCurveEditInfo> ChangedCurveEditInfos;
2303   Перебор — for (auto CurveViewModel : CurveViewModels)
2305     Если (ChangedCurves.Contains(CurveViewModel->CurveInfo.CurveToEdit))
2307       Вызывает ChangedCurveEditInfos.Add(CurveViewModel->CurveInfo)
2310   Вызывает CurveOwner->OnCurveChanged(ChangedCurveEditInfos)
```

<a id="sym-1132262"></a>

## SCurveEditor::OnBeginSliderMovement

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2314 · function

```
void SCurveEditor::OnBeginSliderMovement(FText TransactionName)
```

AST · строки 2314–2319

```
2316 Записывает в bIsUsingSlider значение true
2318 Вызывает GEditor->BeginTransaction(TransactionName)
```

<a id="sym-1132263"></a>

## SCurveEditor::OnEndSliderMovement

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2321 · function

```
void SCurveEditor::OnEndSliderMovement(float NewValue)
```

AST · строки 2321–2326

```
2323 Записывает в bIsUsingSlider значение false
2325 Вызывает GEditor->EndTransaction()
```

<a id="sym-1132264"></a>

## SCurveEditor::OnEndSliderMovement

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2328 · function

```
void SCurveEditor::OnEndSliderMovement(int32 NewValue)
```

AST · строки 2328–2333

```
2330 Записывает в bIsUsingSlider значение false
2332 Вызывает GEditor->EndTransaction()
```

<a id="sym-1132265"></a>

## SCurveEditor::HitTestKeys

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2336 · function

```
SCurveEditor::FSelectedCurveKey SCurveEditor::HitTestKeys(const FGeometry & InMyGeometry,const FVector2D & HitScreenPosition)
```

AST · строки 2336–2374

```
2338 Объявляет — FSelectedCurveKey SelectedKey(NULL,FKeyHandle::Invalid());
2340 Если ( AreCurvesVisible() )
2342   Объявляет — bool bAnyCurveViewModelsSelected = AnyCurveViewModelsSelected();
2344   Объявляет — FTrackScaleInfo ScaleInfo(ViewMinInput.Get(), ViewMaxInput.Get(), ViewMinOutput.Get(), ViewMaxOutput.Get(), InMyGeometry.GetLocalSize());
2346   Объявляет — const FVector2D HitPosition = InMyGeometry.AbsoluteToLocal( HitScreenPosition );
2348   Перебор — for(auto CurveViewModel : CurveViewModels)
2350     Если (IsCurveSelectable(CurveViewModel))
2352       Объявляет — FRealCurve* Curve = CurveViewModel->CurveInfo.CurveToEdit;
2353       Если (Curve != NULL)
2355         Цикл — for (auto It(Curve->GetKeyHandleIterator()); It; ++It)
2357           Объявляет — float KeyScreenX = ScaleInfo.InputToLocalX(Curve->GetKeyTime(*It));
2358           Объявляет — float KeyScreenY = ScaleInfo.OutputToLocalY(Curve->GetKeyValue(*It));
2360           Если ( HitPosition.X > (KeyScreenX - (0.5f * CONST_KeySize.X)) && HitPosition.X < (KeyScreenX + (0.5f * CONST_KeySize.X)) && HitPosition.Y > (KeyScreenY - (0.5f * CONST_KeySize.Y)) && HitPosition.Y < (KeyScreenY + (0.5f * CONST_KeySize.Y)) )
2365             Возвращает FSelectedCurveKey(Curve, *It)
2373 Возвращает SelectedKey
```

<a id="sym-1132266"></a>

## SCurveEditor::MoveSelectedKeys

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2376 · function

```
void SCurveEditor::MoveSelectedKeys(FVector2D Delta)
```

AST · строки 2376–2438

```
2378 Объявляет — TArray<FRichCurveEditInfo> ChangedCurveEditInfos;
2380 Объявляет — const FScopedTransaction Transaction( LOCTEXT("CurveEditor_MoveKeys", "Move Keys") );
2381 Вызывает CurveOwner->ModifyOwnerChange()
2384 Объявляет — TSet<FRealCurve*> UniqueCurves;
2389 Объявляет — FVector2D TotalMoveDistance = Delta;
2391 Цикл — for (int32 i = 0; i < SelectedKeys.Num(); i++)
2393   Объявляет — FSelectedCurveKey OldKey = SelectedKeys[i];
2395   Если (!IsValidCurve(OldKey.Curve))
2397     Переходит к следующей итерации — continue;
2400   Объявляет — FKeyHandle OldKeyHandle = OldKey.KeyHandle;
2401   Объявляет — FRealCurve* Curve = OldKey.Curve;
2403   Объявляет — FVector2D PreDragLocation = PreDragKeyLocations[OldKeyHandle];
2404   Объявляет — FVector2D NewLocation = PreDragLocation + TotalMoveDistance;
2407   Если (MovementAxisLock != EMovementAxisLock::AxisLock_Horizontal)
2409     Вызывает Curve->SetKeyValue(OldKeyHandle, NewLocation.Y, false)
2413   Если (MovementAxisLock != EMovementAxisLock::AxisLock_Vertical)
2415     Вызывает Curve->SetKeyTime(OldKeyHandle, NewLocation.X)
2416     Записывает в SelectedKeys[i] значение FSelectedCurveKey(Curve, OldKeyHandle)
2417     Вызывает PreDragKeyLocations.Remove(OldKeyHandle)
2418     Вызывает PreDragKeyLocations.Add(OldKeyHandle, PreDragLocation)
2421   Вызывает UniqueCurves.Add(Curve)
2422   Вызывает ChangedCurveEditInfos.Add(GetViewModelForCurve(Curve)->CurveInfo)
2425 Если (CurveOwner->HasRichCurves())
2428   Цикл — for(TSet<FRealCurve*>::TIterator SetIt(UniqueCurves);SetIt;++SetIt)
2430     Вызывает ((FRichCurve*)(*SetIt))->AutoSetTangents()
2434 Если (ChangedCurveEditInfos.Num())
2436   Вызывает CurveOwner->OnCurveChanged(ChangedCurveEditInfos)
```

<a id="sym-1132267"></a>

## SCurveEditor::GetKeyValue

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2440 · function

```
TOptional<float> SCurveEditor::GetKeyValue(FSelectedCurveKey Key) const
```

AST · строки 2440–2448

```
2442 Если (IsValidCurve(Key.Curve))
2444   Возвращает Key.Curve->GetKeyValue(Key.KeyHandle)
2447 Возвращает TOptional<float>()
```

<a id="sym-1132268"></a>

## SCurveEditor::GetKeyTime

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2450 · function

```
TOptional<float> SCurveEditor::GetKeyTime(FSelectedCurveKey Key) const
```

AST · строки 2450–2458

```
2452 Если ( IsValidCurve(Key.Curve) )
2454   Возвращает Key.Curve->GetKeyTime(Key.KeyHandle)
2457 Возвращает TOptional<float>()
```

<a id="sym-1132269"></a>

## SCurveEditor::EmptyKeySelection

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2460 · function

```
void SCurveEditor::EmptyKeySelection()
```

Передаёт управление SelectedKeys.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2460–2463

```
2462 Вызывает SelectedKeys.Empty()
```

<a id="sym-1132270"></a>

## SCurveEditor::AddToKeySelection

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2465 · function

```
void SCurveEditor::AddToKeySelection(FSelectedCurveKey Key)
```

Передаёт управление SelectedKeys.AddUnique с аргументами Key. Сам вызов записан как отдельная инструкция.

AST · строки 2465–2468

```
2467 Вызывает SelectedKeys.AddUnique(Key)
```

<a id="sym-1132271"></a>

## SCurveEditor::RemoveFromKeySelection

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2470 · function

```
void SCurveEditor::RemoveFromKeySelection(FSelectedCurveKey Key)
```

Передаёт управление SelectedKeys.Remove с аргументами Key. Сам вызов записан как отдельная инструкция.

AST · строки 2470–2473

```
2472 Вызывает SelectedKeys.Remove(Key)
```

<a id="sym-1132272"></a>

## SCurveEditor::IsKeySelected

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2475 · function

```
bool SCurveEditor::IsKeySelected(FSelectedCurveKey Key) const
```

Возвращает результат SelectedKeys.Contains с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2475–2478

```
2477 Возвращает SelectedKeys.Contains(Key)
```

<a id="sym-1132273"></a>

## SCurveEditor::AreKeysSelected

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2480 · function

```
bool SCurveEditor::AreKeysSelected() const
```

AST · строки 2480–2483

```
2482 Возвращает SelectedKeys.Num() > 0
```

<a id="sym-1132274"></a>

## SCurveEditor::EmptyTangentSelection

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2485 · function

```
void SCurveEditor::EmptyTangentSelection()
```

Передаёт управление SelectedTangents.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2485–2488

```
2487 Вызывает SelectedTangents.Empty()
```

<a id="sym-1132275"></a>

## SCurveEditor::AddToTangentSelection

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2490 · function

```
void SCurveEditor::AddToTangentSelection(FSelectedTangent Tangent)
```

Передаёт управление SelectedTangents.Add с аргументами Tangent. Сам вызов записан как отдельная инструкция.

AST · строки 2490–2493

```
2492 Вызывает SelectedTangents.Add(Tangent)
```

<a id="sym-1132276"></a>

## SCurveEditor::RemoveFromTangentSelection

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2495 · function

```
void SCurveEditor::RemoveFromTangentSelection(FSelectedTangent Tangent)
```

Передаёт управление SelectedTangents.Remove с аргументами Tangent. Сам вызов записан как отдельная инструкция.

AST · строки 2495–2498

```
2497 Вызывает SelectedTangents.Remove(Tangent)
```

<a id="sym-1132277"></a>

## SCurveEditor::IsTangentSelected

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2500 · function

```
bool SCurveEditor::IsTangentSelected(FSelectedTangent Tangent) const
```

Возвращает результат SelectedTangents.Contains с аргументами Tangent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2500–2503

```
2502 Возвращает SelectedTangents.Contains(Tangent)
```

<a id="sym-1132278"></a>

## SCurveEditor::AreTangentsSelected

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2505 · function

```
bool SCurveEditor::AreTangentsSelected() const
```

AST · строки 2505–2508

```
2507 Возвращает SelectedTangents.Num() > 0
```

<a id="sym-1132279"></a>

## SCurveEditor::IsTangentVisible

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2510 · function

```
bool SCurveEditor::IsTangentVisible(FRichCurve * Curve,FKeyHandle KeyHandle,bool & bIsTangentSelected,bool & bIsArrivalSelected,bool & bIsLeaveSelected) const
```

AST · строки 2510–2530

```
2512 Записывает в bIsTangentSelected значение false
2513 Записывает в bIsArrivalSelected значение false
2514 Записывает в bIsLeaveSelected значение false
2516 Объявляет — bool IsSelected = IsKeySelected(FSelectedCurveKey(Curve,KeyHandle));
2517 Перебор — for (auto SelectedTangent : SelectedTangents)
2519   Если (SelectedTangent.Key.KeyHandle == KeyHandle)
2521     Если (SelectedTangent.bIsArrival)
2522       Записывает в bIsArrivalSelected значение true
2523     Иначе
2524       Записывает в bIsLeaveSelected значение true
2525     Записывает в bIsTangentSelected значение true
2529 Возвращает (IsSelected || bIsTangentSelected || Settings->GetTangentVisibility() == ECurveEditorTangentVisibility::AllTangents) && Settings->GetTangentVisibility() != ECurveEditorTangentVisibility::NoTangents
```

<a id="sym-1132280"></a>

## SCurveEditor::EmptyAllSelection

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2532 · function

```
void SCurveEditor::EmptyAllSelection()
```

AST · строки 2532–2536

```
2534 Вызывает EmptyKeySelection()
2535 Вызывает EmptyTangentSelection()
```

<a id="sym-1132281"></a>

## SCurveEditor::ValidateSelection

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2538 · function

```
void SCurveEditor::ValidateSelection()
```

AST · строки 2538–2568

```
2541 Если (!CurveOwner)
2543   Вызывает EmptyAllSelection()
2544   Завершает вызов без значения
2548 Цикл — for(int32 i = 0;i<SelectedKeys.Num();++i)
2550   Объявляет — auto Key = SelectedKeys[i];
2551   Если (!IsValidCurve(Key.Curve) || !Key.IsValid())
2553     Вызывает SelectedKeys.RemoveAt(i)
2554     Операция — i--
2559 Цикл — for (int32 i = 0;i<SelectedTangents.Num();++i)
2561   Объявляет — auto Tangent = SelectedTangents[i];
2562   Если (!IsValidCurve(Tangent.Key.Curve) || !Tangent.Key.IsValid())
2564     Вызывает SelectedTangents.RemoveAt(i)
2565     Операция — i--
```

<a id="sym-1132282"></a>

## SCurveEditor::GetAutoFrame

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2570 · function

```
bool SCurveEditor::GetAutoFrame() const
```

AST · строки 2570–2573

```
2572 Возвращает Settings->GetAutoFrameCurveEditor() && GetAllowAutoFrame()
```

<a id="sym-1132283"></a>

## SCurveEditor::GetCurvesToFit

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2575 · function

```
TArray<FRealCurve * > SCurveEditor::GetCurvesToFit() const
```

AST · строки 2575–2588

```
2577 Объявляет — TArray<FRealCurve*> FitCurves;
2579 Перебор — for(const TSharedPtr<FCurveViewModel>& CurveViewModel : CurveViewModels)
2581   Если (CurveViewModel->bIsVisible && CurveViewModel->CurveInfo.CurveToEdit != nullptr)
2583     Вызывает FitCurves.Add(CurveViewModel->CurveInfo.CurveToEdit)
2587 Возвращает FitCurves
```

<a id="sym-1132284"></a>

## SCurveEditor::ZoomToFitHorizontal

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2591 · function

```
void SCurveEditor::ZoomToFitHorizontal(const bool bZoomToFitAll)
```

AST · строки 2591–2662

```
2593 Объявляет — TArray<FRealCurve*> CurvesToFit = GetCurvesToFit();
2595 Если (CurveViewModels.Num() > 0)
2597   Объявляет — float InMin = FLT_MAX;
2598   Объявляет — float InMax = -FLT_MAX;
2599   Объявляет — int32 TotalKeys = 0;
2601   Если (SelectedKeys.Num() && !bZoomToFitAll)
2603     Перебор — for (auto SelectedKey : SelectedKeys)
2605       Операция — TotalKeys++
2606       Объявляет — float KeyTime = SelectedKey.Curve->GetKeyTime(SelectedKey.KeyHandle);
2607       Записывает в InMin значение FMath::Min(KeyTime, InMin)
2608       Записывает в InMax значение FMath::Max(KeyTime, InMax)
2610       Объявляет — FKeyHandle NextKeyHandle = SelectedKey.Curve->GetNextKey(SelectedKey.KeyHandle);
2611       Если (SelectedKey.Curve->IsKeyHandleValid(NextKeyHandle))
2613         Объявляет — float NextKeyTime = SelectedKey.Curve->GetKeyTime(NextKeyHandle);
2614         Записывает в InMin значение FMath::Min(NextKeyTime, InMin)
2615         Записывает в InMax значение FMath::Max(NextKeyTime, InMax)
2618       Объявляет — FKeyHandle PreviousKeyHandle = SelectedKey.Curve->GetPreviousKey(SelectedKey.KeyHandle);
2619       Если (SelectedKey.Curve->IsKeyHandleValid(PreviousKeyHandle))
2621         Объявляет — float PreviousKeyTime = SelectedKey.Curve->GetKeyTime(PreviousKeyHandle);
2622         Записывает в InMin значение FMath::Min(PreviousKeyTime, InMin)
2623         Записывает в InMax значение FMath::Max(PreviousKeyTime, InMax)
2627   Иначе
2629     Перебор — for (FRealCurve* Curve : CurvesToFit)
2631       Объявляет — float MinTime, MaxTime;
2632       Вызывает Curve->GetTimeRange(MinTime, MaxTime)
2633       Записывает в InMin значение FMath::Min(MinTime, InMin)
2634       Записывает в InMax значение FMath::Max(MaxTime, InMax)
2635       Обновляет TotalKeys операцией += с Curve->GetNumKeys()
2639   Если (TotalKeys > 0)
2642     Объявляет — float Size = InMax - InMin;
2643     Если (Size < CONST_MinViewRange)
2645       Обновляет InMin операцией -= с (0.5f*CONST_MinViewRange)
2646       Обновляет InMax операцией += с (0.5f*CONST_MinViewRange)
2647       Записывает в Size значение InMax - InMin
2651     Обновляет InMin операцией -= с CONST_FitMargin*Size
2652     Обновляет InMax операцией += с CONST_FitMargin*Size
2654   Иначе
2656     Записывает в InMin значение -CONST_FitMargin*2.0f
2657     Записывает в InMax значение (CONST_DefaultZoomRange + CONST_FitMargin)*2.0
2660   Вызывает SetInputMinMax(InMin, InMax)
```

<a id="sym-1132285"></a>

## SCurveEditor::ZoomToFitHorizontalClicked

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2664 · function

```
FReply SCurveEditor::ZoomToFitHorizontalClicked()
```

AST · строки 2664–2668

```
2666 Вызывает ZoomToFitHorizontal()
2667 Возвращает FReply::Handled()
```

<a id="sym-1132286"></a>

## SCurveEditor::SetDefaultOutput

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2671 · function

```
void SCurveEditor::SetDefaultOutput(const float MinZoomRange)
```

AST · строки 2671–2677

```
2673 Объявляет — const float NewMinOutput = (ViewMinOutput.Get() - (0.5f*MinZoomRange));
2674 Объявляет — const float NewMaxOutput = (ViewMaxOutput.Get() + (0.5f*MinZoomRange));
2676 Вызывает SetOutputMinMax(NewMinOutput, NewMaxOutput)
```

<a id="sym-1132287"></a>

## SCurveEditor::ZoomToFitVertical

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2679 · function

```
void SCurveEditor::ZoomToFitVertical(const bool bZoomToFitAll)
```

AST · строки 2679–2752

```
2681 Объявляет — TArray<FRealCurve*> CurvesToFit = GetCurvesToFit();
2683 Если (CurvesToFit.Num() > 0)
2685   Объявляет — float InMin = FLT_MAX;
2686   Объявляет — float InMax = -FLT_MAX;
2687   Объявляет — int32 TotalKeys = 0;
2689   Если (SelectedKeys.Num() != 0 && !bZoomToFitAll)
2691     Перебор — for (auto SelectedKey : SelectedKeys)
2693       Операция — TotalKeys++
2694       Объявляет — float KeyValue = SelectedKey.Curve->GetKeyValue(SelectedKey.KeyHandle);
2695       Записывает в InMin значение FMath::Min(KeyValue, InMin)
2696       Записывает в InMax значение FMath::Max(KeyValue, InMax)
2698       Объявляет — FKeyHandle NextKeyHandle = SelectedKey.Curve->GetNextKey(SelectedKey.KeyHandle);
2699       Если (SelectedKey.Curve->IsKeyHandleValid(NextKeyHandle))
2701         Объявляет — float NextKeyValue = SelectedKey.Curve->GetKeyValue(NextKeyHandle);
2702         Записывает в InMin значение FMath::Min(NextKeyValue, InMin)
2703         Записывает в InMax значение FMath::Max(NextKeyValue, InMax)
2706       Объявляет — FKeyHandle PreviousKeyHandle = SelectedKey.Curve->GetPreviousKey(SelectedKey.KeyHandle);
2707       Если (SelectedKey.Curve->IsKeyHandleValid(PreviousKeyHandle))
2709         Объявляет — float PreviousKeyValue = SelectedKey.Curve->GetKeyValue(PreviousKeyHandle);
2710         Записывает в InMin значение FMath::Min(PreviousKeyValue, InMin)
2711         Записывает в InMax значение FMath::Max(PreviousKeyValue, InMax)
2715   Иначе
2717     Перебор — for (FRealCurve* Curve : CurvesToFit)
2719       Объявляет — float MinVal, MaxVal;
2720       Вызывает Curve->GetValueRange(MinVal, MaxVal)
2721       Записывает в InMin значение FMath::Min(MinVal, InMin)
2722       Записывает в InMax значение FMath::Max(MaxVal, InMax)
2723       Обновляет TotalKeys операцией += с Curve->GetNumKeys()
2727   Объявляет — const float MinZoomRange = (TotalKeys > 0 ) ? CONST_MinViewRange: CONST_DefaultZoomRange;
2730   Если (InMax == InMin)
2732     Записывает в InMax значение FMath::Max(InMax, 0.f)
2733     Записывает в InMin значение FMath::Min(InMin, 0.f)
2737   Объявляет — float Size = InMax - InMin;
2738   Если ( Size < MinZoomRange )
2740     Вызывает SetDefaultOutput(MinZoomRange)
2741     Записывает в InMin значение ViewMinOutput.Get()
2742     Записывает в InMax значение ViewMaxOutput.Get()
2743     Записывает в Size значение InMax - InMin
2747   Объявляет — const float NewMinOutput = (InMin - CONST_FitMargin*Size);
2748   Объявляет — const float NewMaxOutput = (InMax + CONST_FitMargin*Size);
2750   Вызывает SetOutputMinMax(NewMinOutput, NewMaxOutput)
```

<a id="sym-1132288"></a>

## SCurveEditor::ZoomToFitVerticalClicked

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2754 · function

```
FReply SCurveEditor::ZoomToFitVerticalClicked()
```

AST · строки 2754–2758

```
2756 Вызывает ZoomToFitVertical()
2757 Возвращает FReply::Handled()
```

<a id="sym-1132289"></a>

## SCurveEditor::ZoomToFit

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2760 · function

```
void SCurveEditor::ZoomToFit(const bool bZoomToFitAll)
```

AST · строки 2760–2764

```
2762 Вызывает ZoomToFitHorizontal(bZoomToFitAll)
2763 Вызывает ZoomToFitVertical(bZoomToFitAll)
```

<a id="sym-1132290"></a>

## SCurveEditor::ToggleInputSnapping

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2766 · function

```
void SCurveEditor::ToggleInputSnapping()
```

AST · строки 2766–2772

```
2768 Если (bInputSnappingEnabled.IsBound() == false)
2770   Записывает в bInputSnappingEnabled значение !bInputSnappingEnabled.Get()
```

<a id="sym-1132291"></a>

## SCurveEditor::ToggleOutputSnapping

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2774 · function

```
void SCurveEditor::ToggleOutputSnapping()
```

AST · строки 2774–2780

```
2776 Если (bOutputSnappingEnabled.IsBound() == false)
2778   Записывает в bOutputSnappingEnabled значение !bOutputSnappingEnabled.Get()
```

<a id="sym-1132292"></a>

## SCurveEditor::IsInputSnappingEnabled

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2782 · function

```
bool SCurveEditor::IsInputSnappingEnabled() const
```

Возвращает результат bInputSnappingEnabled.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2782–2785

```
2784 Возвращает bInputSnappingEnabled.Get()
```

<a id="sym-1132293"></a>

## SCurveEditor::IsOutputSnappingEnabled

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2787 · function

```
bool SCurveEditor::IsOutputSnappingEnabled() const
```

Возвращает результат bOutputSnappingEnabled.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2787–2790

```
2789 Возвращает bOutputSnappingEnabled.Get()
```

<a id="sym-1132294"></a>

## SCurveEditor::ShowTimeInFrames

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2792 · function

```
bool SCurveEditor::ShowTimeInFrames() const
```

Возвращает результат bShowTimeInFrames.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2792–2795

```
2794 Возвращает bShowTimeInFrames.Get()
```

<a id="sym-1132295"></a>

## SCurveEditor::CreateContextMenu

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2797 · function

```
void SCurveEditor::CreateContextMenu(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 2797–2930

```
2799 Объявляет — TSharedPtr<TArray<TSharedPtr<FCurveViewModel>>> CurvesToAddKeysTo = MakeShareable(new TArray<TSharedPtr<FCurveViewModel>>());
2801 Объявляет — bool bHoveredCurveValid = false;
2802 Объявляет — TSharedPtr<FCurveViewModel> HoveredCurve = HitTestCurves(InMyGeometry, InMouseEvent);
2804 Если (HoveredCurve.IsValid() && !HoveredCurve->bIsLocked && HoveredCurve->bIsVisible)
2806   Вызывает CurvesToAddKeysTo->Add(HoveredCurve)
2807   Записывает в bHoveredCurveValid значение true
2809 Иначе
2812   Перебор — for (auto CurveViewModel : CurveViewModels)
2814     Если (!CurveViewModel->bIsLocked)
2816       Вызывает CurvesToAddKeysTo->Add(CurveViewModel)
2821 Объявляет — const bool bCreateExternalCurve = OnCreateAsset.IsBound() && IsEditingEnabled();
2822 Объявляет — const bool bShowLinearColorCurve = IsLinearColorCurve();
2825 Если (CurvesToAddKeysTo->Num() == 0 && !bCreateExternalCurve && !bShowLinearColorCurve)
2827   Завершает вызов без значения
2830 Объявляет — const FVector2D& ScreenPosition = InMouseEvent.GetScreenSpacePosition();
2832 Объявляет — const bool CloseAfterSelection = true;
2833 Объявляет — FMenuBuilder MenuBuilder( CloseAfterSelection, NULL );
2835 Вызывает MenuBuilder.BeginSection("EditCurveEditorActions", LOCTEXT("Actions", "Actions"))
2837 Объявляет — FText MenuItemLabel;
2838 Объявляет — FText MenuItemToolTip;
2840 Объявляет — FText AddKeyToCurveLabelFormat = LOCTEXT("AddKeyToCurveLabelFormat", "Add key to {0}");
2841 Объявляет — FText AddKeyToCurveToolTipFormat = LOCTEXT("AddKeyToCurveToolTipFormat", "Add a new key at the hovered time to the {0} curve.  Keys can also be added with Shift + Click.");
2843 Объявляет — FVector2D Position = InMouseEvent.GetScreenSpacePosition();
2845 Если (bHoveredCurveValid)
2847   Записывает в MenuItemLabel значение FText::Format(AddKeyToCurveLabelFormat, FText::FromName(HoveredCurve->CurveInfo.CurveName))
2848   Записывает в MenuItemToolTip значение FText::Format(AddKeyToCurveToolTipFormat, FText::FromName(HoveredCurve->CurveInfo.CurveName))
2849   Объявляет — FUIAction Action = FUIAction(FExecuteAction::CreateSP(this, &SCurveEditor::AddNewKey, InMyGeometry, Position, CurvesToAddKeysTo, true));
2850   Вызывает MenuBuilder.AddMenuEntry(MenuItemLabel, MenuItemToolTip, FSlateIcon(), Action)
2852 Иначе
2854   Если (CurvesToAddKeysTo->Num() == 1)
2856     Записывает в MenuItemLabel значение FText::Format(AddKeyToCurveLabelFormat, FText::FromName((*CurvesToAddKeysTo)[0]->CurveInfo.CurveName))
2857     Записывает в MenuItemToolTip значение FText::Format(AddKeyToCurveToolTipFormat, FText::FromName((*CurvesToAddKeysTo)[0]->CurveInfo.CurveName))
2858     Объявляет — FUIAction Action = FUIAction(FExecuteAction::CreateSP(this, &SCurveEditor::AddNewKey, InMyGeometry, Position, CurvesToAddKeysTo, false));
2859     Вызывает MenuBuilder.AddMenuEntry(MenuItemLabel, MenuItemToolTip, FSlateIcon(), Action)
2861   Иначе
2861     Если (CurvesToAddKeysTo->Num() > 1)
2864       Записывает в MenuItemLabel значение LOCTEXT("AddKeyToAllCurves", "Add key to all curves")
2865       Записывает в MenuItemToolTip значение LOCTEXT("AddKeyToAllCurveToolTip", "Adds a key at the hovered time to all curves.  Keys can also be added with Shift + Click.")
2866       Объявляет — FUIAction Action = FUIAction(FExecuteAction::CreateSP(this, &SCurveEditor::AddNewKey, InMyGeometry, Position, CurvesToAddKeysTo, true));
2867       Вызывает MenuBuilder.AddMenuEntry(MenuItemLabel, MenuItemToolTip, FSlateIcon(), Action)
2870       Если (bAreCurvesVisible.Get())
2873         Записывает в MenuItemLabel значение LOCTEXT("AddKeyValueToAllCurves", "Add key & value to all curves")
2874         Записывает в MenuItemToolTip значение LOCTEXT("AddKeyValueToAllCurveToolTip", "Adds a key & value at the hovered time to all curves.  Keys can also be added with Shift + ctrl + Click.")
2875         Записывает в Action значение FUIAction(FExecuteAction::CreateSP(this, &SCurveEditor::AddNewKey, InMyGeometry, Position, CurvesToAddKeysTo, false))
2876         Вызывает MenuBuilder.AddMenuEntry(MenuItemLabel, MenuItemToolTip, FSlateIcon(), Action)
2881 Вызывает MenuBuilder.EndSection()
2883 Вызывает MenuBuilder.BeginSection("CurveEditorActions", LOCTEXT("CurveAction", "Curve Actions") )
2885 Если ( bCreateExternalCurve )
2887   Объявляет — FUIAction Action = FUIAction( FExecuteAction::CreateSP( this, &SCurveEditor::OnCreateExternalCurveClicked ) );
2888   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("CreateExternalCurve", "Create External Curve"), LOCTEXT("CreateExternalCurve_ToolTip", "Create an external asset using this internal curve"), FSlateIcon(), Action )
2897 Если ( IsLinearColorCurve() && !bAlwaysDisplayColorCurves )
2899   Объявляет — FUIAction ShowCurveAction( FExecuteAction::CreateSP( this, &SCurveEditor::OnShowCurveToggled ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SCurveEditor::AreCurvesVisible ) );
2900   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ShowCurves","Show Curves"), LOCTEXT("ShowCurves_ToolTip", "Toggles displaying the curves for linear colors"), FSlateIcon(), ShowCurveAction, NAME_None, EUserInterfaceActionType::ToggleButton )
2911 Если ( IsLinearColorCurve() && !bAlwaysHideGradientEditor)
2913   Объявляет — FUIAction ShowGradientAction( FExecuteAction::CreateSP( this, &SCurveEditor::OnShowGradientToggled ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SCurveEditor::IsGradientEditorVisible ) );
2914   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ShowGradient","Show Gradient"), LOCTEXT("ShowGradient_ToolTip", "Toggles displaying the gradient for linear colors"), FSlateIcon(), ShowGradientAction, NAME_None, EUserInterfaceActionType::ToggleButton )
2926 Вызывает MenuBuilder.EndSection()
2928 Объявляет — FWidgetPath WidgetPath = InMouseEvent.GetEventPath() != nullptr ? *InMouseEvent.GetEventPath() : FWidgetPath();
2929 Вызывает FSlateApplication::Get().PushMenu(SharedThis(this), WidgetPath, MenuBuilder.MakeWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
```

<a id="sym-1132296"></a>

## SCurveEditor::OnCreateExternalCurveClicked

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2932 · function

```
void SCurveEditor::OnCreateExternalCurveClicked()
```

Передаёт управление OnCreateAsset.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2932–2935

```
2934 Вызывает OnCreateAsset.ExecuteIfBound()
```

<a id="sym-1132297"></a>

## SCurveEditor::OnShowCurveToggled

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2937 · function

```
void SCurveEditor::OnShowCurveToggled()
```

AST · строки 2937–2947

```
2939 Если (bAreCurvesVisible.IsBound() && SetAreCurvesVisibleHandler.IsBound())
2941   Вызывает SetAreCurvesVisibleHandler.Execute(!bAreCurvesVisible.Get())
2943 Иначе
2945   Записывает в bAreCurvesVisible значение !bAreCurvesVisible.Get()
```

<a id="sym-1132298"></a>

## SCurveEditor::CreateCurveObject

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2949 · function

```
UObject * SCurveEditor::CreateCurveObject(TSubclassOf<UCurveBase> CurveType,UObject * PackagePtr,FName & AssetName)
```

AST · строки 2949–2960

```
2951 Объявляет — UObject* NewObj = NULL;
2952 Записывает в CurveFactory значение Cast<UCurveFactory>(NewObject<UFactory>(GetTransientPackage(), UCurveFactory::StaticClass()))
2953 Если (CurveFactory)
2955   Записывает в CurveFactory->CurveClass значение CurveType
2956   Записывает в NewObj значение CurveFactory->FactoryCreateNew( CurveFactory->GetSupportedClass(), PackagePtr, AssetName, RF_Public|RF_Standalone, NULL, GWarn )
2958 Записывает в CurveFactory значение NULL
2959 Возвращает NewObj
```

<a id="sym-1132299"></a>

## SCurveEditor::IsEditingEnabled

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2962 · function

```
bool SCurveEditor::IsEditingEnabled() const
```

AST · строки 2962–2965

```
2964 Возвращает bCanEditTrack
```

<a id="sym-1132300"></a>

## SCurveEditor::AddReferencedObjects

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2967 · function

```
void SCurveEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 2967–2971

```
2969 Вызывает Collector.AddReferencedObject( Settings )
2970 Вызывает Collector.AddReferencedObject( CurveFactory )
```

<a id="sym-1132301"></a>

## SCurveEditor::GetCommands

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2973 · function

```
TSharedPtr<FUICommandList> SCurveEditor::GetCommands()
```

AST · строки 2973–2976

```
2975 Возвращает Commands
```

<a id="sym-1132302"></a>

## SCurveEditor::IsValidCurve

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2978 · function

```
bool SCurveEditor::IsValidCurve(FRealCurve * Curve) const
```

AST · строки 2978–2993

```
2980 Объявляет — bool bIsValid = false;
2981 Если (Curve && CurveOwner)
2983   Перебор — for(auto CurveViewModel : CurveViewModels)
2985     Если (CurveViewModel->CurveInfo.CurveToEdit == Curve && CurveOwner->IsValidCurve(CurveViewModel->CurveInfo))
2987       Записывает в bIsValid значение true
2988       Выходит из ближайшего цикла или switch — break;
2992 Возвращает bIsValid
```

<a id="sym-1132303"></a>

## SCurveEditor::SetInputMinMax

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 2995 · function

```
void SCurveEditor::SetInputMinMax(float NewMin,float NewMax)
```

AST · строки 2995–3014

```
2997 Если (SetInputViewRangeHandler.IsBound())
2999   Вызывает SetInputViewRangeHandler.Execute(NewMin, NewMax)
3001 Иначе
3004   Если (ViewMinInput.IsBound() == false)
3006     Вызывает ViewMinInput.Set(NewMin)
3009   Если (ViewMaxInput.IsBound() == false)
3011     Вызывает ViewMaxInput.Set(NewMax)
```

<a id="sym-1132304"></a>

## SCurveEditor::SetOutputMinMax

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3016 · function

```
void SCurveEditor::SetOutputMinMax(float NewMin,float NewMax)
```

AST · строки 3016–3035

```
3018 Если (SetOutputViewRangeHandler.IsBound())
3020   Вызывает SetOutputViewRangeHandler.Execute(NewMin, NewMax)
3022 Иначе
3025   Если (ViewMinOutput.IsBound() == false)
3027     Вызывает ViewMinOutput.Set(NewMin)
3030   Если (ViewMaxOutput.IsBound() == false)
3032     Вызывает ViewMaxOutput.Set(NewMax)
```

<a id="sym-1132305"></a>

## SCurveEditor::EmptyAllCurveViewModels

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3037 · function

```
void SCurveEditor::EmptyAllCurveViewModels()
```

Передаёт управление CurveViewModels.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3037–3040

```
3039 Вызывает CurveViewModels.Empty()
```

<a id="sym-1132306"></a>

## SCurveEditor::ClearSelectedCurveViewModels

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3042 · function

```
void SCurveEditor::ClearSelectedCurveViewModels()
```

AST · строки 3042–3048

```
3044 Перебор — for(auto CurveViewModel : CurveViewModels)
3046   Записывает в CurveViewModel->bIsSelected значение false
```

<a id="sym-1132307"></a>

## SCurveEditor::SetSelectedCurveViewModel

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3050 · function

```
void SCurveEditor::SetSelectedCurveViewModel(FRealCurve * CurveToSelect)
```

AST · строки 3050–3057

```
3052 Объявляет — TSharedPtr<FCurveViewModel> ViewModel = GetViewModelForCurve(CurveToSelect);
3053 Если (ViewModel.IsValid())
3055   Записывает в ViewModel.Get()->bIsSelected значение true
```

<a id="sym-1132308"></a>

## SCurveEditor::AnyCurveViewModelsSelected

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3059 · function

```
bool SCurveEditor::AnyCurveViewModelsSelected() const
```

AST · строки 3059–3069

```
3061 Перебор — for (auto CurveViewModel : CurveViewModels)
3063   Если (CurveViewModel->bIsSelected)
3065     Возвращает true
3068 Возвращает false
```

<a id="sym-1132309"></a>

## SCurveEditor::HitTestCurves

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3071 · function

```
TSharedPtr<FCurveViewModel> SCurveEditor::HitTestCurves(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 3071–3101

```
3073 Если ( AreCurvesVisible() )
3075   Объявляет — FTrackScaleInfo ScaleInfo(ViewMinInput.Get(), ViewMaxInput.Get(), ViewMinOutput.Get(), ViewMaxOutput.Get(), InMyGeometry.GetLocalSize());
3077   Объявляет — const FVector2D HitPosition = InMyGeometry.AbsoluteToLocal( InMouseEvent.GetScreenSpacePosition() );
3079   Объявляет — TArray<FRealCurve*> CurvesHit;
3081   Перебор — for(auto CurveViewModel : CurveViewModels)
3084     Объявляет — FRealCurve* Curve = CurveViewModel->CurveInfo.CurveToEdit;
3086     Если (IsValidCurve(Curve))
3088       Объявляет — float Time = ScaleInfo.LocalXToInput(HitPosition.X);
3089       Объявляет — float KeyScreenY = ScaleInfo.OutputToLocalY(Curve->Eval(Time));
3091       Если ( HitPosition.Y > (KeyScreenY - (0.5f * CONST_CurveSize.Y)) && HitPosition.Y < (KeyScreenY + (0.5f * CONST_CurveSize.Y)))
3094         Возвращает CurveViewModel
3100 Возвращает TSharedPtr<FCurveViewModel>()
```

<a id="sym-1132310"></a>

## SCurveEditor::IsCurveSelectable

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3103 · function

```
bool SCurveEditor::IsCurveSelectable(TSharedPtr<FCurveViewModel> CurveViewModel) const
```

AST · строки 3103–3109

```
3105 Объявляет — bool bAnyCurveViewModelsSelected = AnyCurveViewModelsSelected();
3106 Объявляет — bool bDisabled = bAnyCurveViewModelsSelected && !CurveViewModel->bIsSelected;
3108 Возвращает !CurveViewModel->bIsLocked && CurveViewModel->bIsVisible && !bDisabled
```

<a id="sym-1132311"></a>

## SCurveEditor::HitTestCubicTangents

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3111 · function

```
SCurveEditor::FSelectedTangent SCurveEditor::HitTestCubicTangents(const FGeometry & InMyGeometry,const FVector2D & HitScreenPosition)
```

AST · строки 3111–3175

```
3113 Объявляет — FSelectedTangent Tangent;
3115 Если ( AreCurvesVisible() && CurveOwner && CurveOwner->HasRichCurves() )
3117   Объявляет — FTrackScaleInfo ScaleInfo(ViewMinInput.Get(), ViewMaxInput.Get(), ViewMinOutput.Get(), ViewMaxOutput.Get(), InMyGeometry.GetLocalSize());
3119   Объявляет — const FVector2D HitPosition = InMyGeometry.AbsoluteToLocal( HitScreenPosition);
3121   Перебор — for (auto CurveViewModel : CurveViewModels)
3123     Если (IsCurveSelectable(CurveViewModel))
3125       Объявляет — FRichCurve* Curve = (FRichCurve*)CurveViewModel->CurveInfo.CurveToEdit;
3126       Если (Curve != NULL)
3128         Цикл — for (auto It(Curve->GetKeyHandleIterator()); It; ++It)
3130           Объявляет — FKeyHandle KeyHandle = *It;
3131           Объявляет — FSelectedCurveKey SelectedCurveKey(Curve, KeyHandle);
3133           Если (SelectedCurveKey.IsValid())
3135             Объявляет — bool bIsTangentSelected = false;
3136             Объявляет — bool bIsArrivalSelected = false;
3137             Объявляет — bool bIsLeaveSelected = false;
3138             Объявляет — bool bIsTangentVisible = IsTangentVisible(Curve, KeyHandle, bIsTangentSelected, bIsArrivalSelected, bIsLeaveSelected);
3140             Если (bIsTangentVisible)
3142               Объявляет — float Time = ScaleInfo.LocalXToInput(HitPosition.X);
3143               Объявляет — float KeyScreenY = ScaleInfo.OutputToLocalY(Curve->Eval(Time));
3145               Объявляет — FVector2D Arrive, Leave;
3146               Вызывает GetTangentPoints(ScaleInfo, SelectedCurveKey, Arrive, Leave)
3148               Если ( HitPosition.Y > (Arrive.Y - (0.5f * CONST_CurveSize.Y)) && HitPosition.Y < (Arrive.Y + (0.5f * CONST_CurveSize.Y)) && HitPosition.X > (Arrive.X - (0.5f * CONST_TangentSize.X)) && HitPosition.X < (Arrive.X + (0.5f * CONST_TangentSize.X)))
3153                 Записывает в Tangent.Key значение SelectedCurveKey
3154                 Записывает в Tangent.bIsArrival значение true
3155                 Выходит из ближайшего цикла или switch — break;
3157               Если ( HitPosition.Y > (Leave.Y - (0.5f * CONST_CurveSize.Y)) && HitPosition.Y < (Leave.Y + (0.5f * CONST_CurveSize.Y)) && HitPosition.X > (Leave.X - (0.5f * CONST_TangentSize.X)) && HitPosition.X < (Leave.X + (0.5f * CONST_TangentSize.X)))
3162                 Записывает в Tangent.Key значение SelectedCurveKey
3163                 Записывает в Tangent.bIsArrival значение false
3164                 Выходит из ближайшего цикла или switch — break;
3174 Возвращает Tangent
```

<a id="sym-1132312"></a>

## SCurveEditor::OnSelectInterpolationMode

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3177 · function

```
void SCurveEditor::OnSelectInterpolationMode(ERichCurveInterpMode InterpMode,ERichCurveTangentMode TangentMode)
```

AST · строки 3177–3219

```
3179 Объявляет — const bool bHasRichCurves = CurveOwner->HasRichCurves();
3180 Если ((SelectedKeys.Num() > 0 || SelectedTangents.Num() > 0) && (InterpMode != RCIM_Cubic || bHasRichCurves))
3182   Объявляет — const FScopedTransaction Transaction(LOCTEXT("CurveEditor_SetInterpolationMode", "Select Interpolation Mode"));
3183   Вызывает CurveOwner->ModifyOwner()
3185   Если (bHasRichCurves)
3187     Цикл — for (auto It = SelectedKeys.CreateIterator(); It; ++It)
3189       Объявляет — FSelectedCurveKey& Key = *It;
3190       Объявляет — FRichCurve* RichCurve = (FRichCurve*)Key.Curve;
3191       Вызывает check(IsValidCurve(RichCurve))
3192       Вызывает RichCurve->SetKeyInterpMode(Key.KeyHandle, InterpMode)
3193       Вызывает RichCurve->SetKeyTangentMode(Key.KeyHandle, TangentMode)
3196     Цикл — for (auto It = SelectedTangents.CreateIterator(); It; ++It)
3198       Объявляет — FSelectedTangent& Tangent = *It;
3199       Объявляет — FRichCurve* RichCurve = (FRichCurve*)Tangent.Key.Curve;
3200       Вызывает check(IsValidCurve(RichCurve))
3201       Вызывает RichCurve->SetKeyInterpMode(Tangent.Key.KeyHandle, InterpMode)
3202       Вызывает RichCurve->SetKeyTangentMode(Tangent.Key.KeyHandle, TangentMode)
3205   Иначе
3207     Цикл — for (auto It = SelectedKeys.CreateIterator(); It; ++It)
3209       Объявляет — FSelectedCurveKey& Key = *It;
3210       Объявляет — FSimpleCurve* SimpleCurve = (FSimpleCurve*)Key.Curve;
3211       Вызывает check(IsValidCurve(SimpleCurve))
3212       Вызывает SimpleCurve->SetKeyInterpMode(InterpMode)
3216   Объявляет — TArray<FRichCurveEditInfo> ChangedCurveEditInfos;
3217   Вызывает CurveOwner->OnCurveChanged(ChangedCurveEditInfos)
```

<a id="sym-1132313"></a>

## SCurveEditor::IsInterpolationModeSelected

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3221 · function

```
bool SCurveEditor::IsInterpolationModeSelected(ERichCurveInterpMode InterpMode,ERichCurveTangentMode TangentMode)
```

AST · строки 3221–3250

```
3223 Объявляет — const bool bHasRichCurves = CurveOwner->HasRichCurves();
3224 Если (SelectedKeys.Num() > 0)
3226   Перебор — for (auto SelectedKey : SelectedKeys)
3228     Если (SelectedKey.Curve->GetKeyInterpMode(SelectedKey.KeyHandle) != InterpMode || (bHasRichCurves && ((FRichCurve*)SelectedKey.Curve)->GetKeyTangentMode(SelectedKey.KeyHandle) != TangentMode))
3230       Возвращает false
3233   Возвращает true
3235 Иначе
3235   Если (SelectedTangents.Num() > 0)
3237     Перебор — for (auto SelectedTangent : SelectedTangents)
3239       Если (SelectedTangent.Key.Curve->GetKeyInterpMode(SelectedTangent.Key.KeyHandle) != InterpMode || ((FRichCurve*)SelectedTangent.Key.Curve)->GetKeyTangentMode(SelectedTangent.Key.KeyHandle) != TangentMode)
3241         Возвращает false
3244     Возвращает true
3246   Иначе
3248     Возвращает false
```

<a id="sym-1132314"></a>

## SCurveEditor::HasRichCurves

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3252 · function

```
bool SCurveEditor::HasRichCurves() const
```

Возвращает результат CurveOwner->HasRichCurves без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3252–3255

```
3254 Возвращает CurveOwner->HasRichCurves()
```

<a id="sym-1132315"></a>

## SCurveEditor::OnFlattenOrStraightenTangents

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3257 · function

```
void SCurveEditor::OnFlattenOrStraightenTangents(bool bFlattenTangents)
```

AST · строки 3257–3305

```
3259 Если ((SelectedKeys.Num() > 0 || SelectedTangents.Num() > 0) && CurveOwner->HasRichCurves())
3261   Объявляет — const FScopedTransaction Transaction(LOCTEXT("CurveEditor_FlattenTangents", "Flatten Tangents"));
3262   Вызывает CurveOwner->ModifyOwner()
3264   Объявляет — auto OnFlattenOrStraightenTangents_Internal = [this, bFlattenTangents](FSelectedCurveKey& Key) { FRichCurve* RichCurve = (FRichCurve*)Key.Curve; check(IsValidCurve(RichCurve)); float LeaveTangent = RichCurve->GetKey(Key.KeyHandle).LeaveTangent; float ArriveTangent = RichCurve->GetKey(Key.KeyHandle).ArriveTangent; if (bFlattenTangents) { LeaveTangent = 0; ArriveTangent = 0; } else { LeaveTangent = (LeaveTangent + ArriveTangent) * 0.5f; ArriveTangent = LeaveTangent; } RichCurve->GetKey(Key.KeyHandle).LeaveTangent = LeaveTangent; RichCurve->GetKey(Key.KeyHandle).ArriveTangent = ArriveTangent; if (RichCurve->GetKey(Key.KeyHandle).InterpMode == RCIM_Cubic && RichCurve->GetKey(Key.KeyHandle).TangentMode == RCTM_Auto) { RichCurve->GetKey(Key.KeyHandle).TangentMode = RCTM_User; } };
3292   Цикл — for(auto It = SelectedKeys.CreateIterator();It;++It)
3294     Вызывает OnFlattenOrStraightenTangents_Internal(*It)
3297   Цикл — for(auto It = SelectedTangents.CreateIterator();It;++It)
3299     Вызывает OnFlattenOrStraightenTangents_Internal(It->Key)
3302   Объявляет — TArray<FRichCurveEditInfo> ChangedCurveEditInfos;
3303   Вызывает CurveOwner->OnCurveChanged(ChangedCurveEditInfos)
```

<a id="sym-1132316"></a>

## SCurveEditor::OnFlattenOrStraightenTangents::__anonf4f6ae741302

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3265 · function

```
SCurveEditor::OnFlattenOrStraightenTangents::__anonf4f6ae741302(FSelectedCurveKey& Key)
```

Лямбда AST · строки 3265–3290

```
3264 Захват лямбды — [this, bFlattenTangents]
3266 Объявляет — FRichCurve* RichCurve = (FRichCurve*)Key.Curve;
3267 Вызывает check(IsValidCurve(RichCurve))
3269 Объявляет — float LeaveTangent = RichCurve->GetKey(Key.KeyHandle).LeaveTangent;
3270 Объявляет — float ArriveTangent = RichCurve->GetKey(Key.KeyHandle).ArriveTangent;
3272 Если (bFlattenTangents)
3274   Записывает в LeaveTangent значение 0
3275   Записывает в ArriveTangent значение 0
3277 Иначе
3279   Записывает в LeaveTangent значение (LeaveTangent + ArriveTangent) * 0.5f
3280   Записывает в ArriveTangent значение LeaveTangent
3283 Записывает в RichCurve->GetKey(Key.KeyHandle).LeaveTangent значение LeaveTangent
3284 Записывает в RichCurve->GetKey(Key.KeyHandle).ArriveTangent значение ArriveTangent
3285 Если (RichCurve->GetKey(Key.KeyHandle).InterpMode == RCIM_Cubic && RichCurve->GetKey(Key.KeyHandle).TangentMode == RCTM_Auto)
3288   Записывает в RichCurve->GetKey(Key.KeyHandle).TangentMode значение RCTM_User
```

<a id="sym-1132317"></a>

## SCurveEditor::OnBakeCurve

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3307 · function

```
void SCurveEditor::OnBakeCurve()
```

AST · строки 3307–3317

```
3309 Объявляет — float BakeSampleRate = InputSnap.IsSet() ? InputSnap.Get() : 0.05f;
3312 Вызывает GenericTextEntryModeless( NSLOCTEXT("CurveEditor.Popups", "BakeSampleRate", "Sample Rate"), FText::AsNumber( BakeSampleRate ), FOnTextCommitted::CreateSP(this, &SCurveEditor::OnBakeCurveSampleRateCommitted) )
```

<a id="sym-1132318"></a>

## SCurveEditor::OnBakeCurveSampleRateCommitted

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3319 · function

```
void SCurveEditor::OnBakeCurveSampleRateCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 3319–3392

```
3321 Вызывает CloseEntryPopupMenu()
3322 Если (CommitInfo == ETextCommit::OnEnter)
3324   Объявляет — double NewBakeSampleRate = FCString::Atod(*InText.ToString());
3325   Объявляет — const bool bIsNumber = InText.IsNumeric();
3326   Если (!bIsNumber)
3328     Завершает вызов без значения
3330   Если (NewBakeSampleRate <= 0.0)
3332     Вызывает UE_LOGF(LogCurveEditor, Error, "Invalid Bake Sample Rate")
3333     Завершает вызов без значения
3336   Объявляет — const float BakeSampleRate = (float)NewBakeSampleRate;
3338   Объявляет — const FScopedTransaction Transaction(LOCTEXT("CurveEditor_BakeCurve", "Bake Curve"));
3339   Вызывает CurveOwner->ModifyOwner()
3341   Объявляет — bool bAnyCurveViewModelsSelected = AnyCurveViewModelsSelected();
3343   Объявляет — TArray<FRichCurveEditInfo> ChangedCurveEditInfos;
3346   Объявляет — TMap<FRealCurve*, TInterval<float> > CurveRangeMap;
3347   Перебор — for (auto SelectedKey : SelectedKeys)
3349     Объявляет — float SelectedTime = SelectedKey.Curve->GetKeyTime(SelectedKey.KeyHandle);
3350     Если (CurveRangeMap.Find(SelectedKey.Curve) != nullptr)
3352       Вызывает CurveRangeMap[SelectedKey.Curve].Include(SelectedTime)
3354     Иначе
3356       Вызывает CurveRangeMap.Add(SelectedKey.Curve, TInterval<float>(SelectedTime, SelectedTime))
3360   Если (CurveRangeMap.Num())
3362     Перебор — for (auto CurveToBake : CurveRangeMap)
3364       Если (CurveToBake.Value.Min != CurveToBake.Value.Max)
3366         Вызывает CurveToBake.Key->BakeCurve(BakeSampleRate, CurveToBake.Value.Min, CurveToBake.Value.Max)
3367         Вызывает ChangedCurveEditInfos.Add(GetViewModelForCurve(CurveToBake.Key)->CurveInfo)
3369       Иначе
3371         Вызывает UE_LOGF(LogCurveEditor, Warning, "Unable to bake single-point curve. Check if you don't have a single key selected before Baking.")
3375   Иначе
3377     Перебор — for (auto CurveViewModel : CurveViewModels)
3379       Если (!bAnyCurveViewModelsSelected || CurveViewModel->bIsSelected)
3381         Вызывает CurveViewModel->CurveInfo.CurveToEdit->BakeCurve(BakeSampleRate)
3382         Вызывает ChangedCurveEditInfos.Add(CurveViewModel->CurveInfo)
3387   Если (ChangedCurveEditInfos.Num())
3389     Вызывает CurveOwner->OnCurveChanged(ChangedCurveEditInfos)
```

<a id="sym-1132319"></a>

## SCurveEditor::OnReduceCurve

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3394 · function

```
void SCurveEditor::OnReduceCurve()
```

AST · строки 3394–3402

```
3397 Вызывает GenericTextEntryModeless( NSLOCTEXT("CurveEditor.Popups", "ReduceCurveTolerance", "Tolerance"), FText::AsNumber( ReduceTolerance ), FOnTextCommitted::CreateSP(this, &SCurveEditor::OnReduceCurveToleranceCommitted) )
```

<a id="sym-1132320"></a>

## SCurveEditor::OnReduceCurveToleranceCommitted

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3404 · function

```
void SCurveEditor::OnReduceCurveToleranceCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 3404–3463

```
3406 Вызывает CloseEntryPopupMenu()
3407 Если (CommitInfo == ETextCommit::OnEnter)
3409   Объявляет — double NewTolerance = FCString::Atod(*InText.ToString());
3410   Объявляет — const bool bIsNumber = InText.IsNumeric();
3411   Если (!bIsNumber)
3412     Завершает вызов без значения
3414   Записывает в ReduceTolerance значение (float)NewTolerance
3416   Объявляет — const FScopedTransaction Transaction(LOCTEXT("CurveEditor_ReduceCurve", "Reduce Curve"));
3417   Вызывает CurveOwner->ModifyOwner()
3419   Объявляет — bool bAnyCurveViewModelsSelected = AnyCurveViewModelsSelected();
3421   Объявляет — TArray<FRichCurveEditInfo> ChangedCurveEditInfos;
3424   Объявляет — TMap<FRealCurve*, TInterval<float> > CurveRangeMap;
3425   Перебор — for (auto SelectedKey : SelectedKeys)
3427     Объявляет — float SelectedTime = SelectedKey.Curve->GetKeyTime(SelectedKey.KeyHandle);
3428     Если (CurveRangeMap.Find(SelectedKey.Curve) != nullptr)
3430       Вызывает CurveRangeMap[SelectedKey.Curve].Include(SelectedTime)
3432     Иначе
3434       Вызывает CurveRangeMap.Add(SelectedKey.Curve, TInterval<float>(SelectedTime, SelectedTime))
3438   Если (CurveRangeMap.Num())
3440     Перебор — for (auto CurveToBake : CurveRangeMap)
3442       Вызывает CurveToBake.Key->RemoveRedundantKeys(ReduceTolerance, CurveToBake.Value.Min, CurveToBake.Value.Max)
3443       Вызывает ChangedCurveEditInfos.Add(GetViewModelForCurve(CurveToBake.Key)->CurveInfo)
3446   Иначе
3448     Перебор — for (auto CurveViewModel : CurveViewModels)
3450       Если (!bAnyCurveViewModelsSelected || CurveViewModel->bIsSelected)
3452         Вызывает CurveViewModel->CurveInfo.CurveToEdit->RemoveRedundantKeys(ReduceTolerance)
3453         Вызывает ChangedCurveEditInfos.Add(CurveViewModel->CurveInfo)
3458   Если (ChangedCurveEditInfos.Num())
3460     Вызывает CurveOwner->OnCurveChanged(ChangedCurveEditInfos)
```

<a id="sym-1132321"></a>

## SCurveEditor::OnSelectPreInfinityExtrap

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3466 · function

```
void SCurveEditor::OnSelectPreInfinityExtrap(ERichCurveExtrapolation Extrapolation)
```

AST · строки 3466–3490

```
3468 Объявляет — const FScopedTransaction Transaction(LOCTEXT("CurveEditor_SetPreInfinityExtrapolation", "Set Pre-Infinity Extrapolation"));
3469 Вызывает CurveOwner->ModifyOwner()
3471 Объявляет — bool bAnyCurveViewModelsSelected = AnyCurveViewModelsSelected();
3473 Объявляет — TArray<FRichCurveEditInfo> ChangedCurveEditInfos;
3474 Перебор — for (auto CurveViewModel : CurveViewModels)
3476   Если (!bAnyCurveViewModelsSelected || CurveViewModel->bIsSelected)
3478     Если (CurveViewModel->CurveInfo.CurveToEdit->PreInfinityExtrap != Extrapolation)
3480       Записывает в CurveViewModel->CurveInfo.CurveToEdit->PreInfinityExtrap значение Extrapolation
3481       Вызывает ChangedCurveEditInfos.Add(CurveViewModel->CurveInfo)
3486 Если (ChangedCurveEditInfos.Num())
3488   Вызывает CurveOwner->OnCurveChanged(ChangedCurveEditInfos)
```

<a id="sym-1132322"></a>

## SCurveEditor::IsPreInfinityExtrapSelected

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3492 · function

```
bool SCurveEditor::IsPreInfinityExtrapSelected(ERichCurveExtrapolation Extrapolation)
```

AST · строки 3492–3519

```
3494 Объявляет — bool bAnyCurveViewModelsSelected = AnyCurveViewModelsSelected();
3496 Перебор — for (auto CurveViewModel : CurveViewModels)
3499   Если (bAnyCurveViewModelsSelected)
3501     Если (CurveViewModel->bIsSelected)
3503       Если (CurveViewModel->CurveInfo.CurveToEdit->PreInfinityExtrap != Extrapolation)
3505         Возвращает false
3509   Иначе
3511     Если (CurveViewModel->CurveInfo.CurveToEdit->PreInfinityExtrap != Extrapolation)
3513       Возвращает false
3518 Возвращает CurveViewModels.Num() > 0
```

<a id="sym-1132323"></a>

## SCurveEditor::OnSelectPostInfinityExtrap

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3521 · function

```
void SCurveEditor::OnSelectPostInfinityExtrap(ERichCurveExtrapolation Extrapolation)
```

AST · строки 3521–3545

```
3523 Объявляет — const FScopedTransaction Transaction(LOCTEXT("CurveEditor_SetPostInfinityExtrapolation", "Set Post-Infinity Extrapolation"));
3524 Вызывает CurveOwner->ModifyOwner()
3526 Объявляет — bool bAnyCurveViewModelsSelected = AnyCurveViewModelsSelected();
3528 Объявляет — TArray<FRichCurveEditInfo> ChangedCurveEditInfos;
3529 Перебор — for (auto CurveViewModel : CurveViewModels)
3531   Если (!bAnyCurveViewModelsSelected || CurveViewModel->bIsSelected)
3533     Если (CurveViewModel->CurveInfo.CurveToEdit->PostInfinityExtrap != Extrapolation)
3535       Записывает в CurveViewModel->CurveInfo.CurveToEdit->PostInfinityExtrap значение Extrapolation
3536       Вызывает ChangedCurveEditInfos.Add(CurveViewModel->CurveInfo)
3541 Если (ChangedCurveEditInfos.Num())
3543   Вызывает CurveOwner->OnCurveChanged(ChangedCurveEditInfos)
```

<a id="sym-1132324"></a>

## SCurveEditor::IsPostInfinityExtrapSelected

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3547 · function

```
bool SCurveEditor::IsPostInfinityExtrapSelected(ERichCurveExtrapolation Extrapolation)
```

AST · строки 3547–3574

```
3549 Объявляет — bool bAnyCurveViewModelsSelected = AnyCurveViewModelsSelected();
3551 Перебор — for (auto CurveViewModel : CurveViewModels)
3554   Если (bAnyCurveViewModelsSelected)
3556     Если (CurveViewModel->bIsSelected)
3558       Если (CurveViewModel->CurveInfo.CurveToEdit->PostInfinityExtrap != Extrapolation)
3560         Возвращает false
3564   Иначе
3566     Если (CurveViewModel->CurveInfo.CurveToEdit->PostInfinityExtrap != Extrapolation)
3568       Возвращает false
3573 Возвращает CurveViewModels.Num() > 0
```

<a id="sym-1132325"></a>

## SCurveEditor::MoveTangents

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3576 · function

```
void SCurveEditor::MoveTangents(FTrackScaleInfo & ScaleInfo,FVector2D Delta)
```

AST · строки 3576–3664

```
3578 Объявляет — TArray<FRichCurveEditInfo> ChangedCurveEditInfos;
3579 Вызывает CurveOwner->ModifyOwnerChange()
3581 Перебор — for (const FSelectedTangent& SelectedTangent : SelectedTangents)
3583   Объявляет — FRichCurveKey& RichKey = ((FRichCurve*)SelectedTangent.Key.Curve)->GetKey(SelectedTangent.Key.KeyHandle);
3585   Объявляет — const FSelectedCurveKey &Key = SelectedTangent.Key;
3586   Объявляет — float PreDragArriveTangent = PreDragTangents[SelectedTangent.Key.KeyHandle][0];
3587   Объявляет — float PreDragLeaveTangent = PreDragTangents[SelectedTangent.Key.KeyHandle][1];
3590   Объявляет — FVector2D ArriveTangentDir = CalcTangentDir( PreDragArriveTangent );
3591   Объявляет — FVector2D LeaveTangentDir = CalcTangentDir( PreDragLeaveTangent );
3593   Объявляет — FVector2D KeyPosition( Key.Curve->GetKeyTime(Key.KeyHandle),Key.Curve->GetKeyValue(Key.KeyHandle) );
3595   Обновляет ArriveTangentDir.Y операцией *= с -1.0f
3596   Обновляет LeaveTangentDir.Y операцией *= с -1.0f
3597   Объявляет — FVector2D ArrivePosition = -ArriveTangentDir + KeyPosition;
3599   Объявляет — FVector2D LeavePosition = LeaveTangentDir + KeyPosition;
3601   Объявляет — FVector2D Arrive = FVector2D(ScaleInfo.InputToLocalX(ArrivePosition.X), ScaleInfo.OutputToLocalY(ArrivePosition.Y));
3602   Объявляет — FVector2D Leave = FVector2D(ScaleInfo.InputToLocalX(LeavePosition.X), ScaleInfo.OutputToLocalY(LeavePosition.Y));
3604   Объявляет — FVector2D KeyScreenPosition = FVector2D(ScaleInfo.InputToLocalX(KeyPosition.X), ScaleInfo.OutputToLocalY(KeyPosition.Y));
3606   Объявляет — FVector2D ToArrive = Arrive - KeyScreenPosition;
3607   Вызывает ToArrive.Normalize()
3609   Записывает в Arrive значение KeyScreenPosition + ToArrive*CONST_KeyTangentOffset
3611   Объявляет — FVector2D ToLeave = Leave - KeyScreenPosition;
3612   Вызывает ToLeave.Normalize()
3614   Записывает в Leave значение KeyScreenPosition + ToLeave*CONST_KeyTangentOffset
3617   Если (SelectedTangent.bIsArrival)
3619     Обновляет Arrive операцией += с Delta
3620     Обновляет Leave операцией -= с Delta
3622   Иначе
3624     Обновляет Arrive операцией -= с Delta
3625     Обновляет Leave операцией += с Delta
3629   Объявляет — FVector2D NewArriveDir(ScaleInfo.LocalXToInput(Arrive.X), ScaleInfo.LocalYToOutput(Arrive.Y));
3630   Объявляет — FVector2D NewLeaveDir(ScaleInfo.LocalXToInput(Leave.X), ScaleInfo.LocalYToOutput(Leave.Y));
3633   Объявляет — float NewArriveTangent = CalcTangent(-1.f*(NewArriveDir - KeyPosition));
3634   Объявляет — float NewLeaveTangent = CalcTangent(NewLeaveDir - KeyPosition);
3636   Если (RichKey.TangentMode != RCTM_Break)
3638     Записывает в RichKey.ArriveTangent значение NewArriveTangent
3639     Записывает в RichKey.LeaveTangent значение NewLeaveTangent
3641     Записывает в RichKey.TangentMode значение RCTM_User
3643   Иначе
3645     Если (SelectedTangent.bIsArrival)
3647       Записывает в RichKey.ArriveTangent значение NewArriveTangent
3649     Иначе
3651       Записывает в RichKey.LeaveTangent значение NewLeaveTangent
3655   Записывает в RichKey.InterpMode значение RCIM_Cubic
3657   Вызывает ChangedCurveEditInfos.Add(GetViewModelForCurve(SelectedTangent.Key.Curve)->CurveInfo)
3660 Если (ChangedCurveEditInfos.Num())
3662   Вызывает CurveOwner->OnCurveChanged(ChangedCurveEditInfos)
```

<a id="sym-1132326"></a>

## SCurveEditor::GetTangentPoints

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3666 · function

```
void SCurveEditor::GetTangentPoints(FTrackScaleInfo & ScaleInfo,const FSelectedCurveKey & Key,FVector2D & Arrive,FVector2D & Leave) const
```

AST · строки 3666–3693

```
3668 Объявляет — FVector2D ArriveTangentDir = CalcTangentDir( ((FRichCurve*)Key.Curve)->GetKey(Key.KeyHandle).ArriveTangent);
3669 Объявляет — FVector2D LeaveTangentDir = CalcTangentDir( ((FRichCurve*)Key.Curve)->GetKey(Key.KeyHandle).LeaveTangent);
3671 Объявляет — FVector2D KeyPosition( Key.Curve->GetKeyTime(Key.KeyHandle),Key.Curve->GetKeyValue(Key.KeyHandle) );
3673 Обновляет ArriveTangentDir.Y операцией *= с -1.0f
3674 Обновляет LeaveTangentDir.Y операцией *= с -1.0f
3675 Объявляет — FVector2D ArrivePosition = -ArriveTangentDir + KeyPosition;
3677 Объявляет — FVector2D LeavePosition = LeaveTangentDir + KeyPosition;
3679 Записывает в Arrive значение FVector2D(ScaleInfo.InputToLocalX(ArrivePosition.X), ScaleInfo.OutputToLocalY(ArrivePosition.Y))
3680 Записывает в Leave значение FVector2D(ScaleInfo.InputToLocalX(LeavePosition.X), ScaleInfo.OutputToLocalY(LeavePosition.Y))
3682 Объявляет — FVector2D KeyScreenPosition = FVector2D(ScaleInfo.InputToLocalX(KeyPosition.X), ScaleInfo.OutputToLocalY(KeyPosition.Y));
3684 Объявляет — FVector2D ToArrive = Arrive - KeyScreenPosition;
3685 Вызывает ToArrive.Normalize()
3687 Записывает в Arrive значение KeyScreenPosition + ToArrive*CONST_KeyTangentOffset
3689 Объявляет — FVector2D ToLeave = Leave - KeyScreenPosition;
3690 Вызывает ToLeave.Normalize()
3692 Записывает в Leave значение KeyScreenPosition + ToLeave*CONST_KeyTangentOffset
```

<a id="sym-1132327"></a>

## SCurveEditor::GetEditableKeysWithinMarquee

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3695 · function

```
TArray<SCurveEditor::FSelectedCurveKey> SCurveEditor::GetEditableKeysWithinMarquee(const FGeometry & InMyGeometry,FVector2D MarqueeTopLeft,FVector2D MarqueeBottomRight) const
```

AST · строки 3695–3727

```
3697 Объявляет — TArray<FSelectedCurveKey> KeysWithinMarquee;
3698 Если (AreCurvesVisible())
3700   Объявляет — FTrackScaleInfo ScaleInfo(ViewMinInput.Get(), ViewMaxInput.Get(), ViewMinOutput.Get(), ViewMaxOutput.Get(), InMyGeometry.GetLocalSize());
3701   Перебор — for (auto CurveViewModel : CurveViewModels)
3703     Если (IsCurveSelectable(CurveViewModel))
3705       Объявляет — FRealCurve* Curve = CurveViewModel->CurveInfo.CurveToEdit;
3706       Если (Curve != NULL)
3708         Цикл — for (auto It(Curve->GetKeyHandleIterator()); It; ++It)
3710           Объявляет — float KeyScreenX = ScaleInfo.InputToLocalX(Curve->GetKeyTime(*It));
3711           Объявляет — float KeyScreenY = ScaleInfo.OutputToLocalY(Curve->GetKeyValue(*It));
3713           Если (KeyScreenX >= (MarqueeTopLeft.X - (0.5f * CONST_KeySize.X)) && KeyScreenX <= (MarqueeBottomRight.X + (0.5f * CONST_KeySize.X)) && KeyScreenY >= (MarqueeTopLeft.Y - (0.5f * CONST_KeySize.Y)) && KeyScreenY <= (MarqueeBottomRight.Y + (0.5f * CONST_KeySize.Y)))
3718             Вызывает KeysWithinMarquee.Add(FSelectedCurveKey(Curve, *It))
3726 Возвращает KeysWithinMarquee
```

<a id="sym-1132328"></a>

## SCurveEditor::GetEditableTangentsWithinMarquee

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3729 · function

```
TArray<SCurveEditor::FSelectedTangent> SCurveEditor::GetEditableTangentsWithinMarquee(const FGeometry & InMyGeometry,FVector2D MarqueeTopLeft,FVector2D MarqueeBottomRight) const
```

AST · строки 3729–3780

```
3731 Объявляет — FBox MarqueeBox;
3732 Записывает в MarqueeBox.Min значение FVector(MarqueeTopLeft.X, MarqueeTopLeft.Y, 0)
3733 Записывает в MarqueeBox.Max значение FVector(MarqueeBottomRight.X, MarqueeBottomRight.Y, 0)
3735 Объявляет — TArray<FSelectedTangent> TangentsWithinMarquee;
3736 Если (AreCurvesVisible() && CurveOwner && CurveOwner->HasRichCurves())
3738   Объявляет — FTrackScaleInfo ScaleInfo(ViewMinInput.Get(), ViewMaxInput.Get(), ViewMinOutput.Get(), ViewMaxOutput.Get(), InMyGeometry.GetLocalSize());
3739   Перебор — for (auto CurveViewModel : CurveViewModels)
3741     Если (IsCurveSelectable(CurveViewModel))
3743       Объявляет — FRichCurve* Curve = (FRichCurve*)CurveViewModel->CurveInfo.CurveToEdit;
3744       Если (Curve != NULL)
3746         Цикл — for (auto It(Curve->GetKeyHandleIterator()); It; ++It)
3748           Объявляет — FKeyHandle KeyHandle = *It;
3749           Объявляет — FSelectedCurveKey SelectedCurveKey(Curve, KeyHandle);
3751           Если (SelectedCurveKey.IsValid())
3753             Объявляет — bool bIsTangentSelected = false;
3754             Объявляет — bool bIsArrivalSelected = false;
3755             Объявляет — bool bIsLeaveSelected = false;
3756             Объявляет — bool bIsTangentVisible = IsTangentVisible(Curve, KeyHandle, bIsTangentSelected, bIsArrivalSelected, bIsLeaveSelected);
3758             Если (bIsTangentVisible)
3760               Объявляет — FVector2D Arrive, Leave;
3761               Вызывает GetTangentPoints(ScaleInfo, SelectedCurveKey, Arrive, Leave)
3763               Объявляет — bool bArriveInside = MarqueeBox.IsInsideOrOn(FVector(Arrive.X, Arrive.Y, 0));
3764               Объявляет — bool bLeaveInside = MarqueeBox.IsInsideOrOn(FVector(Leave.X, Leave.Y, 0));
3766               Если (bArriveInside || bLeaveInside)
3768                 Объявляет — FSelectedTangent SelectedTangent(SelectedCurveKey);
3769                 Записывает в SelectedTangent.bIsArrival значение bArriveInside
3770                 Вызывает TangentsWithinMarquee.Add(SelectedTangent)
3779 Возвращает TangentsWithinMarquee
```

<a id="sym-1132329"></a>

## SCurveEditor::BeginDragTransaction

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3782 · function

```
void SCurveEditor::BeginDragTransaction()
```

AST · строки 3782–3786

```
3784 Записывает в TransactionIndex значение GEditor->BeginTransaction( LOCTEXT("CurveEditor_Drag", "Mouse Drag") )
3785 Вызывает CurveOwner->ModifyOwner()
```

<a id="sym-1132330"></a>

## SCurveEditor::EndDragTransaction

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3788 · function

```
void SCurveEditor::EndDragTransaction()
```

AST · строки 3788–3817

```
3790 Если ( TransactionIndex >= 0 )
3792   Объявляет — TArray<FRichCurveEditInfo> ChangedCurveEditInfos;
3794   Если (DragState == EDragState::DragKey || DragState == EDragState::FreeDrag)
3796     Перебор — for (auto SelectedKey : SelectedKeys)
3798       Вызывает ChangedCurveEditInfos.Add(GetViewModelForCurve(SelectedKey.Curve)->CurveInfo)
3801   Иначе
3801     Если (DragState == EDragState::DragTangent)
3803       Перебор — for (auto SelectedTangent : SelectedTangents)
3805         Вызывает ChangedCurveEditInfos.Add(GetViewModelForCurve(SelectedTangent.Key.Curve)->CurveInfo)
3809   Если (ChangedCurveEditInfos.Num())
3811     Вызывает CurveOwner->OnCurveChanged(ChangedCurveEditInfos)
3814   Вызывает GEditor->EndTransaction()
3815   Записывает в TransactionIndex значение -1
```

<a id="sym-1132331"></a>

## SCurveEditor::FSelectedTangent::IsValid

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3819 · function

```
bool SCurveEditor::FSelectedTangent::IsValid() const
```

Возвращает результат Key.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3819–3822

```
3821 Возвращает Key.IsValid()
```

<a id="sym-1132332"></a>

## SCurveEditor::UndoAction

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3824 · function

```
void SCurveEditor::UndoAction()
```

Передаёт управление GEditor->UndoTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3824–3827

```
3826 Вызывает GEditor->UndoTransaction()
```

<a id="sym-1132333"></a>

## SCurveEditor::RedoAction

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3829 · function

```
void SCurveEditor::RedoAction()
```

Передаёт управление GEditor->RedoTransaction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3829–3832

```
3831 Вызывает GEditor->RedoTransaction()
```

<a id="sym-1132334"></a>

## SCurveEditor::RefreshDetailsView

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3834 · function

```
void SCurveEditor::RefreshDetailsView()
```

AST · строки 3834–3861

```
3836 Вызывает check(!bIsPendingRebuilt)
3838 Записывает в bIsPendingRebuilt значение true
3841 Вызывает EmptyAllSelection()
3842 Вызывает EmptyAllCurveViewModels()
3846 Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSPLambda( this, [this](double, float) { if(const TSharedPtr<IPropertyUtilities> PropertyUtilities = PropertyUtilitiesWeak.Pin()) { //Rebuild the widget so it will reference to the new correct address of Curves, and show things correctly PropertyUtilities->ForceRefresh(); } return EActiveTimerReturnType::Stop; } ))
3860 Вызывает ValidateSelection()
```

<a id="sym-1132335"></a>

## SCurveEditor::RefreshDetailsView::__anonf4f6ae741402

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3849 · function

```
SCurveEditor::RefreshDetailsView::__anonf4f6ae741402(double, float)
```

Лямбда AST · строки 3849–3857

```
3848 Захват лямбды — [this]
3850 Если (const TSharedPtr<IPropertyUtilities> PropertyUtilities = PropertyUtilitiesWeak.Pin())
3853   Вызывает PropertyUtilities->ForceRefresh()
3856 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1132336"></a>

## SCurveEditor::OnObjectPropertyChanged

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3863 · function

```
void SCurveEditor::OnObjectPropertyChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 3863–3875

```
3865 Если (CurveOwner && CurveOwner->GetOwners().Contains(Object))
3867   Если (!bIsPendingRebuilt)
3869     Если (GIsTransacting)
3871       Вызывает RefreshDetailsView()
```

<a id="sym-1132337"></a>

## SCurveEditor::OnRootPropertyChanged

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3877 · function

```
void SCurveEditor::OnRootPropertyChanged(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 3877–3898

```
3879 Если (!bIsPendingRebuilt)
3886   Если (PropertyChangedEvent.ChangeType & (EPropertyChangeType::ArrayAdd | EPropertyChangeType::ArrayRemove | EPropertyChangeType::ArrayClear | EPropertyChangeType::ValueSet | EPropertyChangeType::ResetToDefault))
3893     Вызывает RefreshDetailsView()
3897 Вызывает ValidateSelection()
```

<a id="sym-1132338"></a>

## SCurveEditor::HandlePackageReloaded

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3900 · function

```
void SCurveEditor::HandlePackageReloaded(const EPackageReloadPhase InPackageReloadPhase,FPackageReloadedEvent * InPackageReloadedEvent)
```

AST · строки 3900–3912

```
3902 Если (InPackageReloadPhase == EPackageReloadPhase::OnPackageFixup && CurveOwner)
3906   Объявляет — FCurveOwnerInterface* NewCurveOwner = nullptr;
3907   Если (CurveOwner->RepointCurveOwner(*InPackageReloadedEvent, NewCurveOwner))
3909     Вызывает SetCurveOwner(NewCurveOwner, bCanEditTrack)
```

<a id="sym-1132339"></a>

## SCurveEditor::PostUndo

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3914 · function

```
void SCurveEditor::PostUndo(bool bSuccess)
```

Передаёт управление ValidateSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3914–3917

```
3916 Вызывает ValidateSelection()
```

<a id="sym-1132340"></a>

## SCurveEditor::IsLinearColorCurve

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3919 · function

```
bool SCurveEditor::IsLinearColorCurve() const
```

AST · строки 3919–3922

```
3921 Возвращает CurveOwner && CurveOwner->IsLinearColorCurve()
```

<a id="sym-1132341"></a>

## SCurveEditor::SnapLocation

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3924 · function

```
FVector2D SCurveEditor::SnapLocation(FVector2D InLocation)
```

AST · строки 3924–3940

```
3926 Если (bInputSnappingEnabled.Get())
3928   Объявляет — const float InputSnapNow = InputSnap.Get();
3930   Записывает в InLocation.X значение InputSnapNow != 0 ? FMath::RoundToInt(InLocation.X / InputSnapNow) * InputSnapNow : InLocation.X
3933 Если (bOutputSnappingEnabled.Get())
3935   Объявляет — const float OutputSnapNow = OutputSnap.Get();
3937   Записывает в InLocation.Y значение OutputSnapNow != 0 ? FMath::RoundToInt(InLocation.Y / OutputSnapNow) * OutputSnapNow : InLocation.Y
3939 Возвращает InLocation
```

<a id="sym-1132342"></a>

## SCurveEditor::GetViewModelForCurve

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3942 · function

```
TSharedPtr<FCurveViewModel> SCurveEditor::GetViewModelForCurve(FRealCurve * InCurve)
```

AST · строки 3942–3952

```
3944 Перебор — for (auto CurveViewModel : CurveViewModels)
3946   Если (InCurve == CurveViewModel->CurveInfo.CurveToEdit)
3948     Возвращает CurveViewModel
3951 Возвращает TSharedPtr<FCurveViewModel>()
```

<a id="sym-1132343"></a>

## SCurveEditor::GenericTextEntryModeless

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3954 · function

```
void SCurveEditor::GenericTextEntryModeless(const FText & DialogText,const FText & DefaultText,FOnTextCommitted OnTextComitted)
```

AST · строки 3954–3972

```
3956 Объявляет — TSharedRef<STextEntryPopup> TextEntryPopup = SNew(STextEntryPopup) .Label(DialogText) .DefaultText(DefaultText) .OnTextCommitted(OnTextComitted) .ClearKeyboardFocusOnCommit(false) .SelectAllTextWhenFocused(true) .MaxWidth(1024.0f);
3965 Записывает в EntryPopupMenu значение FSlateApplication::Get().PushMenu( SharedThis(this), FWidgetPath(), TextEntryPopup, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::TypeInPopup) )
```

<a id="sym-1132344"></a>

## SCurveEditor::CloseEntryPopupMenu

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3975 · function

```
void SCurveEditor::CloseEntryPopupMenu()
```

AST · строки 3975–3981

```
3977 Если (EntryPopupMenu.IsValid())
3979   Вызывает EntryPopupMenu.Pin()->Dismiss()
```

<a id="sym-1132345"></a>

## SCurveEditor::TimeToFrame

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3984 · function

```
int32 SCurveEditor::TimeToFrame(float InTime) const
```

AST · строки 3984–3989

```
3986 Объявляет — const float FrameRate = InputSnap.IsSet() ? 1.0f / InputSnap.Get() : 1.f;
3987 Объявляет — float Frame = InTime * FrameRate;
3988 Возвращает FMath::RoundToInt(Frame)
```

<a id="sym-1132346"></a>

## SCurveEditor::FrameToTime

Source/Editor/UnrealEd/Private/SCurveEditor.cpp, строка 3992 · function

```
float SCurveEditor::FrameToTime(int32 InFrame) const
```

AST · строки 3992–3996

```
3994 Объявляет — const float FrameRate = InputSnap.IsSet() ? 1.0f / InputSnap.Get() : 1.f;
3995 Возвращает InFrame / FrameRate
```

<a id="sym-1132347"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/UnrealEd/Private/SCurveTableOptions.cpp, строка 30 · prototype

```
DEFINE_LOG_CATEGORY(LogCurveTableOptions)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1132348"></a>

## SCurveTableOptions::SCurveTableOptions

Source/Editor/UnrealEd/Private/SCurveTableOptions.cpp, строка 34 · function

```
SCurveTableOptions::SCurveTableOptions()
```

AST · строки 34–37

```
35 Пустое тело функции.
```

<a id="sym-1132349"></a>

## SCurveTableOptions::Construct

Source/Editor/UnrealEd/Private/SCurveTableOptions.cpp, строка 39 · function

```
void SCurveTableOptions::Construct(const FArguments & InArgs)
```

AST · строки 39–131

```
41 Записывает в OnCancelClicked значение InArgs._OnCancelClicked
42 Записывает в OnCreateClicked значение InArgs._OnCreateClicked
46 Вызывает CurveInterpModes.Add( MakeShareable( new ERichCurveInterpMode(ERichCurveInterpMode::RCIM_Constant) ) )
47 Вызывает CurveInterpModes.Add( MakeShareable( new ERichCurveInterpMode(ERichCurveInterpMode::RCIM_Linear) ) )
48 Вызывает CurveInterpModes.Add( MakeShareable( new ERichCurveInterpMode(ERichCurveInterpMode::RCIM_Cubic) ) )
51 Записывает в SelectedInterpMode значение ERichCurveInterpMode::RCIM_Linear
54 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(16.f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("ChooseCurveInterpolationType", "Choose Curve Interpolation Type:")) ] +SVerticalBox::Slot() .Padding(0.f, 8.f, 0.f, 0.f) .AutoHeight() [ SNew(SComboBox<CurveInterpModePtr>) .OptionsSource( &CurveInterpModes ) .OnGenerateWidget_Lambda( [this] (CurveInterpModePtr Item) { return SNew(STextBlock).Text( this->GetCurveTypeText(*Item) ); }) .OnSelectionChanged_Lambda( [this] (CurveInterpModePtr Item, ESelectInfo::Type InSelectInfo) { if (Item.IsValid()) { SelectedInterpMode = *Item; } }) [ SNew(STextBlock) .Text_Lambda([this] () { return GetCurveTypeText(SelectedInterpMode);}) ] ] +SVerticalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(0.f, 8.f, 0.f, 0.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SPrimaryButton) .Text(LOCTEXT("CreateCurveTable", "Create Curve Table")) .OnClicked_Lambda( [this] () { if (OnCreateClicked.IsBound()) { OnCreateClicked.Execute(SelectedInterpMode); } return FReply::Handled(); }) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(16.f, 0.f, 0.f, 0.f) [ SNew(SButton) .Text(LOCTEXT("Cancel", "Cancel")) .HAlign(HAlign_Center) .OnClicked_Lambda( [this] () { if (OnCancelClicked.IsBound()) { OnCancelClicked.Execute(); } return FReply::Handled(); }) ] ] ] ]
```

<a id="sym-1132350"></a>

## SCurveTableOptions::Construct::__anone78c98810102

Source/Editor/UnrealEd/Private/SCurveTableOptions.cpp, строка 76 · function

```
SCurveTableOptions::Construct::__anone78c98810102(CurveInterpModePtr Item)
```

Лямбда AST · строки 76–78

```
76 Захват лямбды — [this]
77 Возвращает SNew(STextBlock).Text( this->GetCurveTypeText(*Item) )
```

<a id="sym-1132351"></a>

## SCurveTableOptions::Construct::__anone78c98810202

Source/Editor/UnrealEd/Private/SCurveTableOptions.cpp, строка 80 · function

```
SCurveTableOptions::Construct::__anone78c98810202(CurveInterpModePtr Item, ESelectInfo::Type InSelectInfo)
```

Лямбда AST · строки 80–85

```
79 Захват лямбды — [this]
81 Если (Item.IsValid())
83   Записывает в SelectedInterpMode значение *Item
```

<a id="sym-1132352"></a>

## SCurveTableOptions::Construct::__anone78c98810302

Source/Editor/UnrealEd/Private/SCurveTableOptions.cpp, строка 88 · function

```
SCurveTableOptions::Construct::__anone78c98810302()
```

Лямбда AST · строки 88–88

```
88 Захват лямбды — [this]
88 Возвращает GetCurveTypeText(SelectedInterpMode)
```

<a id="sym-1132353"></a>

## SCurveTableOptions::Construct::__anone78c98810402

Source/Editor/UnrealEd/Private/SCurveTableOptions.cpp, строка 104 · function

```
SCurveTableOptions::Construct::__anone78c98810402()
```

Лямбда AST · строки 104–110

```
104 Захват лямбды — [this]
105 Если (OnCreateClicked.IsBound())
107   Вызывает OnCreateClicked.Execute(SelectedInterpMode)
109 Возвращает FReply::Handled()
```

<a id="sym-1132354"></a>

## SCurveTableOptions::Construct::__anone78c98810502

Source/Editor/UnrealEd/Private/SCurveTableOptions.cpp, строка 120 · function

```
SCurveTableOptions::Construct::__anone78c98810502()
```

Лямбда AST · строки 120–126

```
120 Захват лямбды — [this]
121 Если (OnCancelClicked.IsBound())
123   Вызывает OnCancelClicked.Execute()
125 Возвращает FReply::Handled()
```

<a id="sym-1132355"></a>

## SCurveTableOptions::GetCurveTypeText

Source/Editor/UnrealEd/Private/SCurveTableOptions.cpp, строка 133 · function

```
FText SCurveTableOptions::GetCurveTypeText(const ERichCurveInterpMode & Item) const
```

AST · строки 133–152

```
135 Объявляет — FString EnumString;
136 Выбор ветви — switch(Item)
138   Ветка ERichCurveInterpMode::RCIM_Constant
139     Записывает в EnumString значение TEXT("Constant")
140     Выходит из ближайшего цикла или switch — break;
142   Ветка ERichCurveInterpMode::RCIM_Linear
143     Записывает в EnumString значение TEXT("Linear")
144     Выходит из ближайшего цикла или switch — break;
146   Ветка ERichCurveInterpMode::RCIM_Cubic
147     Записывает в EnumString значение TEXT("Cubic")
148     Выходит из ближайшего цикла или switch — break;
151 Возвращает FText::FromString(EnumString)
```

<a id="sym-1132356"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/UnrealEd/Private/SCurveTableOptions.h, строка 16 · prototype

```
DECLARE_DELEGATE_OneParam(FOnCreateCurveTable,ERichCurveInterpMode)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCreateCurveTable,ERichCurveInterpMode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1132357"></a>

## DECLARE_DELEGATE

Source/Editor/UnrealEd/Private/SCurveTableOptions.h, строка 18 · prototype

```
DECLARE_DELEGATE(FOnCancelCurveTable)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCancelCurveTable). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1132358"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/UnrealEd/Private/SCurveTableOptions.h, строка 20 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCurveTableOptions,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1132359"></a>

## SCurveTableOptions::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Private/SCurveTableOptions.h, строка 32 · function

```
SCurveTableOptions::SLATE_BEGIN_ARGS(SCurveTableOptions)
```

AST · строки 32–33

```
33 Пустое тело функции.
```

<a id="sym-1132360"></a>

## SCurveTableOptions::SLATE_EVENT

Source/Editor/UnrealEd/Private/SCurveTableOptions.h, строка 34 · prototype

```
SCurveTableOptions::SLATE_EVENT(FOnCreateCurveTable,OnCreateClicked)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1132361"></a>

## SCurveTableOptions::SCurveTableOptions

Source/Editor/UnrealEd/Private/SCurveTableOptions.h, строка 41 · prototype

```
SCurveTableOptions::SCurveTableOptions()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132348)

<a id="sym-1132362"></a>

## SCurveTableOptions::GetCurveTypeText

Source/Editor/UnrealEd/Private/SCurveTableOptions.h, строка 45 · prototype

```
FText SCurveTableOptions::GetCurveTypeText(const ERichCurveInterpMode & InterMode) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132355)

<a id="sym-1132363"></a>

## SDeleteReferencedActorDialog::Construct

Source/Editor/UnrealEd/Private/SDeleteReferencedActorDialog.cpp, строка 20 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SDeleteReferencedActorDialog::Construct(const FArguments & InArgs)
```

AST · строки 20–170

```
22 Записывает в ActorLabel значение InArgs._ActorToDeleteLabel
23 Записывает в ReferenceTypes значение InArgs._ReferenceTypes
24 Записывает в bShowApplyToAll значение InArgs._ShowApplyToAll
25 Записывает в ActorReferencers значение InArgs._Referencers
27 Объявляет — constexpr uint32 Width = 600;
28 Объявляет — constexpr uint32 MaxReferencersListHeight = 200;
30 Вызывает CreateMessage()
32 Объявляет — const TSharedRef<SScrollBar> HorizontalScrollBar = SNew(SScrollBar) .Orientation(Orient_Horizontal);
35 Объявляет — const TSharedRef<SScrollBar> VerticalScrollBar = SNew(SScrollBar) .Orientation(Orient_Vertical);
38 Вызывает SCustomDialog::Construct(SCustomDialog::FArguments() .RootPadding(16.f) .HAlignContent(HAlign_Fill) .VAlignContent(VAlign_Fill) .IconDesiredSizeOverride(FVector2D(24.f, 24.f)) .HAlignIcon(HAlign_Left) .VAlignIcon(VAlign_Top) .ContentAreaPadding(FMargin(8.f, 0.f, 0.f, 0.f)) .ButtonAreaPadding(FMargin(0.f, 32.f, 0.f, 0.f)) .Icon(FAppStyle::Get().GetBrush("Icons.WarningWithColor.Large")) .Title(LOCTEXT("ConfirmDeleteActorMessageTitle", "Delete Referenced Actor")) .Buttons({ SCustomDialog::FButton(LOCTEXT("ConfirmDeleteActorMessage_ButtonDelete", "Delete")).SetPrimary(true) , SCustomDialog::FButton(LOCTEXT("ConfirmDeleteActorMessage_ButtonCancel", "Cancel")), }) .Content() [ SNew(SBox) .MinDesiredWidth(Width) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 4.0f)) .FillHeight(1.0f) [ SNew(STextBlock) .Text(Message) ] + SVerticalBox::Slot() .Padding(FMargin(0.0f, 4.0f)) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .AutoHeight() [ SNew(SBox) .MaxDesiredWidth(Width) .MaxDesiredHeight(MaxReferencersListHeight) .Visibility(this, &SDeleteReferencedActorDialog::GetReferencersListVisibility) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SScrollBox) .ExternalScrollbar(HorizontalScrollBar) .Orientation(Orient_Horizontal) + SScrollBox::Slot() .FillSize(1.0) [ SNew(SScrollBox) .ExternalScrollbar(VerticalScrollBar) .Orientation(Orient_Vertical) + SScrollBox::Slot() .HAlign(HAlign_Fill) .FillSize(1.0) [ SNew(SListView<TSharedPtr<FText>>) .ListItemsSource(&ActorReferencers) .SelectionMode(ESelectionMode::None) .OnGenerateRow(this, &SDeleteReferencedActorDialog::OnGenerateRow) ] ] ] + SHorizontalBox::Slot() .AutoWidth() [ VerticalScrollBar ] ] + SVerticalBox::Slot() .AutoHeight() [ HorizontalScrollBar ] ] ] + SVerticalBox::Slot() .Padding(FMargin(0.0f, 8.0f, 0.0f, 2.0f)) .FillHeight(1.0f) .HAlign(HAlign_Fill) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(FText::FromString(TEXT("Delete it anyway?"))) ] ] ] ] .BeforeButtons() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SDeleteReferencedActorDialog::OnCopyMessageClicked) .ToolTipText(NSLOCTEXT("SChoiceDialog", "CopyMessageTooltip", "Copy the text in this message to the clipboard (CTRL+C)")) .ContentPadding(2.0f) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Clipboard")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(16.f, 0.f, 0.f, 0.f)) [ SNew(SCheckBox) .IsChecked(ECheckBoxState::Unchecked) .OnCheckStateChanged(this, &SDeleteReferencedActorDialog::OnApplyToAllCheckboxStateChanged) .Visibility(this, &SDeleteReferencedActorDialog::GetApplyToAllCheckboxVisibility) [ SNew(STextBlock) .WrapTextAt(615.0f) .Text(LOCTEXT("ApplyToAllLabel", "Apply to All")) ] ] ] )
```

<a id="sym-1132364"></a>

## SDeleteReferencedActorDialog::CreateMessage

Source/Editor/UnrealEd/Private/SDeleteReferencedActorDialog.cpp, строка 174 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SDeleteReferencedActorDialog::CreateMessage()
```

AST · строки 174–213

```
176 Записывает в Message значение FText()
178 Если (EnumHasAllFlags(ReferenceTypes, EDeletedActorReferenceTypes::All))
180   Записывает в Message значение FText::Format(LOCTEXT("ConfirmDeleteActorReferenceByScriptActorAndGroup", "Actor '{0}' is referenced by the Level Blueprint by the following other actors or assets and group:") , FText::FromString(ActorLabel))
183 Иначе
183   Если (EnumHasAllFlags(ReferenceTypes, EDeletedActorReferenceTypes::LevelAndActorOrAsset))
185     Записывает в Message значение FText::Format(LOCTEXT("ConfirmDeleteActorReferenceByScriptAndActor", "Actor '{0}' is referenced by the Level Blueprint and by the following other actors or assets:") , FText::FromString(ActorLabel))
188   Иначе
188     Если (EnumHasAllFlags(ReferenceTypes, EDeletedActorReferenceTypes::GroupAndActorOrAsset))
190       Записывает в Message значение FText::Format(LOCTEXT("ConfirmDeleteActorReferenceByGroupAndActor", "Actor '{0}' is referenced by the following other actors or assets and group:") , FText::FromString(ActorLabel))
193     Иначе
193       Если (EnumHasAllFlags(ReferenceTypes, EDeletedActorReferenceTypes::LevelAndGroup))
195         Записывает в Message значение FText::Format(LOCTEXT("ConfirmDeleteActorReferenceByGroup", "Actor '{0}' is referenced by the Level Blueprint and by the following group:") , FText::FromString(ActorLabel))
198       Иначе
198         Если (EnumHasAllFlags(ReferenceTypes, EDeletedActorReferenceTypes::ActorOrAsset))
200           Записывает в Message значение FText::Format(LOCTEXT("ConfirmDeleteActorReferenceByActor", "Actor '{0}' is referenced by the following other actors or assets:") , FText::FromString(ActorLabel))
203         Иначе
203           Если (EnumHasAllFlags(ReferenceTypes, EDeletedActorReferenceTypes::Group))
205             Записывает в Message значение FText::Format(LOCTEXT("ConfirmDeleteActorReferencedByGroup", "Actor '{0}' is in the following group:") , FText::FromString(ActorLabel))
208           Иначе
208             Если (EnumHasAllFlags(ReferenceTypes, EDeletedActorReferenceTypes::LevelBlueprint))
210               Записывает в Message значение FText::Format(LOCTEXT("ConfirmDeleteActorReferenceByScript", "Actor '{0}' is referenced by the Level Blueprint.") , FText::FromString(ActorLabel))
```

<a id="sym-1132365"></a>

## SDeleteReferencedActorDialog::OnApplyToAllCheckboxStateChanged

Source/Editor/UnrealEd/Private/SDeleteReferencedActorDialog.cpp, строка 215 · function

```
void SDeleteReferencedActorDialog::OnApplyToAllCheckboxStateChanged(ECheckBoxState InCheckBoxState)
```

AST · строки 215–218

```
217 Записывает в bApplyToAll значение InCheckBoxState == ECheckBoxState::Checked
```

<a id="sym-1132366"></a>

## SDeleteReferencedActorDialog::GetApplyToAllCheckboxVisibility

Source/Editor/UnrealEd/Private/SDeleteReferencedActorDialog.cpp, строка 220 · function

```
EVisibility SDeleteReferencedActorDialog::GetApplyToAllCheckboxVisibility() const
```

Выбирает возвращаемое выражение по условию bShowApplyToAll. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Hidden.

AST · строки 220–223

```
222 Возвращает bShowApplyToAll ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1132367"></a>

## SDeleteReferencedActorDialog::GetReferencersListVisibility

Source/Editor/UnrealEd/Private/SDeleteReferencedActorDialog.cpp, строка 225 · function

```
EVisibility SDeleteReferencedActorDialog::GetReferencersListVisibility() const
```

AST · строки 225–228

```
227 Возвращает ReferenceTypes == EDeletedActorReferenceTypes::LevelBlueprint ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1132368"></a>

## SDeleteReferencedActorDialog::OnKeyDown

Source/Editor/UnrealEd/Private/SDeleteReferencedActorDialog.cpp, строка 230 · function

```
FReply SDeleteReferencedActorDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 230–239

```
232 Если (InKeyEvent.GetKey() == EKeys::C && InKeyEvent.IsControlDown())
234   Вызывает CopyMessageToClipboard()
235   Возвращает FReply::Handled()
238 Возвращает FReply::Unhandled()
```

<a id="sym-1132369"></a>

## SDeleteReferencedActorDialog::CopyMessageToClipboard

Source/Editor/UnrealEd/Private/SDeleteReferencedActorDialog.cpp, строка 241 · function

```
void SDeleteReferencedActorDialog::CopyMessageToClipboard()
```

AST · строки 241–255

```
243 Объявляет — FString ClipboardMessage = Message.ToString() + LINE_TERMINATOR;
244 Перебор — for (const TSharedPtr<FText>& Referencer : ActorReferencers)
246   Если (Referencer)
248     Обновляет ClipboardMessage операцией += с + TEXT("\t") + Referencer->ToString() + LINE_TERMINATOR
252 Обновляет ClipboardMessage операцией += с LINE_TERMINATOR + LOCTEXT("ConfirmDeleteMessageDeleteAnyway", "Delete it anyway?").ToString()
254 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardMessage)
```

<a id="sym-1132370"></a>

## SDeleteReferencedActorDialog::OnCopyMessageClicked

Source/Editor/UnrealEd/Private/SDeleteReferencedActorDialog.cpp, строка 257 · function

```
FReply SDeleteReferencedActorDialog::OnCopyMessageClicked()
```

AST · строки 257–261

```
259 Вызывает CopyMessageToClipboard()
260 Возвращает FReply::Handled()
```

<a id="sym-1132371"></a>

## SDeleteReferencedActorDialog::OnGenerateRow

Source/Editor/UnrealEd/Private/SDeleteReferencedActorDialog.cpp, строка 263 · function

```
TSharedRef<ITableRow> SDeleteReferencedActorDialog::OnGenerateRow(TSharedPtr<FText> InText,const TSharedRef<STableViewBase> & InTableView)
```

AST · строки 263–279

```
265 Возвращает SNew(STableRow<TSharedPtr<FText>>, InTableView) .Padding(FMargin(4.0f)) .Content() [ SNew(SBox) .VAlign(VAlign_Center) .MaxDesiredHeight(16.0f) .Padding(1.0f) [ SNew(STextBlock) .Justification(ETextJustify::Left) .Text(*InText.Get()) ] ]
```

<a id="sym-1132372"></a>

## SDeleteReferencedActorDialog::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Private/SDeleteReferencedActorDialog.h, строка 33 · function

```
SDeleteReferencedActorDialog::SLATE_BEGIN_ARGS(SDeleteReferencedActorDialog)
```

AST · строки 33–37

```
34 Инициализирует — : _ShowApplyToAll(false) , _ReferenceTypes(EDeletedActorReferenceTypes::None)
36 Пустое тело функции.
```

<a id="sym-1132373"></a>

## SDeleteReferencedActorDialog::SLATE_ARGUMENT

Source/Editor/UnrealEd/Private/SDeleteReferencedActorDialog.h, строка 39 · prototype

```
SDeleteReferencedActorDialog::SLATE_ARGUMENT(bool,ShowApplyToAll)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1132374"></a>

## SDeleteReferencedActorDialog::OnKeyDown

Source/Editor/UnrealEd/Private/SDeleteReferencedActorDialog.h, строка 48 · prototype

```
FReply SDeleteReferencedActorDialog::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132368)

<a id="sym-1132375"></a>

## SDeleteReferencedActorDialog::GetApplyToAll

Source/Editor/UnrealEd/Private/SDeleteReferencedActorDialog.h, строка 50 · function

```
bool SDeleteReferencedActorDialog::GetApplyToAll() const
```

AST · строки 50–50

```
50 Возвращает bApplyToAll
```

<a id="sym-1132376"></a>

## SDeleteReferencedActorDialog::CreateMessage

Source/Editor/UnrealEd/Private/SDeleteReferencedActorDialog.h, строка 53 · prototype

```
void SDeleteReferencedActorDialog::CreateMessage()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 30](symbols-1133.md#sym-1132363)

<a id="sym-1132377"></a>

## SDeleteReferencedActorDialog::OnApplyToAllCheckboxStateChanged

Source/Editor/UnrealEd/Private/SDeleteReferencedActorDialog.h, строка 54 · prototype

```
void SDeleteReferencedActorDialog::OnApplyToAllCheckboxStateChanged(ECheckBoxState InCheckBoxState)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132365)

<a id="sym-1132378"></a>

## SDeleteReferencedActorDialog::GetApplyToAllCheckboxVisibility

Source/Editor/UnrealEd/Private/SDeleteReferencedActorDialog.h, строка 55 · prototype

```
EVisibility SDeleteReferencedActorDialog::GetApplyToAllCheckboxVisibility() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132366)

<a id="sym-1132379"></a>

## SDeleteReferencedActorDialog::GetReferencersListVisibility

Source/Editor/UnrealEd/Private/SDeleteReferencedActorDialog.h, строка 56 · prototype

```
EVisibility SDeleteReferencedActorDialog::GetReferencersListVisibility() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132367)

<a id="sym-1132380"></a>

## SDeleteReferencedActorDialog::CopyMessageToClipboard

Source/Editor/UnrealEd/Private/SDeleteReferencedActorDialog.h, строка 57 · prototype

```
void SDeleteReferencedActorDialog::CopyMessageToClipboard()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132369)

<a id="sym-1132381"></a>

## SDeleteReferencedActorDialog::OnCopyMessageClicked

Source/Editor/UnrealEd/Private/SDeleteReferencedActorDialog.h, строка 58 · prototype

```
FReply SDeleteReferencedActorDialog::OnCopyMessageClicked()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132370)

<a id="sym-1132382"></a>

## SDeleteReferencedActorDialog::OnGenerateRow

Source/Editor/UnrealEd/Private/SDeleteReferencedActorDialog.h, строка 59 · prototype

```
TSharedRef<ITableRow> SDeleteReferencedActorDialog::OnGenerateRow(TSharedPtr<FText> InText,const TSharedRef<STableViewBase> & InTableView)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132371)

<a id="sym-1132383"></a>

## SEditorViewport::SEditorViewport

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 54 · function

```
SEditorViewport::SEditorViewport()
```

AST · строки 54–58

```
55 Инициализирует — : LastTickTime(0) , bInvalidated(false)
57 Пустое тело функции.
```

<a id="sym-1132384"></a>

## SEditorViewport::~SEditorViewport

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 60 · function

```
SEditorViewport::~SEditorViewport()
```

AST · строки 60–72

```
63 Вызывает Client.Reset()
65 Вызывает check( SceneViewport.IsUnique() )
67 Если (const TStrongObjectPtr<UModeManagerInteractiveToolsContext> ModeManagerInteractiveToolsContext = ModeManagerInteractiveToolsContextWeak.Pin())
70   Вызывает ModeManagerInteractiveToolsContext->OnBuildViewportInteractions().RemoveAll(this)
```

<a id="sym-1132385"></a>

## SEditorViewport::Construct

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 74 · function

```
void SEditorViewport::Construct(const FArguments & InArgs)
```

AST с фрагментами · строки 74–318

```
76 Вызывает CreatePreviewProfileController()
81 Операция — SAssignNew(ViewportWidget, SViewport) .ShowEffectWhenDisabled(false) .EnableGammaCorrection(false) // Scene rendering handles this .AddMetaData(InArgs.MetaData.Num() > 0 ? InArgs.MetaData[0] : MakeShareable(new FTagMetaData(TEXT("LevelEditorViewport")))) .ViewportSize(InArgs._ViewportSize) [ SAssignNew(ViewportOverlay, SOverlay) ]
91 Записывает в Client значение MakeEditorViewportClient()
93 Если (!Client->VisibilityDelegate.IsBound())
95   Вызывает Client->VisibilityDelegate.BindSP(this, &SEditorViewport::IsVisible)
98 Вызывает ensure(Client->Viewport == nullptr)
99 Записывает в SceneViewport значение FSceneViewport::Create(Client, ViewportWidget)
101 Если ( Client->IsRealtime() )
103   Записывает в ActiveTimerHandle значение RegisterActiveTimer( 0.f, FWidgetActiveTimerDelegate::CreateSP( this, &SEditorViewport::EnsureTick ) )
106 Записывает в CommandList значение MakeShareable( new FUICommandList )
108 Вызывает FEditorViewportCommands::Register()
109 Вызывает BindCommands()
112 Операция — ViewportOverlay->AddSlot() [ SNew(SBorder) .BorderImage(this, &SEditorViewport::OnGetViewportBorderBrush) .BorderBackgroundColor(this, &SEditorViewport::OnGetViewportBorderColorAndOpacity) .Visibility(this, &SEditorViewport::GetActiveBorderVisibility) .Padding(0.0f) .ShowEffectWhenDisabled(false) ]
124 Операция — ViewportOverlay->AddSlot() .VAlign(VAlign_Top) [ SNew(SBox) .Visibility(this, &SEditorViewport::OnGetFocusedViewportIndicatorVisibility) .MaxDesiredHeight(1.0f) .MinDesiredHeight(1.0f) [ CreateViewportIndicatorWidget( TAttribute<EVisibility>::CreateSP(this, &SEditorViewport::OnGetFocusedViewportIndicatorVisibility) ).ToSharedRef() ] ]
139 Объявляет — TSharedPtr<SVerticalBox> VerticalBox;
141 Операция — ChildSlot [ SAssignNew(VerticalBox, SVerticalBox) ]
150 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedPtr<SWidget> OldViewportToolbar = MakeViewportToolbar();
152 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS TSharedPtr<SWidget> NewViewportToolbar = BuildViewportToolbar();
160 Если (TSharedPtr<SWidget> ExpectedChild = AutoUpgradeWidgetChild.Pin())
162   Если (!NewViewportToolbar && OldViewportToolbar)
165     Если (OldViewportToolbar->GetChildren()->Num() == 1 && OldViewportToolbar->GetChildren()->GetChildAt(0) == ExpectedChild)
167       Записывает в bLegacyToolbarIsAutomaticallyUpgradable значение true
168       Записывает в NewViewportToolbar значение OldViewportToolbar
171   Иначе
171     Если (NewViewportToolbar && !OldViewportToolbar)
175       Если (NewViewportToolbar->GetChildren()->Num() == 1 && NewViewportToolbar->GetChildren()->GetChildAt(0) == ExpectedChild)
177         Записывает в bLegacyToolbarIsAutomaticallyUpgradable значение true
178         Записывает в OldViewportToolbar значение NewViewportToolbar
183 Если (OldViewportToolbar)
185   Объявляет — const bool bHasNewViewportToolbar = NewViewportToolbar.IsValid();
188   Операция — ViewportOverlay->AddSlot() .VAlign(VAlign_Top) [ SNew(SBox) .Visibility_Lambda( [bHasNewViewportToolbar]() -> EVisibility { // Always show the old viewport toolbar if there is no new one. if (!bHasNewViewportToolbar) { return EVisibility::Visible; } PRAGMA_DISABLE_DEPRECATION_WARNINGS return UE::UnrealEd::ShowOldViewportToolbars() ? EVisibility::Visible: EVisibility::Collapsed; PRAGMA_ENABLE_DEPRECATION_WARNINGS } ) [ OldViewportToolbar.ToSharedRef() ] ]
214 Если (NewViewportToolbar)
216   Объявляет — const bool bHasOldViewportToolbar = OldViewportToolbar.IsValid();
219   Операция — VerticalBox->AddSlot() .AutoHeight() [ SNew(SBox) .Visibility_Lambda( [bHasOldViewportToolbar, bHasLegacyUpgradedToolbar = bLegacyToolbarIsAutomaticallyUpgradable]() -> EVisibility { // Always show the new viewport toolbar if there is no old one. if (!bHasOldViewportToolbar) { return EVisibility::Visible; } // In the case of the old toolbar being upgraded, don't show it twice PRAGMA_DISABLE_DEPRECATION_WARNINGS return (UE::UnrealEd::ShowNewViewportToolbars() && (!bHasLegacyUpgradedToolbar || !UE::UnrealEd::ShowOldViewportToolbars())) ? EVisibility::Visible: EVisibility::Collapsed; PRAGMA_ENABLE_DEPRECATION_WARNINGS } ) [ NewViewportToolbar.ToSharedRef() ] ]
247 Объявляет — bool bIsMainViewport = false;
248 Объявляет — float MainViewportX = 0;
249 Объявляет — float MainViewportY = 0;
250 Объявляет — TSharedPtr<FEditorViewportClient> EditorViewportClient = GetViewportClient();
251 Если (EditorViewportClient.IsValid())
253   Если (EditorViewportClient->IsLevelEditorClient())
255     Объявляет — const FLevelEditorViewportClient* LevelClient = static_cast<FLevelEditorViewportClient*>(EditorViewportClient.Get());
256     Если (LevelClient->IsPerspective())
258       Записывает в bIsMainViewport значение true
261     Если (LevelClient->Viewport != nullptr)
263       Записывает в MainViewportX значение LevelClient->Viewport->GetSizeXY().X
264       Записывает в MainViewportY значение LevelClient->Viewport->GetSizeXY().Y
270 Операция — VerticalBox->AddSlot() [ SNew(SGlobalPlayWorldActions) [ SAssignNew(ViewportAspectRatioManager, SEditorViewportGridPanel) .ViewportWidget(ViewportWidget) ] ]
280 Если (TSharedPtr<SWidget> DepthBarWidget = BuildViewportDepthBar())
282   Операция — ViewportOverlay->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) [ SNew(SBox) .Padding(0.0f, 100.0f, 6.0f, 100.0f) .Visibility(this, &SEditorViewport::OnGetDepthBarVisibility) [ DepthBarWidget.ToSharedRef() ] ]
295 Вызывает PopulateViewportOverlays(ViewportOverlay.ToSharedRef())
304 Вызывает GetViewportClient()->RequestUpdateDPIScale()
306 Если (UModeManagerInteractiveToolsContext* const ModeManagerInteractiveToolsContext = GetModeManagerInteractiveToolsContext())
311   Записывает в ModeManagerInteractiveToolsContextWeak значение ModeManagerInteractiveToolsContext
312   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ModeManagerInteractiveToolsContext->OnBuildViewportInteractions().AddSP( this, &SEditorViewport::OnRegisterViewportInteractions );
316   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1132386"></a>

## SEditorViewport::Construct::__anonf47c7d2f0102

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 194 · function

```
EVisibility SEditorViewport::Construct::__anonf47c7d2f0102()
```

Лямбда AST с фрагментами · строки 194–204

```
193 Захват лямбды — [bHasNewViewportToolbar]
196 Если (!bHasNewViewportToolbar)
198   Возвращает EVisibility::Visible
201 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return UE::UnrealEd::ShowOldViewportToolbars() ? EVisibility::Visible: EVisibility::Collapsed;
203 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1132387"></a>

## SEditorViewport::Construct::__anonf47c7d2f0202

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 225 · function

```
EVisibility SEditorViewport::Construct::__anonf47c7d2f0202()
```

Лямбда AST с фрагментами · строки 225–235

```
224 Захват лямбды — [bHasOldViewportToolbar, bHasLegacyUpgradedToolbar = bLegacyToolbarIsAutomaticallyUpgradable]
227 Если (!bHasOldViewportToolbar)
229   Возвращает EVisibility::Visible
232 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return (UE::UnrealEd::ShowNewViewportToolbars() && (!bHasLegacyUpgradedToolbar || !UE::UnrealEd::ShowOldViewportToolbars())) ? EVisibility::Visible: EVisibility::Collapsed;
234 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1132388"></a>

## SEditorViewport::OnKeyDown

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 320 · function

```
FReply SEditorViewport::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 320–331

```
322 Объявляет — FReply Reply = FReply::Unhandled();
323 Если ( CommandList->ProcessCommandBindings( InKeyEvent ) )
325   Записывает в Reply значение FReply::Handled()
326   Вызывает Client->Invalidate()
329 Возвращает Reply
```

<a id="sym-1132389"></a>

## SEditorViewport::SupportsKeyboardFocus

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 333 · function

```
bool SEditorViewport::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 333–336

```
335 Возвращает true
```

<a id="sym-1132390"></a>

## SEditorViewport::OnFocusReceived

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 338 · function

```
FReply SEditorViewport::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 338–342

```
341 Возвращает FReply::Handled().SetUserFocus(ViewportWidget.ToSharedRef(), InFocusEvent.GetCause())
```

<a id="sym-1132391"></a>

## SEditorViewport::Tick

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 344 · function

```
void SEditorViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 344–355

```
346 Записывает в LastTickTime значение FPlatformTime::Seconds()
348 Если (!bShowDepthBar && Client->IsOrtho() && (Client->GetOrthographicNearPlaneOverride().IsSet() || Client->GetOrthographicFarPlaneOverride().IsSet()))
351   Записывает в bShowDepthBar значение true
354 Записывает в bHasSpaceForDepthBar значение AllottedGeometry.GetLocalSize().Y >= CVarEditorViewportDepthBarMinSpace.GetValueOnGameThread()
```

<a id="sym-1132392"></a>

## SEditorViewport::AddOverlayWidget

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 357 · function

```
void SEditorViewport::AddOverlayWidget(TSharedRef<SWidget> OverlaidWidget,int32 ZOrder)
```

AST · строки 357–366

```
359 Если (ViewportOverlay.IsValid())
361   Операция — ViewportOverlay->AddSlot(ZOrder) [ OverlaidWidget ]
```

<a id="sym-1132393"></a>

## SEditorViewport::RemoveOverlayWidget

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 368 · function

```
void SEditorViewport::RemoveOverlayWidget(TSharedRef<SWidget> OverlaidWidget)
```

AST · строки 368–374

```
370 Если (ViewportOverlay.IsValid())
372   Вызывает ViewportOverlay->RemoveSlot(OverlaidWidget)
```

<a id="sym-1132394"></a>

## SEditorViewport::BindCommands

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 376 · function

```
void SEditorViewport::BindCommands()
```

AST · строки 376–812

```
378 Объявляет — FUICommandList& CommandListRef = *CommandList;
380 Объявляет — const FEditorViewportCommands& Commands = FEditorViewportCommands::Get();
382 Объявляет — TSharedRef<FEditorViewportClient> ClientRef = Client.ToSharedRef();
384 Вызывает CommandListRef.MapAction( Commands.ToggleRealTime, FExecuteAction::CreateSP( this, &SEditorViewport::OnToggleRealtime ), FCanExecuteAction::CreateSP(this, &SEditorViewport::CanToggleRealtime), FIsActionChecked::CreateSP(this, &SEditorViewport::IsRealtime))
390 Вызывает CommandListRef.MapAction( Commands.ToggleStats, FExecuteAction::CreateSP( this, &SEditorViewport::OnToggleStats ), FCanExecuteAction(), FIsActionChecked::CreateSP(ClientRef, &FEditorViewportClient::ShouldShowStats))
396 Вызывает CommandListRef.MapAction( Commands.ToggleFPS, FExecuteAction::CreateSP(this, &SEditorViewport::ToggleStatCommand, FString("FPS")), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SEditorViewport::IsStatCommandVisible, FString("FPS")))
402 Вызывает CommandListRef.MapAction( Commands.IncrementPositionGridSize, FExecuteAction::CreateSP( this, &SEditorViewport::OnIncrementPositionGridSize ) )
407 Вызывает CommandListRef.MapAction( Commands.DecrementPositionGridSize, FExecuteAction::CreateSP( this, &SEditorViewport::OnDecrementPositionGridSize ) )
412 Вызывает CommandListRef.MapAction( Commands.IncrementRotationGridSize, FExecuteAction::CreateSP( this, &SEditorViewport::OnIncrementRotationGridSize ) )
417 Вызывает CommandListRef.MapAction( Commands.DecrementRotationGridSize, FExecuteAction::CreateSP( this, &SEditorViewport::OnDecrementRotationGridSize ) )
422 Вызывает CommandListRef.MapAction( Commands.Perspective, FExecuteAction::CreateSP( ClientRef, &FEditorViewportClient::SetViewportType, LVT_Perspective ), FCanExecuteAction(), FIsActionChecked::CreateSP(ClientRef, &FEditorViewportClient::IsActiveViewportType, LVT_Perspective))
428 Вызывает CommandListRef.MapAction( Commands.Front, FExecuteAction::CreateSP( ClientRef, &FEditorViewportClient::SetViewportType, LVT_OrthoFront ), FCanExecuteAction(), FIsActionChecked::CreateSP(ClientRef, &FEditorViewportClient::IsActiveViewportType, LVT_OrthoFront))
434 Вызывает CommandListRef.MapAction( Commands.Left, FExecuteAction::CreateSP(ClientRef, &FEditorViewportClient::SetViewportType, LVT_OrthoLeft), FCanExecuteAction(), FIsActionChecked::CreateSP(ClientRef, &FEditorViewportClient::IsActiveViewportType, LVT_OrthoLeft))
440 Вызывает CommandListRef.MapAction( Commands.Top, FExecuteAction::CreateSP( ClientRef, &FEditorViewportClient::SetViewportType, LVT_OrthoTop ), FCanExecuteAction(), FIsActionChecked::CreateSP(ClientRef, &FEditorViewportClient::IsActiveViewportType, LVT_OrthoTop))
446 Вызывает CommandListRef.MapAction( Commands.Back, FExecuteAction::CreateSP(ClientRef, &FEditorViewportClient::SetViewportType, LVT_OrthoBack), FCanExecuteAction(), FIsActionChecked::CreateSP(ClientRef, &FEditorViewportClient::IsActiveViewportType, LVT_OrthoBack))
452 Вызывает CommandListRef.MapAction( Commands.Right, FExecuteAction::CreateSP(ClientRef, &FEditorViewportClient::SetViewportType, LVT_OrthoRight), FCanExecuteAction(), FIsActionChecked::CreateSP(ClientRef, &FEditorViewportClient::IsActiveViewportType, LVT_OrthoRight))
458 Вызывает CommandListRef.MapAction( Commands.Bottom, FExecuteAction::CreateSP(ClientRef, &FEditorViewportClient::SetViewportType, LVT_OrthoBottom), FCanExecuteAction(), FIsActionChecked::CreateSP(ClientRef, &FEditorViewportClient::IsActiveViewportType, LVT_OrthoBottom))
464 Вызывает CommandListRef.MapAction( Commands.Next, FExecuteAction::CreateSP(ClientRef, &FEditorViewportClient::RotateViewportType), FCanExecuteAction(), FIsActionChecked::CreateSP(ClientRef, &FEditorViewportClient::IsActiveViewportTypeInRotation))
470 Вызывает CommandListRef.MapAction( Commands.ScreenCapture, FExecuteAction::CreateSP( this, &SEditorViewport::OnScreenCapture ), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SEditorViewport::DoesAllowScreenCapture) )
477 Вызывает CommandListRef.MapAction( Commands.ScreenCaptureForProjectThumbnail, FExecuteAction::CreateSP( this, &SEditorViewport::OnScreenCaptureForProjectThumbnail ), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SEditorViewport::DoesAllowScreenCapture) )
485 Вызывает CommandListRef.MapAction( Commands.SelectMode, FExecuteAction::CreateSP(ClientRef, &FEditorViewportClient::SetWidgetMode, UE::Widget::WM_None), FCanExecuteAction::CreateSP(ClientRef, &FEditorViewportClient::CanSetWidgetMode, UE::Widget::WM_None), FIsActionChecked::CreateSP(this, &SEditorViewport::IsWidgetModeActive, UE::Widget::WM_None) )
492 Вызывает CommandListRef.MapAction( Commands.TranslateMode, FExecuteAction::CreateSP( ClientRef, &FEditorViewportClient::SetWidgetMode, UE::Widget::WM_Translate ), FCanExecuteAction::CreateSP( ClientRef, &FEditorViewportClient::CanSetWidgetMode, UE::Widget::WM_Translate ), FIsActionChecked::CreateSP( this, &SEditorViewport::IsWidgetModeActive, UE::Widget::WM_Translate ) )
499 Вызывает CommandListRef.MapAction( Commands.RotateMode, FExecuteAction::CreateSP( ClientRef, &FEditorViewportClient::SetWidgetMode, UE::Widget::WM_Rotate ), FCanExecuteAction::CreateSP( ClientRef, &FEditorViewportClient::CanSetWidgetMode, UE::Widget::WM_Rotate ), FIsActionChecked::CreateSP( this, &SEditorViewport::IsWidgetModeActive, UE::Widget::WM_Rotate ) )
507 Вызывает CommandListRef.MapAction( Commands.ScaleMode, FExecuteAction::CreateSP( ClientRef, &FEditorViewportClient::SetWidgetMode, UE::Widget::WM_Scale ), FCanExecuteAction::CreateSP( ClientRef, &FEditorViewportClient::CanSetWidgetMode, UE::Widget::WM_Scale ), FIsActionChecked::CreateSP( this, &SEditorViewport::IsWidgetModeActive, UE::Widget::WM_Scale ) )
514 Вызывает CommandListRef.MapAction( Commands.TranslateRotateMode, FExecuteAction::CreateSP( ClientRef, &FEditorViewportClient::SetWidgetMode, UE::Widget::WM_TranslateRotateZ ), FCanExecuteAction::CreateSP( ClientRef, &FEditorViewportClient::CanSetWidgetMode, UE::Widget::WM_TranslateRotateZ ), FIsActionChecked::CreateSP( this, &SEditorViewport::IsWidgetModeActive, UE::Widget::WM_TranslateRotateZ ), FIsActionButtonVisible::CreateSP( this, &SEditorViewport::IsTranslateRotateModeVisible ) )
522 Вызывает CommandListRef.MapAction( Commands.TranslateRotate2DMode, FExecuteAction::CreateSP(ClientRef, &FEditorViewportClient::SetWidgetMode, UE::Widget::WM_2D), FCanExecuteAction::CreateSP(ClientRef, &FEditorViewportClient::CanSetWidgetMode, UE::Widget::WM_2D), FIsActionChecked::CreateSP(this, &SEditorViewport::IsWidgetModeActive, UE::Widget::WM_2D), FIsActionButtonVisible::CreateSP(this, &SEditorViewport::Is2DModeVisible) )
530 Вызывает CommandListRef.MapAction( Commands.ShrinkTransformWidget, FExecuteAction::CreateSP( ClientRef, &FEditorViewportClient::AdjustTransformWidgetSize, -1 ) )
535 Вызывает CommandListRef.MapAction( Commands.ExpandTransformWidget, FExecuteAction::CreateSP( ClientRef, &FEditorViewportClient::AdjustTransformWidgetSize, 1 ) )
540 Вызывает CommandListRef.MapAction( Commands.RelativeCoordinateSystem_World, FExecuteAction::CreateSP( ClientRef, &FEditorViewportClient::SetWidgetCoordSystemSpace, COORD_World ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SEditorViewport::IsCoordSystemActive, COORD_World ) )
547 Вызывает CommandListRef.MapAction( Commands.RelativeCoordinateSystem_Local, FExecuteAction::CreateSP( ClientRef, &FEditorViewportClient::SetWidgetCoordSystemSpace, COORD_Local ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SEditorViewport::IsCoordSystemActive, COORD_Local ) )
554 Вызывает CommandListRef.MapAction( Commands.RelativeCoordinateSystem_Parent, FExecuteAction::CreateSP(ClientRef, &FEditorViewportClient::SetWidgetCoordSystemSpace, COORD_Parent), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SEditorViewport::IsCoordSystemActive, COORD_Parent) )
561 Вызывает CommandListRef.MapAction( Commands.RelativeCoordinateSystem_Explicit, FExecuteAction::CreateSP(ClientRef, &FEditorViewportClient::SetWidgetCoordSystemSpace, COORD_Explicit), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SEditorViewport::IsCoordSystemActive, COORD_Explicit) )
568 Вызывает CommandListRef.MapAction( Commands.CycleTransformGizmos, FExecuteAction::CreateSP( this, &SEditorViewport::OnCycleWidgetMode ), FCanExecuteAction::CreateSP( ClientRef, &FEditorViewportClient::CanCycleWidgetMode ) )
574 Вызывает CommandListRef.MapAction( Commands.CycleTransformGizmoCoordSystem, FExecuteAction::CreateSP( this, &SEditorViewport::OnCycleCoordinateSystem ) )
579 Вызывает CommandListRef.MapAction( Commands.IncreaseGizmoSize, FExecuteAction::CreateSP( this, &SEditorViewport::OnIncreaseGizmoSize ), EUIActionRepeatMode::RepeatEnabled )
585 Вызывает CommandListRef.MapAction( Commands.DecreaseGizmoSize, FExecuteAction::CreateSP( this, &SEditorViewport::OnDecreaseGizmoSize ), EUIActionRepeatMode::RepeatEnabled )
591 Вызывает CommandListRef.MapAction( Commands.ResetGizmoSize, FExecuteAction::CreateSP( this, &SEditorViewport::OnResetGizmoSize ) )
596 Вызывает CommandListRef.MapAction( Commands.FocusViewportToSelection, FExecuteAction::CreateSP( this, &SEditorViewport::OnFocusViewportToSelection ) //FExecuteAction::CreateStatic( &FLevelEditorActionCallbacks::ExecuteExecCommand, FString( TEXT("CAMERA ALIGN ACTIVEVIEWPORTONLY") ) ) )
602 Объявляет — FUIAction FocusToAndClipAction = FExecuteAction::CreateSP( this, &SEditorViewport::OnFocusAndClipViewportToSelection );
603 Вызывает FocusToAndClipAction.IsActionVisibleDelegate.BindSP( this, &SEditorViewport::CanUseDepthBar )
605 Вызывает CommandListRef.MapAction(Commands.FocusAndClipViewportToSelection, FocusToAndClipAction)
607 Вызывает CommandListRef.MapAction( Commands.UseOrthographicClippingPlanes, FExecuteAction::CreateSP( this, &SEditorViewport::OnToggleUseDepthBar ), FCanExecuteAction::CreateSP( this, &SEditorViewport::CanUseDepthBar ), FIsActionChecked::CreateSP( this, &SEditorViewport::IsDepthBarActive ) )
614 Вызывает CommandListRef.MapAction( Commands.DismissOrthographicClippingPlanes, FExecuteAction::CreateSP( this, &SEditorViewport::DismissDepthBar ) )
619 Вызывает CommandListRef.MapAction( Commands.SurfaceSnapping, FExecuteAction::CreateStatic( &SEditorViewport::OnToggleSurfaceSnap ), FCanExecuteAction(), FIsActionChecked::CreateStatic( &SEditorViewport::OnIsSurfaceSnapEnabled ) )
626 Вызывает CommandListRef.MapAction( Commands.RotateToSurfaceNormal, FExecuteAction::CreateStatic( &SEditorViewport::OnToggleRotateToSurfaceNormal ), FCanExecuteAction(), FIsActionChecked::CreateStatic( &SEditorViewport::IsRotateToSurfaceNormalEnabled ) )
633 Вызывает CommandListRef.MapAction( (Client.IsValid() && Client->IsLevelEditorClient()) ? Commands.ToggleInGameExposure : Commands.ToggleAutoExposure, FExecuteAction::CreateSP( this, &SEditorViewport::ChangeExposureSetting), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SEditorViewport::IsExposureSettingSelected ) )
639 Вызывает CommandListRef.MapAction( Commands.ToggleInViewportContextMenu, FExecuteAction::CreateSP(this, &SEditorViewport::ToggleInViewportContextMenu), FCanExecuteAction::CreateSP(this, &SEditorViewport::CanToggleInViewportContextMenu) )
645 Вызывает CommandListRef.MapAction( Commands.ToggleOverrideViewportScreenPercentage, FExecuteAction::CreateSP(this, &SEditorViewport::TogglePreviewingScreenPercentage), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SEditorViewport::IsPreviewingScreenPercentage))
651 Вызывает CommandListRef.MapAction( Commands.OpenEditorPerformanceProjectSettings, FExecuteAction::CreateSP(this, &SEditorViewport::OnOpenViewportPerformanceProjectSettings))
655 Вызывает CommandListRef.MapAction( Commands.OpenEditorPerformanceEditorPreferences, FExecuteAction::CreateSP(this, &SEditorViewport::OnOpenViewportPerformanceEditorPreferences))
659 Вызывает CommandListRef.MapAction( Commands.ToggleDistanceBasedCameraSpeed, FExecuteAction::CreateStatic(&SEditorViewport::OnToggleDistanceBasedCameraSpeed), FCanExecuteAction(), FIsActionChecked::CreateStatic(&SEditorViewport::IsDistanceBasedCameraSpeedEnabled))
667 Операция — #define MAP_VIEWMODEPARAM_ACTION( ViewModeCommand, ViewModeParam ) \ CommandListRef.MapAction( \ ViewModeCommand, \ FExecuteAction::CreateSP( ClientRef, &FEditorViewportClient::SetViewModeParam, ViewModeParam ), \ FCanExecuteAction(), \ FIsActionChecked::CreateSP( ClientRef, &FEditorViewportClient::IsViewModeParam, ViewModeParam ) )
674 Операция — #define MAP_VIEWMODE_ACTION( ViewModeCommand, ViewModeID ) \ CommandListRef.MapAction( \ ViewModeCommand, \ FExecuteAction::CreateSP( ClientRef, &FEditorViewportClient::SetViewMode, ViewModeID ), \ FCanExecuteAction(), \ FIsActionChecked::CreateSP( ClientRef, &FEditorViewportClient::IsViewModeEnabled, ViewModeID ) )
682 Вызывает MAP_VIEWMODE_ACTION( Commands.WireframeMode, VMI_BrushWireframe )
683 Вызывает MAP_VIEWMODE_ACTION( Commands.UnlitMode, VMI_Unlit )
684 Вызывает MAP_VIEWMODE_ACTION( Commands.LitMode, VMI_Lit )
685 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MAP_VIEWMODE_ACTION( Commands.LitWireframeMode, VMI_Lit_Wireframe);
687 Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
695 Вызывает MAP_VIEWMODE_ACTION( Commands.DetailLightingMode, VMI_Lit_DetailLighting )
696 Вызывает MAP_VIEWMODE_ACTION( Commands.LightingOnlyMode, VMI_LightingOnly )
697 Вызывает MAP_VIEWMODE_ACTION( Commands.LightComplexityMode, VMI_LightComplexity )
698 Вызывает MAP_VIEWMODE_ACTION( Commands.ShaderComplexityMode, VMI_ShaderComplexity )
699 Вызывает MAP_VIEWMODE_ACTION( Commands.QuadOverdrawMode, VMI_QuadOverdraw)
700 Вызывает MAP_VIEWMODE_ACTION( Commands.ShaderComplexityWithQuadOverdrawMode, VMI_ShaderComplexityWithQuadOverdraw )
701 Вызывает MAP_VIEWMODE_ACTION( Commands.TexStreamAccPrimitiveDistanceMode, VMI_PrimitiveDistanceAccuracy )
702 Вызывает MAP_VIEWMODE_ACTION( Commands.TexStreamAccMeshUVDensityMode, VMI_MeshUVDensityAccuracy)
703 Вызывает MAP_VIEWMODE_ACTION( Commands.TexStreamAccMaterialTextureScaleMode, VMI_MaterialTextureScaleAccuracy )
704 Вызывает MAP_VIEWMODE_ACTION( Commands.RequiredTextureResolutionMode, VMI_RequiredTextureResolution)
705 Вызывает MAP_VIEWMODE_ACTION( Commands.StationaryLightOverlapMode, VMI_StationaryLightOverlap )
707 Если (IsStaticLightingAllowed())
709   Вызывает MAP_VIEWMODE_ACTION(Commands.LightmapDensityMode, VMI_LightmapDensity)
712 Вызывает MAP_VIEWMODE_ACTION( Commands.ReflectionOverrideMode, VMI_ReflectionOverride )
713 Вызывает MAP_VIEWMODE_ACTION( Commands.GroupLODColorationMode, VMI_GroupLODColoration)
714 Вызывает MAP_VIEWMODE_ACTION( Commands.LODColorationMode, VMI_LODColoration )
715 Вызывает MAP_VIEWMODE_ACTION( Commands.HLODColorationMode, VMI_HLODColoration)
716 Вызывает MAP_VIEWMODE_ACTION( Commands.GroupStreamingDeficitMode, VMI_StreamingTextureDeficit)
717 Вызывает MAP_VIEWMODE_ACTION( Commands.StreamingTextureDeficitMode, VMI_StreamingTextureDeficit)
718 Вызывает MAP_VIEWMODE_ACTION( Commands.StreamingTextureResidencyMode, VMI_StreamingTextureResidency)
719 Вызывает MAP_VIEWMODE_ACTION( Commands.StreamingMeshLODDeficitMode, VMI_StreamingMeshLODDeficit)
720 Вызывает MAP_VIEWMODE_ACTION( Commands.StreamingMeshLODResidencyMode, VMI_StreamingMeshLODResidency)
721 Вызывает MAP_VIEWMODE_ACTION( Commands.VisualizeBufferMode, VMI_VisualizeBuffer )
722 Вызывает MAP_VIEWMODE_ACTION( Commands.VisualizeNaniteMode, VMI_VisualizeNanite )
723 Вызывает MAP_VIEWMODE_ACTION( Commands.VisualizeLumenMode, VMI_VisualizeLumen )
724 Вызывает MAP_VIEWMODE_ACTION( Commands.VisualizeMegaLightsMode, VMI_VisualizeMegaLights )
725 Вызывает MAP_VIEWMODE_ACTION( Commands.VisualizeSubstrateMode, VMI_VisualizeSubstrate)
726 Вызывает MAP_VIEWMODE_ACTION( Commands.VisualizeGroomMode, VMI_VisualizeGroom)
727 Вызывает MAP_VIEWMODE_ACTION( Commands.VisualizeVirtualShadowMapMode, VMI_VisualizeVirtualShadowMap )
728 Вызывает MAP_VIEWMODE_ACTION( Commands.VisualizeVirtualTextureMode, VMI_VisualizeVirtualTexture)
729 Вызывает MAP_VIEWMODE_ACTION( Commands.CollisionPawn, VMI_CollisionPawn)
730 Вызывает MAP_VIEWMODE_ACTION( Commands.CollisionVisibility, VMI_CollisionVisibility)
732 Вызывает MAP_VIEWMODE_ACTION( Commands.VisualizeLWCComplexity, VMI_LWCComplexity)
734 Если (FGPUSkinCache::IsGPUSkinCacheEnabled(GMaxRHIFeatureLevel))
736   Вызывает MAP_VIEWMODE_ACTION(Commands.VisualizeGPUSkinCacheMode, VMI_VisualizeGPUSkinCache)
737   Вызывает FGPUSkinCacheVisualizationMenuCommands::Get().BindCommands(CommandListRef, Client)
740 Вызывает MAP_VIEWMODEPARAM_ACTION( Commands.TexStreamAccMeshUVDensityAll, -1 )
741 Цикл — for (int32 TexCoordIndex = 0; TexCoordIndex < TEXSTREAM_MAX_NUM_UVCHANNELS; ++TexCoordIndex)
743   Вызывает MAP_VIEWMODEPARAM_ACTION( Commands.TexStreamAccMeshUVDensitySingle[TexCoordIndex], TexCoordIndex )
746 Вызывает MAP_VIEWMODEPARAM_ACTION( Commands.TexStreamAccMaterialTextureScaleAll, -1 )
748 Вызывает CommandListRef.MapAction( Commands.GeometryInspectionClayMode, FExecuteAction::CreateSP( ClientRef, &FEditorViewportClient::SetGeometryInspectionViewMode, VMI_Clay ), FCanExecuteAction(), FIsActionChecked::CreateSP( ClientRef, &FEditorViewportClient::IsViewModeEnabled, VMI_Clay ))
752 Вызывает CommandListRef.MapAction( Commands.GeometryInspectionFrontBackFaceMode, FExecuteAction::CreateSP( ClientRef, &FEditorViewportClient::SetGeometryInspectionViewMode, VMI_FrontBackFace ), FCanExecuteAction(), FIsActionChecked::CreateSP( ClientRef, &FEditorViewportClient::IsViewModeEnabled, VMI_FrontBackFace ))
756 Вызывает CommandListRef.MapAction( Commands.GeometryInspectionRandomColorMode, FExecuteAction::CreateSP( ClientRef, &FEditorViewportClient::SetGeometryInspectionViewMode, VMI_RandomColor ), FCanExecuteAction(), FIsActionChecked::CreateSP( ClientRef, &FEditorViewportClient::IsViewModeEnabled, VMI_RandomColor ))
760 Вызывает CommandListRef.MapAction( Commands.GeometryInspectionZebraHorizontalMode, FExecuteAction::CreateSP( ClientRef, &FEditorViewportClient::SetZebraViewMode, true ), FCanExecuteAction(), FIsActionChecked::CreateSP( ClientRef, &FEditorViewportClient::IsZebraViewModeEnabled, true ) )
764 Вызывает CommandListRef.MapAction( Commands.GeometryInspectionZebraVerticalMode, FExecuteAction::CreateSP( ClientRef, &FEditorViewportClient::SetZebraViewMode, false ), FCanExecuteAction(), FIsActionChecked::CreateSP( ClientRef, &FEditorViewportClient::IsZebraViewModeEnabled, false ) )
769 Вызывает CommandListRef.MapAction( Commands.GeometryInspectionShowWireframe, FExecuteAction::CreateSP( ClientRef, &FEditorViewportClient::ToggleGeometryInspectionShowWireframe ), FCanExecuteAction(), FIsActionChecked::CreateSP( ClientRef, &FEditorViewportClient::IsSetGeometryInspectionShowWireframe ) )
776 Вызывает CommandListRef.MapAction( Commands.AllChannelsMask, FExecuteAction::CreateSP( ClientRef, &FEditorViewportClient::SetChannelMask, EColorChannelMask::All ), FCanExecuteAction(), FIsActionChecked::CreateSP( ClientRef, &FEditorViewportClient::IsChannelBeingMasked, EColorChannelMask::All ) )
783 Вызывает CommandListRef.MapAction( Commands.RedChannelMask, FExecuteAction::CreateSP( ClientRef, &FEditorViewportClient::SetChannelMask, EColorChannelMask::Red ), FCanExecuteAction(), FIsActionChecked::CreateSP( ClientRef, &FEditorViewportClient::IsChannelBeingMasked, EColorChannelMask::Red ) )
790 Вызывает CommandListRef.MapAction( Commands.GreenChannelMask, FExecuteAction::CreateSP( ClientRef, &FEditorViewportClient::SetChannelMask, EColorChannelMask::Green ), FCanExecuteAction(), FIsActionChecked::CreateSP( ClientRef, &FEditorViewportClient::IsChannelBeingMasked, EColorChannelMask::Green ) )
797 Вызывает CommandListRef.MapAction( Commands.BlueChannelMask, FExecuteAction::CreateSP( ClientRef, &FEditorViewportClient::SetChannelMask, EColorChannelMask::Blue ), FCanExecuteAction(), FIsActionChecked::CreateSP( ClientRef, &FEditorViewportClient::IsChannelBeingMasked, EColorChannelMask::Blue ) )
804 Вызывает CommandListRef.MapAction( Commands.AlphaChannelMask, FExecuteAction::CreateSP( ClientRef, &FEditorViewportClient::SetChannelMask, EColorChannelMask::Alpha ), FCanExecuteAction(), FIsActionChecked::CreateSP( ClientRef, &FEditorViewportClient::IsChannelBeingMasked, EColorChannelMask::Alpha ) )
811 Вызывает BindShowCommands( CommandListRef )
```

<a id="sym-1132395"></a>

## SEditorViewport::BindShowCommands

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 814 · function

```
void SEditorViewport::BindShowCommands(FUICommandList & OutCommandList)
```

AST · строки 814–817

```
816 Вызывает FShowFlagMenuCommands::Get().BindCommands(OutCommandList, Client)
```

<a id="sym-1132396"></a>

## SEditorViewport::OnGetViewportContentVisibility

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 819 · function

```
EVisibility SEditorViewport::OnGetViewportContentVisibility() const
```

AST · строки 819–825

```
821 Объявляет — FEditorModeTools* EditorModeTools = Client->GetModeTools();
822 Объявляет — const bool bIsViewportUIHidden = EditorModeTools && EditorModeTools->IsViewportUIHidden();
824 Возвращает bIsViewportUIHidden ? EVisibility::Collapsed : EVisibility::SelfHitTestInvisible
```

<a id="sym-1132397"></a>

## SEditorViewport::OnFocusAndClipViewportToSelection

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 827 · function

```
void SEditorViewport::OnFocusAndClipViewportToSelection()
```

AST · строки 827–833

```
829 Объявляет — const bool bPrevious = Client->GetClipToSelectionOnFocus();
830 Вызывает Client->SetClipToSelectionOnFocus(true)
831 Вызывает OnFocusViewportToSelection()
832 Вызывает Client->SetClipToSelectionOnFocus(bPrevious)
```

<a id="sym-1132398"></a>

## SEditorViewport::OnGetDepthBarVisibility

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 835 · function

```
EVisibility SEditorViewport::OnGetDepthBarVisibility() const
```

AST · строки 835–843

```
837 Если (bHasSpaceForDepthBar && Client->IsOrtho() && bShowDepthBar)
839   Возвращает EVisibility::Visible
842 Возвращает EVisibility::Collapsed
```

<a id="sym-1132399"></a>

## SEditorViewport::GetDepthBarMode

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 845 · function

```
SDepthBar::EMode SEditorViewport::GetDepthBarMode() const
```

AST · строки 845–848

```
847 Возвращает Client->IsOrtho() ? SDepthBar::EMode::Orthographic : SDepthBar::EMode::Perspective
```

<a id="sym-1132400"></a>

## SEditorViewport::GetDepthBarSpace

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 850 · function

```
TOptional<SDepthBar::FDepthSpace> SEditorViewport::GetDepthBarSpace() const
```

AST · строки 850–859

```
852 Объявляет — FBox WorldBounds = Client->GetWorldBounds();
853 Если (!WorldBounds.IsValid)
855   Возвращает TOptional<SDepthBar::FDepthSpace>()
858 Возвращает SDepthBar::FDepthSpace(Client->GetViewLocation(), Client->GetForwardVector(), WorldBounds)
```

<a id="sym-1132401"></a>

## SEditorViewport::GetDepthBarNearPlane

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 861 · function

```
TOptional<double> SEditorViewport::GetDepthBarNearPlane() const
```

AST · строки 861–868

```
863 Если (Client->IsOrtho())
865   Возвращает Client->GetOrthographicNearPlaneOverride()
867 Возвращает TOptional<double>()
```

<a id="sym-1132402"></a>

## SEditorViewport::GetDepthBarFarPlane

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 870 · function

```
TOptional<double> SEditorViewport::GetDepthBarFarPlane() const
```

AST · строки 870–877

```
872 Если (Client->IsOrtho())
874   Возвращает Client->GetOrthographicFarPlaneOverride()
876 Возвращает TOptional<double>()
```

<a id="sym-1132403"></a>

## SEditorViewport::OnDepthBarNearPlaneChanged

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 879 · function

```
void SEditorViewport::OnDepthBarNearPlaneChanged(const TOptional<double> & InNearPlane)
```

AST · строки 879–887

```
881 Если (Client->IsOrtho())
883   Вызывает Client->SetOrthographicNearPlaneOverride(InNearPlane)
886 Вызывает Client->Invalidate()
```

<a id="sym-1132404"></a>

## SEditorViewport::OnDepthBarFarPlaneChanged

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 889 · function

```
void SEditorViewport::OnDepthBarFarPlaneChanged(const TOptional<double> & InFarPlane)
```

AST · строки 889–897

```
891 Если (Client->IsOrtho())
893   Вызывает Client->SetOrthographicFarPlaneOverride(InFarPlane)
896 Вызывает Client->Invalidate()
```

<a id="sym-1132405"></a>

## SEditorViewport::DismissDepthBar

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 899 · function

```
void SEditorViewport::DismissDepthBar()
```

AST · строки 899–904

```
901 Вызывает Client->SetOrthographicFarPlaneOverride(TOptional<double>())
902 Вызывает Client->SetOrthographicNearPlaneOverride(TOptional<double>())
903 Записывает в bShowDepthBar значение false
```

<a id="sym-1132406"></a>

## SEditorViewport::OnToggleRealtime

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 906 · function

```
void SEditorViewport::OnToggleRealtime()
```

AST · строки 906–922

```
908 Если (Client->IsRealtime())
910   Вызывает Client->SetRealtime( false )
911   Если ( ActiveTimerHandle.IsValid() )
913     Вызывает UnRegisterActiveTimer( ActiveTimerHandle.Pin().ToSharedRef() )
917 Иначе
919   Вызывает Client->SetRealtime( true )
920   Записывает в ActiveTimerHandle значение RegisterActiveTimer( 0.f, FWidgetActiveTimerDelegate::CreateSP( this, &SEditorViewport::EnsureTick ) )
```

<a id="sym-1132407"></a>

## SEditorViewport::CanToggleRealtime

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 925 · function

```
bool SEditorViewport::CanToggleRealtime() const
```

AST · строки 925–928

```
927 Возвращает !Client->IsRealtimeOverrideSet()
```

<a id="sym-1132408"></a>

## SEditorViewport::SetRenderDirectlyToWindow

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 930 · function

```
void SEditorViewport::SetRenderDirectlyToWindow(const bool bInRenderDirectlyToWindow)
```

Передаёт управление ViewportWidget->SetRenderDirectlyToWindow с аргументами  bInRenderDirectlyToWindow . Сам вызов записан как отдельная инструкция.

AST · строки 930–933

```
932 Вызывает ViewportWidget->SetRenderDirectlyToWindow( bInRenderDirectlyToWindow )
```

<a id="sym-1132409"></a>

## SEditorViewport::EnableStereoRendering

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 936 · function

```
void SEditorViewport::EnableStereoRendering(const bool bInEnableStereoRendering)
```

Передаёт управление ViewportWidget->EnableStereoRendering с аргументами  bInEnableStereoRendering . Сам вызов записан как отдельная инструкция.

AST · строки 936–939

```
938 Вызывает ViewportWidget->EnableStereoRendering( bInEnableStereoRendering )
```

<a id="sym-1132410"></a>

## SEditorViewport::OnToggleStats

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 942 · function

```
void SEditorViewport::OnToggleStats()
```

AST · строки 942–965

```
944 Объявляет — bool bIsEnabled = Client->ShouldShowStats();
945 Вызывает Client->SetShowStats( !bIsEnabled )
947 Если ( !bIsEnabled )
950   Если ( !Client->IsRealtime() )
952     Вызывает Client->SetRealtime( true )
953     Записывает в ActiveTimerHandle значение RegisterActiveTimer( 0.f, FWidgetActiveTimerDelegate::CreateSP( this, &SEditorViewport::EnsureTick ) )
957   Объявляет — FNotificationInfo Info(LOCTEXT("StatsEnableHint", "Stats display can be toggled via the STAT [type] console command"));
958   Записывает в Info.ExpireDuration значение 3.0f
963   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-1132411"></a>

## SEditorViewport::ToggleStatCommand

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 967 · function

```
void SEditorViewport::ToggleStatCommand(FString CommandName)
```

AST · строки 967–973

```
969 Вызывает GEngine->ExecEngineStat(GetWorld(), Client.Get(), *CommandName)
972 Вызывает Client->Invalidate()
```

<a id="sym-1132412"></a>

## SEditorViewport::IsStatCommandVisible

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 975 · function

```
bool SEditorViewport::IsStatCommandVisible(FString CommandName) const
```

AST · строки 975–979

```
978 Возвращает Client->IsRealtime() && Client->ShouldShowStats() && Client->IsStatEnabled(CommandName)
```

<a id="sym-1132413"></a>

## SEditorViewport::ToggleShowFlag

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 981 · function

```
void SEditorViewport::ToggleShowFlag(uint32 EngineShowFlagIndex)
```

AST · строки 981–994

```
983 Объявляет — bool bOldState = Client->EngineShowFlags.GetSingleFlag(EngineShowFlagIndex);
984 Вызывает Client->EngineShowFlags.SetSingleFlag(EngineShowFlagIndex, !bOldState)
987 Если (EngineShowFlagIndex == FEngineShowFlags::EShowFlag::SF_Collision)
989   Вызывает Client->UpdateHiddenCollisionDrawing()
993 Вызывает Client->Invalidate()
```

<a id="sym-1132414"></a>

## SEditorViewport::IsShowFlagEnabled

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 996 · function

```
bool SEditorViewport::IsShowFlagEnabled(uint32 EngineShowFlagIndex) const
```

Возвращает результат Client->EngineShowFlags.GetSingleFlag с аргументами EngineShowFlagIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 996–999

```
998 Возвращает Client->EngineShowFlags.GetSingleFlag(EngineShowFlagIndex)
```

<a id="sym-1132415"></a>

## SEditorViewport::ChangeExposureSetting

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1001 · function

```
void SEditorViewport::ChangeExposureSetting()
```

AST · строки 1001–1005

```
1003 Записывает в Client->ExposureSettings.bFixed значение !Client->ExposureSettings.bFixed
1004 Вызывает Client->Invalidate()
```

<a id="sym-1132416"></a>

## SEditorViewport::IsExposureSettingSelected

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1007 · function

```
bool SEditorViewport::IsExposureSettingSelected() const
```

Возвращает результат применения оператора ! к Client->ExposureSettings.bFixed.

AST · строки 1007–1010

```
1009 Возвращает !Client->ExposureSettings.bFixed
```

<a id="sym-1132417"></a>

## SEditorViewport::Invalidate

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1012 · function

```
void SEditorViewport::Invalidate()
```

AST · строки 1012–1019

```
1014 Записывает в bInvalidated значение true
1015 Если (!ActiveTimerHandle.IsValid())
1017   Записывает в ActiveTimerHandle значение RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SEditorViewport::EnsureTick))
```

<a id="sym-1132418"></a>

## SEditorViewport::IsRealtime

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1021 · function

```
bool SEditorViewport::IsRealtime() const
```

Возвращает результат Client->IsRealtime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1021–1024

```
1023 Возвращает Client->IsRealtime()
```

<a id="sym-1132419"></a>

## SEditorViewport::IsVisible

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1026 · function

```
bool SEditorViewport::IsVisible() const
```

AST с фрагментами · строки 1026–1039

```
1028 Объявляет — const float VisibilityTimeThreshold = .25f;
1032 Возвращает LastTickTime == 0.0 || // Never been ticked FPlatformTime::Seconds() - LastTickTime <= VisibilityTimeThreshold // Ticked recently #if WITH_DUMPGPU || FRDGBuilder::IsDumpingFrame() // GPU dump in progress #endif
```

<a id="sym-1132420"></a>

## SEditorViewport::OnScreenCapture

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1041 · function

```
void SEditorViewport::OnScreenCapture()
```

Передаёт управление Client->TakeScreenshot с аргументами Client->Viewport, true. Сам вызов записан как отдельная инструкция.

AST · строки 1041–1044

```
1043 Вызывает Client->TakeScreenshot(Client->Viewport, true)
```

<a id="sym-1132421"></a>

## SEditorViewport::OnScreenCaptureForProjectThumbnail

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1046 · function

```
void SEditorViewport::OnScreenCaptureForProjectThumbnail()
```

AST · строки 1046–1054

```
1048 Если ( FApp::HasProjectName() )
1050   Объявляет — const FString BaseFilename = FString(FApp::GetProjectName()) + TEXT(".png");
1051   Объявляет — const FString ScreenshotFilename = FPaths::Combine(*FPaths::ProjectDir(), *BaseFilename);
1052   Вызывает UThumbnailManager::CaptureProjectThumbnail(Client->Viewport, ScreenshotFilename, true)
```

<a id="sym-1132422"></a>

## SEditorViewport::GetTransformToolbarVisibility

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1056 · function

```
EVisibility SEditorViewport::GetTransformToolbarVisibility() const
```

AST · строки 1056–1059

```
1058 Возвращает (Client->GetWidgetMode() != UE::Widget::WM_None) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1132423"></a>

## SEditorViewport::BuildFixedEV100Menu

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1061 · function

```
TSharedRef<SWidget> SEditorViewport::BuildFixedEV100Menu() const
```

AST · строки 1061–1090

```
1063 Объявляет — const float EV100Min = -10.f;
1064 Объявляет — const float EV100Max = 20.f;
1066 Возвращает SNew( SBox ) .HAlign( HAlign_Right ) [ SNew( SBox ) .Padding( FMargin(0.0f, 0.0f, 0.0f, 0.0f) ) .WidthOverride( 100.0f ) [ SNew ( SBorder ) .BorderImage(FAppStyle::Get().GetBrush("Menu.WidgetBorder")) .Padding(FMargin(1.0f)) [ SNew(SSpinBox<float>) .Style(&FAppStyle::Get(), "Menu.SpinBox") .Font( FAppStyle::GetFontStyle( TEXT( "MenuItem.Font" ) ) ) .MinValue(EV100Min) .MaxValue(EV100Max) .Value( this, &SEditorViewport::OnGetFixedEV100Value ) .OnValueChanged( const_cast<SEditorViewport*>(this), &SEditorViewport::OnFixedEV100ValueChanged ) .ToolTipText(LOCTEXT( "EV100ToolTip", "Sets the exposure value of the camera using the specified EV100. Exposure = 1 / (1.2 * 2^EV100)")) .IsEnabled( this, &SEditorViewport::IsFixedEV100Enabled ) ] ] ]
```

<a id="sym-1132424"></a>

## SEditorViewport::BuildWireframeMenu

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1092 · function

```
TSharedRef<SWidget> SEditorViewport::BuildWireframeMenu() const
```

AST · строки 1092–1118

```
1094 Возвращает SNew( SBox ) .HAlign( HAlign_Right ) [ SNew( SBox ) .Padding( FMargin(0.0f, 0.0f, 0.0f, 0.0f) ) .WidthOverride( 100.0f ) [ SNew ( SBorder ) .BorderImage(FAppStyle::Get().GetBrush("Menu.WidgetBorder")) .Padding(FMargin(1.0f)) [ SNew(SSpinBox<float>) .Style(&FAppStyle::Get(), "Menu.SpinBox") .Font( FAppStyle::GetFontStyle( TEXT( "MenuItem.Font" ) ) ) .MinValue(0.f) .MaxValue(1.f) .SupportDynamicSliderMaxValue(false) .Value( this, &SEditorViewport::OnGetWireframeOpacity ) .OnValueChanged( const_cast<SEditorViewport*>(this), &SEditorViewport::OnWireframeOpacityChanged ) .ToolTipText(LOCTEXT("WireframeOpacity_ToolTip", "Adjust opacity of wireframes in view.")) ] ] ]
```

<a id="sym-1132425"></a>

## SEditorViewport::UpdateInViewportMenuLocation

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1120 · function

```
void SEditorViewport::UpdateInViewportMenuLocation(const FVector2D InLocation)
```

AST · строки 1120–1126

```
1122 Записывает в InViewportContextMenuLocation значение InLocation
1123 Объявляет — ULevelEditorViewportSettings* LevelEditorViewportSettings = GetMutableDefault<ULevelEditorViewportSettings>();
1124 Записывает в LevelEditorViewportSettings->LastInViewportMenuLocation значение InLocation
1125 Вызывает LevelEditorViewportSettings->SaveConfig()
```

<a id="sym-1132426"></a>

## SEditorViewport::OnGetFixedEV100Value

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1128 · function

```
float SEditorViewport::OnGetFixedEV100Value() const
```

AST · строки 1128–1135

```
1130 Если ( Client.IsValid() )
1132   Возвращает Client->ExposureSettings.FixedEV100
1134 Возвращает 0
```

<a id="sym-1132427"></a>

## SEditorViewport::IsFixedEV100Enabled

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1137 · function

```
bool SEditorViewport::IsFixedEV100Enabled() const
```

AST · строки 1137–1144

```
1139 Если ( Client.IsValid() )
1141   Возвращает Client->ExposureSettings.bFixed
1143 Возвращает false
```

<a id="sym-1132428"></a>

## SEditorViewport::OnFixedEV100ValueChanged

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1147 · function

```
void SEditorViewport::OnFixedEV100ValueChanged(float NewValue)
```

AST · строки 1147–1155

```
1149 Если ( Client.IsValid() )
1151   Записывает в Client->ExposureSettings.bFixed значение true
1152   Записывает в Client->ExposureSettings.FixedEV100 значение NewValue
1153   Вызывает Client->Invalidate()
```

<a id="sym-1132429"></a>

## SEditorViewport::OnWireframeOpacityChanged

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1157 · function

```
void SEditorViewport::OnWireframeOpacityChanged(float Opacity)
```

AST · строки 1157–1164

```
1159 Если ( Client.IsValid() )
1161   Записывает в Client->WireframeOpacity значение Opacity
1162   Вызывает Client->Invalidate()
```

<a id="sym-1132430"></a>

## SEditorViewport::OnGetWireframeOpacity

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1165 · function

```
float SEditorViewport::OnGetWireframeOpacity() const
```

AST · строки 1165–1173

```
1167 Если (Client.IsValid())
1169   Возвращает Client->WireframeOpacity
1172 Возвращает 0.8f
```

<a id="sym-1132431"></a>

## SEditorViewport::IsWidgetModeActive

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1175 · function

```
bool SEditorViewport::IsWidgetModeActive(UE::Widget::EWidgetMode Mode) const
```

AST · строки 1175–1178

```
1177 Возвращает Client->GetWidgetMode() == Mode
```

<a id="sym-1132432"></a>

## SEditorViewport::IsTranslateRotateModeVisible

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1180 · function

```
bool SEditorViewport::IsTranslateRotateModeVisible() const
```

AST · строки 1180–1183

```
1182 Возвращает GetDefault<ULevelEditorViewportSettings>()->bAllowTranslateRotateZWidget
```

<a id="sym-1132433"></a>

## SEditorViewport::Is2DModeVisible

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1185 · function

```
bool SEditorViewport::Is2DModeVisible() const
```

AST · строки 1185–1188

```
1187 Возвращает GetDefault<ULevelEditor2DSettings>()->bEnable2DWidget
```

<a id="sym-1132434"></a>

## SEditorViewport::IsCoordSystemActive

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1190 · function

```
bool SEditorViewport::IsCoordSystemActive(ECoordSystem CoordSystem) const
```

AST · строки 1190–1193

```
1192 Возвращает Client->GetWidgetCoordSystemSpace() == CoordSystem
```

<a id="sym-1132435"></a>

## SEditorViewport::OnCycleWidgetMode

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1195 · function

```
void SEditorViewport::OnCycleWidgetMode()
```

AST · строки 1195–1229

```
1197 Объявляет — UE::Widget::EWidgetMode WidgetMode = Client->GetWidgetMode();
1200 Если (WidgetMode == UE::Widget::WM_None)
1202   Завершает вызов без значения
1205 Объявляет — int32 WidgetModeAsInt = WidgetMode;
1207 Тело цикла — do
1209   Операция — ++WidgetModeAsInt
1211   Если ((WidgetModeAsInt == UE::Widget::WM_TranslateRotateZ) && (!GetDefault<ULevelEditorViewportSettings>()->bAllowTranslateRotateZWidget))
1213     Операция — ++WidgetModeAsInt
1216   Если ((WidgetModeAsInt == UE::Widget::WM_2D) && (!GetDefault<ULevelEditor2DSettings>()->bEnable2DWidget))
1218     Операция — ++WidgetModeAsInt
1221   Если ( WidgetModeAsInt == UE::Widget::WM_Max )
1223     Обновляет WidgetModeAsInt операцией -= с UE::Widget::WM_Max
1207 Условие продолжения — ( !Client->CanSetWidgetMode( (UE::Widget::EWidgetMode)WidgetModeAsInt ) && WidgetModeAsInt != WidgetMode )
1228 Вызывает Client->SetWidgetMode( (UE::Widget::EWidgetMode)WidgetModeAsInt )
```

<a id="sym-1132436"></a>

## SEditorViewport::OnCycleCoordinateSystem

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1231 · function

```
void SEditorViewport::OnCycleCoordinateSystem()
```

AST · строки 1231–1250

```
1233 Объявляет — int32 CoordSystemAsInt = Client->GetWidgetCoordSystemSpace();
1235 Операция — ++CoordSystemAsInt
1238 Объявляет — int CoordMax = COORD_Parent;
1239 Если (UEditorInteractiveGizmoManager::AreEditorGizmosAllowed(Client->GetModeTools()))
1241   Записывает в CoordMax значение UEditorInteractiveGizmoManager::IsExplicitModeEnabled() ? COORD_Max : COORD_Explicit
1244 Если ( CoordSystemAsInt >= CoordMax )
1246   Записывает в CoordSystemAsInt значение COORD_World
1249 Вызывает Client->SetWidgetCoordSystemSpace( (ECoordSystem)CoordSystemAsInt )
```

<a id="sym-1132437"></a>

## SEditorViewport::OnIncreaseGizmoSize

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1252 · function

```
void SEditorViewport::OnIncreaseGizmoSize()
```

AST · строки 1252–1257

```
1254 Объявляет — UTransformGizmoEditorSettings* GizmoSettings = GetMutableDefault<UTransformGizmoEditorSettings>();
1255 Объявляет — const float NewValue = GizmoSettings->GetTransformGizmoAxisMultiplier() + 0.1f;
1256 Вызывает GizmoSettings->SetTransformGizmoAxisMultiplier(NewValue)
```

<a id="sym-1132438"></a>

## SEditorViewport::OnDecreaseGizmoSize

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1259 · function

```
void SEditorViewport::OnDecreaseGizmoSize()
```

AST · строки 1259–1264

```
1261 Объявляет — UTransformGizmoEditorSettings* GizmoSettings = GetMutableDefault<UTransformGizmoEditorSettings>();
1262 Объявляет — const float NewValue = FMath::Max(GizmoSettings->GetTransformGizmoAxisMultiplier() - 0.1f, 0.1f);
1263 Вызывает GizmoSettings->SetTransformGizmoAxisMultiplier(NewValue)
```

<a id="sym-1132439"></a>

## SEditorViewport::OnResetGizmoSize

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1266 · function

```
void SEditorViewport::OnResetGizmoSize()
```

AST · строки 1266–1270

```
1268 Объявляет — UTransformGizmoEditorSettings* GizmoSettings = GetMutableDefault<UTransformGizmoEditorSettings>();
1269 Вызывает GizmoSettings->SetTransformGizmoAxisMultiplier(1.0f)
```

<a id="sym-1132440"></a>

## SEditorViewport::BuildViewportDepthBar

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1272 · function

```
TSharedPtr<SWidget> SEditorViewport::BuildViewportDepthBar()
```

AST · строки 1272–1325

```
1274 Объявляет — const FName MenuName = "EditorViewportDepthBarMenu";
1276 Если (!UToolMenus::Get()->IsMenuRegistered(MenuName))
1278   Объявляет — using namespace UE::UnrealEd;
1280   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(MenuName, NAME_None, EMultiBoxType::VerticalToolBar);
1281   Записывает в Menu->StyleName значение "EditorViewport.DepthBar.Toolbar"
1283   Объявляет — FToolMenuSection& Actions = Menu->AddSection("Actions");
1284   Вызывает Actions.AddSeparator("Start")
1286   Объявляет — FToolMenuEntry& FocusEntry = Actions.AddMenuEntry(FEditorViewportCommands::Get().FocusAndClipViewportToSelection);
1287   Записывает в FocusEntry.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.FrameActor")
1289   Вызывает Actions.AddEntry(CreateOrthographicClippingPlanesSubmenu(FOrthographicClippingPlanesSubmenuOptions { false } ))
1291   Объявляет — FToolMenuSection& EndSection = Menu->AddSection("End", {}, FToolMenuInsert(NAME_None, EToolMenuInsertType::Last));
1292   Вызывает EndSection.AddMenuEntry(FEditorViewportCommands::Get().DismissOrthographicClippingPlanes)
1295 Объявляет — FToolMenuContext Context;
1297 Объявляет — UUnrealEdViewportToolbarContext* ContextObject = UE::UnrealEd::CreateViewportToolbarDefaultContext(SharedThis(this));
1298 Вызывает Context.AddObject(ContextObject)
1300 Вызывает Context.AppendCommandList(GetCommandList())
1302 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("EditorViewport.DepthBar.Background")) .Padding(3.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(DepthBar, SDepthBar) .Style(FAppStyle::Get(), "EditorViewport.DepthBar") .Mode(this, &SEditorViewport::GetDepthBarMode) .DepthSpace(this, &SEditorViewport::GetDepthBarSpace) .NearPlane(this, &SEditorViewport::GetDepthBarNearPlane) .FarPlane(this, &SEditorViewport::GetDepthBarFarPlane) .OnNearPlaneChanged(this, &SEditorViewport::OnDepthBarNearPlaneChanged) .OnFarPlaneChanged(this, &SEditorViewport::OnDepthBarFarPlaneChanged) ] + SVerticalBox::Slot() .AutoHeight() [ UToolMenus::Get()->GenerateWidget(MenuName, Context) ] ]
```

<a id="sym-1132441"></a>

## SEditorViewport::OnToggleUseDepthBar

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1327 · function

```
void SEditorViewport::OnToggleUseDepthBar()
```

AST · строки 1327–1340

```
1329 Если (Client->IsOrtho())
1331   Если (bShowDepthBar)
1333     Вызывает DismissDepthBar()
1335   Иначе
1337     Записывает в bShowDepthBar значение true
```

<a id="sym-1132442"></a>

## SEditorViewport::CanUseDepthBar

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1342 · function

```
bool SEditorViewport::CanUseDepthBar() const
```

Возвращает результат Client->IsOrtho без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1342–1345

```
1344 Возвращает Client->IsOrtho()
```

<a id="sym-1132443"></a>

## SEditorViewport::IsDepthBarActive

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1347 · function

```
bool SEditorViewport::IsDepthBarActive() const
```

AST · строки 1347–1350

```
1349 Возвращает bShowDepthBar
```

<a id="sym-1132444"></a>

## SEditorViewport::GetWorld

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1352 · function

```
UWorld * SEditorViewport::GetWorld() const
```

Возвращает результат Client->GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1352–1355

```
1354 Возвращает Client->GetWorld()
```

<a id="sym-1132445"></a>

## SEditorViewport::OnToggleSurfaceSnap

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1358 · function

```
void SEditorViewport::OnToggleSurfaceSnap()
```

AST · строки 1358–1362

```
1360 Объявляет — auto* Settings = GetMutableDefault<ULevelEditorViewportSettings>();
1361 Записывает в Settings->SnapToSurface.bEnabled значение !Settings->SnapToSurface.bEnabled
```

<a id="sym-1132446"></a>

## SEditorViewport::OnIsSurfaceSnapEnabled

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1364 · function

```
bool SEditorViewport::OnIsSurfaceSnapEnabled()
```

AST · строки 1364–1367

```
1366 Возвращает GetDefault<ULevelEditorViewportSettings>()->SnapToSurface.bEnabled
```

<a id="sym-1132447"></a>

## SEditorViewport::OnToggleRotateToSurfaceNormal

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1369 · function

```
void SEditorViewport::OnToggleRotateToSurfaceNormal()
```

AST · строки 1369–1379

```
1371 Объявляет — auto& Settings = GetMutableDefault<ULevelEditorViewportSettings>()->SnapToSurface;
1372 Записывает в Settings.bSnapRotation значение !Settings.bSnapRotation
1375 Если (!Settings.bEnabled)
1377   Записывает в Settings.bEnabled значение true
```

<a id="sym-1132448"></a>

## SEditorViewport::IsRotateToSurfaceNormalEnabled

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1381 · function

```
bool SEditorViewport::IsRotateToSurfaceNormalEnabled()
```

AST · строки 1381–1385

```
1383 Объявляет — const auto& Settings = GetDefault<ULevelEditorViewportSettings>()->SnapToSurface;
1384 Возвращает Settings.bSnapRotation
```

<a id="sym-1132449"></a>

## SEditorViewport::OnToggleDistanceBasedCameraSpeed

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1387 · function

```
void SEditorViewport::OnToggleDistanceBasedCameraSpeed()
```

AST · строки 1387–1393

```
1389 Если (ULevelEditorViewportSettings* ViewportSettings = GetMutableDefault<ULevelEditorViewportSettings>())
1391   Записывает в ViewportSettings->bUseDistanceScaledCameraSpeed значение !ViewportSettings->bUseDistanceScaledCameraSpeed
```

<a id="sym-1132450"></a>

## SEditorViewport::IsDistanceBasedCameraSpeedEnabled

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1395 · function

```
bool SEditorViewport::IsDistanceBasedCameraSpeedEnabled()
```

AST · строки 1395–1403

```
1397 Если (const ULevelEditorViewportSettings* const ViewportSettings = GetDefault<ULevelEditorViewportSettings>())
1399   Возвращает ViewportSettings->bUseDistanceScaledCameraSpeed
1402 Возвращает false
```

<a id="sym-1132451"></a>

## SEditorViewport::CreateViewportIndicatorWidget

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1405 · function

```
TSharedPtr<SWidget> SEditorViewport::CreateViewportIndicatorWidget(const TAttribute<EVisibility> & InVisibility)
```

AST · строки 1405–1422

```
1408 Объявляет — static FLinearColor ActiveBorderColor = FAppStyle::Get().GetSlateColor("EditorViewport.ActiveBorderColor").GetSpecifiedColor();
1410 Объявляет — static FLinearColor ActiveBorderColorTransparent(ActiveBorderColor.R, ActiveBorderColor.G, ActiveBorderColor.B, 0.0f);
1411 Объявляет — static TArray<FLinearColor> GradientStops{ ActiveBorderColorTransparent, ActiveBorderColor, ActiveBorderColorTransparent };
1413 Возвращает SNew(SBox) .Visibility(InVisibility) .MaxDesiredHeight(1.0f) .MinDesiredHeight(1.0f) [ SNew(SComplexGradient) .GradientColors(GradientStops) .Orientation(EOrientation::Orient_Vertical) ]
```

<a id="sym-1132452"></a>

## SEditorViewport::SetAspectRatio

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1424 · function

```
void SEditorViewport::SetAspectRatio(float AspectRatioIn)
```

AST · строки 1424–1428

```
1426 Вызывает ViewportAspectRatioManager->SetAspectRatioConstraint(AspectRatioIn)
1427 Вызывает ViewportAspectRatioManager->SetAspectRatioMode(SEditorViewportGridPanel::EAspectRatioMode::Constrained)
```

<a id="sym-1132453"></a>

## SEditorViewport::SetUsePlatformAspectRatio

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1430 · function

```
void SEditorViewport::SetUsePlatformAspectRatio()
```

Передаёт управление ViewportAspectRatioManager->SetAspectRatioMode с аргументами SEditorViewportGridPanel::EAspectRatioMode::Platform. Сам вызов записан как отдельная инструкция.

AST · строки 1430–1433

```
1432 Вызывает ViewportAspectRatioManager->SetAspectRatioMode(SEditorViewportGridPanel::EAspectRatioMode::Platform)
```

<a id="sym-1132454"></a>

## SEditorViewport::UnsetAspectRatio

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1435 · function

```
void SEditorViewport::UnsetAspectRatio()
```

Передаёт управление ViewportAspectRatioManager->SetAspectRatioMode с аргументами SEditorViewportGridPanel::EAspectRatioMode::Unconstrained. Сам вызов записан как отдельная инструкция.

AST · строки 1435–1438

```
1437 Вызывает ViewportAspectRatioManager->SetAspectRatioMode(SEditorViewportGridPanel::EAspectRatioMode::Unconstrained)
```

<a id="sym-1132455"></a>

## SEditorViewport::IsPreviewingScreenPercentage

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1440 · function

```
bool SEditorViewport::IsPreviewingScreenPercentage() const
```

Возвращает результат Client->IsPreviewingScreenPercentage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1440–1443

```
1442 Возвращает Client->IsPreviewingScreenPercentage()
```

<a id="sym-1132456"></a>

## SEditorViewport::TogglePreviewingScreenPercentage

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1445 · function

```
void SEditorViewport::TogglePreviewingScreenPercentage()
```

AST · строки 1445–1448

```
1447 Вызывает Client->SetPreviewingScreenPercentage(!IsPreviewingScreenPercentage())
```

<a id="sym-1132457"></a>

## SEditorViewport::OnOpenViewportPerformanceProjectSettings

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1450 · function

```
void SEditorViewport::OnOpenViewportPerformanceProjectSettings()
```

AST · строки 1450–1453

```
1452 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Project", "Editor", "EditorPerformanceProjectSettings")
```

<a id="sym-1132458"></a>

## SEditorViewport::OnOpenViewportPerformanceEditorPreferences

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1455 · function

```
void SEditorViewport::OnOpenViewportPerformanceEditorPreferences()
```

AST · строки 1455–1458

```
1457 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Editor", "General", "EditorPerformanceSettings")
```

<a id="sym-1132459"></a>

## SEditorViewport::GetPreviewProfileController

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1460 · function

```
TSharedPtr<IPreviewProfileController> SEditorViewport::GetPreviewProfileController()
```

AST · строки 1460–1468

```
1462 Если (!PreviewProfileController)
1464   Записывает в PreviewProfileController значение CreatePreviewProfileController()
1467 Возвращает PreviewProfileController
```

<a id="sym-1132460"></a>

## SEditorViewport::MarkLegacyToolbarChildAsAutomaticallyUpgradable

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1470 · function

```
void SEditorViewport::MarkLegacyToolbarChildAsAutomaticallyUpgradable(const TSharedRef<SWidget> & ExpectedChild)
```

Выполняет присваивание AutoUpgradeWidgetChild из ExpectedChild. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1470–1473

```
1472 Записывает в AutoUpgradeWidgetChild значение ExpectedChild
```

<a id="sym-1132461"></a>

## SEditorViewport::EnsureTick

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1475 · function

```
EActiveTimerReturnType SEditorViewport::EnsureTick(double InCurrentTime,float InDeltaTime)
```

AST · строки 1475–1481

```
1478 Объявляет — const bool bShouldContinue = Client->IsRealtime() || bInvalidated;
1479 Записывает в bInvalidated значение false
1480 Возвращает bShouldContinue ? EActiveTimerReturnType::Continue : EActiveTimerReturnType::Stop
```

<a id="sym-1132462"></a>

## SEditorViewport::GetActiveBorderVisibility

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1483 · function

```
EVisibility SEditorViewport::GetActiveBorderVisibility() const
```

AST · строки 1483–1493

```
1485 Объявляет — EVisibility BaseVisibility = OnGetViewportContentVisibility();
1486 Если (BaseVisibility != EVisibility::Collapsed)
1489   Возвращает EVisibility::HitTestInvisible
1492 Возвращает BaseVisibility
```

<a id="sym-1132463"></a>

## SEditorViewport::GetShaderPlatformHelper

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1498 · function

```
EShaderPlatform SEditorViewport::GetShaderPlatformHelper(const ERHIFeatureLevel::Type FeatureLevel) const
```

AST · строки 1498–1510

```
1500 Объявляет — UMaterialShaderQualitySettings* MaterialShaderQualitySettings = UMaterialShaderQualitySettings::Get();
1501 Объявляет — const FName& PreviewPlatform = MaterialShaderQualitySettings->GetPreviewPlatform();
1503 Объявляет — EShaderPlatform ShaderPlatform = PreviewPlatform != NAME_None ? ShaderFormatToLegacyShaderPlatform(PreviewPlatform) : SP_NumPlatforms;
1504 Если (ShaderPlatform == SP_NumPlatforms)
1506   Записывает в ShaderPlatform значение GetFeatureLevelShaderPlatform(FeatureLevel)
1509 Возвращает ShaderPlatform
```

<a id="sym-1132464"></a>

## SEditorViewport::BuildFeatureLevelWidget

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1513 · function

```
TSharedRef<SWidget> SEditorViewport::BuildFeatureLevelWidget() const
```

Возвращает результат BuildShaderPlatformWidget без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1513–1516

```
1515 Возвращает BuildShaderPlatformWidget()
```

<a id="sym-1132465"></a>

## SEditorViewport::BuildShaderPlatformWidget

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1518 · function

```
TSharedRef<SWidget> SEditorViewport::BuildShaderPlatformWidget() const
```

AST · строки 1518–1540

```
1520 Объявляет — TSharedRef<SWidget> BoxWidget = SNew(SHorizontalBox) .Visibility(this, &SEditorViewport::GetCurrentShaderPlatformPreviewTextVisibility) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 1.0f, 2.0f, 1.0f) [ SNew(STextBlock) .Text(this, &SEditorViewport::GetCurrentShaderPlatformPreviewText, true) .ShadowOffset(FVector2D(1, 1)) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 1.0f, 2.0f, 1.0f) [ SNew(STextBlock) .Text(this, &SEditorViewport::GetCurrentShaderPlatformPreviewText, false) .ShadowOffset(FVector2D(1, 1)) ];
1539 Возвращает BoxWidget
```

<a id="sym-1132466"></a>

## SEditorViewport::GetCurrentFeatureLevelPreviewTextVisibility

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1543 · function

```
EVisibility SEditorViewport::GetCurrentFeatureLevelPreviewTextVisibility() const
```

Возвращает результат GetCurrentShaderPlatformPreviewTextVisibility без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1543–1546

```
1545 Возвращает GetCurrentShaderPlatformPreviewTextVisibility()
```

<a id="sym-1132467"></a>

## SEditorViewport::GetCurrentShaderPlatformPreviewTextVisibility

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1548 · function

```
EVisibility SEditorViewport::GetCurrentShaderPlatformPreviewTextVisibility() const
```

AST · строки 1548–1558

```
1550 Если (Client->GetWorld() && !GLevelEditorModeTools().IsViewportUIHidden())
1552   Возвращает (GEditor && GEditor->IsPreviewPlatformActive()) ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed
1554 Иначе
1556   Возвращает EVisibility::Collapsed
```

<a id="sym-1132468"></a>

## SEditorViewport::GetCurrentFeatureLevelPreviewText

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1561 · function

```
FText SEditorViewport::GetCurrentFeatureLevelPreviewText(bool bDrawOnlyLabel) const
```

Возвращает результат GetCurrentShaderPlatformPreviewText с аргументами bDrawOnlyLabel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1561–1564

```
1563 Возвращает GetCurrentShaderPlatformPreviewText(bDrawOnlyLabel)
```

<a id="sym-1132469"></a>

## SEditorViewport::GetCurrentShaderPlatformPreviewText

Source/Editor/UnrealEd/Private/SEditorViewport.cpp, строка 1566 · function

```
FText SEditorViewport::GetCurrentShaderPlatformPreviewText(bool bDrawOnlyLabel) const
```

AST · строки 1566–1581

```
1568 Объявляет — FText LabelName;
1570 Если (bDrawOnlyLabel)
1572   Записывает в LabelName значение LOCTEXT("PreviewPlatformLabel", "Preview Platform:")
1574 Иначе
1576   Объявляет — const FText& PlatformText = GEditor->PreviewPlatform.GetFriendlyName();
1577   Записывает в LabelName значение FText::Format(LOCTEXT("WorldFeatureLevel", "{0}"), PlatformText)
1580 Возвращает LabelName
```

<a id="sym-1132470"></a>

## SLATE_IMPLEMENT_WIDGET

Source/Editor/UnrealEd/Private/SEditorViewportGridPanel.cpp, строка 6 · function

```
SLATE_IMPLEMENT_WIDGET(SEditorViewportGridPanel)
```

Границы Ctags · строки 6–9

```
8 Пустое тело функции.
```

<a id="sym-1132471"></a>

## SEditorViewportGridPanel::Construct

Source/Editor/UnrealEd/Private/SEditorViewportGridPanel.cpp, строка 11 · function

```
void SEditorViewportGridPanel::Construct(const FArguments & InArgs)
```

AST · строки 11–29

```
13 Объявляет — SGridPanel::FArguments SuperArgs;
14 Вызывает SuperArgs.FillColumn(0, 0.f)
15 Вызывает SuperArgs.FillColumn(1, 1.f)
16 Вызывает SuperArgs.FillColumn(2, 0.f)
17 Вызывает SuperArgs.FillRow(0, 0.f)
18 Вызывает SuperArgs.FillRow(1, 1.f)
19 Вызывает SuperArgs.FillRow(2, 0.f)
20 Записывает в SuperArgs._Visibility значение InArgs._Visibility
21 Вызывает checkf(InArgs._ViewportWidget.IsSet(), TEXT("ViewportWidget must be set for SEditorViewportGridPanel widget!"))
22 Операция — SuperArgs + SGridPanel::Slot(1, 1)[InArgs._ViewportWidget.Get().ToSharedRef()]
23 Вызывает SGridPanel::Construct(SuperArgs)
25 Записывает в PlatformAspectRatio значение 0.f
26 Записывает в ForcedAspectRatio значение 0.f
27 Записывает в AspectRatioMode значение EAspectRatioMode::Platform
28 Вызывает FSlateApplication::Get().OnConstrainedAspectRatioChanged.AddSP(this, &SEditorViewportGridPanel::UpdateAspectRatio)
```

<a id="sym-1132472"></a>

## SEditorViewportGridPanel::OnArrangeChildren

Source/Editor/UnrealEd/Private/SEditorViewportGridPanel.cpp, строка 31 · function

```
void SEditorViewportGridPanel::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 31–76

```
37 Вызывает ColFillCoefficients[0].Set(0.f)
38 Вызывает ColFillCoefficients[1].Set(1.f)
39 Вызывает ColFillCoefficients[2].Set(0.f)
40 Вызывает RowFillCoefficients[0].Set(0.f)
41 Вызывает RowFillCoefficients[1].Set(1.f)
42 Вызывает RowFillCoefficients[2].Set(0.f)
44 Объявляет — const float AspectRatio = AspectRatioMode == EAspectRatioMode::Platform ? PlatformAspectRatio : AspectRatioMode == EAspectRatioMode::Constrained ? ForcedAspectRatio : 0.0;
49 Если (AspectRatio != 0.f)
51   Объявляет — const float ContainerX = AllottedGeometry.GetLocalSize().X;
52   Объявляет — const float ContainerY = AllottedGeometry.GetLocalSize().Y;
53   Объявляет — const float NewX = ContainerY * AspectRatio;
54   Объявляет — const float NewY = ContainerX / AspectRatio;
56   Если (NewX < ContainerX)
58     Объявляет — const float Offset = (ContainerX - NewX) / 2;
59     Объявляет — const float Center = (ContainerX / Offset) - 2;
60     Вызывает ColFillCoefficients[0].Set(1.f)
61     Вызывает ColFillCoefficients[1].Set(Center)
62     Вызывает ColFillCoefficients[2].Set(1.f)
65   Если (NewY < ContainerY)
67     Объявляет — const float Offset = (ContainerY - NewY) / 2;
68     Объявляет — const float Center = (ContainerY / Offset) - 2;
69     Вызывает RowFillCoefficients[0].Set(1.f)
70     Вызывает RowFillCoefficients[1].Set(Center)
71     Вызывает RowFillCoefficients[2].Set(1.f)
75 Вызывает SGridPanel::OnArrangeChildren(AllottedGeometry, ArrangedChildren)
```

<a id="sym-1132473"></a>

## SEditorViewportGridPanel::UpdateAspectRatio

Source/Editor/UnrealEd/Private/SEditorViewportGridPanel.cpp, строка 78 · function

```
void SEditorViewportGridPanel::UpdateAspectRatio(const float & AspectRatio)
```

Выполняет присваивание PlatformAspectRatio из AspectRatio. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–81

```
80 Записывает в PlatformAspectRatio значение AspectRatio
```

<a id="sym-1132474"></a>

## SEditorViewportGridPanel::SetAspectRatioMode

Source/Editor/UnrealEd/Private/SEditorViewportGridPanel.cpp, строка 83 · function

```
void SEditorViewportGridPanel::SetAspectRatioMode(EAspectRatioMode ModeIn)
```

Выполняет присваивание AspectRatioMode из ModeIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–86

```
85 Записывает в AspectRatioMode значение ModeIn
```

<a id="sym-1132475"></a>

## SEditorViewportGridPanel::GetAspectRatioMode

Source/Editor/UnrealEd/Private/SEditorViewportGridPanel.cpp, строка 88 · function

```
SEditorViewportGridPanel::EAspectRatioMode SEditorViewportGridPanel::GetAspectRatioMode() const
```

AST · строки 88–91

```
90 Возвращает AspectRatioMode
```

<a id="sym-1132476"></a>

## SEditorViewportGridPanel::SetAspectRatioConstraint

Source/Editor/UnrealEd/Private/SEditorViewportGridPanel.cpp, строка 93 · function

```
void SEditorViewportGridPanel::SetAspectRatioConstraint(const float & AspectRatio)
```

Выполняет присваивание ForcedAspectRatio из AspectRatio. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–96

```
95 Записывает в ForcedAspectRatio значение AspectRatio
```

<a id="sym-1132477"></a>

## SEditorViewportGridPanel::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Private/SEditorViewportGridPanel.h, строка 21 · function

```
SEditorViewportGridPanel::SLATE_BEGIN_ARGS(SEditorViewportGridPanel)
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-1132478"></a>

## SEditorViewportGridPanel::SLATE_ATTRIBUTE

Source/Editor/UnrealEd/Private/SEditorViewportGridPanel.h, строка 23 · prototype

```
SEditorViewportGridPanel::SLATE_ATTRIBUTE(TSharedPtr<SWidget>,ViewportWidget)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1132479"></a>

## SEditorViewportGridPanel::SLATE_END_ARGS

Source/Editor/UnrealEd/Private/SEditorViewportGridPanel.h, строка 24 · prototype

```
SEditorViewportGridPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1132480"></a>

## SEditorViewportGridPanel::OnArrangeChildren

Source/Editor/UnrealEd/Private/SEditorViewportGridPanel.h, строка 27 · prototype

```
void SEditorViewportGridPanel::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132472)

<a id="sym-1132481"></a>

## SEditorViewportGridPanel::UpdateAspectRatio

Source/Editor/UnrealEd/Private/SEditorViewportGridPanel.h, строка 31 · prototype

```
void SEditorViewportGridPanel::UpdateAspectRatio(const float & AspectRatio)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132473)

Комментарий исходника

```
Hook to update the aspect ratio coming from the platform settings - called automatically externally to keep this up to date.
Use SetAspectRatioConstraint and SetAspectRatioMode(EAspectRatioMode::Constrained) to set a fixed aspect ratio.
```

<a id="sym-1132482"></a>

## SEditorViewportGridPanel::SetAspectRatioMode

Source/Editor/UnrealEd/Private/SEditorViewportGridPanel.h, строка 33 · prototype

```
void SEditorViewportGridPanel::SetAspectRatioMode(EAspectRatioMode ModeIn)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132474)

<a id="sym-1132483"></a>

## SEditorViewportGridPanel::GetAspectRatioMode

Source/Editor/UnrealEd/Private/SEditorViewportGridPanel.h, строка 34 · prototype

```
EAspectRatioMode SEditorViewportGridPanel::GetAspectRatioMode() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132475)

<a id="sym-1132484"></a>

## SEditorViewportGridPanel::SetAspectRatioConstraint

Source/Editor/UnrealEd/Private/SEditorViewportGridPanel.h, строка 35 · prototype

```
void SEditorViewportGridPanel::SetAspectRatioConstraint(const float & AspectRatio)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132476)

<a id="sym-1132485"></a>

## SEditorViewportToolBarButton::Construct

Source/Editor/UnrealEd/Private/SEditorViewportToolBarButton.cpp, строка 23 · function

```
void SEditorViewportToolBarButton::Construct(const FArguments & Declaration)
```

AST · строки 23–92

```
25 Записывает в OnClickedDelegate значение Declaration._OnClicked
26 Записывает в IsChecked значение Declaration._IsChecked
27 Объявляет — const TSharedRef<SWidget>& ContentSlotWidget = Declaration._Content.Widget;
29 Объявляет — bool bContentOverride = ContentSlotWidget != SNullWidget::NullWidget;
31 Объявляет — EUserInterfaceActionType ButtonType = Declaration._ButtonType;
34 Объявляет — const FName ImageStyleName = Declaration._Image.Get();
36 Объявляет — TSharedPtr<SWidget> ButtonWidget;
38 Если ( ButtonType == EUserInterfaceActionType::Button )
40   Объявляет — const FSlateBrush* Brush = FAppStyle::GetBrush( ImageStyleName );
42   Записывает в ButtonWidget значение SNew( SButton ) .ButtonStyle(Declaration._ButtonStyle) .OnClicked( OnClickedDelegate ) .HAlign( HAlign_Center ) .VAlign( VAlign_Center ) .ContentPadding(FMargin(4.f, 0.f)) [ // If we have a content override use it instead of the default image bContentOverride ? ContentSlotWidget : TSharedRef<SWidget>( SNew( SImage ) .Image( Brush ) ) ]
56 Иначе
59   Записывает в NormalBrush значение FAppStyle::GetBrush( ImageStyleName, ".Normal" )
60   Записывает в CheckedBrush значение FAppStyle::GetBrush( ImageStyleName, ".Checked" )
62   Если ( CheckedBrush->GetResourceName() == FName("Default") )
65     Записывает в CheckedBrush значение NormalBrush
68   Записывает в ButtonWidget значение SNew( SCheckBox ) .Style(Declaration._CheckBoxStyle) .OnCheckStateChanged( this, &SEditorViewportToolBarButton::OnCheckStateChanged ) .IsChecked( this, &SEditorViewportToolBarButton::OnIsChecked ) [ bContentOverride ? ContentSlotWidget : TSharedRef<SWidget>( SNew( SBox ) .Padding(0.0f) .VAlign( VAlign_Center ) .HAlign( HAlign_Center ) [ SNew( SImage ) .Image( this, &SEditorViewportToolBarButton::OnGetButtonImage ) .ColorAndOpacity(FSlateColor::UseForeground()) ]) ]
88 Операция — ChildSlot [ ButtonWidget.ToSharedRef() ]
```

<a id="sym-1132486"></a>

## SEditorViewportToolBarButton::OnCheckStateChanged

Source/Editor/UnrealEd/Private/SEditorViewportToolBarButton.cpp, строка 94 · function

```
void SEditorViewportToolBarButton::OnCheckStateChanged(ECheckBoxState NewCheckedState)
```

AST · строки 94–101

```
97 Если (OnClickedDelegate.IsBound() == true)
99   Вызывает OnClickedDelegate.Execute()
```

<a id="sym-1132487"></a>

## SEditorViewportToolBarButton::OnGetButtonImage

Source/Editor/UnrealEd/Private/SEditorViewportToolBarButton.cpp, строка 103 · function

```
const FSlateBrush * SEditorViewportToolBarButton::OnGetButtonImage() const
```

AST · строки 103–106

```
105 Возвращает IsChecked.Get() ? CheckedBrush : NormalBrush
```

<a id="sym-1132488"></a>

## SEditorViewportToolBarButton::OnIsChecked

Source/Editor/UnrealEd/Private/SEditorViewportToolBarButton.cpp, строка 108 · function

```
ECheckBoxState SEditorViewportToolBarButton::OnIsChecked() const
```

AST · строки 108–111

```
110 Возвращает IsChecked.Get() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1132489"></a>

## SEditorViewportToolbarMenu::Construct

Source/Editor/UnrealEd/Private/SEditorViewportToolBarMenu.cpp, строка 26 · function

```
void SEditorViewportToolbarMenu::Construct(const FArguments & Declaration)
```

AST · строки 26–114

```
28 Объявляет — const TAttribute<FText>& Label = Declaration._Label;
30 Вызывает SetToolTipText(FText::GetEmpty())
32 Объявляет — const FName ImageName = Declaration._Image;
33 Объявляет — const FSlateBrush* ImageBrush = FAppStyle::GetBrush( ImageName );
35 Записывает в LabelIconBrush значение Declaration._LabelIcon
37 Записывает в ParentToolBar значение Declaration._ParentToolBar
39 Объявляет — TSharedPtr<SWidget> ButtonContent;
42 Если ( ImageName != NAME_None )
44   Записывает в ButtonContent значение SNew(SBox) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(ImageBrush) .ColorAndOpacity(FSlateColor::UseForeground()) ]
54 Иначе
56   Если ( LabelIconBrush.IsBound() || LabelIconBrush.Get() != NULL )
59     Записывает в ButtonContent значение SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .AutoWidth() .Padding(4.0f, 0.0f, 4.f, 0.0f) [ SNew( SImage ) .Visibility(this, &SEditorViewportToolbarMenu::GetLabelIconVisibility) .Image(LabelIconBrush) .ColorAndOpacity(FSlateColor::UseForeground()) ] +SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 4.f, 0.0f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Label) ]
81   Иначе
84     Записывает в ButtonContent значение SNew(SBox) .VAlign(VAlign_Center) .Padding(FMargin(4.f, 0.f)) [ SNew( STextBlock ) .Text(Label) ]
95 Операция — ChildSlot [ SAssignNew(MenuAnchor, SMenuAnchor) .Placement(Declaration._MenuPlacement) .OnGetMenuContent(Declaration._OnGetMenuContent) ]
102 Вызывает MenuAnchor->SetContent( SNew( SEditorViewportToolBarMenuButton, MenuAnchor.ToSharedRef() ) .ContentPadding( FMargin(0.0f, 0.0f) ) .VAlign(VAlign_Center) .ButtonStyle(Declaration._MenuStyle) .ToolTipText(this, &SEditorViewportToolbarMenu::GetFilteredToolTipText, Declaration._ToolTipText) .OnClicked( this, &SEditorViewportToolbarMenu::OnMenuClicked ) .ForegroundColor(Declaration._ForegroundColor) [ ButtonContent.ToSharedRef() ] )
```

<a id="sym-1132490"></a>

## SEditorViewportToolbarMenu::GetFilteredToolTipText

Source/Editor/UnrealEd/Private/SEditorViewportToolBarMenu.cpp, строка 116 · function

```
FText SEditorViewportToolbarMenu::GetFilteredToolTipText(TAttribute<FText> ToolTipText) const
```

AST · строки 116–132

```
120 Если (TSharedPtr<SViewportToolBar> Toolbar = ParentToolBar.Pin())
122   Если (TSharedPtr<SMenuAnchor> OpenedMenu = Toolbar->GetOpenMenu().Pin())
124     Если (OpenedMenu->IsOpen())
126       Возвращает FText::GetEmpty()
131 Возвращает ToolTipText.Get()
```

<a id="sym-1132491"></a>

## SEditorViewportToolbarMenu::OnMenuClicked

Source/Editor/UnrealEd/Private/SEditorViewportToolBarMenu.cpp, строка 134 · function

```
FReply SEditorViewportToolbarMenu::OnMenuClicked()
```

AST · строки 134–156

```
137 Если (MenuAnchor->ShouldOpenDueToClick())
139   Вызывает MenuAnchor->SetIsOpen( true )
140   Если (TSharedPtr<SViewportToolBar> Toolbar = ParentToolBar.Pin())
142     Вызывает Toolbar->SetOpenMenu(MenuAnchor)
145 Иначе
147   Вызывает MenuAnchor->SetIsOpen( false )
148   Если (TSharedPtr<SViewportToolBar> Toolbar = ParentToolBar.Pin())
150     Объявляет — TSharedPtr<SMenuAnchor> NullAnchor;
151     Вызывает Toolbar->SetOpenMenu(NullAnchor)
155 Возвращает FReply::Handled()
```

<a id="sym-1132492"></a>

## SEditorViewportToolbarMenu::OnMouseEnter

Source/Editor/UnrealEd/Private/SEditorViewportToolBarMenu.cpp, строка 158 · function

```
void SEditorViewportToolbarMenu::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 158–175

```
160 Вызывает SCompoundWidget::OnMouseEnter(MyGeometry, MouseEvent)
162 Если (TSharedPtr<SViewportToolBar> Toolbar = ParentToolBar.Pin())
165   Если (TSharedPtr<SMenuAnchor> OpenedMenu = Toolbar->GetOpenMenu().Pin())
167     Если (OpenedMenu != MenuAnchor)
170       Вызывает Toolbar->SetOpenMenu( MenuAnchor )
171       Вызывает MenuAnchor->SetIsOpen( true )
```

<a id="sym-1132493"></a>

## SEditorViewportToolbarMenu::GetLabelIconVisibility

Source/Editor/UnrealEd/Private/SEditorViewportToolBarMenu.cpp, строка 177 · function

```
EVisibility SEditorViewportToolbarMenu::GetLabelIconVisibility() const
```

AST · строки 177–180

```
179 Возвращает LabelIconBrush.Get() != NULL ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1132494"></a>

## SEditorViewportToolbarMenu::GetParentToolBar

Source/Editor/UnrealEd/Private/SEditorViewportToolBarMenu.cpp, строка 182 · function

```
TWeakPtr<class SViewportToolBar> SEditorViewportToolbarMenu::GetParentToolBar() const
```

AST · строки 182–185

```
184 Возвращает ParentToolBar
```

<a id="sym-1132495"></a>

## SEditorViewportToolbarMenu::IsMenuOpen

Source/Editor/UnrealEd/Private/SEditorViewportToolBarMenu.cpp, строка 187 · function

```
bool SEditorViewportToolbarMenu::IsMenuOpen() const
```

Возвращает результат MenuAnchor->IsOpen без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает MenuAnchor->IsOpen()
```

<a id="sym-1132496"></a>

## SEditorViewportToolBarMenuButton::Construct

Source/Editor/UnrealEd/Private/SEditorViewportToolBarMenuButton.cpp, строка 8 · function

```
void SEditorViewportToolBarMenuButton::Construct(const FArguments & InArgs,TSharedRef<SMenuAnchor> InMenuAnchor)
```

AST · строки 8–26

```
10 Вызывает SButton::Construct(SButton::FArguments() // Allows users to drag with the mouse to select options after opening the menu .ClickMethod(EButtonClickMethod::MouseDown) .OnClicked(InArgs._OnClicked) .ForegroundColor(InArgs._ForegroundColor) .HAlign(InArgs._HAlign) .VAlign(InArgs._VAlign) .ContentPadding(InArgs._ContentPadding) .ButtonStyle(InArgs._ButtonStyle) [ InArgs._Content.Widget ] )
24 Вызывает SetAppearPressed(TAttribute<bool>::CreateSP(this, &SEditorViewportToolBarMenuButton::IsMenuOpen))
25 Записывает в MenuAnchor значение InMenuAnchor
```

<a id="sym-1132497"></a>

## SEditorViewportToolBarMenuButton::IsMenuOpen

Source/Editor/UnrealEd/Private/SEditorViewportToolBarMenuButton.cpp, строка 28 · function

```
bool SEditorViewportToolBarMenuButton::IsMenuOpen() const
```

AST · строки 28–36

```
30 Если (TSharedPtr<SMenuAnchor> MenuAnchorPinned = MenuAnchor.Pin())
32   Возвращает MenuAnchorPinned->IsOpen()
35 Возвращает false
```

<a id="sym-1132498"></a>

## SEditorViewportToolBarMenuButton::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Private/SEditorViewportToolBarMenuButton.h, строка 27 · function

```
SEditorViewportToolBarMenuButton::SLATE_BEGIN_ARGS(SEditorViewportToolBarMenuButton)
```

AST · строки 27–34

```
28 Инициализирует — : _ForegroundColor(FSlateColor::UseStyle()) , _HAlign(HAlign_Fill) , _VAlign(VAlign_Fill) , _ContentPadding(FMargin(4.0, 2.0)) , _ButtonStyle(&FCoreStyle::Get().GetWidgetStyle< FButtonStyle >("Button"))
33 Пустое тело функции.
```

<a id="sym-1132499"></a>

## SEditorViewportToolBarMenuButton::SLATE_ATTRIBUTE

Source/Editor/UnrealEd/Private/SEditorViewportToolBarMenuButton.h, строка 35 · prototype

```
SEditorViewportToolBarMenuButton::SLATE_ATTRIBUTE(FSlateColor,ForegroundColor)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1132500"></a>

## SEditorViewportToolBarMenuButton::IsMenuOpen

Source/Editor/UnrealEd/Private/SEditorViewportToolBarMenuButton.h, строка 47 · prototype

```
bool SEditorViewportToolBarMenuButton::IsMenuOpen() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132497)

<a id="sym-1132501"></a>

## SEditorViewportViewMenu::Construct

Source/Editor/UnrealEd/Private/SEditorViewportViewMenu.cpp, строка 18 · function

```
void SEditorViewportViewMenu::Construct(const FArguments & InArgs,TSharedRef<SEditorViewport> InViewport,TSharedRef<class SViewportToolBar> InParentToolBar)
```

AST · строки 18–33

```
20 Записывает в Viewport значение InViewport
21 Записывает в MenuName значение BaseMenuName
22 Записывает в MenuExtenders значение InArgs._MenuExtenders
24 Вызывает SEditorViewportToolbarMenu::Construct ( SEditorViewportToolbarMenu::FArguments() .ParentToolBar( InParentToolBar) .Cursor( EMouseCursor::Default ) .Label(this, &SEditorViewportViewMenu::GetViewMenuLabel) .LabelIcon(this, &SEditorViewportViewMenu::GetViewMenuLabelIcon) .OnGetMenuContent( this, &SEditorViewportViewMenu::GenerateViewMenuContent ) )
```

<a id="sym-1132502"></a>

## SEditorViewportViewMenu::GetViewMenuLabel

Source/Editor/UnrealEd/Private/SEditorViewportViewMenu.cpp, строка 35 · function

```
FText SEditorViewportViewMenu::GetViewMenuLabel() const
```

Возвращает результат UE::UnrealEd::GetViewModesSubmenuLabel с аргументами Viewport. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает UE::UnrealEd::GetViewModesSubmenuLabel(Viewport)
```

<a id="sym-1132503"></a>

## SEditorViewportViewMenu::GetViewMenuLabelIcon

Source/Editor/UnrealEd/Private/SEditorViewportViewMenu.cpp, строка 40 · function

```
const FSlateBrush * SEditorViewportViewMenu::GetViewMenuLabelIcon() const
```

AST · строки 40–54

```
43 Объявляет — TSharedPtr< SEditorViewport > PinnedViewport = Viewport.Pin();
44 Если ( PinnedViewport.IsValid() )
46   Объявляет — const TSharedPtr<FEditorViewportClient> ViewportClient = PinnedViewport->GetViewportClient();
47   Вызывает check(ViewportClient.IsValid())
48   Объявляет — const EViewModeIndex ViewMode = ViewportClient->GetViewMode();
50   Возвращает UViewModeUtils::GetViewModeDisplayIcon(ViewMode)
53 Возвращает FStyleDefaults::GetNoBrush()
```

<a id="sym-1132504"></a>

## SEditorViewportViewMenu::RegisterMenus

Source/Editor/UnrealEd/Private/SEditorViewportViewMenu.cpp, строка 56 · function

```
void SEditorViewportViewMenu::RegisterMenus() const
```

AST · строки 56–77

```
61 Объявляет — static bool bDidRegisterMenu = false;
62 Если (!bDidRegisterMenu)
64   Записывает в bDidRegisterMenu значение true
68   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(BaseMenuName, NAME_None, EMultiBoxType::Menu, false);
69   Вызывает Menu->AddDynamicSection("BaseSection", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { if (UEditorViewportViewMenuContext* Context = InMenu->FindContext<UEditorViewportViewMenuContext>()) { Context->EditorViewportViewMenu.Pin()->FillViewMenu(InMenu); } }))
```

<a id="sym-1132505"></a>

## SEditorViewportViewMenu::RegisterMenus::__anon172682df0102

Source/Editor/UnrealEd/Private/SEditorViewportViewMenu.cpp, строка 70 · function

```
SEditorViewportViewMenu::RegisterMenus::__anon172682df0102(UToolMenu* InMenu)
```

Лямбда AST · строки 70–75

```
69 Захват лямбды — []
71 Если (UEditorViewportViewMenuContext* Context = InMenu->FindContext<UEditorViewportViewMenuContext>())
73   Вызывает Context->EditorViewportViewMenu.Pin()->FillViewMenu(InMenu)
```

<a id="sym-1132506"></a>

## SEditorViewportViewMenu::GenerateViewMenuContent

Source/Editor/UnrealEd/Private/SEditorViewportViewMenu.cpp, строка 79 · function

```
TSharedRef<SWidget> SEditorViewportViewMenu::GenerateViewMenuContent() const
```

AST · строки 79–88

```
81 Вызывает RegisterMenus()
83 Объявляет — UEditorViewportViewMenuContext* ContextObject = NewObject<UEditorViewportViewMenuContext>();
84 Записывает в ContextObject->EditorViewportViewMenu значение SharedThis(this)
86 Объявляет — FToolMenuContext MenuContext(Viewport.Pin()->GetCommandList(), MenuExtenders, ContextObject);
87 Возвращает UToolMenus::Get()->GenerateWidget(MenuName, MenuContext)
```

<a id="sym-1132507"></a>

## SEditorViewportViewMenu::FillViewMenu

Source/Editor/UnrealEd/Private/SEditorViewportViewMenu.cpp, строка 90 · function

```
void SEditorViewportViewMenu::FillViewMenu(UToolMenu * Menu) const
```

AST · строки 90–110

```
92 Объявляет — UE::UnrealEd::IsViewModeSupportedDelegate IsViewModeSupported = UE::UnrealEd::IsViewModeSupportedDelegate::CreateLambda( [WeakToolBar = ParentToolBar](EViewModeIndex ViewModeIndex) -> bool { if (TSharedPtr<SViewportToolBar> ToolBar = WeakToolBar.Pin()) { return ToolBar->IsViewModeSupported(ViewModeIndex); } return true; });
103 Объявляет — UUnrealEdViewportToolbarContext* const ContextObject = NewObject<UUnrealEdViewportToolbarContext>();
104 Записывает в ContextObject->Viewport значение Viewport
105 Вызывает Menu->Context.AddObject(ContextObject)
108 Вызывает UE::UnrealEd::PopulateViewModesMenu(Menu)
109 Вызывает UE::UnrealEd::AddExposureSection(Menu, Viewport.Pin())
```

<a id="sym-1132508"></a>

## SEditorViewportViewMenu::FillViewMenu::__anon172682df0202

Source/Editor/UnrealEd/Private/SEditorViewportViewMenu.cpp, строка 93 · function

```
bool SEditorViewportViewMenu::FillViewMenu::__anon172682df0202(EViewModeIndex ViewModeIndex)
```

Лямбда AST · строки 93–99

```
93 Захват лямбды — [WeakToolBar = ParentToolBar]
94 Если (TSharedPtr<SViewportToolBar> ToolBar = WeakToolBar.Pin())
96   Возвращает ToolBar->IsViewModeSupported(ViewModeIndex)
98 Возвращает true
```

<a id="sym-1132509"></a>

## SFbxSceneOptionWindow::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Private/SFbxSceneOptionWindow.h, строка 27 · function

```
SFbxSceneOptionWindow::SLATE_BEGIN_ARGS(SFbxSceneOptionWindow)
```

AST · строки 27–40

```
28 Инициализирует — : _SceneInfo(nullptr) , _SceneInfoOriginal(nullptr) , _MeshStatusMap(nullptr) , _CanReimportHierarchy(false) , _NodeStatusMap(nullptr) , _GlobalImportSettings(nullptr) , _SceneImportOptionsDisplay(nullptr) , _SceneImportOptionsStaticMeshDisplay(nullptr) , _OverrideNameOptionsMap(nullptr) , _SceneImportOptionsSkeletalMeshDisplay(nullptr) , _OwnerWindow() , _FullPath(TEXT(""))
40 Пустое тело функции.
```

<a id="sym-1132510"></a>

## SFbxSceneOptionWindow::SFbxSceneOptionWindow

Source/Editor/UnrealEd/Private/SFbxSceneOptionWindow.h, строка 58 · prototype

```
SFbxSceneOptionWindow::SFbxSceneOptionWindow()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128064)

<a id="sym-1132511"></a>

## SFbxSceneOptionWindow::~SFbxSceneOptionWindow

Source/Editor/UnrealEd/Private/SFbxSceneOptionWindow.h, строка 59 · prototype

```
SFbxSceneOptionWindow::~SFbxSceneOptionWindow()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128065)

<a id="sym-1132512"></a>

## SFbxSceneOptionWindow::Construct

Source/Editor/UnrealEd/Private/SFbxSceneOptionWindow.h, строка 61 · prototype

```
void SFbxSceneOptionWindow::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128086)

<a id="sym-1132513"></a>

## SFbxSceneOptionWindow::SupportsKeyboardFocus

Source/Editor/UnrealEd/Private/SFbxSceneOptionWindow.h, строка 62 · function

```
bool SFbxSceneOptionWindow::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–62

```
62 Возвращает true
```

<a id="sym-1132514"></a>

## SFbxSceneOptionWindow::CloseFbxSceneOption

Source/Editor/UnrealEd/Private/SFbxSceneOptionWindow.h, строка 64 · prototype

```
void SFbxSceneOptionWindow::CloseFbxSceneOption()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128087)

<a id="sym-1132515"></a>

## SFbxSceneOptionWindow::OnImport

Source/Editor/UnrealEd/Private/SFbxSceneOptionWindow.h, строка 66 · function

```
FReply SFbxSceneOptionWindow::OnImport()
```

AST · строки 66–71

```
68 Записывает в bShouldImport значение true
69 Вызывает CloseFbxSceneOption()
70 Возвращает FReply::Handled()
```

<a id="sym-1132516"></a>

## SFbxSceneOptionWindow::OnCancel

Source/Editor/UnrealEd/Private/SFbxSceneOptionWindow.h, строка 73 · function

```
FReply SFbxSceneOptionWindow::OnCancel()
```

AST · строки 73–78

```
75 Записывает в bShouldImport значение false
76 Вызывает CloseFbxSceneOption()
77 Возвращает FReply::Handled()
```

<a id="sym-1132517"></a>

## SFbxSceneOptionWindow::OnKeyDown

Source/Editor/UnrealEd/Private/SFbxSceneOptionWindow.h, строка 80 · function

```
FReply SFbxSceneOptionWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 80–88

```
82 Если ( InKeyEvent.GetKey() == EKeys::Escape )
84   Возвращает OnCancel()
87 Возвращает FReply::Unhandled()
```

<a id="sym-1132518"></a>

## SFbxSceneOptionWindow::ShouldImport

Source/Editor/UnrealEd/Private/SFbxSceneOptionWindow.h, строка 90 · function

```
bool SFbxSceneOptionWindow::ShouldImport() const
```

AST · строки 90–93

```
92 Возвращает bShouldImport
```

<a id="sym-1132519"></a>

## SFbxSceneOptionWindow::OnToggleReimportHierarchy

Source/Editor/UnrealEd/Private/SFbxSceneOptionWindow.h, строка 95 · prototype

```
void SFbxSceneOptionWindow::OnToggleReimportHierarchy(ECheckBoxState CheckType)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128079)

<a id="sym-1132520"></a>

## SFbxSceneOptionWindow::IsReimportHierarchyChecked

Source/Editor/UnrealEd/Private/SFbxSceneOptionWindow.h, строка 96 · prototype

```
ECheckBoxState SFbxSceneOptionWindow::IsReimportHierarchyChecked() const
```

[Разбор связанной реализации](symbols-1129.md#sym-1128080)

<a id="sym-1132521"></a>

## SFbxSceneOptionWindow::OnToggleBakePivotInVertex

Source/Editor/UnrealEd/Private/SFbxSceneOptionWindow.h, строка 97 · prototype

```
void SFbxSceneOptionWindow::OnToggleBakePivotInVertex(ECheckBoxState CheckType)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128081)

<a id="sym-1132522"></a>

## SFbxSceneOptionWindow::IsBakePivotInVertexChecked

Source/Editor/UnrealEd/Private/SFbxSceneOptionWindow.h, строка 98 · prototype

```
ECheckBoxState SFbxSceneOptionWindow::IsBakePivotInVertexChecked() const
```

[Разбор связанной реализации](symbols-1129.md#sym-1128082)

<a id="sym-1132523"></a>

## SFbxSceneOptionWindow::GetMaterialBasePath

Source/Editor/UnrealEd/Private/SFbxSceneOptionWindow.h, строка 101 · prototype

```
FText SFbxSceneOptionWindow::GetMaterialBasePath() const
```

[Разбор связанной реализации](symbols-1129.md#sym-1128072)

Комментарий исходника

```
Material UI
```

<a id="sym-1132524"></a>

## SFbxSceneOptionWindow::OnMaterialBasePathCommited

Source/Editor/UnrealEd/Private/SFbxSceneOptionWindow.h, строка 102 · prototype

```
void SFbxSceneOptionWindow::OnMaterialBasePathCommited(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128074)

<a id="sym-1132525"></a>

## SFbxSceneOptionWindow::OnMaterialBasePathBrowse

Source/Editor/UnrealEd/Private/SFbxSceneOptionWindow.h, строка 103 · prototype

```
FReply SFbxSceneOptionWindow::OnMaterialBasePathBrowse()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128075)

<a id="sym-1132526"></a>

## SFbxSceneOptionWindow::GetMaterialBasePathTextColor

Source/Editor/UnrealEd/Private/SFbxSceneOptionWindow.h, строка 104 · prototype

```
FSlateColor SFbxSceneOptionWindow::GetMaterialBasePathTextColor() const
```

[Разбор связанной реализации](symbols-1129.md#sym-1128076)

<a id="sym-1132527"></a>

## SFbxSceneOptionWindow::CopyFbxOptionsToFbxOptions

Source/Editor/UnrealEd/Private/SFbxSceneOptionWindow.h, строка 106 · prototype

```
void SFbxSceneOptionWindow::CopyFbxOptionsToFbxOptions(UnFbx::FBXImportOptions * SourceOptions,UnFbx::FBXImportOptions * DestinationOptions)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128089)

<a id="sym-1132528"></a>

## SFbxSceneOptionWindow::CopyStaticMeshOptionsToFbxOptions

Source/Editor/UnrealEd/Private/SFbxSceneOptionWindow.h, строка 108 · prototype

```
void SFbxSceneOptionWindow::CopyStaticMeshOptionsToFbxOptions(UnFbx::FBXImportOptions * ImportSettings,class UFbxSceneImportOptionsStaticMesh * StaticMeshOptions)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128090)

<a id="sym-1132529"></a>

## SFbxSceneOptionWindow::CopyFbxOptionsToStaticMeshOptions

Source/Editor/UnrealEd/Private/SFbxSceneOptionWindow.h, строка 109 · prototype

```
void SFbxSceneOptionWindow::CopyFbxOptionsToStaticMeshOptions(UnFbx::FBXImportOptions * ImportSettings,class UFbxSceneImportOptionsStaticMesh * StaticMeshOptions)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128091)

<a id="sym-1132530"></a>

## SFbxSceneOptionWindow::CopySkeletalMeshOptionsToFbxOptions

Source/Editor/UnrealEd/Private/SFbxSceneOptionWindow.h, строка 111 · prototype

```
void SFbxSceneOptionWindow::CopySkeletalMeshOptionsToFbxOptions(UnFbx::FBXImportOptions * ImportSettings,class UFbxSceneImportOptionsSkeletalMesh * SkeletalMeshOptions)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128092)

<a id="sym-1132531"></a>

## SFbxSceneOptionWindow::CopyFbxOptionsToSkeletalMeshOptions

Source/Editor/UnrealEd/Private/SFbxSceneOptionWindow.h, строка 112 · prototype

```
void SFbxSceneOptionWindow::CopyFbxOptionsToSkeletalMeshOptions(UnFbx::FBXImportOptions * ImportSettings,class UFbxSceneImportOptionsSkeletalMesh * SkeletalMeshOptions)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128093)

<a id="sym-1132532"></a>

## SFbxSceneOptionWindow::OnFinishedChangingPropertiesSceneTabDetailView

Source/Editor/UnrealEd/Private/SFbxSceneOptionWindow.h, строка 114 · prototype

```
void SFbxSceneOptionWindow::OnFinishedChangingPropertiesSceneTabDetailView(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128068)

<a id="sym-1132533"></a>

## SFbxSceneOptionWindow::CanCloseTab

Source/Editor/UnrealEd/Private/SFbxSceneOptionWindow.h, строка 118 · prototype

```
bool SFbxSceneOptionWindow::CanCloseTab()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128067)

<a id="sym-1132534"></a>

## SFbxSceneOptionWindow::CanImport

Source/Editor/UnrealEd/Private/SFbxSceneOptionWindow.h, строка 120 · prototype

```
bool SFbxSceneOptionWindow::CanImport() const
```

[Разбор связанной реализации](symbols-1129.md#sym-1128088)

<a id="sym-1132535"></a>

## SFbxSceneOptionWindow::InitAllTabs

Source/Editor/UnrealEd/Private/SFbxSceneOptionWindow.h, строка 122 · prototype

```
void SFbxSceneOptionWindow::InitAllTabs()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128085)

<a id="sym-1132536"></a>

## SFbxSceneOptionWindow::SpawnDockTab

Source/Editor/UnrealEd/Private/SFbxSceneOptionWindow.h, строка 123 · prototype

```
TSharedPtr<SWidget> SFbxSceneOptionWindow::SpawnDockTab()
```

[Разбор связанной реализации](symbols-1129.md#sym-1128084)

<a id="sym-1132537"></a>

## SFbxSceneOptionWindow::SpawnSceneTab

Source/Editor/UnrealEd/Private/SFbxSceneOptionWindow.h, строка 124 · prototype

```
TSharedRef<SDockTab> SFbxSceneOptionWindow::SpawnSceneTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128066)

<a id="sym-1132538"></a>

## SFbxSceneOptionWindow::SpawnStaticMeshTab

Source/Editor/UnrealEd/Private/SFbxSceneOptionWindow.h, строка 125 · prototype

```
TSharedRef<SDockTab> SFbxSceneOptionWindow::SpawnStaticMeshTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128069)

<a id="sym-1132539"></a>

## SFbxSceneOptionWindow::SpawnSkeletalMeshTab

Source/Editor/UnrealEd/Private/SFbxSceneOptionWindow.h, строка 126 · prototype

```
TSharedRef<SDockTab> SFbxSceneOptionWindow::SpawnSkeletalMeshTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128071)

<a id="sym-1132540"></a>

## SFbxSceneOptionWindow::SpawnMaterialTab

Source/Editor/UnrealEd/Private/SFbxSceneOptionWindow.h, строка 127 · prototype

```
TSharedRef<SDockTab> SFbxSceneOptionWindow::SpawnMaterialTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128077)

<a id="sym-1132541"></a>

## SFbxSceneOptionWindow::SpawnSceneReimportTab

Source/Editor/UnrealEd/Private/SFbxSceneOptionWindow.h, строка 129 · prototype

```
TSharedRef<SDockTab> SFbxSceneOptionWindow::SpawnSceneReimportTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128078)

<a id="sym-1132542"></a>

## SFbxSceneOptionWindow::SpawnStaticMeshReimportTab

Source/Editor/UnrealEd/Private/SFbxSceneOptionWindow.h, строка 130 · prototype

```
TSharedRef<SDockTab> SFbxSceneOptionWindow::SpawnStaticMeshReimportTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128083)

<a id="sym-1132543"></a>

## SFbxSceneOptionWindow::SpawnSkeletalMeshReimportTab

Source/Editor/UnrealEd/Private/SFbxSceneOptionWindow.h, строка 131 · prototype

```
TSharedRef<SDockTab> SFbxSceneOptionWindow::SpawnSkeletalMeshReimportTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1129.md#sym-1128070)

<a id="sym-1132544"></a>

## FKeyTreeInfo::FKeyTreeInfo

Source/Editor/UnrealEd/Private/SKeySelector.cpp, строка 55 · function

```
FKeyTreeInfo::FKeyTreeInfo(FText InName,TSharedPtr<FKey> InKey)
```

AST · строки 55–59

```
56 Инициализирует — : Name(InName) , Key(InKey)
58 Пустое тело функции.
```

<a id="sym-1132545"></a>

## FKeyTreeInfo::FKeyTreeInfo

Source/Editor/UnrealEd/Private/SKeySelector.cpp, строка 61 · function

```
FKeyTreeInfo::FKeyTreeInfo(TSharedPtr<FKeyTreeInfo> InInfo)
```

AST · строки 61–65

```
62 Инициализирует — : Name(InInfo->Name) , Key(InInfo->Key)
64 Пустое тело функции.
```

<a id="sym-1132546"></a>

## FKeyTreeInfo::GetDescription

Source/Editor/UnrealEd/Private/SKeySelector.cpp, строка 67 · function

```
FText FKeyTreeInfo::GetDescription() const
```

AST · строки 67–77

```
69 Если (Key.IsValid())
71   Возвращает Key->GetDisplayName()
73 Иначе
75   Возвращает Name
```

<a id="sym-1132547"></a>

## FKeyTreeInfo::GetKey

Source/Editor/UnrealEd/Private/SKeySelector.cpp, строка 79 · function

```
TSharedPtr<FKey> FKeyTreeInfo::GetKey() const
```

AST · строки 79–82

```
81 Возвращает Key
```

<a id="sym-1132548"></a>

## FKeyTreeInfo::MatchesSearchTokens

Source/Editor/UnrealEd/Private/SKeySelector.cpp, строка 84 · function

```
bool FKeyTreeInfo::MatchesSearchTokens(const TArray<FString> & SearchTokens)
```

AST · строки 84–97

```
86 Объявляет — FString Description = GetDescription().ToString();
88 Перебор — for (auto Token : SearchTokens)
90   Если (!Description.Contains(Token))
92     Возвращает false
96 Возвращает true
```

<a id="sym-1132549"></a>

## SKeySelector::Construct

Source/Editor/UnrealEd/Private/SKeySelector.cpp, строка 100 · function

```
void SKeySelector::Construct(const FArguments & InArgs)
```

AST · строки 100–195

```
102 Записывает в SearchText значение FText::GetEmpty()
104 Записывает в OnKeyChanged значение InArgs._OnKeyChanged
105 Записывает в CurrentKey значение InArgs._CurrentKey
106 Записывает в AllowChangeKey значение InArgs._AllowKeyChange
108 Объявляет — TMap<FName, FKeyTreeItem> TreeRootsForCatgories;
111 Вызывает TreeRootsForCatgories.Add(EKeys::NAME_GamepadCategory, *new (KeyTreeRoot) FKeyTreeItem(MakeShareable(new FKeyTreeInfo(EKeys::GetMenuCategoryDisplayName(EKeys::NAME_GamepadCategory), nullptr))))
112 Вызывает TreeRootsForCatgories.Add(EKeys::NAME_KeyboardCategory, *new (KeyTreeRoot) FKeyTreeItem(MakeShareable(new FKeyTreeInfo(EKeys::GetMenuCategoryDisplayName(EKeys::NAME_KeyboardCategory), nullptr))))
113 Вызывает TreeRootsForCatgories.Add(EKeys::NAME_MouseCategory, *new (KeyTreeRoot) FKeyTreeItem(MakeShareable(new FKeyTreeInfo(EKeys::GetMenuCategoryDisplayName(EKeys::NAME_MouseCategory), nullptr))))
115 Объявляет — TArray<FKey> AllKeys;
116 Вызывает EKeys::GetAllKeys(AllKeys)
118 Перебор — for (FKey Key : AllKeys)
120   Если (Key.IsBindableToActions() && (!InArgs._FilterBlueprintBindable || Key.IsBindableInBlueprints()))
122     Объявляет — const FName KeyMenuCategory = Key.GetMenuCategory();
123     Объявляет — FKeyTreeItem* KeyCategory = TreeRootsForCatgories.Find(KeyMenuCategory);
124     Если (KeyCategory == nullptr)
126       Записывает в KeyCategory значение new (KeyTreeRoot) FKeyTreeItem(MakeShareable(new FKeyTreeInfo(EKeys::GetMenuCategoryDisplayName(KeyMenuCategory), nullptr)))
127       Вызывает TreeRootsForCatgories.Add(KeyMenuCategory, *KeyCategory)
129     Вызывает (*KeyCategory)->Children.Add(MakeShareable(new FKeyTreeInfo(FText(), MakeShareable(new FKey(Key)))))
134 Если (InArgs._AllowClear)
136   Операция — new (KeyTreeRoot) FKeyTreeItem(MakeShareable(new FKeyTreeInfo(FText(), MakeShareable(new FKey(EKeys::Invalid)))))
139 Записывает в TreeViewWidth значение InArgs._TreeViewWidth
140 Записывает в TreeViewHeight значение InArgs._TreeViewHeight
141 Записывает в CategoryFont значение FCoreStyle::GetDefaultFontStyle("Bold", 9)
142 Записывает в KeyFont значение FCoreStyle::GetDefaultFontStyle("Regular", 10)
144 Записывает в FilteredKeyTreeRoot значение KeyTreeRoot
146 Операция — this->ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .PressMethod(EButtonPressMethod::DownAndUp) .ToolTipText(this, &SKeySelector::GetKeyTooltip) .OnClicked(this, &SKeySelector::ListenForInput) .IsEnabled(this, &SKeySelector::CanChangeKey) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(this, &SKeySelector::GetKeyIconImage) .ColorAndOpacity(this, &SKeySelector::GetKeyIconColor) ] ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) [ SAssignNew(KeyComboButton, SComboButton) .OnGetMenuContent(this, &SKeySelector::GetMenuContent) .ContentPadding(0.0f) .ToolTipText(this, &SKeySelector::GetKeyDescriptionToolTip) // Longer key descriptions can overrun the visible space in the combo button if the parent width is constrained, so we reflect them in the tooltip too. .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.f, 0.f) .AutoWidth() + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(this, &SKeySelector::GetKeyDescription) .Font(InArgs._Font) ] ] ] ]
```

<a id="sym-1132550"></a>

## SKeySelector::GetKeyDescription

Source/Editor/UnrealEd/Private/SKeySelector.cpp, строка 200 · function

```
FText SKeySelector::GetKeyDescription() const
```

AST · строки 200–208

```
202 Объявляет — TOptional<FKey> CurrentKeyValue = CurrentKey.Get();
203 Если (CurrentKeyValue.IsSet())
205   Возвращает CurrentKeyValue.GetValue().GetDisplayName()
207 Возвращает LOCTEXT("MultipleValues", "Multiple Values")
```

<a id="sym-1132551"></a>

## SKeySelector::GetKeyDescriptionToolTip

Source/Editor/UnrealEd/Private/SKeySelector.cpp, строка 210 · function

```
FText SKeySelector::GetKeyDescriptionToolTip() const
```

AST · строки 210–218

```
212 Объявляет — TOptional<FKey> CurrentKeyValue = CurrentKey.Get();
213 Если (CurrentKeyValue.IsSet())
215   Возвращает CurrentKeyValue.GetValue().GetDisplayName()
217 Возвращает LOCTEXT("MultipleValues", "Multiple Values")
```

<a id="sym-1132552"></a>

## SKeySelector::GetKeyIconImage

Source/Editor/UnrealEd/Private/SKeySelector.cpp, строка 220 · function

```
const FSlateBrush * SKeySelector::GetKeyIconImage() const
```

AST · строки 220–233

```
222 Объявляет — TOptional<FKey> CurrentKeyValue = CurrentKey.Get();
223 Если (CurrentKeyValue.IsSet())
225   Объявляет — const FKey& Key = CurrentKeyValue.GetValue();
226   Если (Key.IsValid() && (Key.IsDeprecated() || !Key.IsBindableToActions()))
228     Возвращает FAppStyle::GetBrush("Icons.Warning")
230   Возвращает GetIconFromKey(CurrentKeyValue.GetValue())
232 Возвращает nullptr
```

<a id="sym-1132553"></a>

## SKeySelector::GetKeyTooltip

Source/Editor/UnrealEd/Private/SKeySelector.cpp, строка 235 · function

```
FText SKeySelector::GetKeyTooltip() const
```

AST · строки 235–259

```
237 Если (!bEnabledFromKeyStructCustomization)
239   Возвращает DisabledSelectorToolTip
242 Объявляет — TOptional<FKey> CurrentKeyValue = CurrentKey.Get();
243 Если (CurrentKeyValue.IsSet())
245   Объявляет — const FKey& Key = CurrentKeyValue.GetValue();
246   Если (Key.IsValid())
248     Если (Key.IsDeprecated())
250       Возвращает LOCTEXT("KeySelectorDeprecated", "The selected key has been deprecated.")
252     Иначе
252       Если (!Key.IsBindableToActions())
254         Возвращает LOCTEXT("KeySelectorNotBindable", "The selected key can't be bound to actions.")
258 Возвращает LOCTEXT("KeySelector", "Select the key value.")
```

<a id="sym-1132554"></a>

## SKeySelector::GetKeyIconColor

Source/Editor/UnrealEd/Private/SKeySelector.cpp, строка 261 · function

```
FSlateColor SKeySelector::GetKeyIconColor() const
```

AST · строки 261–265

```
264 Возвращает bListenForNextInput ? FLinearColor(0.953f, 0.612f, 0.071f) : FLinearColor::White
```

<a id="sym-1132555"></a>

## SKeySelector::ListenForInput

Source/Editor/UnrealEd/Private/SKeySelector.cpp, строка 270 · function

```
FReply SKeySelector::ListenForInput()
```

AST · строки 270–278

```
272 Если (!bListenForNextInput && CanChangeKey())
274   Записывает в bListenForNextInput значение true
275   Возвращает FReply::Handled().CaptureMouse(SharedThis(this)).SetUserFocus(SharedThis(this))
277 Возвращает FReply::Unhandled()
```

<a id="sym-1132556"></a>

## SKeySelector::ProcessHeardInput

Source/Editor/UnrealEd/Private/SKeySelector.cpp, строка 280 · function

```
FReply SKeySelector::ProcessHeardInput(FKey KeyHeard)
```

AST · строки 280–293

```
282 Вызывает ensure(CanChangeKey())
284 Если (bListenForNextInput)
286   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeKey", "Change Key Value"));
287   Вызывает OnKeyChanged.ExecuteIfBound(MakeShareable(new FKey(KeyHeard)))
289   Записывает в bListenForNextInput значение false
290   Возвращает FReply::Handled().ReleaseMouseCapture().ClearUserFocus(EFocusCause::Cleared)
292 Возвращает FReply::Unhandled()
```

<a id="sym-1132557"></a>

## SKeySelector::OnKeyDown

Source/Editor/UnrealEd/Private/SKeySelector.cpp, строка 295 · function

```
FReply SKeySelector::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 295–308

```
297 Если (bListenForNextInput)
300   Если (InKeyEvent.GetKey().IsButtonAxis())
302     Возвращает FReply::Unhandled()
305   Возвращает ProcessHeardInput(InKeyEvent.GetKey())
307 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-1132558"></a>

## SKeySelector::OnMouseButtonDown

Source/Editor/UnrealEd/Private/SKeySelector.cpp, строка 310 · function

```
FReply SKeySelector::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 310–317

```
312 Если (bListenForNextInput)
314   Возвращает ProcessHeardInput(MouseEvent.GetEffectingButton())
316 Возвращает SCompoundWidget::OnMouseButtonDown(MyGeometry, MouseEvent)
```

<a id="sym-1132559"></a>

## SKeySelector::OnMouseWheel

Source/Editor/UnrealEd/Private/SKeySelector.cpp, строка 319 · function

```
FReply SKeySelector::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 319–327

```
321 Если (bListenForNextInput)
324   Возвращает ProcessHeardInput(EKeys::MouseWheelAxis)
326 Возвращает SCompoundWidget::OnMouseWheel(MyGeometry, MouseEvent)
```

<a id="sym-1132560"></a>

## SKeySelector::OnMouseMove

Source/Editor/UnrealEd/Private/SKeySelector.cpp, строка 329 · function

```
FReply SKeySelector::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат SCompoundWidget::OnMouseMove с аргументами MyGeometry, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 329–334

```
333 Возвращает SCompoundWidget::OnMouseMove(MyGeometry, MouseEvent)
```

<a id="sym-1132561"></a>

## SKeySelector::OnAnalogValueChanged

Source/Editor/UnrealEd/Private/SKeySelector.cpp, строка 336 · function

```
FReply SKeySelector::OnAnalogValueChanged(const FGeometry & MyGeometry,const FAnalogInputEvent & InAnalogInputEvent)
```

AST · строки 336–349

```
338 Если (bListenForNextInput)
341   Если (FMath::Abs(InAnalogInputEvent.GetAnalogValue()) < 0.5f)
343     Возвращает FReply::Handled()
346   Возвращает ProcessHeardInput(InAnalogInputEvent.GetKey())
348 Возвращает SCompoundWidget::OnAnalogValueChanged(MyGeometry, InAnalogInputEvent)
```

<a id="sym-1132562"></a>

## SKeySelector::GenerateKeyTreeRow

Source/Editor/UnrealEd/Private/SKeySelector.cpp, строка 353 · function

```
TSharedRef<ITableRow> SKeySelector::GenerateKeyTreeRow(FKeyTreeItem InItem,const TSharedRef<STableViewBase> & OwnerTree)
```

AST · строки 353–387

```
355 Объявляет — const bool bIsCategory = !InItem->GetKey().IsValid();
356 Объявляет — const FText Description = InItem->GetDescription();
359 Объявляет — const FSlateBrush* IconBrush = nullptr;
360 Если (InItem->GetKey().IsValid())
362   Записывает в IconBrush значение GetIconFromKey(*InItem->GetKey().Get())
365 Возвращает SNew(SComboRow<FKeyTreeItem>, OwnerTree) .ToolTip(IDocumentation::Get()->CreateToolTip(Description, nullptr, BigTooltipDocLink, Description.ToString())) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(1.f) [ SNew(SImage) .Image(IconBrush) .Visibility(bIsCategory ? EVisibility::Collapsed : EVisibility::Visible) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(1.f) [ SNew(STextBlock) .Text(Description) .HighlightText(SearchText) .Font(bIsCategory ? CategoryFont : KeyFont) ] ]
```

<a id="sym-1132563"></a>

## SKeySelector::OnKeySelectionChanged

Source/Editor/UnrealEd/Private/SKeySelector.cpp, строка 389 · function

```
void SKeySelector::OnKeySelectionChanged(FKeyTreeItem Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 389–423

```
392 Если (SelectInfo == ESelectInfo::OnNavigation)
394   Завершает вызов без значения
398 Если (Selection.IsValid() && CanChangeKey())
400   Если (Selection->GetKey().IsValid())
402     Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeKey", "Change Key Value"));
404     Вызывает KeyComboButton->SetIsOpen(false)
406     Вызывает OnKeyChanged.ExecuteIfBound(Selection->GetKey())
408   Иначе
411     Если (Selection->Children.Num() > 0)
413       Объявляет — const bool bIsExpanded = KeyTreeView->IsItemExpanded(Selection);
414       Вызывает KeyTreeView->SetItemExpansion(Selection, !bIsExpanded)
416       Если (SelectInfo == ESelectInfo::OnMouseClick)
418         Вызывает KeyTreeView->ClearSelection()
```

<a id="sym-1132564"></a>

## SKeySelector::GetKeyChildren

Source/Editor/UnrealEd/Private/SKeySelector.cpp, строка 425 · function

```
void SKeySelector::GetKeyChildren(FKeyTreeItem InItem,TArray<FKeyTreeItem> & OutChildren)
```

Выполняет присваивание OutChildren из InItem->Children. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 425–428

```
427 Записывает в OutChildren значение InItem->Children
```

<a id="sym-1132565"></a>

## SKeySelector::CanChangeKey

Source/Editor/UnrealEd/Private/SKeySelector.cpp, строка 430 · function

```
bool SKeySelector::CanChangeKey() const
```

Возвращает результат AllowChangeKey.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–433

```
432 Возвращает AllowChangeKey.Get()
```

<a id="sym-1132566"></a>

## SKeySelector::GetMenuContent

Source/Editor/UnrealEd/Private/SKeySelector.cpp, строка 435 · function

```
TSharedRef<SWidget> SKeySelector::GetMenuContent()
```

AST · строки 435–491

```
437 Если (!MenuContent.IsValid())
440   Вызывает SAssignNew(KeyTreeView, SKeyTreeView) .TreeItemsSource(&FilteredKeyTreeRoot) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SKeySelector::GenerateKeyTreeRow) .OnSelectionChanged(this, &SKeySelector::OnKeySelectionChanged) .OnGetChildren(this, &SKeySelector::GetKeyChildren) .IsEnabled(this, &SKeySelector::CanChangeKey)
448   Вызывает SAssignNew(FilterTextBox, SSearchBox) .OnTextChanged(this, &SKeySelector::OnFilterTextChanged) .OnTextCommitted(this, &SKeySelector::OnFilterTextCommitted)
452   Записывает в MenuContent значение SNew(SListViewSelectorDropdownMenu<FKeyTreeItem>, FilterTextBox, KeyTreeView) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(4.f, 4.f, 4.f, 4.f) [ FilterTextBox.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() .Padding(4.f, 4.f, 4.f, 4.f) [ SNew(SBox) .HeightOverride(TreeViewHeight) .WidthOverride(TreeViewWidth) [ KeyTreeView.ToSharedRef() ] ] ]
475   Вызывает KeyComboButton->SetMenuContentWidgetToFocus(FilterTextBox)
477 Иначе
480   Вызывает KeyTreeView->SetSelection(NULL, ESelectInfo::OnNavigation)
481   Вызывает KeyTreeView->ClearExpandedItems()
485 Если (FilterTextBox.IsValid())
487   Вызывает FilterTextBox->SetText(FText::GetEmpty())
490 Возвращает MenuContent.ToSharedRef()
```

<a id="sym-1132567"></a>

## SKeySelector::OnFilterTextChanged

Source/Editor/UnrealEd/Private/SKeySelector.cpp, строка 495 · function

```
void SKeySelector::OnFilterTextChanged(const FText & NewText)
```

AST · строки 495–520

```
497 Записывает в SearchText значение NewText
498 Вызывает FilteredKeyTreeRoot.Empty()
500 Объявляет — TArray<FString> Tokens;
501 Вызывает GetSearchTokens(SearchText.ToString(), Tokens)
503 Вызывает GetChildrenMatchingSearch(Tokens, KeyTreeRoot, FilteredKeyTreeRoot)
504 Вызывает KeyTreeView->RequestTreeRefresh()
507 Объявляет — auto SelectedItems = KeyTreeView->GetSelectedItems();
508 Если (FilteredKeyTreeRoot.Num() > 0)
511   Если (FilteredKeyTreeRoot[0]->Children.Num() > 0)
513     Вызывает KeyTreeView->SetSelection(FilteredKeyTreeRoot[0]->Children[0], ESelectInfo::OnNavigation)
515   Иначе
517     Вызывает KeyTreeView->SetSelection(FilteredKeyTreeRoot[0], ESelectInfo::OnNavigation)
```

<a id="sym-1132568"></a>

## SKeySelector::OnFilterTextCommitted

Source/Editor/UnrealEd/Private/SKeySelector.cpp, строка 522 · function

```
void SKeySelector::OnFilterTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 522–532

```
524 Если (CommitInfo == ETextCommit::OnEnter)
526   Объявляет — auto SelectedItems = KeyTreeView->GetSelectedItems();
527   Если (SelectedItems.Num() > 0)
529     Вызывает KeyTreeView->SetSelection(SelectedItems[0])
```

<a id="sym-1132569"></a>

## SKeySelector::GetSearchTokens

Source/Editor/UnrealEd/Private/SKeySelector.cpp, строка 534 · function

```
void SKeySelector::GetSearchTokens(const FString & SearchString,TArray<FString> & OutTokens) const
```

AST · строки 534–562

```
536 Если (SearchString.Contains("\"") && SearchString.ParseIntoArray(OutTokens, TEXT("\""), true) > 0)
538   Перебор — for (auto &TokenIt : OutTokens)
541     Записывает в TokenIt значение TokenIt.TrimQuotes()
543     Записывает в TokenIt значение TokenIt.Replace(TEXT(" "), TEXT(""))
548   Операция — struct FRemoveMatchingStrings { bool operator()(const FString& RemovalCandidate) const { return RemovalCandidate.IsEmpty(); } }
555   Вызывает OutTokens.RemoveAll(FRemoveMatchingStrings())
557 Иначе
560   Вызывает SearchString.ParseIntoArray(OutTokens, TEXT(" "), true)
```

<a id="sym-1132570"></a>

## SKeySelector::GetSearchTokens::FRemoveMatchingStrings::operator ()

Source/Editor/UnrealEd/Private/SKeySelector.cpp, строка 550 · function

```
bool SKeySelector::GetSearchTokens::FRemoveMatchingStrings::operator ()(const FString & RemovalCandidate) const
```

Возвращает результат RemovalCandidate.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 550–553

```
552 Возвращает RemovalCandidate.IsEmpty()
```

<a id="sym-1132571"></a>

## SKeySelector::GetChildrenMatchingSearch

Source/Editor/UnrealEd/Private/SKeySelector.cpp, строка 564 · function

```
bool SKeySelector::GetChildrenMatchingSearch(const TArray<FString> & InSearchTokens,const TArray<FKeyTreeItem> & UnfilteredList,TArray<FKeyTreeItem> & OutFilteredList)
```

AST · строки 564–589

```
566 Объявляет — bool bReturnVal = false;
568 Цикл — for (auto it = UnfilteredList.CreateConstIterator(); it; ++it)
570   Объявляет — FKeyTreeItem Item = *it;
571   Объявляет — FKeyTreeItem NewInfo = MakeShareable(new FKeyTreeInfo(Item));
572   Объявляет — TArray<FKeyTreeItem> ValidChildren;
575   Если (GetChildrenMatchingSearch(InSearchTokens, Item->Children, ValidChildren) || InSearchTokens.Num() == 0 || Item->MatchesSearchTokens(InSearchTokens))
579     Записывает в NewInfo->Children значение ValidChildren
580     Вызывает OutFilteredList.Add(NewInfo)
582     Вызывает KeyTreeView->SetItemExpansion(NewInfo, InSearchTokens.Num() > 0)
584     Записывает в bReturnVal значение true
588 Возвращает bReturnVal
```

<a id="sym-1132572"></a>

## SKeySelector::GetIconFromKey

Source/Editor/UnrealEd/Private/SKeySelector.cpp, строка 591 · function

```
const FSlateBrush * SKeySelector::GetIconFromKey(FKey Key) const
```

AST · строки 591–594

```
593 Возвращает FAppStyle::GetBrush(EKeys::GetMenuCategoryPaletteIcon(Key.GetMenuCategory()))
```

<a id="sym-1132573"></a>

## SScalabilitySettings::IsPlayInEditor

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 24 · function

```
bool SScalabilitySettings::IsPlayInEditor()
```

AST · строки 24–35

```
26 Объявляет — const TIndirectArray<FWorldContext>&WorldContexts = GEngine->GetWorldContexts();
27 Перебор — for (const FWorldContext& Context : WorldContexts)
29   Если (Context.WorldType == EWorldType::PIE && GEditor && !GEditor->bIsSimulatingInEditor)
31     Возвращает true
34 Возвращает false
```

<a id="sym-1132574"></a>

## SScalabilitySettings::IsGroupQualityLevelSelected

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 37 · function

```
ECheckBoxState SScalabilitySettings::IsGroupQualityLevelSelected(const TCHAR * InGroupName,int32 InQualityLevel) const
```

AST · строки 37–55

```
39 Объявляет — int32 QualityLevel = -1;
41 Если (FCString::Strcmp(InGroupName, TEXT("ResolutionQuality")) == 0)
41   Записывает в QualityLevel значение static_cast<int32>(CachedQualityLevels.ResolutionQuality)
42 Иначе
42   Если (FCString::Strcmp(InGroupName, TEXT("ViewDistanceQuality")) == 0)
42     Записывает в QualityLevel значение CachedQualityLevels.ViewDistanceQuality
43   Иначе
43     Если (FCString::Strcmp(InGroupName, TEXT("AntiAliasingQuality")) == 0)
43       Записывает в QualityLevel значение CachedQualityLevels.AntiAliasingQuality
44     Иначе
44       Если (FCString::Strcmp(InGroupName, TEXT("PostProcessQuality")) == 0)
44         Записывает в QualityLevel значение CachedQualityLevels.PostProcessQuality
45       Иначе
45         Если (FCString::Strcmp(InGroupName, TEXT("ShadowQuality")) == 0)
45           Записывает в QualityLevel значение CachedQualityLevels.ShadowQuality
46         Иначе
46           Если (FCString::Strcmp(InGroupName, TEXT("GlobalIlluminationQuality")) == 0)
46             Записывает в QualityLevel значение CachedQualityLevels.GlobalIlluminationQuality
47           Иначе
47             Если (FCString::Strcmp(InGroupName, TEXT("ReflectionQuality")) == 0)
47               Записывает в QualityLevel значение CachedQualityLevels.ReflectionQuality
48             Иначе
48               Если (FCString::Strcmp(InGroupName, TEXT("TextureQuality")) == 0)
48                 Записывает в QualityLevel значение CachedQualityLevels.TextureQuality
49               Иначе
49                 Если (FCString::Strcmp(InGroupName, TEXT("EffectsQuality")) == 0)
49                   Записывает в QualityLevel значение CachedQualityLevels.EffectsQuality
50                 Иначе
50                   Если (FCString::Strcmp(InGroupName, TEXT("FoliageQuality")) == 0)
50                     Записывает в QualityLevel значение CachedQualityLevels.FoliageQuality
51                   Иначе
51                     Если (FCString::Strcmp(InGroupName, TEXT("ShadingQuality")) == 0)
51                       Записывает в QualityLevel значение CachedQualityLevels.ShadingQuality
52                     Иначе
52                       Если (FCString::Strcmp(InGroupName, TEXT("LandscapeQuality")) == 0)
52                         Записывает в QualityLevel значение CachedQualityLevels.LandscapeQuality
54 Возвращает (QualityLevel == InQualityLevel) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1132575"></a>

## SScalabilitySettings::OnGroupQualityLevelChanged

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 57 · function

```
void SScalabilitySettings::OnGroupQualityLevelChanged(ECheckBoxState NewState,const TCHAR * InGroupName,int32 InQualityLevel)
```

AST · строки 57–76

```
59 Если (FCString::Strcmp(InGroupName, TEXT("ResolutionQuality")) == 0)
59   Записывает в CachedQualityLevels.ResolutionQuality значение static_cast<float>(InQualityLevel)
60 Иначе
60   Если (FCString::Strcmp(InGroupName, TEXT("ViewDistanceQuality")) == 0)
60     Записывает в CachedQualityLevels.ViewDistanceQuality значение InQualityLevel
61   Иначе
61     Если (FCString::Strcmp(InGroupName, TEXT("AntiAliasingQuality")) == 0)
61       Записывает в CachedQualityLevels.AntiAliasingQuality значение InQualityLevel
62     Иначе
62       Если (FCString::Strcmp(InGroupName, TEXT("PostProcessQuality")) == 0)
62         Записывает в CachedQualityLevels.PostProcessQuality значение InQualityLevel
63       Иначе
63         Если (FCString::Strcmp(InGroupName, TEXT("ShadowQuality")) == 0)
63           Записывает в CachedQualityLevels.ShadowQuality значение InQualityLevel
64         Иначе
64           Если (FCString::Strcmp(InGroupName, TEXT("GlobalIlluminationQuality")) == 0)
64             Записывает в CachedQualityLevels.GlobalIlluminationQuality значение InQualityLevel
65           Иначе
65             Если (FCString::Strcmp(InGroupName, TEXT("ReflectionQuality")) == 0)
65               Записывает в CachedQualityLevels.ReflectionQuality значение InQualityLevel
66             Иначе
66               Если (FCString::Strcmp(InGroupName, TEXT("TextureQuality")) == 0)
66                 Записывает в CachedQualityLevels.TextureQuality значение InQualityLevel
67               Иначе
67                 Если (FCString::Strcmp(InGroupName, TEXT("EffectsQuality")) == 0)
67                   Записывает в CachedQualityLevels.EffectsQuality значение InQualityLevel
68                 Иначе
68                   Если (FCString::Strcmp(InGroupName, TEXT("FoliageQuality")) == 0)
68                     Записывает в CachedQualityLevels.FoliageQuality значение InQualityLevel
69                   Иначе
69                     Если (FCString::Strcmp(InGroupName, TEXT("ShadingQuality")) == 0)
69                       Записывает в CachedQualityLevels.ShadingQuality значение InQualityLevel
70                     Иначе
70                       Если (FCString::Strcmp(InGroupName, TEXT("LandscapeQuality")) == 0)
70                         Записывает в CachedQualityLevels.LandscapeQuality значение InQualityLevel
72 Вызывает Scalability::SetQualityLevels(CachedQualityLevels)
73 Вызывает Scalability::SaveState(GEditorSettingsIni)
74 Вызывает GEditor->RedrawAllViewports()
75 Вызывает GEditor->RedrawLevelEditingViewports()
```

<a id="sym-1132576"></a>

## SScalabilitySettings::OnResolutionScaleChanged

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 78 · function

```
void SScalabilitySettings::OnResolutionScaleChanged(float InValue)
```

AST · строки 78–91

```
80 Если (!SScalabilitySettings::IsResolutionScaleEditable())
82   Завершает вызов без значения
85 Записывает в CachedQualityLevels.ResolutionQuality значение FMath::Lerp(Scalability::MinResolutionScale, Scalability::MaxResolutionScale, FMath::Clamp(InValue, 0.0f, 1.0f))
87 Вызывает Scalability::SetQualityLevels(CachedQualityLevels)
88 Вызывает Scalability::SaveState(GEditorSettingsIni)
89 Вызывает GEditor->RedrawAllViewports()
90 Вызывает GEditor->RedrawLevelEditingViewports()
```

<a id="sym-1132577"></a>

## SScalabilitySettings::GetResolutionScale

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 93 · function

```
float SScalabilitySettings::GetResolutionScale() const
```

AST · строки 93–96

```
95 Возвращает (float)(CachedQualityLevels.ResolutionQuality - Scalability::MinResolutionScale) / (float)(Scalability::MaxResolutionScale - Scalability::MinResolutionScale)
```

<a id="sym-1132578"></a>

## SScalabilitySettings::GetResolutionScaleString

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 98 · function

```
FText SScalabilitySettings::GetResolutionScaleString() const
```

AST · строки 98–101

```
100 Возвращает CachedQualityLevels.ResolutionQuality >= Scalability::MinResolutionScale ? FText::AsPercent(CachedQualityLevels.ResolutionQuality / 100.0f) : FText()
```

<a id="sym-1132579"></a>

## SScalabilitySettings::OnResolutionPresetClicked

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 103 · function

```
FReply SScalabilitySettings::OnResolutionPresetClicked(int32 PresetId)
```

AST · строки 103–119

```
105 Если (!SScalabilitySettings::IsResolutionScaleEditable())
107   Возвращает FReply::Handled()
110 Объявляет — TArray<Scalability::FResolutionPreset> ResolutionPresets = Scalability::GetResolutionPresets();
111 Записывает в CachedQualityLevels.ResolutionQuality значение ResolutionPresets[PresetId].ResolutionQuality
113 Вызывает Scalability::SetQualityLevels(CachedQualityLevels)
114 Вызывает Scalability::SaveState(GEditorSettingsIni)
115 Вызывает GEditor->RedrawAllViewports()
116 Вызывает GEditor->RedrawLevelEditingViewports()
118 Возвращает FReply::Handled()
```

<a id="sym-1132580"></a>

## SScalabilitySettings::IsResolutionScaleEditable

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 122 · function

```
bool SScalabilitySettings::IsResolutionScaleEditable()
```

AST · строки 122–136

```
124 Если (!SScalabilitySettings::IsPlayInEditor())
126   Возвращает false
129 Объявляет — static IConsoleVariable* CVarScreenPercentage = IConsoleManager::Get().FindConsoleVariable(TEXT("r.ScreenPercentage"));
130 Если ((uint32(CVarScreenPercentage->GetFlags()) & uint32(ECVF_SetByMask)) > uint32(ECVF_SetByScalability))
132   Возвращает false
135 Возвращает true
```

<a id="sym-1132581"></a>

## SScalabilitySettings::MakeButtonWidget

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 138 · function

```
TSharedRef<SWidget> SScalabilitySettings::MakeButtonWidget(const FText & InName,const TCHAR * InGroupName,int32 InQualityLevel,const FText & InToolTip)
```

AST · строки 138–150

```
140 Возвращает SNew(SCheckBox) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .OnCheckStateChanged(this, &SScalabilitySettings::OnGroupQualityLevelChanged, InGroupName, InQualityLevel) .IsChecked(this, &SScalabilitySettings::IsGroupQualityLevelSelected, InGroupName, InQualityLevel) .ToolTipText(InToolTip) .Content() [ SNew(STextBlock) .Text(InName) ]
```

<a id="sym-1132582"></a>

## SScalabilitySettings::MakeHeaderButtonWidget

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 152 · function

```
TSharedRef<SWidget> SScalabilitySettings::MakeHeaderButtonWidget(const FText & InName,int32 InQualityLevel,const FText & InToolTip,Scalability::EQualityLevelBehavior Behavior)
```

AST · строки 152–164

```
154 Возвращает SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .OnCheckStateChanged(this, &SScalabilitySettings::OnHeaderClicked, InQualityLevel, Behavior) .IsChecked(this, &SScalabilitySettings::GetHeaderChecked, InQualityLevel, Behavior) .ToolTipText(InToolTip) .Content() [ SNew(STextBlock) .Text(InName) ]
```

<a id="sym-1132583"></a>

## SScalabilitySettings::MakeAutoButtonWidget

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 166 · function

```
TSharedRef<SWidget> SScalabilitySettings::MakeAutoButtonWidget()
```

AST · строки 166–176

```
168 Возвращает SNew(SButton) .OnClicked(this, &SScalabilitySettings::OnAutoClicked) .ToolTipText(LOCTEXT("AutoButtonTooltip", "We test your system and try to find the most suitable settings")) .Content() [ SNew(STextBlock) .Text(LOCTEXT("AutoLabel", "Auto")) ]
```

<a id="sym-1132584"></a>

## SScalabilitySettings::MakeDefaultButtonWidget

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 178 · function

```
TSharedRef<SWidget> SScalabilitySettings::MakeDefaultButtonWidget()
```

AST · строки 178–197

```
180 Возвращает SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .OnCheckStateChanged(this, &SScalabilitySettings::OnDefaultClicked) .IsChecked(this, &SScalabilitySettings::GetDefaultCheckState) .ToolTipText_Lambda([] { if (GEditor && GEditor->IsPreviewPlatformActive()) { return LOCTEXT("DefaultButtonWithProfileTooltip", "Resets the Quality Levels to what the Device Profile sets"); } return LOCTEXT("DefaultButtonTooltip", "Resets the Quality Levels to the default."); }) .Content() [ SNew(STextBlock) .Text(LOCTEXT("DefaultLabel", "Default")) ]
```

<a id="sym-1132585"></a>

## SScalabilitySettings::MakeDefaultButtonWidget::__anon7ac98e0a0102

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 185 · function

```
SScalabilitySettings::MakeDefaultButtonWidget::__anon7ac98e0a0102
```

Лямбда AST · строки 185–191

```
184 Захват лямбды — []
186 Если (GEditor && GEditor->IsPreviewPlatformActive())
188   Возвращает LOCTEXT("DefaultButtonWithProfileTooltip", "Resets the Quality Levels to what the Device Profile sets")
190 Возвращает LOCTEXT("DefaultButtonTooltip", "Resets the Quality Levels to the default.")
```

<a id="sym-1132586"></a>

## SScalabilitySettings::OnHeaderClicked

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 199 · function

```
void SScalabilitySettings::OnHeaderClicked(ECheckBoxState CheckState,int32 InQualityLevel,Scalability::EQualityLevelBehavior Behavior)
```

AST · строки 199–216

```
201 Объявляет — Scalability::FQualityLevels LevelCounts = Scalability::GetQualityLevelCounts();
202 Выбор ветви — switch (Behavior)
204   Ветка Scalability::EQualityLevelBehavior::ERelativeToMax
205     Вызывает CachedQualityLevels.SetFromSingleQualityLevelRelativeToMax(InQualityLevel)
206     Выходит из ближайшего цикла или switch — break;
207   Ветка Scalability::EQualityLevelBehavior::EAbsolute
208   Ветка default
209     Вызывает CachedQualityLevels.SetFromSingleQualityLevel(InQualityLevel)
210     Выходит из ближайшего цикла или switch — break;
212 Вызывает Scalability::SetQualityLevels(CachedQualityLevels)
213 Вызывает Scalability::SaveState(GEditorSettingsIni)
214 Вызывает GEditor->RedrawAllViewports()
215 Вызывает GEditor->RedrawLevelEditingViewports()
```

<a id="sym-1132587"></a>

## SScalabilitySettings::GetHeaderChecked

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 218 · function

```
ECheckBoxState SScalabilitySettings::GetHeaderChecked(int32 InQualityLevel,Scalability::EQualityLevelBehavior Behavior) const
```

AST · строки 218–243

```
220 Объявляет — Scalability::FQualityLevels CurrentLevels = Scalability::GetQualityLevels();
222 Объявляет — Scalability::FQualityLevels TargetLevels;
223 Выбор ветви — switch (Behavior)
225   Ветка Scalability::EQualityLevelBehavior::ERelativeToMax
226     Вызывает TargetLevels.SetFromSingleQualityLevelRelativeToMax(InQualityLevel)
227     Выходит из ближайшего цикла или switch — break;
228   Ветка Scalability::EQualityLevelBehavior::EAbsolute
229   Ветка default
230     Вызывает TargetLevels.SetFromSingleQualityLevel(InQualityLevel)
231     Выходит из ближайшего цикла или switch — break;
234 Если (FMath::IsNearlyZero(CurrentLevels.ResolutionQuality))
238   Записывает в CurrentLevels.ResolutionQuality значение 0.f
239   Записывает в TargetLevels.ResolutionQuality значение 0.f
242 Возвращает CurrentLevels == TargetLevels ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1132588"></a>

## SScalabilitySettings::OnAutoClicked

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 245 · function

```
FReply SScalabilitySettings::OnAutoClicked()
```

AST · строки 245–256

```
247 Объявляет — auto* Settings = GetMutableDefault<UEditorSettings>();
248 Вызывает Settings->AutoApplyScalabilityBenchmark()
249 Вызывает Settings->LoadScalabilityBenchmark()
251 Записывает в CachedQualityLevels значение Settings->EngineBenchmarkResult
253 Вызывает GEditor->RedrawAllViewports()
254 Вызывает GEditor->RedrawLevelEditingViewports()
255 Возвращает FReply::Handled()
```

<a id="sym-1132589"></a>

## SScalabilitySettings::OnDefaultClicked

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 258 · function

```
void SScalabilitySettings::OnDefaultClicked(ECheckBoxState CheckState)
```

AST · строки 258–267

```
260 Вызывает Scalability::ResetQualityLevelsToDefault()
261 Записывает в CachedQualityLevels значение Scalability::GetQualityLevels()
262 Вызывает Scalability::SetQualityLevels(CachedQualityLevels)
263 Вызывает Scalability::SaveState(GEditorSettingsIni)
265 Вызывает GEditor->RedrawAllViewports()
266 Вызывает GEditor->RedrawLevelEditingViewports()
```

<a id="sym-1132590"></a>

## SScalabilitySettings::GetDefaultCheckState

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 269 · function

```
ECheckBoxState SScalabilitySettings::GetDefaultCheckState() const
```

AST · строки 269–283

```
271 Объявляет — Scalability::FQualityLevels CurrentLevels = Scalability::GetQualityLevels();
272 Объявляет — Scalability::FQualityLevels TargetLevels = Scalability::GetDefaultQualityLevels();
274 Если (FMath::IsNearlyZero(CurrentLevels.ResolutionQuality))
278   Записывает в CurrentLevels.ResolutionQuality значение 0.f
279   Записывает в TargetLevels.ResolutionQuality значение 0.f
282 Возвращает CurrentLevels == TargetLevels ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1132591"></a>

## SScalabilitySettings::MakeGridSlot

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 285 · function

```
SGridPanel::FSlot::FSlotArguments SScalabilitySettings::MakeGridSlot(int32 InCol,int32 InRow,int32 InColSpan,int32 InRowSpan)
```

AST · строки 285–293

```
287 Объявляет — float PaddingH = 2.0f;
288 Объявляет — float PaddingV = InRow == 0 ? 8.0f : 2.0f;
289 Возвращает MoveTemp(SGridPanel::Slot(InCol, InRow) .Padding(PaddingH, PaddingV) .RowSpan(InRowSpan) .ColumnSpan(InColSpan))
```

<a id="sym-1132592"></a>

## SScalabilitySettings::IsMonitoringPerformance

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 295 · function

```
ECheckBoxState SScalabilitySettings::IsMonitoringPerformance() const
```

AST · строки 295–299

```
297 Объявляет — const bool bMonitorEditorPerformance = GetDefault<UEditorPerformanceSettings>()->bMonitorEditorPerformance;
298 Возвращает bMonitorEditorPerformance ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1132593"></a>

## SScalabilitySettings::OnMonitorPerformanceChanged

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 301 · function

```
void SScalabilitySettings::OnMonitorPerformanceChanged(ECheckBoxState NewState)
```

AST · строки 301–309

```
303 Объявляет — const bool bNewEnabledState = ( NewState == ECheckBoxState::Checked );
305 Объявляет — auto* Settings = GetMutableDefault<UEditorPerformanceSettings>();
306 Записывает в Settings->bMonitorEditorPerformance значение bNewEnabledState
307 Вызывает Settings->PostEditChange()
308 Вызывает Settings->SaveConfig()
```

<a id="sym-1132594"></a>

## SScalabilitySettings::AddButtonsToGrid

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 311 · function

```
void SScalabilitySettings::AddButtonsToGrid(int32 X0,int32 Y0,TSharedRef<SGridPanel> ButtonMatrix,const FText * FiveNameArray,int32 ButtonCount,const TCHAR * GroupName,const FText & TooltipShape)
```

AST · строки 311–333

```
313 Объявляет — const int32 ExpectedNamesSize = 5;
314 Объявляет — const bool bCanUseNameArray = (FiveNameArray != nullptr);
315 Объявляет — const bool bCanAllUseNameArray = (ButtonCount == ExpectedNamesSize) && bCanUseNameArray;
316 Объявляет — const int32 CineButtonName = ExpectedNamesSize - 1;
317 Объявляет — const int32 CineButtonIndex = ButtonCount - 1;
319 Цикл — for (int32 ButtonIndex = 0; ButtonIndex < ButtonCount; ++ButtonIndex)
321   Объявляет — const bool bCineButton = ButtonIndex == CineButtonIndex;
322   Объявляет — const bool bUseNameArray = bCanUseNameArray && (bCanAllUseNameArray || bCineButton);
323   Объявляет — const int32 ButtonNameIndex = bCineButton ? CineButtonName : ButtonIndex;
325   Объявляет — const FText ButtonLabel = bUseNameArray ? FiveNameArray[ButtonNameIndex] : FText::AsNumber(ButtonIndex);
326   Объявляет — const FText ButtonTooltip = FText::Format(TooltipShape, ButtonLabel);
328   Операция — ButtonMatrix->AddSlot(X0 + ButtonIndex, Y0) [ MakeButtonWidget(ButtonLabel, GroupName, ButtonIndex, ButtonTooltip) ]
```

<a id="sym-1132595"></a>

## SScalabilitySettings::GetScreenPercentageFormatArguments

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 336 · function

```
FFormatNamedArguments SScalabilitySettings::GetScreenPercentageFormatArguments(const UGameViewportClient * ViewportClient)
```

AST · строки 336–430

```
338 Объявляет — FFormatNamedArguments FormatArguments;
339 Если (ViewportClient == nullptr || !SScalabilitySettings::IsPlayInEditor())
341   Вызывает FormatArguments.Add(TEXT("CurrentScreenPercentage"), LOCTEXT("ScreenPercentageNotInPIE", "Not currently in PIE"))
343   Вызывает FormatArguments.Add(TEXT("ResolutionFromTo"), FText())
344   Вызывает FormatArguments.Add(TEXT("ViewportMode"), FText())
345   Вызывает FormatArguments.Add(TEXT("SettingSource"), FText())
346   Вызывает FormatArguments.Add(TEXT("Setting"), FText())
348   Возвращает FormatArguments
351 Объявляет — const FIntPoint DisplayResolution = ViewportClient->Viewport->GetSizeXY();
353 Объявляет — EViewStatusForScreenPercentage ViewportRenderingMode = ViewportClient->GetViewStatusForScreenPercentage();
354 Вызывает FormatArguments.Add(TEXT("ViewportMode"), UEnum::GetDisplayValueAsText(ViewportRenderingMode))
356 Объявляет — static IConsoleVariable* CVarScreenPercentage = IConsoleManager::Get().FindConsoleVariable(TEXT("r.ScreenPercentage"));
357 Объявляет — const TCHAR* CVarScreenPercentageSetBy = GetConsoleVariableSetByName(CVarScreenPercentage->GetFlags());
358 Объявляет — float CVarScreenPercentageValue = CVarScreenPercentage->GetFloat();
359 Если (EConsoleVariableFlags(uint32(CVarScreenPercentage->GetFlags()) & uint32(ECVF_SetByMask)) > ECVF_SetByScalability)
361   Если (CVarScreenPercentageValue > 0.0f)
363     Вызывает FormatArguments.Add(TEXT("SettingSource"), FText::Format( LOCTEXT("ScreenPercentageCVarSetBy", "r.ScreenPercentage={0} set by {1}"), FText::AsNumber(CVarScreenPercentageValue), FText::FromString(CVarScreenPercentageSetBy)))
368   Иначе
370     Вызывает FormatArguments.Add(TEXT("SettingSource"), FText::Format( LOCTEXT("ScreenPercentageCVarSetByUsesProjectDefaults", "Project Settings' default due to r.ScreenPercentage={0} set by {1}"), FText::AsNumber(CVarScreenPercentageValue), FText::FromString(CVarScreenPercentageSetBy)))
376 Иначе
378   Если (CVarScreenPercentageValue > 0.0f)
380     Вызывает FormatArguments.Add(TEXT("SettingSource"), LOCTEXT("EngineScalabilitySettings", "Engine Scalability Settings"))
382   Иначе
382     Если (FStaticResolutionFractionHeuristic::FUserSettings::EditorOverridePIESettings())
384       Вызывает FormatArguments.Add(TEXT("SettingSource"), LOCTEXT("ScreenPercentageEditorViewportDefaults", "Editor Preferences > Performance > Viewport Resolution"))
386     Иначе
388       Вызывает FormatArguments.Add(TEXT("SettingSource"), LOCTEXT("ScreenPercentageProjectDefaults", "Project Settings > Rendering > Default Screen Percentage"))
393 Объявляет — const FEngineShowFlags& EngineShowFlags = ViewportClient->EngineShowFlags;
394 Объявляет — FStaticResolutionFractionHeuristic StaticHeuristic;
395 Вызывает StaticHeuristic.Settings.PullRunTimeRenderingSettings(ViewportRenderingMode)
398 Записывает в StaticHeuristic.SecondaryViewFraction значение 1.0
399 Записывает в StaticHeuristic.TotalDisplayedPixelCount значение DisplayResolution.X * DisplayResolution.Y
400 Записывает в StaticHeuristic.DPIScale значение ViewportClient->GetDPIScale()
403 Объявляет — EScreenPercentageMode FinalScreenPercentageMode = StaticHeuristic.Settings.Mode;
404 Если (FinalScreenPercentageMode == EScreenPercentageMode::BasedOnDPIScale)
406   Вызывает FormatArguments.Add(TEXT("Setting"), LOCTEXT("ScreenPercentage_Setting_BasedOnDPIScale", "Based on OS's DPI scale"))
408 Иначе
408   Если (FinalScreenPercentageMode == EScreenPercentageMode::BasedOnDisplayResolution)
410     Вызывает FormatArguments.Add(TEXT("Setting"), LOCTEXT("ScreenPercentage_Setting_BasedOnDisplayResolution", "Based on display resolution"))
412   Иначе
414     Вызывает FormatArguments.Add(TEXT("Setting"), LOCTEXT("ScreenPercentage_Setting_Manual", "Manual"))
417 Объявляет — float FinalResolutionFraction = StaticHeuristic.ResolveResolutionFraction();
418 Объявляет — float FinalScreenPercentage = FinalResolutionFraction * 100.0f;
419 Вызывает FormatArguments.Add(TEXT("CurrentScreenPercentage"), FText::FromString(FString::Printf(TEXT("%3.1f"), FMath::RoundToFloat(FinalScreenPercentage * 10.0f) / 10.0f)))
422 Объявляет — FIntPoint RenderingResolution;
423 Записывает в RenderingResolution.X значение FMath::CeilToInt(DisplayResolution.X * FinalResolutionFraction)
424 Записывает в RenderingResolution.Y значение FMath::CeilToInt(DisplayResolution.Y * FinalResolutionFraction)
426 Вызывает FormatArguments.Add(TEXT("ResolutionFromTo"), FText::FromString(FString::Printf(TEXT("%dx%d -> %dx%d"), RenderingResolution.X, RenderingResolution.Y, DisplayResolution.X, DisplayResolution.Y)))
429 Возвращает FormatArguments
```

<a id="sym-1132596"></a>

## SScalabilitySettings::Construct

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 432 · function

```
void SScalabilitySettings::Construct(const FArguments & InArgs)
```

AST с фрагментами · строки 432–727

```
434 Объявляет — const float QualityColumnCoeff = 1.0f;
436 Объявляет — auto TitleFont = FAppStyle::GetFontStyle(FName("Scalability.TitleFont"));
437 Объявляет — auto GroupFont = FAppStyle::GetFontStyle(FName("Scalability.GroupFont"));
439 Объявляет — TSharedPtr<SWidget> ScalabilityGroupsWidget;
441 Объявляет — const FText NamesLow(LOCTEXT("QualityLowLabel", "Low"));
442 Объявляет — const FText NamesMedium(LOCTEXT("QualityMediumLabel", "Medium"));
443 Объявляет — const FText NamesHigh(LOCTEXT("QualityHighLabel", "High"));
444 Объявляет — const FText NamesEpic(LOCTEXT("QualityEpicLabel", "Epic"));
445 Объявляет — const FText NamesCine(LOCTEXT("QualityCineLabel", "Cinematic"));
446 Объявляет — const FText NamesAuto(LOCTEXT("QualityAutoLabel", "Auto"));
448 Объявляет — const FText DistanceNear = LOCTEXT("ViewDistanceLabel2", "Near");
449 Объявляет — const FText DistanceMedium = LOCTEXT("ViewDistanceLabel3", "Medium");
450 Объявляет — const FText DistanceFar = LOCTEXT("ViewDistanceLabel4", "Far");
451 Объявляет — const FText DistanceEpic = LOCTEXT("ViewDistanceLabel5", "Epic");
452 Объявляет — const FText DistanceCinematic = LOCTEXT("ViewDistanceLabel6", "Cinematic");
454 Объявляет — const FText FiveNames[5] = { NamesLow, NamesMedium, NamesHigh, NamesEpic, NamesCine };
455 Объявляет — const FText FiveDistanceNames[5] = { DistanceNear, DistanceMedium, DistanceFar, DistanceEpic, DistanceCinematic };
457 Записывает в InitialQualityLevels значение CachedQualityLevels = Scalability::GetQualityLevels()
459 Объявляет — Scalability::FQualityLevels LevelCounts = Scalability::GetQualityLevelCounts();
460 Объявляет — const int32 MaxLevelCount = FMath::Max(LevelCounts.ShadowQuality, FMath::Max(LevelCounts.GlobalIlluminationQuality, FMath::Max(LevelCounts.ReflectionQuality, FMath::Max(LevelCounts.TextureQuality, FMath::Max(LevelCounts.ViewDistanceQuality, FMath::Max(LevelCounts.EffectsQuality, FMath::Max(LevelCounts.FoliageQuality, FMath::Max(LevelCounts.ShadingQuality, FMath::Max(LevelCounts.PostProcessQuality, FMath::Max(LevelCounts.LandscapeQuality,LevelCounts.AntiAliasingQuality) )))))))));
473 Объявляет — const int32 TotalWidth = MaxLevelCount + 1;
474 Объявляет — const int32 ScalabilityFirstRowId = 1;
476 Объявляет — ERHIFeatureLevel::Type FeatureLevel = GWorld ? GWorld->GetFeatureLevel() : GMaxRHIFeatureLevel;
477 Объявляет — EAntiAliasingMethod AntiAliasingMethod = GetDefaultAntiAliasingMethod(FeatureLevel);
478 Объявляет — FText AntiAliasingMethodShortName = FText::FromString(GetShortAntiAliasingName(AntiAliasingMethod));
480 Объявляет — TSharedRef<SGridPanel> ButtonMatrix = SNew(SGridPanel) .FillColumn(0, QualityColumnCoeff) +MakeGridSlot(0,0) [ MakeDefaultButtonWidget() ] +MakeGridSlot(1,0) [ MakeHeaderButtonWidget(NamesLow, 0, LOCTEXT("QualityLow", "Set all groups to low quality"), Scalability::EQualityLevelBehavior::EAbsolute) ] +MakeGridSlot(2,0) [ MakeHeaderButtonWidget(NamesMedium, 3, LOCTEXT("QualityMedium", "Set all groups to medium quality"), Scalability::EQualityLevelBehavior::ERelativeToMax) ] +MakeGridSlot(3,0) [ MakeHeaderButtonWidget(NamesHigh, 2, LOCTEXT("QualityHigh", "Set all groups to high quality"), Scalability::EQualityLevelBehavior::ERelativeToMax) ] +MakeGridSlot(4,0) [ MakeHeaderButtonWidget(NamesEpic, 1, LOCTEXT("QualityEpic", "Set all groups to epic quality"), Scalability::EQualityLevelBehavior::ERelativeToMax) ] +MakeGridSlot(5,0) [ MakeHeaderButtonWidget(NamesCine, 0, LOCTEXT("QualityCinematic", "Set all groups to offline cinematic quality"), Scalability::EQualityLevelBehavior::ERelativeToMax)] +MakeGridSlot(6,0) [ MakeAutoButtonWidget() ] +MakeGridSlot(0,ScalabilityFirstRowId+0,TotalWidth,1) [ SNew (SBorder).BorderImage(FAppStyle::GetBrush("Scalability.RowBackground")) ] +MakeGridSlot(0,ScalabilityFirstRowId+1,TotalWidth,1) [ SNew (SBorder).BorderImage(FAppStyle::GetBrush("Scalability.RowBackground")) ] +MakeGridSlot(0,ScalabilityFirstRowId+2,TotalWidth,1) [ SNew (SBorder).BorderImage(FAppStyle::GetBrush("Scalability.RowBackground")) ] +MakeGridSlot(0,ScalabilityFirstRowId+3,TotalWidth,1) [ SNew (SBorder).BorderImage(FAppStyle::GetBrush("Scalability.RowBackground")) ] +MakeGridSlot(0,ScalabilityFirstRowId+4,TotalWidth,1) [ SNew (SBorder).BorderImage(FAppStyle::GetBrush("Scalability.RowBackground")) ] +MakeGridSlot(0,ScalabilityFirstRowId+5,TotalWidth,1) [ SNew (SBorder).BorderImage(FAppStyle::GetBrush("Scalability.RowBackground")) ] +MakeGridSlot(0,ScalabilityFirstRowId+6,TotalWidth,1) [ SNew (SBorder).BorderImage(FAppStyle::GetBrush("Scalability.RowBackground")) ] +MakeGridSlot(0,ScalabilityFirstRowId+7,TotalWidth,1) [ SNew (SBorder).BorderImage(FAppStyle::GetBrush("Scalability.RowBackground")) ] +MakeGridSlot(0,ScalabilityFirstRowId+8,TotalWidth,1) [ SNew (SBorder).BorderImage(FAppStyle::GetBrush("Scalability.RowBackground")) ] +MakeGridSlot(0,ScalabilityFirstRowId+9,TotalWidth,1) [ SNew (SBorder).BorderImage(FAppStyle::GetBrush("Scalability.RowBackground")) ] +MakeGridSlot(0,ScalabilityFirstRowId+10,TotalWidth,1) [ SNew (SBorder).BorderImage(FAppStyle::GetBrush("Scalability.RowBackground")) ] +MakeGridSlot(0,ScalabilityFirstRowId + 0) [ SNew(STextBlock).Text(LOCTEXT("ViewDistanceLabel1", "View Distance")).Font(GroupFont) ] +MakeGridSlot(0,ScalabilityFirstRowId + 1) [ SNew(STextBlock).Text(FText::Format(LOCTEXT("AntiAliasingQualityLabel1", "Anti-Aliasing ({0})"), AntiAliasingMethodShortName)).Font(GroupFont) ] +MakeGridSlot(0,ScalabilityFirstRowId + 2) [ SNew(STextBlock).Text(LOCTEXT("PostProcessQualityLabel1", "Post Processing")).Font(GroupFont) ] +MakeGridSlot(0,ScalabilityFirstRowId + 3) [ SNew(STextBlock).Text(LOCTEXT("ShadowLabel1", "Shadows")).Font(GroupFont) ] +MakeGridSlot(0,ScalabilityFirstRowId + 4) [ SNew(STextBlock).Text(LOCTEXT("GlobalIlluminationLabel1", "Global Illumination")).Font(GroupFont) ] +MakeGridSlot(0,ScalabilityFirstRowId + 5) [ SNew(STextBlock).Text(LOCTEXT("Reflection1", "Reflections")).Font(GroupFont) ] +MakeGridSlot(0,ScalabilityFirstRowId + 6) [ SNew(STextBlock).Text(LOCTEXT("TextureQualityLabel1", "Textures")).Font(GroupFont) ] +MakeGridSlot(0,ScalabilityFirstRowId + 7) [ SNew(STextBlock).Text(LOCTEXT("EffectsQualityLabel1", "Effects")).Font(GroupFont) ] +MakeGridSlot(0,ScalabilityFirstRowId + 8) [ SNew(STextBlock).Text(LOCTEXT("FoliageQualityLabel1", "Foliage")).Font(GroupFont) ] +MakeGridSlot(0,ScalabilityFirstRowId + 9) [ SNew(STextBlock).Text(LOCTEXT("ShadingQualityLabel1", "Shading")).Font(GroupFont) ] +MakeGridSlot(0,ScalabilityFirstRowId + 10) [ SNew(STextBlock).Text(LOCTEXT("LandscapeQualityLabel1", "Landscape")).Font(GroupFont) ] ;
517 Вызывает AddButtonsToGrid(1, ScalabilityFirstRowId + 0, ButtonMatrix, FiveDistanceNames, LevelCounts.ViewDistanceQuality, TEXT("ViewDistanceQuality"), LOCTEXT("ViewDistanceQualityTooltip", "Set view distance to {0}"))
518 Вызывает AddButtonsToGrid(1, ScalabilityFirstRowId + 1, ButtonMatrix, FiveNames, LevelCounts.AntiAliasingQuality, TEXT("AntiAliasingQuality"), LOCTEXT("AntiAliasingQualityTooltip", "Set anti-aliasing quality to {0}"))
519 Вызывает AddButtonsToGrid(1, ScalabilityFirstRowId + 2, ButtonMatrix, FiveNames, LevelCounts.PostProcessQuality, TEXT("PostProcessQuality"), LOCTEXT("PostProcessQualityTooltip", "Set post processing quality to {0}"))
520 Вызывает AddButtonsToGrid(1, ScalabilityFirstRowId + 3, ButtonMatrix, FiveNames, LevelCounts.ShadowQuality, TEXT("ShadowQuality"), LOCTEXT("ShadowQualityTooltip", "Set shadow quality to {0}"))
521 Вызывает AddButtonsToGrid(1, ScalabilityFirstRowId + 4, ButtonMatrix, FiveNames, LevelCounts.GlobalIlluminationQuality, TEXT("GlobalIlluminationQuality"), LOCTEXT("GlobalIlluminationQualityTooltip", "Set Global Illumination quality to {0}"))
522 Вызывает AddButtonsToGrid(1, ScalabilityFirstRowId + 5, ButtonMatrix, FiveNames, LevelCounts.ReflectionQuality, TEXT("ReflectionQuality"), LOCTEXT("ReflectionQualityTooltip", "Set Reflection quality to {0}"))
523 Вызывает AddButtonsToGrid(1, ScalabilityFirstRowId + 6, ButtonMatrix, FiveNames, LevelCounts.TextureQuality, TEXT("TextureQuality"), LOCTEXT("TextureQualityTooltip", "Set texture quality to {0}"))
524 Вызывает AddButtonsToGrid(1, ScalabilityFirstRowId + 7, ButtonMatrix, FiveNames, LevelCounts.EffectsQuality, TEXT("EffectsQuality"), LOCTEXT("EffectsQualityTooltip", "Set effects quality to {0}"))
525 Вызывает AddButtonsToGrid(1, ScalabilityFirstRowId + 8, ButtonMatrix, FiveNames, LevelCounts.FoliageQuality, TEXT("FoliageQuality"), LOCTEXT("FoliageQualityTooltip", "Set foliage quality to {0}"))
526 Вызывает AddButtonsToGrid(1, ScalabilityFirstRowId + 9, ButtonMatrix, FiveNames, LevelCounts.ShadingQuality, TEXT("ShadingQuality"), LOCTEXT("ShadingQualityTooltip", "Set shading quality to {0}"))
527 Вызывает AddButtonsToGrid(1, ScalabilityFirstRowId + 10, ButtonMatrix, FiveNames, LevelCounts.LandscapeQuality, TEXT("LandscapeQuality"), LOCTEXT("LandscapeQualityTooltip", "Set landscape quality to {0}"))
529 Записывает в ScalabilityGroupsWidget значение ButtonMatrix
532 Ветка препроцессора — #if WITH_SERVER_CODE
534   Объявляет — TSharedPtr<SWidget> ResolutionSliderWidget;
536   Объявляет — auto MakePresetButton = [this](const FText& InName, int32 ResolutionPresetId) { return SNew(SButton) //.ToolTipText(InToolTip) .OnClicked(this, &SScalabilitySettings::OnResolutionPresetClicked, ResolutionPresetId) .IsEnabled_Lambda([]() { return SScalabilitySettings::IsResolutionScaleEditable(); }) .Content() [ SNew(STextBlock) .Text(InName) ]; };
551   Объявляет — const TArray<Scalability::FResolutionPreset> ResolutionPresets = Scalability::GetResolutionPresets();
553   Объявляет — TSharedRef<SGridPanel> ButtonMatrix = SNew(SGridPanel) .FillColumn(0, QualityColumnCoeff) +MakeGridSlot(0,0) [ SNew(STextBlock) .Text(LOCTEXT("ScreenPercentage", "Screen Percentage")) .Font(GroupFont) .IsEnabled_Lambda([this]() { return SScalabilitySettings::IsResolutionScaleEditable() && CachedQualityLevels.ResolutionQuality >= Scalability::MinResolutionScale; }) ] +MakeGridSlot(1,0,ResolutionPresets.Num() - 1,1) [ SNew(SSlider) .OnValueChanged(this, &SScalabilitySettings::OnResolutionScaleChanged) .Value(this, &SScalabilitySettings::GetResolutionScale) .IsEnabled_Lambda([]() { return true; // TODO: SScalabilitySettings::IsPlayInEditor(); but looks hugly }) ] +MakeGridSlot(ResolutionPresets.Num(),0) [ SNew(STextBlock) .Text(this, &SScalabilitySettings::GetResolutionScaleString) .IsEnabled_Lambda([this]() { return SScalabilitySettings::IsResolutionScaleEditable() && CachedQualityLevels.ResolutionQuality >= Scalability::MinResolutionScale; }) ] ;
585   Цикл — for (int32 PresetId = 0; PresetId < ResolutionPresets.Num(); PresetId++)
587     Объявляет — const Scalability::FResolutionPreset& Preset = ResolutionPresets[PresetId];
588     Объявляет — FText PresetText = FText::FromString(Preset.Name);
590     Операция — ButtonMatrix->AddSlot(1 + PresetId, 1) .Padding(2.f) [ MakePresetButton(PresetText, PresetId) ]
603   Записывает в ResolutionSliderWidget значение ButtonMatrix
607 Объявляет — const UGameViewportClient* ViewportClient = GEngine->GameViewport;
609 Операция — this->ChildSlot .HAlign(EHorizontalAlignment::HAlign_Fill) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(5.f, 2.f) [ SNew(STextBlock).Text(LOCTEXT("ScalabilityGroups", "Scalability Groups")).Font(TitleFont) ] +SVerticalBox::Slot() .AutoHeight() .Padding(10.f, 2.f) [ ScalabilityGroupsWidget.ToSharedRef() ] +SVerticalBox::Slot() .AutoHeight() .Padding(26.f, 3.f) [ SNew(SCheckBox) .OnCheckStateChanged(this, &SScalabilitySettings::OnMonitorPerformanceChanged) .IsChecked(this, &SScalabilitySettings::IsMonitoringPerformance) .Content() [ SNew(STextBlock) .Text(LOCTEXT("PerformanceWarningEnableDisableCheckbox", "Monitor Editor Performance?")) .ToolTipText_Lambda([this]() { FProperty* Property = UEditorPerformanceSettings::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UEditorPerformanceSettings, bMonitorEditorPerformance)); if (Property) { return Property->GetToolTipText(); } return FText::GetEmpty(); }) ] ] #if WITH_SERVER_CODE + SVerticalBox::Slot() .AutoHeight() .Padding(5.f, 15.f, 5.f, 2.f) [ SNew(STextBlock).Text(LOCTEXT("ResolutionPIE3D", "Play-In-Editor 3D Resolution")).Font(TitleFont) ] + SVerticalBox::Slot() .AutoHeight() .Padding(12.f, 2.f) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text_Lambda([ViewportClient]() { FFormatNamedArguments FormatArguments = GetScreenPercentageFormatArguments(ViewportClient); return FText::Format(LOCTEXT("ScreenPercentageCurrent_Display", "Current Screen Percentage: {CurrentScreenPercentage}"), FormatArguments); }) ] + SVerticalBox::Slot() .AutoHeight() .Padding(12.f, 2.f) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text_Lambda([ViewportClient]() { FFormatNamedArguments FormatArguments = GetScreenPercentageFormatArguments(ViewportClient); return FText::Format(LOCTEXT("ScreenPercentageResolutions", "Resolution: {ResolutionFromTo}"), FormatArguments); }) ] + SVerticalBox::Slot() .AutoHeight() .Padding(12.f, 2.f) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text_Lambda([ViewportClient]() { FFormatNamedArguments FormatArguments = GetScreenPercentageFormatArguments(ViewportClient); return FText::Format(LOCTEXT("ScreenPercentageActiveViewport", "Active Viewport: {ViewportMode}"), FormatArguments); }) ] + SVerticalBox::Slot() .AutoHeight() .Padding(12.f, 2.f) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text_Lambda([ViewportClient]() { FFormatNamedArguments FormatArguments = GetScreenPercentageFormatArguments(ViewportClient); return FText::Format(LOCTEXT("ScreenPercentageSetFrom", "Set From: {SettingSource}"), FormatArguments); }) ] + SVerticalBox::Slot() .AutoHeight() .Padding(12.f, 2.f) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text_Lambda([ViewportClient]() { FFormatNamedArguments FormatArguments = GetScreenPercentageFormatArguments(ViewportClient); return FText::Format(LOCTEXT("ScreenPercentageSetting", "Setting: {Setting}"), FormatArguments); }) ] +SVerticalBox::Slot() .AutoHeight() .Padding(10.f, 2.f) [ ResolutionSliderWidget.ToSharedRef() ] #endif // WITH_SERVER_CODE ]
```

<a id="sym-1132597"></a>

## SScalabilitySettings::Construct::__anon7ac98e0a0202

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 537 · function

```
SScalabilitySettings::Construct::__anon7ac98e0a0202(const FText& InName, int32 ResolutionPresetId)
```

Лямбда AST · строки 537–549

```
536 Захват лямбды — [this]
538 Возвращает SNew(SButton) //.ToolTipText(InToolTip) .OnClicked(this, &SScalabilitySettings::OnResolutionPresetClicked, ResolutionPresetId) .IsEnabled_Lambda([]() { return SScalabilitySettings::IsResolutionScaleEditable(); }) .Content() [ SNew(STextBlock) .Text(InName) ]
```

<a id="sym-1132598"></a>

## SScalabilitySettings::Construct::__anon7ac98e0a0202::__anon7ac98e0a0302

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 541 · function

```
SScalabilitySettings::Construct::__anon7ac98e0a0202::__anon7ac98e0a0302()
```

Лямбда AST · строки 541–543

```
541 Захват лямбды — []
542 Возвращает SScalabilitySettings::IsResolutionScaleEditable()
```

<a id="sym-1132599"></a>

## SScalabilitySettings::Construct::__anon7ac98e0a0402

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 562 · function

```
SScalabilitySettings::Construct::__anon7ac98e0a0402()
```

Лямбда AST · строки 562–564

```
562 Захват лямбды — [this]
563 Возвращает SScalabilitySettings::IsResolutionScaleEditable() && CachedQualityLevels.ResolutionQuality >= Scalability::MinResolutionScale
```

<a id="sym-1132600"></a>

## SScalabilitySettings::Construct::__anon7ac98e0a0502

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 571 · function

```
SScalabilitySettings::Construct::__anon7ac98e0a0502()
```

Лямбда AST · строки 571–573

```
571 Захват лямбды — []
572 Возвращает true
```

<a id="sym-1132601"></a>

## SScalabilitySettings::Construct::__anon7ac98e0a0602

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 579 · function

```
SScalabilitySettings::Construct::__anon7ac98e0a0602()
```

Лямбда AST · строки 579–581

```
579 Захват лямбды — [this]
580 Возвращает SScalabilitySettings::IsResolutionScaleEditable() && CachedQualityLevels.ResolutionQuality >= Scalability::MinResolutionScale
```

<a id="sym-1132602"></a>

## SScalabilitySettings::Construct::__anon7ac98e0a0702

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 639 · function

```
SScalabilitySettings::Construct::__anon7ac98e0a0702()
```

Лямбда AST · строки 639–647

```
638 Захват лямбды — [this]
640 Объявляет — FProperty* Property = UEditorPerformanceSettings::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UEditorPerformanceSettings, bMonitorEditorPerformance));
641 Если (Property)
643   Возвращает Property->GetToolTipText()
646 Возвращает FText::GetEmpty()
```

<a id="sym-1132603"></a>

## SScalabilitySettings::Construct::__anon7ac98e0a0802

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 665 · function

```
SScalabilitySettings::Construct::__anon7ac98e0a0802()
```

Лямбда AST · строки 665–668

```
665 Захват лямбды — [ViewportClient]
666 Объявляет — FFormatNamedArguments FormatArguments = GetScreenPercentageFormatArguments(ViewportClient);
667 Возвращает FText::Format(LOCTEXT("ScreenPercentageCurrent_Display", "Current Screen Percentage: {CurrentScreenPercentage}"), FormatArguments)
```

<a id="sym-1132604"></a>

## SScalabilitySettings::Construct::__anon7ac98e0a0902

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 677 · function

```
SScalabilitySettings::Construct::__anon7ac98e0a0902()
```

Лямбда AST · строки 677–680

```
677 Захват лямбды — [ViewportClient]
678 Объявляет — FFormatNamedArguments FormatArguments = GetScreenPercentageFormatArguments(ViewportClient);
679 Возвращает FText::Format(LOCTEXT("ScreenPercentageResolutions", "Resolution: {ResolutionFromTo}"), FormatArguments)
```

<a id="sym-1132605"></a>

## SScalabilitySettings::Construct::__anon7ac98e0a0a02

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 689 · function

```
SScalabilitySettings::Construct::__anon7ac98e0a0a02()
```

Лямбда AST · строки 689–692

```
689 Захват лямбды — [ViewportClient]
690 Объявляет — FFormatNamedArguments FormatArguments = GetScreenPercentageFormatArguments(ViewportClient);
691 Возвращает FText::Format(LOCTEXT("ScreenPercentageActiveViewport", "Active Viewport: {ViewportMode}"), FormatArguments)
```

<a id="sym-1132606"></a>

## SScalabilitySettings::Construct::__anon7ac98e0a0b02

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 701 · function

```
SScalabilitySettings::Construct::__anon7ac98e0a0b02()
```

Лямбда AST · строки 701–704

```
701 Захват лямбды — [ViewportClient]
702 Объявляет — FFormatNamedArguments FormatArguments = GetScreenPercentageFormatArguments(ViewportClient);
703 Возвращает FText::Format(LOCTEXT("ScreenPercentageSetFrom", "Set From: {SettingSource}"), FormatArguments)
```

<a id="sym-1132607"></a>

## SScalabilitySettings::Construct::__anon7ac98e0a0c02

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 713 · function

```
SScalabilitySettings::Construct::__anon7ac98e0a0c02()
```

Лямбда AST · строки 713–716

```
713 Захват лямбды — [ViewportClient]
714 Объявляет — FFormatNamedArguments FormatArguments = GetScreenPercentageFormatArguments(ViewportClient);
715 Возвращает FText::Format(LOCTEXT("ScreenPercentageSetting", "Setting: {Setting}"), FormatArguments)
```

<a id="sym-1132608"></a>

## SScalabilitySettings::~SScalabilitySettings

Source/Editor/UnrealEd/Private/SScalabilitySettings.cpp, строка 729 · function

```
SScalabilitySettings::~SScalabilitySettings()
```

AST · строки 729–737

```
732 Если ( InitialQualityLevels != CachedQualityLevels )
734   Объявляет — const bool bAutoApplied = false;
735   Вызывает Scalability::RecordQualityLevelsAnalytics(bAutoApplied)
```

<a id="sym-1132609"></a>

## SSkeletonListWidget::Construct

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 30 · function

```
void SSkeletonListWidget::Construct(const FArguments & InArgs)
```

AST · строки 30–76

```
32 Записывает в bShowBones значение InArgs._ShowBones
33 Записывает в InitialViewType значение InArgs._InitialViewType
34 Записывает в CurSelectedSkeleton значение nullptr
36 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
38 Объявляет — FAssetPickerConfig AssetPickerConfig;
39 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(USkeleton::StaticClass()->GetClassPathName())
40 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SSkeletonListWidget::SkeletonSelectionChanged)
41 Записывает в AssetPickerConfig.InitialAssetViewType значение InitialViewType
42 Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::Single
43 Записывает в AssetPickerConfig.bShowPathInColumnView значение true
44 Записывает в AssetPickerConfig.bShowTypeInColumnView значение false
46 Объявляет — TSharedRef<SVerticalBox> ContentBox = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("SelectSkeletonLabel", "Select Skeleton: ")) ] + SVerticalBox::Slot().FillHeight(1).Padding(2) [ SNew(SBorder) .Content() [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] ];
62 Если (bShowBones)
64   Вызывает ContentBox->AddSlot() .FillHeight(1).Padding(2) .Expose(BoneListSlot)
69 Операция — ChildSlot [ ContentBox ]
75 Вызывает SkeletonSelectionChanged(FAssetData())
```

<a id="sym-1132610"></a>

## SSkeletonListWidget::SkeletonSelectionChanged

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 78 · function

```
void SSkeletonListWidget::SkeletonSelectionChanged(const FAssetData & AssetData)
```

AST · строки 78–124

```
80 Вызывает BoneList.Empty()
81 Записывает в CurSelectedSkeleton значение Cast<USkeleton>(AssetData.GetAsset())
83 Если (bShowBones)
85   Если (CurSelectedSkeleton != nullptr)
87     Объявляет — const FReferenceSkeleton& RefSkeleton = CurSelectedSkeleton->GetReferenceSkeleton();
89     Цикл — for (int32 I = 0; I < RefSkeleton.GetNum(); ++I)
91       Вызывает BoneList.Add(MakeShareable(new FName(RefSkeleton.GetBoneName(I))))
94     Операция — (*BoneListSlot) [ SNew(SBorder).Padding(2) .Content() [ SNew(SListView< TSharedPtr<FName> >) .OnGenerateRow(this, &SSkeletonListWidget::GenerateSkeletonBoneRow) .ListItemsSource(&BoneList) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(TEXT("Bone Name")) .DefaultLabel(NSLOCTEXT("SkeletonWidget", "BoneName", "Bone Name")) ) ] ]
111   Иначе
113     Операция — (*BoneListSlot) [ SNew(SBorder).Padding(2) .Content() [ SNew(STextBlock) .Text(NSLOCTEXT("SkeletonWidget", "NoSkeletonIsSelected", "No skeleton is selected!")) ] ]
```

<a id="sym-1132611"></a>

## SSkeletonCompareWidget::Construct

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 126 · function

```
void SSkeletonCompareWidget::Construct(const FArguments & InArgs)
```

AST · строки 126–221

```
128 Объявляет — const UObject* Object = InArgs._Object;
130 Записывает в CurSelectedSkeleton значение nullptr
131 Записывает в BoneNames значение *InArgs._BoneNames
133 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
135 Объявляет — FAssetPickerConfig AssetPickerConfig;
136 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(USkeleton::StaticClass()->GetClassPathName())
137 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SSkeletonCompareWidget::SkeletonSelectionChanged)
138 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::Column
139 Записывает в AssetPickerConfig.bShowPathInColumnView значение true
140 Записывает в AssetPickerConfig.bShowTypeInColumnView значение false
142 Объявляет — TSharedPtr<SToolTip> SkeletonTooltip = IDocumentation::Get()->CreateToolTip(FText::FromString("Pick a skeleton for this mesh"), nullptr, FString("Shared/Editors/Persona"), FString("Skeleton"));
144 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(2) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) +SHorizontalBox::Slot() [ SNew(STextBlock) .Text(LOCTEXT("CurrentlySelectedSkeletonLabel_SelectSkeleton", "Select Skeleton")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 16)) .ToolTip(SkeletonTooltip) ] +SHorizontalBox::Slot() .FillWidth(1) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ IDocumentation::Get()->CreateAnchor(FString("Engine/Animation/Skeleton")) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(2, 10) .HAlign(HAlign_Fill) [ SNew(SSeparator) .Orientation(Orient_Horizontal) ] +SVerticalBox::Slot() .AutoHeight() .Padding(2) .HAlign(HAlign_Fill) [ SNew(STextBlock) .Text(LOCTEXT("CurrentlySelectedSkeletonLabel", "Currently Selected : ")) ] +SVerticalBox::Slot() .AutoHeight() .Padding(2) .HAlign(HAlign_Fill) [ SNew(STextBlock) .Text(FText::FromString(Object->GetFullName())) ] ] +SVerticalBox::Slot() .FillHeight(1) .Padding(2) [ SNew(SBorder) .Content() [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] ] +SVerticalBox::Slot() .FillHeight(1) .Padding(2) .Expose(BonePairSlot) ]
220 Вызывает SkeletonSelectionChanged(FAssetData())
```

<a id="sym-1132612"></a>

## SSkeletonCompareWidget::SkeletonSelectionChanged

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 223 · function

```
void SSkeletonCompareWidget::SkeletonSelectionChanged(const FAssetData & AssetData)
```

AST · строки 223–273

```
225 Вызывает BonePairList.Empty()
226 Записывает в CurSelectedSkeleton значение Cast<USkeleton>(AssetData.GetAsset())
228 Если (CurSelectedSkeleton != nullptr)
230   Цикл — for (int32 I=0; I<BoneNames.Num(); ++I)
232     Если ( CurSelectedSkeleton->GetReferenceSkeleton().FindBoneIndex(BoneNames[I]) != INDEX_NONE )
234       Вызывает BonePairList.Add( MakeShareable(new FBoneTrackPair(BoneNames[I], BoneNames[I])) )
236     Иначе
238       Вызывает BonePairList.Add( MakeShareable(new FBoneTrackPair(BoneNames[I], TEXT(""))) )
242   Операция — (*BonePairSlot) [ SNew(SBorder) .Padding(2) .Content() [ SNew(SListView< TSharedPtr<FBoneTrackPair> >) .OnGenerateRow(this, &SSkeletonCompareWidget::GenerateBonePairRow) .ListItemsSource(&BonePairList) .HeaderRow ( SNew(SHeaderRow) +SHeaderRow::Column(TEXT("Curretly Selected")) .DefaultLabel(NSLOCTEXT("SkeletonWidget", "CurrentlySelected", "Currently Selected")) +SHeaderRow::Column(TEXT("Target Skeleton Bone")) .DefaultLabel(NSLOCTEXT("SkeletonWidget", "TargetSkeletonBone", "Target Skeleton Bone")) ) ] ]
261 Иначе
263   Операция — (*BonePairSlot) [ SNew(SBorder) .Padding(2) .Content() [ SNew(STextBlock) .Text(LOCTEXT("NoSkeletonSelectedLabel", "No skeleton is selected!")) ] ]
```

<a id="sym-1132613"></a>

## SSkeletonSelectorWindow::Construct

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 275 · function

```
void SSkeletonSelectorWindow::Construct(const FArguments & InArgs)
```

AST · строки 275–296

```
277 Объявляет — UObject* Object = InArgs._Object;
278 Записывает в WidgetWindow значение InArgs._WidgetWindow
279 Записывает в SelectedSkeleton значение nullptr
280 Если (Object == nullptr)
282   Вызывает ConstructWindow()
284 Иначе
284   Если (Object->IsA(USkeletalMesh::StaticClass()))
286     Вызывает ConstructWindowFromMesh(CastChecked<USkeletalMesh>(Object))
288   Иначе
288     Если (Object->IsA(UAnimSet::StaticClass()))
290       Вызывает ConstructWindowFromAnimSet(CastChecked<UAnimSet>(Object))
292     Иначе
292       Если (Object->IsA(UAnimBlueprint::StaticClass()))
294         Вызывает ConstructWindowFromAnimBlueprint(CastChecked<UAnimBlueprint>(Object))
```

<a id="sym-1132614"></a>

## SSkeletonSelectorWindow::ConstructWindowFromAnimSet

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 298 · function

```
void SSkeletonSelectorWindow::ConstructWindowFromAnimSet(UAnimSet * InAnimSet)
```

AST · строки 298–318

```
300 Объявляет — TArray<FName> *TrackNames = &InAnimSet->TrackBoneNames;
302 Объявляет — TSharedRef<SVerticalBox> ContentBox = SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1) .Padding(2) [ SAssignNew(SkeletonWidget, SSkeletonCompareWidget) .Object(InAnimSet) .BoneNames(TrackNames) ];
312 Вызывает ConstructButtons(ContentBox)
314 Операция — ChildSlot [ ContentBox ]
```

<a id="sym-1132615"></a>

## SSkeletonSelectorWindow::ConstructWindowFromMesh

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 320 · function

```
void SSkeletonSelectorWindow::ConstructWindowFromMesh(USkeletalMesh * InSkeletalMesh)
```

AST · строки 320–343

```
322 Объявляет — TArray<FName> BoneNames;
324 Цикл — for (int32 I=0; I<InSkeletalMesh->GetRefSkeleton().GetRawBoneNum(); ++I)
326   Вызывает BoneNames.Add(InSkeletalMesh->GetRefSkeleton().GetBoneName(I))
329 Объявляет — TSharedRef<SVerticalBox> ContentBox = SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1) .Padding(2) [ SAssignNew(SkeletonWidget, SSkeletonCompareWidget) .Object(InSkeletalMesh) .BoneNames(&BoneNames) ];
337 Вызывает ConstructButtons(ContentBox)
339 Операция — ChildSlot [ ContentBox ]
```

<a id="sym-1132616"></a>

## SSkeletonSelectorWindow::ConstructWindowFromAnimBlueprint

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 345 · function

```
void SSkeletonSelectorWindow::ConstructWindowFromAnimBlueprint(UAnimBlueprint * AnimBlueprint)
```

AST · строки 345–361

```
347 Объявляет — TSharedRef<SVerticalBox> ContentBox = SNew(SVerticalBox) + SVerticalBox::Slot().FillHeight(1).Padding(2) [ SAssignNew(SkeletonWidget, SSkeletonListWidget) .ShowBones(false) .InitialViewType(EAssetViewType::List) ];
355 Вызывает ConstructButtons(ContentBox)
357 Операция — ChildSlot [ ContentBox ]
```

<a id="sym-1132617"></a>

## SSkeletonSelectorWindow::ConstructWindow

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 363 · function

```
void SSkeletonSelectorWindow::ConstructWindow()
```

AST · строки 363–379

```
365 Объявляет — TSharedRef<SVerticalBox> ContentBox = SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1) .Padding(2) [ SAssignNew(SkeletonWidget, SSkeletonListWidget) .ShowBones(true) .InitialViewType(EAssetViewType::Column) ];
373 Вызывает ConstructButtons(ContentBox)
375 Операция — ChildSlot [ ContentBox ]
```

<a id="sym-1132618"></a>

## SSkeletonBoneRemoval::Construct

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 381 · function

```
void SSkeletonBoneRemoval::Construct(const FArguments & InArgs)
```

AST · строки 381–487

```
383 Записывает в bShouldContinue значение false
384 Записывает в WidgetWindow значение InArgs._WidgetWindow
386 Цикл — for (int32 I=0; I<InArgs._BonesToRemove.Num(); ++I)
388   Вызывает BoneNames.Add( MakeShareable(new FName(InArgs._BonesToRemove[I])) )
391 Операция — this->ChildSlot [ SNew (SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(2) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) +SHorizontalBox::Slot() [ SNew(STextBlock) .Text(LOCTEXT("BoneRemovalLabel", "Bone Removal")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 16)) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(2, 10) .HAlign(HAlign_Fill) [ SNew(SSeparator) .Orientation(Orient_Horizontal) ] +SVerticalBox::Slot() .AutoHeight() .Padding(5) [ SNew(STextBlock) .WrapTextAt(400.f) .Font( FCoreStyle::GetDefaultFontStyle("Regular", 10) ) .Text( InArgs._WarningMessage ) ] +SVerticalBox::Slot() .AutoHeight() .Padding(5) [ SNew(SSeparator) ] +SVerticalBox::Slot() .MaxHeight(300) .Padding(5) [ SNew(SListView< TSharedPtr<FName> >) .OnGenerateRow(this, &SSkeletonBoneRemoval::GenerateSkeletonBoneRow) .ListItemsSource(&BoneNames) .HeaderRow ( SNew(SHeaderRow) +SHeaderRow::Column(TEXT("Bone Name")) .DefaultLabel(NSLOCTEXT("SkeletonWidget", "BoneName", "Bone Name")) ) ] +SVerticalBox::Slot() .AutoHeight() .Padding(5) [ SNew(SSeparator) ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0,0) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("BoneRemoval_Ok", "Ok")) .OnClicked(this, &SSkeletonBoneRemoval::OnOk) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) ] +SUniformGridPanel::Slot(1,0) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("BoneRemoval_Cancel", "Cancel")) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SSkeletonBoneRemoval::OnCancel) ] ] ]
```

<a id="sym-1132619"></a>

## SSkeletonBoneRemoval::OnOk

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 489 · function

```
FReply SSkeletonBoneRemoval::OnOk()
```

AST · строки 489–494

```
491 Записывает в bShouldContinue значение true
492 Вызывает CloseWindow()
493 Возвращает FReply::Handled()
```

<a id="sym-1132620"></a>

## SSkeletonBoneRemoval::OnCancel

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 496 · function

```
FReply SSkeletonBoneRemoval::OnCancel()
```

AST · строки 496–500

```
498 Вызывает CloseWindow()
499 Возвращает FReply::Handled()
```

<a id="sym-1132621"></a>

## SSkeletonBoneRemoval::CloseWindow

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 502 · function

```
void SSkeletonBoneRemoval::CloseWindow()
```

AST · строки 502–508

```
504 Если ( WidgetWindow.IsValid() )
506   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
```

<a id="sym-1132622"></a>

## SSkeletonBoneRemoval::ShowModal

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 510 · function

```
bool SSkeletonBoneRemoval::ShowModal(const TArray<FName> BonesToRemove,const FText & WarningMessage)
```

AST · строки 510–535

```
512 Объявляет — TSharedPtr<class SSkeletonBoneRemoval> DialogWidget;
514 Объявляет — TSharedPtr<SWindow> DialogWindow = SNew(SWindow) .Title( LOCTEXT("RemapSkeleton", "Select Skeleton") ) .SupportsMinimize(false) .SupportsMaximize(false) .SizingRule( ESizingRule::Autosized );
519 Объявляет — TSharedPtr<SBorder> DialogWrapper = SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(4.0f) [ SAssignNew(DialogWidget, SSkeletonBoneRemoval) .WidgetWindow(DialogWindow) .BonesToRemove(BonesToRemove) .WarningMessage(WarningMessage) ];
530 Вызывает DialogWindow->SetContent(DialogWrapper.ToSharedRef())
532 Вызывает GEditor->EditorAddModalWindow(DialogWindow.ToSharedRef())
534 Возвращает DialogWidget.Get()->bShouldContinue
```

<a id="sym-1132623"></a>

## FBasePoseViewportClient::FBasePoseViewportClient

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 542 · function

```
FBasePoseViewportClient::FBasePoseViewportClient(FPreviewScene & InPreviewScene,const TSharedRef<SBasePoseViewport> & InBasePoseViewport)
```

AST · строки 542–564

```
543 Инициализирует — : FEditorViewportClient(nullptr, &InPreviewScene, StaticCastSharedRef<SEditorViewport>(InBasePoseViewport))
545 Вызывает SetViewMode(VMI_Lit)
548 Вызывает EngineShowFlags.SetCompositeEditorPrimitives(true)
549 Вызывает EngineShowFlags.DisableAdvancedFeatures()
551 Вызывает UpdateLighting()
554 Записывает в DrawHelper.bDrawPivot значение false
555 Записывает в DrawHelper.bDrawWorldBox значение false
556 Записывает в DrawHelper.bDrawKillZ значение false
557 Записывает в DrawHelper.bDrawGrid значение true
558 Записывает в DrawHelper.GridColorAxis значение FColor(70, 70, 70)
559 Записывает в DrawHelper.GridColorMajor значение FColor(40, 40, 40)
560 Записывает в DrawHelper.GridColorMinor значение FColor(20, 20, 20)
561 Записывает в DrawHelper.PerspectiveGridSize значение UE_OLD_HALF_WORLD_MAX1
563 Записывает в bDisableInput значение true
```

<a id="sym-1132624"></a>

## FBasePoseViewportClient::Tick

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 568 · function

```
void FBasePoseViewportClient::Tick(float DeltaTime)
```

AST · строки 568–574

```
570 Если (PreviewScene)
572   Вызывает PreviewScene->GetWorld()->Tick(LEVELTICK_All, DeltaTime)
```

<a id="sym-1132625"></a>

## FBasePoseViewportClient::GetScene

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 576 · function

```
FSceneInterface * FBasePoseViewportClient::GetScene() const
```

Возвращает результат PreviewScene->GetScene без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 576–579

```
578 Возвращает PreviewScene->GetScene()
```

<a id="sym-1132626"></a>

## FBasePoseViewportClient::GetBackgroundColor

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 581 · function

```
FLinearColor FBasePoseViewportClient::GetBackgroundColor() const
```

AST · строки 581–584

```
583 Возвращает FLinearColor::White
```

<a id="sym-1132627"></a>

## FBasePoseViewportClient::SetViewMode

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 586 · function

```
void FBasePoseViewportClient::SetViewMode(EViewModeIndex Index)
```

Передаёт управление FEditorViewportClient::SetViewMode с аргументами Index. Сам вызов записан как отдельная инструкция.

AST · строки 586–589

```
588 Вызывает FEditorViewportClient::SetViewMode(Index)
```

<a id="sym-1132628"></a>

## FBasePoseViewportClient::UpdateLighting

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 593 · function

```
void FBasePoseViewportClient::UpdateLighting()
```

AST · строки 593–600

```
595 Объявляет — const USkeletalMeshEditorSettings* Options = GetDefault<USkeletalMeshEditorSettings>();
597 Вызывает PreviewScene->SetLightDirection(Options->AnimPreviewLightingDirection)
598 Вызывает PreviewScene->SetLightColor(Options->AnimPreviewDirectionalColor)
599 Вызывает PreviewScene->SetLightBrightness(Options->AnimPreviewLightBrightness)
```

<a id="sym-1132629"></a>

## SBasePoseViewport::Construct

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 605 · function

```
void SBasePoseViewport::Construct(const FArguments & InArgs)
```

AST · строки 605–614

```
607 Вызывает SEditorViewport::Construct(SEditorViewport::FArguments())
609 Записывает в PreviewComponent значение NewObject<UDebugSkelMeshComponent>()
610 Записывает в PreviewComponent->VisibilityBasedAnimTickOption значение EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones
611 Вызывает PreviewScene.AddComponent(PreviewComponent, FTransform::Identity)
613 Вызывает SetSkeleton(InArgs._Skeleton)
```

<a id="sym-1132630"></a>

## SBasePoseViewport::SetSkeleton

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 616 · function

```
void SBasePoseViewport::SetSkeleton(USkeleton * Skeleton)
```

AST · строки 616–649

```
618 Если (Skeleton != TargetSkeleton)
620   Записывает в TargetSkeleton значение Skeleton
622   Если (TargetSkeleton)
624     Объявляет — USkeletalMesh* PreviewSkeletalMesh = Skeleton->GetPreviewMesh();
625     Если (PreviewSkeletalMesh)
627       Вызывает PreviewComponent->SetSkeletalMesh(PreviewSkeletalMesh)
628       Вызывает PreviewComponent->EnablePreview(true, nullptr)
629       Вызывает PreviewComponent->RefreshBoneTransforms(nullptr)
632       Объявляет — FVector NewPosition = Client->GetViewLocation();
633       Вызывает NewPosition.Normalize()
634       Обновляет NewPosition операцией *= с (PreviewSkeletalMesh->GetImportedBounds().SphereRadius*1.5f)
635       Вызывает Client->SetViewLocation(NewPosition)
637     Иначе
639       Вызывает PreviewComponent->SetSkeletalMesh(nullptr)
642   Иначе
644     Вызывает PreviewComponent->SetSkeletalMesh(nullptr)
647   Вызывает Client->Invalidate()
```

<a id="sym-1132631"></a>

## SBasePoseViewport::SBasePoseViewport

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 651 · function

```
SBasePoseViewport::SBasePoseViewport()
```

AST · строки 651–654

```
652 Инициализирует — : PreviewScene(FPreviewScene::ConstructionValues())
653 Пустое тело функции.
```

<a id="sym-1132632"></a>

## SBasePoseViewport::IsVisible

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 656 · function

```
bool SBasePoseViewport::IsVisible() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 656–659

```
658 Возвращает true
```

<a id="sym-1132633"></a>

## SBasePoseViewport::MakeEditorViewportClient

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 661 · function

```
TSharedRef<FEditorViewportClient> SBasePoseViewport::MakeEditorViewportClient()
```

AST · строки 661–675

```
663 Объявляет — TSharedPtr<FEditorViewportClient> EditorViewportClient = MakeShareable(new FBasePoseViewportClient(PreviewScene, SharedThis(this)));
665 Записывает в EditorViewportClient->ViewportType значение LVT_Perspective
666 Записывает в EditorViewportClient->bSetListenerPosition значение false
667 Вызывает EditorViewportClient->SetViewLocation(EditorViewportDefs::DefaultPerspectiveViewLocation)
668 Вызывает EditorViewportClient->SetViewRotation(EditorViewportDefs::DefaultPerspectiveViewRotation)
670 Вызывает EditorViewportClient->SetRealtime(false)
671 Вызывает EditorViewportClient->VisibilityDelegate.BindSP(this, &SBasePoseViewport::IsVisible)
672 Вызывает EditorViewportClient->SetViewMode(VMI_Lit)
674 Возвращает EditorViewportClient.ToSharedRef()
```

<a id="sym-1132634"></a>

## SSelectFolderDlg::Construct

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 681 · function

```
void SSelectFolderDlg::Construct(const FArguments & InArgs)
```

AST · строки 681–758

```
683 Записывает в AssetPath значение FText::FromString(FPackageName::GetLongPackagePath(InArgs._DefaultAssetPath.ToString()))
685 Если (AssetPath.IsEmpty())
687   Записывает в AssetPath значение FText::FromString(TEXT("/Game"))
690 Объявляет — FPathPickerConfig PathPickerConfig;
691 Записывает в PathPickerConfig.DefaultPath значение AssetPath.ToString()
692 Записывает в PathPickerConfig.OnPathSelected значение FOnPathSelected::CreateSP(this, &SSelectFolderDlg::OnPathChange)
693 Записывает в PathPickerConfig.bAddDefaultPath значение true
695 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
697 Вызывает SWindow::Construct(SWindow::FArguments() .Title(LOCTEXT("SSelectFolderDlg_Title", "Create New Animation Object")) .SupportsMinimize(false) .SupportsMaximize(false) //.SizingRule( ESizingRule::Autosized ) .ClientSize(FVector2D(450, 450)) [ SNew(SVerticalBox) + SVerticalBox::Slot() // Add user input block .Padding(2) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("SelectPath", "Select Path")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 14)) ] +SVerticalBox::Slot() .FillHeight(1) .Padding(3) [ ContentBrowserModule.Get().CreatePathPicker(PathPickerConfig) ] ] ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(5) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("OK", "OK")) .OnClicked(this, &SSelectFolderDlg::OnButtonClick, EAppReturnType::Ok) ] +SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &SSelectFolderDlg::OnButtonClick, EAppReturnType::Cancel) ] ] ])
```

<a id="sym-1132635"></a>

## SSelectFolderDlg::OnPathChange

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 760 · function

```
void SSelectFolderDlg::OnPathChange(const FString & NewPath)
```

AST · строки 760–763

```
762 Записывает в AssetPath значение FText::FromString(NewPath)
```

<a id="sym-1132636"></a>

## SSelectFolderDlg::OnButtonClick

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 765 · function

```
FReply SSelectFolderDlg::OnButtonClick(EAppReturnType::Type ButtonID)
```

AST · строки 765–772

```
767 Записывает в UserResponse значение ButtonID
769 Вызывает RequestDestroyWindow()
771 Возвращает FReply::Handled()
```

<a id="sym-1132637"></a>

## SSelectFolderDlg::ShowModal

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 774 · function

```
EAppReturnType::Type SSelectFolderDlg::ShowModal()
```

AST · строки 774–778

```
776 Вызывает GEditor->EditorAddModalWindow(SharedThis(this))
777 Возвращает UserResponse
```

<a id="sym-1132638"></a>

## SSelectFolderDlg::GetAssetPath

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 780 · function

```
FString SSelectFolderDlg::GetAssetPath()
```

Возвращает результат AssetPath.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 780–783

```
782 Возвращает AssetPath.ToString()
```

<a id="sym-1132639"></a>

## FDisplayedAssetEntryInfo::Make

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 785 · function

```
TSharedRef<FDisplayedAssetEntryInfo> FDisplayedAssetEntryInfo::Make(UObject * InAsset,USkeleton * InNewSkeleton)
```

AST · строки 785–788

```
787 Возвращает MakeShareable(new FDisplayedAssetEntryInfo(InAsset, InNewSkeleton))
```

<a id="sym-1132640"></a>

## FDisplayedAssetEntryInfo::FDisplayedAssetEntryInfo

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 790 · function

```
FDisplayedAssetEntryInfo::FDisplayedAssetEntryInfo(UObject * InAsset,USkeleton * InNewSkeleton)
```

AST · строки 790–795

```
791 Инициализирует — : NewSkeleton(InNewSkeleton) , AnimAsset(InAsset) , RemapAsset(nullptr)
794 Пустое тело функции.
```

<a id="sym-1132641"></a>

## SReplaceMissingSkeletonDialog::Construct

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 797 · function

```
void SReplaceMissingSkeletonDialog::Construct(const FArguments & InArgs)
```

AST · строки 797–857

```
799 Записывает в AssetsToReplaceSkeletonOn значение InArgs._AnimAssets
802 Объявляет — const FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
804 Объявляет — FAssetPickerConfig AssetPickerConfig;
807 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(USkeleton::StaticClass()->GetClassPathName())
808 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
811 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, & SReplaceMissingSkeletonDialog::OnSkeletonSelected)
814 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
816 Вызывает SWindow::Construct(SWindow::FArguments() .Title(LOCTEXT("ReplaceSkeletonOptions", "Pick Replacement Skeleton")) .ClientSize(FVector2D(500, 600)) .SupportsMinimize(false) .SupportsMaximize(false) .ClientSize(FVector2D(450, 450)) [ SNew(SVerticalBox) + SVerticalBox::Slot() // Add user input block [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(5) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) +SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("OK", "OK")) .OnClicked(this, &SReplaceMissingSkeletonDialog::OnButtonClick, EAppReturnType::Ok) ] +SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &SReplaceMissingSkeletonDialog::OnButtonClick, EAppReturnType::Cancel) ] ] ])
```

<a id="sym-1132642"></a>

## SReplaceMissingSkeletonDialog::OnSkeletonSelected

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 859 · function

```
void SReplaceMissingSkeletonDialog::OnSkeletonSelected(const FAssetData & Replacement)
```

Выполняет присваивание SelectedAsset из Replacement. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 859–862

```
861 Записывает в SelectedAsset значение Replacement
```

<a id="sym-1132643"></a>

## SReplaceMissingSkeletonDialog::OnButtonClick

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 864 · function

```
FReply SReplaceMissingSkeletonDialog::OnButtonClick(EAppReturnType::Type ButtonID)
```

AST · строки 864–895

```
866 Записывает в UserResponse значение ButtonID
867 Вызывает RequestDestroyWindow()
869 Если (ButtonID != EAppReturnType::Ok)
871   Возвращает FReply::Handled()
874 Объявляет — const TObjectPtr<UObject> Asset = SelectedAsset.GetAsset();
875 Если (!Asset)
877   Возвращает FReply::Handled()
880 Если (const TObjectPtr<USkeleton> ReplacementSkeleton = CastChecked<USkeleton>(Asset))
882   Объявляет — constexpr bool bRetargetReferredAssets = true;
883   Объявляет — constexpr bool bConvertSpaces = false;
884   Объявляет — FAnimationRetargetContext RetargetContext(AssetsToReplaceSkeletonOn, bRetargetReferredAssets, bConvertSpaces);
887   Объявляет — const FNameDuplicationRule* NameRule = nullptr;
889   Вызывает EditorAnimUtils::RetargetAnimations(nullptr, ReplacementSkeleton, RetargetContext, bRetargetReferredAssets, NameRule)
891   Записывает в bWasSkeletonReplaced значение true
894 Возвращает FReply::Handled()
```

<a id="sym-1132644"></a>

## SReplaceMissingSkeletonDialog::ShowModal

Source/Editor/UnrealEd/Private/SSkeletonWidget.cpp, строка 897 · function

```
bool SReplaceMissingSkeletonDialog::ShowModal()
```

AST · строки 897–902

```
899 Записывает в bWasSkeletonReplaced значение false
900 Вызывает GEditor->EditorAddModalWindow(SharedThis(this))
901 Возвращает bWasSkeletonReplaced
```

<a id="sym-1132645"></a>

## SocketListItem::SocketListItem

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 37 · function

```
SocketListItem::SocketListItem(UStaticMeshSocket * InSocket)
```

AST · строки 37–40

```
38 Инициализирует — : Socket(InSocket)
39 Пустое тело функции.
```

<a id="sym-1132646"></a>

## SocketListItem::DECLARE_DELEGATE

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 46 · prototype

```
SocketListItem::DECLARE_DELEGATE(FOnRenameRequested)
```

Явное объявление · строки 46–46

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRenameRequested). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1132647"></a>

## SSocketDisplayItem::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 55 · function

```
SSocketDisplayItem::SLATE_BEGIN_ARGS(SSocketDisplayItem)
```

AST · строки 55–57

```
55 Инициализирует — : _ReadOnly(false)
57 Пустое тело функции.
```

<a id="sym-1132648"></a>

## SSocketDisplayItem::SLATE_ARGUMENT

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 60 · function

```
SSocketDisplayItem::SLATE_ARGUMENT(TWeakPtr<SocketListItem>,SocketItem)
```

Границы Ctags · строки 60–87

```
76 Записывает в SocketItem значение InArgs._SocketItem
77 Записывает в SocketManagerPtr значение InArgs._SocketManagerPtr
78 Записывает в bReadOnly значение InArgs._ReadOnly
80 Записывает в ImportedSocketBrush значение FAppStyle::Get().GetBrush("Icons.Import")
81 Записывает в NotImportedSocketBrush значение FAppStyle::Get().GetBrush("NoBrush")
83 Объявляет — auto Args = FSuperRowType::FArguments();
86 Вызывает SMultiColumnTableRow< TSharedPtr<SocketListItem> >::Construct(Args, InOwnerTableView)
```

<a id="sym-1132649"></a>

## SSocketDisplayItem::GenerateWidgetForColumn

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 89 · function

```
TSharedRef<SWidget> SSocketDisplayItem::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 89–129

```
92 Если ( ColumnName == TEXT("Socket"))
94   Объявляет — TSharedPtr< SInlineEditableTextBlock > InlineWidget;
96   Вызывает SAssignNew( InlineWidget, SInlineEditableTextBlock ) .IsReadOnly(bReadOnly) .Text( this, &SSocketDisplayItem::GetSocketName ) .OnVerifyTextChanged( this, &SSocketDisplayItem::OnVerifySocketNameChanged ) .OnTextCommitted( this, &SSocketDisplayItem::OnCommitSocketName ) .IsSelected( this, &SMultiColumnTableRow< TSharedPtr<SocketListItem> >::IsSelectedExclusively )
103   Объявляет — TSharedPtr<SocketListItem> SocketItemPinned = SocketItem.Pin();
104   Если (SocketItemPinned.IsValid())
106     Вызывает SocketItemPinned->OnRenameRequested.BindSP(InlineWidget.Get(), &SInlineEditableTextBlock::EnterEditingMode)
109   Возвращает SNew(SBox) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(20.f, 4.f)) [ InlineWidget.ToSharedRef() ]
117 Иначе
119   Возвращает SNew(SBox) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SImage) .ToolTipText(this, &SSocketDisplayItem::GetImportToolTip) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &SSocketDisplayItem::GetImportBrush) ]
```

<a id="sym-1132650"></a>

## SSocketDisplayItem::GetSocketName

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 133 · function

```
FText SSocketDisplayItem::GetSocketName() const
```

AST · строки 133–137

```
135 Объявляет — TSharedPtr<SocketListItem> SocketItemPinned = SocketItem.Pin();
136 Возвращает SocketItemPinned.IsValid() ? FText::FromName(SocketItemPinned->Socket->SocketName) : FText()
```

<a id="sym-1132651"></a>

## SSocketDisplayItem::GetImportBrush

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 139 · function

```
const FSlateBrush * SSocketDisplayItem::GetImportBrush() const
```

AST · строки 139–145

```
142 Объявляет — TSharedPtr<SocketListItem> SocketItemPinned = SocketItem.Pin();
143 Возвращает SocketItemPinned.IsValid() && SocketItemPinned->Socket->bSocketCreatedAtImport ? ImportedSocketBrush : NotImportedSocketBrush
```

<a id="sym-1132652"></a>

## SSocketDisplayItem::GetImportToolTip

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 147 · function

```
FText SSocketDisplayItem::GetImportToolTip() const
```

AST · строки 147–156

```
149 Объявляет — TSharedPtr<SocketListItem> SocketItemPinned = SocketItem.Pin();
150 Если (SocketItemPinned.IsValid() && SocketItemPinned->Socket->bSocketCreatedAtImport)
152   Возвращает LOCTEXT("ImportedSockedTooltip", "Socket was imported from the source mesh.")
155 Возвращает FText::GetEmpty()
```

<a id="sym-1132653"></a>

## SSocketDisplayItem::OnVerifySocketNameChanged

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 158 · function

```
bool SSocketDisplayItem::OnVerifySocketNameChanged(const FText & InNewText,FText & OutErrorMessage)
```

AST · строки 158–182

```
160 Объявляет — bool bVerifyName = true;
162 Объявляет — FText NewText = FText::TrimPrecedingAndTrailing(InNewText);
163 Если (NewText.IsEmpty())
165   Записывает в OutErrorMessage значение LOCTEXT( "EmptySocketName_Error", "Sockets must have a name!")
166   Записывает в bVerifyName значение false
168 Иначе
170   Объявляет — TSharedPtr<SocketListItem> SocketItemPinned = SocketItem.Pin();
171   Объявляет — TSharedPtr<SSocketManager> SocketManagerPinned = SocketManagerPtr.Pin();
173   Если (SocketItemPinned.IsValid() && SocketItemPinned->Socket != nullptr && SocketItemPinned->Socket->SocketName.ToString() != NewText.ToString() && SocketManagerPinned.IsValid() && SocketManagerPinned->CheckForDuplicateSocket(NewText.ToString()))
176     Записывает в OutErrorMessage значение LOCTEXT("DuplicateSocket_Error", "Socket name in use!")
177     Записывает в bVerifyName значение false
181 Возвращает bVerifyName
```

<a id="sym-1132654"></a>

## SSocketDisplayItem::OnCommitSocketName

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 184 · function

```
void SSocketDisplayItem::OnCommitSocketName(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 184–209

```
186 Объявляет — FText NewText = FText::TrimPrecedingAndTrailing(InText);
188 Объявляет — TSharedPtr<SocketListItem> PinnedSocketItem = SocketItem.Pin();
189 Если (PinnedSocketItem.IsValid())
191   Объявляет — UStaticMeshSocket* SelectedSocket = PinnedSocketItem->Socket;
192   Если (SelectedSocket != NULL)
194     Объявляет — FScopedTransaction Transaction( LOCTEXT("SetSocketName", "Set Socket Name") );
196     Объявляет — FProperty* ChangedProperty = FindFProperty<FProperty>( UStaticMeshSocket::StaticClass(), "SocketName" );
199     Вызывает SelectedSocket->PreEditChange(ChangedProperty)
202     Записывает в SelectedSocket->SocketName значение FName(*NewText.ToString())
205     Объявляет — FPropertyChangedEvent PropertyChangedEvent( ChangedProperty );
206     Вызывает SelectedSocket->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1132655"></a>

## ISocketManager::CreateSocketManager

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 224 · function

```
TSharedPtr<ISocketManager> ISocketManager::CreateSocketManager(TSharedPtr<class IStaticMeshEditor> InStaticMeshEditor,FSimpleDelegate InOnSocketSelectionChanged)
```

AST · строки 224–235

```
226 Объявляет — TSharedPtr<SSocketManager> SocketManager;
227 Вызывает SAssignNew(SocketManager, SSocketManager) .StaticMeshEditorPtr(InStaticMeshEditor) .OnSocketSelectionChanged( InOnSocketSelectionChanged ) .ReadOnly(InStaticMeshEditor->GetOpenMethod() == EAssetOpenMethod::View)
232 Объявляет — TSharedPtr<ISocketManager> ISocket;
233 Записывает в ISocket значение StaticCastSharedPtr<ISocketManager>(SocketManager)
234 Возвращает ISocket
```

<a id="sym-1132656"></a>

## SSocketManager::Construct

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 237 · function

```
void SSocketManager::Construct(const FArguments & InArgs)
```

AST · строки 237–421

```
239 Записывает в StaticMeshEditorPtr значение InArgs._StaticMeshEditorPtr
241 Записывает в OnSocketSelectionChanged значение InArgs._OnSocketSelectionChanged
243 Записывает в bReadOnly значение InArgs._ReadOnly
245 Объявляет — TSharedPtr<IStaticMeshEditor> StaticMeshEditorPinned = StaticMeshEditorPtr.Pin();
246 Если (!StaticMeshEditorPinned.IsValid())
248   Завершает вызов без значения
252 Вызывает StaticMeshEditorPinned->RegisterOnPostUndo(IStaticMeshEditor::FOnPostUndo::CreateSP(this, &SSocketManager::PostUndo))
254 Записывает в StaticMesh значение StaticMeshEditorPinned->GetStaticMesh()
256 Объявляет — FDetailsViewArgs Args;
257 Записывает в Args.bHideSelectionTip значение true
258 Записывает в Args.bLockable значение false
259 Записывает в Args.bAllowSearch значение false
260 Записывает в Args.bShowOptions значение false
261 Записывает в Args.NotifyHook значение this
262 Записывает в Args.NameAreaSettings значение FDetailsViewArgs::HideNameArea
264 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
265 Записывает в SocketDetailsView значение PropertyModule.CreateDetailView(Args)
267 Вызывает SocketDetailsView->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateLambda([this] { if(TSharedPtr<IStaticMeshEditor> StaticMeshEditorPinned = StaticMeshEditorPtr.Pin()) { return StaticMeshEditorPinned->GetOpenMethod() == EAssetOpenMethod::Edit; } return true; }))
277 Записывает в WorldSpaceRotation значение FVector::ZeroVector
279 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SSplitter) .Orientation(Orient_Vertical) + SSplitter::Slot() .Value(.3f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0, 2) [ SNew(SHorizontalBox) // Filter entry + SHorizontalBox::Slot() .FillWidth(1) [ SAssignNew(NameFilterBox, SSearchBox) .SelectAllTextWhenFocused(true) .OnTextChanged(this, &SSocketManager::OnFilterTextChanged) .OnTextCommitted(this, &SSocketManager::OnFilterTextCommitted) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .HAlign(HAlign_Left) .Padding(FMargin(12.f, 6.f)) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "ButtonText") .Text(LOCTEXT("Sockets", "Sockets")) .TransformPolicy(ETextTransformPolicy::ToUpper) ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SPositiveActionButton) .ToolTipText(LOCTEXT("CreateSocket", "Create Socket")) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .OnClicked(this, &SSocketManager::CreateSocket_Execute) .Visibility(this, &SSocketManager::CreateSocket_IsVisible ) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(SocketListView, SListView<TSharedPtr< SocketListItem > >) .SelectionMode(ESelectionMode::Multi) .ListItemsSource(&SocketList) // Generates the actual widget for a tree item .OnGenerateRow(this, &SSocketManager::MakeWidgetFromOption) // Find out when the user selects something in the tree .OnSelectionChanged(this, &SSocketManager::SocketSelectionChanged_Execute) .OnContextMenuOpening(this, &SSocketManager::OnContextMenuOpening) .OnItemScrolledIntoView(this, &SSocketManager::OnItemScrolledIntoView) .HeaderRow ( SNew(SHeaderRow) .Visibility(EVisibility::Collapsed) + SHeaderRow::Column(TEXT("Socket")) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Center) + SHeaderRow::Column(TEXT("Imported")) .HAlignCell(HAlign_Right) .VAlignCell(VAlign_Center) ) ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(12.f, 6.f)) [ SNew(STextBlock) .Text(this, &SSocketManager::GetSocketHeaderText) ] ] ] + SSplitter::Slot() .Value(.7f) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Visibility(this, &SSocketManager::GetSelectSocketMessageVisibility) [ SNew(STextBlock) .Text(LOCTEXT("NoSocketSelected", "Select a Socket")) ] ] + SOverlay::Slot() [ SocketDetailsView.ToSharedRef() ] ] ] ]
418 Вызывает RefreshSocketList()
420 Вызывает AddPropertyChangeListenerToSockets()
```

<a id="sym-1132657"></a>

## SSocketManager::Construct::__anon41c0ad0c0102

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 268 · function

```
SSocketManager::Construct::__anon41c0ad0c0102
```

Лямбда AST · строки 268–275

```
267 Захват лямбды — [this]
269 Если (TSharedPtr<IStaticMeshEditor> StaticMeshEditorPinned = StaticMeshEditorPtr.Pin())
271   Возвращает StaticMeshEditorPinned->GetOpenMethod() == EAssetOpenMethod::Edit
274 Возвращает true
```

<a id="sym-1132658"></a>

## SSocketManager::~SSocketManager

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 423 · function

```
SSocketManager::~SSocketManager()
```

AST · строки 423–432

```
425 Объявляет — TSharedPtr<IStaticMeshEditor> StaticMeshEditorPinned = StaticMeshEditorPtr.Pin();
426 Если (StaticMeshEditorPinned.IsValid())
428   Вызывает StaticMeshEditorPinned->UnregisterOnPostUndo(this)
431 Вызывает RemovePropertyChangeListenerFromSockets()
```

<a id="sym-1132659"></a>

## SSocketManager::GetSelectedSocket

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 434 · function

```
UStaticMeshSocket * SSocketManager::GetSelectedSocket() const
```

AST · строки 434–442

```
436 Если ( SocketListView->GetSelectedItems().Num())
438   Возвращает SocketListView->GetSelectedItems()[0]->Socket
441 Возвращает nullptr
```

<a id="sym-1132660"></a>

## SSocketManager::GetSelectedSockets

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 444 · function

```
TArray<UStaticMeshSocket * > SSocketManager::GetSelectedSockets() const
```

AST · строки 444–455

```
446 Объявляет — TArray<UStaticMeshSocket*> Sockets;
447 Вызывает Sockets.Reserve(SocketListView->GetNumItemsSelected())
449 Перебор — for (TSharedPtr<SocketListItem>& Socket : SocketListView->GetSelectedItems())
451   Вызывает Sockets.Add(Socket->Socket)
454 Возвращает Sockets
```

<a id="sym-1132661"></a>

## SSocketManager::HasSelectedSockets

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 457 · function

```
bool SSocketManager::HasSelectedSockets() const
```

AST · строки 457–460

```
459 Возвращает SocketListView->GetNumItemsSelected() > 0
```

<a id="sym-1132662"></a>

## SSocketManager::GetSelectSocketMessageVisibility

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 462 · function

```
EVisibility SSocketManager::GetSelectSocketMessageVisibility() const
```

AST · строки 462–465

```
464 Возвращает SocketListView->GetSelectedItems().Num() > 0 ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-1132663"></a>

## SSocketManager::SetSelectedSocket

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 467 · function

```
void SSocketManager::SetSelectedSocket(UStaticMeshSocket * InSelectedSocket)
```

AST · строки 467–493

```
469 Если (InSelectedSocket)
471   Цикл — for( int32 i=0; i < SocketList.Num(); i++)
473     Если (SocketList[i]->Socket == InSelectedSocket)
475       Вызывает SocketListView->SetSelection(SocketList[i])
477       Вызывает SocketListView->RequestListRefresh()
479       Вызывает SocketSelectionChanged(InSelectedSocket)
481       Выходит из ближайшего цикла или switch — break;
485 Иначе
487   Вызывает SocketListView->ClearSelection()
489   Вызывает SocketListView->RequestListRefresh()
491   Вызывает SocketSelectionChanged(NULL)
```

<a id="sym-1132664"></a>

## SSocketManager::AddSelectedSocket

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 496 · function

```
void SSocketManager::AddSelectedSocket(UStaticMeshSocket * InSelectedSocket)
```

AST · строки 496–501

```
498 Объявляет — TArray<UStaticMeshSocket*> SelectedSockets = GetSelectedSockets();
499 Вызывает SelectedSockets.AddUnique(InSelectedSocket)
500 Вызывает SetSelectedSockets(SelectedSockets)
```

<a id="sym-1132665"></a>

## SSocketManager::RemoveSelectedSocket

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 503 · function

```
void SSocketManager::RemoveSelectedSocket(const UStaticMeshSocket * InSelectedSocket)
```

AST · строки 503–525

```
505 Объявляет — TSharedPtr<SocketListItem> SocketItem = nullptr;
507 Цикл — for (int32 i = 0; i < SocketListView->GetItems().Num(); ++i)
509   Если (SocketListView->GetItems()[i]->Socket == InSelectedSocket)
511     Записывает в SocketItem значение SocketListView->GetItems()[i]
512     Выходит из ближайшего цикла или switch — break;
516 Если (SocketItem == nullptr)
518   Завершает вызов без значения
521 Вызывает SocketListView->SetItemSelection(SocketItem, false)
523 Вызывает SocketListView->RequestListRefresh()
524 Вызывает SocketSelectionChanged(GetSelectedSockets())
```

<a id="sym-1132666"></a>

## SSocketManager::MakeWidgetFromOption

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 527 · function

```
TSharedRef<ITableRow> SSocketManager::MakeWidgetFromOption(TSharedPtr<SocketListItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 527–533

```
529 Возвращает SNew( SSocketDisplayItem, OwnerTable ) .SocketItem(InItem) .SocketManagerPtr(SharedThis(this)) .ReadOnly(bReadOnly)
```

<a id="sym-1132667"></a>

## SSocketManager::CreateSocket

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 535 · function

```
void SSocketManager::CreateSocket()
```

AST · строки 535–580

```
537 Объявляет — TSharedPtr<IStaticMeshEditor> StaticMeshEditorPinned = StaticMeshEditorPtr.Pin();
538 Если (StaticMeshEditorPinned.IsValid())
540   Объявляет — UStaticMesh* CurrentStaticMesh = StaticMeshEditorPinned->GetStaticMesh();
542   Объявляет — const FScopedTransaction Transaction( LOCTEXT( "CreateSocket", "Create Socket" ) );
544   Объявляет — UStaticMeshSocket* NewSocket = NewObject<UStaticMeshSocket>(CurrentStaticMesh);
545   Вызывает check(NewSocket)
547   Если (FEngineAnalytics::IsAvailable())
549     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.StaticMesh.CreateSocket"))
552   Объявляет — FString SocketNameString = TEXT("Socket");
553   Объявляет — FName SocketName = FName(*SocketNameString);
556   Объявляет — int32 Index = 0;
557   Цикл с условием — while (CheckForDuplicateSocket(SocketName.ToString()))
559     Записывает в SocketName значение FName(*FString::Printf(TEXT("%s%i"), *SocketNameString, Index))
560     Операция — ++Index
564   Записывает в NewSocket->SocketName значение SocketName
565   Вызывает NewSocket->SetFlags( RF_Transactional )
566   Вызывает NewSocket->OnPropertyChanged().AddSP( this, &SSocketManager::OnSocketPropertyChanged )
568   Вызывает CurrentStaticMesh->PreEditChange(NULL)
569   Вызывает CurrentStaticMesh->AddSocket(NewSocket)
570   Вызывает CurrentStaticMesh->PostEditChange()
571   Вызывает CurrentStaticMesh->MarkPackageDirty()
573   Объявляет — TSharedPtr< SocketListItem > SocketItem = MakeShareable( new SocketListItem(NewSocket) );
574   Вызывает SocketList.Add( SocketItem )
575   Вызывает SocketListView->RequestListRefresh()
577   Вызывает SocketListView->SetSelection(SocketItem)
578   Вызывает RequestRenameSelectedSocket()
```

<a id="sym-1132668"></a>

## SSocketManager::DuplicateSelectedSocket

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 582 · function

```
void SSocketManager::DuplicateSelectedSocket()
```

AST · строки 582–610

```
584 Объявляет — TSharedPtr<IStaticMeshEditor> StaticMeshEditorPinned = StaticMeshEditorPtr.Pin();
586 Объявляет — UStaticMeshSocket* SelectedSocket = GetSelectedSocket();
588 Если (StaticMeshEditorPinned.IsValid() && SelectedSocket)
590   Объявляет — const FScopedTransaction Transaction( LOCTEXT( "SocketManager_DuplicateSocket", "Duplicate Socket" ) );
592   Объявляет — UStaticMesh* CurrentStaticMesh = StaticMeshEditorPinned->GetStaticMesh();
594   Объявляет — UStaticMeshSocket* NewSocket = DuplicateObject(SelectedSocket, CurrentStaticMesh);
597   Записывает в NewSocket->SocketName значение MakeUniqueObjectName(CurrentStaticMesh, UStaticMeshSocket::StaticClass(), NewSocket->SocketName)
600   Вызывает CurrentStaticMesh->PreEditChange(NULL)
601   Вызывает CurrentStaticMesh->AddSocket(NewSocket)
602   Вызывает CurrentStaticMesh->PostEditChange()
603   Вызывает CurrentStaticMesh->MarkPackageDirty()
605   Вызывает RefreshSocketList()
608   Вызывает SetSelectedSocket(NewSocket)
```

<a id="sym-1132669"></a>

## SSocketManager::DuplicateSelectedSockets

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 612 · function

```
void SSocketManager::DuplicateSelectedSockets()
```

AST · строки 612–650

```
614 Объявляет — TSharedPtr<IStaticMeshEditor> StaticMeshEditorPinned = StaticMeshEditorPtr.Pin();
616 Объявляет — TArray<UStaticMeshSocket*> SelectedSockets = GetSelectedSockets();
618 Если (!StaticMeshEditorPinned.IsValid() || SelectedSockets.Num() == 0)
620   Завершает вызов без значения
623 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SocketManager_DuplicateSocket", "Duplicate Socket"));
625 Объявляет — UStaticMesh* CurrentStaticMesh = StaticMeshEditorPinned->GetStaticMesh();
627 Вызывает CurrentStaticMesh->PreEditChange(NULL)
629 Объявляет — TArray<UStaticMeshSocket*> NewSockets;
630 Вызывает NewSockets.Reserve(SelectedSockets.Num())
631 Перебор — for (UStaticMeshSocket* SelectedSocket : SelectedSockets)
633   Объявляет — UStaticMeshSocket* NewSocket = DuplicateObject(SelectedSocket, CurrentStaticMesh);
634   Вызывает NewSockets.Add(NewSocket)
637   Записывает в NewSocket->SocketName значение MakeUniqueObjectName(CurrentStaticMesh, UStaticMeshSocket::StaticClass(), NewSocket->SocketName)
640   Вызывает CurrentStaticMesh->AddSocket(NewSocket)
643 Вызывает CurrentStaticMesh->PostEditChange()
644 Вызывает CurrentStaticMesh->MarkPackageDirty()
646 Вызывает RefreshSocketList()
649 Вызывает SetSelectedSockets(NewSockets)
```

<a id="sym-1132670"></a>

## SSocketManager::UpdateStaticMesh

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 652 · function

```
void SSocketManager::UpdateStaticMesh()
```

Передаёт управление RefreshSocketList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 652–655

```
654 Вызывает RefreshSocketList()
```

<a id="sym-1132671"></a>

## SSocketManager::SetSelectedSockets

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 657 · function

```
void SSocketManager::SetSelectedSockets(TArray<UStaticMeshSocket * > & InSelectedSockets)
```

AST · строки 657–688

```
659 Если (InSelectedSockets.Num())
661   Объявляет — TArray<TSharedPtr<SocketListItem>> SocketItems;
663   Перебор — for (const UStaticMeshSocket* Socket : InSelectedSockets)
665     Цикл — for (int32 i = 0; i < SocketListView->GetItems().Num(); ++i)
667       Если (SocketListView->GetItems()[i]->Socket == Socket)
669         Вызывает SocketItems.Add(SocketListView->GetItems()[i])
674   Вызывает SocketListView->ClearSelection()
675   Вызывает SocketListView->SetItemSelection(SocketItems, true)
677   Вызывает SocketListView->RequestListRefresh()
678   Вызывает SocketSelectionChanged(InSelectedSockets)
680 Иначе
682   Вызывает SocketListView->ClearSelection()
684   Вызывает SocketListView->RequestListRefresh()
686   Вызывает SocketSelectionChanged(NULL)
```

<a id="sym-1132672"></a>

## SSocketManager::RequestRenameSelectedSocket

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 690 · function

```
void SSocketManager::RequestRenameSelectedSocket()
```

AST · строки 690–698

```
692 Если (SocketListView->GetSelectedItems().Num() == 1)
694   Объявляет — TSharedPtr< SocketListItem > SocketItem = SocketListView->GetSelectedItems()[0];
695   Вызывает SocketListView->RequestScrollIntoView(SocketItem)
696   Записывает в DeferredRenameRequest значение SocketItem
```

<a id="sym-1132673"></a>

## SSocketManager::DeleteSelectedSocket

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 700 · function

```
void SSocketManager::DeleteSelectedSocket()
```

AST · строки 700–719

```
702 Если (SocketListView->GetSelectedItems().Num())
704   Объявляет — const FScopedTransaction Transaction( LOCTEXT( "DeleteSocket", "Delete Socket" ) );
706   Объявляет — TSharedPtr<IStaticMeshEditor> StaticMeshEditorPinned = StaticMeshEditorPtr.Pin();
707   Если (StaticMeshEditorPinned.IsValid())
709     Объявляет — UStaticMesh* CurrentStaticMesh = StaticMeshEditorPinned->GetStaticMesh();
710     Вызывает CurrentStaticMesh->PreEditChange(NULL)
711     Объявляет — UStaticMeshSocket* SelectedSocket = SocketListView->GetSelectedItems()[ 0 ]->Socket;
712     Вызывает SelectedSocket->OnPropertyChanged().RemoveAll( this )
713     Вызывает CurrentStaticMesh->Sockets.Remove(SelectedSocket)
714     Вызывает CurrentStaticMesh->PostEditChange()
716     Вызывает RefreshSocketList()
```

<a id="sym-1132674"></a>

## SSocketManager::DeleteSelectedSockets

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 721 · function

```
void SSocketManager::DeleteSelectedSockets()
```

AST · строки 721–744

```
723 Если (SocketListView->GetSelectedItems().Num())
725   Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeleteSockets", "Delete Sockets"));
727   Объявляет — TSharedPtr<IStaticMeshEditor> StaticMeshEditorPinned = StaticMeshEditorPtr.Pin();
728   Если (StaticMeshEditorPinned.IsValid())
730     Объявляет — UStaticMesh* CurrentStaticMesh = StaticMeshEditorPinned->GetStaticMesh();
731     Вызывает CurrentStaticMesh->PreEditChange(NULL)
732     Цикл — for (int32 i = 0; i < SocketListView->GetSelectedItems().Num(); ++i)
734       Объявляет — UStaticMeshSocket* SelectedSocket = SocketListView->GetSelectedItems()[i]->Socket;
735       Вызывает SelectedSocket->OnPropertyChanged().RemoveAll(this)
736       Вызывает CurrentStaticMesh->Sockets.Remove(SelectedSocket)
739     Вызывает CurrentStaticMesh->PostEditChange()
741     Вызывает RefreshSocketList()
```

<a id="sym-1132675"></a>

## SSocketManager::RefreshSocketList

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 746 · function

```
void SSocketManager::RefreshSocketList()
```

AST · строки 746–820

```
750 Объявляет — TSharedPtr<IStaticMeshEditor> StaticMeshEditorPinned = StaticMeshEditorPtr.Pin();
751 Если (StaticMeshEditorPinned.IsValid())
753   Объявляет — bool bIsSameStaticMesh = true;
754   Объявляет — UStaticMesh* CurrentStaticMesh = StaticMeshEditorPinned->GetStaticMesh();
755   Если (!StaticMesh.IsValid() || CurrentStaticMesh != StaticMesh.Get())
757     Записывает в StaticMesh значение CurrentStaticMesh
758     Записывает в bIsSameStaticMesh значение false
765   Объявляет — bool bRefreshList = StaticMesh->Sockets.Num() != SocketList.Num() || !bIsSameStaticMesh || !FilterTextAtLastListRefresh.EqualTo(FilterText);
766   Если (!bRefreshList)
769     Цикл — for (int32 SocketIndex = 0; SocketIndex < StaticMesh->Sockets.Num(); ++SocketIndex)
771       Если (StaticMesh->Sockets[SocketIndex].Get() != SocketList[SocketIndex].Get()->Socket)
773         Записывает в bRefreshList значение true
774         Выходит из ближайшего цикла или switch — break;
779   Если (bRefreshList)
781     Вызывает SocketListView->ClearSelection()
782     Вызывает SocketList.Empty()
784     Объявляет — const FString FilterString = *FilterText.ToString();
786     Цикл — for (int32 i = 0; i < StaticMesh->Sockets.Num(); i++)
788       Объявляет — UStaticMeshSocket* Socket = StaticMesh->Sockets[i];
789       Объявляет — const FString SocketString = Socket->SocketName.ToString();
792       Если (!FilterText.IsEmpty() && !SocketString.Contains(FilterString))
794         Переходит к следующей итерации — continue;
797       Вызывает SocketList.Add(MakeShareable(new SocketListItem(Socket)))
800     Вызывает SocketListView->RequestListRefresh()
801     Записывает в FilterTextAtLastListRefresh значение FilterText
805   Если (SocketListView->GetSelectedItems().Num())
807     Объявляет — TArray< UObject* > ObjectList;
808     Вызывает ObjectList.Add(SocketListView->GetSelectedItems()[0]->Socket)
809     Вызывает SocketDetailsView->SetObjects(ObjectList, true)
812   Вызывает StaticMeshEditorPinned->RefreshViewport()
814 Иначе
816   Вызывает SocketList.Empty()
817   Вызывает SocketListView->ClearSelection()
818   Вызывает SocketListView->RequestListRefresh()
```

<a id="sym-1132676"></a>

## SSocketManager::CheckForDuplicateSocket

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 822 · function

```
bool SSocketManager::CheckForDuplicateSocket(const FString & InSocketName)
```

AST · строки 822–833

```
824 Цикл — for( int32 i=0; i < SocketList.Num(); i++)
826   Если (SocketList[i]->Socket->SocketName.ToString() == InSocketName)
828     Возвращает true
832 Возвращает false
```

<a id="sym-1132677"></a>

## SSocketManager::SocketSelectionChanged

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 835 · function

```
void SSocketManager::SocketSelectionChanged(UStaticMeshSocket * InSocket)
```

AST · строки 835–851

```
837 Объявляет — TArray<UStaticMeshSocket*> SelectedSockets = GetSelectedSockets();
839 Объявляет — TArray<UObject*> SelectedObjects;
840 Вызывает SelectedObjects.Reserve(SelectedSockets.Num())
842 Перебор — for (UStaticMeshSocket* Socket : SelectedSockets)
844   Вызывает SelectedObjects.Add(Socket)
847 Вызывает SocketDetailsView->SetObjects(SelectedObjects)
850 Вызывает OnSocketSelectionChanged.ExecuteIfBound()
```

<a id="sym-1132678"></a>

## SSocketManager::SocketSelectionChanged

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 853 · function

```
void SSocketManager::SocketSelectionChanged(TArray<UStaticMeshSocket * > InSockets)
```

AST · строки 853–870

```
855 Объявляет — TArray<UObject*> SelectedObjects;
856 Вызывает SelectedObjects.Reserve(InSockets.Num())
858 Перебор — for (UStaticMeshSocket* Socket : InSockets)
860   Если (Socket)
862     Вызывает SelectedObjects.Add(Socket)
866 Вызывает SocketDetailsView->SetObjects(SelectedObjects)
869 Вызывает OnSocketSelectionChanged.ExecuteIfBound()
```

<a id="sym-1132679"></a>

## SSocketManager::SocketSelectionChanged_Execute

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 872 · function

```
void SSocketManager::SocketSelectionChanged_Execute(TSharedPtr<SocketListItem> InItem,ESelectInfo::Type)
```

AST · строки 872–882

```
874 Если (InItem.IsValid())
876   Вызывает SocketSelectionChanged(InItem->Socket)
878 Иначе
880   Вызывает SocketSelectionChanged(NULL)
```

<a id="sym-1132680"></a>

## SSocketManager::CreateSocket_Execute

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 884 · function

```
FReply SSocketManager::CreateSocket_Execute()
```

AST · строки 884–889

```
886 Вызывает CreateSocket()
888 Возвращает FReply::Handled()
```

<a id="sym-1132681"></a>

## SSocketManager::CreateSocket_IsVisible

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 891 · function

```
EVisibility SSocketManager::CreateSocket_IsVisible() const
```

Выбирает возвращаемое выражение по условию bReadOnly. При истинном условии вычисляется EVisibility::Collapsed, при ложном — EVisibility::Visible.

AST · строки 891–894

```
893 Возвращает bReadOnly ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1132682"></a>

## SSocketManager::GetSocketHeaderText

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 896 · function

```
FText SSocketManager::GetSocketHeaderText() const
```

AST · строки 896–905

```
898 Объявляет — UStaticMesh* CurrentStaticMesh = nullptr;
899 Объявляет — TSharedPtr<IStaticMeshEditor> StaticMeshEditorPinned = StaticMeshEditorPtr.Pin();
900 Если (StaticMeshEditorPinned.IsValid())
902   Записывает в CurrentStaticMesh значение StaticMeshEditorPinned->GetStaticMesh()
904 Возвращает FText::Format(LOCTEXT("SocketHeader_TotalFmt", "{0} sockets"), FText::AsNumber((CurrentStaticMesh != nullptr) ? CurrentStaticMesh->Sockets.Num() : 0))
```

<a id="sym-1132683"></a>

## SSocketManager::SocketName_TextChanged

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 907 · function

```
void SSocketManager::SocketName_TextChanged(const FText & InText)
```

AST · строки 907–910

```
909 Вызывает CheckForDuplicateSocket(InText.ToString())
```

<a id="sym-1132684"></a>

## SSocketManager::OnContextMenuOpening

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 912 · function

```
TSharedPtr<SWidget> SSocketManager::OnContextMenuOpening()
```

AST · строки 912–935

```
914 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
916 Объявляет — TSharedPtr<IStaticMeshEditor> StaticMeshEditorPinned = StaticMeshEditorPtr.Pin();
917 Если (!StaticMeshEditorPinned.IsValid())
919   Возвращает TSharedPtr<SWidget>()
922 Объявляет — FMenuBuilder MenuBuilder( bShouldCloseWindowAfterMenuSelection, StaticMeshEditorPinned->GetToolkitCommands());
925 Вызывает MenuBuilder.BeginSection("BasicOperations")
927 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
928 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Duplicate)
929 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename)
931 Вызывает MenuBuilder.EndSection()
934 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1132685"></a>

## SSocketManager::NotifyPostChange

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 937 · function

```
void SSocketManager::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 937–948

```
939 Объявляет — TArray< TSharedPtr< SocketListItem > > SelectedList = SocketListView->GetSelectedItems();
940 Если (SelectedList.Num())
942   Если (PropertyThatChanged->GetName() == TEXT("Pitch") || PropertyThatChanged->GetName() == TEXT("Yaw") || PropertyThatChanged->GetName() == TEXT("Roll"))
944     Объявляет — const UStaticMeshSocket* Socket = SelectedList[0]->Socket;
945     Вызывает WorldSpaceRotation.Set( Socket->RelativeRotation.Pitch, Socket->RelativeRotation.Yaw, Socket->RelativeRotation.Roll )
```

<a id="sym-1132686"></a>

## SSocketManager::AddPropertyChangeListenerToSockets

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 950 · function

```
void SSocketManager::AddPropertyChangeListenerToSockets()
```

AST · строки 950–961

```
952 Объявляет — TSharedPtr<IStaticMeshEditor> StaticMeshEditorPinned = StaticMeshEditorPtr.Pin();
953 Если (StaticMeshEditorPinned.IsValid())
955   Объявляет — UStaticMesh* CurrentStaticMesh = StaticMeshEditorPinned->GetStaticMesh();
956   Цикл — for (int32 i = 0; i < CurrentStaticMesh->Sockets.Num(); ++i)
958     Вызывает CurrentStaticMesh->Sockets[i]->OnPropertyChanged().AddSP(this, &SSocketManager::OnSocketPropertyChanged)
```

<a id="sym-1132687"></a>

## SSocketManager::RemovePropertyChangeListenerFromSockets

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 963 · function

```
void SSocketManager::RemovePropertyChangeListenerFromSockets()
```

AST · строки 963–977

```
965 Объявляет — TSharedPtr<IStaticMeshEditor> StaticMeshEditorPinned = StaticMeshEditorPtr.Pin();
966 Если (StaticMeshEditorPinned.IsValid())
968   Объявляет — UStaticMesh* CurrentStaticMesh = StaticMeshEditorPinned->GetStaticMesh();
969   Если (CurrentStaticMesh)
971     Цикл — for (int32 i = 0; i < CurrentStaticMesh->Sockets.Num(); ++i)
973       Вызывает CurrentStaticMesh->Sockets[i]->OnPropertyChanged().RemoveAll(this)
```

<a id="sym-1132688"></a>

## SSocketManager::OnSocketPropertyChanged

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 979 · function

```
void SSocketManager::OnSocketPropertyChanged(const UStaticMeshSocket * Socket,const FProperty * ChangedProperty)
```

AST · строки 979–1043

```
981 Объявляет — static FName RelativeRotationName(TEXT("RelativeRotation"));
982 Объявляет — static FName RelativeLocationName(TEXT("RelativeLocation"));
984 Вызывает check(Socket != nullptr)
986 Объявляет — FName ChangedPropertyName = ChangedProperty->GetFName();
988 Если ( ChangedPropertyName == RelativeRotationName )
990   Объявляет — TArray<UStaticMeshSocket*> SelectedSockets = GetSelectedSockets();
991   Перебор — for (const UStaticMeshSocket* SelectedSocket : SelectedSockets)
993     Если (Socket == SelectedSocket)
995       Вызывает WorldSpaceRotation.Set(Socket->RelativeRotation.Pitch, Socket->RelativeRotation.Yaw, Socket->RelativeRotation.Roll)
1000 Объявляет — TSharedPtr<IStaticMeshEditor> StaticMeshEditorPinned = StaticMeshEditorPtr.Pin();
1001 Если (!StaticMeshEditorPinned.IsValid())
1003   Завершает вызов без значения
1006 Если (ChangedPropertyName == RelativeRotationName || ChangedPropertyName == RelativeLocationName)
1009   Объявляет — UStaticMesh* CurrentStaticMesh = StaticMeshEditorPinned->GetStaticMesh();
1010   Если (CurrentStaticMesh != nullptr)
1012     Объявляет — bool bUpdatedChild = false;
1014     Цикл — for (TObjectIterator<UStaticMeshComponent> It; It; ++It)
1016       Если (It->GetStaticMesh() == CurrentStaticMesh)
1018         Объявляет — const AActor* Actor = It->GetOwner();
1019         Если (Actor != nullptr)
1021           Объявляет — const USceneComponent* Root = Actor->GetRootComponent();
1022           Если (Root != nullptr)
1024             Перебор — for (USceneComponent* Child : Root->GetAttachChildren())
1026               Если (Child != nullptr && Child->GetAttachSocketName() == Socket->SocketName)
1028                 Вызывает Child->UpdateComponentToWorld()
1029                 Записывает в bUpdatedChild значение true
1037     Если (bUpdatedChild)
1039       Вызывает GUnrealEd->RedrawLevelEditingViewports()
```

<a id="sym-1132689"></a>

## SSocketManager::OnFilterTextChanged

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 1045 · function

```
void SSocketManager::OnFilterTextChanged(const FText & SearchText)
```

AST · строки 1045–1050

```
1047 Записывает в FilterText значение SearchText
1049 Вызывает RefreshSocketList()
```

<a id="sym-1132690"></a>

## SSocketManager::OnFilterTextCommitted

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 1052 · function

```
void SSocketManager::OnFilterTextCommitted(const FText & SearchText,ETextCommit::Type CommitInfo)
```

Передаёт управление OnFilterTextChanged с аргументами SearchText. Сам вызов записан как отдельная инструкция.

AST · строки 1052–1056

```
1055 Вызывает OnFilterTextChanged(SearchText)
```

<a id="sym-1132691"></a>

## SSocketManager::PostUndo

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 1058 · function

```
void SSocketManager::PostUndo()
```

Передаёт управление RefreshSocketList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1058–1061

```
1060 Вызывает RefreshSocketList()
```

<a id="sym-1132692"></a>

## SSocketManager::OnItemScrolledIntoView

Source/Editor/UnrealEd/Private/SSocketManager.cpp, строка 1063 · function

```
void SSocketManager::OnItemScrolledIntoView(TSharedPtr<SocketListItem> InItem,const TSharedPtr<ITableRow> & InWidget)
```

AST · строки 1063–1071

```
1065 Объявляет — TSharedPtr<SocketListItem> DeferredRenameRequestPinned = DeferredRenameRequest.Pin();
1066 Если ( DeferredRenameRequestPinned.IsValid() )
1068   Вызывает DeferredRenameRequestPinned->OnRenameRequested.ExecuteIfBound()
1069   Вызывает DeferredRenameRequest.Reset()
```

<a id="sym-1132693"></a>

## SSocketManager::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 25 · function

```
SSocketManager::SLATE_BEGIN_ARGS(SSocketManager)
```

AST · строки 25–28

```
25 Инициализирует — : _StaticMeshEditorPtr(), _ReadOnly(false)
28 Пустое тело функции.
```

<a id="sym-1132694"></a>

## SSocketManager::SLATE_ARGUMENT

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 29 · prototype

```
SSocketManager::SLATE_ARGUMENT(TSharedPtr<IStaticMeshEditor>,StaticMeshEditorPtr)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1132695"></a>

## SSocketManager::~SSocketManager

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 36 · prototype

```
SSocketManager::~SSocketManager()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132658)

<a id="sym-1132696"></a>

## SSocketManager::GetSelectedSocket

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 39 · prototype

```
UStaticMeshSocket * SSocketManager::GetSelectedSocket() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132659)

Комментарий исходника

```
ISocketManager interface
```

<a id="sym-1132697"></a>

## SSocketManager::GetSelectedSockets

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 40 · prototype

```
TArray<UStaticMeshSocket * > SSocketManager::GetSelectedSockets() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132660)

<a id="sym-1132698"></a>

## SSocketManager::HasSelectedSockets

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 41 · prototype

```
bool SSocketManager::HasSelectedSockets() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132661)

<a id="sym-1132699"></a>

## SSocketManager::SetSelectedSocket

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 42 · prototype

```
void SSocketManager::SetSelectedSocket(UStaticMeshSocket * InSelectedSocket)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132663)

<a id="sym-1132700"></a>

## SSocketManager::AddSelectedSocket

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 43 · prototype

```
void SSocketManager::AddSelectedSocket(UStaticMeshSocket * InSelectedSocket)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132664)

<a id="sym-1132701"></a>

## SSocketManager::RemoveSelectedSocket

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 44 · prototype

```
void SSocketManager::RemoveSelectedSocket(const UStaticMeshSocket * InSelectedSocket)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132665)

<a id="sym-1132702"></a>

## SSocketManager::DeleteSelectedSocket

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 45 · prototype

```
void SSocketManager::DeleteSelectedSocket()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132673)

<a id="sym-1132703"></a>

## SSocketManager::DeleteSelectedSockets

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 46 · prototype

```
void SSocketManager::DeleteSelectedSockets()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132674)

<a id="sym-1132704"></a>

## SSocketManager::DuplicateSelectedSocket

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 47 · prototype

```
void SSocketManager::DuplicateSelectedSocket()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132668)

<a id="sym-1132705"></a>

## SSocketManager::DuplicateSelectedSockets

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 48 · prototype

```
void SSocketManager::DuplicateSelectedSockets()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132669)

<a id="sym-1132706"></a>

## SSocketManager::RequestRenameSelectedSocket

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 49 · prototype

```
void SSocketManager::RequestRenameSelectedSocket()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132672)

<a id="sym-1132707"></a>

## SSocketManager::UpdateStaticMesh

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 50 · prototype

```
void SSocketManager::UpdateStaticMesh()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132670)

<a id="sym-1132708"></a>

## SSocketManager::SetSelectedSockets

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 53 · prototype

```
void SSocketManager::SetSelectedSockets(TArray<UStaticMeshSocket * > & InSelectedSockets)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132671)

<a id="sym-1132709"></a>

## SSocketManager::CheckForDuplicateSocket

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 62 · prototype

```
bool SSocketManager::CheckForDuplicateSocket(const FString & InSocketName)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132676)

Комментарий исходника

```
Checks for a duplicate socket using the name for comparison.

@param InSocketName			The name to compare.

@return						TRUE if another socket already exists with that name.
```

<a id="sym-1132710"></a>

## SSocketManager::MakeWidgetFromOption

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 66 · prototype

```
TSharedRef<ITableRow> SSocketManager::MakeWidgetFromOption(TSharedPtr<struct SocketListItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132666)

Комментарий исходника

```
Creates a widget from the list item.
```

<a id="sym-1132711"></a>

## SSocketManager::CreateSocket

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 69 · prototype

```
void SSocketManager::CreateSocket()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132667)

Комментарий исходника

```
Creates a socket with a specified name.
```

<a id="sym-1132712"></a>

## SSocketManager::RefreshSocketList

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 72 · prototype

```
void SSocketManager::RefreshSocketList()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132675)

Комментарий исходника

```
Refreshes the socket list.
```

<a id="sym-1132713"></a>

## SSocketManager::GetSelectSocketMessageVisibility

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 75 · prototype

```
EVisibility SSocketManager::GetSelectSocketMessageVisibility() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132662)

Комментарий исходника

```
Gets the visibility of the select a socket message
```

<a id="sym-1132714"></a>

## SSocketManager::SocketSelectionChanged

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 82 · prototype

```
void SSocketManager::SocketSelectionChanged(UStaticMeshSocket * InSocket)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132677)

Комментарий исходника

```
Updates the details to the selected socket.

@param InSocket				The newly selected socket.
```

<a id="sym-1132715"></a>

## SSocketManager::SocketSelectionChanged

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 83 · prototype

```
void SSocketManager::SocketSelectionChanged(TArray<UStaticMeshSocket * > InSockets)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132678)

<a id="sym-1132716"></a>

## SSocketManager::SocketSelectionChanged_Execute

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 86 · prototype

```
void SSocketManager::SocketSelectionChanged_Execute(TSharedPtr<SocketListItem> InItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132679)

Комментарий исходника

```
Callback for the list view when an item is selected.
```

<a id="sym-1132717"></a>

## SSocketManager::CreateSocket_Execute

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 89 · prototype

```
FReply SSocketManager::CreateSocket_Execute()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132680)

Комментарий исходника

```
Callback for the Create Socket button.
```

<a id="sym-1132718"></a>

## SSocketManager::CreateSocket_IsVisible

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 92 · prototype

```
EVisibility SSocketManager::CreateSocket_IsVisible() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132681)

Комментарий исходника

```
Determines if the Create Socket button is visible.
```

<a id="sym-1132719"></a>

## SSocketManager::GetSocketHeaderText

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 94 · prototype

```
FText SSocketManager::GetSocketHeaderText() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132682)

<a id="sym-1132720"></a>

## SSocketManager::SocketName_TextChanged

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 97 · prototype

```
void SSocketManager::SocketName_TextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132683)

Комментарий исходника

```
Callback for when the socket name textbox is changed, verifies the name is not a duplicate.
```

<a id="sym-1132721"></a>

## SSocketManager::OnContextMenuOpening

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 100 · prototype

```
TSharedPtr<SWidget> SSocketManager::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132684)

Комментарий исходника

```
Callback to retrieve the context menu for the list view
```

<a id="sym-1132722"></a>

## SSocketManager::NotifyPostChange

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 103 · prototype

```
void SSocketManager::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132685)

Комментарий исходника

```
FNotifyHook interface
```

<a id="sym-1132723"></a>

## SSocketManager::PostUndo

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 106 · prototype

```
void SSocketManager::PostUndo()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132691)

Комментарий исходника

```
Post undo
```

<a id="sym-1132724"></a>

## SSocketManager::OnItemScrolledIntoView

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 109 · prototype

```
void SSocketManager::OnItemScrolledIntoView(TSharedPtr<SocketListItem> InItem,const TSharedPtr<ITableRow> & InWidget)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132692)

Комментарий исходника

```
Callback when an item is scrolled into view, handling calls to rename items
```

<a id="sym-1132725"></a>

## SSocketManager::AddPropertyChangeListenerToSockets

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 112 · prototype

```
void SSocketManager::AddPropertyChangeListenerToSockets()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132686)

Комментарий исходника

```
Add a property change listener to each socket.
```

<a id="sym-1132726"></a>

## SSocketManager::RemovePropertyChangeListenerFromSockets

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 115 · prototype

```
void SSocketManager::RemovePropertyChangeListenerFromSockets()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132687)

Комментарий исходника

```
Remove the property change listener from the sockets.
```

<a id="sym-1132727"></a>

## SSocketManager::OnSocketPropertyChanged

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 118 · prototype

```
void SSocketManager::OnSocketPropertyChanged(const UStaticMeshSocket * Socket,const FProperty * ChangedProperty)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132688)

Комментарий исходника

```
Called when a socket property has changed.
```

<a id="sym-1132728"></a>

## SSocketManager::OnFilterTextChanged

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 126 · prototype

```
void SSocketManager::OnFilterTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132689)

Комментарий исходника

```
Filters the SListView when the user changes the search text box (NameFilterBox)

@param SearchText - The text the user has typed
```

<a id="sym-1132729"></a>

## SSocketManager::OnFilterTextCommitted

Source/Editor/UnrealEd/Private/SSocketManager.h, строка 136 · prototype

```
void SSocketManager::OnFilterTextCommitted(const FText & SearchText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132690)

Комментарий исходника

```
Filters the SListView when the user hits enter or clears the search box
Simply calls OnFilterTextChanged

@param SearchText - The text the user has typed
@param CommitInfo - Not used
```

<a id="sym-1132730"></a>

## STransformViewportToolBar::Construct

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 42 · function

```
void STransformViewportToolBar::Construct(const FArguments & InArgs)
```

AST · строки 42–55

```
44 Записывает в Viewport значение InArgs._Viewport
45 Записывает в CommandList значение InArgs._CommandList
46 Записывает в OnCamSpeedChanged значение InArgs._OnCamSpeedChanged
47 Записывает в OnCamSpeedScalarChanged значение InArgs._OnCamSpeedScalarChanged
49 Операция — ChildSlot [ MakeTransformToolBar(InArgs._Extenders) ]
54 Вызывает SViewportToolBar::Construct(SViewportToolBar::FArguments())
```

<a id="sym-1132731"></a>

## STransformViewportToolBar::MakeSurfaceSnappingButton

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 57 · function

```
TSharedRef<SWidget> STransformViewportToolBar::MakeSurfaceSnappingButton()
```

AST · строки 57–69

```
59 Вызывает check(!SurfaceSnappingMenu.IsValid())
60 Записывает в SurfaceSnappingMenu значение SNew(SEditorViewportToolbarMenu) .ParentToolBar(SharedThis(this)) .Image("EditorViewport.ToggleSurfaceSnapping") .ToolTipText(LOCTEXT("SnapToSurfaceMenu_ToolTip", "Control how objects snap to surfaces")) .OnGetMenuContent(this, &STransformViewportToolBar::GenerateSurfaceSnappingMenu) .ForegroundColor(this, &STransformViewportToolBar::GetSurfaceSnappingForegroundColor)
68 Возвращает SurfaceSnappingMenu.ToSharedRef()
```

<a id="sym-1132732"></a>

## STransformViewportToolBar::GenerateSurfaceSnappingMenu

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 71 · function

```
TSharedRef<SWidget> STransformViewportToolBar::GenerateSurfaceSnappingMenu()
```

AST · строки 71–122

```
73 Объявляет — auto IsSnappingEnabled = [] { return GetDefault<ULevelEditorViewportSettings>()->SnapToSurface.bEnabled; };
77 Объявляет — const bool bCloseAfterSelection = true;
78 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, CommandList);
80 Вызывает MenuBuilder.AddMenuEntry(FEditorViewportCommands::Get().SurfaceSnapping)
82 Вызывает MenuBuilder.BeginSection("SurfaceSnappingSettings", LOCTEXT("SnapToSurfaceSettings", "Settings"))
84 Вызывает MenuBuilder.AddMenuEntry(FEditorViewportCommands::Get().RotateToSurfaceNormal)
86 Вызывает MenuBuilder.AddWidget( SNew( SBox ) .Padding( FMargin(8.0f, 0.0f, 0.0f, 0.0f) ) .MinDesiredWidth( 100.0f ) [ SNew ( SBorder ) .BorderImage(FAppStyle::Get().GetBrush("Menu.WidgetBorder")) .Padding(FMargin(1.0f)) [ SNew(SNumericEntryBox<float>) .IsEnabled(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateStatic(IsSnappingEnabled))) .Value( TAttribute<TOptional<float>>::Create(TAttribute<TOptional<float>>::FGetter::CreateStatic([] { const auto& Settings = GetDefault<ULevelEditorViewportSettings>()->SnapToSurface; return TOptional<float>(Settings.SnapOffsetExtent); })) ) .OnValueChanged(SNumericEntryBox<float>::FOnValueChanged::CreateStatic([](float Val) { GetMutableDefault<ULevelEditorViewportSettings>()->SnapToSurface.SnapOffsetExtent = Val; })) .MinValue(0.f) .MaxValue(static_cast<float>(HALF_WORLD_MAX)) .MaxSliderValue(1000.f) // 'Sensible' range for the slider (10m) .AllowSpin(true) ] ], LOCTEXT("SnapToSurfaceSettings_Offset", "Surface Offset") )
119 Вызывает MenuBuilder.EndSection()
121 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1132733"></a>

## STransformViewportToolBar::GenerateSurfaceSnappingMenu::__anond17bcc370102

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 73 · function

```
STransformViewportToolBar::GenerateSurfaceSnappingMenu::__anond17bcc370102
```

Лямбда AST · строки 73–75

```
73 Захват лямбды — []
74 Возвращает GetDefault<ULevelEditorViewportSettings>()->SnapToSurface.bEnabled
```

<a id="sym-1132734"></a>

## STransformViewportToolBar::GenerateSurfaceSnappingMenu::__anond17bcc370202

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 100 · function

```
STransformViewportToolBar::GenerateSurfaceSnappingMenu::__anond17bcc370202
```

Лямбда AST · строки 100–103

```
99 Захват лямбды — []
101 Объявляет — const auto& Settings = GetDefault<ULevelEditorViewportSettings>()->SnapToSurface;
102 Возвращает TOptional<float>(Settings.SnapOffsetExtent)
```

<a id="sym-1132735"></a>

## STransformViewportToolBar::GenerateSurfaceSnappingMenu::__anond17bcc370302

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 106 · function

```
STransformViewportToolBar::GenerateSurfaceSnappingMenu::__anond17bcc370302(float Val)
```

Лямбда AST · строки 106–108

```
105 Захват лямбды — []
107 Записывает в GetMutableDefault<ULevelEditorViewportSettings>()->SnapToSurface.SnapOffsetExtent значение Val
```

<a id="sym-1132736"></a>

## STransformViewportToolBar::GetSurfaceSnappingForegroundColor

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 124 · function

```
FSlateColor STransformViewportToolBar::GetSurfaceSnappingForegroundColor() const
```

AST · строки 124–151

```
126 Объявляет — static const FCheckBoxStyle& ViewportToolbarCheckStyle = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("EditorViewportToolBar").ToggleButton;
128 Объявляет — const bool bSurfaceSnappingEnabled = GetDefault<ULevelEditorViewportSettings>()->SnapToSurface.bEnabled;
130 Объявляет — bool bShouldAppearHovered = SurfaceSnappingMenu->IsHovered() || SurfaceSnappingMenu->IsMenuOpen();
132 Если (bShouldAppearHovered && bSurfaceSnappingEnabled)
134   Возвращает ViewportToolbarCheckStyle.CheckedHoveredForeground
137 Иначе
137   Если (bSurfaceSnappingEnabled)
139     Возвращает ViewportToolbarCheckStyle.CheckedForeground
142   Иначе
142     Если (bShouldAppearHovered)
144       Возвращает ViewportToolbarCheckStyle.HoveredForeground
147     Иначе
149       Возвращает ViewportToolbarCheckStyle.ForegroundColor
```

<a id="sym-1132737"></a>

## STransformViewportToolBar::MakeTransformToolBar

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 153 · function

```
TSharedRef<SWidget> STransformViewportToolBar::MakeTransformToolBar(const TSharedPtr<FExtender> InExtenders)
```

AST · строки 153–523

```
155 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder( CommandList, FMultiBoxCustomization::None, InExtenders );
158 Объявляет — FName ToolBarStyle = "EditorViewportToolBar";
159 Вызывает ToolbarBuilder.SetStyle(&FAppStyle::Get(), ToolBarStyle)
160 Вызывает ToolbarBuilder.SetLabelVisibility(EVisibility::Collapsed)
163 Вызывает ToolbarBuilder.SetIsFocusable( false )
165 Вызывает ToolbarBuilder.BeginSection("Transform")
167 Вызывает ToolbarBuilder.BeginBlockGroup()
170 Объявляет — static FName SelectModeName = FName(TEXT("SelectMode"));
171 Вызывает ToolbarBuilder.AddToolBarButton(FEditorViewportCommands::Get().SelectMode, NAME_None, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(), SelectModeName)
174 Объявляет — static FName TranslateModeName = FName(TEXT("TranslateMode"));
175 Вызывает ToolbarBuilder.AddToolBarButton( FEditorViewportCommands::Get().TranslateMode, NAME_None, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(), TranslateModeName )
178 Объявляет — static FName TranslateRotateModeName = FName(TEXT("TranslateRotateMode"));
179 Вызывает ToolbarBuilder.AddToolBarButton( FEditorViewportCommands::Get().TranslateRotateMode, NAME_None, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(), TranslateRotateModeName )
182 Объявляет — static FName TranslateRotate2DModeName = FName(TEXT("TranslateRotate2DMode"));
183 Вызывает ToolbarBuilder.AddToolBarButton(FEditorViewportCommands::Get().TranslateRotate2DMode, NAME_None, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(), TranslateRotate2DModeName)
186 Объявляет — static FName RotateModeName = FName(TEXT("RotateMode"));
187 Вызывает ToolbarBuilder.AddToolBarButton( FEditorViewportCommands::Get().RotateMode, NAME_None, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(), RotateModeName )
190 Объявляет — static FName ScaleModeName = FName(TEXT("ScaleMode"));
191 Вызывает ToolbarBuilder.AddToolBarButton( FEditorViewportCommands::Get().ScaleMode, NAME_None, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(), ScaleModeName )
194 Вызывает ToolbarBuilder.EndBlockGroup()
195 Вызывает ToolbarBuilder.AddSeparator()
197 Вызывает ToolbarBuilder.SetIsFocusable( true )
199 Объявляет — TAttribute<FText> CoordSystemToolTip = TAttribute<FText>::CreateLambda([] { if (UEditorInteractiveGizmoManager::UsesNewTRSGizmos()) { return LOCTEXT( "CycleTransformGizmoCoordSystemWithParent_ToolTip", "Cycles the transform gizmo coordinate systems between world, local, parent and explicit space"); } return FEditorViewportCommands::Get().CycleTransformGizmoCoordSystem->GetDescription(); });
209 Вызывает ToolbarBuilder.AddToolBarButton( FEditorViewportCommands::Get().CycleTransformGizmoCoordSystem, NAME_None, TAttribute<FText>(), CoordSystemToolTip, TAttribute<FSlateIcon>(this, &STransformViewportToolBar::GetLocalToWorldIcon), FName(TEXT("CycleTransformGizmoCoordSystem")), // explictly specify what this widget should look like as a menu item FNewMenuDelegate::CreateLambda( []( FMenuBuilder& InMenuBuilder ) { InMenuBuilder.AddMenuEntry(FEditorViewportCommands::Get().RelativeCoordinateSystem_World); InMenuBuilder.AddMenuEntry(FEditorViewportCommands::Get().RelativeCoordinateSystem_Local); } ))
226 Вызывает ToolbarBuilder.EndSection()
228 Вызывает ToolbarBuilder.BeginSection("LocationGridSnap")
230 Объявляет — static FName SurfaceSnapName = FName(TEXT("SurfaceSnap"));
231 Вызывает ToolbarBuilder.AddWidget( MakeSurfaceSnappingButton(), SurfaceSnapName, false, HAlign_Fill, FNewMenuDelegate::CreateLambda( [this]( FMenuBuilder& InMenuBuilder ) { InMenuBuilder.AddWrapperSubMenu( LOCTEXT("SnapToSurfaceMenuSettings", "Surface Snap Settings"), LOCTEXT("SnapToSurfaceMenuSettings_Tooltip", "Snap To Surface Settings"), FOnGetContent::CreateSP(this, &STransformViewportToolBar::GenerateSurfaceSnappingMenu), FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.ToggleSurfaceSnapping") ); } ))
243 Вызывает ToolbarBuilder.AddSeparator()
246 Объявляет — TSharedPtr<FUICommandInfo> Command = FEditorViewportCommands::Get().LocationGridSnap;
248 Объявляет — static FName PositionSnapName = FName(TEXT("PositionSnap"));
251 Вызывает ToolbarBuilder.AddWidget( SNew(SViewportToolBarComboMenu) .IsChecked(this, &STransformViewportToolBar::IsLocationGridSnapChecked) .OnCheckStateChanged(this, &STransformViewportToolBar::HandleToggleLocationGridSnap) .Label(TAttribute<FText>::Create(&UE::UnrealEd::GetLocationGridLabel)) .OnGetMenuContent(this, &STransformViewportToolBar::FillLocationGridSnapMenu) .ToggleButtonToolTip(Command->GetDescription()) .MenuButtonToolTip(LOCTEXT("LocationGridSnap_ToolTip", "Set the Position Grid Snap value")) .Icon(Command->GetIcon()) .MinDesiredButtonWidth(24.0f) .ParentToolBar(SharedThis(this)), PositionSnapName, false, HAlign_Fill, // explictly specify what this widget should look like as a menu item FNewMenuDelegate::CreateLambda( [this, Command](FMenuBuilder& InMenuBuilder) { FUIAction Action; Action.ExecuteAction = FExecuteAction::CreateLambda( [this]() { constexpr ECheckBoxState UnusedCheckedState = ECheckBoxState::Unchecked; this->HandleToggleLocationGridSnap(UnusedCheckedState); } ); Action.GetActionCheckState = FGetActionCheckState::CreateRaw(this, &STransformViewportToolBar::IsLocationGridSnapChecked); const FName UnusedExtensionHook = NAME_None; InMenuBuilder.AddMenuEntry( Command->GetLabel(), Command->GetDescription(), Command->GetIcon(), Action, UnusedExtensionHook, EUserInterfaceActionType::ToggleButton ); InMenuBuilder.AddWrapperSubMenu( LOCTEXT("GridSnapMenuSettings", "Grid Snap Settings"), LOCTEXT("GridSnapMenuSettings_ToolTip", "Set the Position Grid Snap value"), FOnGetContent::CreateSP(this, &STransformViewportToolBar::FillLocationGridSnapMenu), FSlateIcon(Command->GetIcon()) ); } ) )
301 Вызывает ToolbarBuilder.EndSection()
303 Вызывает ToolbarBuilder.BeginSection("RotationGridSnap")
306 Объявляет — TSharedPtr<FUICommandInfo> Command = FEditorViewportCommands::Get().RotationGridSnap;
308 Объявляет — static FName RotationSnapName = FName(TEXT("RotationSnap"));
311 Вызывает ToolbarBuilder.AddWidget( SNew(SViewportToolBarComboMenu) .IsChecked(this, &STransformViewportToolBar::IsRotationGridSnapChecked) .OnCheckStateChanged(this, &STransformViewportToolBar::HandleToggleRotationGridSnap) .Label(TAttribute<FText>::Create(&UE::UnrealEd::GetRotationGridLabel)) .OnGetMenuContent(this, &STransformViewportToolBar::FillRotationGridSnapMenu) .ToggleButtonToolTip(Command->GetDescription()) .MenuButtonToolTip(LOCTEXT("RotationGridSnap_ToolTip", "Set the Rotation Grid Snap value")) .Icon(Command->GetIcon()) .ParentToolBar(SharedThis(this)), RotationSnapName, false, HAlign_Fill, // explictly specify what this widget should look like as a menu item FNewMenuDelegate::CreateLambda( [this, Command](FMenuBuilder& InMenuBuilder) { FUIAction Action; Action.ExecuteAction = FExecuteAction::CreateLambda( [this]() { constexpr ECheckBoxState UnusedCheckedState = ECheckBoxState::Unchecked; this->HandleToggleRotationGridSnap(UnusedCheckedState); } ); Action.GetActionCheckState = FGetActionCheckState::CreateRaw(this, &STransformViewportToolBar::IsRotationGridSnapChecked); const FName UnusedExtensionHook = NAME_None; InMenuBuilder.AddMenuEntry( Command->GetLabel(), Command->GetDescription(), Command->GetIcon(), Action, UnusedExtensionHook, EUserInterfaceActionType::ToggleButton ); InMenuBuilder.AddWrapperSubMenu( LOCTEXT("RotationGridSnapMenuSettings", "Rotation Snap Settings"), LOCTEXT("RotationGridSnapMenuSettings_ToolTip", "Adjust the Grid Settings for Rotation Snap"), FOnGetContent::CreateSP(this, &STransformViewportToolBar::FillRotationGridSnapMenu), FSlateIcon(Command->GetIcon()) ); } ) )
360 Вызывает ToolbarBuilder.EndSection()
362 Вызывает ToolbarBuilder.BeginSection("Layer2DSnap")
365 Объявляет — TSharedPtr<FUICommandInfo> Command = FEditorViewportCommands::Get().Layer2DSnap;
367 Объявляет — static FName Layer2DSnapName = FName(TEXT("Layer2DSnap"));
369 Объявляет — TSharedRef<SWidget> SnapLayerPickerWidget = SNew(SViewportToolBarComboMenu) .Visibility(this, &STransformViewportToolBar::IsLayer2DSnapVisible) .IsChecked(this, &STransformViewportToolBar::IsLayer2DSnapChecked) .OnCheckStateChanged(this, &STransformViewportToolBar::HandleToggleLayer2DSnap) .Label(this, &STransformViewportToolBar::GetLayer2DLabel) .OnGetMenuContent(this, &STransformViewportToolBar::FillLayer2DSnapMenu) .ToggleButtonToolTip(Command->GetDescription()) .MenuButtonToolTip(LOCTEXT("Layer2DSnap_ToolTip", "Set the 2d layer snap value")) .Icon(Command->GetIcon()) .ParentToolBar(SharedThis(this)) .MinDesiredButtonWidth(88.0f);
382 Вызывает ToolbarBuilder.AddWidget( SnapLayerPickerWidget, Layer2DSnapName, false, HAlign_Fill, // explictly specify what this widget should look like as a menu item FNewMenuDelegate::CreateLambda( [this, Command]( FMenuBuilder& InMenuBuilder ) { if (IsLayer2DSnapVisible() == EVisibility::Visible) { FUIAction Action; Action.ExecuteAction = FExecuteAction::CreateLambda( [this]() { constexpr ECheckBoxState UnusedCheckedState = ECheckBoxState::Unchecked; this->HandleToggleLayer2DSnap(UnusedCheckedState); } ); Action.GetActionCheckState = FGetActionCheckState::CreateRaw(this, &STransformViewportToolBar::IsLayer2DSnapChecked); const FName UnusedExtensionHook = NAME_None; InMenuBuilder.AddMenuEntry( Command->GetLabel(), Command->GetDescription(), Command->GetIcon(), Action, UnusedExtensionHook, EUserInterfaceActionType::ToggleButton ); InMenuBuilder.AddWrapperSubMenu( LOCTEXT("Layer2DSnapMenuSettings", "Layer 2D Snap Settings"), LOCTEXT("Layer2DSnapMenuSettings_ToolTip", "Adjust the Grid Settings for Layer 2D Snap"), FOnGetContent::CreateSP(this, &STransformViewportToolBar::FillLayer2DSnapMenu), FSlateIcon(Command->GetIcon()) ); } } ))
424 Вызывает ToolbarBuilder.EndSection()
426 Вызывает ToolbarBuilder.BeginSection("ScaleGridSnap")
429 Объявляет — TSharedPtr<FUICommandInfo> Command = FEditorViewportCommands::Get().ScaleGridSnap;
431 Объявляет — static FName ScaleSnapName = FName(TEXT("ScaleSnap"));
434 Вызывает ToolbarBuilder.AddWidget( SNew(SViewportToolBarComboMenu) .Cursor(EMouseCursor::Default) .IsChecked(this, &STransformViewportToolBar::IsScaleGridSnapChecked) .OnCheckStateChanged(this, &STransformViewportToolBar::HandleToggleScaleGridSnap) .Label(TAttribute<FText>::Create(&UE::UnrealEd::GetScaleGridLabel)) .OnGetMenuContent(this, &STransformViewportToolBar::FillScaleGridSnapMenu) .ToggleButtonToolTip(Command->GetDescription()) .MenuButtonToolTip(LOCTEXT("ScaleGridSnap_ToolTip", "Set scaling options")) .Icon(Command->GetIcon()) .MinDesiredButtonWidth(24.0f) .ParentToolBar(SharedThis(this)), ScaleSnapName, false, HAlign_Fill, // explictly specify what this widget should look like as a menu item FNewMenuDelegate::CreateLambda( [this, Command](FMenuBuilder& InMenuBuilder) { FUIAction Action; Action.ExecuteAction = FExecuteAction::CreateLambda( [this]() { constexpr ECheckBoxState UnusedCheckedState = ECheckBoxState::Unchecked; this->HandleToggleScaleGridSnap(UnusedCheckedState); } ); Action.GetActionCheckState = FGetActionCheckState::CreateRaw(this, &STransformViewportToolBar::IsScaleGridSnapChecked); const FName UnusedExtensionHook = NAME_None; InMenuBuilder.AddMenuEntry( Command->GetLabel(), Command->GetDescription(), Command->GetIcon(), Action, UnusedExtensionHook, EUserInterfaceActionType::ToggleButton ); InMenuBuilder.AddWrapperSubMenu( LOCTEXT("ScaleGridSnapMenuSettings", "Scale Snap Settings"), LOCTEXT("ScaleGridSnapMenuSettings_ToolTip", "Adjust the Grid Settings for Scale Snap"), FOnGetContent::CreateSP(this, &STransformViewportToolBar::FillScaleGridSnapMenu), FSlateIcon(Command->GetIcon()) ); } ) )
485 Вызывает ToolbarBuilder.EndSection()
487 Вызывает ToolbarBuilder.BeginSection("CameraSpeed")
489 Объявляет — static FName CameraSpeedName = FName(TEXT("CameraSpeed"));
492 Вызывает ToolbarBuilder.AddWidget( SNew(SEditorViewportToolbarMenu) .ParentToolBar(SharedThis(this)) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("CameraSpeedButton"))) .ToolTipText(UE::UnrealEd::GetCameraSpeedTooltip()) .LabelIcon(FAppStyle::Get().GetBrush("EditorViewport.CamSpeedSetting")) .Label(this, &STransformViewportToolBar::GetCameraSpeedLabel) // Anchor to the right, otherwise the slider in this menu will jitter when the label width changes .MenuPlacement(MenuPlacement_BelowRightAnchor) .OnGetMenuContent(this, &STransformViewportToolBar::FillCameraSpeedMenu), CameraSpeedName, false, HAlign_Fill, // explictly specify what this widget should look like as a menu item FNewMenuDelegate::CreateLambda( [this]( FMenuBuilder& InMenuBuilder ) { InMenuBuilder.AddWrapperSubMenu( LOCTEXT("CameraSpeedMenuSettings", "Camera Speed Settings"), LOCTEXT("CameraSpeedMenuSettings_ToolTip", "Adjust the camera navigation speed"), FOnGetContent::CreateSP(this, &STransformViewportToolBar::FillCameraSpeedMenu), FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.CamSpeedSetting") ); } ))
520 Вызывает ToolbarBuilder.EndSection()
522 Возвращает ToolbarBuilder.MakeWidget()
```

<a id="sym-1132738"></a>

## STransformViewportToolBar::MakeTransformToolBar::__anond17bcc370402

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 200 · function

```
STransformViewportToolBar::MakeTransformToolBar::__anond17bcc370402
```

Лямбда AST · строки 200–207

```
199 Захват лямбды — []
201 Если (UEditorInteractiveGizmoManager::UsesNewTRSGizmos())
203   Возвращает LOCTEXT( "CycleTransformGizmoCoordSystemWithParent_ToolTip", "Cycles the transform gizmo coordinate systems between world, local, parent and explicit space")
206 Возвращает FEditorViewportCommands::Get().CycleTransformGizmoCoordSystem->GetDescription()
```

<a id="sym-1132739"></a>

## STransformViewportToolBar::MakeTransformToolBar::__anond17bcc370502

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 218 · function

```
STransformViewportToolBar::MakeTransformToolBar::__anond17bcc370502( FMenuBuilder& InMenuBuilder )
```

Лямбда AST · строки 218–221

```
217 Захват лямбды — []
219 Вызывает InMenuBuilder.AddMenuEntry(FEditorViewportCommands::Get().RelativeCoordinateSystem_World)
220 Вызывает InMenuBuilder.AddMenuEntry(FEditorViewportCommands::Get().RelativeCoordinateSystem_Local)
```

<a id="sym-1132740"></a>

## STransformViewportToolBar::MakeTransformToolBar::__anond17bcc370602

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 233 · function

```
STransformViewportToolBar::MakeTransformToolBar::__anond17bcc370602( FMenuBuilder& InMenuBuilder )
```

Лямбда AST · строки 233–240

```
232 Захват лямбды — [this]
234 Вызывает InMenuBuilder.AddWrapperSubMenu( LOCTEXT("SnapToSurfaceMenuSettings", "Surface Snap Settings"), LOCTEXT("SnapToSurfaceMenuSettings_Tooltip", "Snap To Surface Settings"), FOnGetContent::CreateSP(this, &STransformViewportToolBar::GenerateSurfaceSnappingMenu), FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.ToggleSurfaceSnapping") )
```

<a id="sym-1132741"></a>

## STransformViewportToolBar::MakeTransformToolBar::__anond17bcc370702

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 269 · function

```
STransformViewportToolBar::MakeTransformToolBar::__anond17bcc370702(FMenuBuilder& InMenuBuilder)
```

Лямбда AST · строки 269–297

```
268 Захват лямбды — [this, Command]
270 Объявляет — FUIAction Action;
271 Записывает в Action.ExecuteAction значение FExecuteAction::CreateLambda( [this]() { constexpr ECheckBoxState UnusedCheckedState = ECheckBoxState::Unchecked; this->HandleToggleLocationGridSnap(UnusedCheckedState); } )
278 Записывает в Action.GetActionCheckState значение FGetActionCheckState::CreateRaw(this, &STransformViewportToolBar::IsLocationGridSnapChecked)
281 Объявляет — const FName UnusedExtensionHook = NAME_None;
282 Вызывает InMenuBuilder.AddMenuEntry( Command->GetLabel(), Command->GetDescription(), Command->GetIcon(), Action, UnusedExtensionHook, EUserInterfaceActionType::ToggleButton )
291 Вызывает InMenuBuilder.AddWrapperSubMenu( LOCTEXT("GridSnapMenuSettings", "Grid Snap Settings"), LOCTEXT("GridSnapMenuSettings_ToolTip", "Set the Position Grid Snap value"), FOnGetContent::CreateSP(this, &STransformViewportToolBar::FillLocationGridSnapMenu), FSlateIcon(Command->GetIcon()) )
```

<a id="sym-1132742"></a>

## STransformViewportToolBar::MakeTransformToolBar::__anond17bcc370702::__anond17bcc370802

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 273 · function

```
STransformViewportToolBar::MakeTransformToolBar::__anond17bcc370702::__anond17bcc370802()
```

Лямбда AST · строки 273–276

```
272 Захват лямбды — [this]
274 Объявляет — constexpr ECheckBoxState UnusedCheckedState = ECheckBoxState::Unchecked;
275 Вызывает this->HandleToggleLocationGridSnap(UnusedCheckedState)
```

<a id="sym-1132743"></a>

## STransformViewportToolBar::MakeTransformToolBar::__anond17bcc370902

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 328 · function

```
STransformViewportToolBar::MakeTransformToolBar::__anond17bcc370902(FMenuBuilder& InMenuBuilder)
```

Лямбда AST · строки 328–356

```
327 Захват лямбды — [this, Command]
329 Объявляет — FUIAction Action;
330 Записывает в Action.ExecuteAction значение FExecuteAction::CreateLambda( [this]() { constexpr ECheckBoxState UnusedCheckedState = ECheckBoxState::Unchecked; this->HandleToggleRotationGridSnap(UnusedCheckedState); } )
337 Записывает в Action.GetActionCheckState значение FGetActionCheckState::CreateRaw(this, &STransformViewportToolBar::IsRotationGridSnapChecked)
340 Объявляет — const FName UnusedExtensionHook = NAME_None;
341 Вызывает InMenuBuilder.AddMenuEntry( Command->GetLabel(), Command->GetDescription(), Command->GetIcon(), Action, UnusedExtensionHook, EUserInterfaceActionType::ToggleButton )
350 Вызывает InMenuBuilder.AddWrapperSubMenu( LOCTEXT("RotationGridSnapMenuSettings", "Rotation Snap Settings"), LOCTEXT("RotationGridSnapMenuSettings_ToolTip", "Adjust the Grid Settings for Rotation Snap"), FOnGetContent::CreateSP(this, &STransformViewportToolBar::FillRotationGridSnapMenu), FSlateIcon(Command->GetIcon()) )
```

<a id="sym-1132744"></a>

## STransformViewportToolBar::MakeTransformToolBar::__anond17bcc370902::__anond17bcc370a02

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 332 · function

```
STransformViewportToolBar::MakeTransformToolBar::__anond17bcc370902::__anond17bcc370a02()
```

Лямбда AST · строки 332–335

```
331 Захват лямбды — [this]
333 Объявляет — constexpr ECheckBoxState UnusedCheckedState = ECheckBoxState::Unchecked;
334 Вызывает this->HandleToggleRotationGridSnap(UnusedCheckedState)
```

<a id="sym-1132745"></a>

## STransformViewportToolBar::MakeTransformToolBar::__anond17bcc370b02

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 390 · function

```
STransformViewportToolBar::MakeTransformToolBar::__anond17bcc370b02( FMenuBuilder& InMenuBuilder )
```

Лямбда AST · строки 390–421

```
389 Захват лямбды — [this, Command]
391 Если (IsLayer2DSnapVisible() == EVisibility::Visible)
393   Объявляет — FUIAction Action;
394   Записывает в Action.ExecuteAction значение FExecuteAction::CreateLambda( [this]() { constexpr ECheckBoxState UnusedCheckedState = ECheckBoxState::Unchecked; this->HandleToggleLayer2DSnap(UnusedCheckedState); } )
401   Записывает в Action.GetActionCheckState значение FGetActionCheckState::CreateRaw(this, &STransformViewportToolBar::IsLayer2DSnapChecked)
404   Объявляет — const FName UnusedExtensionHook = NAME_None;
405   Вызывает InMenuBuilder.AddMenuEntry( Command->GetLabel(), Command->GetDescription(), Command->GetIcon(), Action, UnusedExtensionHook, EUserInterfaceActionType::ToggleButton )
414   Вызывает InMenuBuilder.AddWrapperSubMenu( LOCTEXT("Layer2DSnapMenuSettings", "Layer 2D Snap Settings"), LOCTEXT("Layer2DSnapMenuSettings_ToolTip", "Adjust the Grid Settings for Layer 2D Snap"), FOnGetContent::CreateSP(this, &STransformViewportToolBar::FillLayer2DSnapMenu), FSlateIcon(Command->GetIcon()) )
```

<a id="sym-1132746"></a>

## STransformViewportToolBar::MakeTransformToolBar::__anond17bcc370b02::__anond17bcc370c02

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 396 · function

```
STransformViewportToolBar::MakeTransformToolBar::__anond17bcc370b02::__anond17bcc370c02()
```

Лямбда AST · строки 396–399

```
395 Захват лямбды — [this]
397 Объявляет — constexpr ECheckBoxState UnusedCheckedState = ECheckBoxState::Unchecked;
398 Вызывает this->HandleToggleLayer2DSnap(UnusedCheckedState)
```

<a id="sym-1132747"></a>

## STransformViewportToolBar::MakeTransformToolBar::__anond17bcc370d02

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 453 · function

```
STransformViewportToolBar::MakeTransformToolBar::__anond17bcc370d02(FMenuBuilder& InMenuBuilder)
```

Лямбда AST · строки 453–481

```
452 Захват лямбды — [this, Command]
454 Объявляет — FUIAction Action;
455 Записывает в Action.ExecuteAction значение FExecuteAction::CreateLambda( [this]() { constexpr ECheckBoxState UnusedCheckedState = ECheckBoxState::Unchecked; this->HandleToggleScaleGridSnap(UnusedCheckedState); } )
462 Записывает в Action.GetActionCheckState значение FGetActionCheckState::CreateRaw(this, &STransformViewportToolBar::IsScaleGridSnapChecked)
465 Объявляет — const FName UnusedExtensionHook = NAME_None;
466 Вызывает InMenuBuilder.AddMenuEntry( Command->GetLabel(), Command->GetDescription(), Command->GetIcon(), Action, UnusedExtensionHook, EUserInterfaceActionType::ToggleButton )
475 Вызывает InMenuBuilder.AddWrapperSubMenu( LOCTEXT("ScaleGridSnapMenuSettings", "Scale Snap Settings"), LOCTEXT("ScaleGridSnapMenuSettings_ToolTip", "Adjust the Grid Settings for Scale Snap"), FOnGetContent::CreateSP(this, &STransformViewportToolBar::FillScaleGridSnapMenu), FSlateIcon(Command->GetIcon()) )
```

<a id="sym-1132748"></a>

## STransformViewportToolBar::MakeTransformToolBar::__anond17bcc370d02::__anond17bcc370e02

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 457 · function

```
STransformViewportToolBar::MakeTransformToolBar::__anond17bcc370d02::__anond17bcc370e02()
```

Лямбда AST · строки 457–460

```
456 Захват лямбды — [this]
458 Объявляет — constexpr ECheckBoxState UnusedCheckedState = ECheckBoxState::Unchecked;
459 Вызывает this->HandleToggleScaleGridSnap(UnusedCheckedState)
```

<a id="sym-1132749"></a>

## STransformViewportToolBar::MakeTransformToolBar::__anond17bcc370f02

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 508 · function

```
STransformViewportToolBar::MakeTransformToolBar::__anond17bcc370f02( FMenuBuilder& InMenuBuilder )
```

Лямбда AST · строки 508–515

```
507 Захват лямбды — [this]
509 Вызывает InMenuBuilder.AddWrapperSubMenu( LOCTEXT("CameraSpeedMenuSettings", "Camera Speed Settings"), LOCTEXT("CameraSpeedMenuSettings_ToolTip", "Adjust the camera navigation speed"), FOnGetContent::CreateSP(this, &STransformViewportToolBar::FillCameraSpeedMenu), FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.CamSpeedSetting") )
```

<a id="sym-1132750"></a>

## STransformViewportToolBar::FillCameraSpeedMenu

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 526 · function

```
TSharedRef<SWidget> STransformViewportToolBar::FillCameraSpeedMenu()
```

AST · строки 526–574

```
528 Объявляет — TSharedRef<SWidget> ReturnWidget = SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("Menu.Background"))) [ SNew( SVerticalBox ) +SVerticalBox::Slot() .AutoHeight() .Padding( FMargin(8.0f, 2.0f, 60.0f, 2.0f) ) .HAlign( HAlign_Left ) [ SNew( STextBlock ) .Text( LOCTEXT("MouseSettingsCamSpeed", "Camera Speed") ) .Font( FAppStyle::GetFontStyle( TEXT( "MenuItem.Font" ) ) ) ] +SVerticalBox::Slot() .AutoHeight() .Padding( FMargin(8.0f, 4.0f) ) [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .FillWidth(1) .Padding( FMargin(0.0f, 2.0f) ) [ SNew( SBox ) .MinDesiredWidth(220) [ SNew(SSlider) .Value(this, &STransformViewportToolBar::GetCamSpeedSliderPosition) .OnValueChanged(this, &STransformViewportToolBar::OnSetCamSpeed) ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding( 8.0f, 2.0f, 0.0f, 2.0f) [ SNew( SBox ) .WidthOverride(40) [ SNew( STextBlock ) .Text(this, &STransformViewportToolBar::GetCameraSpeedLabel ) .Font( FAppStyle::GetFontStyle( TEXT( "MenuItem.Font" ) ) ) ] ] ] ];
573 Возвращает ReturnWidget
```

<a id="sym-1132751"></a>

## STransformViewportToolBar::OnCycleCoordinateSystem

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 576 · function

```
FReply STransformViewportToolBar::OnCycleCoordinateSystem()
```

AST · строки 576–584

```
578 Если ( Viewport.IsValid() )
580   Вызывает Viewport.Pin()->OnCycleCoordinateSystem()
583 Возвращает FReply::Handled()
```

<a id="sym-1132752"></a>

## STransformViewportToolBar::GetLocalToWorldIcon

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 586 · function

```
FSlateIcon STransformViewportToolBar::GetLocalToWorldIcon() const
```

AST · строки 586–594

```
588 Объявляет — ECoordSystem CoordSystem = ECoordSystem::COORD_Local;
589 Если (TSharedPtr<SEditorViewport> PinnedViewport = Viewport.Pin())
591   Записывает в CoordSystem значение PinnedViewport->GetViewportClient()->GetWidgetCoordSystemSpace()
593 Возвращает UE::UnrealEd::GetIconFromCoordSystem(CoordSystem)
```

<a id="sym-1132753"></a>

## STransformViewportToolBar::GetLayer2DLabel

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 596 · function

```
FText STransformViewportToolBar::GetLayer2DLabel() const
```

AST · строки 596–606

```
598 Объявляет — const ULevelEditorViewportSettings* ViewportSettings = GetDefault<ULevelEditorViewportSettings>();
599 Объявляет — const ULevelEditor2DSettings* Settings2D = GetDefault<ULevelEditor2DSettings>();
600 Если (Settings2D->SnapLayers.IsValidIndex(ViewportSettings->ActiveSnapLayerIndex))
602   Возвращает FText::FromString(Settings2D->SnapLayers[ViewportSettings->ActiveSnapLayerIndex].Name)
605 Возвращает FText()
```

<a id="sym-1132754"></a>

## STransformViewportToolBar::GetCameraSpeedLabel

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 608 · function

```
FText STransformViewportToolBar::GetCameraSpeedLabel() const
```

Возвращает результат UE::UnrealEd::GetCameraSpeedLabel с аргументами Viewport. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 608–611

```
610 Возвращает UE::UnrealEd::GetCameraSpeedLabel(Viewport)
```

<a id="sym-1132755"></a>

## STransformViewportToolBar::GetCamSpeedSliderPosition

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 613 · function

```
float STransformViewportToolBar::GetCamSpeedSliderPosition() const
```

AST · строки 613–626

```
615 Объявляет — float SliderPos = 0.f;
617 Если (TSharedPtr<SEditorViewport> ViewportPin = Viewport.Pin())
619   Если (TSharedPtr<FEditorViewportClient> Client = ViewportPin->GetViewportClient())
621     Записывает в SliderPos значение Client->GetCameraSpeedSettings().GetRelativeUISpeed()
625 Возвращает SliderPos
```

<a id="sym-1132756"></a>

## STransformViewportToolBar::OnSetCamSpeed

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 629 · function

```
void STransformViewportToolBar::OnSetCamSpeed(float NewValue)
```

AST · строки 629–641

```
631 Если (TSharedPtr<SEditorViewport> ViewportPin = Viewport.Pin())
633   Если (TSharedPtr<FEditorViewportClient> Client = ViewportPin->GetViewportClient())
635     Объявляет — FEditorViewportCameraSpeedSettings Settings = Client->GetCameraSpeedSettings();
636     Вызывает Settings.SetRelativeUISpeed(NewValue)
637     Вызывает Client->SetCameraSpeedSettings(Settings)
638     Вызывает OnCamSpeedChanged.ExecuteIfBound(Settings.GetCurrentSpeed())
```

<a id="sym-1132757"></a>

## STransformViewportToolBar::SetGridSize

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 648 · function

```
void STransformViewportToolBar::SetGridSize(int32 InIndex)
```

Передаёт управление GEditor->SetGridSize с аргументами  InIndex . Сам вызов записан как отдельная инструкция.

AST · строки 648–651

```
650 Вызывает GEditor->SetGridSize( InIndex )
```

<a id="sym-1132758"></a>

## STransformViewportToolBar::SetRotationGridSize

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 660 · function

```
void STransformViewportToolBar::SetRotationGridSize(int32 InIndex,ERotationGridMode InGridMode)
```

Передаёт управление GEditor->SetRotGridSize с аргументами  InIndex, InGridMode . Сам вызов записан как отдельная инструкция.

AST · строки 660–663

```
662 Вызывает GEditor->SetRotGridSize( InIndex, InGridMode )
```

<a id="sym-1132759"></a>

## STransformViewportToolBar::SetScaleGridSize

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 671 · function

```
void STransformViewportToolBar::SetScaleGridSize(int32 InIndex)
```

Передаёт управление GEditor->SetScaleGridSize с аргументами  InIndex . Сам вызов записан как отдельная инструкция.

AST · строки 671–674

```
673 Вызывает GEditor->SetScaleGridSize( InIndex )
```

<a id="sym-1132760"></a>

## STransformViewportToolBar::SetLayer2D

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 681 · function

```
void STransformViewportToolBar::SetLayer2D(int32 Layer2DIndex)
```

AST · строки 681–687

```
683 Объявляет — ULevelEditorViewportSettings* ViewportSettings = GetMutableDefault<ULevelEditorViewportSettings>();
684 Записывает в ViewportSettings->bEnableLayerSnap значение true
685 Записывает в ViewportSettings->ActiveSnapLayerIndex значение Layer2DIndex
686 Вызывает ViewportSettings->PostEditChange()
```

<a id="sym-1132761"></a>

## STransformViewportToolBar::IsGridSizeChecked

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 697 · function

```
bool STransformViewportToolBar::IsGridSizeChecked(int32 GridSizeIndex)
```

AST · строки 697–701

```
699 Объявляет — const ULevelEditorViewportSettings* ViewportSettings = GetDefault<ULevelEditorViewportSettings>();
700 Возвращает (ViewportSettings->CurrentPosGridSize == GridSizeIndex)
```

<a id="sym-1132762"></a>

## STransformViewportToolBar::IsRotationGridSizeChecked

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 712 · function

```
bool STransformViewportToolBar::IsRotationGridSizeChecked(int32 GridSizeIndex,ERotationGridMode GridMode)
```

AST · строки 712–716

```
714 Объявляет — const ULevelEditorViewportSettings* ViewportSettings = GetDefault<ULevelEditorViewportSettings>();
715 Возвращает (ViewportSettings->CurrentRotGridSize == GridSizeIndex) && (ViewportSettings->CurrentRotGridMode == GridMode)
```

<a id="sym-1132763"></a>

## STransformViewportToolBar::IsScaleGridSizeChecked

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 726 · function

```
bool STransformViewportToolBar::IsScaleGridSizeChecked(int32 GridSizeIndex)
```

AST · строки 726–730

```
728 Объявляет — const ULevelEditorViewportSettings* ViewportSettings = GetDefault<ULevelEditorViewportSettings>();
729 Возвращает (ViewportSettings->CurrentScalingGridSize == GridSizeIndex)
```

<a id="sym-1132764"></a>

## STransformViewportToolBar::IsLayer2DSelected

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 732 · function

```
bool STransformViewportToolBar::IsLayer2DSelected(int32 LayerIndex)
```

AST · строки 732–736

```
734 Объявляет — const ULevelEditorViewportSettings* ViewportSettings = GetDefault<ULevelEditorViewportSettings>();
735 Возвращает (ViewportSettings->ActiveSnapLayerIndex == LayerIndex)
```

<a id="sym-1132765"></a>

## STransformViewportToolBar::TogglePreserveNonUniformScale

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 738 · function

```
void STransformViewportToolBar::TogglePreserveNonUniformScale()
```

AST · строки 738–742

```
740 Объявляет — ULevelEditorViewportSettings* ViewportSettings = GetMutableDefault<ULevelEditorViewportSettings>();
741 Записывает в ViewportSettings->PreserveNonUniformScale значение !ViewportSettings->PreserveNonUniformScale
```

<a id="sym-1132766"></a>

## STransformViewportToolBar::IsPreserveNonUniformScaleChecked

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 744 · function

```
bool STransformViewportToolBar::IsPreserveNonUniformScaleChecked()
```

AST · строки 744–747

```
746 Возвращает GetDefault<ULevelEditorViewportSettings>()->PreserveNonUniformScale
```

<a id="sym-1132767"></a>

## STransformViewportToolBar::FillLocationGridSnapMenu

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 749 · function

```
TSharedRef<SWidget> STransformViewportToolBar::FillLocationGridSnapMenu()
```

AST · строки 749–775

```
751 Объявляет — const ULevelEditorViewportSettings* ViewportSettings = GetDefault<ULevelEditorViewportSettings>();
752 Объявляет — TArray<float> GridSizes = ViewportSettings->bUsePowerOf2SnapSize ? ViewportSettings->Pow2GridSizes : ViewportSettings->DecimalGridSizes;
755 Объявляет — UE::UnrealEd::FLocationGridCheckboxListExecuteActionDelegate ExecuteDelegate = UE::UnrealEd::FLocationGridCheckboxListExecuteActionDelegate::CreateLambda( [](int CurrGridSizeIndex) { STransformViewportToolBar::SetGridSize(CurrGridSizeIndex); } );
763 Объявляет — UE::UnrealEd::FLocationGridCheckboxListIsCheckedDelegate IsCheckedDelegate = UE::UnrealEd::FLocationGridCheckboxListIsCheckedDelegate::CreateLambda( [](int CurrGridSizeIndex) { return STransformViewportToolBar::IsGridSizeChecked(CurrGridSizeIndex); } );
771 Объявляет — UE::UnrealEd::FLocationGridSnapMenuOptions MenuOptions;
772 Записывает в MenuOptions.CommandList значение CommandList
774 Возвращает UE::UnrealEd::CreateLocationGridSnapMenu(MenuOptions)
```

<a id="sym-1132768"></a>

## STransformViewportToolBar::FillLocationGridSnapMenu::__anond17bcc371002

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 758 · function

```
STransformViewportToolBar::FillLocationGridSnapMenu::__anond17bcc371002(int CurrGridSizeIndex)
```

Лямбда AST · строки 758–760

```
757 Захват лямбды — []
759 Вызывает STransformViewportToolBar::SetGridSize(CurrGridSizeIndex)
```

<a id="sym-1132769"></a>

## STransformViewportToolBar::FillLocationGridSnapMenu::__anond17bcc371102

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 766 · function

```
STransformViewportToolBar::FillLocationGridSnapMenu::__anond17bcc371102(int CurrGridSizeIndex)
```

Лямбда AST · строки 766–768

```
765 Захват лямбды — []
767 Возвращает STransformViewportToolBar::IsGridSizeChecked(CurrGridSizeIndex)
```

<a id="sym-1132770"></a>

## STransformViewportToolBar::FillRotationGridSnapMenu

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 777 · function

```
TSharedRef<SWidget> STransformViewportToolBar::FillRotationGridSnapMenu()
```

AST · строки 777–789

```
779 Объявляет — UE::UnrealEd::FRotationGridCheckboxListExecuteActionDelegate ExecuteDelegate = UE::UnrealEd::FRotationGridCheckboxListExecuteActionDelegate::CreateStatic(&STransformViewportToolBar::SetRotationGridSize );
783 Объявляет — UE::UnrealEd::FRotationGridCheckboxListIsCheckedDelegate IsCheckedDelegate = UE::UnrealEd::FRotationGridCheckboxListIsCheckedDelegate::CreateStatic( &STransformViewportToolBar::IsRotationGridSizeChecked );
788 Возвращает UE::UnrealEd::CreateRotationGridSnapMenu(ExecuteDelegate, IsCheckedDelegate, CommandList)
```

<a id="sym-1132771"></a>

## STransformViewportToolBar::FillLayer2DSnapMenu

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 791 · function

```
TSharedRef<SWidget> STransformViewportToolBar::FillLayer2DSnapMenu()
```

AST · строки 791–841

```
793 Объявляет — const ULevelEditorViewportSettings* ViewportSettings = GetDefault<ULevelEditorViewportSettings>();
794 Объявляет — const ULevelEditor2DSettings* Settings2D = GetDefault<ULevelEditor2DSettings>();
795 Объявляет — int32 LayerCount = Settings2D->SnapLayers.Num();
796 Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
797 Объявляет — FMenuBuilder ShowMenuBuilder(bInShouldCloseWindowAfterMenuSelection, CommandList);
798 Цикл — for (int32 LayerIndex = 0; LayerIndex < LayerCount; ++LayerIndex)
800   Объявляет — FName LayerName(*Settings2D->SnapLayers[LayerIndex].Name);
802   Объявляет — FUIAction Action(FExecuteAction::CreateStatic(&STransformViewportToolBar::SetLayer2D, LayerIndex), FCanExecuteAction(), FIsActionChecked::CreateStatic(&STransformViewportToolBar::IsLayer2DSelected, LayerIndex));
806   Вызывает ShowMenuBuilder.AddMenuEntry(FText::FromName(LayerName), FText::GetEmpty(), FSlateIcon(), Action, NAME_None, EUserInterfaceActionType::RadioButton)
809 Операция — struct FLocalFunctions { static void ShowSettingsViewer() { if (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings")) { SettingsModule->ShowViewer("Project", "Editor", "LevelEditor2DSettings"); } } }
820 Объявляет — FUIAction ShowSettingsAction(FExecuteAction::CreateStatic(&FLocalFunctions::ShowSettingsViewer));
821 Вызывает ShowMenuBuilder.AddMenuEntry(LOCTEXT("2DSnap_EditLayer", "Edit Layers..."), FText::GetEmpty(), FSlateIcon(), ShowSettingsAction, NAME_None, EUserInterfaceActionType::Button)
824 Вызывает ShowMenuBuilder.AddMenuSeparator()
827 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
828 Вызывает ShowMenuBuilder.AddMenuEntry(LevelEditor.GetLevelEditorCommands().SnapTo2DLayer)
830 Вызывает ShowMenuBuilder.AddMenuSeparator()
831 Вызывает ShowMenuBuilder.AddMenuEntry(LevelEditor.GetLevelEditorCommands().MoveSelectionToTop2DLayer)
832 Вызывает ShowMenuBuilder.AddMenuEntry(LevelEditor.GetLevelEditorCommands().MoveSelectionUpIn2DLayers)
833 Вызывает ShowMenuBuilder.AddMenuEntry(LevelEditor.GetLevelEditorCommands().MoveSelectionDownIn2DLayers)
834 Вызывает ShowMenuBuilder.AddMenuEntry(LevelEditor.GetLevelEditorCommands().MoveSelectionToBottom2DLayer)
836 Вызывает ShowMenuBuilder.AddMenuSeparator()
837 Вызывает ShowMenuBuilder.AddMenuEntry(LevelEditor.GetLevelEditorCommands().Select2DLayerAbove)
838 Вызывает ShowMenuBuilder.AddMenuEntry(LevelEditor.GetLevelEditorCommands().Select2DLayerBelow)
840 Возвращает ShowMenuBuilder.MakeWidget()
```

<a id="sym-1132772"></a>

## STransformViewportToolBar::FillLayer2DSnapMenu::FLocalFunctions::ShowSettingsViewer

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 811 · function

```
void STransformViewportToolBar::FillLayer2DSnapMenu::FLocalFunctions::ShowSettingsViewer()
```

AST · строки 811–817

```
813 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
815   Вызывает SettingsModule->ShowViewer("Project", "Editor", "LevelEditor2DSettings")
```

<a id="sym-1132773"></a>

## STransformViewportToolBar::FillScaleGridSnapMenu

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 843 · function

```
TSharedRef<SWidget> STransformViewportToolBar::FillScaleGridSnapMenu()
```

AST · строки 843–888

```
845 Объявляет — const ULevelEditorViewportSettings* ViewportSettings = GetDefault<ULevelEditorViewportSettings>();
846 Объявляет — TArray<float> GridSizes = ViewportSettings->ScalingGridSizes;
848 Объявляет — UE::UnrealEd::FScaleGridCheckboxListExecuteActionDelegate ExecuteDelegate = UE::UnrealEd::FScaleGridCheckboxListExecuteActionDelegate::CreateLambda( [](int CurrGridScaleIndex) { STransformViewportToolBar::SetScaleGridSize(CurrGridScaleIndex); } );
856 Объявляет — UE::UnrealEd::FScaleGridCheckboxListIsCheckedDelegate IsCheckedDelegate = UE::UnrealEd::FScaleGridCheckboxListIsCheckedDelegate::CreateLambda( [](int CurrGridScaleIndex) { return STransformViewportToolBar::IsScaleGridSizeChecked(CurrGridScaleIndex); } );
864 Возвращает UE::UnrealEd::CreateScaleGridSnapMenu( ExecuteDelegate, IsCheckedDelegate, GridSizes, true, CommandList, true, FUIAction( FExecuteAction::CreateLambda( []() { ULevelEditorViewportSettings* Settings = GetMutableDefault<ULevelEditorViewportSettings>(); Settings->PreserveNonUniformScale = !Settings->PreserveNonUniformScale; } ), FCanExecuteAction(), FIsActionChecked::CreateLambda( []() { return GetDefault<ULevelEditorViewportSettings>()->PreserveNonUniformScale; } ) ) )
```

<a id="sym-1132774"></a>

## STransformViewportToolBar::FillScaleGridSnapMenu::__anond17bcc371202

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 851 · function

```
STransformViewportToolBar::FillScaleGridSnapMenu::__anond17bcc371202(int CurrGridScaleIndex)
```

Лямбда AST · строки 851–853

```
850 Захват лямбды — []
852 Вызывает STransformViewportToolBar::SetScaleGridSize(CurrGridScaleIndex)
```

<a id="sym-1132775"></a>

## STransformViewportToolBar::FillScaleGridSnapMenu::__anond17bcc371302

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 859 · function

```
STransformViewportToolBar::FillScaleGridSnapMenu::__anond17bcc371302(int CurrGridScaleIndex)
```

Лямбда AST · строки 859–861

```
858 Захват лямбды — []
860 Возвращает STransformViewportToolBar::IsScaleGridSizeChecked(CurrGridScaleIndex)
```

<a id="sym-1132776"></a>

## STransformViewportToolBar::FillScaleGridSnapMenu::__anond17bcc371402

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 874 · function

```
STransformViewportToolBar::FillScaleGridSnapMenu::__anond17bcc371402()
```

Лямбда AST · строки 874–877

```
873 Захват лямбды — []
875 Объявляет — ULevelEditorViewportSettings* Settings = GetMutableDefault<ULevelEditorViewportSettings>();
876 Записывает в Settings->PreserveNonUniformScale значение !Settings->PreserveNonUniformScale
```

<a id="sym-1132777"></a>

## STransformViewportToolBar::FillScaleGridSnapMenu::__anond17bcc371502

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 882 · function

```
STransformViewportToolBar::FillScaleGridSnapMenu::__anond17bcc371502()
```

Лямбда AST · строки 882–884

```
881 Захват лямбды — []
883 Возвращает GetDefault<ULevelEditorViewportSettings>()->PreserveNonUniformScale
```

<a id="sym-1132778"></a>

## STransformViewportToolBar::IsLocationGridSnapChecked

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 890 · function

```
ECheckBoxState STransformViewportToolBar::IsLocationGridSnapChecked() const
```

AST · строки 890–893

```
892 Возвращает GetDefault<ULevelEditorViewportSettings>()->GridEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1132779"></a>

## STransformViewportToolBar::IsRotationGridSnapChecked

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 895 · function

```
ECheckBoxState STransformViewportToolBar::IsRotationGridSnapChecked() const
```

AST · строки 895–898

```
897 Возвращает GetDefault<ULevelEditorViewportSettings>()->RotGridEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1132780"></a>

## STransformViewportToolBar::IsLayer2DSnapChecked

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 900 · function

```
ECheckBoxState STransformViewportToolBar::IsLayer2DSnapChecked() const
```

AST · строки 900–906

```
902 Объявляет — const ULevelEditorViewportSettings* ViewportSettings = GetDefault<ULevelEditorViewportSettings>();
903 Объявляет — const ULevelEditor2DSettings* Settings2D = GetDefault<ULevelEditor2DSettings>();
904 Объявляет — const bool bChecked = ViewportSettings->bEnableLayerSnap && Settings2D->SnapLayers.IsValidIndex(ViewportSettings->ActiveSnapLayerIndex);
905 Возвращает bChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1132781"></a>

## STransformViewportToolBar::IsLayer2DSnapVisible

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 908 · function

```
EVisibility STransformViewportToolBar::IsLayer2DSnapVisible() const
```

AST · строки 908–912

```
910 Объявляет — const ULevelEditor2DSettings* Settings2D = GetDefault<ULevelEditor2DSettings>();
911 Возвращает Settings2D->bEnableSnapLayers ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1132782"></a>

## STransformViewportToolBar::IsScaleGridSnapChecked

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 914 · function

```
ECheckBoxState STransformViewportToolBar::IsScaleGridSnapChecked() const
```

AST · строки 914–917

```
916 Возвращает GetDefault<ULevelEditorViewportSettings>()->SnapScaleEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1132783"></a>

## STransformViewportToolBar::HandleToggleLocationGridSnap

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 919 · function

```
void STransformViewportToolBar::HandleToggleLocationGridSnap(ECheckBoxState InState)
```

AST · строки 919–922

```
921 Вызывает GUnrealEd->Exec( GEditor->GetEditorWorldContext().World(), *FString::Printf( TEXT("MODE GRID=%d"), !GetDefault<ULevelEditorViewportSettings>()->GridEnabled ? 1 : 0 ) )
```

<a id="sym-1132784"></a>

## STransformViewportToolBar::HandleToggleRotationGridSnap

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 924 · function

```
void STransformViewportToolBar::HandleToggleRotationGridSnap(ECheckBoxState InState)
```

AST · строки 924–927

```
926 Вызывает GUnrealEd->Exec(GEditor->GetEditorWorldContext().World(), *FString::Printf(TEXT("MODE ROTGRID=%d"), !GetDefault<ULevelEditorViewportSettings>()->RotGridEnabled ? 1 : 0))
```

<a id="sym-1132785"></a>

## STransformViewportToolBar::HandleToggleLayer2DSnap

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 929 · function

```
void STransformViewportToolBar::HandleToggleLayer2DSnap(ECheckBoxState InState)
```

AST · строки 929–943

```
931 Объявляет — ULevelEditorViewportSettings* ViewportSettings = GetMutableDefault<ULevelEditorViewportSettings>();
932 Объявляет — const ULevelEditor2DSettings* Settings2D = GetDefault<ULevelEditor2DSettings>();
933 Если (!ViewportSettings->bEnableLayerSnap && (Settings2D->SnapLayers.Num() > 0))
935   Записывает в ViewportSettings->bEnableLayerSnap значение true
936   Записывает в ViewportSettings->ActiveSnapLayerIndex значение FMath::Clamp(ViewportSettings->ActiveSnapLayerIndex, 0, Settings2D->SnapLayers.Num() - 1)
938 Иначе
940   Записывает в ViewportSettings->bEnableLayerSnap значение false
942 Вызывает ViewportSettings->PostEditChange()
```

<a id="sym-1132786"></a>

## STransformViewportToolBar::HandleToggleScaleGridSnap

Source/Editor/UnrealEd/Private/STransformViewportToolbar.cpp, строка 945 · function

```
void STransformViewportToolBar::HandleToggleScaleGridSnap(ECheckBoxState InState)
```

AST · строки 945–948

```
947 Вызывает GUnrealEd->Exec( GEditor->GetEditorWorldContext().World(), *FString::Printf( TEXT("MODE SCALEGRID=%d"), !GetDefault<ULevelEditorViewportSettings>()->SnapScaleEnabled ? 1 : 0 ) )
```

<a id="sym-1132787"></a>

## SViewportToolBar::Construct

Source/Editor/UnrealEd/Private/SViewportToolBar.cpp, строка 17 · function

```
void SViewportToolBar::Construct(const FArguments & InArgs)
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-1132788"></a>

## SViewportToolBar::GetOpenMenu

Source/Editor/UnrealEd/Private/SViewportToolBar.cpp, строка 21 · function

```
TWeakPtr<SMenuAnchor> SViewportToolBar::GetOpenMenu() const
```

AST · строки 21–24

```
23 Возвращает OpenedMenu
```

<a id="sym-1132789"></a>

## SViewportToolBar::SetOpenMenu

Source/Editor/UnrealEd/Private/SViewportToolBar.cpp, строка 26 · function

```
void SViewportToolBar::SetOpenMenu(TSharedPtr<SMenuAnchor> & NewMenu)
```

AST · строки 26–34

```
28 Если ( OpenedMenu.IsValid() && OpenedMenu.Pin() != NewMenu )
31   Вызывает OpenedMenu.Pin()->SetIsOpen( false )
33 Записывает в OpenedMenu значение NewMenu
```

<a id="sym-1132790"></a>

## SViewportToolBar::GetCameraMenuLabelFromViewportType

Source/Editor/UnrealEd/Private/SViewportToolBar.cpp, строка 36 · function

```
FText SViewportToolBar::GetCameraMenuLabelFromViewportType(const ELevelViewportType ViewportType) const
```

Возвращает результат UE::UnrealEd::GetCameraSubmenuLabelFromViewportType с аргументами ViewportType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает UE::UnrealEd::GetCameraSubmenuLabelFromViewportType(ViewportType)
```

<a id="sym-1132791"></a>

## SViewportToolBar::GetCameraMenuLabelIconFromViewportType

Source/Editor/UnrealEd/Private/SViewportToolBar.cpp, строка 41 · function

```
const FSlateBrush * SViewportToolBar::GetCameraMenuLabelIconFromViewportType(const ELevelViewportType ViewportType) const
```

AST · строки 41–45

```
43 Объявляет — const FName Icon = UE::UnrealEd::GetCameraSubmenuIconFNameFromViewportType(ViewportType);
44 Возвращает FAppStyle::GetBrush(Icon)
```

<a id="sym-1132792"></a>

## SViewportToolBar::IsViewModeSupported

Source/Editor/UnrealEd/Private/SViewportToolBar.cpp, строка 47 · function

```
bool SViewportToolBar::IsViewModeSupported(EViewModeIndex ViewModeIndex) const
```

AST с фрагментами · строки 47–61

```
49 Выбор ветви — switch (ViewModeIndex)
51   Ветка VMI_PrimitiveDistanceAccuracy
52   Ветка VMI_MaterialTextureScaleAccuracy
53   Ветка VMI_RequiredTextureResolution
54     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS case VMI_Lit_Wireframe: PRAGMA_ENABLE_DEPRECATION_WARNINGS return false;
58   Ветка default
59     Возвращает true
```

<a id="sym-1132793"></a>

## SViewportToolBarComboMenu::Construct

Source/Editor/UnrealEd/Private/SViewportToolBarComboMenu.cpp, строка 26 · function

```
void SViewportToolBarComboMenu::Construct(const FArguments & InArgs)
```

AST · строки 26–88

```
28 Объявляет — const FButtonStyle& ButtonStyle = FAppStyle::Get().GetWidgetStyle<FButtonStyle>("EditorViewportToolBar.ComboMenu.ButtonStyle");
29 Объявляет — const FCheckBoxStyle& CheckBoxStyle = FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("EditorViewportToolBar.ToggleButton.Start");
30 Объявляет — const FTextBlockStyle& LabelStyle = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("EditorViewportToolBar.ComboMenu.LabelStyle");
32 Объявляет — const FSlateIcon& Icon = InArgs._Icon.Get();
33 Записывает в ParentToolBar значение InArgs._ParentToolBar
36 Объявляет — TSharedRef<SCheckBox> ToggleControl = SNew(SCheckBox) .Style(&CheckBoxStyle) .ToolTipText(InArgs._ToggleButtonToolTip) .OnCheckStateChanged(InArgs._OnCheckStateChanged) .IsChecked(InArgs._IsChecked) [ SNew(SImage) .Image(Icon.GetIcon()) .ColorAndOpacity(FSlateColor::UseForeground()) ];
49 Записывает в MenuAnchor значение SNew(SMenuAnchor) .Placement( MenuPlacement_BelowAnchor ) .OnGetMenuContent( InArgs._OnGetMenuContent )
53 Вызывает MenuAnchor->SetContent( SNew(SBox) .MinDesiredWidth(InArgs._MinDesiredButtonWidth > 0.0f ? InArgs._MinDesiredButtonWidth : FOptionalSize()) [ SNew(SEditorViewportToolBarMenuButton, MenuAnchor.ToSharedRef()) .ButtonStyle(&ButtonStyle) .ToolTipText(this, &SViewportToolBarComboMenu::GetFilteredToolTipText, InArgs._MenuButtonToolTip) .OnClicked(this, &SViewportToolBarComboMenu::OnMenuClicked) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .TextStyle(&LabelStyle) .Text(InArgs._Label) ] ] )
73 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ ToggleControl ] +SHorizontalBox::Slot() .AutoWidth() [ MenuAnchor.ToSharedRef() ] ]
```

<a id="sym-1132794"></a>

## SViewportToolBarComboMenu::GetFilteredToolTipText

Source/Editor/UnrealEd/Private/SViewportToolBarComboMenu.cpp, строка 90 · function

```
FText SViewportToolBarComboMenu::GetFilteredToolTipText(TAttribute<FText> ToolTipText) const
```

AST · строки 90–101

```
94 Объявляет — TWeakPtr<SMenuAnchor> OpenedMenu = ParentToolBar.Pin()->GetOpenMenu();
95 Если (OpenedMenu.IsValid() && OpenedMenu.Pin()->IsOpen())
97   Возвращает FText::GetEmpty()
100 Возвращает ToolTipText.Get()
```

<a id="sym-1132795"></a>

## SViewportToolBarComboMenu::OnMenuClicked

Source/Editor/UnrealEd/Private/SViewportToolBarComboMenu.cpp, строка 103 · function

```
FReply SViewportToolBarComboMenu::OnMenuClicked()
```

AST · строки 103–109

```
106 Вызывает MenuAnchor->SetIsOpen( !MenuAnchor->IsOpen() )
107 Вызывает ParentToolBar.Pin()->SetOpenMenu( MenuAnchor )
108 Возвращает FReply::Handled()
```

<a id="sym-1132796"></a>

## SViewportToolBarComboMenu::OnMouseEnter

Source/Editor/UnrealEd/Private/SViewportToolBarComboMenu.cpp, строка 111 · function

```
void SViewportToolBarComboMenu::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 111–121

```
114 Объявляет — TWeakPtr<SMenuAnchor> OpenedMenu = ParentToolBar.Pin()->GetOpenMenu();
115 Если ( OpenedMenu.IsValid() && OpenedMenu.Pin()->IsOpen() && OpenedMenu.Pin() != MenuAnchor )
118   Вызывает ParentToolBar.Pin()->SetOpenMenu( MenuAnchor )
119   Вызывает MenuAnchor->SetIsOpen( true )
```

<a id="sym-1132797"></a>

## SViewportToolBarIconMenu::Construct

Source/Editor/UnrealEd/Private/SViewportToolBarIconMenu.cpp, строка 27 · function

```
void SViewportToolBarIconMenu::Construct(const FArguments & InArgs)
```

AST · строки 27–88

```
29 Записывает в ParentToolBar значение InArgs._ParentToolBar
31 Объявляет — const FToolBarStyle& ViewportToolbarStyle = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>(InArgs._Style.Get());
33 Объявляет — const FSlateIcon& Icon = InArgs._Icon.Get();
35 Операция — SAssignNew( MenuAnchor, SMenuAnchor ) .Placement( MenuPlacement_BelowAnchor ) .OnGetMenuContent( InArgs._OnGetMenuContent ) [ SNew(SButton) .ButtonStyle(&ViewportToolbarStyle.ButtonStyle) .ContentPadding( FMargin( 5.0f, 0.0f ) ) .OnClicked(this, &SViewportToolBarIconMenu::OnMenuClicked) [ SNew(SHorizontalBox) // Icon +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(16.0f) .HeightOverride(16.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(Icon.GetIcon()) ] ] // Spacer +SHorizontalBox::Slot() .AutoWidth() .Padding( FMargin( 4.0f, 0.0f ) ) // Menu dropdown +SHorizontalBox::Slot() .AutoWidth() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .VAlign(VAlign_Top) [ SNew(STextBlock) .TextStyle(&ViewportToolbarStyle.LabelStyle) .Text(InArgs._Label) ] ] ] ]
84 Операция — ChildSlot [ MenuAnchor.ToSharedRef() ]
```

<a id="sym-1132798"></a>

## SViewportToolBarIconMenu::OnMenuClicked

Source/Editor/UnrealEd/Private/SViewportToolBarIconMenu.cpp, строка 90 · function

```
FReply SViewportToolBarIconMenu::OnMenuClicked()
```

AST · строки 90–96

```
93 Вызывает MenuAnchor->SetIsOpen( !MenuAnchor->IsOpen() )
94 Вызывает ParentToolBar.Pin()->SetOpenMenu( MenuAnchor )
95 Возвращает FReply::Handled()
```

<a id="sym-1132799"></a>

## SViewportToolBarIconMenu::OnMouseEnter

Source/Editor/UnrealEd/Private/SViewportToolBarIconMenu.cpp, строка 98 · function

```
void SViewportToolBarIconMenu::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 98–108

```
101 Объявляет — TWeakPtr<SMenuAnchor> OpenedMenu = ParentToolBar.Pin()->GetOpenMenu();
102 Если ( OpenedMenu.IsValid() && OpenedMenu.Pin()->IsOpen() && OpenedMenu.Pin() != MenuAnchor )
105   Вызывает ParentToolBar.Pin()->SetOpenMenu( MenuAnchor )
106   Вызывает MenuAnchor->SetIsOpen( true )
```

<a id="sym-1132800"></a>

## SWorldPartitionViewportWidget::Construct

Source/Editor/UnrealEd/Private/SWorldPartitionViewportWidget.cpp, строка 20 · function

```
void SWorldPartitionViewportWidget::Construct(const FArguments & InArgs)
```

AST · строки 20–69

```
22 Записывает в bClickable значение InArgs._Clickable
24 Операция — ChildSlot.Padding(2, 2, 2, 2) [ SNew(SButton) .ButtonStyle(bClickable? &FCoreStyle::Get().GetWidgetStyle<FButtonStyle>("HoverHintOnly") : &FCoreStyle::Get().GetWidgetStyle<FButtonStyle>("NoBorder")) .Cursor(EMouseCursor::Default) .IsEnabled_Lambda([this]() { return bClickable; }) .OnClicked_Lambda([this]() { FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor")); TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager(); LevelEditorModule.GetLevelEditorTabManager()->TryInvokeTab(InvokeTab); return FReply::Handled(); }) .ToolTipText_Lambda([this]() { return Tooltip; }) .ContentPadding(0.f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(2, 1, 0, 1)) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.WarningWithColor")) .DesiredSizeOverride(FVector2D(16, 16)) ] + SHorizontalBox::Slot() .Padding(FMargin(6, 1, 2, 1)) .VAlign(VAlign_Center) .HAlign(HAlign_Left) .FillWidth(1) [ SNew(STextBlock) .Text_Lambda([this]() { return Message; }) .ColorAndOpacity(FAppStyle::Get().GetSlateColor("Colors.Warning")) ] ] ] ]
68 Записывает в WorldPartitionEditorModule значение FModuleManager::GetModulePtr<IWorldPartitionEditorModule>("WorldPartitionEditor")
```

<a id="sym-1132801"></a>

## SWorldPartitionViewportWidget::Construct::__anon85cccdae0102

Source/Editor/UnrealEd/Private/SWorldPartitionViewportWidget.cpp, строка 29 · function

```
SWorldPartitionViewportWidget::Construct::__anon85cccdae0102()
```

Лямбда AST · строки 29–29

```
29 Захват лямбды — [this]
29 Возвращает bClickable
```

<a id="sym-1132802"></a>

## SWorldPartitionViewportWidget::Construct::__anon85cccdae0202

Source/Editor/UnrealEd/Private/SWorldPartitionViewportWidget.cpp, строка 31 · function

```
SWorldPartitionViewportWidget::Construct::__anon85cccdae0202()
```

Лямбда AST · строки 31–36

```
30 Захват лямбды — [this]
32 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
33 Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
34 Вызывает LevelEditorModule.GetLevelEditorTabManager()->TryInvokeTab(InvokeTab)
35 Возвращает FReply::Handled()
```

<a id="sym-1132803"></a>

## SWorldPartitionViewportWidget::Construct::__anon85cccdae0302

Source/Editor/UnrealEd/Private/SWorldPartitionViewportWidget.cpp, строка 37 · function

```
SWorldPartitionViewportWidget::Construct::__anon85cccdae0302()
```

Лямбда AST · строки 37–37

```
37 Захват лямбды — [this]
37 Возвращает Tooltip
```

<a id="sym-1132804"></a>

## SWorldPartitionViewportWidget::Construct::__anon85cccdae0402

Source/Editor/UnrealEd/Private/SWorldPartitionViewportWidget.cpp, строка 61 · function

```
SWorldPartitionViewportWidget::Construct::__anon85cccdae0402()
```

Лямбда AST · строки 61–61

```
61 Захват лямбды — [this]
61 Возвращает Message
```

<a id="sym-1132805"></a>

## SWorldPartitionViewportWidget::~SWorldPartitionViewportWidget

Source/Editor/UnrealEd/Private/SWorldPartitionViewportWidget.cpp, строка 71 · function

```
SWorldPartitionViewportWidget::~SWorldPartitionViewportWidget()
```

AST · строки 71–72

```
72 Пустое тело функции.
```

<a id="sym-1132806"></a>

## SWorldPartitionViewportWidget::GetVisibility

Source/Editor/UnrealEd/Private/SWorldPartitionViewportWidget.cpp, строка 74 · function

```
EVisibility SWorldPartitionViewportWidget::GetVisibility(UWorld * InWorld)
```

AST · строки 74–103

```
76 Если (InWorld && InWorld->IsPartitionedWorld())
78   Объявляет — UWorldPartition* WorldPartition = InWorld->GetWorldPartition();
79   Если (WorldPartition->IsStreamingEnabled())
81     Если (!WorldPartition->HasLoadedUserCreatedRegions() && WorldPartitionEditorModule->GetEnableLoadingInEditor())
83       Записывает в Message значение LOCTEXT("NoLoadedRegionsText","No Loaded Region(s)")
84       Записывает в Tooltip значение LOCTEXT("NoLoadedRegionsToolTip", "To load a region, drag select an area in the World Partition map and choose 'Load Region From Selection' from the context menu.")
85       Записывает в InvokeTab значение TEXT("WorldBrowserPartitionEditor")
86       Возвращает EVisibility::Visible
89   Иначе
91     Объявляет — const AWorldSettings* WorldSettings = InWorld->GetWorldSettings();
92     Если ((WorldSettings != nullptr && !WorldSettings->bHideEnableStreamingWarning) && WorldPartition->IsEnablingStreamingJustified())
94       Записывает в Message значение LOCTEXT("StreamingDisabledText","Streaming Disabled")
95       Записывает в Tooltip значение LOCTEXT("StreamingDisabledToolTip", "The size of your world has grown enough to justify enabling streaming.")
96       Записывает в InvokeTab значение TEXT("WorldSettingsTab")
97       Возвращает EVisibility::Visible
102 Возвращает EVisibility::Collapsed
```

<a id="sym-1132807"></a>

## FScopedTransaction::FScopedTransaction

Source/Editor/UnrealEd/Private/ScopedTransaction.cpp, строка 8 · function

```
FScopedTransaction::FScopedTransaction(const FText & SessionName,const bool bShouldActuallyTransact)
```

AST · строки 8–11

```
10 Вызывает Construct( TEXT(""), SessionName, NULL, bShouldActuallyTransact)
```

<a id="sym-1132808"></a>

## FScopedTransaction::FScopedTransaction

Source/Editor/UnrealEd/Private/ScopedTransaction.cpp, строка 13 · function

```
FScopedTransaction::FScopedTransaction(const TCHAR * TransactionContext,const FText & SessionName,UObject * PrimaryObject,const bool bShouldActuallyTransact)
```

Передаёт управление Construct с аргументами  TransactionContext, SessionName, PrimaryObject, bShouldActuallyTransact. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает Construct( TransactionContext, SessionName, PrimaryObject, bShouldActuallyTransact)
```

<a id="sym-1132809"></a>

## FScopedTransaction::Construct

Source/Editor/UnrealEd/Private/ScopedTransaction.cpp, строка 18 · function

```
void FScopedTransaction::Construct(const TCHAR * TransactionContext,const FText & SessionName,UObject * PrimaryObject,const bool bShouldActuallyTransact)
```

AST · строки 18–29

```
20 Если ( bShouldActuallyTransact && GEditor && GEditor->CanTransact() && ensure(!GIsTransacting))
22   Записывает в Index значение GEditor->BeginTransaction( TransactionContext, SessionName, PrimaryObject )
23   Вызывает check( IsOutstanding() )
25 Иначе
27   Записывает в Index значение -1
```

<a id="sym-1132810"></a>

## FScopedTransaction::~FScopedTransaction

Source/Editor/UnrealEd/Private/ScopedTransaction.cpp, строка 31 · function

```
FScopedTransaction::~FScopedTransaction()
```

AST · строки 31–37

```
33 Если ( IsOutstanding() )
35   Вызывает GEditor->EndTransaction()
```

<a id="sym-1132811"></a>

## FScopedTransaction::Cancel

Source/Editor/UnrealEd/Private/ScopedTransaction.cpp, строка 42 · function

```
void FScopedTransaction::Cancel()
```

AST · строки 42–49

```
44 Если ( IsOutstanding() )
46   Вызывает GEditor->CancelTransaction( Index )
47   Записывает в Index значение -1
```

<a id="sym-1132812"></a>

## FScopedTransaction::IsOutstanding

Source/Editor/UnrealEd/Private/ScopedTransaction.cpp, строка 54 · function

```
bool FScopedTransaction::IsOutstanding() const
```

Результат определяет оператор >= для левого операнда Index и правого операнда 0.

AST · строки 54–57

```
56 Возвращает Index >= 0
```

<a id="sym-1132813"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/UnrealEd/Private/Selection.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSelection,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1132814"></a>

## ISelectionElementBridge::~ISelectionElementBridge

Source/Editor/UnrealEd/Private/Selection.cpp, строка 24 · prototype

```
ISelectionElementBridge::~ISelectionElementBridge()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1132815"></a>

## ISelectionElementBridge::IsValidObjectType

Source/Editor/UnrealEd/Private/Selection.cpp, строка 25 · prototype

```
bool ISelectionElementBridge::IsValidObjectType(const UObject * InObject) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1132816"></a>

## ISelectionElementBridge::GetElementHandleForObject

Source/Editor/UnrealEd/Private/Selection.cpp, строка 26 · prototype

```
FTypedElementHandle ISelectionElementBridge::GetElementHandleForObject(const UObject * InObject,const bool bAllowCreate=true) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1132817"></a>

## FObjectSelectionElementBridge::IsValidObjectType

Source/Editor/UnrealEd/Private/Selection.cpp, строка 32 · function

```
bool FObjectSelectionElementBridge::IsValidObjectType(const UObject * InObject) const
```

Возвращает результат IsValidChecked с аргументами InObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает IsValidChecked(InObject)
```

<a id="sym-1132818"></a>

## FObjectSelectionElementBridge::GetElementHandleForObject

Source/Editor/UnrealEd/Private/Selection.cpp, строка 37 · function

```
FTypedElementHandle FObjectSelectionElementBridge::GetElementHandleForObject(const UObject * InObject,const bool bAllowCreate=true) const
```

AST · строки 37–41

```
39 Вызывает check(InObject)
40 Возвращает UEngineElementsLibrary::AcquireEditorObjectElementHandle(InObject, bAllowCreate)
```

<a id="sym-1132819"></a>

## FActorSelectionElementBridge::IsValidObjectType

Source/Editor/UnrealEd/Private/Selection.cpp, строка 47 · function

```
bool FActorSelectionElementBridge::IsValidObjectType(const UObject * InObject) const
```

AST · строки 47–50

```
49 Возвращает IsValidChecked(InObject) && InObject->IsA<AActor>()
```

<a id="sym-1132820"></a>

## FActorSelectionElementBridge::GetElementHandleForObject

Source/Editor/UnrealEd/Private/Selection.cpp, строка 52 · function

```
FTypedElementHandle FActorSelectionElementBridge::GetElementHandleForObject(const UObject * InObject,const bool bAllowCreate=true) const
```

AST · строки 52–56

```
54 Вызывает check(InObject)
55 Возвращает UEngineElementsLibrary::AcquireEditorActorElementHandle(CastChecked<AActor>(InObject), bAllowCreate)
```

<a id="sym-1132821"></a>

## FComponentSelectionElementBridge::IsValidObjectType

Source/Editor/UnrealEd/Private/Selection.cpp, строка 62 · function

```
bool FComponentSelectionElementBridge::IsValidObjectType(const UObject * InObject) const
```

AST · строки 62–65

```
64 Возвращает IsValidChecked(InObject) && InObject->IsA<UActorComponent>()
```

<a id="sym-1132822"></a>

## FComponentSelectionElementBridge::GetElementHandleForObject

Source/Editor/UnrealEd/Private/Selection.cpp, строка 67 · function

```
FTypedElementHandle FComponentSelectionElementBridge::GetElementHandleForObject(const UObject * InObject,const bool bAllowCreate=true) const
```

AST · строки 67–71

```
69 Вызывает check(InObject)
70 Возвращает UEngineElementsLibrary::AcquireEditorComponentElementHandle(CastChecked<UActorComponent>(InObject), bAllowCreate)
```

<a id="sym-1132823"></a>

## USelection::CreateObjectSelection

Source/Editor/UnrealEd/Private/Selection.cpp, строка 79 · function

```
USelection * USelection::CreateObjectSelection(UObject * InOuter,FName InName,EObjectFlags InFlags)
```

AST · строки 79–84

```
81 Объявляет — USelection* Selection = NewObject<USelection>(InOuter, InName, InFlags);
82 Вызывает Selection->Initialize(MakeShared<FObjectSelectionElementBridge>())
83 Возвращает Selection
```

<a id="sym-1132824"></a>

## USelection::CreateActorSelection

Source/Editor/UnrealEd/Private/Selection.cpp, строка 86 · function

```
USelection * USelection::CreateActorSelection(UObject * InOuter,FName InName,EObjectFlags InFlags)
```

AST · строки 86–91

```
88 Объявляет — USelection* Selection = NewObject<USelection>(InOuter, InName, InFlags);
89 Вызывает Selection->Initialize(MakeShared<FActorSelectionElementBridge>())
90 Возвращает Selection
```

<a id="sym-1132825"></a>

## USelection::CreateComponentSelection

Source/Editor/UnrealEd/Private/Selection.cpp, строка 93 · function

```
USelection * USelection::CreateComponentSelection(UObject * InOuter,FName InName,EObjectFlags InFlags)
```

AST · строки 93–98

```
95 Объявляет — USelection* Selection = NewObject<USelection>(InOuter, InName, InFlags);
96 Вызывает Selection->Initialize(MakeShared<FComponentSelectionElementBridge>())
97 Возвращает Selection
```

<a id="sym-1132826"></a>

## USelection::Initialize

Source/Editor/UnrealEd/Private/Selection.cpp, строка 100 · function

```
void USelection::Initialize(TSharedRef<ISelectionElementBridge> && InSelectionElementBridge)
```

AST · строки 100–103

```
102 Записывает в SelectionElementBridge значение MoveTemp(InSelectionElementBridge)
```

<a id="sym-1132827"></a>

## USelection::SetElementSelectionSet

Source/Editor/UnrealEd/Private/Selection.cpp, строка 105 · function

```
void USelection::SetElementSelectionSet(UTypedElementSelectionSet * InElementSelectionSet)
```

AST · строки 105–121

```
107 Если (ElementSelectionSet)
109   Вызывает ElementSelectionSet->Legacy_GetElementListSync().OnSyncEvent().RemoveAll(this)
112 Объявляет — UTypedElementSelectionSet* OldElementSelectionSet = ElementSelectionSet;
113 Записывает в ElementSelectionSet значение InElementSelectionSet
115 Если (ElementSelectionSet)
117   Вызывает ElementSelectionSet->Legacy_GetElementListSync().OnSyncEvent().AddUObject(this, &USelection::OnElementListSyncEvent)
120 Вызывает USelection::SelectionElementSelectionPtrChanged.Broadcast(this, OldElementSelectionSet, ElementSelectionSet)
```

<a id="sym-1132828"></a>

## USelection::GetElementSelectionSet

Source/Editor/UnrealEd/Private/Selection.cpp, строка 123 · function

```
UTypedElementSelectionSet * USelection::GetElementSelectionSet() const
```

AST · строки 123–126

```
125 Возвращает ElementSelectionSet
```

<a id="sym-1132829"></a>

## USelection::Num

Source/Editor/UnrealEd/Private/Selection.cpp, строка 128 · function

```
int32 USelection::Num() const
```

AST · строки 128–133

```
130 Возвращает ElementSelectionSet ? ElementSelectionSet->GetElementList()->Num() : 0
```

<a id="sym-1132830"></a>

## USelection::GetSelectedObject

Source/Editor/UnrealEd/Private/Selection.cpp, строка 135 · function

```
UObject * USelection::GetSelectedObject(const int32 InIndex) const
```

AST · строки 135–148

```
137 Если (ElementSelectionSet)
139   Объявляет — FTypedElementListConstRef ElementList = ElementSelectionSet->GetElementList();
140   Если (ElementList->IsValidIndex(InIndex))
142     Объявляет — const FTypedElementHandle ElementHandle = ElementList->GetElementHandleAt(InIndex);
143     Возвращает GetObjectForElementHandle(ElementHandle)
147 Возвращает nullptr
```

<a id="sym-1132831"></a>

## USelection::BeginBatchSelectOperation

Source/Editor/UnrealEd/Private/Selection.cpp, строка 150 · function

```
void USelection::BeginBatchSelectOperation()
```

AST · строки 150–156

```
152 Если (ElementSelectionSet)
154   Вызывает ElementSelectionSet->Legacy_GetElementListSync().BeginBatchOperation()
```

<a id="sym-1132832"></a>

## USelection::EndBatchSelectOperation

Source/Editor/UnrealEd/Private/Selection.cpp, строка 158 · function

```
void USelection::EndBatchSelectOperation(bool bNotify)
```

AST · строки 158–164

```
160 Если (ElementSelectionSet)
162   Вызывает ElementSelectionSet->Legacy_GetElementListSync().EndBatchOperation(bNotify)
```

<a id="sym-1132833"></a>

## USelection::IsBatchSelecting

Source/Editor/UnrealEd/Private/Selection.cpp, строка 166 · function

```
bool USelection::IsBatchSelecting() const
```

AST · строки 166–169

```
168 Возвращает ElementSelectionSet && ElementSelectionSet->Legacy_GetElementListSync().IsRunningBatchOperation()
```

<a id="sym-1132834"></a>

## USelection::IsValidObjectToSelect

Source/Editor/UnrealEd/Private/Selection.cpp, строка 171 · function

```
bool USelection::IsValidObjectToSelect(const UObject * InObject) const
```

AST · строки 171–190

```
173 Объявляет — bool bIsValid = SelectionElementBridge->IsValidObjectType(InObject);
175 Если (bIsValid && ElementSelectionSet)
177   Объявляет — TTypedElement<ITypedElementObjectInterface> ObjectElement = ElementSelectionSet->GetElementList()->GetElement<ITypedElementObjectInterface>(SelectionElementBridge->GetElementHandleForObject(InObject));
178   Если (ObjectElement)
180     Обновляет bIsValid операцией &= с ObjectElement.GetObject() == InObject
182   Иначе
185     Записывает в bIsValid значение false
189 Возвращает bIsValid
```

<a id="sym-1132835"></a>

## USelection::GetObjectForElementHandle

Source/Editor/UnrealEd/Private/Selection.cpp, строка 192 · function

```
UObject * USelection::GetObjectForElementHandle(const FTypedElementHandle & InElementHandle) const
```

AST · строки 192–212

```
194 Вызывает check(InElementHandle && ElementSelectionSet)
197 Если (InElementHandle.GetId().GetTypeId() == 0)
199   Возвращает nullptr
202 Если (TTypedElement<ITypedElementObjectInterface> ObjectElement = ElementSelectionSet->GetElementList()->GetElement<ITypedElementObjectInterface>(InElementHandle))
204   Объявляет — UObject* Object = ObjectElement.GetObject();
205   Если (Object && SelectionElementBridge->IsValidObjectType(Object))
207     Возвращает Object
211 Возвращает nullptr
```

<a id="sym-1132836"></a>

## USelection::OnElementListSyncEvent

Source/Editor/UnrealEd/Private/Selection.cpp, строка 214 · function

```
void USelection::OnElementListSyncEvent(const FTypedElementList & InElementList,FTypedElementList::FLegacySync::ESyncType InSyncType,const FTypedElementHandle & InElementHandle,bool bIsWithinBatchOperation)
```

AST · строки 214–243

```
216 Вызывает check(&InElementList == &ElementSelectionSet->GetElementList().Get())
218 Объявляет — const bool bNotify = !bIsWithinBatchOperation;
219 Если (bNotify)
221   Выбор ветви — switch (InSyncType)
224     Ветка FTypedElementList::FLegacySync::ESyncType::Added
225     Ветка FTypedElementList::FLegacySync::ESyncType::Removed
226       Если (UObject* Object = GetObjectForElementHandle(InElementHandle))
228         Вызывает USelection::SelectObjectEvent.Broadcast(Object)
230       Выходит из ближайшего цикла или switch — break;
233     Ветка FTypedElementList::FLegacySync::ESyncType::Modified
234     Ветка FTypedElementList::FLegacySync::ESyncType::Cleared
235     Ветка FTypedElementList::FLegacySync::ESyncType::BatchComplete
236       Вызывает USelection::SelectionChangedEvent.Broadcast(this)
237       Выходит из ближайшего цикла или switch — break;
239     Ветка default
240       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1132837"></a>

## USelection::Select

Source/Editor/UnrealEd/Private/Selection.cpp, строка 245 · function

```
void USelection::Select(UObject * InObject)
```

AST · строки 245–254

```
247 Вызывает check(InObject)
248 Если (IsValidObjectToSelect(InObject) && ElementSelectionSet)
250   Объявляет — FTypedElementHandle ElementHandle = SelectionElementBridge->GetElementHandleForObject(InObject);
251   Вызывает check(ElementHandle)
252   Вызывает ElementSelectionSet->SelectElement(ElementHandle, FTypedElementSelectionOptions().SetAllowHidden(true).SetAllowGroups(false).SetWarnIfLocked(false))
```

<a id="sym-1132838"></a>

## USelection::Deselect

Source/Editor/UnrealEd/Private/Selection.cpp, строка 256 · function

```
void USelection::Deselect(UObject * InObject)
```

AST · строки 256–266

```
258 Вызывает check(InObject)
259 Если (ElementSelectionSet)
261   Если (const FTypedElementHandle ElementHandle = SelectionElementBridge->GetElementHandleForObject(InObject, /*bAllowCreate*/false))
263     Вызывает ElementSelectionSet->DeselectElement(ElementHandle, FTypedElementSelectionOptions().SetAllowHidden(true).SetAllowGroups(false).SetWarnIfLocked(false))
```

<a id="sym-1132839"></a>

## USelection::Select

Source/Editor/UnrealEd/Private/Selection.cpp, строка 268 · function

```
void USelection::Select(UObject * InObject,bool bSelect)
```

AST · строки 268–278

```
270 Если (bSelect)
272   Вызывает Select(InObject)
274 Иначе
276   Вызывает Deselect(InObject)
```

<a id="sym-1132840"></a>

## USelection::ToggleSelect

Source/Editor/UnrealEd/Private/Selection.cpp, строка 280 · function

```
void USelection::ToggleSelect(UObject * InObject)
```

AST · строки 280–283

```
282 Вызывает Select(InObject, InObject && !InObject->IsSelected())
```

<a id="sym-1132841"></a>

## USelection::DeselectAll

Source/Editor/UnrealEd/Private/Selection.cpp, строка 285 · function

```
void USelection::DeselectAll(UClass * InClass)
```

AST · строки 285–315

```
287 Если (!ElementSelectionSet)
289   Завершает вызов без значения
292 Объявляет — UClass* ClassToDeselect = InClass;
293 Если (!ClassToDeselect)
295   Записывает в ClassToDeselect значение UObject::StaticClass()
298 Объявляет — TArray<UObject*> ObjectsToDeselect;
299 Вызывает GetSelectedObjects(ClassToDeselect, ObjectsToDeselect)
301 Объявляет — TArray<FTypedElementHandle, TInlineAllocator<256>> ElementsToDeselect;
302 Вызывает ElementsToDeselect.Reserve(ObjectsToDeselect.Num())
303 Перебор — for (UObject* ObjectToDeselect : ObjectsToDeselect)
305   Если (FTypedElementHandle ElementHandle = SelectionElementBridge->GetElementHandleForObject(ObjectToDeselect, /*bAllowCreate*/false))
307     Вызывает ElementsToDeselect.Add(MoveTemp(ElementHandle))
311 Если (ElementsToDeselect.Num() > 0)
313   Вызывает ElementSelectionSet->DeselectElements(ElementsToDeselect, FTypedElementSelectionOptions().SetAllowHidden(true).SetAllowGroups(false).SetWarnIfLocked(false))
```

<a id="sym-1132842"></a>

## USelection::ForceBatchDirty

Source/Editor/UnrealEd/Private/Selection.cpp, строка 317 · function

```
void USelection::ForceBatchDirty()
```

AST · строки 317–324

```
319 Если (IsBatchSelecting())
321   Вызывает check(ElementSelectionSet)
322   Вызывает ElementSelectionSet->Legacy_GetElementListSync().ForceBatchOperationDirty()
```

<a id="sym-1132843"></a>

## USelection::NoteSelectionChanged

Source/Editor/UnrealEd/Private/Selection.cpp, строка 326 · function

```
void USelection::NoteSelectionChanged()
```

Передаёт управление USelection::SelectionChangedEvent.Broadcast с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 326–329

```
328 Вызывает USelection::SelectionChangedEvent.Broadcast(this)
```

<a id="sym-1132844"></a>

## USelection::NoteUnknownSelectionChanged

Source/Editor/UnrealEd/Private/Selection.cpp, строка 331 · function

```
void USelection::NoteUnknownSelectionChanged()
```

Передаёт управление USelection::SelectionChangedEvent.Broadcast с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 331–334

```
333 Вызывает USelection::SelectionChangedEvent.Broadcast(nullptr)
```

<a id="sym-1132845"></a>

## USelection::IsSelected

Source/Editor/UnrealEd/Private/Selection.cpp, строка 336 · function

```
bool USelection::IsSelected(const UObject * InObject) const
```

AST · строки 336–347

```
338 Если (InObject && ElementSelectionSet)
340   Если (const FTypedElementHandle ElementHandle = SelectionElementBridge->GetElementHandleForObject(InObject, /*bAllowCreate*/false))
342     Возвращает ElementSelectionSet->IsElementSelected(ElementHandle, FTypedElementIsSelectedOptions())
346 Возвращает false
```

<a id="sym-1132846"></a>

## USelection::IsClassSelected

Source/Editor/UnrealEd/Private/Selection.cpp, строка 349 · function

```
bool USelection::IsClassSelected(UClass * Class) const
```

AST · строки 349–353

```
351 Возвращает ElementSelectionSet && TypedElementListObjectUtil::HasObjectsOfExactClass(ElementSelectionSet->GetElementList(), Class)
```

<a id="sym-1132847"></a>

## USelection::Serialize

Source/Editor/UnrealEd/Private/Selection.cpp, строка 355 · function

```
void USelection::Serialize(FArchive & Ar)
```

AST · строки 355–361

```
357 Если (ElementSelectionSet)
359   Вызывает ElementSelectionSet->Serialize(Ar)
```

<a id="sym-1132848"></a>

## USelection::Modify

Source/Editor/UnrealEd/Private/Selection.cpp, строка 363 · function

```
bool USelection::Modify(bool bAlwaysMarkDirty)
```

AST · строки 363–367

```
365 Возвращает ElementSelectionSet && ElementSelectionSet->Modify(bAlwaysMarkDirty)
```

<a id="sym-1132849"></a>

## FDeselectedActorsEvent::~FDeselectedActorsEvent

Source/Editor/UnrealEd/Private/Selection.cpp, строка 369 · function

```
FDeselectedActorsEvent::~FDeselectedActorsEvent()
```

AST · строки 369–401

```
371 Если (GEditor && GEditor->GetSelectedActors())
373   Если (UTypedElementSelectionSet* ElementSelectionSet = GEditor->GetSelectedActors()->GetElementSelectionSet())
375     Объявляет — bool bSelectionChanged = false;
376     Объявляет — FTypedElementList::FLegacySyncScopedBatch LegacySyncBatch(*ElementSelectionSet->GetElementList());
378     Перебор — for (AActor* Actor : DeselectedActors)
380       Если (!Actor->GetRootSelectionParent())
382         Если (FTypedElementHandle ActorHandle = UEngineElementsLibrary::AcquireEditorActorElementHandle(Actor, /*bAllowCreate*/false))
384           Объявляет — static const FTypedElementSelectionOptions SelectionOptions = FTypedElementSelectionOptions() .SetAllowHidden(true) .SetAllowGroups(false) .SetWarnIfLocked(false) .SetChildElementInclusionMethod(ETypedElementChildInclusionMethod::Recursive);
390           Обновляет bSelectionChanged операцией |= с ElementSelectionSet->DeselectElement(ActorHandle, SelectionOptions)
395     Если (bSelectionChanged)
397       Вызывает GEditor->NoteSelectionChange()
```

<a id="sym-1132850"></a>

## FDefaultCookedFilePackageWriter::FDefaultCookedFilePackageWriter

Source/Editor/UnrealEd/Private/Serialization/DefaultCookedFilePackageWriter.cpp, строка 9 · function

```
FDefaultCookedFilePackageWriter::FDefaultCookedFilePackageWriter(const FString & InBaseFilename)
```

AST · строки 9–12

```
10 Инициализирует — : TPackageWriterToSharedBuffer<FBasePackageWriter>() , BaseFilename(InBaseFilename)
12 Пустое тело функции.
```

<a id="sym-1132851"></a>

## FDefaultCookedFilePackageWriter::WritePackageData

Source/Editor/UnrealEd/Private/Serialization/DefaultCookedFilePackageWriter.cpp, строка 14 · function

```
void FDefaultCookedFilePackageWriter::WritePackageData(const IPackageWriter::FPackageInfo & Info,FLargeMemoryWriter & ExportsArchive,const TArray<FFileRegion> & FileRegions)
```

AST · строки 14–23

```
17 Объявляет — IPackageWriter::FPackageInfo InfoCopy = Info;
19 Объявляет — FString Extension = FPaths::GetExtension(Info.LooseFilePath, false);
20 Записывает в InfoCopy.LooseFilePath значение FPaths::SetExtension(BaseFilename, Extension)
22 Вызывает Super::WritePackageData(InfoCopy, ExportsArchive, FileRegions)
```

<a id="sym-1132852"></a>

## FDefaultCookedFilePackageWriter::WriteBulkData

Source/Editor/UnrealEd/Private/Serialization/DefaultCookedFilePackageWriter.cpp, строка 25 · function

```
void FDefaultCookedFilePackageWriter::WriteBulkData(const IPackageWriter::FBulkDataInfo & Info,const FIoBuffer & BulkData,const TArray<FFileRegion> & FileRegions)
```

AST · строки 25–34

```
28 Объявляет — IPackageWriter::FBulkDataInfo InfoCopy = Info;
30 Объявляет — FString Extension = FPaths::GetExtension(Info.LooseFilePath, false);
31 Записывает в InfoCopy.LooseFilePath значение FPaths::SetExtension(BaseFilename, Extension)
33 Вызывает Super::WriteBulkData(InfoCopy, BulkData, FileRegions)
```

<a id="sym-1132853"></a>

## FDefaultCookedFilePackageWriter::CommitPackageInternal

Source/Editor/UnrealEd/Private/Serialization/DefaultCookedFilePackageWriter.cpp, строка 36 · function

```
void FDefaultCookedFilePackageWriter::CommitPackageInternal(FPackageWriterRecords::FPackage && BaseRecord,const FCommitPackageInfo & Info)
```

AST · строки 36–41

```
38 Объявляет — FFilePackageWriterUtil::FRecord& Record = static_cast<FFilePackageWriterUtil::FRecord&>(BaseRecord);
39 Объявляет — FFilePackageWriterUtil::FWritePackageParameters Parameters(Record, Info);
40 Вызывает FFilePackageWriterUtil::WritePackage(Parameters)
```

<a id="sym-1132854"></a>

## FDefaultCookedFilePackageWriter::ConstructRecord

Source/Editor/UnrealEd/Private/Serialization/DefaultCookedFilePackageWriter.cpp, строка 43 · function

```
FPackageWriterRecords::FPackage * FDefaultCookedFilePackageWriter::ConstructRecord()
```

AST · строки 43–46

```
45 Возвращает new FFilePackageWriterUtil::FRecord()
```

<a id="sym-1132855"></a>

## FFilePackageWriterUtil::FWritePackageParameters::FWritePackageParameters

Source/Editor/UnrealEd/Private/Serialization/FilePackageWriterUtil.cpp, строка 11 · function

```
FFilePackageWriterUtil::FWritePackageParameters::FWritePackageParameters(FRecord & InRecord,const IPackageWriter::FCommitPackageInfo & InInfo,TMap<FName,TRefCountPtr<FPackageHashes>> * InAllPackageHashes,FCriticalSection * InPackageHashesLock,bool bInProvidePerPackageResult)
```

Границы Ctags · строки 11–21

```
18 Записывает в AllPackageHashes значение InAllPackageHashes
19 Записывает в PackageHashesLock значение InPackageHashesLock
20 Записывает в bProvidePerPackageResult значение bInProvidePerPackageResult
```

<a id="sym-1132856"></a>

## FFilePackageWriterUtil::FWritePackageParameters::FWritePackageParameters

Source/Editor/UnrealEd/Private/Serialization/FilePackageWriterUtil.cpp, строка 23 · function

```
FFilePackageWriterUtil::FWritePackageParameters::FWritePackageParameters(FRecord & InRecord,const IPackageWriter::FCommitPackageInfo & InInfo)
```

Границы Ctags · строки 23–28

```
27 Пустое тело функции.
```

<a id="sym-1132857"></a>

## FFilePackageWriterUtil::WritePackage

Source/Editor/UnrealEd/Private/Serialization/FilePackageWriterUtil.cpp, строка 30 · function

```
void FFilePackageWriterUtil::WritePackage(FWritePackageParameters & Parameters)
```

AST · строки 30–36

```
32 Если (Parameters.Info.Status == IPackageWriter::ECommitStatus::Success)
34   Вызывает AsyncSave(Parameters)
```

<a id="sym-1132858"></a>

## FFilePackageWriterUtil::AsyncSave

Source/Editor/UnrealEd/Private/Serialization/FilePackageWriterUtil.cpp, строка 38 · function

```
void FFilePackageWriterUtil::AsyncSave(FWritePackageParameters & Parameters)
```

AST · строки 38–55

```
40 Объявляет — FCommitContext Context{ Parameters.Info };
41 Записывает в Context.Cooker значение Parameters.Cooker
46 Вызывает CollectForSavePackageData(Parameters.Record, Context)
47 Вызывает CollectForSaveBulkData(Parameters.Record, Context)
48 Вызывает CollectForSaveLinkerAdditionalDataRecords(Parameters.Record, Context)
49 Вызывает CollectForSaveAdditionalFileRecords(Parameters.Record, Context)
50 Вызывает CollectForSaveExportsFooter(Parameters.Record, Context)
51 Вызывает CollectForSaveExportsPackageTrailer(Parameters.Record, Context)
52 Вызывает CollectForSaveExportsBuffers(Parameters.Record, Context)
54 Вызывает AsyncSaveOutputFiles(Context, Parameters.AllPackageHashes, Parameters.PackageHashesLock, Parameters.bProvidePerPackageResult)
```

<a id="sym-1132859"></a>

## FFilePackageWriterUtil::CollectForSavePackageData

Source/Editor/UnrealEd/Private/Serialization/FilePackageWriterUtil.cpp, строка 57 · function

```
void FFilePackageWriterUtil::CollectForSavePackageData(FRecord & Record,FCommitContext & Context)
```

AST · строки 57–64

```
59 Вызывает Context.ExportsBuffers.AddDefaulted(Record.Packages.Num())
60 Перебор — for (FPackageWriterRecords::FWritePackage& Package : Record.Packages)
62   Вызывает Context.ExportsBuffers[Package.Info.MultiOutputIndex].Add(FExportBuffer{ Package.Buffer, MoveTemp(Package.Regions) })
```

<a id="sym-1132860"></a>

## FFilePackageWriterUtil::CollectForSaveBulkData

Source/Editor/UnrealEd/Private/Serialization/FilePackageWriterUtil.cpp, строка 66 · function

```
void FFilePackageWriterUtil::CollectForSaveBulkData(FRecord & Record,FCommitContext & Context)
```

AST · строки 66–92

```
68 Перебор — for (FPackageWriterRecords::FBulkData& BulkRecord : Record.BulkDatas)
70   Если (BulkRecord.Info.BulkDataType == IPackageWriter::FBulkDataInfo::AppendToExports)
72     Если (Record.bCompletedExportsArchiveForDiff)
75       Переходит к следующей итерации — continue;
77     Вызывает Context.ExportsBuffers[BulkRecord.Info.MultiOutputIndex].Add(FExportBuffer{ BulkRecord.Buffer, MoveTemp(BulkRecord.Regions) })
79   Иначе
81     Объявляет — UE::PackageWriter::Private::FWriteFileData& OutputFile = Context.OutputFiles.Emplace_GetRef();
82     Записывает в OutputFile.Filename значение BulkRecord.Info.LooseFilePath
83     Записывает в OutputFile.Buffer значение FCompositeBuffer(BulkRecord.Buffer)
84     Записывает в OutputFile.Regions значение MoveTemp(BulkRecord.Regions)
85     Записывает в OutputFile.bIsSidecar значение true
87     Записывает в OutputFile.bContributeToHash значение BulkRecord.Info.MultiOutputIndex == 0
88     Записывает в OutputFile.bPackageSpecificFilename значение true
89     Записывает в OutputFile.ChunkId значение BulkRecord.Info.ChunkId
```

<a id="sym-1132861"></a>

## FFilePackageWriterUtil::CollectForSaveLinkerAdditionalDataRecords

Source/Editor/UnrealEd/Private/Serialization/FilePackageWriterUtil.cpp, строка 94 · function

```
void FFilePackageWriterUtil::CollectForSaveLinkerAdditionalDataRecords(FRecord & Record,FCommitContext & Context)
```

AST · строки 94–106

```
96 Если (Record.bCompletedExportsArchiveForDiff)
99   Завершает вызов без значения
102 Перебор — for (FPackageWriterRecords::FLinkerAdditionalData& AdditionalRecord : Record.LinkerAdditionalDatas)
104   Вызывает Context.ExportsBuffers[AdditionalRecord.Info.MultiOutputIndex].Add(FExportBuffer{ AdditionalRecord.Buffer, MoveTemp(AdditionalRecord.Regions) })
```

<a id="sym-1132862"></a>

## FFilePackageWriterUtil::CollectForSaveAdditionalFileRecords

Source/Editor/UnrealEd/Private/Serialization/FilePackageWriterUtil.cpp, строка 108 · function

```
void FFilePackageWriterUtil::CollectForSaveAdditionalFileRecords(FRecord & Record,FCommitContext & Context)
```

AST · строки 108–123

```
110 Перебор — for (FPackageWriterRecords::FAdditionalFile& AdditionalRecord : Record.AdditionalFiles)
112   Объявляет — UE::PackageWriter::Private::FWriteFileData& OutputFile = Context.OutputFiles.Emplace_GetRef();
113   Записывает в OutputFile.Filename значение AdditionalRecord.Info.Filename
114   Записывает в OutputFile.Buffer значение FCompositeBuffer(AdditionalRecord.Buffer)
115   Записывает в OutputFile.bIsSidecar значение true
117   Записывает в OutputFile.bContributeToHash значение AdditionalRecord.Info.MultiOutputIndex == 0
120   Записывает в OutputFile.bPackageSpecificFilename значение false
121   Записывает в OutputFile.ChunkId значение AdditionalRecord.Info.ChunkId
```

<a id="sym-1132863"></a>

## FFilePackageWriterUtil::CollectForSaveExportsFooter

Source/Editor/UnrealEd/Private/Serialization/FilePackageWriterUtil.cpp, строка 125 · function

```
void FFilePackageWriterUtil::CollectForSaveExportsFooter(FRecord & Record,FCommitContext & Context)
```

AST · строки 125–139

```
127 Если (Record.bCompletedExportsArchiveForDiff)
130   Завершает вызов без значения
133 Объявляет — uint32 FooterData = PACKAGE_FILE_TAG;
134 Объявляет — FSharedBuffer Buffer = FSharedBuffer::Clone(&FooterData, sizeof(FooterData));
135 Перебор — for (FPackageWriterRecords::FWritePackage& Package : Record.Packages)
137   Вызывает Context.ExportsBuffers[Package.Info.MultiOutputIndex].Add(FExportBuffer{ Buffer, TArray<FFileRegion>() })
```

<a id="sym-1132864"></a>

## FFilePackageWriterUtil::CollectForSaveExportsPackageTrailer

Source/Editor/UnrealEd/Private/Serialization/FilePackageWriterUtil.cpp, строка 141 · function

```
void FFilePackageWriterUtil::CollectForSaveExportsPackageTrailer(FRecord & Record,FCommitContext & Context)
```

AST · строки 141–154

```
143 Если (Record.bCompletedExportsArchiveForDiff)
146   Завершает вызов без значения
149 Перебор — for (FPackageWriterRecords::FPackageTrailer& PackageTrailer : Record.PackageTrailers)
151   Вызывает Context.ExportsBuffers[PackageTrailer.Info.MultiOutputIndex].Add( FExportBuffer{ PackageTrailer.Buffer, TArray<FFileRegion>() })
```

<a id="sym-1132865"></a>

## FFilePackageWriterUtil::CollectForSaveExportsBuffers

Source/Editor/UnrealEd/Private/Serialization/FilePackageWriterUtil.cpp, строка 156 · function

```
void FFilePackageWriterUtil::CollectForSaveExportsBuffers(FRecord & Record,FCommitContext & Context)
```

AST · строки 156–214

```
158 Вызывает check(Context.ExportsBuffers.Num() == Record.Packages.Num())
159 Перебор — for (FPackageWriterRecords::FWritePackage& Package : Record.Packages)
161   Объявляет — TArray<FExportBuffer>& ExportsBuffers = Context.ExportsBuffers[Package.Info.MultiOutputIndex];
162   Вызывает check(ExportsBuffers.Num() > 0)
165   Объявляет — int64 HeaderSize = Package.Info.HeaderSize;
166   Объявляет — FExportBuffer& HeaderAndExportsBuffer = ExportsBuffers[0];
167   Объявляет — FSharedBuffer& HeaderAndExportsData = HeaderAndExportsBuffer.Buffer;
172   Объявляет — UE::PackageWriter::Private::FWriteFileData& OutputFile = Context.OutputFiles.Emplace_GetRef();
173   Записывает в OutputFile.Filename значение Package.Info.LooseFilePath
174   Записывает в OutputFile.Buffer значение FCompositeBuffer( FSharedBuffer::MakeView(HeaderAndExportsData.GetData(), HeaderSize, HeaderAndExportsData))
176   Записывает в OutputFile.bIsSidecar значение false
178   Записывает в OutputFile.bContributeToHash значение Package.Info.MultiOutputIndex == 0
179   Записывает в OutputFile.bPackageSpecificFilename значение true
184   Объявляет — UE::PackageWriter::Private::FWriteFileData& OutputFile = Context.OutputFiles.Emplace_GetRef();
185   Записывает в OutputFile.Filename значение FPaths::ChangeExtension(Package.Info.LooseFilePath, LexToString(EPackageExtension::Exports))
186   Записывает в OutputFile.bIsSidecar значение false
188   Записывает в OutputFile.bContributeToHash значение Package.Info.MultiOutputIndex == 0
189   Записывает в OutputFile.bPackageSpecificFilename значение true
191   Объявляет — int32 NumBuffers = ExportsBuffers.Num();
192   Объявляет — TArray<FSharedBuffer> BuffersForComposition;
193   Вызывает BuffersForComposition.Reserve(NumBuffers)
195   Объявляет — const uint8* ExportsStart = static_cast<const uint8*>(HeaderAndExportsData.GetData()) + HeaderSize;
196   Вызывает BuffersForComposition.Add(FSharedBuffer::MakeView(ExportsStart, HeaderAndExportsData.GetSize() - HeaderSize, HeaderAndExportsData))
198   Вызывает OutputFile.Regions.Append(MoveTemp(HeaderAndExportsBuffer.Regions))
200   Перебор — for (FExportBuffer& ExportsBuffer : TArrayView<FExportBuffer>(ExportsBuffers).Slice(1, NumBuffers - 1))
202     Вызывает BuffersForComposition.Add(ExportsBuffer.Buffer)
203     Вызывает OutputFile.Regions.Append(MoveTemp(ExportsBuffer.Regions))
205   Записывает в OutputFile.Buffer значение FCompositeBuffer(BuffersForComposition)
208   Перебор — for (FFileRegion& Region : OutputFile.Regions)
210     Обновляет Region.Offset операцией -= с HeaderSize
```

<a id="sym-1132866"></a>

## FFilePackageWriterUtil::AsyncSaveOutputFiles

Source/Editor/UnrealEd/Private/Serialization/FilePackageWriterUtil.cpp, строка 216 · function

```
void FFilePackageWriterUtil::AsyncSaveOutputFiles(FCommitContext & Context,TMap<FName,TRefCountPtr<FPackageHashes>> * AllPackageHashes,FCriticalSection * PackageHashesLock,bool bProvidePerPackageResult)
```

AST · строки 216–308

```
220 Если (bProvidePerPackageResult && !AllPackageHashes)
222   Вызывает UE_LOGF(LogSavePackage, Error, "FFilePackageWriterUtil::AsyncSaveOutputFiles : if bProvidePerPackageResult is true then AllPackageHashes can't be null.")
223   Завершает вызов без значения
226 Если (AllPackageHashes && !PackageHashesLock)
228   Вызывает UE_LOGF(LogSavePackage, Error, "FFilePackageWriterUtil::AsyncSaveOutputFiles : if AllPackageHashes is provided, then PackageHashesLock can't be null.")
229   Завершает вызов без значения
232 Если (!EnumHasAnyFlags(Context.Info.WriteOptions, IPackageWriter::EWriteOptions::Write | IPackageWriter::EWriteOptions::ComputeHash))
234   Завершает вызов без значения
237 Вызывает UE::SavePackageUtilities::IncrementOutstandingAsyncWrites()
239 Объявляет — TRefCountPtr<FPackageHashes> ThisPackageHashes;
240 Объявляет — TUniquePtr<TPromise<int>> PackageHashesCompletionPromise;
242 Если (EnumHasAnyFlags(Context.Info.WriteOptions, IPackageWriter::EWriteOptions::ComputeHash))
244   Записывает в ThisPackageHashes значение new FPackageHashes()
246   Если (bProvidePerPackageResult)
248     Вызывает PackageHashesCompletionPromise.Reset(new TPromise<int>())
249     Записывает в ThisPackageHashes->CompletionFuture значение PackageHashesCompletionPromise->GetFuture()
252   Если (AllPackageHashes)
254     Объявляет — FScopeLock PackageHashesScopeLock(PackageHashesLock);
259     Объявляет — TRefCountPtr<FPackageHashes>& ExistingPackageHashes = AllPackageHashes->FindOrAdd(Context.Info.PackageName);
260     Если (ExistingPackageHashes.IsValid())
262       Вызывает UE_LOGF(LogSavePackage, Error, "FCookedFilePackageWriter encountered the same package twice in a cook! (%ls)", *Context.Info.PackageName.ToString())
266     Записывает в ExistingPackageHashes значение ThisPackageHashes
270 Вызывает UE::Tasks::Launch(TEXT("HashAndWriteCookedFile"), [OutputFiles = MoveTemp(Context.OutputFiles), WriteOptions = Context.Info.WriteOptions, ThisPackageHashes = MoveTemp(ThisPackageHashes), PackageHashesCompletionPromise = MoveTemp(PackageHashesCompletionPromise), Cooker = Context.Cooker] () mutable { FMD5 AccumulatedHash; for (const UE::PackageWriter::Private::FWriteFileData& OutputFile : OutputFiles) { if (!OutputFile.bPackageSpecificFilename && Cooker) { Cooker->WriteFileOnCookDirector(OutputFile, AccumulatedHash, ThisPackageHashes, WriteOptions); } else { UE::PackageWriter::Private::HashAndWrite( OutputFile, AccumulatedHash, ThisPackageHashes, WriteOptions); } } if (EnumHasAnyFlags(WriteOptions, IPackageWriter::EWriteOptions::ComputeHash)) { ThisPackageHashes->PackageHash.Set(AccumulatedHash); } if (PackageHashesCompletionPromise) { // Note that setting this Promise might call arbitrary code from anything that subscribed // to ThisPackageHashes->CompletionFuture.Then(). So don't call it inside a lock. PackageHashesCompletionPromise->SetValue(0); } // This is used to release the game thread to access the hashes UE::SavePackageUtilities::DecrementOutstandingAsyncWrites(); }, UE::Tasks::ETaskPriority::BackgroundNormal )
```

<a id="sym-1132867"></a>

## FFilePackageWriterUtil::AsyncSaveOutputFiles::__anon52f045690102

Source/Editor/UnrealEd/Private/Serialization/FilePackageWriterUtil.cpp, строка 276 · function

```
FFilePackageWriterUtil::AsyncSaveOutputFiles::__anon52f045690102()
```

Лямбда AST · строки 276–305

```
271 Захват лямбды — [OutputFiles = MoveTemp(Context.OutputFiles), WriteOptions = Context.Info.WriteOptions, ThisPackageHashes = MoveTemp(ThisPackageHashes), PackageHashesCompletionPromise = MoveTemp(PackageHashesCompletionPromise), Cooker = Context.Cooker]
277 Объявляет — FMD5 AccumulatedHash;
278 Перебор — for (const UE::PackageWriter::Private::FWriteFileData& OutputFile : OutputFiles)
280   Если (!OutputFile.bPackageSpecificFilename && Cooker)
282     Вызывает Cooker->WriteFileOnCookDirector(OutputFile, AccumulatedHash, ThisPackageHashes, WriteOptions)
284   Иначе
286     Вызывает UE::PackageWriter::Private::HashAndWrite( OutputFile, AccumulatedHash, ThisPackageHashes, WriteOptions)
291 Если (EnumHasAnyFlags(WriteOptions, IPackageWriter::EWriteOptions::ComputeHash))
293   Вызывает ThisPackageHashes->PackageHash.Set(AccumulatedHash)
296 Если (PackageHashesCompletionPromise)
300   Вызывает PackageHashesCompletionPromise->SetValue(0)
304 Вызывает UE::SavePackageUtilities::DecrementOutstandingAsyncWrites()
```

<a id="sym-1132868"></a>

## UBlueprintEditorProjectSettings::UBlueprintEditorProjectSettings

Source/Editor/UnrealEd/Private/Settings/BlueprintEditorProjectSettings.cpp, строка 12 · function

```
UBlueprintEditorProjectSettings::UBlueprintEditorProjectSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–17

```
13 Инициализирует — : Super(ObjectInitializer) , DefaultChildActorTreeViewMode(EChildActorComponentTreeViewVisualizationMode::ComponentOnly) , bDisallowEditorUtilityBlueprintFunctionsInDetailsView(false)
16 Пустое тело функции.
```

<a id="sym-1132869"></a>

## UBlueprintEditorProjectSettings::PostEditChangeProperty

Source/Editor/UnrealEd/Private/Settings/BlueprintEditorProjectSettings.cpp, строка 19 · function

```
void UBlueprintEditorProjectSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 19–51

```
21 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
23 Объявляет — const FName Name = PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None;
24 Если (Name == GET_MEMBER_NAME_CHECKED(UBlueprintEditorProjectSettings, bEnableChildActorExpansionInTreeView))
27   Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::LoadModuleChecked<FBlueprintEditorModule>("Kismet");
28   Перебор — for (const TSharedRef<IBlueprintEditor>& BlueprintEditor : BlueprintEditorModule.GetBlueprintEditors())
30     Вызывает BlueprintEditor->RefreshEditors()
35   Если (GEditor && GEditor->GetSelectedActorCount() > 0)
37     Объявляет — const bool bNoteSelectionChange = true;
38     Объявляет — const bool bDeselectBSPSurfaces = true;
39     Вызывает GEditor->SelectNone(bNoteSelectionChange, bDeselectBSPSurfaces)
42 Иначе
42   Если (Name == GET_MEMBER_NAME_CHECKED(UBlueprintEditorProjectSettings, NamespacesToAlwaysInclude))
45     Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::LoadModuleChecked<FBlueprintEditorModule>("Kismet");
46     Перебор — for (const TSharedRef<IBlueprintEditor>& BlueprintEditor : BlueprintEditorModule.GetBlueprintEditors())
48       Вызывает BlueprintEditor->CloseWindow(EAssetEditorCloseReason::AssetUnloadingOrInvalid)
```

<a id="sym-1132870"></a>

## UE::Editor::BlueprintEditorProjectSettingsCustomization::Private::FBlueprintGlobalProjectImportsLayout::FBlueprintGlobalProjectImportsLayout

Source/Editor/UnrealEd/Private/Settings/BlueprintEditorProjectSettingsCustomization.cpp, строка 22 · function

```
UE::Editor::BlueprintEditorProjectSettingsCustomization::Private::FBlueprintGlobalProjectImportsLayout::FBlueprintGlobalProjectImportsLayout(TSharedRef<IPropertyHandle> InPropertyHandle)
```

AST · строки 22–36

```
23 Инициализирует — : FBlueprintManagedListDetails() , PropertyHandle(InPropertyHandle)
26 Записывает в DisplayOptions.TitleText значение PropertyHandle->GetPropertyDisplayName()
27 Записывает в DisplayOptions.TitleTooltipText значение PropertyHandle->GetToolTipText()
29 Записывает в DisplayOptions.NoItemsLabelText значение LOCTEXT("NoGlobalImports", "None")
32 Записывает в DisplayOptions.EditCondition значение TAttribute<bool>::CreateLambda([]() { return GetDefault<UBlueprintEditorSettings>()->bEnableNamespaceEditorFeatures; })
```

<a id="sym-1132871"></a>

## UE::Editor::BlueprintEditorProjectSettingsCustomization::Private::FBlueprintGlobalProjectImportsLayout::FBlueprintGlobalProjectImportsLayout::__anon3ddcd7f20102

Source/Editor/UnrealEd/Private/Settings/BlueprintEditorProjectSettingsCustomization.cpp, строка 33 · function

```
UE::Editor::BlueprintEditorProjectSettingsCustomization::Private::FBlueprintGlobalProjectImportsLayout::FBlueprintGlobalProjectImportsLayout::__anon3ddcd7f20102()
```

Лямбда AST · строки 33–35

```
32 Захват лямбды — []
34 Возвращает GetDefault<UBlueprintEditorSettings>()->bEnableNamespaceEditorFeatures
```

<a id="sym-1132872"></a>

## UE::Editor::BlueprintEditorProjectSettingsCustomization::Private::FBlueprintGlobalProjectImportsLayout::MakeAddItemWidget

Source/Editor/UnrealEd/Private/Settings/BlueprintEditorProjectSettingsCustomization.cpp, строка 40 · function

```
TSharedPtr<SWidget> UE::Editor::BlueprintEditorProjectSettingsCustomization::Private::FBlueprintGlobalProjectImportsLayout::MakeAddItemWidget()
```

AST · строки 40–53

```
42 Возвращает SNew(SBlueprintNamespaceEntry) .AllowTextEntry(false) .OnNamespaceSelected(this, &FBlueprintGlobalProjectImportsLayout::OnNamespaceSelected) .OnGetNamespacesToExclude(this, &FBlueprintGlobalProjectImportsLayout::OnGetNamespacesToExclude) .ExcludedNamespaceTooltipText(LOCTEXT("CannotSelectNamespace", "This namespace is already included in the list.")) .ButtonContent() [ SNew(STextBlock) .Text(LOCTEXT("BlueprintAddGlobalImportButton", "Add")) .ToolTipText(LOCTEXT("BlueprintAddGlobalImportButton_Tooltip", "Choose a namespace that all Blueprints in this project should import by default (applies to all users).")) ]
```

<a id="sym-1132873"></a>

## UE::Editor::BlueprintEditorProjectSettingsCustomization::Private::FBlueprintGlobalProjectImportsLayout::GetManagedListItems

Source/Editor/UnrealEd/Private/Settings/BlueprintEditorProjectSettingsCustomization.cpp, строка 55 · function

```
void UE::Editor::BlueprintEditorProjectSettingsCustomization::Private::FBlueprintGlobalProjectImportsLayout::GetManagedListItems(TArray<FManagedListItem> & OutListItems) const
```

AST · строки 55–66

```
57 Перебор — for(const FString& GlobalNamespace : GetDefault<UBlueprintEditorProjectSettings>()->NamespacesToAlwaysInclude)
59   Объявляет — FManagedListItem ItemDesc;
60   Записывает в ItemDesc.ItemName значение GlobalNamespace
61   Записывает в ItemDesc.DisplayName значение FText::FromString(GlobalNamespace)
62   Записывает в ItemDesc.bIsRemovable значение true
64   Вызывает OutListItems.Add(MoveTemp(ItemDesc))
```

<a id="sym-1132874"></a>

## UE::Editor::BlueprintEditorProjectSettingsCustomization::Private::FBlueprintGlobalProjectImportsLayout::OnRemoveItem

Source/Editor/UnrealEd/Private/Settings/BlueprintEditorProjectSettingsCustomization.cpp, строка 68 · function

```
void UE::Editor::BlueprintEditorProjectSettingsCustomization::Private::FBlueprintGlobalProjectImportsLayout::OnRemoveItem(const FManagedListItem & Item)
```

AST · строки 68–81

```
70 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveGlobalImport_Transaction", "Remove Global Import"));
72 Объявляет — UBlueprintEditorProjectSettings* BlueprintEditorProjectSettings = GetMutableDefault<UBlueprintEditorProjectSettings>();
73 Вызывает check(BlueprintEditorProjectSettings)
75 Вызывает PropertyHandle->NotifyPreChange()
76 Вызывает BlueprintEditorProjectSettings->NamespacesToAlwaysInclude.Remove(Item.ItemName)
77 Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ArrayRemove)
78 Вызывает PropertyHandle->NotifyFinishedChangingProperties()
80 Вызывает RegenerateChildContent()
```

<a id="sym-1132875"></a>

## UE::Editor::BlueprintEditorProjectSettingsCustomization::Private::FBlueprintGlobalProjectImportsLayout::OnNamespaceSelected

Source/Editor/UnrealEd/Private/Settings/BlueprintEditorProjectSettingsCustomization.cpp, строка 84 · function

```
void UE::Editor::BlueprintEditorProjectSettingsCustomization::Private::FBlueprintGlobalProjectImportsLayout::OnNamespaceSelected(const FString & InNamespace)
```

AST · строки 84–97

```
86 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddGlobalImport_Transaction", "Add Global Import"));
88 Объявляет — UBlueprintEditorProjectSettings* BlueprintEditorProjectSettings = GetMutableDefault<UBlueprintEditorProjectSettings>();
89 Вызывает check(BlueprintEditorProjectSettings)
91 Вызывает PropertyHandle->NotifyPreChange()
92 Вызывает BlueprintEditorProjectSettings->NamespacesToAlwaysInclude.AddUnique(InNamespace)
93 Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ArrayAdd)
94 Вызывает PropertyHandle->NotifyFinishedChangingProperties()
96 Вызывает RegenerateChildContent()
```

<a id="sym-1132876"></a>

## UE::Editor::BlueprintEditorProjectSettingsCustomization::Private::FBlueprintGlobalProjectImportsLayout::OnGetNamespacesToExclude

Source/Editor/UnrealEd/Private/Settings/BlueprintEditorProjectSettingsCustomization.cpp, строка 99 · function

```
void UE::Editor::BlueprintEditorProjectSettingsCustomization::Private::FBlueprintGlobalProjectImportsLayout::OnGetNamespacesToExclude(TSet<FString> & OutNamespacesToExclude) const
```

AST · строки 99–103

```
102 Вызывает OutNamespacesToExclude.Append(GetDefault<UBlueprintEditorProjectSettings>()->NamespacesToAlwaysInclude)
```

<a id="sym-1132877"></a>

## FBlueprintEditorProjectSettingsCustomization::MakeInstance

Source/Editor/UnrealEd/Private/Settings/BlueprintEditorProjectSettingsCustomization.cpp, строка 110 · function

```
TSharedRef<IDetailCustomization> FBlueprintEditorProjectSettingsCustomization::MakeInstance()
```

AST · строки 110–113

```
112 Возвращает MakeShared<FBlueprintEditorProjectSettingsCustomization>()
```

<a id="sym-1132878"></a>

## FBlueprintEditorProjectSettingsCustomization::CustomizeDetails

Source/Editor/UnrealEd/Private/Settings/BlueprintEditorProjectSettingsCustomization.cpp, строка 115 · function

```
void FBlueprintEditorProjectSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & LayoutBuilder)
```

AST · строки 115–124

```
117 Объявляет — static FName PropertyName_NamespacesToAlwaysInclude = GET_MEMBER_NAME_CHECKED(UBlueprintEditorProjectSettings, NamespacesToAlwaysInclude);
118 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_NamespacesToAlwaysInclude = LayoutBuilder.GetProperty(PropertyName_NamespacesToAlwaysInclude);
120 Вызывает PropertyHandle_NamespacesToAlwaysInclude->MarkHiddenByCustomization()
122 Объявляет — IDetailCategoryBuilder& CategoryBuilder = LayoutBuilder.EditCategory(PropertyHandle_NamespacesToAlwaysInclude->GetDefaultCategoryName());
123 Вызывает CategoryBuilder.AddCustomBuilder(MakeShared<UE::Editor::BlueprintEditorProjectSettingsCustomization::Private::FBlueprintGlobalProjectImportsLayout>(PropertyHandle_NamespacesToAlwaysInclude))
```

<a id="sym-1132879"></a>

## FBlueprintEditorProjectSettingsCustomization::MakeInstance

Source/Editor/UnrealEd/Private/Settings/BlueprintEditorProjectSettingsCustomization.h, строка 15 · prototype

```
TSharedRef<IDetailCustomization> FBlueprintEditorProjectSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132877)

Комментарий исходника

```
Factory creation.
```

<a id="sym-1132880"></a>

## FBlueprintEditorProjectSettingsCustomization::CustomizeDetails

Source/Editor/UnrealEd/Private/Settings/BlueprintEditorProjectSettingsCustomization.h, строка 18 · prototype

```
void FBlueprintEditorProjectSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & LayoutBuilder)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132878)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1132881"></a>

## UE::Editor::BlueprintEditorSettingsCustomization::Private::FBlueprintGlobalEditorImportsLayout::FBlueprintGlobalEditorImportsLayout

Source/Editor/UnrealEd/Private/Settings/BlueprintEditorSettingsCustomization.cpp, строка 21 · function

```
UE::Editor::BlueprintEditorSettingsCustomization::Private::FBlueprintGlobalEditorImportsLayout::FBlueprintGlobalEditorImportsLayout(TSharedRef<IPropertyHandle> InPropertyHandle)
```

AST · строки 21–35

```
22 Инициализирует — : FBlueprintManagedListDetails() , PropertyHandle(InPropertyHandle)
25 Записывает в DisplayOptions.TitleText значение PropertyHandle->GetPropertyDisplayName()
26 Записывает в DisplayOptions.TitleTooltipText значение PropertyHandle->GetToolTipText()
28 Записывает в DisplayOptions.NoItemsLabelText значение LOCTEXT("NoGlobalImports", "None")
31 Записывает в DisplayOptions.EditCondition значение TAttribute<bool>::CreateLambda([]() { return GetDefault<UBlueprintEditorSettings>()->bEnableNamespaceEditorFeatures; })
```

<a id="sym-1132882"></a>

## UE::Editor::BlueprintEditorSettingsCustomization::Private::FBlueprintGlobalEditorImportsLayout::FBlueprintGlobalEditorImportsLayout::__anona463051b0102

Source/Editor/UnrealEd/Private/Settings/BlueprintEditorSettingsCustomization.cpp, строка 32 · function

```
UE::Editor::BlueprintEditorSettingsCustomization::Private::FBlueprintGlobalEditorImportsLayout::FBlueprintGlobalEditorImportsLayout::__anona463051b0102()
```

Лямбда AST · строки 32–34

```
31 Захват лямбды — []
33 Возвращает GetDefault<UBlueprintEditorSettings>()->bEnableNamespaceEditorFeatures
```

<a id="sym-1132883"></a>

## UE::Editor::BlueprintEditorSettingsCustomization::Private::FBlueprintGlobalEditorImportsLayout::MakeAddItemWidget

Source/Editor/UnrealEd/Private/Settings/BlueprintEditorSettingsCustomization.cpp, строка 39 · function

```
TSharedPtr<SWidget> UE::Editor::BlueprintEditorSettingsCustomization::Private::FBlueprintGlobalEditorImportsLayout::MakeAddItemWidget()
```

AST · строки 39–52

```
41 Возвращает SNew(SBlueprintNamespaceEntry) .AllowTextEntry(false) .OnNamespaceSelected(this, &FBlueprintGlobalEditorImportsLayout::OnNamespaceSelected) .OnGetNamespacesToExclude(this, &FBlueprintGlobalEditorImportsLayout::OnGetNamespacesToExclude) .ExcludedNamespaceTooltipText(LOCTEXT("CannotSelectNamespace", "This namespace is already included in the list.")) .ButtonContent() [ SNew(STextBlock) .Text(LOCTEXT("BlueprintAddGlobalImportButton", "Add")) .ToolTipText(LOCTEXT("BlueprintAddGlobalImportButton_Tooltip", "Choose a namespace that Blueprint editors should always import by default (applies only to you as the current local user).")) ]
```

<a id="sym-1132884"></a>

## UE::Editor::BlueprintEditorSettingsCustomization::Private::FBlueprintGlobalEditorImportsLayout::GetManagedListItems

Source/Editor/UnrealEd/Private/Settings/BlueprintEditorSettingsCustomization.cpp, строка 54 · function

```
void UE::Editor::BlueprintEditorSettingsCustomization::Private::FBlueprintGlobalEditorImportsLayout::GetManagedListItems(TArray<FManagedListItem> & OutListItems) const
```

AST · строки 54–65

```
56 Перебор — for (const FString& GlobalNamespace : GetDefault<UBlueprintEditorSettings>()->NamespacesToAlwaysInclude)
58   Объявляет — FManagedListItem ItemDesc;
59   Записывает в ItemDesc.ItemName значение GlobalNamespace
60   Записывает в ItemDesc.DisplayName значение FText::FromString(GlobalNamespace)
61   Записывает в ItemDesc.bIsRemovable значение true
63   Вызывает OutListItems.Add(MoveTemp(ItemDesc))
```

<a id="sym-1132885"></a>

## UE::Editor::BlueprintEditorSettingsCustomization::Private::FBlueprintGlobalEditorImportsLayout::OnRemoveItem

Source/Editor/UnrealEd/Private/Settings/BlueprintEditorSettingsCustomization.cpp, строка 67 · function

```
void UE::Editor::BlueprintEditorSettingsCustomization::Private::FBlueprintGlobalEditorImportsLayout::OnRemoveItem(const FManagedListItem & Item)
```

AST · строки 67–80

```
69 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveGlobalImport_Transaction", "Remove Global Import"));
71 Объявляет — UBlueprintEditorSettings* BlueprintEditorSettings = GetMutableDefault<UBlueprintEditorSettings>();
72 Вызывает check(BlueprintEditorSettings)
74 Вызывает PropertyHandle->NotifyPreChange()
75 Вызывает BlueprintEditorSettings->NamespacesToAlwaysInclude.Remove(Item.ItemName)
76 Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ArrayRemove)
77 Вызывает PropertyHandle->NotifyFinishedChangingProperties()
79 Вызывает RegenerateChildContent()
```

<a id="sym-1132886"></a>

## UE::Editor::BlueprintEditorSettingsCustomization::Private::FBlueprintGlobalEditorImportsLayout::OnNamespaceSelected

Source/Editor/UnrealEd/Private/Settings/BlueprintEditorSettingsCustomization.cpp, строка 83 · function

```
void UE::Editor::BlueprintEditorSettingsCustomization::Private::FBlueprintGlobalEditorImportsLayout::OnNamespaceSelected(const FString & InNamespace)
```

AST · строки 83–96

```
85 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddGlobalImport_Transaction", "Add Global Import"));
87 Объявляет — UBlueprintEditorSettings* BlueprintEditorSettings = GetMutableDefault<UBlueprintEditorSettings>();
88 Вызывает check(BlueprintEditorSettings)
90 Вызывает PropertyHandle->NotifyPreChange()
91 Вызывает BlueprintEditorSettings->NamespacesToAlwaysInclude.AddUnique(InNamespace)
92 Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ArrayAdd)
93 Вызывает PropertyHandle->NotifyFinishedChangingProperties()
95 Вызывает RegenerateChildContent()
```

<a id="sym-1132887"></a>

## UE::Editor::BlueprintEditorSettingsCustomization::Private::FBlueprintGlobalEditorImportsLayout::OnGetNamespacesToExclude

Source/Editor/UnrealEd/Private/Settings/BlueprintEditorSettingsCustomization.cpp, строка 98 · function

```
void UE::Editor::BlueprintEditorSettingsCustomization::Private::FBlueprintGlobalEditorImportsLayout::OnGetNamespacesToExclude(TSet<FString> & OutNamespacesToExclude) const
```

AST · строки 98–102

```
101 Вызывает OutNamespacesToExclude.Append(GetDefault<UBlueprintEditorSettings>()->NamespacesToAlwaysInclude)
```

<a id="sym-1132888"></a>

## FBlueprintEditorSettingsCustomization::MakeInstance

Source/Editor/UnrealEd/Private/Settings/BlueprintEditorSettingsCustomization.cpp, строка 109 · function

```
TSharedRef<IDetailCustomization> FBlueprintEditorSettingsCustomization::MakeInstance()
```

AST · строки 109–112

```
111 Возвращает MakeShared<FBlueprintEditorSettingsCustomization>()
```

<a id="sym-1132889"></a>

## FBlueprintEditorSettingsCustomization::CustomizeDetails

Source/Editor/UnrealEd/Private/Settings/BlueprintEditorSettingsCustomization.cpp, строка 114 · function

```
void FBlueprintEditorSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & LayoutBuilder)
```

AST · строки 114–130

```
117 Объявляет — static FName PropertyName_bEnableNamespaceEditorFeatures = GET_MEMBER_NAME_CHECKED(UBlueprintEditorSettings, bEnableNamespaceEditorFeatures);
118 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_bEnableNamespaceEditorFeatures = LayoutBuilder.GetProperty(PropertyName_bEnableNamespaceEditorFeatures);
119 Вызывает PropertyHandle_bEnableNamespaceEditorFeatures->MarkHiddenByCustomization()
122 Объявляет — static FName PropertyName_NamespacesToAlwaysInclude = GET_MEMBER_NAME_CHECKED(UBlueprintEditorSettings, NamespacesToAlwaysInclude);
123 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle_NamespacesToAlwaysInclude = LayoutBuilder.GetProperty(PropertyName_NamespacesToAlwaysInclude);
124 Вызывает PropertyHandle_NamespacesToAlwaysInclude->MarkHiddenByCustomization()
127 Объявляет — IDetailCategoryBuilder& CategoryBuilder = LayoutBuilder.EditCategory(PropertyHandle_bEnableNamespaceEditorFeatures->GetDefaultCategoryName());
128 Вызывает CategoryBuilder.AddProperty(PropertyHandle_bEnableNamespaceEditorFeatures)
129 Вызывает CategoryBuilder.AddCustomBuilder(MakeShared<UE::Editor::BlueprintEditorSettingsCustomization::Private::FBlueprintGlobalEditorImportsLayout>(PropertyHandle_NamespacesToAlwaysInclude))
```

<a id="sym-1132890"></a>

## FBlueprintEditorSettingsCustomization::MakeInstance

Source/Editor/UnrealEd/Private/Settings/BlueprintEditorSettingsCustomization.h, строка 15 · prototype

```
TSharedRef<IDetailCustomization> FBlueprintEditorSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132888)

Комментарий исходника

```
Factory creation.
```

<a id="sym-1132891"></a>

## FBlueprintEditorSettingsCustomization::CustomizeDetails

Source/Editor/UnrealEd/Private/Settings/BlueprintEditorSettingsCustomization.h, строка 18 · prototype

```
void FBlueprintEditorSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & LayoutBuilder)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132889)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1132892"></a>

## FEditorLoadingSavingSettingsCustomization::~FEditorLoadingSavingSettingsCustomization

Source/Editor/UnrealEd/Private/Settings/EditorLoadingSavingSettingsCustomization.h, строка 23 · prototype

```
FEditorLoadingSavingSettingsCustomization::~FEditorLoadingSavingSettingsCustomization()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1132893"></a>

## FEditorLoadingSavingSettingsCustomization::CustomizeDetails

Source/Editor/UnrealEd/Private/Settings/EditorLoadingSavingSettingsCustomization.h, строка 29 · function

```
void FEditorLoadingSavingSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & LayoutBuilder)
```

Передаёт управление CustomizeStartupCategory с аргументами LayoutBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает CustomizeStartupCategory(LayoutBuilder)
```

<a id="sym-1132894"></a>

## FEditorLoadingSavingSettingsCustomization::MakeInstance

Source/Editor/UnrealEd/Private/Settings/EditorLoadingSavingSettingsCustomization.h, строка 41 · function

```
TSharedRef<IDetailCustomization> FEditorLoadingSavingSettingsCustomization::MakeInstance()
```

AST · строки 41–44

```
43 Возвращает MakeShareable(new FEditorLoadingSavingSettingsCustomization())
```

<a id="sym-1132895"></a>

## FEditorLoadingSavingSettingsCustomization::CustomizeStartupCategory

Source/Editor/UnrealEd/Private/Settings/EditorLoadingSavingSettingsCustomization.h, строка 56 · function

```
void FEditorLoadingSavingSettingsCustomization::CustomizeStartupCategory(IDetailLayoutBuilder & LayoutBuilder)
```

AST · строки 56–67

```
58 Объявляет — IDetailCategoryBuilder& StartupCategory = LayoutBuilder.EditCategory("Startup");
60 Если (const UClass* SettingsClass = FindObject<UClass>(nullptr, TEXT("/Script/MainFrame.HomeScreenSettings")))
62   Объявляет — TArray<UObject*> HomeScreenSettingObjectList;
63   Вызывает HomeScreenSettingObjectList.Add(SettingsClass->GetDefaultObject())
64   Вызывает StartupCategory.AddExternalObjectProperty(HomeScreenSettingObjectList, "LoadAtStartup")
```

<a id="sym-1132896"></a>

## UEditorPerProjectUserSettings::UEditorPerProjectUserSettings

Source/Editor/UnrealEd/Private/Settings/EditorPerProjectUserSettings.cpp, строка 23 · function

```
UEditorPerProjectUserSettings::UEditorPerProjectUserSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23–49

```
24 Инициализирует — : Super(ObjectInitializer)
27 Записывает в BlueprintFavorites значение CreateDefaultSubobject<UBlueprintPaletteFavorites>(TEXT("BlueprintFavorites"))
28 Записывает в SCSViewportCameraSpeed_DEPRECATED значение 4
29 Записывает в AssetViewerProfileIndex значение 0
30 Записывает в bAnimationReimportWarnings значение false
32 Записывает в bDisplayBlackboardKeysInAlphabeticalOrder значение false
34 Записывает в SimplygonServerIP значение "127.0.0.1"
35 Записывает в SimplygonSwarmDelay значение 5000
36 Записывает в bEnableSwarmDebugging значение false
37 Записывает в SwarmNumOfConcurrentJobs значение 16
38 Записывает в SwarmMaxUploadChunkSizeInMB значение 100
39 Записывает в SwarmIntermediateFolder значение FPaths::ConvertRelativePathToFull(FPaths::ProjectIntermediateDir() + TEXT("Simplygon/"))
40 Записывает в PreviewFeatureLevel значение GMaxRHIFeatureLevel
41 Записывает в PreviewPlatformName значение NAME_None
42 Записывает в PreviewShaderFormatName значение NAME_None
43 Записывает в bPreviewShaderPlatformActive значение false
44 Записывает в bPreviewFeatureLevelWasDefault значение true
45 Записывает в PreviewDeviceProfileName значение NAME_None
46 Записывает в bShowSelectionSubcomponents значение true
48 Записывает в bShowEnsuresInMessageLog значение true
```

<a id="sym-1132897"></a>

## UEditorPerProjectUserSettings::PostInitProperties

Source/Editor/UnrealEd/Private/Settings/EditorPerProjectUserSettings.cpp, строка 51 · function

```
void UEditorPerProjectUserSettings::PostInitProperties()
```

AST · строки 51–67

```
53 Вызывает Super::PostInitProperties()
57 Если (bPreviewFeatureLevelWasDefault || PreviewFeatureLevel > GMaxRHIFeatureLevel || (CVarNeverStartInPreviewMode.GetValueOnAnyThread() != 0))
59   Записывает в PreviewFeatureLevel значение GMaxRHIFeatureLevel
60   Записывает в PreviewShaderPlatformName значение NAME_None
61   Записывает в PreviewShaderFormatName значение NAME_None
62   Записывает в PreviewPlatformName значение NAME_None
63   Записывает в bPreviewShaderPlatformActive значение false
64   Записывает в bPreviewFeatureLevelWasDefault значение true
65   Записывает в PreviewDeviceProfileName значение NAME_None
```

<a id="sym-1132898"></a>

## UEditorPerProjectUserSettings::PostEditChangeProperty

Source/Editor/UnrealEd/Private/Settings/EditorPerProjectUserSettings.cpp, строка 70 · function

```
void UEditorPerProjectUserSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST с фрагментами · строки 70–97

```
72 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
74 Объявляет — const FName Name = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
76 Если (Name == FName(TEXT("bUseCurvesForDistributions")))
78   Объявляет — extern ENGINE_API uint32 GDistributionType;
80   Записывает в GDistributionType значение (bUseCurvesForDistributions) ? 0 : 1
82 Иначе
82   Если (Name == "bDisplayUIExtensionPoints")
85     Если (UToolMenus* ToolMenus = UToolMenus::TryGet())
87       Вызывает ToolMenus->RefreshAllWidgets()
91 Если (!FUnrealEdMisc::Get().IsDeletePreferences())
93   Вызывает SaveConfig()
96 Вызывает UserSettingChangedEvent.Broadcast(Name)
```

<a id="sym-1132899"></a>

## ConvertDefaultInputUnits

Source/Editor/UnrealEd/Private/Settings/EditorProjectSettings.cpp, строка 56 · function

```
EUnit ConvertDefaultInputUnits(EDefaultLocationUnit In)
```

AST · строки 56–73

```
58 Операция — typedef EDefaultLocationUnit EDefaultLocationUnit;
60 Выбор ветви — switch(In)
62   Ветка EDefaultLocationUnit::Micrometers
62     Возвращает EUnit::Micrometers
63   Ветка EDefaultLocationUnit::Millimeters
63     Возвращает EUnit::Millimeters
64   Ветка EDefaultLocationUnit::Centimeters
64     Возвращает EUnit::Centimeters
65   Ветка EDefaultLocationUnit::Meters
65     Возвращает EUnit::Meters
66   Ветка EDefaultLocationUnit::Kilometers
66     Возвращает EUnit::Kilometers
67   Ветка EDefaultLocationUnit::Inches
67     Возвращает EUnit::Inches
68   Ветка EDefaultLocationUnit::Feet
68     Возвращает EUnit::Feet
69   Ветка EDefaultLocationUnit::Yards
69     Возвращает EUnit::Yards
70   Ветка EDefaultLocationUnit::Miles
70     Возвращает EUnit::Miles
71   Ветка default
71     Возвращает EUnit::Centimeters
```

<a id="sym-1132900"></a>

## UEditorProjectAppearanceSettings::UEditorProjectAppearanceSettings

Source/Editor/UnrealEd/Private/Settings/EditorProjectSettings.cpp, строка 75 · function

```
UEditorProjectAppearanceSettings::UEditorProjectAppearanceSettings(const FObjectInitializer & Initializer)
```

AST · строки 75–81

```
76 Инициализирует — : Super(Initializer) , bDisplayUnitsOnComponentTransforms(false) , UnitDisplay_DEPRECATED(EUnitDisplay::Invalid) , DefaultInputUnits_DEPRECATED(EDefaultLocationUnit::Invalid)
80 Пустое тело функции.
```

<a id="sym-1132901"></a>

## UEditorProjectAppearanceSettings::PostEditChangeProperty

Source/Editor/UnrealEd/Private/Settings/EditorProjectSettings.cpp, строка 83 · function

```
void UEditorProjectAppearanceSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 83–147

```
85 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
87 Объявляет — const FName Name = PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None;
89 Объявляет — auto& Settings = FUnitConversion::Settings();
90 Если (Name == GET_MEMBER_NAME_CHECKED(UEditorProjectAppearanceSettings, DistanceUnits))
92   Вызывает Settings.SetDisplayUnits(EUnitType::Distance, DistanceUnits)
94 Иначе
94   Если (Name == GET_MEMBER_NAME_CHECKED(UEditorProjectAppearanceSettings, MassUnits))
96     Вызывает Settings.SetDisplayUnits(EUnitType::Mass, MassUnits)
98   Иначе
98     Если (Name == GET_MEMBER_NAME_CHECKED(UEditorProjectAppearanceSettings, TimeUnits))
100       Вызывает Settings.SetDisplayUnits(EUnitType::Time, TimeUnits)
102     Иначе
102       Если (Name == GET_MEMBER_NAME_CHECKED(UEditorProjectAppearanceSettings, AngleUnits))
104         Вызывает Settings.SetDisplayUnits(EUnitType::Angle, AngleUnits)
106       Иначе
106         Если (Name == GET_MEMBER_NAME_CHECKED(UEditorProjectAppearanceSettings, SpeedUnits))
108           Вызывает Settings.SetDisplayUnits(EUnitType::Speed, SpeedUnits)
110         Иначе
110           Если (Name == GET_MEMBER_NAME_CHECKED(UEditorProjectAppearanceSettings, AngularSpeedUnits))
112             Вызывает Settings.SetDisplayUnits(EUnitType::AngularSpeed, AngularSpeedUnits)
114           Иначе
114             Если (Name == GET_MEMBER_NAME_CHECKED(UEditorProjectAppearanceSettings, AccelerationUnits))
116               Вызывает Settings.SetDisplayUnits(EUnitType::Acceleration, AccelerationUnits)
118             Иначе
118               Если (Name == GET_MEMBER_NAME_CHECKED(UEditorProjectAppearanceSettings, TemperatureUnits))
120                 Вызывает Settings.SetDisplayUnits(EUnitType::Temperature, TemperatureUnits)
122               Иначе
122                 Если (Name == GET_MEMBER_NAME_CHECKED(UEditorProjectAppearanceSettings, ForceUnits))
124                   Вызывает Settings.SetDisplayUnits(EUnitType::Force, ForceUnits)
126                 Иначе
126                   Если (Name == GET_MEMBER_NAME_CHECKED(UEditorProjectAppearanceSettings, TorqueUnits))
128                     Вызывает Settings.SetDisplayUnits(EUnitType::Torque, TorqueUnits)
130                   Иначе
130                     Если (Name == GET_MEMBER_NAME_CHECKED(UEditorProjectAppearanceSettings, ImpulseUnits))
132                       Вызывает Settings.SetDisplayUnits(EUnitType::Impulse, ImpulseUnits)
134                     Иначе
134                       Если (Name == GET_MEMBER_NAME_CHECKED(UEditorProjectAppearanceSettings, PositionalImpulseUnits))
136                         Вызывает Settings.SetDisplayUnits(EUnitType::PositionalImpulse, PositionalImpulseUnits)
138                       Иначе
138                         Если (Name == GET_MEMBER_NAME_CHECKED(UEditorProjectAppearanceSettings, bDisplayUnits))
140                           Вызывает Settings.SetShouldDisplayUnits(bDisplayUnits)
143 Записывает в DefaultInputUnits_DEPRECATED значение EDefaultLocationUnit::Invalid
144 Записывает в UnitDisplay_DEPRECATED значение EUnitDisplay::Invalid
146 Вызывает SaveConfig()
```

<a id="sym-1132902"></a>

## SetupEnumMetaData

Source/Editor/UnrealEd/Private/Settings/EditorProjectSettings.cpp, строка 149 · function

```
void SetupEnumMetaData(UClass * Class,const FName & MemberName,const TCHAR * Values)
```

AST · строки 149–156

```
151 Объявляет — FArrayProperty* Array = CastField<FArrayProperty>(Class->FindPropertyByName(MemberName));
152 Если (Array && Array->Inner)
154   Вызывает Array->Inner->SetMetaData(TEXT("ValidEnumValues"), Values)
```

<a id="sym-1132903"></a>

## UEditorProjectAppearanceSettings::PostInitProperties

Source/Editor/UnrealEd/Private/Settings/EditorProjectSettings.cpp, строка 158 · function

```
void UEditorProjectAppearanceSettings::PostInitProperties()
```

AST · строки 158–194

```
160 Вызывает Super::PostInitProperties()
163 Вызывает SetupEnumMetaData(GetClass(), GET_MEMBER_NAME_CHECKED(UEditorProjectAppearanceSettings, DistanceUnits), TEXT("Micrometers, Millimeters, Centimeters, Meters, Kilometers, Inches, Feet, Yards, Miles"))
164 Вызывает SetupEnumMetaData(GetClass(), GET_MEMBER_NAME_CHECKED(UEditorProjectAppearanceSettings, MassUnits), TEXT("Micrograms, Milligrams, Grams, Kilograms, MetricTons,	Ounces, Pounds, Stones"))
165 Вызывает SetupEnumMetaData(GetClass(), GET_MEMBER_NAME_CHECKED(UEditorProjectAppearanceSettings, TimeUnits), TEXT("Milliseconds, Seconds, Minutes, Hours, Days, Months, Years"))
167 Если (UnitDisplay_DEPRECATED != EUnitDisplay::Invalid)
169   Записывает в bDisplayUnits значение UnitDisplay_DEPRECATED != EUnitDisplay::None
172 Если (DefaultInputUnits_DEPRECATED != EDefaultLocationUnit::Invalid)
174   Вызывает DistanceUnits.Empty()
175   Вызывает DistanceUnits.Add(ConvertDefaultInputUnits(DefaultInputUnits_DEPRECATED))
178 Объявляет — auto& Settings = FUnitConversion::Settings();
180 Вызывает Settings.SetDisplayUnits(EUnitType::Distance, DistanceUnits)
181 Вызывает Settings.SetDisplayUnits(EUnitType::Mass, MassUnits)
182 Вызывает Settings.SetDisplayUnits(EUnitType::Time, TimeUnits)
183 Вызывает Settings.SetDisplayUnits(EUnitType::Angle, AngleUnits)
184 Вызывает Settings.SetDisplayUnits(EUnitType::Speed, SpeedUnits)
185 Вызывает Settings.SetDisplayUnits(EUnitType::AngularSpeed, AngularSpeedUnits)
186 Вызывает Settings.SetDisplayUnits(EUnitType::Acceleration, AccelerationUnits)
187 Вызывает Settings.SetDisplayUnits(EUnitType::Temperature, TemperatureUnits)
188 Вызывает Settings.SetDisplayUnits(EUnitType::Force, ForceUnits)
189 Вызывает Settings.SetDisplayUnits(EUnitType::Torque, TorqueUnits)
190 Вызывает Settings.SetDisplayUnits(EUnitType::Impulse, ImpulseUnits)
191 Вызывает Settings.SetDisplayUnits(EUnitType::PositionalImpulse, PositionalImpulseUnits)
193 Вызывает Settings.SetShouldDisplayUnits(bDisplayUnits)
```

<a id="sym-1132904"></a>

## ULevelEditor2DSettings::ULevelEditor2DSettings

Source/Editor/UnrealEd/Private/Settings/EditorProjectSettings.cpp, строка 200 · function

```
ULevelEditor2DSettings::ULevelEditor2DSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 200–207

```
201 Инициализирует — : Super(ObjectInitializer) , SnapAxis(ELevelEditor2DAxis::Y)
204 Вызывает SnapLayers.Emplace(TEXT("Foreground"), 100.0f)
205 Вызывает SnapLayers.Emplace(TEXT("Default"), 0.0f)
206 Вызывает SnapLayers.Emplace(TEXT("Background"), -100.0f)
```

<a id="sym-1132905"></a>

## ULevelEditor2DSettings::PostEditChangeProperty

Source/Editor/UnrealEd/Private/Settings/EditorProjectSettings.cpp, строка 209 · function

```
void ULevelEditor2DSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 209–215

```
212 Вызывает SnapLayers.Sort([](const FMode2DLayer& LHS, const FMode2DLayer& RHS){ return LHS.Depth > RHS.Depth; })
214 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1132906"></a>

## ULevelEditor2DSettings::PostEditChangeProperty::__anon0914bbe40102

Source/Editor/UnrealEd/Private/Settings/EditorProjectSettings.cpp, строка 212 · function

```
ULevelEditor2DSettings::PostEditChangeProperty::__anon0914bbe40102(const FMode2DLayer& LHS, const FMode2DLayer& RHS)
```

Лямбда AST · строки 212–212

```
212 Захват лямбды — []
212 Возвращает LHS.Depth > RHS.Depth
```

<a id="sym-1132907"></a>

## ULevelEditorProjectSettings::ULevelEditorProjectSettings

Source/Editor/UnrealEd/Private/Settings/EditorProjectSettings.cpp, строка 220 · function

```
ULevelEditorProjectSettings::ULevelEditorProjectSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 220–224

```
221 Инициализирует — : Super(ObjectInitializer) , bEnableViewportSMInstanceSelection(true)
223 Пустое тело функции.
```

<a id="sym-1132908"></a>

## ULevelEditorProjectSettings::PostInitProperties

Source/Editor/UnrealEd/Private/Settings/EditorProjectSettings.cpp, строка 226 · function

```
void ULevelEditorProjectSettings::PostInitProperties()
```

AST · строки 226–233

```
228 Вызывает Super::PostInitProperties()
229 Если (FProperty* EnableSMInstanceSelectionProperty = GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(ULevelEditorProjectSettings, bEnableViewportSMInstanceSelection)))
231   Вызывает ExportValuesToConsoleVariables(EnableSMInstanceSelectionProperty)
```

<a id="sym-1132909"></a>

## ULevelEditorProjectSettings::PostEditChangeProperty

Source/Editor/UnrealEd/Private/Settings/EditorProjectSettings.cpp, строка 235 · function

```
void ULevelEditorProjectSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 235–243

```
237 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
238 Если (!PropertyChangedEvent.Property)
240   Завершает вызов без значения
242 Вызывает ExportValuesToConsoleVariables(PropertyChangedEvent.Property)
```

<a id="sym-1132910"></a>

## UEditorPerformanceProjectSettings::UEditorPerformanceProjectSettings

Source/Editor/UnrealEd/Private/Settings/EditorProjectSettings.cpp, строка 249 · function

```
UEditorPerformanceProjectSettings::UEditorPerformanceProjectSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 249–260

```
250 Инициализирует — : Super(ObjectInitializer) , RealtimeScreenPercentageMode(EScreenPercentageMode::BasedOnDisplayResolution) , MobileScreenPercentageMode(EScreenPercentageMode::BasedOnDPIScale) , VRScreenPercentageMode(EScreenPercentageMode::Manual) , PathTracerScreenPercentageMode(EScreenPercentageMode::Manual) , NonRealtimeScreenPercentageMode(EScreenPercentageMode::BasedOnDPIScale) , ManualScreenPercentage(100.0f) , MinViewportRenderingResolution(720) , MaxViewportRenderingResolution(2160)
259 Пустое тело функции.
```

<a id="sym-1132911"></a>

## UEditorPerformanceProjectSettings::PostInitProperties

Source/Editor/UnrealEd/Private/Settings/EditorProjectSettings.cpp, строка 262 · function

```
void UEditorPerformanceProjectSettings::PostInitProperties()
```

AST · строки 262–266

```
264 Вызывает Super::PostInitProperties()
265 Вызывает ExportResolutionValuesToConsoleVariables()
```

<a id="sym-1132912"></a>

## UEditorPerformanceProjectSettings::PostEditChangeProperty

Source/Editor/UnrealEd/Private/Settings/EditorProjectSettings.cpp, строка 268 · function

```
void UEditorPerformanceProjectSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 268–291

```
270 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
271 Если (!PropertyChangedEvent.Property)
273   Завершает вызов без значения
276 Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UEditorPerformanceProjectSettings, RealtimeScreenPercentageMode) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UEditorPerformanceProjectSettings, MobileScreenPercentageMode) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UEditorPerformanceProjectSettings, VRScreenPercentageMode) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UEditorPerformanceProjectSettings, PathTracerScreenPercentageMode) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UEditorPerformanceProjectSettings, NonRealtimeScreenPercentageMode) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UEditorPerformanceProjectSettings, ManualScreenPercentage) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UEditorPerformanceProjectSettings, MinViewportRenderingResolution) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UEditorPerformanceProjectSettings, MaxViewportRenderingResolution))
285   Вызывает ExportResolutionValuesToConsoleVariables()
287 Иначе
289   Вызывает ExportValuesToConsoleVariables(PropertyChangedEvent.Property)
```

<a id="sym-1132913"></a>

## UEditorPerformanceProjectSettings::ExportResolutionValuesToConsoleVariables

Source/Editor/UnrealEd/Private/Settings/EditorProjectSettings.cpp, строка 294 · function

```
void UEditorPerformanceProjectSettings::ExportResolutionValuesToConsoleVariables()
```

AST · строки 294–371

```
298 Объявляет — const UEditorPerformanceProjectSettings* EditorProjectSettings = GetDefault<UEditorPerformanceProjectSettings>();
300 Вызывает CVarEditorViewportDefaultScreenPercentageMode->Set(int32(EditorProjectSettings->RealtimeScreenPercentageMode), ECVF_SetByProjectSetting)
301 Вызывает CVarEditorViewportDefaultMobileScreenPercentageMode->Set(int32(EditorProjectSettings->MobileScreenPercentageMode), ECVF_SetByProjectSetting)
302 Вызывает CVarEditorViewportDefaultVRScreenPercentageMode->Set(int32(EditorProjectSettings->VRScreenPercentageMode), ECVF_SetByProjectSetting)
303 Вызывает CVarEditorViewportDefaultPathTracerScreenPercentageMode->Set(int32(EditorProjectSettings->PathTracerScreenPercentageMode), ECVF_SetByProjectSetting)
304 Вызывает CVarEditorViewportNonRealtimeDefaultScreenPercentageMode->Set(int32(EditorProjectSettings->NonRealtimeScreenPercentageMode), ECVF_SetByProjectSetting)
305 Вызывает CVarEditorViewportDefaultScreenPercentage->Set(EditorProjectSettings->ManualScreenPercentage, ECVF_SetByProjectSetting)
306 Вызывает CVarEditorViewportDefaultMinRenderingResolution->Set(EditorProjectSettings->MinViewportRenderingResolution, ECVF_SetByProjectSetting)
307 Вызывает CVarEditorViewportDefaultMaxRenderingResolution->Set(EditorProjectSettings->MaxViewportRenderingResolution, ECVF_SetByProjectSetting)
313 Объявляет — const UEditorPerformanceSettings* EditorUserSettings = GetDefault<UEditorPerformanceSettings>();
316 Объявляет — auto OverrideCVarModeWithEditorUserSettings = [](TAutoConsoleVariable<int32>& CVar, EEditorUserScreenPercentageModeOverride EditorUserSettings) { if (EditorUserSettings == EEditorUserScreenPercentageModeOverride::Manual) { CVar->Set(int32(EScreenPercentageMode::Manual), ECVF_SetByProjectSetting); } else if (EditorUserSettings == EEditorUserScreenPercentageModeOverride::BasedOnDisplayResolution) { CVar->Set(int32(EScreenPercentageMode::BasedOnDisplayResolution), ECVF_SetByProjectSetting); } else if (EditorUserSettings == EEditorUserScreenPercentageModeOverride::BasedOnDPIScale) { CVar->Set(int32(EScreenPercentageMode::BasedOnDPIScale), ECVF_SetByProjectSetting); } };
332 Вызывает OverrideCVarModeWithEditorUserSettings(CVarEditorViewportDefaultScreenPercentageMode, EditorUserSettings->RealtimeScreenPercentageMode)
333 Вызывает OverrideCVarModeWithEditorUserSettings(CVarEditorViewportDefaultMobileScreenPercentageMode, EditorUserSettings->MobileScreenPercentageMode)
334 Вызывает OverrideCVarModeWithEditorUserSettings(CVarEditorViewportDefaultVRScreenPercentageMode, EditorUserSettings->VRScreenPercentageMode)
335 Вызывает OverrideCVarModeWithEditorUserSettings(CVarEditorViewportDefaultPathTracerScreenPercentageMode, EditorUserSettings->PathTracerScreenPercentageMode)
336 Вызывает OverrideCVarModeWithEditorUserSettings(CVarEditorViewportNonRealtimeDefaultScreenPercentageMode, EditorUserSettings->NonRealtimeScreenPercentageMode)
338 Если (EditorUserSettings->bOverrideManualScreenPercentage)
340   Вызывает CVarEditorViewportDefaultScreenPercentage->Set(EditorUserSettings->ManualScreenPercentage, ECVF_SetByProjectSetting)
343 Если (EditorUserSettings->bOverrideMinViewportRenderingResolution)
345   Вызывает CVarEditorViewportDefaultMinRenderingResolution->Set(EditorUserSettings->MinViewportRenderingResolution, ECVF_SetByProjectSetting)
348 Если (EditorUserSettings->bOverrideMaxViewportRenderingResolution)
350   Вызывает CVarEditorViewportDefaultMaxRenderingResolution->Set(EditorUserSettings->MaxViewportRenderingResolution, ECVF_SetByProjectSetting)
355 Если (GEngine && GEditor)
357   Перебор — for (FEditorViewportClient* Client : GEditor->GetAllViewportClients())
359     Если (Client)
361       Вызывает Client->RequestUpdateDPIScale()
362       Вызывает Client->Invalidate()
366   Если (GEngine->GameViewport)
368     Вызывает GEngine->GameViewport->RequestUpdateDPIScale()
```

<a id="sym-1132914"></a>

## UEditorPerformanceProjectSettings::ExportResolutionValuesToConsoleVariables::__anon0914bbe40202

Source/Editor/UnrealEd/Private/Settings/EditorProjectSettings.cpp, строка 317 · function

```
UEditorPerformanceProjectSettings::ExportResolutionValuesToConsoleVariables::__anon0914bbe40202(TAutoConsoleVariable<int32>& CVar, EEditorUserScreenPercentageModeOverride EditorUserSettings)
```

Лямбда AST · строки 317–330

```
316 Захват лямбды — []
318 Если (EditorUserSettings == EEditorUserScreenPercentageModeOverride::Manual)
320   Вызывает CVar->Set(int32(EScreenPercentageMode::Manual), ECVF_SetByProjectSetting)
322 Иначе
322   Если (EditorUserSettings == EEditorUserScreenPercentageModeOverride::BasedOnDisplayResolution)
324     Вызывает CVar->Set(int32(EScreenPercentageMode::BasedOnDisplayResolution), ECVF_SetByProjectSetting)
326   Иначе
326     Если (EditorUserSettings == EEditorUserScreenPercentageModeOverride::BasedOnDPIScale)
328       Вызывает CVar->Set(int32(EScreenPercentageMode::BasedOnDPIScale), ECVF_SetByProjectSetting)
```

<a id="sym-1132915"></a>

## UEditorSettings::UEditorSettings

Source/Editor/UnrealEd/Private/Settings/EditorSettings.cpp, строка 24 · function

```
UEditorSettings::UEditorSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 24–44

```
25 Инициализирует — : Super(ObjectInitializer)
27 Записывает в AutoScalabilityWorkScaleAmount значение 1
30 Записывает в GlobalLocalDDCPath.Path значение FPlatformMisc::GetEnvironmentVariable(TEXT("UE-LocalDataCachePath"))
31 Записывает в GlobalSharedDDCPath.Path значение FPlatformMisc::GetEnvironmentVariable(TEXT("UE-SharedDataCachePath"))
32 Записывает в GlobalS3DDCPath.Path значение FPlatformMisc::GetEnvironmentVariable(TEXT("UE-S3DataCachePath"))
35 Вызывает FPlatformMisc::GetStoredValue(TEXT("Epic Games"), TEXT("GlobalDataCachePath"), TEXT("UE-LocalDataCachePath"), GlobalLocalDDCPath.Path)
36 Вызывает FPlatformMisc::GetStoredValue(TEXT("Epic Games"), TEXT("GlobalDataCachePath"), TEXT("UE-SharedDataCachePath"), GlobalSharedDDCPath.Path)
37 Вызывает FPlatformMisc::GetStoredValue(TEXT("Epic Games"), TEXT("GlobalDataCachePath"), TEXT("UE-S3DataCachePath"), GlobalS3DDCPath.Path)
39 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::TryGet();
40 Если (DesktopPlatform != nullptr)
42   Вызывает DesktopPlatform->GetHordeUrl(HordeUrl)
```

<a id="sym-1132916"></a>

## UEditorSettings::CanEditChange

Source/Editor/UnrealEd/Private/Settings/EditorSettings.cpp, строка 46 · function

```
bool UEditorSettings::CanEditChange(const FProperty * InProperty) const
```

AST · строки 46–58

```
48 Если (InProperty->GetFName().IsEqual(GET_MEMBER_NAME_CHECKED(UEditorSettings, bEnableS3DDC)))
50   Объявляет — bool bValue = false;
51   Если (!GConfig->GetBool(TEXT("EditorSettings"), TEXT("bShowEnableS3DDC"), bValue, GEditorIni) || !bValue)
53     Возвращает false
57 Возвращает Super::CanEditChange(InProperty)
```

<a id="sym-1132917"></a>

## UEditorSettings::PostEditChangeProperty

Source/Editor/UnrealEd/Private/Settings/EditorSettings.cpp, строка 60 · function

```
void UEditorSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST с фрагментами · строки 60–139

```
62 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
64 Объявляет — FProperty* PropertyThatChanged = PropertyChangedEvent.MemberProperty;
65 Объявляет — const FName PropertyName = PropertyThatChanged ? PropertyThatChanged->GetFName() : NAME_None;
67 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FName DeprecatedName = GET_MEMBER_NAME_CHECKED(UEditorSettings, bLoadTheMostRecentlyLoadedProjectAtStartup);
69 Если (PropertyName == DeprecatedName)
71   Объявляет — const FString& AutoLoadProjectFileName = IProjectManager::Get().GetAutoLoadProjectFileName();
72   Если ( bLoadTheMostRecentlyLoadedProjectAtStartup )
75     Вызывает FFileHelper::SaveStringToFile(FPaths::GetProjectFilePath(), *AutoLoadProjectFileName)
77   Иначе
80     Вызывает IFileManager::Get().Delete(*AutoLoadProjectFileName)
84   Вызывает OnMostRecentProjectSettingChanged().Broadcast(bLoadTheMostRecentlyLoadedProjectAtStartup)
86 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS else if (PropertyName == GET_MEMBER_NAME_CHECKED(UEditorSettings, GlobalLocalDDCPath))
89 Если (GlobalLocalDDCPath.Path.IsEmpty())
91   Вызывает FPlatformMisc::DeleteStoredValue(TEXT("Epic Games"), TEXT("GlobalDataCachePath"), TEXT("UE-LocalDataCachePath"))
94   Записывает в GlobalLocalDDCPath.Path значение FPlatformMisc::GetEnvironmentVariable(TEXT("UE-LocalDataCachePath"))
96 Иначе
98   Вызывает FPlatformMisc::SetStoredValue(TEXT("Epic Games"), TEXT("GlobalDataCachePath"), TEXT("UE-LocalDataCachePath"), GlobalLocalDDCPath.Path)
101 Объявляет — else if (PropertyName == GET_MEMBER_NAME_CHECKED(UEditorSettings, GlobalSharedDDCPath))
103 Если (GlobalSharedDDCPath.Path.IsEmpty())
105   Вызывает FPlatformMisc::DeleteStoredValue(TEXT("Epic Games"), TEXT("GlobalDataCachePath"), TEXT("UE-SharedDataCachePath"))
108   Записывает в GlobalSharedDDCPath.Path значение FPlatformMisc::GetEnvironmentVariable(TEXT("UE-SharedDataCachePath"))
110 Иначе
112   Вызывает FPlatformMisc::SetStoredValue(TEXT("Epic Games"), TEXT("GlobalDataCachePath"), TEXT("UE-SharedDataCachePath"), GlobalSharedDDCPath.Path)
115 Объявляет — else if (PropertyName == GET_MEMBER_NAME_CHECKED(UEditorSettings, GlobalS3DDCPath))
117 Если (GlobalS3DDCPath.Path.IsEmpty())
119   Вызывает FPlatformMisc::DeleteStoredValue(TEXT("Epic Games"), TEXT("GlobalDataCachePath"), TEXT("UE-S3DataCachePath"))
122   Записывает в GlobalS3DDCPath.Path значение FPlatformMisc::GetEnvironmentVariable(TEXT("UE-S3DataCachePath"))
124 Иначе
126   Вызывает FPlatformMisc::SetStoredValue(TEXT("Epic Games"), TEXT("GlobalDataCachePath"), TEXT("UE-S3DataCachePath"), GlobalS3DDCPath.Path)
129 Объявляет — else if (PropertyName == GET_MEMBER_NAME_CHECKED(UEditorSettings, HordeUrl))
131 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::TryGet();
132 Если (DesktopPlatform != nullptr)
134   Вызывает DesktopPlatform->SetHordeUrl(HordeUrl)
138 Вызывает SaveConfig(CPF_Config)
```

<a id="sym-1132918"></a>

## UEditorSettings::LoadScalabilityBenchmark

Source/Editor/UnrealEd/Private/Settings/EditorSettings.cpp, строка 141 · function

```
void UEditorSettings::LoadScalabilityBenchmark()
```

AST · строки 141–165

```
143 Вызывает check(!GEditorSettingsIni.IsEmpty())
145 Объявляет — const TCHAR* Section = TEXT("EngineBenchmarkResult");
147 Объявляет — Scalability::FQualityLevels Temporary;
149 Если (IsScalabilityBenchmarkValid())
151   Вызывает GConfig->GetFloat(Section, TEXT("ResolutionQuality"), Temporary.ResolutionQuality, GEditorSettingsIni)
152   Вызывает GConfig->GetInt(Section, TEXT("ViewDistanceQuality"), Temporary.ViewDistanceQuality, GEditorSettingsIni)
153   Вызывает GConfig->GetInt(Section, TEXT("AntiAliasingQuality"), Temporary.AntiAliasingQuality, GEditorSettingsIni)
154   Вызывает GConfig->GetInt(Section, TEXT("ShadowQuality"), Temporary.ShadowQuality, GEditorSettingsIni)
155   Вызывает GConfig->GetInt(Section, TEXT("GlobalIlluminationQuality"), Temporary.GlobalIlluminationQuality, GEditorSettingsIni)
156   Вызывает GConfig->GetInt(Section, TEXT("ReflectionQuality"), Temporary.ReflectionQuality, GEditorSettingsIni)
157   Вызывает GConfig->GetInt(Section, TEXT("PostProcessQuality"), Temporary.PostProcessQuality, GEditorSettingsIni)
158   Вызывает GConfig->GetInt(Section, TEXT("TextureQuality"), Temporary.TextureQuality, GEditorSettingsIni)
159   Вызывает GConfig->GetInt(Section, TEXT("EffectsQuality"), Temporary.EffectsQuality, GEditorSettingsIni)
160   Вызывает GConfig->GetInt(Section, TEXT("FoliageQuality"), Temporary.FoliageQuality, GEditorSettingsIni)
161   Вызывает GConfig->GetInt(Section, TEXT("ShadingQuality"), Temporary.ShadingQuality, GEditorSettingsIni)
162   Вызывает GConfig->GetInt(Section, TEXT("LandscapeQuality"), Temporary.LandscapeQuality, GEditorSettingsIni)
163   Записывает в EngineBenchmarkResult значение Temporary
```

<a id="sym-1132919"></a>

## UEditorSettings::AutoApplyScalabilityBenchmark

Source/Editor/UnrealEd/Private/Settings/EditorSettings.cpp, строка 167 · function

```
void UEditorSettings::AutoApplyScalabilityBenchmark()
```

AST · строки 167–193

```
169 Объявляет — const TCHAR* Section = TEXT("EngineBenchmarkResult");
171 Объявляет — FScopedSlowTask SlowTask(0, NSLOCTEXT("UnrealEd", "RunningEngineBenchmark", "Running engine benchmark..."));
172 Вызывает SlowTask.MakeDialog()
175 Объявляет — Scalability::FQualityLevels Temporary = Scalability::BenchmarkQualityLevels(AutoScalabilityWorkScaleAmount);
177 Вызывает GConfig->SetBool(Section, TEXT("Valid"), true, GEditorSettingsIni)
178 Вызывает GConfig->SetFloat(Section, TEXT("ResolutionQuality"), Temporary.ResolutionQuality, GEditorSettingsIni)
179 Вызывает GConfig->SetInt(Section, TEXT("ViewDistanceQuality"), Temporary.ViewDistanceQuality, GEditorSettingsIni)
180 Вызывает GConfig->SetInt(Section, TEXT("AntiAliasingQuality"), Temporary.AntiAliasingQuality, GEditorSettingsIni)
181 Вызывает GConfig->SetInt(Section, TEXT("ShadowQuality"), Temporary.ShadowQuality, GEditorSettingsIni)
182 Вызывает GConfig->SetInt(Section, TEXT("GlobalIlluminationQuality"), Temporary.GlobalIlluminationQuality, GEditorSettingsIni)
183 Вызывает GConfig->SetInt(Section, TEXT("ReflectionQuality"), Temporary.ReflectionQuality, GEditorSettingsIni)
184 Вызывает GConfig->SetInt(Section, TEXT("PostProcessQuality"), Temporary.PostProcessQuality, GEditorSettingsIni)
185 Вызывает GConfig->SetInt(Section, TEXT("TextureQuality"), Temporary.TextureQuality, GEditorSettingsIni)
186 Вызывает GConfig->SetInt(Section, TEXT("EffectsQuality"), Temporary.EffectsQuality, GEditorSettingsIni)
187 Вызывает GConfig->SetInt(Section, TEXT("FoliageQuality"), Temporary.FoliageQuality, GEditorSettingsIni)
188 Вызывает GConfig->SetInt(Section, TEXT("ShadingQuality"), Temporary.ShadingQuality, GEditorSettingsIni)
189 Вызывает GConfig->SetInt(Section, TEXT("LandscapeQuality"), Temporary.LandscapeQuality, GEditorSettingsIni)
191 Вызывает Scalability::SetQualityLevels(Temporary)
192 Вызывает Scalability::SaveState(GEditorSettingsIni)
```

<a id="sym-1132920"></a>

## UEditorSettings::IsScalabilityBenchmarkValid

Source/Editor/UnrealEd/Private/Settings/EditorSettings.cpp, строка 195 · function

```
bool UEditorSettings::IsScalabilityBenchmarkValid() const
```

AST · строки 195–203

```
197 Объявляет — const TCHAR* Section = TEXT("EngineBenchmarkResult");
199 Объявляет — bool bIsValid = false;
200 Вызывает GConfig->GetBool(Section, TEXT("Valid"), bIsValid, GEditorSettingsIni)
202 Возвращает bIsValid
```

<a id="sym-1132921"></a>

## UEditorStyleSettings::UEditorStyleSettings

Source/Editor/UnrealEd/Private/Settings/EditorStyleClasses.cpp, строка 25 · function

```
UEditorStyleSettings::UEditorStyleSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 25–57

```
26 Инициализирует — : Super(ObjectInitializer) , AdditionalSelectionColors{ FStyleColors::AccentBlue.GetSpecifiedColor(), FStyleColors::AccentPurple.GetSpecifiedColor(), FStyleColors::AccentPink.GetSpecifiedColor(), FStyleColors::AccentRed.GetSpecifiedColor(), FStyleColors::AccentYellow.GetSpecifiedColor(), FStyleColors::AccentGreen.GetSpecifiedColor(), } , ViewportToolOverlayColor(FLinearColor::White)
37 Записывает в bEnableUserEditorLayoutManagement значение true
39 Записывает в SelectionColor значение FLinearColor(0.828f, 0.364f, 0.003f)
41 Записывает в EditorWindowBackgroundColor значение FLinearColor::White
43 Записывает в AssetEditorOpenLocation значение EAssetEditorOpenLocation::Default
44 Записывает в bEnableColorizedEditorTabs значение true
46 Записывает в bUseGrid значение true
47 Записывает в bAntiAliasGrid значение true
49 Записывает в RegularColor значение FLinearColor(0.024f, 0.024f, 0.024f)
50 Записывает в RuleColor значение FLinearColor(0.010f, 0.010f, 0.010f)
51 Записывает в CenterColor значение FLinearColor(0.005f, 0.005f, 0.005f)
53 Записывает в GridSnapSize значение 16
55 Записывает в bShowFriendlyNames значение true
56 Записывает в bShowNativeComponentNames значение true
```

<a id="sym-1132922"></a>

## UEditorStyleSettings::Init

Source/Editor/UnrealEd/Private/Settings/EditorStyleClasses.cpp, строка 59 · function

```
void UEditorStyleSettings::Init()
```

AST · строки 59–81

```
62 Если (CurrentAppliedTheme.IsValid())
64   Вызывает USlateThemeManager::Get().ApplyTheme(CurrentAppliedTheme)
67 Иначе
69   Записывает в CurrentAppliedTheme значение USlateThemeManager::Get().GetCurrentThemeID()
70   Вызывает SaveConfig()
73 Если (FSlateApplication::IsInitialized())
75   Вызывает FSlateApplication::Get().SetApplicationScale(ApplicationScale)
79 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("EnableHighDPIAwareness"));
80 Записывает в bEnableHighDPIAwareness значение CVar->GetInt() != 0
```

<a id="sym-1132923"></a>

## UEditorStyleSettings::GetSubduedSelectionColor

Source/Editor/UnrealEd/Private/Settings/EditorStyleClasses.cpp, строка 83 · function

```
FLinearColor UEditorStyleSettings::GetSubduedSelectionColor() const
```

AST · строки 83–90

```
85 Объявляет — FLinearColor SubduedSelectionColor = SelectionColor.LinearRGBToHSV();
86 Обновляет SubduedSelectionColor.G операцией *= с 0.55f
87 Обновляет SubduedSelectionColor.B операцией *= с 0.8f
89 Возвращает SubduedSelectionColor.HSVToLinearRGB()
```

<a id="sym-1132924"></a>

## UEditorStyleSettings::PostEditChangeProperty

Source/Editor/UnrealEd/Private/Settings/EditorStyleClasses.cpp, строка 92 · function

```
void UEditorStyleSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 92–100

```
94 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
96 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
97 Вызывает OnPropertyChanged(PropertyName)
99 Вызывает SettingChangedEvent.Broadcast(PropertyName)
```

<a id="sym-1132925"></a>

## UEditorStyleSettings::OnImportBegin

Source/Editor/UnrealEd/Private/Settings/EditorStyleClasses.cpp, строка 102 · function

```
bool UEditorStyleSettings::OnImportBegin(const FString & ImportFromPath)
```

AST · строки 102–116

```
104 Вызывает LoadConfig(GetClass(), *ImportFromPath, UE::LCPF_PropagateToInstances)
108 Если (!USlateThemeManager::Get().DoesThemeExist(CurrentAppliedTheme))
110   Вызывает FEditorStyleSettingsCustomization::PromptToImportTheme(ImportFromPath)
113 Вызывает OnPropertyChanged(NAME_None)
115 Возвращает true
```

<a id="sym-1132926"></a>

## UEditorStyleSettings::OnPropertyChanged

Source/Editor/UnrealEd/Private/Settings/EditorStyleClasses.cpp, строка 118 · function

```
void UEditorStyleSettings::OnPropertyChanged(FName InPropertyName)
```

AST · строки 118–135

```
121 Если (InPropertyName.IsNone() || InPropertyName == GET_MEMBER_NAME_CHECKED(UEditorStyleSettings, bEnableHighDPIAwareness))
123   Вызывает GConfig->SetBool(TEXT("HDPI"), TEXT("EnableHighDPIAwareness"), bEnableHighDPIAwareness, GEditorSettingsIni)
126 Если (InPropertyName.IsNone() || InPropertyName == GET_MEMBER_NAME_CHECKED(UEditorStyleSettings, ApplicationScale))
128   Если (FSlateApplication::IsInitialized())
130     Вызывает FSlateApplication::Get().SetApplicationScale(ApplicationScale)
134 Вызывает SaveConfig()
```

<a id="sym-1132927"></a>

## UEditorStyleSettings::OnExportBegin

Source/Editor/UnrealEd/Private/Settings/EditorStyleClasses.cpp, строка 137 · function

```
bool UEditorStyleSettings::OnExportBegin(const FString & ExportToPath)
```

AST · строки 137–156

```
139 Вызывает SaveConfig(CPF_Config, *ExportToPath)
140 Если (!IPlatformFile::GetPlatformPhysical().FileExists(*ExportToPath))
142   Возвращает false
145 Объявляет — const FStyleTheme& CurrentTheme = USlateThemeManager::Get().GetCurrentTheme();
147 Объявляет — FString PathPart;
148 Объявляет — FString Extension;
149 Объявляет — FString FilenameWithoutExtension;
150 Вызывает FPaths::Split(ExportToPath, PathPart, FilenameWithoutExtension, Extension)
152 Объявляет — const FString DestinationPath = PathPart / CurrentTheme.DisplayName.ToString() + TEXT(".json");
155 Возвращает USlateThemeManager::Get().ExportCurrentThemeTo(DestinationPath)
```

<a id="sym-1132928"></a>

## SThemeEditor::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 38 · function

```
SThemeEditor::SLATE_BEGIN_ARGS(SThemeEditor)
```

AST · строки 38–39

```
39 Пустое тело функции.
```

<a id="sym-1132929"></a>

## SThemeEditor::SLATE_EVENT

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 40 · prototype

```
SThemeEditor::SLATE_EVENT(FOnThemeEditorClosed,OnThemeEditorClosed)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-1132930"></a>

## SThemeEditor::Construct

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 44 · function

```
void SThemeEditor::Construct(const FArguments & InArgs,TSharedRef<SWindow> InParentWindow)
```

AST · строки 44–162

```
46 Записывает в OnThemeEditorClosed значение InArgs._OnThemeEditorClosed
48 Записывает в ParentWindow значение InParentWindow
49 Вызывает InParentWindow->SetOnWindowClosed(FOnWindowClosed::CreateSP(this, &SThemeEditor::OnParentWindowClosed))
51 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
53 Объявляет — FDetailsViewArgs DetailsViewArgs;
54 Записывает в DetailsViewArgs.bAllowSearch значение false
55 Записывает в DetailsViewArgs.bShowOptions значение false
56 Записывает в DetailsViewArgs.bHideSelectionTip значение true
57 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
59 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
61 Вызывает DetailsView->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateLambda([](const FPropertyAndParent& PropertyAndParent) { static const FName CurrentThemeIdName("CurrentThemeId"); return PropertyAndParent.Property.GetFName() != CurrentThemeIdName; }) )
69 Вызывает DetailsView->SetObject(&USlateThemeManager::Get())
70 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(6.0f, 3.0f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.6f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(5.0f, 2.0f) [ SNew(STextBlock) .Text(LOCTEXT("ThemeName", "Name")) ] + SHorizontalBox::Slot() .FillWidth(2.0f) .VAlign(VAlign_Center) .Padding(5.0f, 2.0f) [ SAssignNew(EditableThemeName, SEditableTextBox) .Text(this, &SThemeEditor::GetThemeName) .OnTextChanged(this, &SThemeEditor::OnThemeNameChanged) .OnTextCommitted(this, &SThemeEditor::OnThemeNameCommitted) .SelectAllTextWhenFocused(true) //.IsReadOnly(true) ] ] /*+ SVerticalBox::Slot() .Padding(6.0f, 3.0f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.6f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(5.0f, 2.0f) [ SNew(STextBlock) .Text(LOCTEXT("ThemeDescription", "Description")) ] + SHorizontalBox::Slot() .FillWidth(2.0f) .VAlign(VAlign_Center) .Padding(5.0f, 2.0f) [ SNew(SEditableTextBox) .Text(FText::FromString("Test Theme Description")) .IsReadOnly(true) ] ]*/ + SVerticalBox::Slot() .Padding(6.0f, 3.0f) [ DetailsView ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(6.0f, 3.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Bottom) .Padding(4, 3) [ SNew(SPrimaryButton) .Text(LOCTEXT("SaveThemeButton", "Save")) .OnClicked(this, &SThemeEditor::OnSaveClicked) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Bottom) .Padding(4, 3) [ SNew(SButton) .Text(LOCTEXT("CancelThemeEditingButton", "Cancel")) .OnClicked(this, &SThemeEditor::OnCancelClicked) ] ] ] ]
```

<a id="sym-1132931"></a>

## SThemeEditor::Construct::__anon62335c370102

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 62 · function

```
SThemeEditor::Construct::__anon62335c370102(const FPropertyAndParent& PropertyAndParent)
```

Лямбда AST · строки 62–66

```
61 Захват лямбды — []
63 Объявляет — static const FName CurrentThemeIdName("CurrentThemeId");
65 Возвращает PropertyAndParent.Property.GetFName() != CurrentThemeIdName
```

<a id="sym-1132932"></a>

## SThemeEditor::GetThemeName

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 165 · function

```
FText SThemeEditor::GetThemeName() const
```

AST · строки 165–168

```
167 Возвращает USlateThemeManager::Get().GetCurrentTheme().DisplayName
```

<a id="sym-1132933"></a>

## SThemeEditor::ValidateThemeName

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 171 · function

```
bool SThemeEditor::ValidateThemeName(const FText & ThemeName)
```

AST · строки 171–195

```
173 Объявляет — FText OutErrorMessage;
174 Объявляет — const TArray<FStyleTheme> ThemeOptions = USlateThemeManager::Get().GetThemes();
176 Если (ThemeName.IsEmpty())
178   Записывает в OutErrorMessage значение LOCTEXT("ThemeNameEmpty", "The theme name cannot be empty.")
179   Вызывает EditableThemeName->SetError(OutErrorMessage)
180   Возвращает false
183 Перебор — for (const FStyleTheme& Theme : ThemeOptions)
186   Если (Theme.DisplayName.EqualTo(ThemeName) && !CurrentActiveThemeDisplayName.Equals(ThemeName.ToString()))
188     Записывает в OutErrorMessage значение FText::Format(LOCTEXT("RenameThemeAlreadyExists", "A theme already exists with the name '{0}'."), ThemeName)
189     Вызывает EditableThemeName->SetError(OutErrorMessage)
190     Возвращает false
193 Вызывает EditableThemeName->SetError(FText::GetEmpty())
194 Возвращает true
```

<a id="sym-1132934"></a>

## SThemeEditor::OnThemeNameChanged

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 197 · function

```
void SThemeEditor::OnThemeNameChanged(const FText & NewName)
```

Передаёт управление ValidateThemeName с аргументами NewName. Сам вызов записан как отдельная инструкция.

AST · строки 197–201

```
200 Вызывает ValidateThemeName(NewName)
```

<a id="sym-1132935"></a>

## SThemeEditor::OnThemeNameCommitted

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 203 · function

```
void SThemeEditor::OnThemeNameCommitted(const FText & NewName,ETextCommit::Type=ETextCommit::Default)
```

AST · строки 203–215

```
205 Если (!ValidateThemeName(NewName))
207   Объявляет — const FText OriginalTheme = FText::FromString(OriginalThemeName);
208   Вызывает EditableThemeName->SetText(OriginalTheme)
209   Вызывает EditableThemeName->SetError(FText::GetEmpty())
211 Иначе
213   Вызывает EditableThemeName->SetText(NewName)
```

<a id="sym-1132936"></a>

## SThemeEditor::OnSaveClicked

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 217 · function

```
FReply SThemeEditor::OnSaveClicked()
```

AST · строки 217–264

```
219 Объявляет — FString Filename;
220 Объявляет — bool bSuccess = true;
221 Объявляет — FString PreviousFilename;
223 Объявляет — const FStyleTheme& Theme = USlateThemeManager::Get().GetCurrentTheme();
226 Если (!ValidateThemeName(EditableThemeName->GetText()))
228   Записывает в bSuccess значение false
231 Иначе
231   Если (Theme.Filename.IsEmpty())
234     Вызывает USlateThemeManager::Get().SetCurrentThemeDisplayName(EditableThemeName->GetText())
235     Записывает в Filename значение USlateThemeManager::Get().GetUserThemeDir() / Theme.DisplayName.ToString() + TEXT(".json")
236     Вызывает EditableThemeName->SetError(FText::GetEmpty())
239   Иначе
242     Записывает в PreviousFilename значение Theme.Filename
243     Вызывает USlateThemeManager::Get().SetCurrentThemeDisplayName(EditableThemeName->GetText())
244     Записывает в Filename значение USlateThemeManager::Get().GetUserThemeDir() / Theme.DisplayName.ToString() + TEXT(".json")
245     Вызывает EditableThemeName->SetError(FText::GetEmpty())
248 Если (!Filename.IsEmpty() && bSuccess)
250   Вызывает USlateThemeManager::Get().SaveCurrentThemeAs(Filename)
252   Если (!PreviousFilename.IsEmpty() && !PreviousFilename.Equals(Filename))
254     Вызывает IPlatformFile::GetPlatformPhysical().DeleteFile(*PreviousFilename)
256   Вызывает EditableThemeName->SetError(FText::GetEmpty())
258   Вызывает ParentWindow.Pin()->SetOnWindowClosed(FOnWindowClosed())
259   Вызывает ParentWindow.Pin()->RequestDestroyWindow()
261   Вызывает OnThemeEditorClosed.ExecuteIfBound(true)
263 Возвращает FReply::Handled()
```

<a id="sym-1132937"></a>

## SThemeEditor::OnCancelClicked

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 266 · function

```
FReply SThemeEditor::OnCancelClicked()
```

AST · строки 266–273

```
268 Вызывает ParentWindow.Pin()->SetOnWindowClosed(FOnWindowClosed())
269 Вызывает ParentWindow.Pin()->RequestDestroyWindow()
271 Вызывает OnThemeEditorClosed.ExecuteIfBound(false)
272 Возвращает FReply::Handled()
```

<a id="sym-1132938"></a>

## SThemeEditor::OnParentWindowClosed

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 275 · function

```
void SThemeEditor::OnParentWindowClosed(const TSharedRef<SWindow> &)
```

Передаёт управление OnCancelClicked без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 275–278

```
277 Вызывает OnCancelClicked()
```

<a id="sym-1132939"></a>

## FStyleColorListCustomization::MakeInstance

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 290 · function

```
TSharedRef<IPropertyTypeCustomization> FStyleColorListCustomization::MakeInstance()
```

AST · строки 290–293

```
292 Возвращает MakeShared<FStyleColorListCustomization>()
```

<a id="sym-1132940"></a>

## FStyleColorListCustomization::CustomizeHeader

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 295 · function

```
void FStyleColorListCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 295–298

```
296 Пустое тело функции.
```

<a id="sym-1132941"></a>

## FStyleColorListCustomization::CustomizeChildren

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 300 · function

```
void FStyleColorListCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 300–330

```
302 Объявляет — uint32 NumChildren = 0;
303 Объявляет — TSharedPtr<IPropertyHandle> ColorArrayProperty = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FStyleColorList, StyleColors));
305 Вызывает ColorArrayProperty->GetNumChildren(NumChildren)
306 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
308   Объявляет — FResetToDefaultOverride ResetToDefaultOverride = FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateSP(this, &FStyleColorListCustomization::IsResetToDefaultVisible, (EStyleColor)ChildIndex), FResetToDefaultHandler::CreateSP(this, &FStyleColorListCustomization::OnResetColorToDefault, (EStyleColor)ChildIndex));
313   Если (ChildIndex < (uint32)EStyleColor::User1)
315     Объявляет — IDetailPropertyRow& Row = ChildBuilder.AddProperty(ColorArrayProperty->GetChildHandle(ChildIndex).ToSharedRef());
316     Вызывает Row.OverrideResetToDefault(ResetToDefaultOverride)
318   Иначе
321     Объявляет — FText DisplayName = USlateThemeManager::Get().GetColorDisplayName((EStyleColor)ChildIndex);
322     Если (!DisplayName.IsEmpty())
324       Объявляет — IDetailPropertyRow& Row = ChildBuilder.AddProperty(ColorArrayProperty->GetChildHandle(ChildIndex).ToSharedRef());
325       Вызывает Row.DisplayName(DisplayName)
326       Вызывает Row.OverrideResetToDefault(ResetToDefaultOverride)
```

<a id="sym-1132942"></a>

## FStyleColorListCustomization::OnResetColorToDefault

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 333 · function

```
void FStyleColorListCustomization::OnResetColorToDefault(TSharedPtr<IPropertyHandle> Handle,EStyleColor Color)
```

AST · строки 333–341

```
335 Объявляет — FLinearColor CurrentColor = USlateThemeManager::Get().GetColor(Color);
336 Объявляет — const FStyleTheme& Theme = USlateThemeManager::Get().GetCurrentTheme();
337 Если (Theme.LoadedDefaultColors.Num())
339   Вызывает USlateThemeManager::Get().ResetActiveColorToDefault(Color)
```

<a id="sym-1132943"></a>

## FStyleColorListCustomization::IsResetToDefaultVisible

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 343 · function

```
bool FStyleColorListCustomization::IsResetToDefaultVisible(TSharedPtr<IPropertyHandle> Handle,EStyleColor Color)
```

AST · строки 343–353

```
345 Объявляет — FLinearColor CurrentColor = USlateThemeManager::Get().GetColor(Color);
346 Объявляет — const FStyleTheme& Theme = USlateThemeManager::Get().GetCurrentTheme();
347 Если (Theme.LoadedDefaultColors.Num())
349   Возвращает Theme.LoadedDefaultColors[(int32)Color] != CurrentColor
352 Возвращает false
```

<a id="sym-1132944"></a>

## FEditorStyleSettingsCustomization::MakeInstance

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 355 · function

```
TSharedRef<IDetailCustomization> FEditorStyleSettingsCustomization::MakeInstance()
```

AST · строки 355–363

```
357 Объявляет — TSharedRef<FEditorStyleSettingsCustomization> Instance = MakeShared<FEditorStyleSettingsCustomization>();
360 Вызывает USlateThemeManager::Get().OnThemeChanged().AddSP(Instance, &FEditorStyleSettingsCustomization::OnThemeChanged)
362 Возвращает Instance
```

<a id="sym-1132945"></a>

## FEditorStyleSettingsCustomization::~FEditorStyleSettingsCustomization

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 365 · function

```
FEditorStyleSettingsCustomization::~FEditorStyleSettingsCustomization()
```

AST · строки 365–369

```
367 Объявляет — USlateThemeManager& ThemeManager = USlateThemeManager::Get();
368 Вызывает ThemeManager.OnThemeChanged().RemoveAll(this)
```

<a id="sym-1132946"></a>

## FEditorStyleSettingsCustomization::CustomizeDetails

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 371 · function

```
void FEditorStyleSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 371–381

```
373 Объявляет — IDetailCategoryBuilder& ColorCategory = DetailLayout.EditCategory("Theme");
375 Объявляет — TArray<UObject*> Objects = { &USlateThemeManager::Get() };
377 Если (IDetailPropertyRow* ThemeRow = ColorCategory.AddExternalObjectProperty(Objects, "CurrentThemeId"))
379   Вызывает MakeThemePickerRow(*ThemeRow)
```

<a id="sym-1132947"></a>

## FEditorStyleSettingsCustomization::RefreshComboBox

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 383 · function

```
void FEditorStyleSettingsCustomization::RefreshComboBox()
```

AST · строки 383–389

```
385 Объявляет — TSharedPtr<FString> SelectedTheme;
386 Вызывает GenerateThemeOptions(SelectedTheme)
387 Вызывает ComboBox->RefreshOptions()
388 Вызывает ComboBox->SetSelectedItem(SelectedTheme)
```

<a id="sym-1132948"></a>

## FEditorStyleSettingsCustomization::GenerateThemeOptions

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 391 · function

```
void FEditorStyleSettingsCustomization::GenerateThemeOptions(TSharedPtr<FString> & OutSelectedTheme)
```

AST · строки 391–410

```
393 Объявляет — const TArray<FStyleTheme>& Themes = USlateThemeManager::Get().GetThemes();
395 Вызывает ThemeOptions.Empty(Themes.Num())
396 Объявляет — int32 Index = 0;
397 Перебор — for (const FStyleTheme& Theme : Themes)
399   Объявляет — TSharedRef<FString> ThemeString = MakeShared<FString>(FString::FromInt(Index));
401   Если (USlateThemeManager::Get().GetCurrentTheme() == Theme)
403     Записывает в OutSelectedTheme значение ThemeString
406   Вызывает ThemeOptions.Add(ThemeString)
407   Операция — ++Index
```

<a id="sym-1132949"></a>

## FEditorStyleSettingsCustomization::MakeThemePickerRow

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 412 · function

```
void FEditorStyleSettingsCustomization::MakeThemePickerRow(IDetailPropertyRow & PropertyRow)
```

AST · строки 412–534

```
415 Объявляет — TSharedPtr<FString> SelectedItem;
416 Вызывает GenerateThemeOptions(SelectedItem)
419 Записывает в ComboBox значение SNew(STextComboBox) .OptionsSource(&ThemeOptions) .InitiallySelectedItem(SelectedItem) .Font(IDetailLayoutBuilder::GetDetailFont()) .OnGetTextLabelForItem(this, &FEditorStyleSettingsCustomization::GetTextLabelForThemeEntry) .OnSelectionChanged(this, &FEditorStyleSettingsCustomization::OnThemePicked)
428 Объявляет — FDetailWidgetRow& CustomWidgetRow = PropertyRow.CustomWidget(false);
430 Операция — CustomWidgetRow .NameContent() [ PropertyRow.GetPropertyHandle()->CreatePropertyNameWidget(LOCTEXT("ActiveThemeDisplayName", "Active Theme")) ] .ValueContent() .MaxDesiredWidth(350.f) [ SNew(SHorizontalBox) .IsEnabled(this, &FEditorStyleSettingsCustomization::IsThemeEditingEnabled) +SHorizontalBox::Slot() [ SNew(SBox) .WidthOverride(125.f) [ ComboBox.ToSharedRef() ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .AutoWidth() [ SNew(SSimpleButton) .Icon(FAppStyle::Get().GetBrush("Icons.Edit")) .IsEnabled_Lambda( []() { return !(USlateThemeManager::Get().IsEngineTheme() || USlateThemeManager::Get().IsProjectTheme()); }) .ToolTipText_Lambda( []() { if (USlateThemeManager::Get().IsEngineTheme()) { return LOCTEXT("CannotEditEngineThemeToolTip", "Engine themes can't be edited"); } else if (USlateThemeManager::Get().IsProjectTheme()) { return LOCTEXT("CannotEditProjectThemeToolTip", "Project themes can't be edited"); } return LOCTEXT("EditThemeToolTip", "Edit this theme"); }) .OnClicked(this, &FEditorStyleSettingsCustomization::OnEditThemeClicked) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .AutoWidth() [ SNew(SSimpleButton) .Icon(FAppStyle::Get().GetBrush("Icons.Duplicate")) .ToolTipText(LOCTEXT("DuplicateThemeToolTip", "Duplicate this theme and edit it")) .OnClicked(this, &FEditorStyleSettingsCustomization::OnDuplicateAndEditThemeClicked) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(8.0f, 0.0f, 0.0f, 0.0f) [ // export button SNew(SSimpleButton) .Icon(FAppStyle::Get().GetBrush("Themes.Export")) .ToolTipText(LOCTEXT("ExportButtonTooltip", "Export this theme to a file on your computer")) .OnClicked(this, &FEditorStyleSettingsCustomization::OnExportThemeClicked) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(8.0f, 0.0f, 0.0f, 0.0f) [ // import button SNew(SSimpleButton) .Icon(FAppStyle::Get().GetBrush("Themes.Import")) .ToolTipText(LOCTEXT("ImportButtonTooltip", "Import a theme from a file on your computer")) .OnClicked(this, &FEditorStyleSettingsCustomization::OnImportThemeClicked) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .AutoWidth() [ // delete button SNew(SSimpleButton) .Icon(FAppStyle::Get().GetBrush("Icons.Delete")) .IsEnabled_Lambda( []() { return !(USlateThemeManager::Get().IsEngineTheme() || USlateThemeManager::Get().IsProjectTheme()); }) .ToolTipText_Lambda( []() { if (USlateThemeManager::Get().IsEngineTheme()) { return LOCTEXT("CannotDeleteEngineThemeToolTip", "Engine themes can't be deleted"); } else if (USlateThemeManager::Get().IsProjectTheme()) { return LOCTEXT("CannotDeleteProjectThemeToolTip", "Project themes can't be deleted"); } return LOCTEXT("DeleteThemeToolTip", "Delete this theme"); }) .OnClicked(this, &FEditorStyleSettingsCustomization::OnDeleteThemeClicked) ] ]
```

<a id="sym-1132950"></a>

## FEditorStyleSettingsCustomization::MakeThemePickerRow::__anon62335c370202

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 457 · function

```
FEditorStyleSettingsCustomization::MakeThemePickerRow::__anon62335c370202()
```

Лямбда AST · строки 457–459

```
456 Захват лямбды — []
458 Возвращает !(USlateThemeManager::Get().IsEngineTheme() || USlateThemeManager::Get().IsProjectTheme())
```

<a id="sym-1132951"></a>

## FEditorStyleSettingsCustomization::MakeThemePickerRow::__anon62335c370302

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 462 · function

```
FEditorStyleSettingsCustomization::MakeThemePickerRow::__anon62335c370302()
```

Лямбда AST · строки 462–472

```
461 Захват лямбды — []
463 Если (USlateThemeManager::Get().IsEngineTheme())
465   Возвращает LOCTEXT("CannotEditEngineThemeToolTip", "Engine themes can't be edited")
467 Иначе
467   Если (USlateThemeManager::Get().IsProjectTheme())
469     Возвращает LOCTEXT("CannotEditProjectThemeToolTip", "Project themes can't be edited")
471 Возвращает LOCTEXT("EditThemeToolTip", "Edit this theme")
```

<a id="sym-1132952"></a>

## FEditorStyleSettingsCustomization::MakeThemePickerRow::__anon62335c370402

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 515 · function

```
FEditorStyleSettingsCustomization::MakeThemePickerRow::__anon62335c370402()
```

Лямбда AST · строки 515–517

```
514 Захват лямбды — []
516 Возвращает !(USlateThemeManager::Get().IsEngineTheme() || USlateThemeManager::Get().IsProjectTheme())
```

<a id="sym-1132953"></a>

## FEditorStyleSettingsCustomization::MakeThemePickerRow::__anon62335c370502

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 520 · function

```
FEditorStyleSettingsCustomization::MakeThemePickerRow::__anon62335c370502()
```

Лямбда AST · строки 520–530

```
519 Захват лямбды — []
521 Если (USlateThemeManager::Get().IsEngineTheme())
523   Возвращает LOCTEXT("CannotDeleteEngineThemeToolTip", "Engine themes can't be deleted")
525 Иначе
525   Если (USlateThemeManager::Get().IsProjectTheme())
527     Возвращает LOCTEXT("CannotDeleteProjectThemeToolTip", "Project themes can't be deleted")
529 Возвращает LOCTEXT("DeleteThemeToolTip", "Delete this theme")
```

<a id="sym-1132954"></a>

## OnThemeEditorClosed

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 536 · function

```
void OnThemeEditorClosed(bool bSaved,TWeakPtr<FEditorStyleSettingsCustomization> ActiveCustomization,FGuid CreatedThemeId,FGuid PreviousThemeId)
```

AST · строки 536–561

```
538 Если (!bSaved)
540   Если (PreviousThemeId.IsValid())
543     Вызывает USlateThemeManager::Get().ApplyTheme(PreviousThemeId)
545     Если (CreatedThemeId.IsValid())
547       Вызывает USlateThemeManager::Get().RemoveTheme(CreatedThemeId)
550     Если (ActiveCustomization.IsValid())
553       Вызывает ActiveCustomization.Pin()->RefreshComboBox()
556   Иначе
558     Вызывает USlateThemeManager::Get().ResetColorsToDefault()
```

<a id="sym-1132955"></a>

## FEditorStyleSettingsCustomization::OnExportThemeClicked

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 563 · function

```
FReply FEditorStyleSettingsCustomization::OnExportThemeClicked()
```

AST · строки 563–584

```
565 Объявляет — TArray<FString> OutFiles;
566 Объявляет — const void* ParentWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
567 Объявляет — const FString ExportPath = FPlatformProcess::UserDir();
568 Объявляет — const FString DefaultFileName = USlateThemeManager::Get().GetCurrentTheme().DisplayName.ToString();
570 Если (FDesktopPlatformModule::Get()->SaveFileDialog(ParentWindowHandle, LOCTEXT("ExportThemeDialogTitle", "Export current theme...").ToString(), FPaths::GetPath(ExportPath), DefaultFileName, TEXT("JSON files (*.json)|*.json"), EFileDialogFlags::None, OutFiles))
572   Объявляет — const FString DestPath = OutFiles[0];
574   Если (USlateThemeManager::Get().ExportCurrentThemeTo(DestPath))
576     Вызывает ShowNotification(LOCTEXT("ExportThemeSuccess", "Export theme succeeded"), SNotificationItem::CS_Success)
578   Иначе
580     Вызывает ShowNotification(LOCTEXT("ExportThemeFailure", "Export theme failed"), SNotificationItem::CS_Fail)
583 Возвращает FReply::Handled()
```

<a id="sym-1132956"></a>

## IsThemeNameValid

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 587 · function

```
bool IsThemeNameValid(const FString & ThemeName)
```

AST · строки 587–600

```
589 Объявляет — const TArray<FStyleTheme> ThemeOptions = USlateThemeManager::Get().GetThemes();
591 Перебор — for (const FStyleTheme& Theme : ThemeOptions)
594   Если (Theme.DisplayName.ToString().Equals(ThemeName))
596     Возвращает false
599 Возвращает true
```

<a id="sym-1132957"></a>

## GetThemeIdFromPath

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 603 · function

```
void GetThemeIdFromPath(FString & ThemePath,FString & ImportedThemeID)
```

AST · строки 603–620

```
605 Объявляет — FString ThemeData;
607 Если (FFileHelper::LoadFileToString(ThemeData, *ThemePath))
609   Объявляет — TSharedRef<TJsonReader<>> ReaderRef = TJsonReaderFactory<>::Create(ThemeData);
610   Объявляет — TJsonReader<>& Reader = ReaderRef.Get();
612   Объявляет — TSharedPtr<FJsonObject> ObjectPtr = MakeShareable(new FJsonObject());
614   Если (FJsonSerializer::Deserialize(Reader, ObjectPtr) && ObjectPtr.IsValid())
617     Вызывает ObjectPtr->TryGetStringField(TEXT("Id"), ImportedThemeID)
```

<a id="sym-1132958"></a>

## FEditorStyleSettingsCustomization::OnImportThemeClicked

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 622 · function

```
FReply FEditorStyleSettingsCustomization::OnImportThemeClicked()
```

AST · строки 622–626

```
624 Вызывает PromptToImportTheme(FPlatformProcess::UserDir())
625 Возвращает FReply::Handled()
```

<a id="sym-1132959"></a>

## FEditorStyleSettingsCustomization::OnDeleteThemeClicked

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 628 · function

```
FReply FEditorStyleSettingsCustomization::OnDeleteThemeClicked()
```

AST · строки 628–651

```
630 Объявляет — const FStyleTheme PreviouslyActiveTheme = USlateThemeManager::Get().GetCurrentTheme();
633 Объявляет — const FText FileNameToRemove = FText::FromString(PreviouslyActiveTheme.DisplayName.ToString());
634 Объявляет — const FText TextBody = FText::Format(LOCTEXT("ActionRemoveMsg", "Are you sure you want to permanently delete the theme \"{0}\"? This action cannot be undone."), FileNameToRemove);
635 Объявляет — const FText TextTitle = FText::Format(LOCTEXT("RemoveTheme_Title", "Remove Theme \"{0}\"?"), FileNameToRemove);
638 Если (EAppReturnType::Ok == FMessageDialog::Open(EAppMsgType::OkCancel, TextBody, TextTitle))
641   Вызывает USlateThemeManager::Get().ApplyDefaultTheme()
644   Объявляет — const FString Filename = USlateThemeManager::Get().GetUserThemeDir() / PreviouslyActiveTheme.DisplayName.ToString() + TEXT(".json");
645   Вызывает IFileManager::Get().Delete(*Filename)
646   Вызывает USlateThemeManager::Get().RemoveTheme(PreviouslyActiveTheme.Id)
647   Вызывает RefreshComboBox()
650 Возвращает FReply::Handled()
```

<a id="sym-1132960"></a>

## FEditorStyleSettingsCustomization::OnDuplicateAndEditThemeClicked

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 653 · function

```
FReply FEditorStyleSettingsCustomization::OnDuplicateAndEditThemeClicked()
```

AST · строки 653–669

```
655 Объявляет — FGuid PreviouslyActiveTheme = USlateThemeManager::Get().GetCurrentTheme().Id;
657 Объявляет — FGuid NewThemeId = USlateThemeManager::Get().DuplicateActiveTheme();
658 Вызывает USlateThemeManager::Get().ApplyTheme(NewThemeId)
660 Вызывает USlateThemeManager::Get().SetCurrentThemeDisplayName(FText::GetEmpty())
661 Записывает в CurrentActiveThemeDisplayName значение USlateThemeManager::Get().GetCurrentTheme().DisplayName.ToString()
662 Записывает в OriginalThemeName значение USlateThemeManager::Get().GetCurrentTheme().DisplayName.ToString()
664 Вызывает RefreshComboBox()
666 Вызывает OpenThemeEditorWindow(FOnThemeEditorClosed::CreateStatic(&OnThemeEditorClosed, TWeakPtr<FEditorStyleSettingsCustomization>(SharedThis(this)), NewThemeId, PreviouslyActiveTheme))
668 Возвращает FReply::Handled()
```

<a id="sym-1132961"></a>

## FEditorStyleSettingsCustomization::OnEditThemeClicked

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 671 · function

```
FReply FEditorStyleSettingsCustomization::OnEditThemeClicked()
```

AST · строки 671–682

```
673 Объявляет — FGuid CurrentlyActiveTheme = USlateThemeManager::Get().GetCurrentTheme().Id;
675 Записывает в CurrentActiveThemeDisplayName значение USlateThemeManager::Get().GetCurrentTheme().DisplayName.ToString()
676 Записывает в OriginalThemeName значение CurrentActiveThemeDisplayName
679 Вызывает OpenThemeEditorWindow(FOnThemeEditorClosed::CreateStatic(&OnThemeEditorClosed, TWeakPtr<FEditorStyleSettingsCustomization>(SharedThis(this)), FGuid(), CurrentlyActiveTheme))
681 Возвращает FReply::Handled()
```

<a id="sym-1132962"></a>

## FEditorStyleSettingsCustomization::GetTextLabelForThemeEntry

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 684 · function

```
FString FEditorStyleSettingsCustomization::GetTextLabelForThemeEntry(TSharedPtr<FString> Entry)
```

AST · строки 684–688

```
686 Объявляет — const TArray<FStyleTheme>& Themes = USlateThemeManager::Get().GetThemes();
687 Возвращает Themes[TCString<TCHAR>::Atoi(**Entry)].DisplayName.ToString()
```

<a id="sym-1132963"></a>

## FEditorStyleSettingsCustomization::OnThemePicked

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 690 · function

```
void FEditorStyleSettingsCustomization::OnThemePicked(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 690–704

```
692 Объявляет — UEditorStyleSettings* StyleSetting = GetMutableDefault<UEditorStyleSettings>();
695 Объявляет — const TArray<FStyleTheme>& Themes = USlateThemeManager::Get().GetThemes();
696 Записывает в StyleSetting->CurrentAppliedTheme значение Themes[TCString<TCHAR>::Atoi(**NewSelection)].Id
699 Если (SelectInfo != ESelectInfo::Direct)
701   Вызывает StyleSetting->SaveConfig()
702   Вызывает USlateThemeManager::Get().ApplyTheme(StyleSetting->CurrentAppliedTheme)
```

<a id="sym-1132964"></a>

## FEditorStyleSettingsCustomization::OpenThemeEditorWindow

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 706 · function

```
void FEditorStyleSettingsCustomization::OpenThemeEditorWindow(FOnThemeEditorClosed OnThemeEditorClosed)
```

AST · строки 706–738

```
708 Если (!ThemeEditorWindow.IsValid())
710   Объявляет — TSharedRef<SWindow> NewWindow = SNew(SWindow) .Title(LOCTEXT("ThemeEditorWindowTitle", "Theme Editor")) .SizingRule(ESizingRule::UserSized) .ClientSize(FVector2D(600, 600)) .SupportsMaximize(false) .SupportsMinimize(false);
717   Объявляет — TSharedRef<SThemeEditor> ThemeEditor = SNew(SThemeEditor, NewWindow) .OnThemeEditorClosed(OnThemeEditorClosed);
721   Вызывает NewWindow->SetContent( ThemeEditor )
725   Если (TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(ComboBox.ToSharedRef()))
727     Вызывает FSlateApplication::Get().AddWindowAsNativeChild(NewWindow, ParentWindow.ToSharedRef())
729   Иначе
731     Вызывает FSlateApplication::Get().AddWindow(NewWindow)
734   Записывает в ThemeEditorWindow значение NewWindow
```

<a id="sym-1132965"></a>

## FEditorStyleSettingsCustomization::IsThemeEditingEnabled

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 740 · function

```
bool FEditorStyleSettingsCustomization::IsThemeEditingEnabled() const
```

AST · строки 740–744

```
743 Возвращает !ThemeEditorWindow.IsValid()
```

<a id="sym-1132966"></a>

## FEditorStyleSettingsCustomization::ShowNotification

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 746 · function

```
void FEditorStyleSettingsCustomization::ShowNotification(const FText & Text,SNotificationItem::ECompletionState CompletionState)
```

AST · строки 746–753

```
748 Объявляет — FNotificationInfo Notification(Text);
749 Записывает в Notification.ExpireDuration значение 3.f
750 Записывает в Notification.bUseSuccessFailIcons значение false
752 Вызывает FSlateNotificationManager::Get().AddNotification(Notification)->SetCompletionState(CompletionState)
```

<a id="sym-1132967"></a>

## FEditorStyleSettingsCustomization::PromptToImportTheme

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.cpp, строка 755 · function

```
void FEditorStyleSettingsCustomization::PromptToImportTheme(const FString & ImportPath)
```

AST · строки 755–813

```
757 Объявляет — TArray<FString> OutFiles;
758 Объявляет — const void* ParentWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
760 Если (FDesktopPlatformModule::Get()->OpenFileDialog(ParentWindowHandle, LOCTEXT("ImportThemeDialogTitle", "Import theme...").ToString(), FPaths::GetPath(ImportPath), TEXT(""), TEXT("JSON files (*.json)|*.json"), EFileDialogFlags::None, OutFiles))
762   Объявляет — FString SourcePath = OutFiles[0];
763   Объявляет — const FString DestPath = USlateThemeManager::Get().GetUserThemeDir() / FPaths::GetCleanFilename(SourcePath);
765   Объявляет — FString PathPart;
766   Объявляет — FString Extension;
767   Объявляет — FString FilenameWithoutExtension;
768   Вызывает FPaths::Split(SourcePath, PathPart, FilenameWithoutExtension, Extension)
771   Если (!IsThemeNameValid(FilenameWithoutExtension))
773     Вызывает ShowNotification(LOCTEXT("ImportThemeFailureNameExists", "Import theme failed: Theme name already exists"), SNotificationItem::CS_Fail)
776   Иначе
778     Объявляет — const int32 NumOfThemesBefore = USlateThemeManager::Get().GetThemes().Num();
780     Если (IPlatformFile::GetPlatformPhysical().CopyFile(*DestPath, *SourcePath))
783       Вызывает USlateThemeManager::Get().LoadThemes()
786       Если (USlateThemeManager::Get().GetThemes().Num() != NumOfThemesBefore)
789         Объявляет — FString ImportedThemeID;
790         Вызывает GetThemeIdFromPath(SourcePath, ImportedThemeID)
793         Объявляет — FGuid ImportedThemeGUID = FGuid(ImportedThemeID);
794         Вызывает USlateThemeManager::Get().ApplyTheme(ImportedThemeGUID)
796         Вызывает ShowNotification(LOCTEXT("ImportThemeSuccess", "Import theme succeeded"), SNotificationItem::CS_Success)
799       Иначе
802         Вызывает IPlatformFile::GetPlatformPhysical().DeleteFile(*DestPath)
803         Вызывает ShowNotification(LOCTEXT("ImportThemeFailureInvalidName", "Import theme failed: Invalid theme"), SNotificationItem::CS_Fail)
807     Иначе
809       Вызывает ShowNotification(LOCTEXT("ImportThemeFailure", "Import theme failed"), SNotificationItem::CS_Fail)
```

<a id="sym-1132968"></a>

## FStyleColorListCustomization::MakeInstance

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.h, строка 21 · prototype

```
TSharedRef<IPropertyTypeCustomization> FStyleColorListCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132939)

<a id="sym-1132969"></a>

## FStyleColorListCustomization::CustomizeHeader

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.h, строка 23 · prototype

```
void FStyleColorListCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132940)

<a id="sym-1132970"></a>

## FStyleColorListCustomization::CustomizeChildren

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.h, строка 24 · prototype

```
void FStyleColorListCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132941)

<a id="sym-1132971"></a>

## FStyleColorListCustomization::OnResetColorToDefault

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.h, строка 26 · prototype

```
void FStyleColorListCustomization::OnResetColorToDefault(TSharedPtr<IPropertyHandle> Handle,EStyleColor Color)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132942)

<a id="sym-1132972"></a>

## FStyleColorListCustomization::IsResetToDefaultVisible

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.h, строка 27 · prototype

```
bool FStyleColorListCustomization::IsResetToDefaultVisible(TSharedPtr<IPropertyHandle> Handle,EStyleColor Color)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132943)

<a id="sym-1132973"></a>

## FEditorStyleSettingsCustomization::MakeInstance

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.h, строка 34 · prototype

```
TSharedRef<IDetailCustomization> FEditorStyleSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132944)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1132974"></a>

## FEditorStyleSettingsCustomization::~FEditorStyleSettingsCustomization

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.h, строка 36 · prototype

```
FEditorStyleSettingsCustomization::~FEditorStyleSettingsCustomization()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132945)

<a id="sym-1132975"></a>

## FEditorStyleSettingsCustomization::CustomizeDetails

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.h, строка 39 · prototype

```
void FEditorStyleSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132946)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1132976"></a>

## FEditorStyleSettingsCustomization::RefreshComboBox

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.h, строка 41 · prototype

```
void FEditorStyleSettingsCustomization::RefreshComboBox()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132947)

<a id="sym-1132977"></a>

## FEditorStyleSettingsCustomization::PromptToImportTheme

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.h, строка 44 · prototype

```
void FEditorStyleSettingsCustomization::PromptToImportTheme(const FString & ImportPath)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132967)

Комментарий исходника

```
Import theme from OS
```

<a id="sym-1132978"></a>

## FEditorStyleSettingsCustomization::GenerateThemeOptions

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.h, строка 47 · prototype

```
void FEditorStyleSettingsCustomization::GenerateThemeOptions(TSharedPtr<FString> & OutSelectedTheme)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132948)

<a id="sym-1132979"></a>

## FEditorStyleSettingsCustomization::MakeThemePickerRow

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.h, строка 49 · prototype

```
void FEditorStyleSettingsCustomization::MakeThemePickerRow(IDetailPropertyRow & PropertyRow)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132949)

<a id="sym-1132980"></a>

## FEditorStyleSettingsCustomization::OnExportThemeClicked

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.h, строка 50 · prototype

```
FReply FEditorStyleSettingsCustomization::OnExportThemeClicked()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132955)

<a id="sym-1132981"></a>

## FEditorStyleSettingsCustomization::OnImportThemeClicked

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.h, строка 51 · prototype

```
FReply FEditorStyleSettingsCustomization::OnImportThemeClicked()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132958)

<a id="sym-1132982"></a>

## FEditorStyleSettingsCustomization::OnDeleteThemeClicked

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.h, строка 52 · prototype

```
FReply FEditorStyleSettingsCustomization::OnDeleteThemeClicked()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132959)

<a id="sym-1132983"></a>

## FEditorStyleSettingsCustomization::OnDuplicateAndEditThemeClicked

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.h, строка 53 · prototype

```
FReply FEditorStyleSettingsCustomization::OnDuplicateAndEditThemeClicked()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132960)

<a id="sym-1132984"></a>

## FEditorStyleSettingsCustomization::OnEditThemeClicked

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.h, строка 54 · prototype

```
FReply FEditorStyleSettingsCustomization::OnEditThemeClicked()
```

[Разбор связанной реализации](symbols-1133.md#sym-1132961)

<a id="sym-1132985"></a>

## FEditorStyleSettingsCustomization::GetTextLabelForThemeEntry

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.h, строка 55 · prototype

```
FString FEditorStyleSettingsCustomization::GetTextLabelForThemeEntry(TSharedPtr<FString> Entry)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132962)

<a id="sym-1132986"></a>

## FEditorStyleSettingsCustomization::OnThemePicked

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.h, строка 56 · prototype

```
void FEditorStyleSettingsCustomization::OnThemePicked(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132963)

<a id="sym-1132987"></a>

## FEditorStyleSettingsCustomization::OpenThemeEditorWindow

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.h, строка 57 · prototype

```
void FEditorStyleSettingsCustomization::OpenThemeEditorWindow(FOnThemeEditorClosed OnThemeEditorClosed)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132964)

<a id="sym-1132988"></a>

## FEditorStyleSettingsCustomization::IsThemeEditingEnabled

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.h, строка 58 · prototype

```
bool FEditorStyleSettingsCustomization::IsThemeEditingEnabled() const
```

[Разбор связанной реализации](symbols-1133.md#sym-1132965)

<a id="sym-1132989"></a>

## FEditorStyleSettingsCustomization::OnThemeChanged

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.h, строка 61 · function

```
void FEditorStyleSettingsCustomization::OnThemeChanged(const FGuid ThemeId)
```

Передаёт управление RefreshComboBox без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 61–61

```
61 Вызывает RefreshComboBox()
```

<a id="sym-1132990"></a>

## FEditorStyleSettingsCustomization::ShowNotification

Source/Editor/UnrealEd/Private/Settings/EditorStyleSettingsCustomization.h, строка 64 · prototype

```
void FEditorStyleSettingsCustomization::ShowNotification(const FText & Text,SNotificationItem::ECompletionState CompletionState)
```

[Разбор связанной реализации](symbols-1133.md#sym-1132966)

Комментарий исходника

```
Show import status (success/failure) when users import a theme
```

<a id="sym-1132991"></a>

## FEditorViewportCameraSpeedSettings::FEditorViewportCameraSpeedSettings

Source/Editor/UnrealEd/Private/Settings/EditorViewportSettings.cpp, строка 12 · function

```
FEditorViewportCameraSpeedSettings::FEditorViewportCameraSpeedSettings(float Speed)
```

AST · строки 12–29

```
14 Если (Speed < UE::Editor::Private::SMALLEST_SPEED)
16   Завершает вызов без значения
19 Если (Speed < AbsoluteMinSpeed)
21   Записывает в AbsoluteMinSpeed значение Speed
23 Если (Speed > AbsoluteMaxSpeed)
25   Записывает в AbsoluteMaxSpeed значение Speed
28 Записывает в CurrentSpeed значение Speed
```

<a id="sym-1132992"></a>

## FEditorViewportCameraSpeedSettings::FEditorViewportCameraSpeedSettings

Source/Editor/UnrealEd/Private/Settings/EditorViewportSettings.cpp, строка 31 · function

```
FEditorViewportCameraSpeedSettings::FEditorViewportCameraSpeedSettings(float Speed,float Min,float Max)
```

AST · строки 31–35

```
33 Вызывает SetAbsoluteSpeedRange(Min, Max)
34 Вызывает SetCurrentSpeed(Speed)
```

<a id="sym-1132993"></a>

## FEditorViewportCameraSpeedSettings::FromUIRange

Source/Editor/UnrealEd/Private/Settings/EditorViewportSettings.cpp, строка 37 · function

```
FEditorViewportCameraSpeedSettings FEditorViewportCameraSpeedSettings::FromUIRange(float Speed,float UIMin,float UIMax)
```

AST · строки 37–49

```
39 Объявляет — FEditorViewportCameraSpeedSettings NewSettings(Speed);
41 Вызывает NewSettings.SetAbsoluteSpeedRange( FMath::Min(NewSettings.AbsoluteMinSpeed, UIMin), FMath::Max(NewSettings.AbsoluteMaxSpeed, UIMax) )
46 Вызывает NewSettings.SetUISpeedRange(UIMin, UIMax)
48 Возвращает NewSettings
```

<a id="sym-1132994"></a>

## FEditorViewportCameraSpeedSettings::GetCurrentSpeed

Source/Editor/UnrealEd/Private/Settings/EditorViewportSettings.cpp, строка 51 · function

```
float FEditorViewportCameraSpeedSettings::GetCurrentSpeed() const
```

AST · строки 51–54

```
53 Возвращает CurrentSpeed
```

<a id="sym-1132995"></a>

## FEditorViewportCameraSpeedSettings::SetCurrentSpeed

Source/Editor/UnrealEd/Private/Settings/EditorViewportSettings.cpp, строка 56 · function

```
void FEditorViewportCameraSpeedSettings::SetCurrentSpeed(float NewSpeed)
```

AST · строки 56–59

```
58 Записывает в CurrentSpeed значение FMath::Clamp(NewSpeed, AbsoluteMinSpeed, AbsoluteMaxSpeed)
```

<a id="sym-1132996"></a>

## FEditorViewportCameraSpeedSettings::GetAbsoluteMinSpeed

Source/Editor/UnrealEd/Private/Settings/EditorViewportSettings.cpp, строка 61 · function

```
float FEditorViewportCameraSpeedSettings::GetAbsoluteMinSpeed() const
```

AST · строки 61–64

```
63 Возвращает AbsoluteMinSpeed
```

<a id="sym-1132997"></a>

## FEditorViewportCameraSpeedSettings::GetMinUISpeed

Source/Editor/UnrealEd/Private/Settings/EditorViewportSettings.cpp, строка 66 · function

```
float FEditorViewportCameraSpeedSettings::GetMinUISpeed() const
```

AST · строки 66–69

```
68 Возвращает MinUISpeed
```

<a id="sym-1132998"></a>

## FEditorViewportCameraSpeedSettings::GetAbsoluteMaxSpeed

Source/Editor/UnrealEd/Private/Settings/EditorViewportSettings.cpp, строка 71 · function

```
float FEditorViewportCameraSpeedSettings::GetAbsoluteMaxSpeed() const
```

AST · строки 71–74

```
73 Возвращает AbsoluteMaxSpeed
```

<a id="sym-1132999"></a>

## FEditorViewportCameraSpeedSettings::GetMaxUISpeed

Source/Editor/UnrealEd/Private/Settings/EditorViewportSettings.cpp, строка 76 · function

```
float FEditorViewportCameraSpeedSettings::GetMaxUISpeed() const
```

AST · строки 76–79

```
78 Возвращает MaxUISpeed
```

<a id="sym-1133000"></a>

## FEditorViewportCameraSpeedSettings::SetAbsoluteSpeedRange

Source/Editor/UnrealEd/Private/Settings/EditorViewportSettings.cpp, строка 81 · function

```
void FEditorViewportCameraSpeedSettings::SetAbsoluteSpeedRange(float NewMinSpeed,float NewMaxSpeed)
```

AST · строки 81–93

```
83 Записывает в AbsoluteMinSpeed значение FMath::Max(NewMinSpeed, UE::Editor::Private::SMALLEST_SPEED)
84 Записывает в AbsoluteMaxSpeed значение FMath::Max(NewMaxSpeed, AbsoluteMinSpeed)
86 Если (NewMinSpeed == NewMaxSpeed)
88   Записывает в AbsoluteMaxSpeed значение NewMinSpeed + 1.0f
91 Вызывает SetUISpeedRange(MinUISpeed, MaxUISpeed)
92 Вызывает SetCurrentSpeed(CurrentSpeed)
```

