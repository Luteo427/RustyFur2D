# Записи 603001–604000

[По модулям](README.md) · [Предыдущий том](symbols-0603.md) · [Следующий том](symbols-0605.md)

<a id="sym-603001"></a>

## FDataRegistryOrTableRowCustomization::CustomizeChildren

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.h, строка 20 · prototype

```
void FDataRegistryOrTableRowCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0603.md#sym-602991)

<a id="sym-603002"></a>

## FDataRegistryOrTableRowCustomization::GetDataSourceComboStrings

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.h, строка 23 · prototype

```
void FDataRegistryOrTableRowCustomization::GetDataSourceComboStrings(TArray<TSharedPtr<FString>> & OutComboBoxStrings,TArray<TSharedPtr<SToolTip>> & OutToolTips,TArray<bool> & OutRestrictedItems) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602973)

<a id="sym-603003"></a>

## FDataRegistryOrTableRowCustomization::GetDataSourceTypeValueString

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.h, строка 24 · prototype

```
FString FDataRegistryOrTableRowCustomization::GetDataSourceTypeValueString() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602974)

<a id="sym-603004"></a>

## FDataRegistryOrTableRowCustomization::OnDataSourceSelected

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.h, строка 25 · prototype

```
void FDataRegistryOrTableRowCustomization::OnDataSourceSelected(const FString & String)
```

[Разбор связанной реализации](symbols-0603.md#sym-602975)

<a id="sym-603005"></a>

## FDataRegistryOrTableRowCustomization::OnGetDataRegistryTypeValueString

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.h, строка 27 · prototype

```
FString FDataRegistryOrTableRowCustomization::OnGetDataRegistryTypeValueString() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602983)

<a id="sym-603006"></a>

## FDataRegistryOrTableRowCustomization::ShouldFilterDataTableAsset

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.h, строка 28 · prototype

```
bool FDataRegistryOrTableRowCustomization::ShouldFilterDataTableAsset(const struct FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0603.md#sym-602984)

<a id="sym-603007"></a>

## FDataRegistryOrTableRowCustomization::OnGetDataTableRowStrings

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.h, строка 30 · prototype

```
void FDataRegistryOrTableRowCustomization::OnGetDataTableRowStrings(TArray<TSharedPtr<FString>> & OutStrings,TArray<TSharedPtr<SToolTip>> & OutToolTips,TArray<bool> & OutRestrictedItems) const
```

[Разбор связанной реализации](symbols-0603.md#sym-602985)

<a id="sym-603008"></a>

## FDataRegistryOrTableRowCustomization::OnGetDataTableRowValueString

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.h, строка 31 · prototype

```
FString FDataRegistryOrTableRowCustomization::OnGetDataTableRowValueString() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602986)

<a id="sym-603009"></a>

## FDataRegistryOrTableRowCustomization::GetCurrentValue

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.h, строка 33 · prototype

```
FDataRegistryOrTableRow FDataRegistryOrTableRowCustomization::GetCurrentValue() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602981)

<a id="sym-603010"></a>

## FDataRegistryOrTableRowCustomization::GetOpenDataRegistryAssetVisibility

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.h, строка 34 · prototype

```
EVisibility FDataRegistryOrTableRowCustomization::GetOpenDataRegistryAssetVisibility() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602988)

<a id="sym-603011"></a>

## FDataRegistryOrTableRowCustomization::OnClickOpenDataRegistryAsset

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.h, строка 35 · prototype

```
FReply FDataRegistryOrTableRowCustomization::OnClickOpenDataRegistryAsset()
```

[Разбор связанной реализации](symbols-0603.md#sym-602989)

<a id="sym-603012"></a>

## FDataRegistryOrTableRowCustomization::GetOpenDataRegistryAssetTooltip

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.h, строка 37 · prototype

```
FText FDataRegistryOrTableRowCustomization::GetOpenDataRegistryAssetTooltip() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602990)

<a id="sym-603013"></a>

## FDataRegistryOrTableRowCustomization::OnGetDataRegistryNameValueText

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.h, строка 38 · prototype

```
FText FDataRegistryOrTableRowCustomization::OnGetDataRegistryNameValueText() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602987)

<a id="sym-603014"></a>

## FDataRegistryOrTableRowCustomization::GetCurrentDataRegistryValue

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.h, строка 39 · prototype

```
FDataRegistryId FDataRegistryOrTableRowCustomization::GetCurrentDataRegistryValue() const
```

[Разбор связанной реализации](symbols-0603.md#sym-602977)

<a id="sym-603015"></a>

## FDataRegistryOrTableRowCustomization::SetCurrentDataRegistryValue

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/DataTableOrRegistryRowCustomization.h, строка 40 · prototype

```
void FDataRegistryOrTableRowCustomization::SetCurrentDataRegistryValue(FDataRegistryId NewValue)
```

[Разбор связанной реализации](symbols-0603.md#sym-602979)

<a id="sym-603016"></a>

## SDataRegistryListViewRow::Construct

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SDataRegistryListViewRow.cpp, строка 16 · function

```
void SDataRegistryListViewRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 16–28

```
18 Записывает в RowDataPtr значение InArgs._RowDataPtr
19 Записывает в CurrentName значение MakeShareable(new FName(RowDataPtr->RowId))
20 Записывает в DataRegistryEditor значение InArgs._DataRegistryEditor
21 Вызывает SMultiColumnTableRow<FDataTableEditorRowListViewDataPtr>::Construct( FSuperRowType::FArguments() .Style(FAppStyle::Get(), "DataTableEditor.CellListViewRow"), InOwnerTableView )
27 Вызывает SetBorderImage(TAttribute<const FSlateBrush*>(this, &SDataRegistryListViewRow::GetBorder))
```

<a id="sym-603017"></a>

## SDataRegistryListViewRow::OnMouseButtonUp

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SDataRegistryListViewRow.cpp, строка 30 · function

```
FReply SDataRegistryListViewRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 30–44

```
32 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton && RowDataPtr.IsValid() && FEditorDelegates::OnOpenReferenceViewer.IsBound() && DataRegistryEditor.IsValid())
34   Вызывает DataRegistryEditor.Pin().Get()->SetHighlightedRow(RowDataPtr->RowId)
36   Объявляет — TSharedRef<SWidget> MenuWidget = MakeRowActionsMenu();
38   Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
39   Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, MenuWidget, MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect::ContextMenu)
40   Возвращает FReply::Handled()
43 Возвращает STableRow::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-603018"></a>

## SDataRegistryListViewRow::FindSource

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SDataRegistryListViewRow.cpp, строка 46 · function

```
const FDataRegistrySourceItemId * SDataRegistryListViewRow::FindSource() const
```

AST · строки 46–57

```
48 Если (DataRegistryEditor.IsValid() && RowDataPtr.IsValid())
50   Если (const FDataRegistryEditorToolkit* DataRegistryEditorPtr = DataRegistryEditor.Pin().Get())
52     Возвращает DataRegistryEditorPtr->GetSourceItemForName(RowDataPtr->RowId)
56 Возвращает nullptr
```

<a id="sym-603019"></a>

## SDataRegistryListViewRow::OnSearchForReferences

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SDataRegistryListViewRow.cpp, строка 59 · function

```
void SDataRegistryListViewRow::OnSearchForReferences()
```

AST · строки 59–68

```
61 Если (const FDataRegistrySourceItemId* FoundSource = FindSource())
63   Объявляет — TArray<FAssetIdentifier> AssetIdentifiers;
64   Вызывает AssetIdentifiers.Add(FAssetIdentifier(FDataRegistryId::StaticStruct(), FName(FoundSource->ItemId.ToString())))
66   Вызывает FEditorDelegates::OnOpenReferenceViewer.Broadcast(AssetIdentifiers, FReferenceViewerParams())
```

<a id="sym-603020"></a>

## SDataRegistryListViewRow::OnOpenSourceAsset

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SDataRegistryListViewRow.cpp, строка 70 · function

```
void SDataRegistryListViewRow::OnOpenSourceAsset()
```

AST · строки 70–78

```
72 Объявляет — const FDataRegistrySourceItemId* FoundSource = FindSource();
73 Объявляет — const UDataRegistrySource* SourceObject = FoundSource ? FoundSource->CachedSource.Get() : nullptr;
74 Если (SourceObject)
76   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(SourceObject->GetSourceAssetPath())
```

<a id="sym-603021"></a>

## SDataRegistryListViewRow::GenerateWidgetForColumn

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SDataRegistryListViewRow.cpp, строка 80 · function

```
TSharedRef<SWidget> SDataRegistryListViewRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 80–86

```
82 Объявляет — TSharedPtr<FDataRegistryEditorToolkit> DataRegistryEditorPtr = DataRegistryEditor.Pin();
83 Возвращает (DataRegistryEditorPtr.IsValid()) ? MakeCellWidget(IndexInList, ColumnName) : SNullWidget::NullWidget
```

<a id="sym-603022"></a>

## SDataRegistryListViewRow::MakeCellWidget

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SDataRegistryListViewRow.cpp, строка 88 · function

```
TSharedRef<SWidget> SDataRegistryListViewRow::MakeCellWidget(const int32 InRowIndex,const FName & InColumnId)
```

AST · строки 88–145

```
90 Объявляет — int32 ColumnIndex = 0;
92 Объявляет — FDataRegistryEditorToolkit* DataRegistryEdit = DataRegistryEditor.Pin().Get();
93 Объявляет — TArray<FDataTableEditorColumnHeaderDataPtr>& AvailableColumns = DataRegistryEdit->AvailableColumns;
95 Если (InColumnId.IsEqual(FDataRegistryEditorToolkit::RowNumberColumnId))
97   Возвращает SNew(SBox) .Padding(FMargin(4, 2, 4, 2)) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "DataTableEditor.CellText") .Text(FText::FromString(FString::FromInt(RowDataPtr->RowNum))) .ColorAndOpacity(DataRegistryEdit, &FDataRegistryEditorToolkit::GetRowTextColor, RowDataPtr->RowId) .HighlightText(DataRegistryEdit, &FDataRegistryEditorToolkit::GetFilterText) ]
108 Если (InColumnId.IsEqual(FDataRegistryEditorToolkit::RowNameColumnId))
110   Возвращает SNew(SBox) .Padding(FMargin(4, 2, 4, 2)) [ SNew(STextBlock) .Text(RowDataPtr->DisplayName) .HighlightText(DataRegistryEdit, &FDataRegistryEditorToolkit::GetFilterText) .ColorAndOpacity(DataRegistryEdit, &FDataRegistryEditorToolkit::GetRowTextColor, RowDataPtr->RowId) ]
120 Цикл — for (; ColumnIndex < AvailableColumns.Num(); ++ColumnIndex)
122   Объявляет — const FDataTableEditorColumnHeaderDataPtr& ColumnData = AvailableColumns[ColumnIndex];
123   Если (ColumnData->ColumnId == InColumnId)
125     Выходит из ближайшего цикла или switch — break;
130 Если (AvailableColumns.IsValidIndex(ColumnIndex) && RowDataPtr->CellData.IsValidIndex(ColumnIndex))
132   Возвращает SNew(SBox) .Padding(FMargin(4, 2, 4, 2)) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "DataTableEditor.CellText") .ColorAndOpacity(DataRegistryEdit, &FDataRegistryEditorToolkit::GetRowTextColor, RowDataPtr->RowId) .Text(DataRegistryEdit, &FDataRegistryEditorToolkit::GetCellText, RowDataPtr, ColumnIndex) .HighlightText(DataRegistryEdit, &FDataRegistryEditorToolkit::GetFilterText) .ToolTipText(DataRegistryEdit, &FDataRegistryEditorToolkit::GetCellToolTipText, RowDataPtr, ColumnIndex) ]
144 Возвращает SNullWidget::NullWidget
```

<a id="sym-603023"></a>

## SDataRegistryListViewRow::GetCurrentName

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SDataRegistryListViewRow.cpp, строка 147 · function

```
FName SDataRegistryListViewRow::GetCurrentName() const
```

AST · строки 147–151

```
149 Возвращает CurrentName.IsValid() ? *CurrentName : NAME_None
```

<a id="sym-603024"></a>

## SDataRegistryListViewRow::GetCurrentIndex

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SDataRegistryListViewRow.cpp, строка 153 · function

```
uint32 SDataRegistryListViewRow::GetCurrentIndex() const
```

AST · строки 153–156

```
155 Возвращает RowDataPtr.IsValid() ? RowDataPtr->RowNum : -1
```

<a id="sym-603025"></a>

## SDataRegistryListViewRow::GetRowDataPtr

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SDataRegistryListViewRow.cpp, строка 158 · function

```
const FDataTableEditorRowListViewDataPtr & SDataRegistryListViewRow::GetRowDataPtr() const
```

Границы Ctags · строки 158–161

```
160 Возвращает RowDataPtr
```

<a id="sym-603026"></a>

## SDataRegistryListViewRow::GetCurrentNameAsText

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SDataRegistryListViewRow.cpp, строка 163 · function

```
FText SDataRegistryListViewRow::GetCurrentNameAsText() const
```

AST · строки 163–166

```
165 Возвращает FText::FromName(GetCurrentName())
```

<a id="sym-603027"></a>

## SDataRegistryListViewRow::GetBorder

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SDataRegistryListViewRow.cpp, строка 168 · function

```
const FSlateBrush * SDataRegistryListViewRow::GetBorder() const
```

Возвращает результат STableRow::GetBorder без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает STableRow::GetBorder()
```

<a id="sym-603028"></a>

## SDataRegistryListViewRow::MakeRowActionsMenu

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SDataRegistryListViewRow.cpp, строка 173 · function

```
TSharedRef<SWidget> SDataRegistryListViewRow::MakeRowActionsMenu()
```

AST · строки 173–197

```
175 Объявляет — FMenuBuilder MenuBuilder(true, DataRegistryEditor.Pin()->GetToolkitCommands());
177 Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("FDataRegistryRowUtils", "FDataRegistryRowUtils_SearchForReferences", "Find Row References"), NSLOCTEXT("FDataRegistryRowUtils", "FDataRegistryRowUtils_SearchForReferencesTooltip", "Find assets that reference this Row"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SDataRegistryListViewRow::OnSearchForReferences)) )
184 Объявляет — const FDataRegistrySourceItemId* FoundSource = FindSource();
185 Объявляет — const UDataRegistrySource* SourceObject = FoundSource ? FoundSource->CachedSource.Get() : nullptr;
186 Если (SourceObject && !SourceObject->GetSourceAssetPath().IsNull())
188   Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("FDataRegistryRowUtils", "FDataRegistryRowUtils_OpenSourceAsset", "Open Source Asset"), NSLOCTEXT("FDataRegistryRowUtils", "FDataRegistryRowUtils_OpenSourceAssetTooltip", "Open the asset editor for the source asset of this Row"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SDataRegistryListViewRow::OnOpenSourceAsset)) )
196 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-603029"></a>

## SDataRegistryListViewRow::SLATE_BEGIN_ARGS

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SDataRegistryListViewRow.h, строка 24 · function

```
SDataRegistryListViewRow::SLATE_BEGIN_ARGS(SDataRegistryListViewRow)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-603030"></a>

## SDataRegistryListViewRow::SLATE_ARGUMENT

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SDataRegistryListViewRow.h, строка 26 · prototype

```
SDataRegistryListViewRow::SLATE_ARGUMENT(TSharedPtr<FDataRegistryEditorToolkit>,DataRegistryEditor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The owning object. This allows us access to the actual data table being edited as well as some other API functions.
```

<a id="sym-603031"></a>

## SDataRegistryListViewRow::OnMouseButtonUp

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SDataRegistryListViewRow.h, строка 33 · prototype

```
FReply SDataRegistryListViewRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0604.md#sym-603017)

<a id="sym-603032"></a>

## SDataRegistryListViewRow::GenerateWidgetForColumn

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SDataRegistryListViewRow.h, строка 36 · prototype

```
TSharedRef<SWidget> SDataRegistryListViewRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0604.md#sym-603021)

<a id="sym-603033"></a>

## SDataRegistryListViewRow::GetCurrentNameAsText

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SDataRegistryListViewRow.h, строка 38 · prototype

```
FText SDataRegistryListViewRow::GetCurrentNameAsText() const
```

[Разбор связанной реализации](symbols-0604.md#sym-603026)

<a id="sym-603034"></a>

## SDataRegistryListViewRow::GetCurrentName

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SDataRegistryListViewRow.h, строка 39 · prototype

```
FName SDataRegistryListViewRow::GetCurrentName() const
```

[Разбор связанной реализации](symbols-0604.md#sym-603023)

<a id="sym-603035"></a>

## SDataRegistryListViewRow::GetCurrentIndex

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SDataRegistryListViewRow.h, строка 40 · prototype

```
uint32 SDataRegistryListViewRow::GetCurrentIndex() const
```

[Разбор связанной реализации](symbols-0604.md#sym-603024)

<a id="sym-603036"></a>

## SDataRegistryListViewRow::GetRowDataPtr

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SDataRegistryListViewRow.h, строка 42 · prototype

```
const FDataTableEditorRowListViewDataPtr & SDataRegistryListViewRow::GetRowDataPtr() const
```

[Разбор связанной реализации](symbols-0604.md#sym-603025)

<a id="sym-603037"></a>

## SDataRegistryListViewRow::FindSource

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SDataRegistryListViewRow.h, строка 46 · prototype

```
const FDataRegistrySourceItemId * SDataRegistryListViewRow::FindSource() const
```

[Разбор связанной реализации](symbols-0604.md#sym-603018)

<a id="sym-603038"></a>

## SDataRegistryListViewRow::OnSearchForReferences

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SDataRegistryListViewRow.h, строка 47 · prototype

```
void SDataRegistryListViewRow::OnSearchForReferences()
```

[Разбор связанной реализации](symbols-0604.md#sym-603019)

<a id="sym-603039"></a>

## SDataRegistryListViewRow::OnOpenSourceAsset

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SDataRegistryListViewRow.h, строка 48 · prototype

```
void SDataRegistryListViewRow::OnOpenSourceAsset()
```

[Разбор связанной реализации](symbols-0604.md#sym-603020)

<a id="sym-603040"></a>

## SDataRegistryListViewRow::MakeCellWidget

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SDataRegistryListViewRow.h, строка 50 · prototype

```
TSharedRef<SWidget> SDataRegistryListViewRow::MakeCellWidget(const int32 InRowIndex,const FName & InColumnId)
```

[Разбор связанной реализации](symbols-0604.md#sym-603022)

<a id="sym-603041"></a>

## SDataRegistryListViewRow::GetBorder

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SDataRegistryListViewRow.h, строка 52 · prototype

```
const FSlateBrush * SDataRegistryListViewRow::GetBorder() const
```

[Разбор связанной реализации](symbols-0604.md#sym-603027)

<a id="sym-603042"></a>

## SDataRegistryListViewRow::MakeRowActionsMenu

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SDataRegistryListViewRow.h, строка 54 · prototype

```
TSharedRef<SWidget> SDataRegistryListViewRow::MakeRowActionsMenu()
```

[Разбор связанной реализации](symbols-0604.md#sym-603028)

<a id="sym-603043"></a>

## FSoftDataRegistryOrTableCustomization::MakeInstance

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SoftDataRegistryOrTableCustomization.cpp, строка 17 · function

```
TSharedRef<IPropertyTypeCustomization> FSoftDataRegistryOrTableCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FSoftDataRegistryOrTableCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–21

```
19 Возвращает MakeShareable(new FSoftDataRegistryOrTableCustomization)
```

<a id="sym-603044"></a>

## FSoftDataRegistryOrTableCustomization::CustomizeHeader

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SoftDataRegistryOrTableCustomization.cpp, строка 23 · function

```
void FSoftDataRegistryOrTableCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 23–46

```
25 Записывает в this->StructPropertyHandle значение InStructPropertyHandle
27 Записывает в FilterStructName значение NAME_None
28 Записывает в RegistryFilterStructName значение NAME_None
30 Если (StructPropertyHandle->HasMetaData(FDataRegistryType::ItemStructMetaData))
32   Объявляет — const FString& RowType = StructPropertyHandle->GetMetaData(FDataRegistryType::ItemStructMetaData);
33   Записывает в FilterStructName значение FName(*RowType)
36   Объявляет — int32 ExtIndex = -1;
37   Если (RowType.FindLastChar('.', ExtIndex))
39     Записывает в RegistryFilterStructName значение FName(RowType.Mid(ExtIndex+1))
41   Иначе
43     Записывает в RegistryFilterStructName значение FilterStructName
```

<a id="sym-603045"></a>

## FSoftDataRegistryOrTableCustomization::GetDataSourceComboStrings

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SoftDataRegistryOrTableCustomization.cpp, строка 48 · function

```
void FSoftDataRegistryOrTableCustomization::GetDataSourceComboStrings(TArray<TSharedPtr<FString>> & OutComboBoxStrings,TArray<TSharedPtr<SToolTip>> & OutToolTips,TArray<bool> & OutRestrictedItems) const
```

AST · строки 48–54

```
50 Вызывает OutComboBoxStrings.Add(MakeShared<FString>(LOCTEXT("DataTable", "Data Table").ToString()))
51 Вызывает OutComboBoxStrings.Add(MakeShared<FString>(LOCTEXT("DataRegistry", "Data Registry").ToString()))
52 Вызывает OutRestrictedItems.Add(false)
53 Вызывает OutRestrictedItems.Add(false)
```

<a id="sym-603046"></a>

## FSoftDataRegistryOrTableCustomization::ShouldFilterDataTableAsset

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SoftDataRegistryOrTableCustomization.cpp, строка 56 · function

```
bool FSoftDataRegistryOrTableCustomization::ShouldFilterDataTableAsset(const struct FAssetData & AssetData)
```

AST · строки 56–76

```
58 Если (!FilterStructName.IsNone())
60   Объявляет — static const FName RowStructureTagName("RowStructure");
61   Объявляет — UScriptStruct* RowFilterStruct = UClass::TryFindTypeSlow<UScriptStruct>(FilterStructName.ToString());
62   Объявляет — FString RowStructure;
63   Если (AssetData.GetTagValue<FString>(RowStructureTagName, RowStructure))
66     Объявляет — UScriptStruct* RowStruct = UClass::TryFindTypeSlow<UScriptStruct>(RowStructure);
68     Если (RowStruct && RowFilterStruct && RowStruct->IsChildOf(RowFilterStruct))
70       Возвращает false
73   Возвращает true
75 Возвращает false
```

<a id="sym-603047"></a>

## FSoftDataRegistryOrTableCustomization::GetDataSourceTypeValueString

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SoftDataRegistryOrTableCustomization.cpp, строка 78 · function

```
FString FSoftDataRegistryOrTableCustomization::GetDataSourceTypeValueString() const
```

AST · строки 78–106

```
80 Если (!UseRegistryPropertyHandle.IsValid() || !UseRegistryPropertyHandle->IsValidHandle())
82   Возвращает LOCTEXT("NoneValue", "None").ToString()
85 Объявляет — bool bUseDataRegistryId = false;
86 Объявляет — const FPropertyAccess::Result SourceResult = UseRegistryPropertyHandle->GetValue(bUseDataRegistryId);
87 Если (SourceResult == FPropertyAccess::Success)
89   Если (bUseDataRegistryId)
91     Возвращает LOCTEXT("DataRegistry", "Data Registry").ToString()
93   Иначе
95     Возвращает LOCTEXT("DataTable", "Data Table").ToString()
98 Иначе
98   Если (SourceResult == FPropertyAccess::Fail)
100     Возвращает LOCTEXT("DataTable_None", "None").ToString()
102   Иначе
104     Возвращает LOCTEXT("MultipleValues", "Multiple Values").ToString()
```

<a id="sym-603048"></a>

## FSoftDataRegistryOrTableCustomization::OnDataSourceSelected

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SoftDataRegistryOrTableCustomization.cpp, строка 108 · function

```
void FSoftDataRegistryOrTableCustomization::OnDataSourceSelected(const FString & String)
```

AST · строки 108–138

```
110 Объявляет — const bool bUsingDataRegistry = String == LOCTEXT("DataRegistry", "Data Registry").ToString();
112 Объявляет — static auto CheckHandle = [](const TSharedPtr<IPropertyHandle>& Handle) { return Handle.IsValid() && Handle->IsValidHandle(); };
117 Если (CheckHandle(UseRegistryPropertyHandle))
119   Вызывает UseRegistryPropertyHandle->SetValue(bUsingDataRegistry)
122 Если (bUsingDataRegistry)
125   Если (CheckHandle(TablePropertyHandle))
127     Вызывает TablePropertyHandle->SetValue(static_cast<UDataTable*>(nullptr))
130 Иначе
133   Если (CheckHandle(RegistryTypeNamePropertyHandle))
135     Вызывает RegistryTypeNamePropertyHandle->SetValue(FName{})
```

<a id="sym-603049"></a>

## FSoftDataRegistryOrTableCustomization::OnDataSourceSelected::__anon634b0be00102

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SoftDataRegistryOrTableCustomization.cpp, строка 113 · function

```
FSoftDataRegistryOrTableCustomization::OnDataSourceSelected::__anon634b0be00102(const TSharedPtr<IPropertyHandle>& Handle)
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — []
114 Возвращает Handle.IsValid() && Handle->IsValidHandle()
```

<a id="sym-603050"></a>

## FSoftDataRegistryOrTableCustomization::GetCurrentValue

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SoftDataRegistryOrTableCustomization.cpp, строка 140 · function

```
FSoftDataRegistryOrTable FSoftDataRegistryOrTableCustomization::GetCurrentValue() const
```

AST · строки 140–171

```
142 Объявляет — FSoftDataRegistryOrTable Result;
144 Объявляет — static auto CheckHandle = [](const TSharedPtr<IPropertyHandle>& Handle) { return Handle.IsValid() && Handle->IsValidHandle(); };
149 Если (!CheckHandle(UseRegistryPropertyHandle) || !CheckHandle(RegistryTypeNamePropertyHandle) || !CheckHandle(TablePropertyHandle))
153   Возвращает Result
156 Вызывает UseRegistryPropertyHandle->GetValue(Result.bUseDataRegistry)
158 Если (Result.bUseDataRegistry)
160   Вызывает RegistryTypeNamePropertyHandle->GetValue(Result.RegistryType)
162 Иначе
164   Объявляет — UObject* SourceDataTable = nullptr;
166   Вызывает TablePropertyHandle->GetValue(SourceDataTable)
167   Записывает в Result.Table значение Cast<UDataTable>(SourceDataTable)
170 Возвращает Result
```

<a id="sym-603051"></a>

## FSoftDataRegistryOrTableCustomization::GetCurrentValue::__anon634b0be00202

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SoftDataRegistryOrTableCustomization.cpp, строка 145 · function

```
FSoftDataRegistryOrTableCustomization::GetCurrentValue::__anon634b0be00202(const TSharedPtr<IPropertyHandle>& Handle)
```

Лямбда AST · строки 145–147

```
144 Захват лямбды — []
146 Возвращает Handle.IsValid() && Handle->IsValidHandle()
```

<a id="sym-603052"></a>

## FSoftDataRegistryOrTableCustomization::OnGetDataRegistryTypeValueString

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SoftDataRegistryOrTableCustomization.cpp, строка 173 · function

```
FString FSoftDataRegistryOrTableCustomization::OnGetDataRegistryTypeValueString() const
```

AST · строки 173–182

```
175 Объявляет — const FSoftDataRegistryOrTable CurrentValue = GetCurrentValue();
176 Если (CurrentValue.bUseDataRegistry)
178   Возвращает CurrentValue.RegistryType.ToString()
181 Возвращает LOCTEXT("NoneValue", "None").ToString()
```

<a id="sym-603053"></a>

## FSoftDataRegistryOrTableCustomization::GetOpenDataRegistryAssetVisibility

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SoftDataRegistryOrTableCustomization.cpp, строка 184 · function

```
EVisibility FSoftDataRegistryOrTableCustomization::GetOpenDataRegistryAssetVisibility() const
```

AST · строки 184–188

```
186 Объявляет — const FSoftDataRegistryOrTable CurrentValue = GetCurrentValue();
187 Возвращает (CurrentValue.bUseDataRegistry && CurrentValue.RegistryType.IsValid()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-603054"></a>

## FSoftDataRegistryOrTableCustomization::OnClickOpenDataRegistryAsset

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SoftDataRegistryOrTableCustomization.cpp, строка 190 · function

```
FReply FSoftDataRegistryOrTableCustomization::OnClickOpenDataRegistryAsset()
```

AST · строки 190–206

```
192 Объявляет — const FSoftDataRegistryOrTable CurrentValue = GetCurrentValue();
194 Если (ensure(CurrentValue.bUseDataRegistry))
196   Если (const UDataRegistrySubsystem* DataRegistrySubsystem = UDataRegistrySubsystem::Get())
198     Если (UDataRegistry* DataRegistry = DataRegistrySubsystem->GetRegistryForType(CurrentValue.RegistryType))
200       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(DataRegistry)
205 Возвращает FReply::Handled()
```

<a id="sym-603055"></a>

## FSoftDataRegistryOrTableCustomization::GetOpenDataRegistryAssetTooltip

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SoftDataRegistryOrTableCustomization.cpp, строка 209 · function

```
FText FSoftDataRegistryOrTableCustomization::GetOpenDataRegistryAssetTooltip() const
```

AST · строки 209–227

```
211 Объявляет — const FSoftDataRegistryOrTable CurrentValue = GetCurrentValue();
213 Если (CurrentValue.bUseDataRegistry)
215   Если (const UDataRegistrySubsystem* DataRegistrySubsystem = UDataRegistrySubsystem::Get())
217     Если (UDataRegistry* DataRegistry = DataRegistrySubsystem->GetRegistryForType(CurrentValue.RegistryType))
219       Объявляет — FFormatNamedArguments Args;
220       Вызывает Args.Add(TEXT("Asset"), FText::AsCultureInvariant(DataRegistry->GetName()))
221       Возвращает FText::Format(LOCTEXT("OpenSpecificDataRegistry", "Open '{Asset}' in the editor"), Args)
226 Возвращает LOCTEXT("OpenDataRegistry", "Open the Data Registry in the editor")
```

<a id="sym-603056"></a>

## FSoftDataRegistryOrTableCustomization::CustomizeChildren

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SoftDataRegistryOrTableCustomization.cpp, строка 230 · function

```
void FSoftDataRegistryOrTableCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 230–384

```
232 Объявляет — static auto CheckHandle = [](const TSharedPtr<IPropertyHandle>& Handle) { return Handle.IsValid() && Handle->IsValidHandle(); };
238 Записывает в UseRegistryPropertyHandle значение InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSoftDataRegistryOrTable, bUseDataRegistry))
239 Если (!CheckHandle(UseRegistryPropertyHandle))
241   Завершает вызов без значения
244 Объявляет — TSharedPtr<IPropertyHandle> RegistryTypePropertyHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSoftDataRegistryOrTable, RegistryType));
245 Если (!CheckHandle(RegistryTypePropertyHandle))
247   Завершает вызов без значения
250 Записывает в RegistryTypeNamePropertyHandle значение RegistryTypePropertyHandle->GetChildHandle(FName("Name"))
251 Если (!CheckHandle(RegistryTypeNamePropertyHandle))
253   Завершает вызов без значения
256 Записывает в TablePropertyHandle значение InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FSoftDataRegistryOrTable, Table))
257 Если (!CheckHandle(TablePropertyHandle))
259   Завершает вызов без значения
262 Объявляет — FPropertyComboBoxArgs SelectSourceTypeArgs(UseRegistryPropertyHandle, FOnGetPropertyComboBoxStrings::CreateSP(this, &FSoftDataRegistryOrTableCustomization::GetDataSourceComboStrings), FOnGetPropertyComboBoxValue::CreateSP(this, &FSoftDataRegistryOrTableCustomization::GetDataSourceTypeValueString), FOnPropertyComboBoxValueSelected::CreateSP(this, &FSoftDataRegistryOrTableCustomization::OnDataSourceSelected) );
268 Объявляет — FPropertyComboBoxArgs DataRegistryIdTypeArgs(RegistryTypeNamePropertyHandle, FOnGetPropertyComboBoxStrings::CreateStatic(FDataRegistryEditorModule::GenerateDataRegistryTypeComboBoxStrings, true, RegistryFilterStructName), FOnGetPropertyComboBoxValue::CreateSP(this, &FSoftDataRegistryOrTableCustomization::OnGetDataRegistryTypeValueString));
271 Записывает в DataRegistryIdTypeArgs.ShowSearchForItemCount значение 1
273 Объявляет — auto IsUsingDataRegistry = [PropertyHandleWP = UseRegistryPropertyHandle.ToWeakPtr()]() { bool bResult = false; TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandleWP.Pin(); if (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle()) { PropertyHandle->GetValue(bResult); } return bResult ? EVisibility::Visible : EVisibility::Collapsed; };
286 Объявляет — auto IsUsingDataTable = [PropertyHandleWP = UseRegistryPropertyHandle.ToWeakPtr()]() { bool bResult = false; TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandleWP.Pin(); if (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle()) { PropertyHandle->GetValue(bResult); } return bResult ? EVisibility::Collapsed : EVisibility::Visible; };
299 Объявляет — FUIAction CopyAction;
300 Объявляет — FUIAction PasteAction;
301 Вызывает InStructPropertyHandle->CreateDefaultPropertyCopyPasteActions(CopyAction, PasteAction)
303 Вызывает StructBuilder.AddCustomRow(LOCTEXT("DataTableOrRegistry", "Data Table Or Registry")) .CopyAction(CopyAction) .PasteAction(PasteAction) .NameContent() .HAlign(HAlign_Fill) [ InStructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(800.f) [ SNew(SWrapBox) .UseAllottedSize(true) .Orientation(Orient_Horizontal) .HAlign(HAlign_Fill) + SWrapBox::Slot() .FillEmptySpace(false) [ PropertyCustomizationHelpers::MakePropertyComboBox(SelectSourceTypeArgs) ] + SWrapBox::Slot() .FillEmptySpace(true) [ SNew(SObjectPropertyEntryBox) .PropertyHandle(TablePropertyHandle) .AllowedClass(UDataTable::StaticClass()) .OnShouldFilterAsset(this, &FSoftDataRegistryOrTableCustomization::ShouldFilterDataTableAsset) .Visibility(TAttribute<EVisibility>::Create(IsUsingDataTable)) ] + SWrapBox::Slot() .FillEmptySpace(true) [ SNew(SHorizontalBox) .Visibility(TAttribute<EVisibility>::Create(IsUsingDataRegistry)) + SHorizontalBox::Slot() .AutoWidth() [ PropertyCustomizationHelpers::MakePropertyComboBox(DataRegistryIdTypeArgs) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(1, 0) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(22.0f) .HeightOverride(22.0f) .ToolTipText(this, &FSoftDataRegistryOrTableCustomization::GetOpenDataRegistryAssetTooltip) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &FSoftDataRegistryOrTableCustomization::OnClickOpenDataRegistryAsset) .ContentPadding(0.0f) .IsFocusable(false) .Visibility(this, &FSoftDataRegistryOrTableCustomization::GetOpenDataRegistryAssetVisibility) [ SNew(SImage) .Image(FAppStyle::GetBrush("SystemWideCommands.SummonOpenAssetDialog")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ] ] .OverrideResetToDefault(FResetToDefaultOverride::Create( TAttribute<bool>::CreateLambda([InStructPropertyHandle]() -> bool { return InStructPropertyHandle->IsValidHandle() && InStructPropertyHandle->DiffersFromDefault(); }), FSimpleDelegate::CreateLambda([InStructPropertyHandle]() { if (InStructPropertyHandle->IsValidHandle()) { InStructPropertyHandle->ResetToDefault(); } }) ) )
```

<a id="sym-603057"></a>

## FSoftDataRegistryOrTableCustomization::CustomizeChildren::__anon634b0be00302

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SoftDataRegistryOrTableCustomization.cpp, строка 233 · function

```
FSoftDataRegistryOrTableCustomization::CustomizeChildren::__anon634b0be00302(const TSharedPtr<IPropertyHandle>& Handle)
```

Лямбда AST · строки 233–235

```
232 Захват лямбды — []
234 Возвращает Handle.IsValid() && Handle->IsValidHandle()
```

<a id="sym-603058"></a>

## FSoftDataRegistryOrTableCustomization::CustomizeChildren::__anon634b0be00402

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SoftDataRegistryOrTableCustomization.cpp, строка 274 · function

```
FSoftDataRegistryOrTableCustomization::CustomizeChildren::__anon634b0be00402()
```

Лямбда AST · строки 274–284

```
273 Захват лямбды — [PropertyHandleWP = UseRegistryPropertyHandle.ToWeakPtr()]
275 Объявляет — bool bResult = false;
277 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandleWP.Pin();
279 Если (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle())
281   Вызывает PropertyHandle->GetValue(bResult)
283 Возвращает bResult ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-603059"></a>

## FSoftDataRegistryOrTableCustomization::CustomizeChildren::__anon634b0be00502

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SoftDataRegistryOrTableCustomization.cpp, строка 287 · function

```
FSoftDataRegistryOrTableCustomization::CustomizeChildren::__anon634b0be00502()
```

Лямбда AST · строки 287–296

```
286 Захват лямбды — [PropertyHandleWP = UseRegistryPropertyHandle.ToWeakPtr()]
288 Объявляет — bool bResult = false;
289 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyHandleWP.Pin();
291 Если (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle())
293   Вызывает PropertyHandle->GetValue(bResult)
295 Возвращает bResult ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-603060"></a>

## FSoftDataRegistryOrTableCustomization::CustomizeChildren::__anon634b0be00602

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SoftDataRegistryOrTableCustomization.cpp, строка 372 · function

```
bool FSoftDataRegistryOrTableCustomization::CustomizeChildren::__anon634b0be00602()
```

Лямбда AST · строки 372–374

```
371 Захват лямбды — [InStructPropertyHandle]
373 Возвращает InStructPropertyHandle->IsValidHandle() && InStructPropertyHandle->DiffersFromDefault()
```

<a id="sym-603061"></a>

## FSoftDataRegistryOrTableCustomization::CustomizeChildren::__anon634b0be00702

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SoftDataRegistryOrTableCustomization.cpp, строка 376 · function

```
FSoftDataRegistryOrTableCustomization::CustomizeChildren::__anon634b0be00702()
```

Лямбда AST · строки 376–381

```
375 Захват лямбды — [InStructPropertyHandle]
377 Если (InStructPropertyHandle->IsValidHandle())
379   Вызывает InStructPropertyHandle->ResetToDefault()
```

<a id="sym-603062"></a>

## FSoftDataRegistryOrTableCustomization::MakeInstance

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SoftDataRegistryOrTableCustomization.h, строка 16 · prototype

```
TSharedRef<IPropertyTypeCustomization> FSoftDataRegistryOrTableCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0604.md#sym-603043)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-603063"></a>

## FSoftDataRegistryOrTableCustomization::CustomizeHeader

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SoftDataRegistryOrTableCustomization.h, строка 19 · prototype

```
void FSoftDataRegistryOrTableCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0604.md#sym-603044)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-603064"></a>

## FSoftDataRegistryOrTableCustomization::CustomizeChildren

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SoftDataRegistryOrTableCustomization.h, строка 20 · prototype

```
void FSoftDataRegistryOrTableCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0604.md#sym-603056)

<a id="sym-603065"></a>

## FSoftDataRegistryOrTableCustomization::GetDataSourceComboStrings

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SoftDataRegistryOrTableCustomization.h, строка 23 · prototype

```
void FSoftDataRegistryOrTableCustomization::GetDataSourceComboStrings(TArray<TSharedPtr<FString>> & OutComboBoxStrings,TArray<TSharedPtr<SToolTip>> & OutToolTips,TArray<bool> & OutRestrictedItems) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603045)

<a id="sym-603066"></a>

## FSoftDataRegistryOrTableCustomization::GetDataSourceTypeValueString

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SoftDataRegistryOrTableCustomization.h, строка 24 · prototype

```
FString FSoftDataRegistryOrTableCustomization::GetDataSourceTypeValueString() const
```

[Разбор связанной реализации](symbols-0604.md#sym-603047)

<a id="sym-603067"></a>

## FSoftDataRegistryOrTableCustomization::OnDataSourceSelected

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SoftDataRegistryOrTableCustomization.h, строка 25 · prototype

```
void FSoftDataRegistryOrTableCustomization::OnDataSourceSelected(const FString & String)
```

[Разбор связанной реализации](symbols-0604.md#sym-603048)

<a id="sym-603068"></a>

## FSoftDataRegistryOrTableCustomization::OnGetDataRegistryTypeValueString

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SoftDataRegistryOrTableCustomization.h, строка 26 · prototype

```
FString FSoftDataRegistryOrTableCustomization::OnGetDataRegistryTypeValueString() const
```

[Разбор связанной реализации](symbols-0604.md#sym-603052)

<a id="sym-603069"></a>

## FSoftDataRegistryOrTableCustomization::ShouldFilterDataTableAsset

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SoftDataRegistryOrTableCustomization.h, строка 27 · prototype

```
bool FSoftDataRegistryOrTableCustomization::ShouldFilterDataTableAsset(const struct FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0604.md#sym-603046)

<a id="sym-603070"></a>

## FSoftDataRegistryOrTableCustomization::GetOpenDataRegistryAssetVisibility

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SoftDataRegistryOrTableCustomization.h, строка 29 · prototype

```
EVisibility FSoftDataRegistryOrTableCustomization::GetOpenDataRegistryAssetVisibility() const
```

[Разбор связанной реализации](symbols-0604.md#sym-603053)

<a id="sym-603071"></a>

## FSoftDataRegistryOrTableCustomization::OnClickOpenDataRegistryAsset

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SoftDataRegistryOrTableCustomization.h, строка 30 · prototype

```
FReply FSoftDataRegistryOrTableCustomization::OnClickOpenDataRegistryAsset()
```

[Разбор связанной реализации](symbols-0604.md#sym-603054)

<a id="sym-603072"></a>

## FSoftDataRegistryOrTableCustomization::GetOpenDataRegistryAssetTooltip

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SoftDataRegistryOrTableCustomization.h, строка 31 · prototype

```
FText FSoftDataRegistryOrTableCustomization::GetOpenDataRegistryAssetTooltip() const
```

[Разбор связанной реализации](symbols-0604.md#sym-603055)

<a id="sym-603073"></a>

## FSoftDataRegistryOrTableCustomization::GetCurrentValue

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Private/SoftDataRegistryOrTableCustomization.h, строка 33 · prototype

```
FSoftDataRegistryOrTable FSoftDataRegistryOrTableCustomization::GetCurrentValue() const
```

[Разбор связанной реализации](symbols-0604.md#sym-603050)

<a id="sym-603074"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Public/DataRegistryEditorModule.h, строка 14 · prototype

```
DECLARE_DELEGATE_RetVal(FText,FOnGetDataRegistryDisplayText)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FOnGetDataRegistryDisplayText). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-603075"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Public/DataRegistryEditorModule.h, строка 15 · prototype

```
DECLARE_DELEGATE_OneParam(FOnSetDataRegistryType,FDataRegistryType)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSetDataRegistryType,FDataRegistryType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-603076"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Public/DataRegistryEditorModule.h, строка 16 · prototype

```
DECLARE_DELEGATE_RetVal(FDataRegistryId,FOnGetDataRegistryId)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FDataRegistryId,FOnGetDataRegistryId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-603077"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Public/DataRegistryEditorModule.h, строка 18 · prototype

```
DECLARE_DELEGATE_OneParam(FOnGetCustomDataRegistryItemNames,TArray<FName> &)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGetCustomDataRegistryItemNames,TArray<FName> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-603078"></a>

## FDataRegistryEditorModule::Get

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Public/DataRegistryEditorModule.h, строка 33 · function

```
FDataRegistryEditorModule & FDataRegistryEditorModule::Get()
```

Границы Ctags · строки 33–36

```
35 Возвращает FModuleManager::LoadModuleChecked< FDataRegistryEditorModule >("DataRegistryEditor")
```

<a id="sym-603079"></a>

## FDataRegistryEditorModule::IsAvailable

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Public/DataRegistryEditorModule.h, строка 43 · function

```
bool FDataRegistryEditorModule::IsAvailable()
```

AST · строки 43–46

```
45 Возвращает FModuleManager::Get().IsModuleLoaded( "DataRegistryEditor" )
```

<a id="sym-603080"></a>

## FDataRegistryEditorModule::MakeDataRegistryTypeSelector

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Public/DataRegistryEditorModule.h, строка 56 · prototype

```
UE_API TSharedRef<SWidget> FDataRegistryEditorModule::MakeDataRegistryTypeSelector(FOnGetDataRegistryDisplayText OnGetDisplayText,FOnSetDataRegistryType OnSetType,bool bAllowClear=true,FName FilterStructName=NAME_None)
```

[Разбор связанной реализации](symbols-0603.md#sym-602775)

Комментарий исходника

```
Creates a simple version of a Data Registry Type selector, not bound to a PropertyHandle 

@param OnGetDisplayText Delegate that returns the text to display in body of combo box
@param OnSetType Delegate called when type is changed
@param bAllowClear If true, add None option to top
@param FilterStructName If not empty, restrict to types that use a struct that inherts from something named this
```

<a id="sym-603081"></a>

## FDataRegistryEditorModule::GenerateDataRegistryTypeComboBoxStrings

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Public/DataRegistryEditorModule.h, строка 59 · prototype

```
UE_API void FDataRegistryEditorModule::GenerateDataRegistryTypeComboBoxStrings(TArray<TSharedPtr<FString>> & OutComboBoxStrings,TArray<TSharedPtr<SToolTip>> & OutToolTips,TArray<bool> & OutRestrictedItems,bool bAllowClear,FName FilterStructName)
```

[Разбор связанной реализации](symbols-0603.md#sym-602778)

Комментарий исходника

```
Called to get list of valid data registry types, used by MakeDataRegistryTypeSelector or can be used for a property handle version
```

<a id="sym-603082"></a>

## FDataRegistryEditorModule::MakeDataRegistryItemNameSelector

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Public/DataRegistryEditorModule.h, строка 71 · prototype

```
UE_API TSharedRef<SWidget> FDataRegistryEditorModule::MakeDataRegistryItemNameSelector(FOnGetDataRegistryDisplayText OnGetDisplayText,FOnGetDataRegistryId OnGetId,FOnSetDataRegistryId OnSetId,FOnGetCustomDataRegistryItemNames OnGetCustomItemNames=FOnGetCustomDataRegistryItemNames (),bool bAllowClear=true)
```

[Разбор связанной реализации](symbols-0603.md#sym-602779)

Комментарий исходника

```
Creates a simple version of a Data Registry Item Name selector, not bound to a PropertyHandle.
This will spawn the appropriate tag/combo box UI on click depending on the type

@param OnGetDisplayText Delegate that returns the text to display in body of combo box
@param OnGetId Delegate that should return the current id, used to populate the comobo box on click. Type must be set but name can be none
@param OnSetId Delegate called when item is selected
@param OnGetCustomItemNames Optional delegate to call to get custom names if OnGetId returns CustomContextType
@param bAllowClear If true, add None option to top
```

<a id="sym-603083"></a>

## FDataRegistryEditorModule::GetMenuExtensibilityManager

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Public/DataRegistryEditorModule.h, строка 74 · function

```
TSharedPtr<FExtensibilityManager> FDataRegistryEditorModule::GetMenuExtensibilityManager()
```

AST · строки 74–74

```
74 Возвращает MenuExtensibilityManager
```

<a id="sym-603084"></a>

## FDataRegistryEditorModule::GetToolBarExtensibilityManager

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Public/DataRegistryEditorModule.h, строка 75 · function

```
TSharedPtr<FExtensibilityManager> FDataRegistryEditorModule::GetToolBarExtensibilityManager()
```

AST · строки 75–75

```
75 Возвращает ToolBarExtensibilityManager
```

<a id="sym-603085"></a>

## FDataRegistryEditorModule::StartupModule

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Public/DataRegistryEditorModule.h, строка 79 · prototype

```
UE_API void FDataRegistryEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0603.md#sym-602773)

<a id="sym-603086"></a>

## FDataRegistryEditorModule::ShutdownModule

Plugins/Runtime/DataRegistry/Source/DataRegistryEditor/Public/DataRegistryEditorModule.h, строка 80 · prototype

```
UE_API void FDataRegistryEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0603.md#sym-602774)

<a id="sym-603087"></a>

## FDatabaseSupport::StartupModule

Plugins/Runtime/Database/DatabaseSupport/Source/DatabaseSupport/Private/DatabaseSupport.cpp, строка 8 · prototype

```
void FDatabaseSupport::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-603088"></a>

## FDatabaseSupport::ShutdownModule

Plugins/Runtime/Database/DatabaseSupport/Source/DatabaseSupport/Private/DatabaseSupport.cpp, строка 9 · prototype

```
void FDatabaseSupport::ShutdownModule()
```

[Разбор связанной реализации](symbols-0604.md#sym-603090)

<a id="sym-603089"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Database/DatabaseSupport/Source/DatabaseSupport/Private/DatabaseSupport.cpp, строка 12 · function

```
IMPLEMENT_MODULE(FDatabaseSupport,DatabaseSupport)
```

Границы Ctags · строки 12–17

```
15 Пустое тело функции.
```

<a id="sym-603090"></a>

## FDatabaseSupport::ShutdownModule

Plugins/Runtime/Database/DatabaseSupport/Source/DatabaseSupport/Private/DatabaseSupport.cpp, строка 19 · function

```
void FDatabaseSupport::ShutdownModule()
```

AST · строки 19–23

```
20 Пустое тело функции.
```

<a id="sym-603091"></a>

## FDatabaseColumnInfo::FDatabaseColumnInfo

Plugins/Runtime/Database/DatabaseSupport/Source/DatabaseSupport/Public/Database.h, строка 25 · function

```
FDatabaseColumnInfo::FDatabaseColumnInfo()
```

AST · строки 25–25

```
25 Инициализирует — : DataType(DBT_UNKOWN)
25 Пустое тело функции.
```

<a id="sym-603092"></a>

## FDatabaseColumnInfo::operator ==

Plugins/Runtime/Database/DatabaseSupport/Source/DatabaseSupport/Public/Database.h, строка 34 · function

```
bool FDatabaseColumnInfo::operator ==(const FDatabaseColumnInfo & OtherFDatabaseColumnInfo) const
```

AST · строки 34–37

```
36 Возвращает (ColumnName==OtherFDatabaseColumnInfo.ColumnName) && (DataType==OtherFDatabaseColumnInfo.DataType)
```

<a id="sym-603093"></a>

## FDataBaseRecordSet::MoveToFirst

Plugins/Runtime/Database/DatabaseSupport/Source/DatabaseSupport/Public/Database.h, строка 51 · function

```
void FDataBaseRecordSet::MoveToFirst()
```

AST · строки 51–52

```
52 Пустое тело функции.
```

<a id="sym-603094"></a>

## FDataBaseRecordSet::MoveToNext

Plugins/Runtime/Database/DatabaseSupport/Source/DatabaseSupport/Public/Database.h, строка 54 · function

```
void FDataBaseRecordSet::MoveToNext()
```

AST · строки 54–55

```
55 Пустое тело функции.
```

<a id="sym-603095"></a>

## FDataBaseRecordSet::IsAtEnd

Plugins/Runtime/Database/DatabaseSupport/Source/DatabaseSupport/Public/Database.h, строка 61 · function

```
bool FDataBaseRecordSet::IsAtEnd() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 61–64

```
63 Возвращает true
```

<a id="sym-603096"></a>

## FDataBaseRecordSet::HasError

Plugins/Runtime/Database/DatabaseSupport/Source/DatabaseSupport/Public/Database.h, строка 71 · function

```
bool FDataBaseRecordSet::HasError() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–74

```
73 Возвращает false
```

<a id="sym-603097"></a>

## FDataBaseRecordSet::GetErrorCode

Plugins/Runtime/Database/DatabaseSupport/Source/DatabaseSupport/Public/Database.h, строка 78 · function

```
int32 FDataBaseRecordSet::GetErrorCode() const
```

AST · строки 78–81

```
80 Возвращает 0
```

<a id="sym-603098"></a>

## FDataBaseRecordSet::GetErrorMessage

Plugins/Runtime/Database/DatabaseSupport/Source/DatabaseSupport/Public/Database.h, строка 85 · function

```
FString FDataBaseRecordSet::GetErrorMessage() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает FString()
```

<a id="sym-603099"></a>

## FDataBaseRecordSet::GetRecordCount

Plugins/Runtime/Database/DatabaseSupport/Source/DatabaseSupport/Public/Database.h, строка 93 · function

```
int32 FDataBaseRecordSet::GetRecordCount() const
```

AST · строки 93–96

```
95 Возвращает 0
```

<a id="sym-603100"></a>

## FDataBaseRecordSet::GetString

Plugins/Runtime/Database/DatabaseSupport/Source/DatabaseSupport/Public/Database.h, строка 103 · function

```
FString FDataBaseRecordSet::GetString(const TCHAR * Column) const
```

Возвращает результат TEXT с аргументами "No database connection compiled in.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает TEXT("No database connection compiled in.")
```

<a id="sym-603101"></a>

## FDataBaseRecordSet::GetInt

Plugins/Runtime/Database/DatabaseSupport/Source/DatabaseSupport/Public/Database.h, строка 113 · function

```
int32 FDataBaseRecordSet::GetInt(const TCHAR * Column) const
```

AST · строки 113–116

```
115 Возвращает 0
```

<a id="sym-603102"></a>

## FDataBaseRecordSet::GetFloat

Plugins/Runtime/Database/DatabaseSupport/Source/DatabaseSupport/Public/Database.h, строка 123 · function

```
float FDataBaseRecordSet::GetFloat(const TCHAR * Column) const
```

AST · строки 123–126

```
125 Возвращает 0
```

<a id="sym-603103"></a>

## FDataBaseRecordSet::GetBigInt

Plugins/Runtime/Database/DatabaseSupport/Source/DatabaseSupport/Public/Database.h, строка 133 · function

```
int64 FDataBaseRecordSet::GetBigInt(const TCHAR * Column) const
```

AST · строки 133–136

```
135 Возвращает 0
```

<a id="sym-603104"></a>

## FDataBaseRecordSet::GetColumnNames

Plugins/Runtime/Database/DatabaseSupport/Source/DatabaseSupport/Public/Database.h, строка 142 · function

```
TArray<FDatabaseColumnInfo> FDataBaseRecordSet::GetColumnNames() const
```

AST · строки 142–146

```
144 Объявляет — TArray<FDatabaseColumnInfo> Retval;
145 Возвращает Retval
```

<a id="sym-603105"></a>

## FDataBaseRecordSet::~FDataBaseRecordSet

Plugins/Runtime/Database/DatabaseSupport/Source/DatabaseSupport/Public/Database.h, строка 149 · function

```
FDataBaseRecordSet::~FDataBaseRecordSet()
```

AST · строки 149–150

```
150 Пустое тело функции.
```

<a id="sym-603106"></a>

## FDataBaseRecordSet::TIterator::TIterator

Plugins/Runtime/Database/DatabaseSupport/Source/DatabaseSupport/Public/Database.h, строка 163 · function

```
FDataBaseRecordSet::TIterator::TIterator(FDataBaseRecordSet * InRecordSet)
```

AST · строки 163–167

```
164 Инициализирует — : RecordSet( InRecordSet )
166 Вызывает RecordSet->MoveToFirst()
```

<a id="sym-603107"></a>

## FDataBaseRecordSet::TIterator::operator ++

Plugins/Runtime/Database/DatabaseSupport/Source/DatabaseSupport/Public/Database.h, строка 172 · function

```
void FDataBaseRecordSet::TIterator::operator ++()
```

Передаёт управление RecordSet->MoveToNext без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 172–175

```
174 Вызывает RecordSet->MoveToNext()
```

<a id="sym-603108"></a>

## FDataBaseRecordSet::TIterator::operator bool

Plugins/Runtime/Database/DatabaseSupport/Source/DatabaseSupport/Public/Database.h, строка 178 · function

```
FDataBaseRecordSet::TIterator::operator bool() const
```

Границы Ctags · строки 178–181

```
180 Возвращает !RecordSet->IsAtEnd()
```

<a id="sym-603109"></a>

## FDataBaseRecordSet::TIterator::operator !

Plugins/Runtime/Database/DatabaseSupport/Source/DatabaseSupport/Public/Database.h, строка 183 · function

```
bool FDataBaseRecordSet::TIterator::operator !() const
```

AST · строки 183–186

```
185 Возвращает !(bool)*this
```

<a id="sym-603110"></a>

## FDataBaseRecordSet::TIterator::operator *

Plugins/Runtime/Database/DatabaseSupport/Source/DatabaseSupport/Public/Database.h, строка 189 · function

```
FDataBaseRecordSet * FDataBaseRecordSet::TIterator::operator *() const
```

AST · строки 189–192

```
191 Возвращает RecordSet
```

<a id="sym-603111"></a>

## FDataBaseRecordSet::TIterator::operator ->

Plugins/Runtime/Database/DatabaseSupport/Source/DatabaseSupport/Public/Database.h, строка 193 · function

```
FDataBaseRecordSet * FDataBaseRecordSet::TIterator::operator ->() const
```

AST · строки 193–196

```
195 Возвращает RecordSet
```

<a id="sym-603112"></a>

## FDataBaseConnection::~FDataBaseConnection

Plugins/Runtime/Database/DatabaseSupport/Source/DatabaseSupport/Public/Database.h, строка 212 · function

```
FDataBaseConnection::~FDataBaseConnection()
```

AST · строки 212–213

```
213 Пустое тело функции.
```

<a id="sym-603113"></a>

## FDataBaseConnection::Open

Plugins/Runtime/Database/DatabaseSupport/Source/DatabaseSupport/Public/Database.h, строка 224 · function

```
bool FDataBaseConnection::Open(const TCHAR * ConnectionString,const TCHAR * RemoteConnectionIP,const TCHAR * RemoteConnectionStringOverride)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 224–227

```
226 Возвращает false
```

<a id="sym-603114"></a>

## FDataBaseConnection::Close

Plugins/Runtime/Database/DatabaseSupport/Source/DatabaseSupport/Public/Database.h, строка 232 · function

```
void FDataBaseConnection::Close()
```

AST · строки 232–233

```
233 Пустое тело функции.
```

<a id="sym-603115"></a>

## FDataBaseConnection::Execute

Plugins/Runtime/Database/DatabaseSupport/Source/DatabaseSupport/Public/Database.h, строка 242 · function

```
bool FDataBaseConnection::Execute(const TCHAR * CommandString)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 242–245

```
244 Возвращает false
```

<a id="sym-603116"></a>

## FDataBaseConnection::Execute

Plugins/Runtime/Database/DatabaseSupport/Source/DatabaseSupport/Public/Database.h, строка 256 · function

```
bool FDataBaseConnection::Execute(const TCHAR * CommandString,FDataBaseRecordSet * & RecordSet)
```

AST · строки 256–260

```
258 Записывает в RecordSet значение nullptr
259 Возвращает false
```

<a id="sym-603117"></a>

## FDataBaseConnection::Execute

Plugins/Runtime/Database/DatabaseSupport/Source/DatabaseSupport/Public/Database.h, строка 271 · function

```
bool FDataBaseConnection::Execute(const TCHAR * CommandString,TUniquePtr<FDataBaseRecordSet> & RecordSet)
```

AST · строки 271–277

```
273 Объявляет — FDataBaseRecordSet* RecordSetRaw = nullptr;
274 Объявляет — bool bRet = Execute(CommandString, RecordSetRaw);
275 Вызывает RecordSet.Reset(RecordSetRaw)
276 Возвращает bRet
```

<a id="sym-603118"></a>

## IDatabaseSupport::Get

Plugins/Runtime/Database/DatabaseSupport/Source/DatabaseSupport/Public/DatabaseSupport.h, строка 23 · function

```
IDatabaseSupport & IDatabaseSupport::Get()
```

Границы Ctags · строки 23–26

```
25 Возвращает FModuleManager::LoadModuleChecked<IDatabaseSupport>("DatabaseSupport")
```

<a id="sym-603119"></a>

## IDatabaseSupport::IsAvailable

Plugins/Runtime/Database/DatabaseSupport/Source/DatabaseSupport/Public/DatabaseSupport.h, строка 33 · function

```
bool IDatabaseSupport::IsAvailable()
```

AST · строки 33–36

```
35 Возвращает FModuleManager::Get().IsModuleLoaded("DatabaseSupport")
```

<a id="sym-603120"></a>

## ExecuteDBProxyCommand

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Private/RemoteDatabaseConnection.cpp, строка 14 · function

```
bool ExecuteDBProxyCommand(FSocket * Socket,const FString & Cmd)
```

AST · строки 14–31

```
16 Вызывает check(Socket)
18 Объявляет — const int32 CmdStrLength = Cmd.Len() + 1;
21 Объявляет — TCHAR *SendBuf = (TCHAR*)FMemory::Malloc(CmdStrLength * sizeof(TCHAR));
22 Вызывает FMemory::Memcpy(SendBuf, *Cmd, CmdStrLength * sizeof(TCHAR))
23 Вызывает NETWORK_ORDER_TCHARARRAY(SendBuf)
25 Объявляет — int32 BytesSent = 0;
26 Объявляет — bool bRet = Socket->Send((uint8*)SendBuf, CmdStrLength * sizeof(TCHAR), BytesSent);
28 Вызывает FMemory::Free(SendBuf)
30 Возвращает bRet
```

<a id="sym-603121"></a>

## FRemoteDatabaseConnection::FRemoteDatabaseConnection

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Private/RemoteDatabaseConnection.cpp, строка 37 · function

```
FRemoteDatabaseConnection::FRemoteDatabaseConnection()
```

AST · строки 37–40

```
38 Инициализирует — : Socket(nullptr)
39 Пустое тело функции.
```

<a id="sym-603122"></a>

## FRemoteDatabaseConnection::~FRemoteDatabaseConnection

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Private/RemoteDatabaseConnection.cpp, строка 45 · function

```
FRemoteDatabaseConnection::~FRemoteDatabaseConnection()
```

AST · строки 45–55

```
47 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
48 Вызывает check(SocketSubsystem)
50 Если (Socket)
52   Вызывает SocketSubsystem->DestroySocket(Socket)
53   Записывает в Socket значение nullptr
```

<a id="sym-603123"></a>

## FRemoteDatabaseConnection::Open

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Private/RemoteDatabaseConnection.cpp, строка 66 · function

```
bool FRemoteDatabaseConnection::Open(const TCHAR * ConnectionString,const TCHAR * RemoteConnectionIP,const TCHAR * RemoteConnectionStringOverride)
```

AST · строки 66–96

```
68 Объявляет — bool bIsValid = false;
69 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
70 Вызывает check(SocketSubsystem)
72 Объявляет — TSharedRef<FInternetAddr> Address = SocketSubsystem->CreateInternetAddr();
73 Вызывает Address->SetIp(RemoteConnectionIP, bIsValid)
74 Вызывает Address->SetPort(10500)
77 Если (SocketSubsystem->RequiresEncryptedPackets() == false && Socket == nullptr)
79   Записывает в Socket значение SocketSubsystem->CreateSocket(NAME_Stream, TEXT("remote database connection"), Address->GetProtocolType())
81 Иначе
83   Записывает в bIsValid значение false
86 Если (bIsValid && Socket)
88   Записывает в bIsValid значение Socket->Connect(*Address)
90   Если (bIsValid && RemoteConnectionStringOverride)
92     Вызывает SetConnectionString(RemoteConnectionStringOverride)
95 Возвращает bIsValid
```

<a id="sym-603124"></a>

## FRemoteDatabaseConnection::Close

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Private/RemoteDatabaseConnection.cpp, строка 101 · function

```
void FRemoteDatabaseConnection::Close()
```

AST · строки 101–107

```
103 Если ( Socket )
105   Вызывает Socket->Close()
```

<a id="sym-603125"></a>

## FRemoteDatabaseConnection::Execute

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Private/RemoteDatabaseConnection.cpp, строка 116 · function

```
bool FRemoteDatabaseConnection::Execute(const TCHAR * CommandString)
```

AST · строки 116–119

```
118 Возвращает ExecuteDBProxyCommand(Socket, FString::Printf(TEXT("<command results=\"false\">%s</command>"), CommandString))
```

<a id="sym-603126"></a>

## FRemoteDatabaseConnection::Execute

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Private/RemoteDatabaseConnection.cpp, строка 130 · function

```
bool FRemoteDatabaseConnection::Execute(const TCHAR * CommandString,FDataBaseRecordSet * & RecordSet)
```

AST · строки 130–149

```
132 Записывает в RecordSet значение NULL
133 Объявляет — bool bRetVal = ExecuteDBProxyCommand(Socket, FString::Printf(TEXT("<command results=\"true\">%s</command>"), CommandString));
134 Объявляет — int32 ResultID = 0;
135 Объявляет — int32 BytesRead;
137 Если (bRetVal)
139   Вызывает Socket->Recv((uint8*)&ResultID, sizeof(int32), BytesRead)
140   Записывает в bRetVal значение BytesRead == sizeof(int32)
142   Если (bRetVal)
144     Записывает в RecordSet значение new FRemoteDataBaseRecordSet(ResultID, Socket)
148 Возвращает bRetVal
```

<a id="sym-603127"></a>

## FRemoteDatabaseConnection::SetConnectionString

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Private/RemoteDatabaseConnection.cpp, строка 156 · function

```
bool FRemoteDatabaseConnection::SetConnectionString(const TCHAR * ConnectionString)
```

AST · строки 156–159

```
158 Возвращает ExecuteDBProxyCommand(Socket, FString::Printf(TEXT("<connectionString>%s</connectionString>"), ConnectionString))
```

<a id="sym-603128"></a>

## FRemoteDataBaseRecordSet::MoveToFirst

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Private/RemoteDatabaseConnection.cpp, строка 164 · function

```
void FRemoteDataBaseRecordSet::MoveToFirst()
```

AST · строки 164–167

```
166 Вызывает ExecuteDBProxyCommand(Socket, FString::Printf(TEXT("<movetofirst resultset=\"%s\"/>"), *ID))
```

<a id="sym-603129"></a>

## FRemoteDataBaseRecordSet::MoveToNext

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Private/RemoteDatabaseConnection.cpp, строка 170 · function

```
void FRemoteDataBaseRecordSet::MoveToNext()
```

AST · строки 170–173

```
172 Вызывает ExecuteDBProxyCommand(Socket, FString::Printf(TEXT("<movetonext resultset=\"%s\"/>"), *ID))
```

<a id="sym-603130"></a>

## FRemoteDataBaseRecordSet::IsAtEnd

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Private/RemoteDatabaseConnection.cpp, строка 180 · function

```
bool FRemoteDataBaseRecordSet::IsAtEnd() const
```

AST · строки 180–194

```
182 Вызывает ExecuteDBProxyCommand(Socket, FString::Printf(TEXT("<isatend resultset=\"%s\"/>"), *ID))
184 Объявляет — int32 BytesRead;
185 Объявляет — bool bResult;
186 Вызывает Socket->Recv((uint8*)&bResult, sizeof(bool), BytesRead)
188 Если (BytesRead != sizeof(bool))
190   Записывает в bResult значение false
193 Возвращает bResult
```

<a id="sym-603131"></a>

## FRemoteDataBaseRecordSet::GetString

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Private/RemoteDatabaseConnection.cpp, строка 201 · function

```
FString FRemoteDataBaseRecordSet::GetString(const TCHAR * Column) const
```

AST · строки 201–235

```
203 Вызывает ExecuteDBProxyCommand(Socket, FString::Printf(TEXT("<getstring resultset=\"%s\">%s</getstring>"), *ID, Column))
205 Объявляет — const int32 BUFSIZE = 2048;
206 Объявляет — int32 BytesRead;
207 Объявляет — int32 StrLength;
208 Объявляет — TCHAR Buf[BUFSIZE];
210 Вызывает Socket->Recv((uint8*)&StrLength, sizeof(int32), BytesRead)
212 Записывает в StrLength значение NETWORK_ORDER32(StrLength)
214 Если (BytesRead != sizeof(int32) || StrLength <= 0)
216   Возвращает TEXT("")
219 Если (StrLength > BUFSIZE - 1)
221   Записывает в StrLength значение BUFSIZE - 1
224 Вызывает Socket->Recv((uint8*)Buf, StrLength * sizeof(TCHAR), BytesRead)
227 Обновляет BytesRead операцией -= с BytesRead & 1
228 Обновляет BytesRead операцией >>= с 1
229 Записывает в Buf[BytesRead - 1] значение 0
232 Вызывает NETWORK_ORDER_TCHARARRAY(Buf)
234 Возвращает FString(Buf)
```

<a id="sym-603132"></a>

## FRemoteDataBaseRecordSet::GetInt

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Private/RemoteDatabaseConnection.cpp, строка 242 · function

```
int32 FRemoteDataBaseRecordSet::GetInt(const TCHAR * Column) const
```

AST · строки 242–252

```
244 Вызывает ExecuteDBProxyCommand(Socket, FString::Printf(TEXT("<getint resultset=\"%s\">%s</getint>"), *ID, Column))
246 Объявляет — int32 BytesRead;
247 Объявляет — int32 Value;
249 Вызывает Socket->Recv((uint8*)&Value, sizeof(int32), BytesRead)
251 Возвращает NETWORK_ORDER32(Value)
```

<a id="sym-603133"></a>

## FRemoteDataBaseRecordSet::GetFloat

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Private/RemoteDatabaseConnection.cpp, строка 259 · function

```
float FRemoteDataBaseRecordSet::GetFloat(const TCHAR * Column) const
```

AST · строки 259–273

```
261 Вызывает ExecuteDBProxyCommand(Socket, FString::Printf(TEXT("<getfloat resultset=\"%s\">%s</getfloat>"), *ID, Column))
263 Объявляет — int32 BytesRead;
264 Объявляет — int32 Temp;
266 Вызывает Socket->Recv((uint8*)&Temp, sizeof(int32), BytesRead)
268 Записывает в Temp значение NETWORK_ORDER32(Temp)
270 Объявляет — float Value = *((float*)&Temp);
272 Возвращает Value
```

<a id="sym-603134"></a>

## FRemoteDataBaseRecordSet::FRemoteDataBaseRecordSet

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Private/RemoteDatabaseConnection.cpp, строка 276 · function

```
FRemoteDataBaseRecordSet::FRemoteDataBaseRecordSet(int32 ResultSetID,FSocket * Connection)
```

AST · строки 276–284

```
276 Инициализирует — : Socket(nullptr)
278 Вызывает check(ResultSetID >= 0)
279 Вызывает check(Connection)
282 Записывает в Socket значение Connection
283 Записывает в ID значение FString::Printf(TEXT("%i"), ResultSetID)
```

<a id="sym-603135"></a>

## FRemoteDataBaseRecordSet::~FRemoteDataBaseRecordSet

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Private/RemoteDatabaseConnection.cpp, строка 287 · function

```
FRemoteDataBaseRecordSet::~FRemoteDataBaseRecordSet()
```

AST · строки 287–291

```
290 Вызывает ExecuteDBProxyCommand(Socket, FString::Printf(TEXT("<closeresultset resultset=\"%s\"/>"), *ID))
```

<a id="sym-603136"></a>

## FRemoteDatabaseSupport::StartupModule

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Private/RemoteDatabaseSupport.cpp, строка 8 · prototype

```
void FRemoteDatabaseSupport::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-603137"></a>

## FRemoteDatabaseSupport::ShutdownModule

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Private/RemoteDatabaseSupport.cpp, строка 9 · prototype

```
void FRemoteDatabaseSupport::ShutdownModule()
```

[Разбор связанной реализации](symbols-0604.md#sym-603139)

<a id="sym-603138"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Private/RemoteDatabaseSupport.cpp, строка 12 · function

```
IMPLEMENT_MODULE(FRemoteDatabaseSupport,RemoteDatabaseSupport)
```

Границы Ctags · строки 12–17

```
15 Пустое тело функции.
```

<a id="sym-603139"></a>

## FRemoteDatabaseSupport::ShutdownModule

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Private/RemoteDatabaseSupport.cpp, строка 19 · function

```
void FRemoteDatabaseSupport::ShutdownModule()
```

AST · строки 19–23

```
20 Пустое тело функции.
```

<a id="sym-603140"></a>

## FRemoteDatabaseConnection::FRemoteDatabaseConnection

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Public/RemoteDatabaseConnection.h, строка 23 · prototype

```
FRemoteDatabaseConnection::FRemoteDatabaseConnection()
```

[Разбор связанной реализации](symbols-0604.md#sym-603121)

Комментарий исходника

```
Constructor.
```

<a id="sym-603141"></a>

## FRemoteDatabaseConnection::~FRemoteDatabaseConnection

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Public/RemoteDatabaseConnection.h, строка 28 · prototype

```
FRemoteDatabaseConnection::~FRemoteDatabaseConnection()
```

[Разбор связанной реализации](symbols-0604.md#sym-603122)

Комментарий исходника

```
Destructor.
```

<a id="sym-603142"></a>

## FRemoteDatabaseConnection::Open

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Public/RemoteDatabaseConnection.h, строка 39 · prototype

```
bool FRemoteDatabaseConnection::Open(const TCHAR * ConnectionString,const TCHAR * RemoteConnectionIP,const TCHAR * RemoteConnectionStringOverride)
```

[Разбор связанной реализации](symbols-0604.md#sym-603123)

Комментарий исходника

```
Opens a connection to the database.

@param	ConnectionString	Connection string passed to database layer
@param   RemoteConnectionIP  The IP address which the RemoteConnection should connect to
@param   RemoteConnectionStringOverride  The connection string which the RemoteConnection is going to utilize

@return	true if connection was successfully established, false otherwise
```

<a id="sym-603143"></a>

## FRemoteDatabaseConnection::Close

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Public/RemoteDatabaseConnection.h, строка 44 · prototype

```
void FRemoteDatabaseConnection::Close()
```

[Разбор связанной реализации](symbols-0604.md#sym-603124)

Комментарий исходника

```
Closes connection to database.
```

<a id="sym-603144"></a>

## FRemoteDatabaseConnection::Execute

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Public/RemoteDatabaseConnection.h, строка 53 · prototype

```
bool FRemoteDatabaseConnection::Execute(const TCHAR * CommandString)
```

[Разбор связанной реализации](symbols-0604.md#sym-603125)

Комментарий исходника

```
Executes the passed in command on the database.

@param CommandString		Command to execute

@return true if execution was successful, false otherwise
```

<a id="sym-603145"></a>

## FRemoteDatabaseConnection::Execute

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Public/RemoteDatabaseConnection.h, строка 64 · prototype

```
bool FRemoteDatabaseConnection::Execute(const TCHAR * CommandString,FDataBaseRecordSet * & RecordSet)
```

[Разбор связанной реализации](symbols-0604.md#sym-603126)

Комментарий исходника

```
Executes the passed in command on the database. The caller is responsible for deleting
the created RecordSet.

@param CommandString		Command to execute
@param RecordSet			Reference to recordset pointer that is going to hold result

@return true if execution was successful, false otherwise
```

<a id="sym-603146"></a>

## FRemoteDatabaseConnection::SetConnectionString

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Public/RemoteDatabaseConnection.h, строка 71 · prototype

```
bool FRemoteDatabaseConnection::SetConnectionString(const TCHAR * ConnectionString)
```

[Разбор связанной реализации](symbols-0604.md#sym-603127)

Комментарий исходника

```
Sets the connection string to be used for this connection in the DB proxy.

@param	ConnectionString	The new connection string to use.
```

<a id="sym-603147"></a>

## FRemoteDataBaseRecordSet::MoveToFirst

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Public/RemoteDatabaseConnection.h, строка 89 · prototype

```
void FRemoteDataBaseRecordSet::MoveToFirst()
```

[Разбор связанной реализации](symbols-0604.md#sym-603128)

Комментарий исходника

```
Moves to the first record in the set.
```

<a id="sym-603148"></a>

## FRemoteDataBaseRecordSet::MoveToNext

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Public/RemoteDatabaseConnection.h, строка 92 · prototype

```
void FRemoteDataBaseRecordSet::MoveToNext()
```

[Разбор связанной реализации](symbols-0604.md#sym-603129)

Комментарий исходника

```
Moves to the next record in the set.
```

<a id="sym-603149"></a>

## FRemoteDataBaseRecordSet::IsAtEnd

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Public/RemoteDatabaseConnection.h, строка 99 · prototype

```
bool FRemoteDataBaseRecordSet::IsAtEnd() const
```

[Разбор связанной реализации](symbols-0604.md#sym-603130)

Комментарий исходника

```
Returns whether we are at the end.

@return true if at the end, false otherwise
```

<a id="sym-603150"></a>

## FRemoteDataBaseRecordSet::GetString

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Public/RemoteDatabaseConnection.h, строка 107 · prototype

```
FString FRemoteDataBaseRecordSet::GetString(const TCHAR * Column) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603131)

Комментарий исходника

```
Returns a string associated with the passed in field/ column for the current row.

@param	Column	Name of column to retrieve data for in current row
```

<a id="sym-603151"></a>

## FRemoteDataBaseRecordSet::GetInt

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Public/RemoteDatabaseConnection.h, строка 114 · prototype

```
int32 FRemoteDataBaseRecordSet::GetInt(const TCHAR * Column) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603132)

Комментарий исходника

```
Returns an integer associated with the passed in field/ column for the current row.

@param	Column	Name of column to retrieve data for in current row
```

<a id="sym-603152"></a>

## FRemoteDataBaseRecordSet::GetFloat

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Public/RemoteDatabaseConnection.h, строка 121 · prototype

```
float FRemoteDataBaseRecordSet::GetFloat(const TCHAR * Column) const
```

[Разбор связанной реализации](symbols-0604.md#sym-603133)

Комментарий исходника

```
Returns a float associated with the passed in field/ column for the current row.

@param	Column	Name of column to retrieve data for in current row
```

<a id="sym-603153"></a>

## FRemoteDataBaseRecordSet::FRemoteDataBaseRecordSet

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Public/RemoteDatabaseConnection.h, строка 124 · prototype

```
FRemoteDataBaseRecordSet::FRemoteDataBaseRecordSet(int32 ResultSetID,FSocket * Connection)
```

[Разбор связанной реализации](symbols-0604.md#sym-603134)

Комментарий исходника

```
Constructor.
```

<a id="sym-603154"></a>

## FRemoteDataBaseRecordSet::~FRemoteDataBaseRecordSet

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Public/RemoteDatabaseConnection.h, строка 127 · prototype

```
FRemoteDataBaseRecordSet::~FRemoteDataBaseRecordSet()
```

[Разбор связанной реализации](symbols-0604.md#sym-603135)

Комментарий исходника

```
Virtual destructor as class has virtual functions.
```

<a id="sym-603155"></a>

## IRemoteDatabaseSupport::Get

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Public/RemoteDatabaseSupport.h, строка 23 · function

```
IRemoteDatabaseSupport & IRemoteDatabaseSupport::Get()
```

Границы Ctags · строки 23–26

```
25 Возвращает FModuleManager::LoadModuleChecked<IRemoteDatabaseSupport>("RemoteDatabaseSupport")
```

<a id="sym-603156"></a>

## IRemoteDatabaseSupport::IsAvailable

Plugins/Runtime/Database/RemoteDatabaseSupport/Source/RemoteDatabaseSupport/Public/RemoteDatabaseSupport.h, строка 33 · function

```
bool IRemoteDatabaseSupport::IsAvailable()
```

AST · строки 33–36

```
35 Возвращает FModuleManager::Get().IsModuleLoaded("RemoteDatabaseSupport")
```

<a id="sym-603157"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteCore.cpp, строка 6 · function

```
IMPLEMENT_MODULE(FSQLiteCore,SQLiteCore)
```

Передаёт управление StaticInitializeSQLite без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 6–11

```
10 Вызывает StaticInitializeSQLite()
```

<a id="sym-603158"></a>

## FSQLiteCore::ShutdownModule

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteCore.cpp, строка 13 · function

```
void FSQLiteCore::ShutdownModule()
```

Передаёт управление StaticShutdownSQLite без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает StaticShutdownSQLite()
```

<a id="sym-603159"></a>

## FSQLiteCore::StaticInitializeSQLite

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteCore.cpp, строка 18 · function

```
void FSQLiteCore::StaticInitializeSQLite()
```

AST · строки 18–33

```
20 Если (!bInitializedSQLite)
23   Ветка препроцессора — #if SQLITE_OS_OTHER
24     Объявляет — extern int sqlite3_ue_config();
25     Если (sqlite3_ue_config() != SQLITE_OK)
27       Завершает вызов без значения
31   Записывает в bInitializedSQLite значение sqlite3_initialize() == SQLITE_OK
```

<a id="sym-603160"></a>

## FSQLiteCore::StaticShutdownSQLite

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteCore.cpp, строка 35 · function

```
void FSQLiteCore::StaticShutdownSQLite()
```

AST · строки 35–41

```
37 Если (bInitializedSQLite)
39   Вызывает sqlite3_shutdown()
```

<a id="sym-603161"></a>

## FSQLiteCore::StartupModule

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteCore.h, строка 11 · prototype

```
void FSQLiteCore::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-603162"></a>

## FSQLiteCore::ShutdownModule

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteCore.h, строка 12 · prototype

```
void FSQLiteCore::ShutdownModule()
```

[Разбор связанной реализации](symbols-0604.md#sym-603158)

<a id="sym-603163"></a>

## FSQLiteCore::StaticInitializeSQLite

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteCore.h, строка 15 · prototype

```
void FSQLiteCore::StaticInitializeSQLite()
```

[Разбор связанной реализации](symbols-0604.md#sym-603159)

Комментарий исходника

```
Initialize SQLite (if it hasn't been already)
```

<a id="sym-603164"></a>

## FSQLiteCore::StaticShutdownSQLite

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteCore.h, строка 18 · prototype

```
void FSQLiteCore::StaticShutdownSQLite()
```

[Разбор связанной реализации](symbols-0604.md#sym-603160)

Комментарий исходника

```
Shutdown SQLite (if it was initialized)
```

<a id="sym-603165"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteDatabase.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSQLiteDatabase,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-603166"></a>

## FSQLiteDatabase::FSQLiteDatabase

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteDatabase.cpp, строка 16 · function

```
FSQLiteDatabase::FSQLiteDatabase()
```

AST · строки 16–21

```
17 Инициализирует — : Database(nullptr)
20 Вызывает FSQLiteCore::StaticInitializeSQLite()
```

<a id="sym-603167"></a>

## FSQLiteDatabase::~FSQLiteDatabase

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteDatabase.cpp, строка 23 · function

```
FSQLiteDatabase::~FSQLiteDatabase()
```

AST · строки 23–26

```
25 Вызывает checkf(!Database, TEXT("Destructor called while an SQLite database was still open. Did you forget to call Close?"))
```

<a id="sym-603168"></a>

## FSQLiteDatabase::FSQLiteDatabase

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteDatabase.cpp, строка 28 · function

```
FSQLiteDatabase::FSQLiteDatabase(FSQLiteDatabase && Other)
```

AST · строки 28–32

```
29 Инициализирует — : Database(Other.Database)
31 Записывает в Other.Database значение nullptr
```

<a id="sym-603169"></a>

## FSQLiteDatabase::operator =

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteDatabase.cpp, строка 34 · function

```
FSQLiteDatabase & FSQLiteDatabase::operator =(FSQLiteDatabase && Other)
```

Границы Ctags · строки 34–44

```
36 Если (this != &Other)
38   Вызывает Close()
40   Записывает в Database значение Other.Database
41   Записывает в Other.Database значение nullptr
43 Возвращает *this
```

<a id="sym-603170"></a>

## FSQLiteDatabase::IsValid

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteDatabase.cpp, строка 46 · function

```
bool FSQLiteDatabase::IsValid() const
```

Результат определяет оператор != для левого операнда Database и правого операнда nullptr.

AST · строки 46–49

```
48 Возвращает Database != nullptr
```

<a id="sym-603171"></a>

## FSQLiteDatabase::Open

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteDatabase.cpp, строка 51 · function

```
bool FSQLiteDatabase::Open(const TCHAR * InFilename,const ESQLiteDatabaseOpenMode InOpenMode)
```

AST · строки 51–97

```
53 Если (Database)
55   Возвращает false
58 Записывает в OriginalPath значение InFilename
59 Записывает в ShortName значение FPaths::GetBaseFilename(InFilename)
61 Объявляет — int32 OpenFlags = 0;
62 Выбор ветви — switch (InOpenMode)
64   Ветка ESQLiteDatabaseOpenMode::ReadOnly
65     Записывает в OpenFlags значение SQLITE_OPEN_READONLY
66     Выходит из ближайшего цикла или switch — break;
67   Ветка ESQLiteDatabaseOpenMode::ReadWrite
68     Записывает в OpenFlags значение SQLITE_OPEN_READWRITE
69     Выходит из ближайшего цикла или switch — break;
70   Ветка ESQLiteDatabaseOpenMode::ReadWriteCreate
71     Записывает в OpenFlags значение SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE
72     Выходит из ближайшего цикла или switch — break;
74 Вызывает checkf(OpenFlags != 0, TEXT("SQLite open flags were zero! Unhandled ESQLiteDatabaseOpenMode?"))
76 Если (OpenFlags & SQLITE_OPEN_CREATE)
79   Вызывает IFileManager::Get().MakeDirectory(*FPaths::GetPath(InFilename), true)
82 Если (sqlite3_open_v2(TCHAR_TO_UTF8(InFilename), &Database, OpenFlags, nullptr) != SQLITE_OK)
84   Если (Database)
86     Вызывает UE_LOGF(LogSQLiteDatabase, Warning, "Failed to open database '%ls': %ls", InFilename, *GetLastError())
89     Вызывает sqlite3_close(Database)
90     Записывает в Database значение nullptr
92   Возвращает false
94 Вызывает UE_LOGF(LogSQLiteDatabase, Log, "Opened database '%ls'", InFilename)
96 Возвращает true
```

<a id="sym-603172"></a>

## FSQLiteDatabase::Close

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteDatabase.cpp, строка 99 · function

```
bool FSQLiteDatabase::Close()
```

AST · строки 99–114

```
101 Если (!Database)
103   Возвращает false
106 Объявляет — const int32 Result = sqlite3_close(Database);
107 Если (Result != SQLITE_OK)
109   Возвращает false
112 Записывает в Database значение nullptr
113 Возвращает true
```

<a id="sym-603173"></a>

## FSQLiteDatabase::GetFilename

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteDatabase.cpp, строка 116 · function

```
FString FSQLiteDatabase::GetFilename() const
```

AST · строки 116–124

```
118 Объявляет — const char* FilenameStr = Database ? sqlite3_db_filename(Database, "main") : nullptr;
119 Если (FilenameStr)
121   Возвращает UTF8_TO_TCHAR(FilenameStr)
123 Возвращает FString()
```

<a id="sym-603174"></a>

## FSQLiteDatabase::GetApplicationId

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteDatabase.cpp, строка 126 · function

```
bool FSQLiteDatabase::GetApplicationId(int32 & OutApplicationId) const
```

AST · строки 126–133

```
128 Возвращает const_cast<FSQLiteDatabase*>(this)->Execute(TEXT("PRAGMA application_id;"), [&OutApplicationId](const FSQLitePreparedStatement& InStatement) { InStatement.GetColumnValueByIndex(0, OutApplicationId); return ESQLitePreparedStatementExecuteRowResult::Stop; }) == 1
```

<a id="sym-603175"></a>

## FSQLiteDatabase::GetApplicationId::__anonb87edf230102

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteDatabase.cpp, строка 129 · function

```
FSQLiteDatabase::GetApplicationId::__anonb87edf230102(const FSQLitePreparedStatement& InStatement)
```

Лямбда AST · строки 129–132

```
128 Захват лямбды — [&OutApplicationId]
130 Вызывает InStatement.GetColumnValueByIndex(0, OutApplicationId)
131 Возвращает ESQLitePreparedStatementExecuteRowResult::Stop
```

<a id="sym-603176"></a>

## FSQLiteDatabase::SetApplicationId

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteDatabase.cpp, строка 135 · function

```
bool FSQLiteDatabase::SetApplicationId(const int32 InApplicationId)
```

AST · строки 135–138

```
137 Возвращает Execute(*FString::Printf(TEXT("PRAGMA application_id = %d;"), InApplicationId))
```

<a id="sym-603177"></a>

## FSQLiteDatabase::GetUserVersion

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteDatabase.cpp, строка 140 · function

```
bool FSQLiteDatabase::GetUserVersion(int32 & OutUserVersion) const
```

AST · строки 140–147

```
142 Возвращает const_cast<FSQLiteDatabase*>(this)->Execute(TEXT("PRAGMA user_version;"), [&OutUserVersion](const FSQLitePreparedStatement& InStatement) { InStatement.GetColumnValueByIndex(0, OutUserVersion); return ESQLitePreparedStatementExecuteRowResult::Stop; }) == 1
```

<a id="sym-603178"></a>

## FSQLiteDatabase::GetUserVersion::__anonb87edf230202

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteDatabase.cpp, строка 143 · function

```
FSQLiteDatabase::GetUserVersion::__anonb87edf230202(const FSQLitePreparedStatement& InStatement)
```

Лямбда AST · строки 143–146

```
142 Захват лямбды — [&OutUserVersion]
144 Вызывает InStatement.GetColumnValueByIndex(0, OutUserVersion)
145 Возвращает ESQLitePreparedStatementExecuteRowResult::Stop
```

<a id="sym-603179"></a>

## FSQLiteDatabase::SetUserVersion

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteDatabase.cpp, строка 149 · function

```
bool FSQLiteDatabase::SetUserVersion(const int32 InUserVersion)
```

AST · строки 149–152

```
151 Возвращает Execute(*FString::Printf(TEXT("PRAGMA user_version = %d;"), InUserVersion))
```

<a id="sym-603180"></a>

## FSQLiteDatabase::Execute

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteDatabase.cpp, строка 154 · function

```
bool FSQLiteDatabase::Execute(const TCHAR * InStatement)
```

AST · строки 154–170

```
156 Если (!Database)
158   Возвращает false
162 Объявляет — FSQLitePreparedStatement Statement(*this, InStatement);
163 Если (!Statement.IsValid())
165   Возвращает false
169 Возвращает Statement.Execute()
```

<a id="sym-603181"></a>

## FSQLiteDatabase::Execute

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteDatabase.cpp, строка 172 · function

```
int64 FSQLiteDatabase::Execute(const TCHAR * InStatement,TFunctionRef<ESQLitePreparedStatementExecuteRowResult (const FSQLitePreparedStatement &)> InCallback)
```

AST · строки 172–188

```
174 Если (!Database)
176   Возвращает false
180 Объявляет — FSQLitePreparedStatement Statement(*this, InStatement);
181 Если (!Statement.IsValid())
183   Возвращает false
187 Возвращает Statement.Execute(InCallback)
```

<a id="sym-603182"></a>

## FSQLiteDatabase::PrepareStatement

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteDatabase.cpp, строка 190 · function

```
FSQLitePreparedStatement FSQLiteDatabase::PrepareStatement(const TCHAR * InStatement,const ESQLitePreparedStatementFlags InFlags)
```

AST · строки 190–195

```
192 Возвращает Database ? FSQLitePreparedStatement(*this, InStatement, InFlags) : FSQLitePreparedStatement()
```

<a id="sym-603183"></a>

## FSQLiteDatabase::GetErrorForCode

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteDatabase.cpp, строка 197 · function

```
FString FSQLiteDatabase::GetErrorForCode(const int32 ResultCode)
```

AST · строки 197–204

```
199 Если (const char* ErrorStr = sqlite3_errstr(ResultCode))
201   Возвращает UTF8_TO_TCHAR(ErrorStr)
203 Возвращает FString()
```

<a id="sym-603184"></a>

## FSQLiteDatabase::GetLastError

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteDatabase.cpp, строка 206 · function

```
FString FSQLiteDatabase::GetLastError() const
```

AST · строки 206–214

```
208 Объявляет — const char* ErrorStr = Database ? sqlite3_errmsg(Database) : nullptr;
209 Если (ErrorStr)
211   Возвращает UTF8_TO_TCHAR(ErrorStr)
213 Возвращает FString()
```

<a id="sym-603185"></a>

## FSQLiteDatabase::GetLastInsertRowId

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteDatabase.cpp, строка 216 · function

```
int64 FSQLiteDatabase::GetLastInsertRowId() const
```

AST · строки 216–221

```
218 Возвращает Database ? sqlite3_last_insert_rowid(Database) : 0
```

<a id="sym-603186"></a>

## UE_TRACE_EVENT_BEGIN

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteDatabase.cpp, строка 223 · function

```
UE_TRACE_EVENT_BEGIN(Cpu,Sqlite_PerformQuickIntegrityCheck,NoSync)
```

Границы Ctags · строки 223–244

```
229 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
230   Операция — UE_TRACE_LOG_SCOPED_T(Cpu, Sqlite_PerformQuickIntegrityCheck, CpuChannel) << Sqlite_PerformQuickIntegrityCheck.Path(*OriginalPath)
233 Объявляет — bool OutIntegrityOk = true;
234 Объявляет — bool bSuccessful = const_cast<FSQLiteDatabase*>(this)->Execute(TEXT("pragma quick_check;"), [&OutIntegrityOk](const FSQLitePreparedStatement& InStatement) { FString Results; InStatement.GetColumnValueByIndex(0, Results); OutIntegrityOk = Results == TEXT("ok"); return ESQLitePreparedStatementExecuteRowResult::Stop; }) == 1;
243 Возвращает bSuccessful && OutIntegrityOk
```

<a id="sym-603187"></a>

## UE_TRACE_EVENT_BEGIN::__anonb87edf230302

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteDatabase.cpp, строка 235 · function

```
UE_TRACE_EVENT_BEGIN::__anonb87edf230302(const FSQLitePreparedStatement& InStatement)
```

Лямбда AST · строки 235–241

```
234 Захват лямбды — [&OutIntegrityOk]
236 Объявляет — FString Results;
237 Вызывает InStatement.GetColumnValueByIndex(0, Results)
238 Записывает в OutIntegrityOk значение Results == TEXT("ok")
240 Возвращает ESQLitePreparedStatementExecuteRowResult::Stop
```

<a id="sym-603188"></a>

## FSQLiteMallocFuncs::Register

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 23 · function

```
void FSQLiteMallocFuncs::Register()
```

AST · строки 23–53

```
25 Объявляет — static const sqlite3_mem_methods MallocFuncs = { &Malloc, &Free, &Realloc, &Size, &Roundup, &Init, &Shutdown, nullptr, };
35 Объявляет — static const sqlite3_mem_methods WorkaroundMallocFuncs = { &WorkaroundMalloc, &WorkaroundFree, &WorkaroundRealloc, &WorkaroundSize, &WorkaroundRoundup, &Init, &Shutdown, nullptr, };
47 Объявляет — void* TempMem = FMemory::Malloc(16);
48 Объявляет — bool bSupportsGetAllocSize = FMemory::GetAllocSize(TempMem) >= 16;
49 Вызывает FMemory::Free(TempMem)
52 Вызывает sqlite3_config(SQLITE_CONFIG_MALLOC, bSupportsGetAllocSize ? &MallocFuncs : &WorkaroundMallocFuncs)
```

<a id="sym-603189"></a>

## FSQLiteMallocFuncs::Init

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 57 · function

```
int FSQLiteMallocFuncs::Init(void *)
```

AST · строки 57–60

```
59 Возвращает SQLITE_OK
```

<a id="sym-603190"></a>

## FSQLiteMallocFuncs::Shutdown

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 63 · function

```
void FSQLiteMallocFuncs::Shutdown(void *)
```

AST · строки 63–65

```
64 Пустое тело функции.
```

<a id="sym-603191"></a>

## FSQLiteMallocFuncs::Malloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 68 · function

```
void * FSQLiteMallocFuncs::Malloc(int InSizeBytes)
```

Возвращает результат FMemory::Malloc с аргументами InSizeBytes, DEFAULT_ALIGNMENT. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает FMemory::Malloc(InSizeBytes, DEFAULT_ALIGNMENT)
```

<a id="sym-603192"></a>

## FSQLiteMallocFuncs::Free

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 74 · function

```
void FSQLiteMallocFuncs::Free(void * InPtr)
```

Передаёт управление FMemory::Free с аргументами InPtr. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает FMemory::Free(InPtr)
```

<a id="sym-603193"></a>

## FSQLiteMallocFuncs::Realloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 80 · function

```
void * FSQLiteMallocFuncs::Realloc(void * InPtr,int InSizeBytes)
```

Возвращает результат FMemory::Realloc с аргументами InPtr, InSizeBytes, DEFAULT_ALIGNMENT. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает FMemory::Realloc(InPtr, InSizeBytes, DEFAULT_ALIGNMENT)
```

<a id="sym-603194"></a>

## FSQLiteMallocFuncs::Size

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 86 · function

```
int FSQLiteMallocFuncs::Size(void * InPtr)
```

AST · строки 86–89

```
88 Возвращает (int)FMemory::GetAllocSize(InPtr)
```

<a id="sym-603195"></a>

## FSQLiteMallocFuncs::Roundup

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 92 · function

```
int FSQLiteMallocFuncs::Roundup(int InSizeBytes)
```

AST · строки 92–95

```
94 Возвращает (int)FMemory::QuantizeSize(InSizeBytes, DEFAULT_ALIGNMENT)
```

<a id="sym-603196"></a>

## FSQLiteMallocFuncs::WorkaroundMalloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 104 · function

```
void * FSQLiteMallocFuncs::WorkaroundMalloc(int InSizeBytes)
```

AST · строки 104–113

```
106 Объявляет — void* Result = FMemory::Malloc(InSizeBytes + WorkaroundHeaderSize, DEFAULT_ALIGNMENT);
107 Если (Result)
109   Записывает в *(int*)Result значение InSizeBytes
110   Записывает в Result значение (char*)Result + WorkaroundHeaderSize
112 Возвращает Result
```

<a id="sym-603197"></a>

## FSQLiteMallocFuncs::WorkaroundFree

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 116 · function

```
void FSQLiteMallocFuncs::WorkaroundFree(void * InPtr)
```

AST · строки 116–122

```
118 Если (InPtr)
120   Вызывает FMemory::Free((char*)InPtr - WorkaroundHeaderSize)
```

<a id="sym-603198"></a>

## FSQLiteMallocFuncs::WorkaroundRealloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 125 · function

```
void * FSQLiteMallocFuncs::WorkaroundRealloc(void * InPtr,int InSizeBytes)
```

AST · строки 125–138

```
127 Если (InPtr)
129   Записывает в InPtr значение (char*)InPtr - WorkaroundHeaderSize
131 Объявляет — void* Result = FMemory::Realloc(InPtr, InSizeBytes + WorkaroundHeaderSize, DEFAULT_ALIGNMENT);
132 Если (Result)
134   Записывает в *(int*)Result значение InSizeBytes
135   Записывает в Result значение (char*)Result + WorkaroundHeaderSize
137 Возвращает Result
```

<a id="sym-603199"></a>

## FSQLiteMallocFuncs::WorkaroundSize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 141 · function

```
int FSQLiteMallocFuncs::WorkaroundSize(void * InPtr)
```

AST · строки 141–144

```
143 Возвращает InPtr ? *(int*)((char*)InPtr - WorkaroundHeaderSize) : 0
```

<a id="sym-603200"></a>

## FSQLiteMallocFuncs::WorkaroundRoundup

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 147 · function

```
int FSQLiteMallocFuncs::WorkaroundRoundup(int InSizeBytes)
```

AST · строки 147–150

```
149 Возвращает (int)FMemory::QuantizeSize(InSizeBytes + WorkaroundHeaderSize, DEFAULT_ALIGNMENT) - WorkaroundHeaderSize
```

<a id="sym-603201"></a>

## FSQLiteMutex::FSQLiteMutex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 156 · function

```
FSQLiteMutex::FSQLiteMutex(int InSQLiteMutexId)
```

AST · строки 156–159

```
157 Инициализирует — : SQLiteMutexId(InSQLiteMutexId)
158 Пустое тело функции.
```

<a id="sym-603202"></a>

## FSQLiteMutexFuncs::Register

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 173 · function

```
void FSQLiteMutexFuncs::Register()
```

AST · строки 173–188

```
175 Объявляет — static const sqlite3_mutex_methods MutexFuncs = { &Init, &End, &Alloc, &Free, &Enter, &Try, &Leave, &Held, &Notheld };
187 Вызывает sqlite3_config(SQLITE_CONFIG_MUTEX, &MutexFuncs)
```

<a id="sym-603203"></a>

## FSQLiteMutexFuncs::Init

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 196 · function

```
int FSQLiteMutexFuncs::Init()
```

AST · строки 196–205

```
198 Цикл — for (int32 SQLiteStaticMutexIndex = 0; SQLiteStaticMutexIndex < SQLiteStaticMutexArrayCount; ++SQLiteStaticMutexIndex)
200   Вызывает check(!SQLiteStaticMutexArray[SQLiteStaticMutexIndex])
201   Записывает в SQLiteStaticMutexArray[SQLiteStaticMutexIndex] значение new FSQLiteMutex(SQLiteStaticMutexIndex + 2)
204 Возвращает SQLITE_OK
```

<a id="sym-603204"></a>

## FSQLiteMutexFuncs::End

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 208 · function

```
int FSQLiteMutexFuncs::End()
```

AST · строки 208–218

```
210 Цикл — for (int32 SQLiteStaticMutexIndex = 0; SQLiteStaticMutexIndex < SQLiteStaticMutexArrayCount; ++SQLiteStaticMutexIndex)
212   Вызывает check(SQLiteStaticMutexArray[SQLiteStaticMutexIndex])
213   Операция — delete SQLiteStaticMutexArray[SQLiteStaticMutexIndex]
214   Записывает в SQLiteStaticMutexArray[SQLiteStaticMutexIndex] значение nullptr
217 Возвращает SQLITE_OK
```

<a id="sym-603205"></a>

## FSQLiteMutexFuncs::Alloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 221 · function

```
sqlite3_mutex * FSQLiteMutexFuncs::Alloc(int InSQLiteMutexId)
```

AST · строки 221–237

```
223 Если (InSQLiteMutexId == SQLITE_MUTEX_FAST || InSQLiteMutexId == SQLITE_MUTEX_RECURSIVE)
225   Возвращает (sqlite3_mutex*)new FSQLiteMutex(InSQLiteMutexId)
227 Иначе
229   Объявляет — const int32 SQLiteStaticMutexIndex = InSQLiteMutexId - 2;
230   Вызывает check(SQLiteStaticMutexIndex >= 0 && SQLiteStaticMutexIndex < SQLiteStaticMutexArrayCount)
232   Объявляет — FSQLiteMutex* SQLiteStaticMutex = SQLiteStaticMutexArray[SQLiteStaticMutexIndex];
233   Вызывает checkSlow(SQLiteStaticMutex->SQLiteMutexId == InSQLiteMutexId)
235   Возвращает (sqlite3_mutex*)SQLiteStaticMutex
```

<a id="sym-603206"></a>

## FSQLiteMutexFuncs::Free

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 240 · function

```
void FSQLiteMutexFuncs::Free(sqlite3_mutex * InMutex)
```

AST · строки 240–249

```
242 Объявляет — FSQLiteMutex* Mutex = (FSQLiteMutex*)InMutex;
243 Вызывает check(Mutex)
245 Если (Mutex->SQLiteMutexId == SQLITE_MUTEX_FAST || Mutex->SQLiteMutexId == SQLITE_MUTEX_RECURSIVE)
247   Операция — delete Mutex
```

<a id="sym-603207"></a>

## FSQLiteMutexFuncs::Enter

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 252 · function

```
void FSQLiteMutexFuncs::Enter(sqlite3_mutex * InMutex)
```

AST · строки 252–261

```
254 Объявляет — FSQLiteMutex* Mutex = (FSQLiteMutex*)InMutex;
255 Вызывает check(Mutex)
257 Вызывает Mutex->CriticalSection.Lock()
258 Ветка препроцессора — #ifdef SQLITE_DEBUG
259   Записывает в Mutex->OwnerThreadId значение FPlatformTLS::GetCurrentThreadId()
```

<a id="sym-603208"></a>

## FSQLiteMutexFuncs::Try

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 264 · function

```
int FSQLiteMutexFuncs::Try(sqlite3_mutex * InMutex)
```

AST · строки 264–277

```
266 Объявляет — FSQLiteMutex* Mutex = (FSQLiteMutex*)InMutex;
267 Вызывает check(Mutex)
269 Если (Mutex->CriticalSection.TryLock())
271   Ветка препроцессора — #ifdef SQLITE_DEBUG
272     Записывает в Mutex->OwnerThreadId значение FPlatformTLS::GetCurrentThreadId()
274   Возвращает SQLITE_OK
276 Возвращает SQLITE_BUSY
```

<a id="sym-603209"></a>

## FSQLiteMutexFuncs::Leave

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 280 · function

```
void FSQLiteMutexFuncs::Leave(sqlite3_mutex * InMutex)
```

AST · строки 280–289

```
282 Объявляет — FSQLiteMutex* Mutex = (FSQLiteMutex*)InMutex;
283 Вызывает check(Mutex)
285 Вызывает Mutex->CriticalSection.Unlock()
286 Ветка препроцессора — #ifdef SQLITE_DEBUG
287   Записывает в Mutex->OwnerThreadId значение (uint32)INDEX_NONE
```

<a id="sym-603210"></a>

## FSQLiteMutexFuncs::Held

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 292 · function

```
int FSQLiteMutexFuncs::Held(sqlite3_mutex * InMutex)
```

AST · строки 292–302

```
294 Объявляет — FSQLiteMutex* Mutex = (FSQLiteMutex*)InMutex;
295 Вызывает check(Mutex)
297 Ветка препроцессора — #ifdef SQLITE_DEBUG
298   Возвращает Mutex->OwnerThreadId == FPlatformTLS::GetCurrentThreadId()
299   Ветка препроцессора — #else
300     Возвращает true
```

<a id="sym-603211"></a>

## FSQLiteMutexFuncs::Notheld

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 305 · function

```
int FSQLiteMutexFuncs::Notheld(sqlite3_mutex * InMutex)
```

AST · строки 305–315

```
307 Объявляет — FSQLiteMutex* Mutex = (FSQLiteMutex*)InMutex;
308 Вызывает check(Mutex)
310 Ветка препроцессора — #ifdef SQLITE_DEBUG
311   Возвращает Mutex->OwnerThreadId != FPlatformTLS::GetCurrentThreadId()
312   Ветка препроцессора — #else
313     Возвращает true
```

<a id="sym-603212"></a>

## FSQLiteFile::AllowOpenAsReadOnly

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 332 · prototype

```
bool FSQLiteFile::AllowOpenAsReadOnly(const TCHAR * InFilename)
```

[Разбор связанной реализации](symbols-0604.md#sym-603214)

<a id="sym-603213"></a>

## FSQLiteFile::CloseAsReadOnly

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 333 · prototype

```
void FSQLiteFile::CloseAsReadOnly(const TCHAR * InFilename)
```

[Разбор связанной реализации](symbols-0604.md#sym-603215)

<a id="sym-603214"></a>

## FSQLiteFile::AllowOpenAsReadOnly

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 339 · function

```
bool FSQLiteFile::AllowOpenAsReadOnly(const TCHAR * InFilename)
```

AST · строки 339–354

```
341 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
342 Объявляет — FString CanonFilename = PlatformFile.GetFilenameOnDisk(InFilename);
347 Объявляет — bool bIsAlreadyInSet = false;
348 Объявляет — FScopeLock Lock(&CurrentlyOpenAsReadOnlySection);
349 Объявляет — bool bAdded = CurrentlyOpenAsReadOnly.Add(CanonFilename, &bIsAlreadyInSet).IsValidId();
350 Вызывает check(bAdded)
353 Возвращает !bIsAlreadyInSet
```

<a id="sym-603215"></a>

## FSQLiteFile::CloseAsReadOnly

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 356 · function

```
void FSQLiteFile::CloseAsReadOnly(const TCHAR * InFilename)
```

AST · строки 356–363

```
358 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
359 Объявляет — FString CanonFilename = PlatformFile.GetFilenameOnDisk(InFilename);
360 Объявляет — FScopeLock Lock(&CurrentlyOpenAsReadOnlySection);
361 Объявляет — int32 NumRemoved = CurrentlyOpenAsReadOnly.Remove(CanonFilename);
362 Вызывает check(NumRemoved > 0)
```

<a id="sym-603216"></a>

## FSQLiteFileFuncs::Register

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 375 · function

```
void FSQLiteFileFuncs::Register()
```

AST · строки 375–403

```
377 Объявляет — static sqlite3_vfs VFSFuncs = { 3, /* VFS version number */ sizeof(FSQLiteFile), /* Size of sqlite3_file implementation for this VFS */ FPlatformMisc::GetMaxPathLength(), /* Maximum file pathname length */ nullptr, /* Next registered VFS (set internally) */ "unreal-fs", /* Name of this VFS */ nullptr, /* Pointer to application-specific data */ &Open, &Delete, &Access, &FullPathname, nullptr, /** Extension support disabled */ nullptr, /** Extension support disabled */ nullptr, /** Extension support disabled */ nullptr, /** Extension support disabled */ &Randomness, &Sleep, &CurrentTime, &GetLastError, &CurrentTimeInt64, nullptr, /** Unused debug function */ nullptr, /** Unused debug function */ nullptr, /** Unused debug function */ };
402 Вызывает sqlite3_vfs_register(&VFSFuncs, 1)
```

<a id="sym-603217"></a>

## FSQLiteFileFuncs::Open

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 407 · function

```
int FSQLiteFileFuncs::Open(sqlite3_vfs * InVFS,const char * InFilename,sqlite3_file * InFile,int InFlags,int * OutFlagsPtr)
```

AST · строки 407–515

```
409 Объявляет — static const sqlite3_io_methods FileFuncs = { 1, /** Version 1, no shared memory support */ &Close, &Read, &Write, &Truncate, &Sync, &FileSize, &Lock, &Unlock, &CheckReservedLock, &FileControl, &SectorSize, &DeviceCharacteristics, };
425 Объявляет — FSQLiteFile* File = (FSQLiteFile*)InFile;
426 Вызывает check(File)
429 Вызывает FMemory::Memzero(*File)
431 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
434 Если (InFilename)
436   Операция — new (&File->Filename) FString(UTF8_TO_TCHAR(InFilename))
438 Иначе
440   Объявляет — static const FString TmpPath = FPaths::ProjectIntermediateDir() / TEXT("SQLite");
441   Вызывает PlatformFile.CreateDirectory(*TmpPath)
442   Операция — new (&File->Filename) FString(FPaths::CreateTempFilename(*TmpPath))
445 Объявляет — auto ReturnIOError = [&File]() { File->Filename.~FString(); return SQLITE_IOERR; };
453 Объявляет — const bool bFileExists = PlatformFile.FileExists(*File->Filename);
454 Если (bFileExists)
456   Если (InFlags & SQLITE_OPEN_EXCLUSIVE)
458     Возвращает ReturnIOError()
461 Иначе
461   Если (!(InFlags & SQLITE_OPEN_CREATE))
464     Возвращает ReturnIOError()
468 Записывает в File->bIsReadOnly значение PlatformFile.IsReadOnly(*File->Filename)
469 Если (!File->bIsReadOnly)
473   Записывает в File->FileHandle значение PlatformFile.OpenWrite(*File->Filename, /*bAppend*/true, /*bAllowRead*/true)
475 Иначе
475   Если (InFlags & SQLITE_OPEN_READONLY)
477     Если (FSQLiteFile::AllowOpenAsReadOnly(*File->Filename))
482       Записывает в File->FileHandle значение PlatformFile.OpenRead(*File->Filename)
485       Если (!File->FileHandle)
487         Вызывает FSQLiteFile::CloseAsReadOnly(*File->Filename)
492 Если (File->FileHandle)
494   Вызывает File->FileHandle->Seek(0)
496 Иначе
498   Возвращает ReturnIOError()
502 Записывает в File->IOMethods значение &FileFuncs
503 Записывает в File->bDeleteOnClose значение !!(InFlags & SQLITE_OPEN_DELETEONCLOSE)
506 Если (OutFlagsPtr)
508   Если (File->bIsReadOnly)
510     Записывает в *OutFlagsPtr значение SQLITE_OPEN_READONLY
514 Возвращает SQLITE_OK
```

<a id="sym-603218"></a>

## FSQLiteFileFuncs::Open::__anon1deb789d0102

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 446 · function

```
FSQLiteFileFuncs::Open::__anon1deb789d0102()
```

Лямбда AST · строки 446–450

```
445 Захват лямбды — [&File]
447 Вызывает File->Filename.~FString()
449 Возвращает SQLITE_IOERR
```

<a id="sym-603219"></a>

## FSQLiteFileFuncs::Close

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 518 · function

```
int FSQLiteFileFuncs::Close(sqlite3_file * InFile)
```

AST · строки 518–542

```
520 Объявляет — FSQLiteFile* File = (FSQLiteFile*)InFile;
521 Вызывает check(File && File->FileHandle)
524 Если (File->bIsReadOnly)
526   Вызывает FSQLiteFile::CloseAsReadOnly(*File->Filename)
530 Операция — delete File->FileHandle
533 Если (File->bDeleteOnClose)
535   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
536   Вызывает PlatformFile.DeleteFile(*File->Filename)
539 Вызывает File->Filename.~FString()
541 Возвращает SQLITE_OK
```

<a id="sym-603220"></a>

## FSQLiteFileFuncs::Read

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 545 · function

```
int FSQLiteFileFuncs::Read(sqlite3_file * InFile,void * OutBuffer,int InReadAmountBytes,sqlite3_int64 InReadOffsetBytes)
```

AST · строки 545–575

```
547 Объявляет — FSQLiteFile* File = (FSQLiteFile*)InFile;
548 Вызывает check(File && File->FileHandle)
551 Вызывает FMemory::Memzero(OutBuffer, InReadAmountBytes)
554 Объявляет — int64 iFileSize = File->FileHandle->Size();
555 Если (InReadOffsetBytes >= iFileSize)
556   Возвращает SQLITE_IOERR_SHORT_READ
559 Если (!File->FileHandle->Seek(InReadOffsetBytes))
561   Возвращает SQLITE_IOERR_SEEK
564 Если (!File->FileHandle->Read((uint8*)OutBuffer, InReadAmountBytes))
567   Объявляет — const int64 CurrentReadPosition = File->FileHandle->Tell();
568   Объявляет — const int64 CurrentFileSize = File->FileHandle->Size();
569   Возвращает CurrentReadPosition >= CurrentFileSize ? SQLITE_IOERR_SHORT_READ : SQLITE_IOERR_READ
574 Возвращает SQLITE_OK
```

<a id="sym-603221"></a>

## FSQLiteFileFuncs::Write

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 578 · function

```
int FSQLiteFileFuncs::Write(sqlite3_file * InFile,const void * InBuffer,int InWriteAmountBytes,sqlite3_int64 InWriteOffsetBytes)
```

AST · строки 578–594

```
580 Объявляет — FSQLiteFile* File = (FSQLiteFile*)InFile;
581 Вызывает check(File && File->FileHandle)
583 Если (!File->FileHandle->Seek(InWriteOffsetBytes))
585   Возвращает SQLITE_IOERR_SEEK
588 Если (!File->FileHandle->Write((const uint8*)InBuffer, InWriteAmountBytes))
590   Возвращает SQLITE_IOERR_WRITE
593 Возвращает SQLITE_OK
```

<a id="sym-603222"></a>

## FSQLiteFileFuncs::Truncate

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 597 · function

```
int FSQLiteFileFuncs::Truncate(sqlite3_file * InFile,sqlite3_int64 InSizeBytes)
```

AST · строки 597–608

```
599 Объявляет — FSQLiteFile* File = (FSQLiteFile*)InFile;
600 Вызывает check(File && File->FileHandle)
602 Если (!File->FileHandle->Truncate(InSizeBytes))
604   Возвращает SQLITE_IOERR_TRUNCATE
607 Возвращает SQLITE_OK
```

<a id="sym-603223"></a>

## FSQLiteFileFuncs::Sync

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 611 · function

```
int FSQLiteFileFuncs::Sync(sqlite3_file * InFile,int InFlags)
```

AST · строки 611–623

```
613 Объявляет — FSQLiteFile* File = (FSQLiteFile*)InFile;
614 Вызывает check(File && File->FileHandle)
616 Объявляет — const bool bFullFlush = (InFlags & 0x0F) == SQLITE_SYNC_FULL;
617 Если (!File->FileHandle->Flush(bFullFlush))
619   Возвращает SQLITE_IOERR_FSYNC
622 Возвращает SQLITE_OK
```

<a id="sym-603224"></a>

## FSQLiteFileFuncs::FileSize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 626 · function

```
int FSQLiteFileFuncs::FileSize(sqlite3_file * InFile,sqlite3_int64 * OutSizePtr)
```

AST · строки 626–635

```
628 Объявляет — FSQLiteFile* File = (FSQLiteFile*)InFile;
629 Вызывает check(File && File->FileHandle)
631 Вызывает check(OutSizePtr)
632 Записывает в *OutSizePtr значение File->FileHandle->Size()
634 Возвращает SQLITE_OK
```

<a id="sym-603225"></a>

## FSQLiteFileFuncs::Lock

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 638 · function

```
int FSQLiteFileFuncs::Lock(sqlite3_file * InFile,int InLockMode)
```

AST · строки 638–651

```
640 Объявляет — FSQLiteFile* File = (FSQLiteFile*)InFile;
641 Вызывает check(File && File->FileHandle)
644 Если (InLockMode < File->LockMode)
646   Возвращает SQLITE_IOERR_LOCK
648 Записывает в File->LockMode значение InLockMode
650 Возвращает SQLITE_OK
```

<a id="sym-603226"></a>

## FSQLiteFileFuncs::Unlock

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 654 · function

```
int FSQLiteFileFuncs::Unlock(sqlite3_file * InFile,int InLockMode)
```

AST · строки 654–667

```
656 Объявляет — FSQLiteFile* File = (FSQLiteFile*)InFile;
657 Вызывает check(File && File->FileHandle)
660 Если (InLockMode > File->LockMode)
662   Возвращает SQLITE_IOERR_UNLOCK
664 Записывает в File->LockMode значение InLockMode
666 Возвращает SQLITE_OK
```

<a id="sym-603227"></a>

## FSQLiteFileFuncs::CheckReservedLock

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 670 · function

```
int FSQLiteFileFuncs::CheckReservedLock(sqlite3_file * InFile,int * OutIsLocked)
```

AST · строки 670–680

```
672 Объявляет — FSQLiteFile* File = (FSQLiteFile*)InFile;
673 Вызывает check(File && File->FileHandle)
676 Вызывает check(OutIsLocked)
677 Записывает в *OutIsLocked значение File->LockMode > 0
679 Возвращает SQLITE_OK
```

<a id="sym-603228"></a>

## FSQLiteFileFuncs::FileControl

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 683 · function

```
int FSQLiteFileFuncs::FileControl(sqlite3_file * InFile,int InOp,void * InOutOpData)
```

AST · строки 683–699

```
685 Объявляет — FSQLiteFile* File = (FSQLiteFile*)InFile;
686 Вызывает check(File && File->FileHandle)
688 Выбор ветви — switch (InOp)
690   Ветка SQLITE_FCNTL_LOCKSTATE
691     Записывает в *(int*)InOutOpData значение File->LockMode
692     Возвращает SQLITE_OK
694   Ветка default
695     Выходит из ближайшего цикла или switch — break;
698 Возвращает SQLITE_NOTFOUND
```

<a id="sym-603229"></a>

## FSQLiteFileFuncs::SectorSize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 702 · function

```
int FSQLiteFileFuncs::SectorSize(sqlite3_file * InFile)
```

AST · строки 702–708

```
704 Объявляет — FSQLiteFile* File = (FSQLiteFile*)InFile;
705 Вызывает check(File && File->FileHandle)
707 Возвращает 4096
```

<a id="sym-603230"></a>

## FSQLiteFileFuncs::DeviceCharacteristics

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 711 · function

```
int FSQLiteFileFuncs::DeviceCharacteristics(sqlite3_file * InFile)
```

AST · строки 711–717

```
713 Объявляет — FSQLiteFile* File = (FSQLiteFile*)InFile;
714 Вызывает check(File && File->FileHandle)
716 Возвращает SQLITE_IOCAP_UNDELETABLE_WHEN_OPEN
```

<a id="sym-603231"></a>

## FSQLiteFileFuncs::Delete

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 720 · function

```
int FSQLiteFileFuncs::Delete(sqlite3_vfs * InVFS,const char * InFilename,int InSyncDir)
```

AST · строки 720–748

```
722 Вызывает check(InFilename)
723 Объявляет — const FString Filename = UTF8_TO_TCHAR(InFilename);
725 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
727 Если (PlatformFile.FileExists(*Filename))
729   Если (!PlatformFile.DeleteFile(*Filename))
731     Возвращает SQLITE_IOERR_DELETE
734 Иначе
734   Если (PlatformFile.DirectoryExists(*Filename))
736     Если (!PlatformFile.DeleteDirectory(*Filename))
738       Возвращает SQLITE_IOERR_DELETE
742 Если (InSyncDir)
747 Возвращает SQLITE_OK
```

<a id="sym-603232"></a>

## FSQLiteFileFuncs::Access

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 751 · function

```
int FSQLiteFileFuncs::Access(sqlite3_vfs * InVFS,const char * InFilename,int InAccessMode,int * OutResultPtr)
```

AST · строки 751–771

```
753 Вызывает check(InFilename)
754 Объявляет — const FString Filename = UTF8_TO_TCHAR(InFilename);
756 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
758 Объявляет — const FFileStatData StatData = PlatformFile.GetStatData(*Filename);
759 Если (InAccessMode == SQLITE_ACCESS_READWRITE)
761   Вызывает check(OutResultPtr)
762   Записывает в *OutResultPtr значение StatData.bIsValid && !StatData.bIsReadOnly
764 Иначе
766   Вызывает check(OutResultPtr)
767   Записывает в *OutResultPtr значение StatData.bIsValid
770 Возвращает SQLITE_OK
```

<a id="sym-603233"></a>

## FSQLiteFileFuncs::FullPathname

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 774 · function

```
int FSQLiteFileFuncs::FullPathname(sqlite3_vfs * InVFS,const char * InFilename,int InOutputBufferSizeBytes,char * InOutputBuffer)
```

AST · строки 774–783

```
776 Вызывает check(InFilename && InOutputBuffer)
778 Объявляет — const FString AbsoluteFilename = FPaths::ConvertRelativePathToFull(UTF8_TO_TCHAR(InFilename));
779 Вызывает FCStringAnsi::Strncpy(InOutputBuffer, TCHAR_TO_UTF8(*AbsoluteFilename), InOutputBufferSizeBytes)
780 Записывает в InOutputBuffer[InOutputBufferSizeBytes - 1] значение 0
782 Возвращает SQLITE_OK
```

<a id="sym-603234"></a>

## FSQLiteFileFuncs::Randomness

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 786 · function

```
int FSQLiteFileFuncs::Randomness(sqlite3_vfs * InVFS,int InNumRandomBytesRequested,char * InOutputBuffer)
```

AST · строки 786–810

```
788 Если (InNumRandomBytesRequested > 0)
790   Вызывает check(InOutputBuffer)
792   Объявляет — FRandomStream RandomStream;
793   Вызывает RandomStream.GenerateNewSeed()
796   Объявляет — uint8* OutputBufferPtr = (uint8*)InOutputBuffer;
797   Объявляет — int32 RandomBytesRemaining = InNumRandomBytesRequested;
798   Тело цикла — do
800     Объявляет — const uint32 RandomNumber = RandomStream.GetUnsignedInt();
801     Объявляет — const int32 RandomBytesToCopy = FMath::Min<int32>(RandomBytesRemaining, sizeof(RandomNumber));
802     Вызывает FMemory::Memcpy(OutputBufferPtr, &RandomNumber, RandomBytesToCopy)
803     Обновляет OutputBufferPtr операцией += с RandomBytesToCopy
804     Обновляет RandomBytesRemaining операцией -= с RandomBytesToCopy
798   Условие продолжения — (RandomBytesRemaining > 0)
809 Возвращает InNumRandomBytesRequested
```

<a id="sym-603235"></a>

## FSQLiteFileFuncs::Sleep

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 813 · function

```
int FSQLiteFileFuncs::Sleep(sqlite3_vfs * InVFS,int InNumMicrosecondsRequested)
```

AST · строки 813–818

```
815 Объявляет — const float SleepSeconds = float(InNumMicrosecondsRequested) / 1000000.0f;
816 Вызывает FPlatformProcess::Sleep(SleepSeconds)
817 Возвращает int(SleepSeconds * 1000000.0f)
```

<a id="sym-603236"></a>

## FSQLiteFileFuncs::CurrentTime

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 821 · function

```
int FSQLiteFileFuncs::CurrentTime(sqlite3_vfs * InVFS,double * OutTimePtr)
```

AST · строки 821–829

```
823 Вызывает check(OutTimePtr)
825 Объявляет — const FDateTime TimeNow = FDateTime::Now();
826 Записывает в *OutTimePtr значение TimeNow.GetJulianDay()
828 Возвращает SQLITE_OK
```

<a id="sym-603237"></a>

## FSQLiteFileFuncs::CurrentTimeInt64

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 832 · function

```
int FSQLiteFileFuncs::CurrentTimeInt64(sqlite3_vfs * InVFS,sqlite3_int64 * OutTimePtr)
```

AST · строки 832–840

```
834 Вызывает check(OutTimePtr)
836 Объявляет — const FDateTime TimeNow = FDateTime::Now();
837 Записывает в *OutTimePtr значение sqlite3_int64(TimeNow.GetJulianDay() * 86400000.0)
839 Возвращает SQLITE_OK
```

<a id="sym-603238"></a>

## FSQLiteFileFuncs::GetLastError

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 843 · function

```
int FSQLiteFileFuncs::GetLastError(sqlite3_vfs * InVFS,int InOutputBufferSizeBytes,char * InOutputBuffer)
```

AST · строки 843–856

```
845 Если (InOutputBufferSizeBytes > 0)
847   Вызывает check(InOutputBuffer)
849   Объявляет — TCHAR ErrorBuffer[1024];
850   Вызывает FPlatformMisc::GetSystemErrorMessage(ErrorBuffer, UE_ARRAY_COUNT(ErrorBuffer), 0)
851   Вызывает FCStringAnsi::Strncpy(InOutputBuffer, TCHAR_TO_UTF8(ErrorBuffer), InOutputBufferSizeBytes)
852   Записывает в InOutputBuffer[InOutputBufferSizeBytes - 1] значение 0
855 Возвращает SQLITE_OK
```

<a id="sym-603239"></a>

## sqlite3_os_init

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 863 · function

```
SQLITE_API int sqlite3_os_init()
```

AST · строки 863–867

```
865 Вызывает FSQLiteFileFuncs::Register()
866 Возвращает SQLITE_OK
```

<a id="sym-603240"></a>

## sqlite3_os_end

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 870 · function

```
SQLITE_API int sqlite3_os_end()
```

AST · строки 870–873

```
872 Возвращает SQLITE_OK
```

<a id="sym-603241"></a>

## sqlite3_ue_config

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLiteEmbeddedPlatform.cpp, строка 878 · function

```
int sqlite3_ue_config()
```

AST · строки 878–883

```
880 Вызывает FSQLiteMallocFuncs::Register()
881 Вызывает FSQLiteMutexFuncs::Register()
882 Возвращает SQLITE_OK
```

<a id="sym-603242"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSQLitePreparedStatement,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-603243"></a>

## FSQLitePreparedStatement::FSQLitePreparedStatement

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 14 · function

```
FSQLitePreparedStatement::FSQLitePreparedStatement()
```

AST · строки 14–17

```
15 Инициализирует — : Statement(nullptr)
16 Пустое тело функции.
```

<a id="sym-603244"></a>

## FSQLitePreparedStatement::FSQLitePreparedStatement

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 19 · function

```
FSQLitePreparedStatement::FSQLitePreparedStatement(FSQLiteDatabase & InDatabase,const TCHAR * InStatement,const ESQLitePreparedStatementFlags InFlags)
```

AST · строки 19–23

```
20 Инициализирует — : Statement(nullptr)
22 Вызывает Create(InDatabase, InStatement, InFlags)
```

<a id="sym-603245"></a>

## FSQLitePreparedStatement::~FSQLitePreparedStatement

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 25 · function

```
FSQLitePreparedStatement::~FSQLitePreparedStatement()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает Destroy()
```

<a id="sym-603246"></a>

## FSQLitePreparedStatement::FSQLitePreparedStatement

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 30 · function

```
FSQLitePreparedStatement::FSQLitePreparedStatement(FSQLitePreparedStatement && Other)
```

AST · строки 30–36

```
31 Инициализирует — : Statement(Other.Statement) , CachedColumnNames(MoveTemp(Other.CachedColumnNames))
34 Записывает в Other.Statement значение nullptr
35 Вызывает Other.CachedColumnNames.Reset()
```

<a id="sym-603247"></a>

## FSQLitePreparedStatement::operator =

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 38 · function

```
FSQLitePreparedStatement & FSQLitePreparedStatement::operator =(FSQLitePreparedStatement && Other)
```

Границы Ctags · строки 38–51

```
40 Если (this != &Other)
42   Вызывает Destroy()
44   Записывает в Statement значение Other.Statement
45   Записывает в Other.Statement значение nullptr
47   Записывает в CachedColumnNames значение MoveTemp(Other.CachedColumnNames)
48   Вызывает Other.CachedColumnNames.Reset()
50 Возвращает *this
```

<a id="sym-603248"></a>

## FSQLitePreparedStatement::IsValid

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 53 · function

```
bool FSQLitePreparedStatement::IsValid() const
```

Результат определяет оператор != для левого операнда Statement и правого операнда nullptr.

AST · строки 53–56

```
55 Возвращает Statement != nullptr
```

<a id="sym-603249"></a>

## FSQLitePreparedStatement::IsActive

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 58 · function

```
bool FSQLitePreparedStatement::IsActive() const
```

AST · строки 58–61

```
60 Возвращает Statement && sqlite3_stmt_busy(Statement) != 0
```

<a id="sym-603250"></a>

## FSQLitePreparedStatement::IsReadOnly

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 63 · function

```
bool FSQLitePreparedStatement::IsReadOnly() const
```

AST · строки 63–66

```
65 Возвращает Statement && sqlite3_stmt_readonly(Statement) != 0
```

<a id="sym-603251"></a>

## FSQLitePreparedStatement::Create

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 68 · function

```
bool FSQLitePreparedStatement::Create(FSQLiteDatabase & InDatabase,const TCHAR * InStatement,const ESQLitePreparedStatementFlags InFlags)
```

AST · строки 68–90

```
70 Вызывает checkf(InDatabase.IsValid(), TEXT("Tried to create a prepared statement from an invalid database!"))
72 Если (Statement)
74   Возвращает false
77 Объявляет — int32 PrepFlags = 0;
78 Если (EnumHasAnyFlags(InFlags, ESQLitePreparedStatementFlags::Persistent))
80   Обновляет PrepFlags операцией |= с SQLITE_PREPARE_PERSISTENT
83 Если (sqlite3_prepare_v3(InDatabase.Database, TCHAR_TO_UTF8(InStatement), -1, PrepFlags, &Statement, nullptr) != SQLITE_OK)
85   Вызывает UE_LOGF(LogSQLitePreparedStatement, Warning, "Failed to create prepared statement from '%ls': %ls", InStatement, *InDatabase.GetLastError())
86   Возвращает false
89 Возвращает true
```

<a id="sym-603252"></a>

## FSQLitePreparedStatement::Destroy

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 92 · function

```
bool FSQLitePreparedStatement::Destroy()
```

AST · строки 92–105

```
94 Если (!Statement)
96   Возвращает false
99 Вызывает sqlite3_finalize(Statement)
100 Записывает в Statement значение nullptr
102 Вызывает CachedColumnNames.Reset()
104 Возвращает true
```

<a id="sym-603253"></a>

## FSQLitePreparedStatement::Reset

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 107 · function

```
void FSQLitePreparedStatement::Reset()
```

AST · строки 107–115

```
109 Если (!Statement)
111   Завершает вызов без значения
114 Вызывает sqlite3_reset(Statement)
```

<a id="sym-603254"></a>

## FSQLitePreparedStatement::ClearBindings

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 117 · function

```
void FSQLitePreparedStatement::ClearBindings()
```

AST · строки 117–125

```
119 Если (!Statement)
121   Завершает вызов без значения
124 Вызывает sqlite3_clear_bindings(Statement)
```

<a id="sym-603255"></a>

## FSQLitePreparedStatement::GetBindingIndexByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 127 · function

```
int32 FSQLitePreparedStatement::GetBindingIndexByName(const TCHAR * InBindingName) const
```

AST · строки 127–135

```
129 Если (!Statement)
131   Возвращает 0
134 Возвращает sqlite3_bind_parameter_index(Statement, TCHAR_TO_UTF8(InBindingName))
```

<a id="sym-603256"></a>

## FSQLitePreparedStatement::SetBindingValueByName_Integer

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 138 · function

```
bool FSQLitePreparedStatement::SetBindingValueByName_Integer(const TCHAR * InBindingName,const T InValue)
```

AST · строки 138–141

```
140 Возвращает SetBindingValueByIndex_Integer(GetBindingIndexByName(InBindingName), InValue)
```

<a id="sym-603257"></a>

## FSQLitePreparedStatement::SetBindingValueByIndex_Integer

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 144 · function

```
bool FSQLitePreparedStatement::SetBindingValueByIndex_Integer(const int32 InBindingIndex,const T InValue)
```

AST · строки 144–152

```
146 Если (!Statement || InBindingIndex < 1)
148   Возвращает false
151 Возвращает sqlite3_bind_int64(Statement, InBindingIndex, (sqlite3_int64)InValue) == SQLITE_OK
```

<a id="sym-603258"></a>

## FSQLitePreparedStatement::SetBindingValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 154 · function

```
bool FSQLitePreparedStatement::SetBindingValueByName(const TCHAR * InBindingName,const int8 InValue)
```

Возвращает результат SetBindingValueByName_Integer с аргументами InBindingName, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает SetBindingValueByName_Integer(InBindingName, InValue)
```

<a id="sym-603259"></a>

## FSQLitePreparedStatement::SetBindingValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 159 · function

```
bool FSQLitePreparedStatement::SetBindingValueByIndex(const int32 InBindingIndex,const int8 InValue)
```

Возвращает результат SetBindingValueByIndex_Integer с аргументами InBindingIndex, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает SetBindingValueByIndex_Integer(InBindingIndex, InValue)
```

<a id="sym-603260"></a>

## FSQLitePreparedStatement::SetBindingValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 164 · function

```
bool FSQLitePreparedStatement::SetBindingValueByName(const TCHAR * InBindingName,const uint8 InValue)
```

Возвращает результат SetBindingValueByName_Integer с аргументами InBindingName, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает SetBindingValueByName_Integer(InBindingName, InValue)
```

<a id="sym-603261"></a>

## FSQLitePreparedStatement::SetBindingValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 169 · function

```
bool FSQLitePreparedStatement::SetBindingValueByIndex(const int32 InBindingIndex,const uint8 InValue)
```

Возвращает результат SetBindingValueByIndex_Integer с аргументами InBindingIndex, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает SetBindingValueByIndex_Integer(InBindingIndex, InValue)
```

<a id="sym-603262"></a>

## FSQLitePreparedStatement::SetBindingValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 174 · function

```
bool FSQLitePreparedStatement::SetBindingValueByName(const TCHAR * InBindingName,const int16 InValue)
```

Возвращает результат SetBindingValueByName_Integer с аргументами InBindingName, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает SetBindingValueByName_Integer(InBindingName, InValue)
```

<a id="sym-603263"></a>

## FSQLitePreparedStatement::SetBindingValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 179 · function

```
bool FSQLitePreparedStatement::SetBindingValueByIndex(const int32 InBindingIndex,const int16 InValue)
```

Возвращает результат SetBindingValueByIndex_Integer с аргументами InBindingIndex, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает SetBindingValueByIndex_Integer(InBindingIndex, InValue)
```

<a id="sym-603264"></a>

## FSQLitePreparedStatement::SetBindingValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 184 · function

```
bool FSQLitePreparedStatement::SetBindingValueByName(const TCHAR * InBindingName,const uint16 InValue)
```

Возвращает результат SetBindingValueByName_Integer с аргументами InBindingName, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает SetBindingValueByName_Integer(InBindingName, InValue)
```

<a id="sym-603265"></a>

## FSQLitePreparedStatement::SetBindingValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 189 · function

```
bool FSQLitePreparedStatement::SetBindingValueByIndex(const int32 InBindingIndex,const uint16 InValue)
```

Возвращает результат SetBindingValueByIndex_Integer с аргументами InBindingIndex, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает SetBindingValueByIndex_Integer(InBindingIndex, InValue)
```

<a id="sym-603266"></a>

## FSQLitePreparedStatement::SetBindingValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 194 · function

```
bool FSQLitePreparedStatement::SetBindingValueByName(const TCHAR * InBindingName,const int32 InValue)
```

Возвращает результат SetBindingValueByName_Integer с аргументами InBindingName, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает SetBindingValueByName_Integer(InBindingName, InValue)
```

<a id="sym-603267"></a>

## FSQLitePreparedStatement::SetBindingValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 199 · function

```
bool FSQLitePreparedStatement::SetBindingValueByIndex(const int32 InBindingIndex,const int32 InValue)
```

Возвращает результат SetBindingValueByIndex_Integer с аргументами InBindingIndex, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает SetBindingValueByIndex_Integer(InBindingIndex, InValue)
```

<a id="sym-603268"></a>

## FSQLitePreparedStatement::SetBindingValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 204 · function

```
bool FSQLitePreparedStatement::SetBindingValueByName(const TCHAR * InBindingName,const uint32 InValue)
```

Возвращает результат SetBindingValueByName_Integer с аргументами InBindingName, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает SetBindingValueByName_Integer(InBindingName, InValue)
```

<a id="sym-603269"></a>

## FSQLitePreparedStatement::SetBindingValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 209 · function

```
bool FSQLitePreparedStatement::SetBindingValueByIndex(const int32 InBindingIndex,const uint32 InValue)
```

Возвращает результат SetBindingValueByIndex_Integer с аргументами InBindingIndex, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает SetBindingValueByIndex_Integer(InBindingIndex, InValue)
```

<a id="sym-603270"></a>

## FSQLitePreparedStatement::SetBindingValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 214 · function

```
bool FSQLitePreparedStatement::SetBindingValueByName(const TCHAR * InBindingName,const int64 InValue)
```

Возвращает результат SetBindingValueByName_Integer с аргументами InBindingName, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает SetBindingValueByName_Integer(InBindingName, InValue)
```

<a id="sym-603271"></a>

## FSQLitePreparedStatement::SetBindingValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 219 · function

```
bool FSQLitePreparedStatement::SetBindingValueByIndex(const int32 InBindingIndex,const int64 InValue)
```

Возвращает результат SetBindingValueByIndex_Integer с аргументами InBindingIndex, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает SetBindingValueByIndex_Integer(InBindingIndex, InValue)
```

<a id="sym-603272"></a>

## FSQLitePreparedStatement::SetBindingValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 224 · function

```
bool FSQLitePreparedStatement::SetBindingValueByName(const TCHAR * InBindingName,const uint64 InValue)
```

Возвращает результат SetBindingValueByName_Integer с аргументами InBindingName, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает SetBindingValueByName_Integer(InBindingName, InValue)
```

<a id="sym-603273"></a>

## FSQLitePreparedStatement::SetBindingValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 229 · function

```
bool FSQLitePreparedStatement::SetBindingValueByIndex(const int32 InBindingIndex,const uint64 InValue)
```

Возвращает результат SetBindingValueByIndex_Integer с аргументами InBindingIndex, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает SetBindingValueByIndex_Integer(InBindingIndex, InValue)
```

<a id="sym-603274"></a>

## FSQLitePreparedStatement::SetBindingValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 234 · function

```
bool FSQLitePreparedStatement::SetBindingValueByName(const TCHAR * InBindingName,const FDateTime InValue)
```

AST · строки 234–237

```
236 Возвращает SetBindingValueByIndex(GetBindingIndexByName(InBindingName), InValue)
```

<a id="sym-603275"></a>

## FSQLitePreparedStatement::SetBindingValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 239 · function

```
bool FSQLitePreparedStatement::SetBindingValueByIndex(const int32 InBindingIndex,const FDateTime InValue)
```

AST · строки 239–242

```
241 Возвращает SetBindingValueByIndex(InBindingIndex, InValue.ToUnixTimestamp())
```

<a id="sym-603276"></a>

## FSQLitePreparedStatement::SetBindingValueByName_Real

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 245 · function

```
bool FSQLitePreparedStatement::SetBindingValueByName_Real(const TCHAR * InBindingName,const T InValue)
```

AST · строки 245–248

```
247 Возвращает SetBindingValueByIndex_Real(GetBindingIndexByName(InBindingName), InValue)
```

<a id="sym-603277"></a>

## FSQLitePreparedStatement::SetBindingValueByIndex_Real

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 251 · function

```
bool FSQLitePreparedStatement::SetBindingValueByIndex_Real(const int32 InBindingIndex,const T InValue)
```

AST · строки 251–259

```
253 Если (!Statement || InBindingIndex < 1)
255   Возвращает false
258 Возвращает sqlite3_bind_double(Statement, InBindingIndex, (double)InValue) == SQLITE_OK
```

<a id="sym-603278"></a>

## FSQLitePreparedStatement::SetBindingValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 261 · function

```
bool FSQLitePreparedStatement::SetBindingValueByName(const TCHAR * InBindingName,const float InValue)
```

Возвращает результат SetBindingValueByName_Real с аргументами InBindingName, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает SetBindingValueByName_Real(InBindingName, InValue)
```

<a id="sym-603279"></a>

## FSQLitePreparedStatement::SetBindingValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 266 · function

```
bool FSQLitePreparedStatement::SetBindingValueByIndex(const int32 InBindingIndex,const float InValue)
```

Возвращает результат SetBindingValueByIndex_Real с аргументами InBindingIndex, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–269

```
268 Возвращает SetBindingValueByIndex_Real(InBindingIndex, InValue)
```

<a id="sym-603280"></a>

## FSQLitePreparedStatement::SetBindingValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 271 · function

```
bool FSQLitePreparedStatement::SetBindingValueByName(const TCHAR * InBindingName,const double InValue)
```

Возвращает результат SetBindingValueByName_Real с аргументами InBindingName, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–274

```
273 Возвращает SetBindingValueByName_Real(InBindingName, InValue)
```

<a id="sym-603281"></a>

## FSQLitePreparedStatement::SetBindingValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 276 · function

```
bool FSQLitePreparedStatement::SetBindingValueByIndex(const int32 InBindingIndex,const double InValue)
```

Возвращает результат SetBindingValueByIndex_Real с аргументами InBindingIndex, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–279

```
278 Возвращает SetBindingValueByIndex_Real(InBindingIndex, InValue)
```

<a id="sym-603282"></a>

## FSQLitePreparedStatement::SetBindingValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 281 · function

```
bool FSQLitePreparedStatement::SetBindingValueByName(const TCHAR * InBindingName,const TCHAR * InValue)
```

AST · строки 281–284

```
283 Возвращает SetBindingValueByIndex(GetBindingIndexByName(InBindingName), InValue)
```

<a id="sym-603283"></a>

## FSQLitePreparedStatement::SetBindingValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 286 · function

```
bool FSQLitePreparedStatement::SetBindingValueByIndex(const int32 InBindingIndex,const TCHAR * InValue)
```

AST · строки 286–294

```
288 Если (!Statement || InBindingIndex < 1)
290   Возвращает false
293 Возвращает sqlite3_bind_text(Statement, InBindingIndex, TCHAR_TO_UTF8(InValue), -1, SQLITE_TRANSIENT) == SQLITE_OK
```

<a id="sym-603284"></a>

## FSQLitePreparedStatement::SetBindingValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 296 · function

```
bool FSQLitePreparedStatement::SetBindingValueByName(const TCHAR * InBindingName,const FString & InValue)
```

Возвращает результат SetBindingValueByName с аргументами InBindingName, *InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–299

```
298 Возвращает SetBindingValueByName(InBindingName, *InValue)
```

<a id="sym-603285"></a>

## FSQLitePreparedStatement::SetBindingValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 301 · function

```
bool FSQLitePreparedStatement::SetBindingValueByIndex(const int32 InBindingIndex,const FString & InValue)
```

Возвращает результат SetBindingValueByIndex с аргументами InBindingIndex, *InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–304

```
303 Возвращает SetBindingValueByIndex(InBindingIndex, *InValue)
```

<a id="sym-603286"></a>

## FSQLitePreparedStatement::SetBindingValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 306 · function

```
bool FSQLitePreparedStatement::SetBindingValueByName(const TCHAR * InBindingName,const FName InValue)
```

AST · строки 306–309

```
308 Возвращает SetBindingValueByName(InBindingName, *InValue.ToString())
```

<a id="sym-603287"></a>

## FSQLitePreparedStatement::SetBindingValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 311 · function

```
bool FSQLitePreparedStatement::SetBindingValueByIndex(const int32 InBindingIndex,const FName InValue)
```

AST · строки 311–314

```
313 Возвращает SetBindingValueByIndex(InBindingIndex, *InValue.ToString())
```

<a id="sym-603288"></a>

## FSQLitePreparedStatement::SetBindingValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 316 · function

```
bool FSQLitePreparedStatement::SetBindingValueByName(const TCHAR * InBindingName,const FText & InValue)
```

AST · строки 316–321

```
318 Объявляет — FString TextStr;
319 Вызывает FTextStringHelper::WriteToBuffer(TextStr, InValue)
320 Возвращает SetBindingValueByName(InBindingName, TextStr)
```

<a id="sym-603289"></a>

## FSQLitePreparedStatement::SetBindingValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 323 · function

```
bool FSQLitePreparedStatement::SetBindingValueByIndex(const int32 InBindingIndex,const FText & InValue)
```

AST · строки 323–328

```
325 Объявляет — FString TextStr;
326 Вызывает FTextStringHelper::WriteToBuffer(TextStr, InValue)
327 Возвращает SetBindingValueByIndex(InBindingIndex, TextStr)
```

<a id="sym-603290"></a>

## FSQLitePreparedStatement::SetBindingValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 330 · function

```
bool FSQLitePreparedStatement::SetBindingValueByName(const TCHAR * InBindingName,TArrayView<const uint8> InBlobData,const bool bCopy)
```

AST · строки 330–333

```
332 Возвращает SetBindingValueByName(InBindingName, InBlobData.GetData(), InBlobData.Num(), bCopy)
```

<a id="sym-603291"></a>

## FSQLitePreparedStatement::SetBindingValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 335 · function

```
bool FSQLitePreparedStatement::SetBindingValueByIndex(const int32 InBindingIndex,TArrayView<const uint8> InBlobData,const bool bCopy)
```

AST · строки 335–338

```
337 Возвращает SetBindingValueByIndex(InBindingIndex, InBlobData.GetData(), InBlobData.Num(), bCopy)
```

<a id="sym-603292"></a>

## FSQLitePreparedStatement::SetBindingValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 340 · function

```
bool FSQLitePreparedStatement::SetBindingValueByName(const TCHAR * InBindingName,const void * InBlobData,const int32 InBlobDataSizeBytes,const bool bCopy)
```

AST · строки 340–343

```
342 Возвращает SetBindingValueByIndex(GetBindingIndexByName(InBindingName), InBlobData, InBlobDataSizeBytes, bCopy)
```

<a id="sym-603293"></a>

## FSQLitePreparedStatement::SetBindingValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 345 · function

```
bool FSQLitePreparedStatement::SetBindingValueByIndex(const int32 InBindingIndex,const void * InBlobData,const int32 InBlobDataSizeBytes,const bool bCopy)
```

AST · строки 345–353

```
347 Если (!Statement || InBindingIndex < 1)
349   Возвращает false
352 Возвращает sqlite3_bind_blob(Statement, InBindingIndex, InBlobData, InBlobDataSizeBytes, bCopy ? SQLITE_TRANSIENT : SQLITE_STATIC) == SQLITE_OK
```

<a id="sym-603294"></a>

## FSQLitePreparedStatement::SetBindingValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 355 · function

```
bool FSQLitePreparedStatement::SetBindingValueByName(const TCHAR * InBindingName,const FGuid & InValue)
```

AST · строки 355–358

```
357 Возвращает SetBindingValueByIndex(GetBindingIndexByName(InBindingName), InValue)
```

<a id="sym-603295"></a>

## FSQLitePreparedStatement::SetBindingValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 360 · function

```
bool FSQLitePreparedStatement::SetBindingValueByIndex(const int32 InBindingIndex,const FGuid & InValue)
```

AST · строки 360–368

```
362 Объявляет — TArray<uint8> GuidBytes;
364 Объявляет — FMemoryWriter GuidWriter(GuidBytes);
365 Операция — GuidWriter << const_cast<FGuid&>(InValue)
367 Возвращает SetBindingValueByIndex(InBindingIndex, GuidBytes, true)
```

<a id="sym-603296"></a>

## FSQLitePreparedStatement::SetBindingValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 370 · function

```
bool FSQLitePreparedStatement::SetBindingValueByName(const TCHAR * InBindingName)
```

AST · строки 370–373

```
372 Возвращает SetBindingValueByIndex(GetBindingIndexByName(InBindingName))
```

<a id="sym-603297"></a>

## FSQLitePreparedStatement::SetBindingValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 375 · function

```
bool FSQLitePreparedStatement::SetBindingValueByIndex(const int32 InBindingIndex)
```

AST · строки 375–383

```
377 Если (!Statement || InBindingIndex < 1)
379   Возвращает false
382 Возвращает sqlite3_bind_null(Statement, InBindingIndex) == SQLITE_OK
```

<a id="sym-603298"></a>

## FSQLitePreparedStatement::Execute

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 385 · function

```
bool FSQLitePreparedStatement::Execute()
```

AST · строки 385–391

```
387 Возвращает Execute([](const FSQLitePreparedStatement&) { return ESQLitePreparedStatementExecuteRowResult::Continue; // Execute everything }) != INDEX_NONE
```

<a id="sym-603299"></a>

## FSQLitePreparedStatement::Execute::__anondab7ba160102

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 388 · function

```
FSQLitePreparedStatement::Execute::__anondab7ba160102(const FSQLitePreparedStatement&)
```

Лямбда AST · строки 388–390

```
387 Захват лямбды — []
389 Возвращает ESQLitePreparedStatementExecuteRowResult::Continue
```

<a id="sym-603300"></a>

## FSQLitePreparedStatement::Execute

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 393 · function

```
int64 FSQLitePreparedStatement::Execute(TFunctionRef<ESQLitePreparedStatementExecuteRowResult (const FSQLitePreparedStatement &)> InCallback)
```

AST · строки 393–421

```
395 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FSQLitePreparedStatement::Execute")
396 Вызывает checkf(IsValid() && !IsActive(), TEXT("SQLite statement must be valid and not-active!"))
399 Объявляет — int64 RowCount = 0;
400 Объявляет — ESQLitePreparedStatementStepResult StepResult = ESQLitePreparedStatementStepResult::Done;
401 Цикл с условием — while ((StepResult = Step()) == ESQLitePreparedStatementStepResult::Row)
403   Операция — ++RowCount
405   Объявляет — const ESQLitePreparedStatementExecuteRowResult RowResult = InCallback(*this);
406   Если (RowResult != ESQLitePreparedStatementExecuteRowResult::Continue)
408     Если (RowResult == ESQLitePreparedStatementExecuteRowResult::Error)
410       Записывает в StepResult значение ESQLitePreparedStatementStepResult::Error
412     Выходит из ближайшего цикла или switch — break;
416 Вызывает Reset()
418 Возвращает StepResult == ESQLitePreparedStatementStepResult::Error ? INDEX_NONE : RowCount
```

<a id="sym-603301"></a>

## FSQLitePreparedStatement::Step

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 423 · function

```
ESQLitePreparedStatementStepResult FSQLitePreparedStatement::Step(int32 * OutErrorCode)
```

AST · строки 423–455

```
425 Если (OutErrorCode)
427   Записывает в *OutErrorCode значение SQLITE_OK
430 Если (!Statement)
432   Если (OutErrorCode)
434     Записывает в *OutErrorCode значение SQLITE_ERROR
436   Возвращает ESQLitePreparedStatementStepResult::Error
439 Объявляет — const int32 Result = sqlite3_step(Statement);
440 Выбор ветви — switch (Result & 0xff) // Mask the result to basic error codes in case the database is using extended error codes
442   Ветка SQLITE_ROW
443     Возвращает ESQLitePreparedStatementStepResult::Row
444   Ветка SQLITE_DONE
445     Возвращает ESQLitePreparedStatementStepResult::Done
446   Ветка SQLITE_BUSY
447     Возвращает ESQLitePreparedStatementStepResult::Busy
448   Ветка default
449     Если (OutErrorCode)
451       Записывает в *OutErrorCode значение Result
453     Возвращает ESQLitePreparedStatementStepResult::Error
```

<a id="sym-603302"></a>

## FSQLitePreparedStatement::GetColumnIndexByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 457 · function

```
int32 FSQLitePreparedStatement::GetColumnIndexByName(const TCHAR * InColumnName) const
```

AST · строки 457–464

```
459 Вызывает CacheColumnNames()
460 Возвращает CachedColumnNames.IndexOfByPredicate([&InColumnName](const FString& InPotentialMatch) { return FCString::Stricmp(*InPotentialMatch, InColumnName) == 0; // Column names are case-insensitive })
```

<a id="sym-603303"></a>

## FSQLitePreparedStatement::GetColumnIndexByName::__anondab7ba160202

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 461 · function

```
FSQLitePreparedStatement::GetColumnIndexByName::__anondab7ba160202(const FString& InPotentialMatch)
```

Лямбда AST · строки 461–463

```
460 Захват лямбды — [&InColumnName]
462 Возвращает FCString::Stricmp(*InPotentialMatch, InColumnName) == 0
```

<a id="sym-603304"></a>

## FSQLitePreparedStatement::GetColumnValueByName_Integer

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 467 · function

```
bool FSQLitePreparedStatement::GetColumnValueByName_Integer(const TCHAR * InColumnName,T & OutValue) const
```

AST · строки 467–470

```
469 Возвращает GetColumnValueByIndex_Integer(GetColumnIndexByName(InColumnName), OutValue)
```

<a id="sym-603305"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex_Integer

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 473 · function

```
bool FSQLitePreparedStatement::GetColumnValueByIndex_Integer(const int32 InColumnIndex,T & OutValue) const
```

AST · строки 473–482

```
475 Если (!Statement || !IsValidColumnIndex(InColumnIndex))
477   Возвращает false
480 Записывает в OutValue значение (T)sqlite3_column_int64(Statement, InColumnIndex)
481 Возвращает true
```

<a id="sym-603306"></a>

## FSQLitePreparedStatement::GetColumnValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 484 · function

```
bool FSQLitePreparedStatement::GetColumnValueByName(const TCHAR * InColumnName,int8 & OutValue) const
```

Возвращает результат GetColumnValueByName_Integer с аргументами InColumnName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 484–487

```
486 Возвращает GetColumnValueByName_Integer(InColumnName, OutValue)
```

<a id="sym-603307"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 489 · function

```
bool FSQLitePreparedStatement::GetColumnValueByIndex(const int32 InColumnIndex,int8 & OutValue) const
```

Возвращает результат GetColumnValueByIndex_Integer с аргументами InColumnIndex, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 489–492

```
491 Возвращает GetColumnValueByIndex_Integer(InColumnIndex, OutValue)
```

<a id="sym-603308"></a>

## FSQLitePreparedStatement::GetColumnValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 494 · function

```
bool FSQLitePreparedStatement::GetColumnValueByName(const TCHAR * InColumnName,uint8 & OutValue) const
```

Возвращает результат GetColumnValueByName_Integer с аргументами InColumnName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 494–497

```
496 Возвращает GetColumnValueByName_Integer(InColumnName, OutValue)
```

<a id="sym-603309"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 499 · function

```
bool FSQLitePreparedStatement::GetColumnValueByIndex(const int32 InColumnIndex,uint8 & OutValue) const
```

Возвращает результат GetColumnValueByIndex_Integer с аргументами InColumnIndex, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 499–502

```
501 Возвращает GetColumnValueByIndex_Integer(InColumnIndex, OutValue)
```

<a id="sym-603310"></a>

## FSQLitePreparedStatement::GetColumnValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 504 · function

```
bool FSQLitePreparedStatement::GetColumnValueByName(const TCHAR * InColumnName,int16 & OutValue) const
```

Возвращает результат GetColumnValueByName_Integer с аргументами InColumnName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 504–507

```
506 Возвращает GetColumnValueByName_Integer(InColumnName, OutValue)
```

<a id="sym-603311"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 509 · function

```
bool FSQLitePreparedStatement::GetColumnValueByIndex(const int32 InColumnIndex,int16 & OutValue) const
```

Возвращает результат GetColumnValueByIndex_Integer с аргументами InColumnIndex, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 509–512

```
511 Возвращает GetColumnValueByIndex_Integer(InColumnIndex, OutValue)
```

<a id="sym-603312"></a>

## FSQLitePreparedStatement::GetColumnValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 514 · function

```
bool FSQLitePreparedStatement::GetColumnValueByName(const TCHAR * InColumnName,uint16 & OutValue) const
```

Возвращает результат GetColumnValueByName_Integer с аргументами InColumnName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 514–517

```
516 Возвращает GetColumnValueByName_Integer(InColumnName, OutValue)
```

<a id="sym-603313"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 519 · function

```
bool FSQLitePreparedStatement::GetColumnValueByIndex(const int32 InColumnIndex,uint16 & OutValue) const
```

Возвращает результат GetColumnValueByIndex_Integer с аргументами InColumnIndex, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 519–522

```
521 Возвращает GetColumnValueByIndex_Integer(InColumnIndex, OutValue)
```

<a id="sym-603314"></a>

## FSQLitePreparedStatement::GetColumnValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 524 · function

```
bool FSQLitePreparedStatement::GetColumnValueByName(const TCHAR * InColumnName,int32 & OutValue) const
```

Возвращает результат GetColumnValueByName_Integer с аргументами InColumnName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 524–527

```
526 Возвращает GetColumnValueByName_Integer(InColumnName, OutValue)
```

<a id="sym-603315"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 529 · function

```
bool FSQLitePreparedStatement::GetColumnValueByIndex(const int32 InColumnIndex,int32 & OutValue) const
```

Возвращает результат GetColumnValueByIndex_Integer с аргументами InColumnIndex, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 529–532

```
531 Возвращает GetColumnValueByIndex_Integer(InColumnIndex, OutValue)
```

<a id="sym-603316"></a>

## FSQLitePreparedStatement::GetColumnValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 534 · function

```
bool FSQLitePreparedStatement::GetColumnValueByName(const TCHAR * InColumnName,uint32 & OutValue) const
```

Возвращает результат GetColumnValueByName_Integer с аргументами InColumnName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 534–537

```
536 Возвращает GetColumnValueByName_Integer(InColumnName, OutValue)
```

<a id="sym-603317"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 539 · function

```
bool FSQLitePreparedStatement::GetColumnValueByIndex(const int32 InColumnIndex,uint32 & OutValue) const
```

Возвращает результат GetColumnValueByIndex_Integer с аргументами InColumnIndex, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 539–542

```
541 Возвращает GetColumnValueByIndex_Integer(InColumnIndex, OutValue)
```

<a id="sym-603318"></a>

## FSQLitePreparedStatement::GetColumnValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 544 · function

```
bool FSQLitePreparedStatement::GetColumnValueByName(const TCHAR * InColumnName,int64 & OutValue) const
```

Возвращает результат GetColumnValueByName_Integer с аргументами InColumnName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 544–547

```
546 Возвращает GetColumnValueByName_Integer(InColumnName, OutValue)
```

<a id="sym-603319"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 549 · function

```
bool FSQLitePreparedStatement::GetColumnValueByIndex(const int32 InColumnIndex,int64 & OutValue) const
```

Возвращает результат GetColumnValueByIndex_Integer с аргументами InColumnIndex, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 549–552

```
551 Возвращает GetColumnValueByIndex_Integer(InColumnIndex, OutValue)
```

<a id="sym-603320"></a>

## FSQLitePreparedStatement::GetColumnValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 554 · function

```
bool FSQLitePreparedStatement::GetColumnValueByName(const TCHAR * InColumnName,uint64 & OutValue) const
```

Возвращает результат GetColumnValueByName_Integer с аргументами InColumnName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 554–557

```
556 Возвращает GetColumnValueByName_Integer(InColumnName, OutValue)
```

<a id="sym-603321"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 559 · function

```
bool FSQLitePreparedStatement::GetColumnValueByIndex(const int32 InColumnIndex,uint64 & OutValue) const
```

Возвращает результат GetColumnValueByIndex_Integer с аргументами InColumnIndex, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 559–562

```
561 Возвращает GetColumnValueByIndex_Integer(InColumnIndex, OutValue)
```

<a id="sym-603322"></a>

## FSQLitePreparedStatement::GetColumnValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 564 · function

```
bool FSQLitePreparedStatement::GetColumnValueByName(const TCHAR * InColumnName,FDateTime & OutValue) const
```

AST · строки 564–567

```
566 Возвращает GetColumnValueByIndex(GetColumnIndexByName(InColumnName), OutValue)
```

<a id="sym-603323"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 569 · function

```
bool FSQLitePreparedStatement::GetColumnValueByIndex(const int32 InColumnIndex,FDateTime & OutValue) const
```

AST · строки 569–578

```
571 Объявляет — int64 UnixTimestamp = 0;
572 Если (GetColumnValueByIndex(InColumnIndex, UnixTimestamp))
574   Записывает в OutValue значение FDateTime::FromUnixTimestamp(UnixTimestamp)
575   Возвращает true
577 Возвращает false
```

<a id="sym-603324"></a>

## FSQLitePreparedStatement::GetColumnValueByName_Real

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 581 · function

```
bool FSQLitePreparedStatement::GetColumnValueByName_Real(const TCHAR * InColumnName,T & OutValue) const
```

AST · строки 581–584

```
583 Возвращает GetColumnValueByIndex_Real(GetColumnIndexByName(InColumnName), OutValue)
```

<a id="sym-603325"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex_Real

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 587 · function

```
bool FSQLitePreparedStatement::GetColumnValueByIndex_Real(const int32 InColumnIndex,T & OutValue) const
```

AST · строки 587–596

```
589 Если (!Statement || !IsValidColumnIndex(InColumnIndex))
591   Возвращает false
594 Записывает в OutValue значение (T)sqlite3_column_double(Statement, InColumnIndex)
595 Возвращает true
```

<a id="sym-603326"></a>

## FSQLitePreparedStatement::GetColumnValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 598 · function

```
bool FSQLitePreparedStatement::GetColumnValueByName(const TCHAR * InColumnName,float & OutValue) const
```

Возвращает результат GetColumnValueByName_Real с аргументами InColumnName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 598–601

```
600 Возвращает GetColumnValueByName_Real(InColumnName, OutValue)
```

<a id="sym-603327"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 603 · function

```
bool FSQLitePreparedStatement::GetColumnValueByIndex(const int32 InColumnIndex,float & OutValue) const
```

Возвращает результат GetColumnValueByIndex_Real с аргументами InColumnIndex, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 603–606

```
605 Возвращает GetColumnValueByIndex_Real(InColumnIndex, OutValue)
```

<a id="sym-603328"></a>

## FSQLitePreparedStatement::GetColumnValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 608 · function

```
bool FSQLitePreparedStatement::GetColumnValueByName(const TCHAR * InColumnName,double & OutValue) const
```

Возвращает результат GetColumnValueByName_Real с аргументами InColumnName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 608–611

```
610 Возвращает GetColumnValueByName_Real(InColumnName, OutValue)
```

<a id="sym-603329"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 613 · function

```
bool FSQLitePreparedStatement::GetColumnValueByIndex(const int32 InColumnIndex,double & OutValue) const
```

Возвращает результат GetColumnValueByIndex_Real с аргументами InColumnIndex, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 613–616

```
615 Возвращает GetColumnValueByIndex_Real(InColumnIndex, OutValue)
```

<a id="sym-603330"></a>

## FSQLitePreparedStatement::GetColumnValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 618 · function

```
bool FSQLitePreparedStatement::GetColumnValueByName(const TCHAR * InColumnName,FString & OutValue) const
```

AST · строки 618–621

```
620 Возвращает GetColumnValueByIndex(GetColumnIndexByName(InColumnName), OutValue)
```

<a id="sym-603331"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 623 · function

```
bool FSQLitePreparedStatement::GetColumnValueByIndex(const int32 InColumnIndex,FString & OutValue) const
```

AST · строки 623–633

```
625 Если (!Statement || !IsValidColumnIndex(InColumnIndex))
627   Возвращает false
630 Объявляет — const char* ColumnValueUTF8 = (const char*)sqlite3_column_text(Statement, InColumnIndex);
631 Записывает в OutValue значение ColumnValueUTF8 ? UTF8_TO_TCHAR(ColumnValueUTF8) : TEXT("")
632 Возвращает true
```

<a id="sym-603332"></a>

## FSQLitePreparedStatement::GetColumnValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 635 · function

```
bool FSQLitePreparedStatement::GetColumnValueByName(const TCHAR * InColumnName,FName & OutValue) const
```

AST · строки 635–638

```
637 Возвращает GetColumnValueByIndex(GetColumnIndexByName(InColumnName), OutValue)
```

<a id="sym-603333"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 640 · function

```
bool FSQLitePreparedStatement::GetColumnValueByIndex(const int32 InColumnIndex,FName & OutValue) const
```

AST · строки 640–650

```
642 Если (!Statement || !IsValidColumnIndex(InColumnIndex))
644   Возвращает false
647 Объявляет — const char* ColumnValueUTF8 = (const char*)sqlite3_column_text(Statement, InColumnIndex);
648 Записывает в OutValue значение FName(ColumnValueUTF8 ? UTF8_TO_TCHAR(ColumnValueUTF8) : TEXT(""))
649 Возвращает true
```

<a id="sym-603334"></a>

## FSQLitePreparedStatement::GetColumnValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 652 · function

```
bool FSQLitePreparedStatement::GetColumnValueByName(const TCHAR * InColumnName,FText & OutValue) const
```

AST · строки 652–655

```
654 Возвращает GetColumnValueByIndex(GetColumnIndexByName(InColumnName), OutValue)
```

<a id="sym-603335"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 657 · function

```
bool FSQLitePreparedStatement::GetColumnValueByIndex(const int32 InColumnIndex,FText & OutValue) const
```

AST · строки 657–667

```
659 Если (!Statement || !IsValidColumnIndex(InColumnIndex))
661   Возвращает false
664 Объявляет — const char* ColumnValueUTF8 = (const char*)sqlite3_column_text(Statement, InColumnIndex);
665 Записывает в OutValue значение FTextStringHelper::CreateFromBuffer(ColumnValueUTF8 ? UTF8_TO_TCHAR(ColumnValueUTF8) : TEXT(""))
666 Возвращает true
```

<a id="sym-603336"></a>

## FSQLitePreparedStatement::GetColumnValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 669 · function

```
bool FSQLitePreparedStatement::GetColumnValueByName(const TCHAR * InColumnName,TArray<uint8> & OutValue) const
```

AST · строки 669–672

```
671 Возвращает GetColumnValueByIndex(GetColumnIndexByName(InColumnName), OutValue)
```

<a id="sym-603337"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 674 · function

```
bool FSQLitePreparedStatement::GetColumnValueByIndex(const int32 InColumnIndex,TArray<uint8> & OutValue) const
```

AST · строки 674–688

```
676 Если (!Statement || !IsValidColumnIndex(InColumnIndex))
678   Возвращает false
681 Объявляет — const uint8* ColumnValueBlob = (const uint8*)sqlite3_column_blob(Statement, InColumnIndex);
682 Объявляет — const int32 ColumnValueBlobSizeBytes = sqlite3_column_bytes(Statement, InColumnIndex);
684 Вызывает OutValue.Reset()
685 Вызывает OutValue.Append(ColumnValueBlob, ColumnValueBlobSizeBytes)
687 Возвращает true
```

<a id="sym-603338"></a>

## FSQLitePreparedStatement::GetColumnValueByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 690 · function

```
bool FSQLitePreparedStatement::GetColumnValueByName(const TCHAR * InColumnName,FGuid & OutValue) const
```

AST · строки 690–693

```
692 Возвращает GetColumnValueByIndex(GetColumnIndexByName(InColumnName), OutValue)
```

<a id="sym-603339"></a>

## FSQLitePreparedStatement::GetColumnValueByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 695 · function

```
bool FSQLitePreparedStatement::GetColumnValueByIndex(const int32 InColumnIndex,FGuid & OutValue) const
```

AST · строки 695–705

```
697 Объявляет — TArray<uint8> GuidBytes;
698 Если (GetColumnValueByIndex(InColumnIndex, GuidBytes))
700   Объявляет — FMemoryReader GuidReader(GuidBytes);
701   Операция — GuidReader << OutValue
702   Возвращает !GuidReader.GetError()
704 Возвращает false
```

<a id="sym-603340"></a>

## FSQLitePreparedStatement::GetColumnTypeByName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 707 · function

```
bool FSQLitePreparedStatement::GetColumnTypeByName(const TCHAR * InColumnName,ESQLiteColumnType & OutColumnType) const
```

AST · строки 707–710

```
709 Возвращает GetColumnTypeByIndex(GetColumnIndexByName(InColumnName), OutColumnType)
```

<a id="sym-603341"></a>

## FSQLitePreparedStatement::GetColumnTypeByIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 712 · function

```
bool FSQLitePreparedStatement::GetColumnTypeByIndex(const int32 InColumnIndex,ESQLiteColumnType & OutColumnType) const
```

AST · строки 712–734

```
714 Если (!Statement || !IsValidColumnIndex(InColumnIndex))
716   Возвращает false
719 Операция — #define SQLITE_COLUMN_TYPE_TO_WRAPPED_TYPE(A, B) case A: OutColumnType = B; break
720 Объявляет — const int ColumnTypeId = sqlite3_column_type(Statement, InColumnIndex);
721 Выбор ветви — switch (ColumnTypeId)
723   Вызывает SQLITE_COLUMN_TYPE_TO_WRAPPED_TYPE(SQLITE_INTEGER, ESQLiteColumnType::Integer)
724   Вызывает SQLITE_COLUMN_TYPE_TO_WRAPPED_TYPE(SQLITE_FLOAT, ESQLiteColumnType::Float)
725   Вызывает SQLITE_COLUMN_TYPE_TO_WRAPPED_TYPE(SQLITE_TEXT, ESQLiteColumnType::String)
726   Вызывает SQLITE_COLUMN_TYPE_TO_WRAPPED_TYPE(SQLITE_BLOB, ESQLiteColumnType::Blob)
727   Вызывает SQLITE_COLUMN_TYPE_TO_WRAPPED_TYPE(SQLITE_NULL, ESQLiteColumnType::Null)
728   Ветка default
729     Выходит из ближайшего цикла или switch — break;
731 Операция — #undef SQLITE_COLUMN_TYPE_TO_WRAPPED_TYPE
733 Возвращает true
```

<a id="sym-603342"></a>

## FSQLitePreparedStatement::GetColumnNames

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 736 · function

```
const TArray<FString> & FSQLitePreparedStatement::GetColumnNames() const
```

Границы Ctags · строки 736–740

```
738 Вызывает CacheColumnNames()
739 Возвращает CachedColumnNames
```

<a id="sym-603343"></a>

## FSQLitePreparedStatement::CacheColumnNames

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 742 · function

```
void FSQLitePreparedStatement::CacheColumnNames() const
```

AST · строки 742–757

```
744 Если (!Statement || CachedColumnNames.Num() > 0)
746   Завершает вызов без значения
749 Объявляет — const int32 ColumnCount = sqlite3_column_count(Statement);
750 Вызывает CachedColumnNames.Reserve(ColumnCount)
752 Цикл — for (int32 ColumnIndex = 0; ColumnIndex < ColumnCount; ++ColumnIndex)
754   Объявляет — const char* ColumnNameUTF8 = sqlite3_column_name(Statement, ColumnIndex);
755   Вызывает CachedColumnNames.Emplace(ColumnNameUTF8 ? UTF8_TO_TCHAR(ColumnNameUTF8) : TEXT(""))
```

<a id="sym-603344"></a>

## FSQLitePreparedStatement::IsValidColumnIndex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/SQLitePreparedStatement.cpp, строка 759 · function

```
bool FSQLitePreparedStatement::IsValidColumnIndex(const int32 InColumnIndex) const
```

AST · строки 759–763

```
761 Вызывает CacheColumnNames()
762 Возвращает InColumnIndex >= 0 && InColumnIndex < CachedColumnNames.Num()
```

<a id="sym-603345"></a>

## FSQLiteCoreTest::RunTest

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/Tests/SQLiteTest.cpp, строка 22 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSQLiteCoreTest,"System.Plugins.Database.SQLiteCore",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FSQLiteCoreTest::RunTest(const FString & Parameters)
```

AST · строки 22–92

```
24 Объявляет — FString Path = FPaths::ConvertRelativePathToFull(FPaths::AutomationTransientDir() / TEXT("SQLiteTests") / "SQLiteTest.db");
25 Вызывает IFileManager::Get().Delete(*Path)
26 Объявляет — bool bSuccess = true;
30 Объявляет — FSQLiteDatabase TestDb;
31 Обновляет bSuccess операцией &= с !TestDb.Open(*Path, ESQLiteDatabaseOpenMode::ReadWrite)
32 Обновляет bSuccess операцией &= с !TestDb.Close()
36 Объявляет — auto ReadBackRecordsAndValidateValues = [](FSQLiteDatabase& Db) { bool bSucceeded = true; // Read back the Records. FString SelectStatement = TEXT("SELECT * FROM users ORDER BY id"); Db.Execute(*SelectStatement, [&bSucceeded](const FSQLitePreparedStatement& Callback) { int64 Id; FString Name; FString Title; Callback.GetColumnValueByName(TEXT("id"), Id); Callback.GetColumnValueByName(TEXT("name"), Name); Callback.GetColumnValueByName(TEXT("title"), Title); bSucceeded &= (Id == 1); bSucceeded &= (Name == TEXT("John")); bSucceeded &= (Title == TEXT("Manager")); return ESQLitePreparedStatementExecuteRowResult::Stop; }); return bSucceeded; };
63 Объявляет — FSQLiteDatabase TestDb;
64 Обновляет bSuccess операцией &= с TestDb.Open(*Path, ESQLiteDatabaseOpenMode::ReadWriteCreate)
67 Объявляет — FString Statement = TEXT("CREATE TABLE users (id INTEGER NOT NULL,name TEXT, title TEXT)");
68 Обновляет bSuccess операцией &= с TestDb.Execute(*Statement)
71 Записывает в Statement значение TEXT("INSERT INTO users (id, name, title) VALUES (1, 'John', 'Manager')")
72 Обновляет bSuccess операцией &= с TestDb.Execute(*Statement)
73 Записывает в Statement значение TEXT("INSERT INTO users (id, name, title) VALUES (2, 'Mark', 'Engineer')")
74 Обновляет bSuccess операцией &= с TestDb.Execute(*Statement)
77 Обновляет bSuccess операцией &= с ReadBackRecordsAndValidateValues(TestDb)
78 Обновляет bSuccess операцией &= с TestDb.Close()
83 Объявляет — FSQLiteDatabase TestDb;
84 Обновляет bSuccess операцией &= с TestDb.Open(*Path, ESQLiteDatabaseOpenMode::ReadWriteCreate)
85 Обновляет bSuccess операцией &= с ReadBackRecordsAndValidateValues(TestDb)
86 Вызывает TestDb.Close()
89 Вызывает IFileManager::Get().Delete(*Path)
91 Возвращает bSuccess
```

<a id="sym-603346"></a>

## FSQLiteCoreTest::RunTest::__anonb0cc42b00102

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/Tests/SQLiteTest.cpp, строка 37 · function

```
FSQLiteCoreTest::RunTest::__anonb0cc42b00102(FSQLiteDatabase& Db)
```

Лямбда AST · строки 37–59

```
36 Захват лямбды — []
38 Объявляет — bool bSucceeded = true;
41 Объявляет — FString SelectStatement = TEXT("SELECT * FROM users ORDER BY id");
42 Вызывает Db.Execute(*SelectStatement, [&bSucceeded](const FSQLitePreparedStatement& Callback) { int64 Id; FString Name; FString Title; Callback.GetColumnValueByName(TEXT("id"), Id); Callback.GetColumnValueByName(TEXT("name"), Name); Callback.GetColumnValueByName(TEXT("title"), Title); bSucceeded &= (Id == 1); bSucceeded &= (Name == TEXT("John")); bSucceeded &= (Title == TEXT("Manager")); return ESQLitePreparedStatementExecuteRowResult::Stop; })
58 Возвращает bSucceeded
```

<a id="sym-603347"></a>

## FSQLiteCoreTest::RunTest::__anonb0cc42b00102::__anonb0cc42b00202

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/Tests/SQLiteTest.cpp, строка 43 · function

```
FSQLiteCoreTest::RunTest::__anonb0cc42b00102::__anonb0cc42b00202(const FSQLitePreparedStatement& Callback)
```

Лямбда AST · строки 43–56

```
42 Захват лямбды — [&bSucceeded]
44 Объявляет — int64 Id;
45 Объявляет — FString Name;
46 Объявляет — FString Title;
47 Вызывает Callback.GetColumnValueByName(TEXT("id"), Id)
48 Вызывает Callback.GetColumnValueByName(TEXT("name"), Name)
49 Вызывает Callback.GetColumnValueByName(TEXT("title"), Title)
51 Обновляет bSucceeded операцией &= с (Id == 1)
52 Обновляет bSucceeded операцией &= с (Name == TEXT("John"))
53 Обновляет bSucceeded операцией &= с (Title == TEXT("Manager"))
55 Возвращает ESQLitePreparedStatementExecuteRowResult::Stop
```

<a id="sym-603348"></a>

## sqlite3_libversion

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 502 · prototype

```
SQLITE_API const char * sqlite3_libversion(void)
```

[Разбор связанной реализации](symbols-0608.md#sym-607889)

<a id="sym-603349"></a>

## sqlite3_sourceid

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 503 · prototype

```
SQLITE_API const char * sqlite3_sourceid(void)
```

[Разбор связанной реализации](symbols-0610.md#sym-609919)

<a id="sym-603350"></a>

## sqlite3_libversion_number

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 504 · prototype

```
SQLITE_API int sqlite3_libversion_number(void)
```

[Разбор связанной реализации](symbols-0608.md#sym-607890)

<a id="sym-603351"></a>

## sqlite3_compileoption_used

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 529 · prototype

```
SQLITE_API int sqlite3_compileoption_used(const char * zOptName)
```

[Разбор связанной реализации](symbols-0609.md#sym-608008)

<a id="sym-603352"></a>

## sqlite3_compileoption_get

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 530 · prototype

```
SQLITE_API const char * sqlite3_compileoption_get(int N)
```

[Разбор связанной реализации](symbols-0609.md#sym-608009)

<a id="sym-603353"></a>

## sqlite3_threadsafe

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 572 · prototype

```
SQLITE_API int sqlite3_threadsafe(void)
```

[Разбор связанной реализации](symbols-0608.md#sym-607891)

Комментарий исходника

```
* CAPI3REF: Test To See If The Library Is Threadsafe
*
* ^The sqlite3_threadsafe() function returns zero if and only if
* SQLite was compiled with mutexing code omitted due to the
* [SQLITE_THREADSAFE] compile-time option being set to 0.
*
* SQLite can be compiled with or without mutexes.  When
* the [SQLITE_THREADSAFE] C preprocessor macro is 1 or 2, mutexes
* are enabled and SQLite is threadsafe.  When the
* [SQLITE_THREADSAFE] macro is 0,
* the mutexes are omitted.  Without the mutexes, it is not safe
* to use SQLite concurrently from more than one thread.
*
* Enabling mutexes incurs a measurable performance penalty.
* So if speed is of utmost importance, it makes sense to disable
* the mutexes.  But for maximum safety, mutexes should be enabled.
* ^The default behavior is for mutexes to be enabled.
*
* This interface can be used by an application to make sure that the
* version of SQLite that it is linking against was compiled with
* the desired setting of the [SQLITE_THREADSAFE] macro.
*
* This interface only reports on the compile-time mutex setting
* of the [SQLITE_THREADSAFE] flag.  If SQLite is compiled with
* SQLITE_THREADSAFE=1 or =2 then mutexes are enabled by default but
* can be fully or partially disabled using a call to [sqlite3_config()]
* with the verbs [SQLITE_CONFIG_SINGLETHREAD], [SQLITE_CONFIG_MULTITHREAD],
* or [SQLITE_CONFIG_SERIALIZED].  ^(The return value of the
* sqlite3_threadsafe() function shows only the compile-time setting of
* thread safety, not any run-time changes to that setting made by
* sqlite3_config(). In other words, the return value from sqlite3_threadsafe()
* is unchanged by calls to sqlite3_config().)^
*
* See the [threading mode] documentation for additional information.
```

<a id="sym-603354"></a>

## sqlite3_close

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 669 · prototype

```
SQLITE_API int sqlite3_close(sqlite3 *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607916)

Комментарий исходника

```
* CAPI3REF: Closing A Database Connection
* DESTRUCTOR: sqlite3
*
* ^The sqlite3_close() and sqlite3_close_v2() routines are destructors
* for the [sqlite3] object.
* ^Calls to sqlite3_close() and sqlite3_close_v2() return [SQLITE_OK] if
* the [sqlite3] object is successfully destroyed and all associated
* resources are deallocated.
*
* Ideally, applications should [sqlite3_finalize | finalize] all
* [prepared statements], [sqlite3_blob_close | close] all [BLOB handles], and
* [sqlite3_backup_finish | finish] all [sqlite3_backup] objects associated
* with the [sqlite3] object prior to attempting to close the object.
* ^If the database connection is associated with unfinalized prepared
* statements, BLOB handlers, and/or unfinished sqlite3_backup objects then
* sqlite3_close() will leave the database connection open and return
* [SQLITE_BUSY]. ^If sqlite3_close_v2() is called with unfinalized prepared
* statements, unclosed BLOB handlers, and/or unfinished sqlite3_backups,
* it returns [SQLITE_OK] regardless, but instead of deallocating the database
* connection immediately, it marks the database connection as an unusable
* "zombie" and makes arrangements to automatically deallocate the database
* connection after all prepared statements are finalized, all BLOB handles
* are closed, and all backups have finished. The sqlite3_close_v2() interface
* is intended for use with host languages that are garbage collected, and
* where the order in which destructors are called is arbitrary.
*
* ^If an [sqlite3] object is destroyed while a transaction is open,
* the transaction is automatically rolled back.
*
* The C parameter to [sqlite3_close(C)] and [sqlite3_close_v2(C)]
* must be either a NULL
* pointer or an [sqlite3] object pointer obtained
* from [sqlite3_open()], [sqlite3_open16()], or
* [sqlite3_open_v2()], and not previously closed.
* ^Calling sqlite3_close() or sqlite3_close_v2() with a NULL pointer
* argument is a harmless no-op.
```

<a id="sym-603355"></a>

## sqlite3_close_v2

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 670 · prototype

```
SQLITE_API int sqlite3_close_v2(sqlite3 *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607917)

<a id="sym-603356"></a>

## sqlite3_exec

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 743 · prototype

```
SQLITE_API int sqlite3_exec(sqlite3 *,const char * sql,int (* callback)(void *,int,char **,char **),void *,char ** errmsg)
```

Комментарий исходника

```
* CAPI3REF: One-Step Query Execution Interface
* METHOD: sqlite3
*
* The sqlite3_exec() interface is a convenience wrapper around
* [sqlite3_prepare_v2()], [sqlite3_step()], and [sqlite3_finalize()],
* that allows an application to run multiple statements of SQL
* without having to use a lot of C code.
*
* ^The sqlite3_exec() interface runs zero or more UTF-8 encoded,
* semicolon-separate SQL statements passed into its 2nd argument,
* in the context of the [database connection] passed in as its 1st
* argument.  ^If the callback function of the 3rd argument to
* sqlite3_exec() is not NULL, then it is invoked for each result row
* coming out of the evaluated SQL statements.  ^The 4th argument to
* sqlite3_exec() is relayed through to the 1st argument of each
* callback invocation.  ^If the callback pointer to sqlite3_exec()
* is NULL, then no callback is ever invoked and result rows are
* ignored.
*
* ^If an error occurs while evaluating the SQL statements passed into
* sqlite3_exec(), then execution of the current statement stops and
* subsequent statements are skipped.  ^If the 5th parameter to sqlite3_exec()
* is not NULL then any error message is written into memory obtained
* from [sqlite3_malloc()] and passed back through the 5th parameter.
* To avoid memory leaks, the application should invoke [sqlite3_free()]
* on error message strings returned through the 5th parameter of
* sqlite3_exec() after the error message string is no longer needed.
* ^If the 5th parameter to sqlite3_exec() is not NULL and no errors
* occur, then sqlite3_exec() sets the pointer in its 5th parameter to
* NULL before returning.
*
* ^If an sqlite3_exec() callback returns non-zero, the sqlite3_exec()
* routine returns SQLITE_ABORT without invoking the callback again and
* without running any subsequent SQL statements.
*
* ^The 2nd argument to the sqlite3_exec() callback function is the
* number of columns in the result.  ^The 3rd argument to the sqlite3_exec()
* callback is an array of pointers to strings obtained as if from
* [sqlite3_column_text()], one for each column.  ^If an element of a
* result row is NULL then the corresponding string pointer for the
* sqlite3_exec() callback is a NULL pointer.  ^The 4th argument to the
* sqlite3_exec() callback is an array of pointers to strings where each
* entry represents the name of corresponding result column as obtained
* from [sqlite3_column_name()].
*
* ^If the 2nd parameter to sqlite3_exec() is a NULL pointer, a pointer
* to an empty string, or a pointer that contains only whitespace and/or
* SQL comments, then no SQL statements are evaluated and the database
* is not changed.
*
* Restrictions:
*
* <ul>
* <li> The application must ensure that the 1st parameter to sqlite3_exec()
*      is a valid and open [database connection].
* <li> The application must not close the [database connection] specified by
*      the 1st parameter to sqlite3_exec() while sqlite3_exec() is running.
* <li> The application must not modify the SQL statement text passed into
*      the 2nd parameter of sqlite3_exec() while sqlite3_exec() is running.
* <li> The application must not dereference the arrays or string pointers
*       passed as the 3rd and 4th callback parameters after it returns.
* </ul>
```

<a id="sym-603357"></a>

## sqlite3_initialize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 1968 · prototype

```
SQLITE_API int sqlite3_initialize(void)
```

[Разбор связанной реализации](symbols-0608.md#sym-607892)

Комментарий исходника

```
* CAPI3REF: Initialize The SQLite Library
*
* ^The sqlite3_initialize() routine initializes the
* SQLite library.  ^The sqlite3_shutdown() routine
* deallocates any resources that were allocated by sqlite3_initialize().
* These routines are designed to aid in process initialization and
* shutdown on embedded systems.  Workstation applications using
* SQLite normally do not need to invoke either of these routines.
*
* A call to sqlite3_initialize() is an "effective" call if it is
* the first time sqlite3_initialize() is invoked during the lifetime of
* the process, or if it is the first time sqlite3_initialize() is invoked
* following a call to sqlite3_shutdown().  ^(Only an effective call
* of sqlite3_initialize() does any initialization.  All other calls
* are harmless no-ops.)^
*
* A call to sqlite3_shutdown() is an "effective" call if it is the first
* call to sqlite3_shutdown() since the last sqlite3_initialize().  ^(Only
* an effective call to sqlite3_shutdown() does any deinitialization.
* All other valid calls to sqlite3_shutdown() are harmless no-ops.)^
*
* The sqlite3_initialize() interface is threadsafe, but sqlite3_shutdown()
* is not.  The sqlite3_shutdown() interface must only be called from a
* single thread.  All open [database connections] must be closed and all
* other SQLite resources must be deallocated prior to invoking
* sqlite3_shutdown().
*
* Among other things, ^sqlite3_initialize() will invoke
* sqlite3_os_init().  Similarly, ^sqlite3_shutdown()
* will invoke sqlite3_os_end().
*
* ^The sqlite3_initialize() routine returns [SQLITE_OK] on success.
* ^If for some reason, sqlite3_initialize() is unable to initialize
* the library (perhaps it is unable to allocate a needed resource such
* as a mutex) it returns an [error code] other than [SQLITE_OK].
*
* ^The sqlite3_initialize() routine is called internally by many other
* SQLite interfaces so that an application usually does not need to
* invoke sqlite3_initialize() directly.  For example, [sqlite3_open()]
* calls sqlite3_initialize() so the SQLite library will be automatically
* initialized when [sqlite3_open()] is called if it has not be initialized
* already.  ^However, if SQLite is compiled with the [SQLITE_OMIT_AUTOINIT]
* compile-time option, then the automatic calls to sqlite3_initialize()
* are omitted and the application must call sqlite3_initialize() directly
* prior to using any other SQLite interface.  For maximum portability,
* it is recommended that applications always invoke sqlite3_initialize()
* directly prior to using any other SQLite interface.  Future releases
* of SQLite may require this.  In other words, the behavior exhibited
* when SQLite is compiled with [SQLITE_OMIT_AUTOINIT] might become the
* default behavior in some future release of SQLite.
*
* The sqlite3_os_init() routine does operating-system specific
* initialization of the SQLite library.  The sqlite3_os_end()
* routine undoes the effect of sqlite3_os_init().  Typical tasks
* performed by these routines include allocation or deallocation
* of static resources, initialization of global variables,
* setting up a default [sqlite3_vfs] module, or setting up
* a default configuration using [sqlite3_config()].
*
* The application should never invoke either sqlite3_os_init()
* or sqlite3_os_end() directly.  The application should only invoke
* sqlite3_initialize() and sqlite3_shutdown().  The sqlite3_os_init()
* interface is called automatically by sqlite3_initialize() and
* sqlite3_os_end() is called by sqlite3_shutdown().  Appropriate
* implementations for sqlite3_os_init() and sqlite3_os_end()
* are built into SQLite when it is compiled for Unix, Windows, or OS/2.
* When [custom builds | built for other platforms]
* (using the [SQLITE_OS_OTHER=1] compile-time
* option) the application must supply a suitable implementation for
* sqlite3_os_init() and sqlite3_os_end().  An application-supplied
* implementation of sqlite3_os_init() or sqlite3_os_end()
* must return [SQLITE_OK] on success and some other [error code] upon
* failure.
```

<a id="sym-603358"></a>

## sqlite3_shutdown

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 1969 · prototype

```
SQLITE_API int sqlite3_shutdown(void)
```

[Разбор связанной реализации](symbols-0608.md#sym-607893)

<a id="sym-603359"></a>

## sqlite3_os_init

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 1970 · prototype

```
SQLITE_API int sqlite3_os_init(void)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 26604](symbols-0605.md#sym-604880)

<a id="sym-603360"></a>

## sqlite3_os_end

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 1971 · prototype

```
SQLITE_API int sqlite3_os_end(void)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 181492](symbols-0608.md#sym-607893)

<a id="sym-603361"></a>

## sqlite3_config

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 2007 · prototype

```
SQLITE_API int sqlite3_config(int,...)
```

[Разбор связанной реализации](symbols-0608.md#sym-607894)

Комментарий исходника

```
* CAPI3REF: Configuring The SQLite Library
*
* The sqlite3_config() interface is used to make global configuration
* changes to SQLite in order to tune SQLite to the specific needs of
* the application.  The default configuration is recommended for most
* applications and so this routine is usually not necessary.  It is
* provided to support rare applications with unusual needs.
*
* <b>The sqlite3_config() interface is not threadsafe. The application
* must ensure that no other SQLite interfaces are invoked by other
* threads while sqlite3_config() is running.</b>
*
* The first argument to sqlite3_config() is an integer
* [configuration option] that determines
* what property of SQLite is to be configured.  Subsequent arguments
* vary depending on the [configuration option]
* in the first argument.
*
* For most configuration options, the sqlite3_config() interface
* may only be invoked prior to library initialization using
* [sqlite3_initialize()] or after shutdown by [sqlite3_shutdown()].
* The exceptional configuration options that may be invoked at any time
* are called "anytime configuration options".
* ^If sqlite3_config() is called after [sqlite3_initialize()] and before
* [sqlite3_shutdown()] with a first argument that is not an anytime
* configuration option, then the sqlite3_config() call will return SQLITE_MISUSE.
* Note, however, that ^sqlite3_config() can be called as part of the
* implementation of an application-defined [sqlite3_os_init()].
*
* ^When a configuration option is set, sqlite3_config() returns [SQLITE_OK].
* ^If the option is unknown or SQLite is unable to set the option
* then this routine returns a non-zero [error code].
```

<a id="sym-603362"></a>

## sqlite3_db_config

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 2026 · prototype

```
SQLITE_API int sqlite3_db_config(sqlite3 *,int op,...)
```

[Разбор связанной реализации](symbols-0608.md#sym-607899)

Комментарий исходника

```
* CAPI3REF: Configure database connections
* METHOD: sqlite3
*
* The sqlite3_db_config() interface is used to make configuration
* changes to a [database connection].  The interface is similar to
* [sqlite3_config()] except that the changes apply to a single
* [database connection] (specified in the first argument).
*
* The second argument to sqlite3_db_config(D,V,...)  is the
* [SQLITE_DBCONFIG_LOOKASIDE | configuration verb] - an integer code
* that indicates what aspect of the [database connection] is being configured.
* Subsequent arguments vary depending on the configuration verb.
*
* ^Calls to sqlite3_db_config() return SQLITE_OK if and only if
* the call is considered successful.
```

<a id="sym-603363"></a>

## sqlite3_extended_result_codes

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 2868 · prototype

```
SQLITE_API int sqlite3_extended_result_codes(sqlite3 *,int onoff)
```

[Разбор связанной реализации](symbols-0608.md#sym-607986)

Комментарий исходника

```
* CAPI3REF: Enable Or Disable Extended Result Codes
* METHOD: sqlite3
*
* ^The sqlite3_extended_result_codes() routine enables or disables the
* [extended result codes] feature of SQLite. ^The extended result
* codes are disabled by default for historical compatibility.
```

<a id="sym-603364"></a>

## sqlite3_last_insert_rowid

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 2930 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_last_insert_rowid(sqlite3 *)
```

Комментарий исходника

```
* CAPI3REF: Last Insert Rowid
* METHOD: sqlite3
*
* ^Each entry in most SQLite tables (except for [WITHOUT ROWID] tables)
* has a unique 64-bit signed
* integer key called the [ROWID | "rowid"]. ^The rowid is always available
* as an undeclared column named ROWID, OID, or _ROWID_ as long as those
* names are not also used by explicitly declared columns. ^If
* the table has a column of type [INTEGER PRIMARY KEY] then that column
* is another alias for the rowid.
*
* ^The sqlite3_last_insert_rowid(D) interface usually returns the [rowid] of
* the most recent successful [INSERT] into a rowid table or [virtual table]
* on database connection D. ^Inserts into [WITHOUT ROWID] tables are not
* recorded. ^If no successful [INSERT]s into rowid tables have ever occurred
* on the database connection D, then sqlite3_last_insert_rowid(D) returns
* zero.
*
* As well as being set automatically as rows are inserted into database
* tables, the value returned by this function may be set explicitly by
* [sqlite3_set_last_insert_rowid()]
*
* Some virtual table implementations may INSERT rows into rowid tables as
* part of committing a transaction (e.g. to flush data accumulated in memory
* to disk). In this case subsequent calls to this function return the rowid
* associated with these internal INSERT operations, which leads to
* unintuitive results. Virtual table implementations that do write to rowid
* tables in this way can avoid this problem by restoring the original
* rowid value using [sqlite3_set_last_insert_rowid()] before returning
* control to the user.
*
* ^(If an [INSERT] occurs within a trigger then this routine will
* return the [rowid] of the inserted row as long as the trigger is
* running. Once the trigger program ends, the value returned
* by this routine reverts to what it was before the trigger was fired.)^
*
* ^An [INSERT] that fails due to a constraint violation is not a
* successful [INSERT] and does not change the value returned by this
* routine.  ^Thus INSERT OR FAIL, INSERT OR IGNORE, INSERT OR ROLLBACK,
* and INSERT OR ABORT make no changes to the return value of this
* routine when their insertion fails.  ^(When INSERT OR REPLACE
* encounters a constraint violation, it does not fail.  The
* INSERT continues to completion after deleting rows that caused
* the constraint problem so INSERT OR REPLACE will always change
* the return value of this interface.)^
*
* ^For the purposes of this routine, an [INSERT] is considered to
* be successful even if it is subsequently rolled back.
*
* This function is accessible to SQL statements via the
* [last_insert_rowid() SQL function].
*
* If a separate thread performs a new [INSERT] on the same
* database connection while the [sqlite3_last_insert_rowid()]
* function is running and thus changes the last insert [rowid],
* then the value returned by [sqlite3_last_insert_rowid()] is
* unpredictable and might not equal either the old or the new
* last insert [rowid].
```

<a id="sym-603365"></a>

## sqlite3_set_last_insert_rowid

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 2940 · prototype

```
SQLITE_API void sqlite3_set_last_insert_rowid(sqlite3 *,sqlite3_int64)
```

[Разбор связанной реализации](symbols-0608.md#sym-607905)

Комментарий исходника

```
* CAPI3REF: Set the Last Insert Rowid value.
* METHOD: sqlite3
*
* The sqlite3_set_last_insert_rowid(D, R) method allows the application to
* set the value returned by calling sqlite3_last_insert_rowid(D) to R
* without inserting a row into the database.
```

<a id="sym-603366"></a>

## sqlite3_changes

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 3001 · prototype

```
SQLITE_API int sqlite3_changes(sqlite3 *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607907)

Комментарий исходника

```
* CAPI3REF: Count The Number Of Rows Modified
* METHOD: sqlite3
*
* ^These functions return the number of rows modified, inserted or
* deleted by the most recently completed INSERT, UPDATE or DELETE
* statement on the database connection specified by the only parameter.
* The two functions are identical except for the type of the return value
* and that if the number of rows modified by the most recent INSERT, UPDATE
* or DELETE is greater than the maximum value supported by type "int", then
* the return value of sqlite3_changes() is undefined. ^Executing any other
* type of SQL statement does not modify the value returned by these functions.
*
* ^Only changes made directly by the INSERT, UPDATE or DELETE statement are
* considered - auxiliary changes caused by [CREATE TRIGGER | triggers],
* [foreign key actions] or [REPLACE] constraint resolution are not counted.
*
* Changes to a view that are intercepted by
* [INSTEAD OF trigger | INSTEAD OF triggers] are not counted. ^The value
* returned by sqlite3_changes() immediately after an INSERT, UPDATE or
* DELETE statement run on a view is always zero. Only changes made to real
* tables are counted.
*
* Things are more complicated if the sqlite3_changes() function is
* executed while a trigger program is running. This may happen if the
* program uses the [changes() SQL function], or if some other callback
* function invokes sqlite3_changes() directly. Essentially:
*
* <ul>
*   <li> ^(Before entering a trigger program the value returned by
*        sqlite3_changes() function is saved. After the trigger program
*        has finished, the original value is restored.)^
*
*   <li> ^(Within a trigger program each INSERT, UPDATE and DELETE
*        statement sets the value returned by sqlite3_changes()
*        upon completion as normal. Of course, this value will not include
*        any changes performed by sub-triggers, as the sqlite3_changes()
*        value will be saved and restored after each sub-trigger has run.)^
* </ul>
*
* ^This means that if the changes() SQL function (or similar) is used
* by the first INSERT, UPDATE or DELETE statement within a trigger, it
* returns the value as set when the calling statement began executing.
* ^If it is used by the second or subsequent such statement within a trigger
* program, the value returned reflects the number of rows modified by the
* previous INSERT, UPDATE or DELETE statement within the same trigger.
*
* If a separate thread makes changes on the same database connection
* while [sqlite3_changes()] is running then the value returned
* is unpredictable and not meaningful.
*
* See also:
* <ul>
* <li> the [sqlite3_total_changes()] interface
* <li> the [count_changes pragma]
* <li> the [changes() SQL function]
* <li> the [data_version pragma]
* </ul>
```

<a id="sym-603367"></a>

## sqlite3_changes64

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 3002 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_changes64(sqlite3 *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607906)

<a id="sym-603368"></a>

## sqlite3_total_changes

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 3043 · prototype

```
SQLITE_API int sqlite3_total_changes(sqlite3 *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607909)

Комментарий исходника

```
* CAPI3REF: Total Number Of Rows Modified
* METHOD: sqlite3
*
* ^These functions return the total number of rows inserted, modified or
* deleted by all [INSERT], [UPDATE] or [DELETE] statements completed
* since the database connection was opened, including those executed as
* part of trigger programs. The two functions are identical except for the
* type of the return value and that if the number of rows modified by the
* connection exceeds the maximum value supported by type "int", then
* the return value of sqlite3_total_changes() is undefined. ^Executing
* any other type of SQL statement does not affect the value returned by
* sqlite3_total_changes().
*
* ^Changes made as part of [foreign key actions] are included in the
* count, but those made as part of REPLACE constraint resolution are
* not. ^Changes to a view that are intercepted by INSTEAD OF triggers
* are not counted.
*
* The [sqlite3_total_changes(D)] interface only reports the number
* of rows that changed due to SQL statement run against database
* connection D.  Any changes by other database connections are ignored.
* To detect changes against a database file from other database
* connections use the [PRAGMA data_version] command or the
* [SQLITE_FCNTL_DATA_VERSION] [file control].
*
* If a separate thread makes changes on the same database connection
* while [sqlite3_total_changes()] is running then the value
* returned is unpredictable and not meaningful.
*
* See also:
* <ul>
* <li> the [sqlite3_changes()] interface
* <li> the [count_changes pragma]
* <li> the [changes() SQL function]
* <li> the [data_version pragma]
* <li> the [SQLITE_FCNTL_DATA_VERSION] [file control]
* </ul>
```

<a id="sym-603369"></a>

## sqlite3_total_changes64

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 3044 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_total_changes64(sqlite3 *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607908)

<a id="sym-603370"></a>

## sqlite3_interrupt

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 3085 · prototype

```
SQLITE_API void sqlite3_interrupt(sqlite3 *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607927)

Комментарий исходника

```
* CAPI3REF: Interrupt A Long-Running Query
* METHOD: sqlite3
*
* ^This function causes any pending database operation to abort and
* return at its earliest opportunity. This routine is typically
* called in response to a user action such as pressing "Cancel"
* or Ctrl-C where the user wants a long query operation to halt
* immediately.
*
* ^It is safe to call this routine from a thread different from the
* thread that is currently running the database operation.  But it
* is not safe to call this routine with a [database connection] that
* is closed or might close before sqlite3_interrupt() returns.
*
* ^If an SQL operation is very nearly finished at the time when
* sqlite3_interrupt() is called, then it might not have an opportunity
* to be interrupted and might continue to completion.
*
* ^An SQL operation that is interrupted will return [SQLITE_INTERRUPT].
* ^If the interrupted SQL operation is an INSERT, UPDATE, or DELETE
* that is inside an explicit transaction, then the entire transaction
* will be rolled back automatically.
*
* ^The sqlite3_interrupt(D) call is in effect until all currently running
* SQL statements on [database connection] D complete.  ^Any new SQL statements
* that are started after the sqlite3_interrupt() call and before the
* running statement count reaches zero are interrupted as if they had been
* running prior to the sqlite3_interrupt() call.  ^New SQL statements
* that are started after the running statement count reaches zero are
* not effected by the sqlite3_interrupt().
* ^A call to sqlite3_interrupt(D) that occurs when there are no running
* SQL statements is a no-op and has no effect on SQL statements
* that are started after the sqlite3_interrupt() call returns.
*
* ^The [sqlite3_is_interrupted(D)] interface can be used to determine whether
* or not an interrupt is currently in effect for [database connection] D.
* It returns 1 if an interrupt is currently in effect, or 0 otherwise.
```

<a id="sym-603371"></a>

## sqlite3_is_interrupted

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 3086 · prototype

```
SQLITE_API int sqlite3_is_interrupted(sqlite3 *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607928)

<a id="sym-603372"></a>

## sqlite3_complete

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 3121 · prototype

```
SQLITE_API int sqlite3_complete(const char * sql)
```

[Разбор связанной реализации](symbols-0608.md#sym-607880)

Комментарий исходника

```
* CAPI3REF: Determine If An SQL Statement Is Complete
*
* These routines are useful during command-line input to determine if the
* currently entered text seems to form a complete SQL statement or
* if additional input is needed before sending the text into
* SQLite for parsing.  ^These routines return 1 if the input string
* appears to be a complete SQL statement.  ^A statement is judged to be
* complete if it ends with a semicolon token and is not a prefix of a
* well-formed CREATE TRIGGER statement.  ^Semicolons that are embedded within
* string literals or quoted identifier names or comments are not
* independent tokens (they are part of the token in which they are
* embedded) and thus do not count as a statement terminator.  ^Whitespace
* and comments that follow the final semicolon are ignored.
*
* ^These routines return 0 if the statement is incomplete.  ^If a
* memory allocation fails, then SQLITE_NOMEM is returned.
*
* ^These routines do not parse the SQL statements thus
* will not detect syntactically incorrect SQL.
*
* ^(If SQLite has not been initialized using [sqlite3_initialize()] prior
* to invoking sqlite3_complete16() then sqlite3_initialize() is invoked
* automatically by sqlite3_complete16().  If that initialization fails,
* then the return value from sqlite3_complete16() will be non-zero
* regardless of whether or not the input SQL is complete.)^
*
* The input to [sqlite3_complete()] must be a zero-terminated
* UTF-8 string.
*
* The input to [sqlite3_complete16()] must be a zero-terminated
* UTF-16 string in native byte order.
```

<a id="sym-603373"></a>

## sqlite3_complete16

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 3122 · prototype

```
SQLITE_API int sqlite3_complete16(const void * sql)
```

[Разбор связанной реализации](symbols-0608.md#sym-607881)

<a id="sym-603374"></a>

## sqlite3_busy_handler

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 3183 · prototype

```
SQLITE_API int sqlite3_busy_handler(sqlite3 *,int (*)(void *,int),void *)
```

Комментарий исходника

```
* CAPI3REF: Register A Callback To Handle SQLITE_BUSY Errors
* KEYWORDS: {busy-handler callback} {busy handler}
* METHOD: sqlite3
*
* ^The sqlite3_busy_handler(D,X,P) routine sets a callback function X
* that might be invoked with argument P whenever
* an attempt is made to access a database table associated with
* [database connection] D when another thread
* or process has the table locked.
* The sqlite3_busy_handler() interface is used to implement
* [sqlite3_busy_timeout()] and [PRAGMA busy_timeout].
*
* ^If the busy callback is NULL, then [SQLITE_BUSY]
* is returned immediately upon encountering the lock.  ^If the busy callback
* is not NULL, then the callback might be invoked with two arguments.
*
* ^The first argument to the busy handler is a copy of the void* pointer which
* is the third argument to sqlite3_busy_handler().  ^The second argument to
* the busy handler callback is the number of times that the busy handler has
* been invoked previously for the same locking event.  ^If the
* busy callback returns 0, then no additional attempts are made to
* access the database and [SQLITE_BUSY] is returned
* to the application.
* ^If the callback returns non-zero, then another attempt
* is made to access the database and the cycle repeats.
*
* The presence of a busy handler does not guarantee that it will be invoked
* when there is lock contention. ^If SQLite determines that invoking the busy
* handler could result in a deadlock, it will go ahead and return [SQLITE_BUSY]
* to the application instead of invoking the
* busy handler.
* Consider a scenario where one process is holding a read lock that
* it is trying to promote to a reserved lock and
* a second process is holding a reserved lock that it is trying
* to promote to an exclusive lock.  The first process cannot proceed
* because it is blocked by the second and the second process cannot
* proceed because it is blocked by the first.  If both processes
* invoke the busy handlers, neither will make any progress.  Therefore,
* SQLite returns [SQLITE_BUSY] for the first process, hoping that this
* will induce the first process to release its read lock and allow
* the second process to proceed.
*
* ^The default busy callback is NULL.
*
* ^(There can only be a single busy handler defined for each
* [database connection].  Setting a new busy handler clears any
* previously set handler.)^  ^Note that calling [sqlite3_busy_timeout()]
* or evaluating [PRAGMA busy_timeout=N] will change the
* busy handler and thus clear any previously set busy handler.
*
* The busy callback should not take any actions which modify the
* database connection that invoked the busy handler.  In other words,
* the busy handler is not reentrant.  Any such actions
* result in undefined behavior.
*
* A busy handler must not close the database connection
* or [prepared statement] that invoked the busy handler.
```

<a id="sym-603375"></a>

## sqlite3_busy_timeout

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 3206 · prototype

```
SQLITE_API int sqlite3_busy_timeout(sqlite3 *,int ms)
```

[Разбор связанной реализации](symbols-0608.md#sym-607926)

Комментарий исходника

```
* CAPI3REF: Set A Busy Timeout
* METHOD: sqlite3
*
* ^This routine sets a [sqlite3_busy_handler | busy handler] that sleeps
* for a specified amount of time when a table is locked.  ^The handler
* will sleep multiple times until at least "ms" milliseconds of sleeping
* have accumulated.  ^After at least "ms" milliseconds of sleeping,
* the handler returns 0 which causes [sqlite3_step()] to return
* [SQLITE_BUSY].
*
* ^Calling this routine with an argument less than or equal to zero
* turns off all busy handlers.
*
* ^(There can only be a single busy handler for a particular
* [database connection] at any given moment.  If another busy handler
* was defined  (using [sqlite3_busy_handler()]) prior to calling
* this routine, that other busy handler is cleared.)^
*
* See also:  [PRAGMA busy_timeout]
```

<a id="sym-603376"></a>

## sqlite3_get_table

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 3281 · prototype

```
SQLITE_API int sqlite3_get_table(sqlite3 * db,const char * zSql,char *** pazResult,int * pnRow,int * pnColumn,char ** pzErrmsg)
```

[Разбор связанной реализации](symbols-0608.md#sym-607499)

Комментарий исходника

```
* CAPI3REF: Convenience Routines For Running Queries
* METHOD: sqlite3
*
* This is a legacy interface that is preserved for backwards compatibility.
* Use of this interface is not recommended.
*
* Definition: A <b>result table</b> is memory data structure created by the
* [sqlite3_get_table()] interface.  A result table records the
* complete query results from one or more queries.
*
* The table conceptually has a number of rows and columns.  But
* these numbers are not part of the result table itself.  These
* numbers are obtained separately.  Let N be the number of rows
* and M be the number of columns.
*
* A result table is an array of pointers to zero-terminated UTF-8 strings.
* There are (N+1)*M elements in the array.  The first M pointers point
* to zero-terminated strings that  contain the names of the columns.
* The remaining entries all point to query results.  NULL values result
* in NULL pointers.  All other values are in their UTF-8 zero-terminated
* string representation as returned by [sqlite3_column_text()].
*
* A result table might consist of one or more memory allocations.
* It is not safe to pass a result table directly to [sqlite3_free()].
* A result table should be deallocated using [sqlite3_free_table()].
*
* ^(As an example of the result table format, suppose a query result
* is as follows:
*
* <blockquote><pre>
*        Name        | Age
*        -----------------------
*        Alice       | 43
*        Bob         | 28
*        Cindy       | 21
* </pre></blockquote>
*
* There are two columns (M==2) and three rows (N==3).  Thus the
* result table has 8 entries.  Suppose the result table is stored
* in an array named azResult.  Then azResult holds this content:
*
* <blockquote><pre>
*        azResult&#91;0] = "Name";
*        azResult&#91;1] = "Age";
*        azResult&#91;2] = "Alice";
*        azResult&#91;3] = "43";
*        azResult&#91;4] = "Bob";
*        azResult&#91;5] = "28";
*        azResult&#91;6] = "Cindy";
*        azResult&#91;7] = "21";
* </pre></blockquote>)^
*
* ^The sqlite3_get_table() function evaluates one or more
* semicolon-separated SQL statements in the zero-terminated UTF-8
* string of its 2nd parameter and returns a result table to the
* pointer given in its 3rd parameter.
*
* After the application has finished with the result from sqlite3_get_table(),
* it must pass the result table pointer to sqlite3_free_table() in order to
* release the memory that was malloced.  Because of the way the
* [sqlite3_malloc()] happens within sqlite3_get_table(), the calling
* function must not try to call [sqlite3_free()] directly.  Only
* [sqlite3_free_table()] is able to release the memory properly and safely.
*
* The sqlite3_get_table() interface is implemented as a wrapper around
* [sqlite3_exec()].  The sqlite3_get_table() routine does not have access
* to any internal data structures of SQLite.  It uses only the public
* interface defined here.  As a consequence, errors that occur in the
* wrapper layer outside of the internal [sqlite3_exec()] call are not
* reflected in subsequent calls to [sqlite3_errcode()] or
* [sqlite3_errmsg()].
```

<a id="sym-603377"></a>

## sqlite3_free_table

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 3289 · prototype

```
SQLITE_API void sqlite3_free_table(char ** result)
```

[Разбор связанной реализации](symbols-0608.md#sym-607500)

<a id="sym-603378"></a>

## sqlite3_mprintf

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 3331 · prototype

```
SQLITE_API char * sqlite3_mprintf(const char *,...)
```

[Разбор связанной реализации](symbols-0606.md#sym-605101)

Комментарий исходника

```
* CAPI3REF: Formatted String Printing Functions
*
* These routines are work-alikes of the "printf()" family of functions
* from the standard C library.
* These routines understand most of the common formatting options from
* the standard library printf()
* plus some additional non-standard formats ([%q], [%Q], [%w], and [%z]).
* See the [built-in printf()] documentation for details.
*
* ^The sqlite3_mprintf() and sqlite3_vmprintf() routines write their
* results into memory obtained from [sqlite3_malloc64()].
* The strings returned by these two routines should be
* released by [sqlite3_free()].  ^Both routines return a
* NULL pointer if [sqlite3_malloc64()] is unable to allocate enough
* memory to hold the resulting string.
*
* ^(The sqlite3_snprintf() routine is similar to "snprintf()" from
* the standard C library.  The result is written into the
* buffer supplied as the second parameter whose size is given by
* the first parameter. Note that the order of the
* first two parameters is reversed from snprintf().)^  This is an
* historical accident that cannot be fixed without breaking
* backwards compatibility.  ^(Note also that sqlite3_snprintf()
* returns a pointer to its buffer instead of the number of
* characters actually written into the buffer.)^  We admit that
* the number of characters written would be a more useful return
* value but we cannot change the implementation of sqlite3_snprintf()
* now without breaking compatibility.
*
* ^As long as the buffer size is greater than zero, sqlite3_snprintf()
* guarantees that the buffer is always zero-terminated.  ^The first
* parameter "n" is the total size of the buffer, including space for
* the zero terminator.  So the longest string that can be completely
* written will be n-1 characters.
*
* ^The sqlite3_vsnprintf() routine is a varargs version of sqlite3_snprintf().
*
* See also:  [built-in printf()], [printf() SQL function]
```

<a id="sym-603379"></a>

## sqlite3_vmprintf

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 3332 · prototype

```
SQLITE_API char * sqlite3_vmprintf(const char *,va_list)
```

[Разбор связанной реализации](symbols-0606.md#sym-605100)

<a id="sym-603380"></a>

## sqlite3_snprintf

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 3333 · prototype

```
SQLITE_API char * sqlite3_snprintf(int,char *,const char *,...)
```

[Разбор связанной реализации](symbols-0606.md#sym-605103)

<a id="sym-603381"></a>

## sqlite3_vsnprintf

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 3334 · prototype

```
SQLITE_API char * sqlite3_vsnprintf(int,char *,const char *,va_list)
```

[Разбор связанной реализации](symbols-0606.md#sym-605102)

<a id="sym-603382"></a>

## sqlite3_malloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 3411 · prototype

```
SQLITE_API void * sqlite3_malloc(int)
```

[Разбор связанной реализации](symbols-0606.md#sym-605043)

Комментарий исходника

```
* CAPI3REF: Memory Allocation Subsystem
*
* The SQLite core uses these three routines for all of its own
* internal memory allocation needs. "Core" in the previous sentence
* does not include operating-system specific [VFS] implementation.  The
* Windows VFS uses native malloc() and free() for some operations.
*
* ^The sqlite3_malloc() routine returns a pointer to a block
* of memory at least N bytes in length, where N is the parameter.
* ^If sqlite3_malloc() is unable to obtain sufficient free
* memory, it returns a NULL pointer.  ^If the parameter N to
* sqlite3_malloc() is zero or negative then sqlite3_malloc() returns
* a NULL pointer.
*
* ^The sqlite3_malloc64(N) routine works just like
* sqlite3_malloc(N) except that N is an unsigned 64-bit integer instead
* of a signed 32-bit integer.
*
* ^Calling sqlite3_free() with a pointer previously returned
* by sqlite3_malloc() or sqlite3_realloc() releases that memory so
* that it might be reused.  ^The sqlite3_free() routine is
* a no-op if is called with a NULL pointer.  Passing a NULL pointer
* to sqlite3_free() is harmless.  After being freed, memory
* should neither be read nor written.  Even reading previously freed
* memory might result in a segmentation fault or other severe error.
* Memory corruption, a segmentation fault, or other severe error
* might result if sqlite3_free() is called with a non-NULL pointer that
* was not obtained from sqlite3_malloc() or sqlite3_realloc().
*
* ^The sqlite3_realloc(X,N) interface attempts to resize a
* prior memory allocation X to be at least N bytes.
* ^If the X parameter to sqlite3_realloc(X,N)
* is a NULL pointer then its behavior is identical to calling
* sqlite3_malloc(N).
* ^If the N parameter to sqlite3_realloc(X,N) is zero or
* negative then the behavior is exactly the same as calling
* sqlite3_free(X).
* ^sqlite3_realloc(X,N) returns a pointer to a memory allocation
* of at least N bytes in size or NULL if insufficient memory is available.
* ^If M is the size of the prior allocation, then min(N,M) bytes
* of the prior allocation are copied into the beginning of buffer returned
* by sqlite3_realloc(X,N) and the prior allocation is freed.
* ^If sqlite3_realloc(X,N) returns NULL and N is positive, then the
* prior allocation is not freed.
*
* ^The sqlite3_realloc64(X,N) interfaces works the same as
* sqlite3_realloc(X,N) except that N is a 64-bit unsigned integer instead
* of a 32-bit signed integer.
*
* ^If X is a memory allocation previously obtained from sqlite3_malloc(),
* sqlite3_malloc64(), sqlite3_realloc(), or sqlite3_realloc64(), then
* sqlite3_msize(X) returns the size of that memory allocation in bytes.
* ^The value returned by sqlite3_msize(X) might be larger than the number
* of bytes requested when X was allocated.  ^If X is a NULL pointer then
* sqlite3_msize(X) returns zero.  If X points to something that is not
* the beginning of memory allocation, or if it points to a formerly
* valid memory allocation that has now been freed, then the behavior
* of sqlite3_msize(X) is undefined and possibly harmful.
*
* ^The memory returned by sqlite3_malloc(), sqlite3_realloc(),
* sqlite3_malloc64(), and sqlite3_realloc64()
* is always aligned to at least an 8 byte boundary, or to a
* 4 byte boundary if the [SQLITE_4_BYTE_ALIGNED_MALLOC] compile-time
* option is used.
*
* The pointer arguments to [sqlite3_free()] and [sqlite3_realloc()]
* must be either NULL or else pointers obtained from a prior
* invocation of [sqlite3_malloc()] or [sqlite3_realloc()] that have
* not yet been released.
*
* The application must not read or write any part of
* a block of memory after it has been released using
* [sqlite3_free()] or [sqlite3_realloc()].
```

<a id="sym-603383"></a>

## sqlite3_malloc64

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 3412 · prototype

```
SQLITE_API void * sqlite3_malloc64(sqlite3_uint64)
```

[Разбор связанной реализации](symbols-0606.md#sym-605044)

<a id="sym-603384"></a>

## sqlite3_realloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 3413 · prototype

```
SQLITE_API void * sqlite3_realloc(void *,int)
```

[Разбор связанной реализации](symbols-0606.md#sym-605056)

<a id="sym-603385"></a>

## sqlite3_realloc64

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 3414 · prototype

```
SQLITE_API void * sqlite3_realloc64(void *,sqlite3_uint64)
```

[Разбор связанной реализации](symbols-0606.md#sym-605057)

<a id="sym-603386"></a>

## sqlite3_free

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 3415 · prototype

```
SQLITE_API void sqlite3_free(void *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605050)

<a id="sym-603387"></a>

## sqlite3_msize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 3416 · prototype

```
SQLITE_API sqlite3_uint64 sqlite3_msize(void *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605049)

<a id="sym-603388"></a>

## sqlite3_memory_used

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 3441 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_memory_used(void)
```

[Разбор связанной реализации](symbols-0606.md#sym-605037)

Комментарий исходника

```
* CAPI3REF: Memory Allocator Statistics
*
* SQLite provides these two interfaces for reporting on the status
* of the [sqlite3_malloc()], [sqlite3_free()], and [sqlite3_realloc()]
* routines, which form the built-in memory allocation subsystem.
*
* ^The [sqlite3_memory_used()] routine returns the number of bytes
* of memory currently outstanding (malloced but not freed).
* ^The [sqlite3_memory_highwater()] routine returns the maximum
* value of [sqlite3_memory_used()] since the high-water mark
* was last reset.  ^The values returned by [sqlite3_memory_used()] and
* [sqlite3_memory_highwater()] include any overhead
* added by SQLite in its implementation of [sqlite3_malloc()],
* but not overhead added by the any underlying system library
* routines that [sqlite3_malloc()] may call.
*
* ^The memory high-water mark is reset to the current value of
* [sqlite3_memory_used()] if and only if the parameter to
* [sqlite3_memory_highwater()] is true.  ^The value returned
* by [sqlite3_memory_highwater(1)] is the high-water mark
* prior to the reset.
```

<a id="sym-603389"></a>

## sqlite3_memory_highwater

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 3442 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_memory_highwater(int resetFlag)
```

[Разбор связанной реализации](symbols-0606.md#sym-605038)

<a id="sym-603390"></a>

## sqlite3_randomness

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 3465 · prototype

```
SQLITE_API void sqlite3_randomness(int N,void * P)
```

[Разбор связанной реализации](symbols-0606.md#sym-605148)

Комментарий исходника

```
* CAPI3REF: Pseudo-Random Number Generator
*
* SQLite contains a high-quality pseudo-random number generator (PRNG) used to
* select random [ROWID | ROWIDs] when inserting new records into a table that
* already uses the largest possible [ROWID].  The PRNG is also used for
* the built-in random() and randomblob() SQL functions.  This interface allows
* applications to access the same PRNG for other purposes.
*
* ^A call to this routine stores N bytes of randomness into buffer P.
* ^The P parameter can be a NULL pointer.
*
* ^If this routine has not been previously called or if the previous
* call had N less than one or a NULL pointer for P, then the PRNG is
* seeded using randomness obtained from the xRandomness method of
* the default [sqlite3_vfs] object.
* ^If the previous call to this routine had an N of 1 or more and a
* non-NULL P then the pseudo-randomness is generated
* internally and without recourse to the [sqlite3_vfs] xRandomness
* method.
```

<a id="sym-603391"></a>

## sqlite3_set_authorizer

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 3556 · prototype

```
SQLITE_API int sqlite3_set_authorizer(sqlite3 *,int (* xAuth)(void *,int,const char *,const char *,const char *,const char *),void * pUserData)
```

[Разбор связанной реализации](symbols-0608.md#sym-607042)

Комментарий исходника

```
* CAPI3REF: Compile-Time Authorization Callbacks
* METHOD: sqlite3
* KEYWORDS: {authorizer callback}
*
* ^This routine registers an authorizer callback with a particular
* [database connection], supplied in the first argument.
* ^The authorizer callback is invoked as SQL statements are being compiled
* by [sqlite3_prepare()] or its variants [sqlite3_prepare_v2()],
* [sqlite3_prepare_v3()], [sqlite3_prepare16()], [sqlite3_prepare16_v2()],
* and [sqlite3_prepare16_v3()].  ^At various
* points during the compilation process, as logic is being created
* to perform various actions, the authorizer callback is invoked to
* see if those actions are allowed.  ^The authorizer callback should
* return [SQLITE_OK] to allow the action, [SQLITE_IGNORE] to disallow the
* specific action but allow the SQL statement to continue to be
* compiled, or [SQLITE_DENY] to cause the entire SQL statement to be
* rejected with an error.  ^If the authorizer callback returns
* any value other than [SQLITE_IGNORE], [SQLITE_OK], or [SQLITE_DENY]
* then the [sqlite3_prepare_v2()] or equivalent call that triggered
* the authorizer will fail with an error message.
*
* When the callback returns [SQLITE_OK], that means the operation
* requested is ok.  ^When the callback returns [SQLITE_DENY], the
* [sqlite3_prepare_v2()] or equivalent call that triggered the
* authorizer will fail with an error message explaining that
* access is denied.
*
* ^The first parameter to the authorizer callback is a copy of the third
* parameter to the sqlite3_set_authorizer() interface. ^The second parameter
* to the callback is an integer [SQLITE_COPY | action code] that specifies
* the particular action to be authorized. ^The third through sixth parameters
* to the callback are either NULL pointers or zero-terminated strings
* that contain additional details about the action to be authorized.
* Applications must always be prepared to encounter a NULL pointer in any
* of the third through the sixth parameters of the authorization callback.
*
* ^If the action code is [SQLITE_READ]
* and the callback returns [SQLITE_IGNORE] then the
* [prepared statement] statement is constructed to substitute
* a NULL value in place of the table column that would have
* been read if [SQLITE_OK] had been returned.  The [SQLITE_IGNORE]
* return can be used to deny an untrusted user access to individual
* columns of a table.
* ^When a table is referenced by a [SELECT] but no column values are
* extracted from that table (for example in a query like
* "SELECT count(*) FROM tab") then the [SQLITE_READ] authorizer callback
* is invoked once for that table with a column name that is an empty string.
* ^If the action code is [SQLITE_DELETE] and the callback returns
* [SQLITE_IGNORE] then the [DELETE] operation proceeds but the
* [truncate optimization] is disabled and all rows are deleted individually.
*
* An authorizer is used when [sqlite3_prepare | preparing]
* SQL statements from an untrusted source, to ensure that the SQL statements
* do not try to access data they are not allowed to see, or that they do not
* try to execute malicious statements that damage the database.  For
* example, an application may allow a user to enter arbitrary
* SQL queries for evaluation by a database.  But the application does
* not want the user to be able to make arbitrary changes to the
* database.  An authorizer could then be put in place while the
* user-entered SQL is being [sqlite3_prepare | prepared] that
* disallows everything except [SELECT] statements.
*
* Applications that need to process SQL from untrusted sources
* might also consider lowering resource limits using [sqlite3_limit()]
* and limiting database size using the [max_page_count] [PRAGMA]
* in addition to using an authorizer.
*
* ^(Only a single authorizer can be in place on a database connection
* at a time.  Each call to sqlite3_set_authorizer overrides the
* previous call.)^  ^Disable the authorizer by installing a NULL callback.
* The authorizer is disabled by default.
*
* The authorizer callback must not do anything that will modify
* the database connection that invoked the authorizer callback.
* Note that [sqlite3_prepare_v2()] and [sqlite3_step()] both modify their
* database connections for the meaning of "modify" in this paragraph.
*
* ^When [sqlite3_prepare_v2()] is used to prepare a statement, the
* statement might be re-prepared during [sqlite3_step()] due to a
* schema change.  Hence, the application should ensure that the
* correct authorizer callback remains in place during the [sqlite3_step()].
*
* ^Note that the authorizer callback is invoked only during
* [sqlite3_prepare()] or its variants.  Authorization is not
* performed during statement evaluation in [sqlite3_step()], unless
* as stated in the previous paragraph, sqlite3_step() invokes
* sqlite3_prepare_v2() to reprepare a statement after a schema change.
```

<a id="sym-603392"></a>

## sqlite3_trace

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 3664 · prototype

```
SQLITE_API SQLITE_DEPRECATED void * sqlite3_trace(sqlite3 *,void (* xTrace)(void *,const char *),void *)
```

Комментарий исходника

```
* CAPI3REF: Deprecated Tracing And Profiling Functions
* DEPRECATED
*
* These routines are deprecated. Use the [sqlite3_trace_v2()] interface
* instead of the routines described here.
*
* These routines register callback functions that can be used for
* tracing and profiling the execution of SQL statements.
*
* ^The callback function registered by sqlite3_trace() is invoked at
* various times when an SQL statement is being run by [sqlite3_step()].
* ^The sqlite3_trace() callback is invoked with a UTF-8 rendering of the
* SQL statement text as the statement first begins executing.
* ^(Additional sqlite3_trace() callbacks might occur
* as each triggered subprogram is entered.  The callbacks for triggers
* contain a UTF-8 SQL comment that identifies the trigger.)^
*
* The [SQLITE_TRACE_SIZE_LIMIT] compile-time option can be used to limit
* the length of [bound parameter] expansion in the output of sqlite3_trace().
*
* ^The callback function registered by sqlite3_profile() is invoked
* as each SQL statement finishes.  ^The profile callback contains
* the original statement text and an estimate of wall-clock time
* of how long that statement took to run.  ^The profile callback
* time is in units of nanoseconds, however the current implementation
* is only capable of millisecond resolution so the six least significant
* digits in the time are meaningless.  Future versions of SQLite
* might provide greater resolution on the profiler callback.  Invoking
* either [sqlite3_trace()] or [sqlite3_trace_v2()] will cancel the
* profile callback.
```

<a id="sym-603393"></a>

## sqlite3_profile

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 3666 · prototype

```
SQLITE_API SQLITE_DEPRECATED void * sqlite3_profile(sqlite3 *,void (* xProfile)(void *,const char *,sqlite3_uint64),void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-603394"></a>

## sqlite3_trace_v2

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 3757 · prototype

```
SQLITE_API int sqlite3_trace_v2(sqlite3 *,unsigned uMask,int (* xCallback)(unsigned,void *,void *,void *),void * pCtx)
```

Комментарий исходника

```
* CAPI3REF: SQL Trace Hook
* METHOD: sqlite3
*
* ^The sqlite3_trace_v2(D,M,X,P) interface registers a trace callback
* function X against [database connection] D, using property mask M
* and context pointer P.  ^If the X callback is
* NULL or if the M mask is zero, then tracing is disabled.  The
* M argument should be the bitwise OR-ed combination of
* zero or more [SQLITE_TRACE] constants.
*
* ^Each call to either sqlite3_trace(D,X,P) or sqlite3_trace_v2(D,M,X,P)
* overrides (cancels) all prior calls to sqlite3_trace(D,X,P) or
* sqlite3_trace_v2(D,M,X,P) for the [database connection] D.  Each
* database connection may have at most one trace callback.
*
* ^The X callback is invoked whenever any of the events identified by
* mask M occur.  ^The integer return value from the callback is currently
* ignored, though this may change in future releases.  Callback
* implementations should return zero to ensure future compatibility.
*
* ^A trace callback is invoked with four arguments: callback(T,C,P,X).
* ^The T argument is one of the [SQLITE_TRACE]
* constants to indicate why the callback was invoked.
* ^The C argument is a copy of the context pointer.
* The P and X arguments are pointers whose meanings depend on T.
*
* The sqlite3_trace_v2() interface is intended to replace the legacy
* interfaces [sqlite3_trace()] and [sqlite3_profile()], both of which
* are deprecated.
```

<a id="sym-603395"></a>

## sqlite3_progress_handler

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 3803 · prototype

```
SQLITE_API void sqlite3_progress_handler(sqlite3 *,int,int (*)(void *),void *)
```

Комментарий исходника

```
* CAPI3REF: Query Progress Callbacks
* METHOD: sqlite3
*
* ^The sqlite3_progress_handler(D,N,X,P) interface causes the callback
* function X to be invoked periodically during long running calls to
* [sqlite3_step()] and [sqlite3_prepare()] and similar for
* database connection D.  An example use for this
* interface is to keep a GUI updated during a large query.
*
* ^The parameter P is passed through as the only parameter to the
* callback function X.  ^The parameter N is the approximate number of
* [virtual machine instructions] that are evaluated between successive
* invocations of the callback X.  ^If N is less than one then the progress
* handler is disabled.
*
* ^Only a single progress handler may be defined at one time per
* [database connection]; setting a new progress handler cancels the
* old one.  ^Setting parameter X to NULL disables the progress handler.
* ^The progress handler is also disabled by setting N to a value less
* than 1.
*
* ^If the progress callback returns non-zero, the operation is
* interrupted.  This feature can be used to implement a
* "Cancel" button on a GUI progress dialog box.
*
* The progress handler callback must not do anything that will modify
* the database connection that invoked the progress handler.
* Note that [sqlite3_prepare_v2()] and [sqlite3_step()] both modify their
* database connections for the meaning of "modify" in this paragraph.
*
* The progress handler callback would originally only be invoked from the
* bytecode engine.  It still might be invoked during [sqlite3_prepare()]
* and similar because those routines might force a reparse of the schema
* which involves running the bytecode engine.  However, beginning with
* SQLite version 3.41.0, the progress handler callback might also be
* invoked directly from [sqlite3_prepare()] while analyzing and generating
* code for complex queries.
```

<a id="sym-603396"></a>

## sqlite3_open

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 4083 · prototype

```
SQLITE_API int sqlite3_open(const char * filename,sqlite3 ** ppDb)
```

[Разбор связанной реализации](symbols-0608.md#sym-607964)

Комментарий исходника

```
**
** [[OPEN_NOFOLLOW]] ^(<dt>[SQLITE_OPEN_NOFOLLOW]</dt>
** <dd>The database filename is not allowed to contain a symbolic link</dd>
** </dl>)^
**
** If the 3rd parameter to sqlite3_open_v2() is not one of the
** required combinations shown above optionally combined with other
** [SQLITE_OPEN_READONLY | SQLITE_OPEN_* bits]
** then the behavior is undefined.  Historic versions of SQLite
** have silently ignored surplus bits in the flags parameter to
** sqlite3_open_v2(), however that behavior might not be carried through
** into future versions of SQLite and so applications should not rely
** upon it.  Note in particular that the SQLITE_OPEN_EXCLUSIVE flag is a no-op
** for sqlite3_open_v2().  The SQLITE_OPEN_EXCLUSIVE does *not* cause
** the open to fail if the database already exists.  The SQLITE_OPEN_EXCLUSIVE
** flag is intended for use by the [sqlite3_vfs|VFS interface] only, and not
** by sqlite3_open_v2().
**
** ^The fourth parameter to sqlite3_open_v2() is the name of the
** [sqlite3_vfs] object that defines the operating system interface that
** the new database connection should use.  ^If the fourth parameter is
** a NULL pointer then the default [sqlite3_vfs] object is used.
**
** ^If the filename is ":memory:", then a private, temporary in-memory database
** is created for the connection.  ^This in-memory database will vanish when
** the database connection is closed.  Future versions of SQLite might
** make use of additional special filenames that begin with the ":" character.
** It is recommended that when a database filename actually does begin with
** a ":" character you should prefix the filename with a pathname such as
** "./" to avoid ambiguity.
**
** ^If the filename is an empty string, then a private, temporary
** on-disk database will be created.  ^This private database will be
** automatically deleted as soon as the database connection is closed.
**
** [[URI filenames in sqlite3_open()]] <h3>URI Filenames</h3>
**
** ^If [URI filename] interpretation is enabled, and the filename argument
** begins with "file:", then the filename is interpreted as a URI. ^URI
** filename interpretation is enabled if the [SQLITE_OPEN_URI] flag is
** set in the third argument to sqlite3_open_v2(), or if it has
** been enabled globally using the [SQLITE_CONFIG_URI] option with the
** [sqlite3_config()] method or by the [SQLITE_USE_URI] compile-time option.
** URI filename interpretation is turned off
** by default, but future releases of SQLite might enable URI filename
** interpretation by default.  See "[URI filenames]" for additional
** information.
**
** URI filenames are parsed according to RFC 3986. ^If the URI contains an
** authority, then it must be either an empty string or the string
** "localhost". ^If the authority is not an empty string or "localhost", an
** error is returned to the caller. ^The fragment component of a URI, if
** present, is ignored.
**
** ^SQLite uses the path component of the URI as the name of the disk file
** which contains the database. ^If the path begins with a '/' character,
** then it is interpreted as an absolute path. ^If the path does not begin
** with a '/' (meaning that the authority section is omitted from the URI)
** then the path is interpreted as a relative path.
** ^(On windows, the first component of an absolute path
** is a drive specification (e.g. "C:").)^
**
** [[core URI query parameters]]
** The query component of a URI may contain parameters that are interpreted
** either by SQLite itself, or by a [VFS | custom VFS implementation].
** SQLite and its built-in [VFSes] interpret the
** following query parameters:
**
** <ul>
**   <li> <b>vfs</b>: ^The "vfs" parameter may be used to specify the name of
**     a VFS object that provides the operating system interface that should
**     be used to access the database file on disk. ^If this option is set to
**     an empty string the default VFS object is used. ^Specifying an unknown
**     VFS is an error. ^If sqlite3_open_v2() is used and the vfs option is
**     present, then the VFS specified by the option takes precedence over
**     the value passed as the fourth parameter to sqlite3_open_v2().
**
**   <li> <b>mode</b>: ^(The mode parameter may be set to either "ro", "rw",
**     "rwc", or "memory". Attempting to set it to any other value is
**     an error)^.
**     ^If "ro" is specified, then the database is opened for read-only
**     access, just as if the [SQLITE_OPEN_READONLY] flag had been set in the
**     third argument to sqlite3_open_v2(). ^If the mode option is set to
**     "rw", then the database is opened for read-write (but not create)
**     access, as if SQLITE_OPEN_READWRITE (but not SQLITE_OPEN_CREATE) had
**     been set. ^Value "rwc" is equivalent to setting both
**     SQLITE_OPEN_READWRITE and SQLITE_OPEN_CREATE.  ^If the mode option is
**     set to "memory" then a pure [in-memory database] that never reads
**     or writes from disk is used. ^It is an error to specify a value for
**     the mode parameter that is less restrictive than that specified by
**     the flags passed in the third parameter to sqlite3_open_v2().
**
**   <li> <b>cache</b>: ^The cache parameter may be set to either "shared" or
**     "private". ^Setting it to "shared" is equivalent to setting the
**     SQLITE_OPEN_SHAREDCACHE bit in the flags argument passed to
**     sqlite3_open_v2(). ^Setting the cache parameter to "private" is
**     equivalent to setting the SQLITE_OPEN_PRIVATECACHE bit.
**     ^If sqlite3_open_v2() is used and the "cache" parameter is present in
**     a URI filename, its value overrides any behavior requested by setting
**     SQLITE_OPEN_PRIVATECACHE or SQLITE_OPEN_SHAREDCACHE flag.
**
**  <li> <b>psow</b>: ^The psow parameter indicates whether or not the
**     [powersafe overwrite] property does or does not apply to the
**     storage media on which the database file resides.
**
**  <li> <b>nolock</b>: ^The nolock parameter is a boolean query parameter
**     which if set disables file locking in rollback journal modes.  This
**     is useful for accessing a database on a filesystem that does not
**     support locking.  Caution:  Database corruption might result if two
**     or more processes write to the same database and any one of those
**     processes uses nolock=1.
**
**  <li> <b>immutable</b>: ^The immutable parameter is a boolean query
**     parameter that indicates that the database file is stored on
**     read-only media.  ^When immutable is set, SQLite assumes that the
**     database file cannot be changed, even by a process with higher
**     privilege, and so the database is opened read-only and all locking
**     and change detection is disabled.  Caution: Setting the immutable
**     property on a database file that does in fact change can result
**     in incorrect query results and/or [SQLITE_CORRUPT] errors.
**     See also: [SQLITE_IOCAP_IMMUTABLE].
**
** </ul>
**
** ^Specifying an unknown parameter in the query component of a URI is not an
** error.  Future versions of SQLite might understand additional query
** parameters.  See "[query parameters with special meaning to SQLite]" for
** additional information.
**
** [[URI filename examples]] <h3>URI filename examples</h3>
**
** <table border="1" align=center cellpadding=5>
** <tr><th> URI filenames <th> Results
** <tr><td> file:data.db <td>
**          Open the file "data.db" in the current directory.
** <tr><td> file:/home/fred/data.db<br>
**          file:///home/fred/data.db <br>
**          file://localhost/home/fred/data.db <br> <td>
**          Open the database file "/home/fred/data.db".
** <tr><td> file://darkstar/home/fred/data.db <td>
**          An error. "darkstar" is not a recognized authority.
** <tr><td style="white-space:nowrap">
**          file:///C:/Documents%20and%20Settings/fred/Desktop/data.db
**     <td> Windows only: Open the file "data.db" on fred's desktop on drive
**          C:. Note that the %20 escaping in this example is not strictly
**          necessary - space characters can be used literally
**          in URI filenames.
** <tr><td> file:data.db?mode=ro&cache=private <td>
**          Open file "data.db" in the current directory for read-only access.
**          Regardless of whether or not shared-cache mode is enabled by
**          default, use a private cache.
** <tr><td> file:/home/fred/data.db?vfs=unix-dotfile <td>
**          Open file "/home/fred/data.db". Use the special VFS "unix-dotfile"
**          that uses dot-files in place of posix advisory locking.
** <tr><td> file:data.db?mode=readonly <td>
**          An error. "readonly" is not a valid option for the "mode" parameter.
**          Use "ro" instead:  "file:data.db?mode=ro".
** </table>
**
** ^URI hexadecimal escape sequences (%HH) are supported within the path and
** query components of a URI. A hexadecimal escape sequence consists of a
** percent sign - "%" - followed by exactly two hexadecimal digits
** specifying an octet value. ^Before the path or query components of a
** URI filename are interpreted, they are encoded using UTF-8 and all
** hexadecimal escape sequences replaced by a single byte containing the
** corresponding octet. If this process generates an invalid UTF-8 encoding,
** the results are undefined.
**
** <b>Note to Windows users:</b>  The encoding used for the filename argument
** of sqlite3_open() and sqlite3_open_v2() must be UTF-8, not whatever
** codepage is currently defined.  Filenames containing international
** characters must be converted to UTF-8 prior to passing them into
** sqlite3_open() or sqlite3_open_v2().
**
** <b>Note to Windows Runtime users:</b>  The temporary directory must be set
** prior to calling sqlite3_open() or sqlite3_open_v2().  Otherwise, various
** features that require the use of temporary files may fail.
**
** See also: [sqlite3_temp_directory]
*/
```

<a id="sym-603397"></a>

## sqlite3_open16

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 4087 · prototype

```
SQLITE_API int sqlite3_open16(const void * filename,sqlite3 ** ppDb)
```

[Разбор связанной реализации](symbols-0608.md#sym-607966)

<a id="sym-603398"></a>

## sqlite3_open_v2

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 4091 · prototype

```
SQLITE_API int sqlite3_open_v2(const char * filename,sqlite3 ** ppDb,int flags,const char * zVfs)
```

[Разбор связанной реализации](symbols-0608.md#sym-607965)

<a id="sym-603399"></a>

## sqlite3_uri_parameter

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 4164 · prototype

```
SQLITE_API const char * sqlite3_uri_parameter(sqlite3_filename z,const char * zParam)
```

Комментарий исходника

```
* CAPI3REF: Obtain Values For URI Parameters
*
* These are utility routines, useful to [VFS|custom VFS implementations],
* that check if a database file was a URI that contained a specific query
* parameter, and if so obtains the value of that query parameter.
*
* The first parameter to these interfaces (hereafter referred to
* as F) must be one of:
* <ul>
* <li> A database filename pointer created by the SQLite core and
* passed into the xOpen() method of a VFS implementation, or
* <li> A filename obtained from [sqlite3_db_filename()], or
* <li> A new filename constructed using [sqlite3_create_filename()].
* </ul>
* If the F parameter is not one of the above, then the behavior is
* undefined and probably undesirable.  Older versions of SQLite were
* more tolerant of invalid F parameters than newer versions.
*
* If F is a suitable filename (as described in the previous paragraph)
* and if P is the name of the query parameter, then
* sqlite3_uri_parameter(F,P) returns the value of the P
* parameter if it exists or a NULL pointer if P does not appear as a
* query parameter on F.  If P is a query parameter of F and it
* has no explicit value, then sqlite3_uri_parameter(F,P) returns
* a pointer to an empty string.
*
* The sqlite3_uri_boolean(F,P,B) routine assumes that P is a boolean
* parameter and returns true (1) or false (0) according to the value
* of P.  The sqlite3_uri_boolean(F,P,B) routine returns true (1) if the
* value of query parameter P is one of "yes", "true", or "on" in any
* case or if the value begins with a non-zero number.  The
* sqlite3_uri_boolean(F,P,B) routines returns false (0) if the value of
* query parameter P is one of "no", "false", or "off" in any case or
* if the value begins with a numeric zero.  If P is not a query
* parameter on F or if the value of P does not match any of the
* above, then sqlite3_uri_boolean(F,P,B) returns (B!=0).
*
* The sqlite3_uri_int64(F,P,D) routine converts the value of P into a
* 64-bit signed integer and returns that integer, or D if P does not
* exist.  If the value of P is something other than an integer, then
* zero is returned.
*
* The sqlite3_uri_key(F,N) returns a pointer to the name (not
* the value) of the N-th query parameter for filename F, or a NULL
* pointer if N is less than zero or greater than the number of query
* parameters minus 1.  The N value is zero-based so N should be 0 to obtain
* the name of the first query parameter, 1 for the second parameter, and
* so forth.
*
* If F is a NULL pointer, then sqlite3_uri_parameter(F,P) returns NULL and
* sqlite3_uri_boolean(F,P,B) returns B.  If F is not a NULL pointer and
* is not a database file pathname pointer that the SQLite core passed
* into the xOpen VFS method, then the behavior of this routine is undefined
* and probably undesirable.
*
* Beginning with SQLite [version 3.31.0] ([dateof:3.31.0]) the input F
* parameter can also be the name of a rollback journal file or WAL file
* in addition to the main database file.  Prior to version 3.31.0, these
* routines would only work if F was the name of the main database file.
* When the F parameter is the name of the rollback journal or WAL file,
* it has access to all the same query parameters as were found on the
* main database file.
*
* See the [URI filename] documentation for additional information.
```

<a id="sym-603400"></a>

## sqlite3_uri_boolean

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 4165 · prototype

```
SQLITE_API int sqlite3_uri_boolean(sqlite3_filename z,const char * zParam,int bDefault)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 222663](symbols-0609.md#sym-608848)

<a id="sym-603401"></a>

## sqlite3_uri_int64

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 4166 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_uri_int64(sqlite3_filename,const char *,sqlite3_int64)
```

Реализация для этой записи пока не установлена.

<a id="sym-603402"></a>

## sqlite3_uri_key

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 4167 · prototype

```
SQLITE_API const char * sqlite3_uri_key(sqlite3_filename z,int N)
```

Реализация для этой записи пока не установлена.

<a id="sym-603403"></a>

## sqlite3_filename_database

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 4196 · prototype

```
SQLITE_API const char * sqlite3_filename_database(sqlite3_filename)
```

Комментарий исходника

```
* CAPI3REF:  Translate filenames
*
* These routines are available to [VFS|custom VFS implementations] for
* translating filenames between the main database file, the journal file,
* and the WAL file.
*
* If F is the name of an sqlite database file, journal file, or WAL file
* passed by the SQLite core into the VFS, then sqlite3_filename_database(F)
* returns the name of the corresponding database file.
*
* If F is the name of an sqlite database file, journal file, or WAL file
* passed by the SQLite core into the VFS, or if F is a database filename
* obtained from [sqlite3_db_filename()], then sqlite3_filename_journal(F)
* returns the name of the corresponding rollback journal file.
*
* If F is the name of an sqlite database file, journal file, or WAL file
* that was passed by the SQLite core into the VFS, or if F is a database
* filename obtained from [sqlite3_db_filename()], then
* sqlite3_filename_wal(F) returns the name of the corresponding
* WAL file.
*
* In all of the above, if F is not the name of a database, journal or WAL
* filename passed into the VFS from the SQLite core and F is not the
* return value from [sqlite3_db_filename()], then the result is
* undefined and is likely a memory access violation.
```

<a id="sym-603404"></a>

## sqlite3_filename_journal

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 4197 · prototype

```
SQLITE_API const char * sqlite3_filename_journal(sqlite3_filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-603405"></a>

## sqlite3_filename_wal

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 4198 · prototype

```
SQLITE_API const char * sqlite3_filename_wal(sqlite3_filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-603406"></a>

## sqlite3_database_file_object

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 4217 · prototype

```
SQLITE_API sqlite3_file * sqlite3_database_file_object(const char *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605850)

Комментарий исходника

```
* CAPI3REF:  Database File Corresponding To A Journal
*
* ^If X is the name of a rollback or WAL-mode journal file that is
* passed into the xOpen method of [sqlite3_vfs], then
* sqlite3_database_file_object(X) returns a pointer to the [sqlite3_file]
* object that represents the main database file.
*
* This routine is intended for use in custom [VFS] implementations
* only.  It is not a general-purpose interface.
* The argument sqlite3_file_object(X) must be a filename pointer that
* has been passed into [sqlite3_vfs].xOpen method where the
* flags parameter to xOpen contains one of the bits
* [SQLITE_OPEN_MAIN_JOURNAL] or [SQLITE_OPEN_WAL].  Any other use
* of this routine results in undefined and probably undesirable
* behavior.
```

<a id="sym-603407"></a>

## sqlite3_create_filename

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 4264 · prototype

```
SQLITE_API sqlite3_filename sqlite3_create_filename(const char * zDatabase,const char * zJournal,const char * zWal,int nParam,const char ** azParam)
```

Комментарий исходника

```
* CAPI3REF: Create and Destroy VFS Filenames
*
* These interfaces are provided for use by [VFS shim] implementations and
* are not useful outside of that context.
*
* The sqlite3_create_filename(D,J,W,N,P) allocates memory to hold a version of
* database filename D with corresponding journal file J and WAL file W and
* with N URI parameters key/values pairs in the array P.  The result from
* sqlite3_create_filename(D,J,W,N,P) is a pointer to a database filename that
* is safe to pass to routines like:
* <ul>
* <li> [sqlite3_uri_parameter()],
* <li> [sqlite3_uri_boolean()],
* <li> [sqlite3_uri_int64()],
* <li> [sqlite3_uri_key()],
* <li> [sqlite3_filename_database()],
* <li> [sqlite3_filename_journal()], or
* <li> [sqlite3_filename_wal()].
* </ul>
* If a memory allocation error occurs, sqlite3_create_filename() might
* return a NULL pointer.  The memory obtained from sqlite3_create_filename(X)
* must be released by a corresponding call to sqlite3_free_filename(Y).
*
* The P parameter in sqlite3_create_filename(D,J,W,N,P) should be an array
* of 2*N pointers to strings.  Each pair of pointers in this array corresponds
* to a key and value for a query parameter.  The P parameter may be a NULL
* pointer if N is zero.  None of the 2*N pointers in the P array may be
* NULL pointers and key pointers should not be empty strings.
* None of the D, J, or W parameters to sqlite3_create_filename(D,J,W,N,P) may
* be NULL pointers, though they can be empty strings.
*
* The sqlite3_free_filename(Y) routine releases a memory allocation
* previously obtained from sqlite3_create_filename().  Invoking
* sqlite3_free_filename(Y) where Y is a NULL pointer is a harmless no-op.
*
* If the Y parameter to sqlite3_free_filename(Y) is anything other
* than a NULL pointer or a pointer previously acquired from
* sqlite3_create_filename(), then bad things such as heap
* corruption or segfaults may occur. The value Y should not be
* used again after sqlite3_free_filename(Y) has been called.  This means
* that if the [sqlite3_vfs.xOpen()] method of a VFS has been called using Y,
* then the corresponding [sqlite3_module.xClose() method should also be
* invoked prior to calling sqlite3_free_filename(Y).
```

<a id="sym-603408"></a>

## sqlite3_free_filename

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 4271 · prototype

```
SQLITE_API void sqlite3_free_filename(sqlite3_filename)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 121272](symbols-0608.md#sym-607030) · [строка 131970](symbols-0608.md#sym-607284)

<a id="sym-603409"></a>

## sqlite3_errcode

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 4336 · prototype

```
SQLITE_API int sqlite3_errcode(sqlite3 * db)
```

[Разбор связанной реализации](symbols-0608.md#sym-607955)

Комментарий исходника

```
* CAPI3REF: Error Codes And Messages
* METHOD: sqlite3
*
* ^If the most recent sqlite3_* API call associated with
* [database connection] D failed, then the sqlite3_errcode(D) interface
* returns the numeric [result code] or [extended result code] for that
* API call.
* ^The sqlite3_extended_errcode()
* interface is the same except that it always returns the
* [extended result code] even when extended result codes are
* disabled.
*
* The values returned by sqlite3_errcode() and/or
* sqlite3_extended_errcode() might change with each API call.
* Except, there are some interfaces that are guaranteed to never
* change the value of the error code.  The error-code preserving
* interfaces include the following:
*
* <ul>
* <li> sqlite3_errcode()
* <li> sqlite3_extended_errcode()
* <li> sqlite3_errmsg()
* <li> sqlite3_errmsg16()
* <li> sqlite3_error_offset()
* </ul>
*
* ^The sqlite3_errmsg() and sqlite3_errmsg16() return English-language
* text that describes the error, as either UTF-8 or UTF-16 respectively,
* or NULL if no error message is available.
* (See how SQLite handles [invalid UTF] for exceptions to this rule.)
* ^(Memory to hold the error message string is managed internally.
* The application does not need to worry about freeing the result.
* However, the error string might be overwritten or deallocated by
* subsequent calls to other SQLite interface functions.)^
*
* ^The sqlite3_errstr(E) interface returns the English-language text
* that describes the [result code] E, as UTF-8, or NULL if E is not an
* result code for which a text error message is available.
* ^(Memory to hold the error message string is managed internally
* and must not be freed by the application)^.
*
* ^If the most recent error references a specific token in the input
* SQL, the sqlite3_error_offset() interface returns the byte offset
* of the start of that token.  ^The byte offset returned by
* sqlite3_error_offset() assumes that the input SQL is UTF8.
* ^If the most recent error does not reference a specific token in the input
* SQL, then the sqlite3_error_offset() function returns -1.
*
* When the serialized [threading mode] is in use, it might be the
* case that a second error occurs on a separate thread in between
* the time of the first error and the call to these interfaces.
* When that happens, the second error will be reported since these
* interfaces always report the most recent result.  To avoid
* this, each thread can obtain exclusive use of the [database connection] D
* by invoking [sqlite3_mutex_enter]([sqlite3_db_mutex](D)) before beginning
* to use D and invoking [sqlite3_mutex_leave]([sqlite3_db_mutex](D)) after
* all calls to the interfaces listed here are completed.
*
* If an interface fails with SQLITE_MISUSE, that means the interface
* was invoked incorrectly by the application.  In that case, the
* error code and message may or may not be set.
```

<a id="sym-603410"></a>

## sqlite3_extended_errcode

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 4337 · prototype

```
SQLITE_API int sqlite3_extended_errcode(sqlite3 * db)
```

[Разбор связанной реализации](symbols-0608.md#sym-607956)

<a id="sym-603411"></a>

## sqlite3_errmsg

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 4338 · prototype

```
SQLITE_API const char * sqlite3_errmsg(sqlite3 *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607952)

<a id="sym-603412"></a>

## sqlite3_errmsg16

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 4339 · prototype

```
SQLITE_API const void * sqlite3_errmsg16(sqlite3 *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607954)

<a id="sym-603413"></a>

## sqlite3_errstr

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 4340 · prototype

```
SQLITE_API const char * sqlite3_errstr(int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607958)

<a id="sym-603414"></a>

## sqlite3_error_offset

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 4341 · prototype

```
SQLITE_API int sqlite3_error_offset(sqlite3 * db)
```

[Разбор связанной реализации](symbols-0608.md#sym-607953)

<a id="sym-603415"></a>

## sqlite3_limit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 4409 · prototype

```
SQLITE_API int sqlite3_limit(sqlite3 *,int id,int newVal)
```

[Разбор связанной реализации](symbols-0608.md#sym-607960)

Комментарий исходника

```
* CAPI3REF: Run-time Limits
* METHOD: sqlite3
*
* ^(This interface allows the size of various constructs to be limited
* on a connection by connection basis.  The first parameter is the
* [database connection] whose limit is to be set or queried.  The
* second parameter is one of the [limit categories] that define a
* class of constructs to be size limited.  The third parameter is the
* new limit for that construct.)^
*
* ^If the new limit is a negative number, the limit is unchanged.
* ^(For each limit category SQLITE_LIMIT_<i>NAME</i> there is a
* [limits | hard upper bound]
* set at compile-time by a C preprocessor macro called
* [limits | SQLITE_MAX_<i>NAME</i>].
* (The "_LIMIT_" in the name is changed to "_MAX_".))^
* ^Attempts to increase a limit above its hard upper bound are
* silently truncated to the hard upper bound.
*
* ^Regardless of whether or not the limit was changed, the
* [sqlite3_limit()] interface returns the prior value of the limit.
* ^Hence, to find the current value of a limit without changing it,
* simply invoke this interface with the third parameter set to -1.
*
* Run-time limits are intended for use in applications that manage
* both their own internal database and also databases that are controlled
* by untrusted external sources.  An example application might be a
* web browser that has its own databases for storing history and
* separate databases controlled by JavaScript applications downloaded
* off the Internet.  The internal databases can be given the
* large, default limits.  Databases managed by external sources can
* be given much smaller limits designed to prevent a denial of service
* attack.  Developers might also want to use the [sqlite3_set_authorizer()]
* interface to further control untrusted SQL.  The size of the database
* created by an untrusted script can be contained using the
* [max_page_count] [PRAGMA].
*
* New run-time limit categories may be added in future releases.
```

<a id="sym-603416"></a>

## sqlite3_prepare

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 4623 · prototype

```
SQLITE_API int sqlite3_prepare(sqlite3 * db,const char * zSql,int nByte,sqlite3_stmt ** ppStmt,const char ** pzTail)
```

[Разбор связанной реализации](symbols-0608.md#sym-607387)

Комментарий исходника

```
* CAPI3REF: Compiling An SQL Statement
* KEYWORDS: {SQL statement compiler}
* METHOD: sqlite3
* CONSTRUCTOR: sqlite3_stmt
*
* To execute an SQL statement, it must first be compiled into a byte-code
* program using one of these routines.  Or, in other words, these routines
* are constructors for the [prepared statement] object.
*
* The preferred routine to use is [sqlite3_prepare_v2()].  The
* [sqlite3_prepare()] interface is legacy and should be avoided.
* [sqlite3_prepare_v3()] has an extra "prepFlags" option that is used
* for special purposes.
*
* The use of the UTF-8 interfaces is preferred, as SQLite currently
* does all parsing using UTF-8.  The UTF-16 interfaces are provided
* as a convenience.  The UTF-16 interfaces work by converting the
* input text into UTF-8, then invoking the corresponding UTF-8 interface.
*
* The first argument, "db", is a [database connection] obtained from a
* prior successful call to [sqlite3_open()], [sqlite3_open_v2()] or
* [sqlite3_open16()].  The database connection must not have been closed.
*
* The second argument, "zSql", is the statement to be compiled, encoded
* as either UTF-8 or UTF-16.  The sqlite3_prepare(), sqlite3_prepare_v2(),
* and sqlite3_prepare_v3()
* interfaces use UTF-8, and sqlite3_prepare16(), sqlite3_prepare16_v2(),
* and sqlite3_prepare16_v3() use UTF-16.
*
* ^If the nByte argument is negative, then zSql is read up to the
* first zero terminator. ^If nByte is positive, then it is the maximum
* number of bytes read from zSql.  When nByte is positive, zSql is read
* up to the first zero terminator or until the nByte bytes have been read,
* whichever comes first.  ^If nByte is zero, then no prepared
* statement is generated.
* If the caller knows that the supplied string is nul-terminated, then
* there is a small performance advantage to passing an nByte parameter that
* is the number of bytes in the input string <i>including</i>
* the nul-terminator.
* Note that nByte measure the length of the input in bytes, not
* characters, even for the UTF-16 interfaces.
*
* ^If pzTail is not NULL then *pzTail is made to point to the first byte
* past the end of the first SQL statement in zSql.  These routines only
* compile the first statement in zSql, so *pzTail is left pointing to
* what remains uncompiled.
*
* ^*ppStmt is left pointing to a compiled [prepared statement] that can be
* executed using [sqlite3_step()].  ^If there is an error, *ppStmt is set
* to NULL.  ^If the input text contains no SQL (if the input is an empty
* string or a comment) then *ppStmt is set to NULL.
* The calling procedure is responsible for deleting the compiled
* SQL statement using [sqlite3_finalize()] after it has finished with it.
* ppStmt may not be NULL.
*
* ^On success, the sqlite3_prepare() family of routines return [SQLITE_OK];
* otherwise an [error code] is returned.
*
* The sqlite3_prepare_v2(), sqlite3_prepare_v3(), sqlite3_prepare16_v2(),
* and sqlite3_prepare16_v3() interfaces are recommended for all new programs.
* The older interfaces (sqlite3_prepare() and sqlite3_prepare16())
* are retained for backwards compatibility, but their use is discouraged.
* ^In the "vX" interfaces, the prepared statement
* that is returned (the [sqlite3_stmt] object) contains a copy of the
* original SQL text. This causes the [sqlite3_step()] interface to
* behave differently in three ways:
*
* <ol>
* <li>
* ^If the database schema changes, instead of returning [SQLITE_SCHEMA] as it
* always used to do, [sqlite3_step()] will automatically recompile the SQL
* statement and try to run it again. As many as [SQLITE_MAX_SCHEMA_RETRY]
* retries will occur before sqlite3_step() gives up and returns an error.
* </li>
*
* <li>
* ^When an error occurs, [sqlite3_step()] will return one of the detailed
* [error codes] or [extended error codes].  ^The legacy behavior was that
* [sqlite3_step()] would only return a generic [SQLITE_ERROR] result code
* and the application would have to make a second call to [sqlite3_reset()]
* in order to find the underlying cause of the problem. With the "v2" prepare
* interfaces, the underlying reason for the error is returned immediately.
* </li>
*
* <li>
* ^If the specific value bound to a [parameter | host parameter] in the
* WHERE clause might influence the choice of query plan for a statement,
* then the statement will be automatically recompiled, as if there had been
* a schema change, on the first [sqlite3_step()] call following any change
* to the [sqlite3_bind_text | bindings] of that [parameter].
* ^The specific value of a WHERE-clause [parameter] might influence the
* choice of query plan if the parameter is the left-hand side of a [LIKE]
* or [GLOB] operator or if the parameter is compared to an indexed column
* and the [SQLITE_ENABLE_STAT4] compile-time option is enabled.
* </li>
* </ol>
*
* <p>^sqlite3_prepare_v3() differs from sqlite3_prepare_v2() only in having
* the extra prepFlags parameter, which is a bit array consisting of zero or
* more of the [SQLITE_PREPARE_PERSISTENT|SQLITE_PREPARE_*] flags.  ^The
* sqlite3_prepare_v2() interface works exactly the same as
* sqlite3_prepare_v3() with a zero prepFlags parameter.
```

<a id="sym-603417"></a>

## sqlite3_prepare_v2

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 4630 · prototype

```
SQLITE_API int sqlite3_prepare_v2(sqlite3 * db,const char * zSql,int nByte,sqlite3_stmt ** ppStmt,const char ** pzTail)
```

[Разбор связанной реализации](symbols-0608.md#sym-607388)

<a id="sym-603418"></a>

## sqlite3_prepare_v3

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 4637 · prototype

```
SQLITE_API int sqlite3_prepare_v3(sqlite3 * db,const char * zSql,int nByte,unsigned int prepFlags,sqlite3_stmt ** ppStmt,const char ** pzTail)
```

[Разбор связанной реализации](symbols-0608.md#sym-607389)

<a id="sym-603419"></a>

## sqlite3_prepare16

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 4645 · prototype

```
SQLITE_API int sqlite3_prepare16(sqlite3 * db,const void * zSql,int nByte,sqlite3_stmt ** ppStmt,const void ** pzTail)
```

[Разбор связанной реализации](symbols-0608.md#sym-607391)

<a id="sym-603420"></a>

## sqlite3_prepare16_v2

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 4652 · prototype

```
SQLITE_API int sqlite3_prepare16_v2(sqlite3 * db,const void * zSql,int nByte,sqlite3_stmt ** ppStmt,const void ** pzTail)
```

[Разбор связанной реализации](symbols-0608.md#sym-607392)

<a id="sym-603421"></a>

## sqlite3_prepare16_v3

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 4659 · prototype

```
SQLITE_API int sqlite3_prepare16_v3(sqlite3 * db,const void * zSql,int nByte,unsigned int prepFlags,sqlite3_stmt ** ppStmt,const void ** pzTail)
```

[Разбор связанной реализации](symbols-0608.md#sym-607393)

<a id="sym-603422"></a>

## sqlite3_sql

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 4709 · prototype

```
SQLITE_API const char * sqlite3_sql(sqlite3_stmt * pStmt)
```

[Разбор связанной реализации](symbols-0607.md#sym-606606)

Комментарий исходника

```
* CAPI3REF: Retrieving Statement SQL
* METHOD: sqlite3_stmt
*
* ^The sqlite3_sql(P) interface returns a pointer to a copy of the UTF-8
* SQL text used to create [prepared statement] P if P was
* created by [sqlite3_prepare_v2()], [sqlite3_prepare_v3()],
* [sqlite3_prepare16_v2()], or [sqlite3_prepare16_v3()].
* ^The sqlite3_expanded_sql(P) interface returns a pointer to a UTF-8
* string containing the SQL text of prepared statement P with
* [bound parameters] expanded.
* ^The sqlite3_normalized_sql(P) interface returns a pointer to a UTF-8
* string containing the normalized SQL text of prepared statement P.  The
* semantics used to normalize a SQL statement are unspecified and subject
* to change.  At a minimum, literal values will be replaced with suitable
* placeholders.
*
* ^(For example, if a prepared statement is created using the SQL
* text "SELECT $abc,:xyz" and if parameter $abc is bound to integer 2345
* and parameter :xyz is unbound, then sqlite3_sql() will return
* the original string, "SELECT $abc,:xyz" but sqlite3_expanded_sql()
* will return "SELECT 2345,NULL".)^
*
* ^The sqlite3_expanded_sql() interface returns NULL if insufficient memory
* is available to hold the result, or if the result would exceed the
* the maximum string length determined by the [SQLITE_LIMIT_LENGTH].
*
* ^The [SQLITE_TRACE_SIZE_LIMIT] compile-time option limits the size of
* bound parameter expansions.  ^The [SQLITE_OMIT_TRACE] compile-time
* option causes sqlite3_expanded_sql() to always return NULL.
*
* ^The strings returned by sqlite3_sql(P) and sqlite3_normalized_sql(P)
* are managed by SQLite and are automatically freed when the prepared
* statement is finalized.
* ^The string returned by sqlite3_expanded_sql(P), on the other hand,
* is obtained from [sqlite3_malloc()] and must be freed by the application
* by passing it to [sqlite3_free()].
*
* ^The sqlite3_normalized_sql() interface is only available if
* the [SQLITE_ENABLE_NORMALIZE] compile-time option is defined.
```

<a id="sym-603423"></a>

## sqlite3_expanded_sql

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 4710 · prototype

```
SQLITE_API char * sqlite3_expanded_sql(sqlite3_stmt * pStmt)
```

[Разбор связанной реализации](symbols-0607.md#sym-606607)

<a id="sym-603424"></a>

## sqlite3_normalized_sql

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 4712 · prototype

```
SQLITE_API const char * sqlite3_normalized_sql(sqlite3_stmt * pStmt)
```

[Разбор связанной реализации](symbols-0607.md#sym-606608)

<a id="sym-603425"></a>

## sqlite3_stmt_readonly

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 4762 · prototype

```
SQLITE_API int sqlite3_stmt_readonly(sqlite3_stmt * pStmt)
```

[Разбор связанной реализации](symbols-0607.md#sym-606600)

Комментарий исходника

```
* CAPI3REF: Determine If An SQL Statement Writes The Database
* METHOD: sqlite3_stmt
*
* ^The sqlite3_stmt_readonly(X) interface returns true (non-zero) if
* and only if the [prepared statement] X makes no direct changes to
* the content of the database file.
*
* Note that [application-defined SQL functions] or
* [virtual tables] might change the database indirectly as a side effect.
* ^(For example, if an application defines a function "eval()" that
* calls [sqlite3_exec()], then the following SQL statement would
* change the database file through side-effects:
*
* <blockquote><pre>
*    SELECT eval('DELETE FROM t1') FROM t2;
* </pre></blockquote>
*
* But because the [SELECT] statement does not change the database file
* directly, sqlite3_stmt_readonly() would still return true.)^
*
* ^Transaction control statements such as [BEGIN], [COMMIT], [ROLLBACK],
* [SAVEPOINT], and [RELEASE] cause sqlite3_stmt_readonly() to return true,
* since the statements themselves do not actually modify the database but
* rather they control the timing of when other statements modify the
* database.  ^The [ATTACH] and [DETACH] statements also cause
* sqlite3_stmt_readonly() to return true since, while those statements
* change the configuration of a database connection, they do not make
* changes to the content of the database files on disk.
* ^The sqlite3_stmt_readonly() interface returns true for [BEGIN] since
* [BEGIN] merely sets internal flags, but the [BEGIN|BEGIN IMMEDIATE] and
* [BEGIN|BEGIN EXCLUSIVE] commands do touch the database and so
* sqlite3_stmt_readonly() returns false for those commands.
*
* ^This routine returns false if there is any possibility that the
* statement might change the database file.  ^A false return does
* not guarantee that the statement will change the database file.
* ^For example, an UPDATE statement might have a WHERE clause that
* makes it a no-op, but the sqlite3_stmt_readonly() result would still
* be false.  ^Similarly, a CREATE TABLE IF NOT EXISTS statement is a
* read-only no-op if the table already exists, but
* sqlite3_stmt_readonly() still returns false for such a statement.
*
* ^If prepared statement X is an [EXPLAIN] or [EXPLAIN QUERY PLAN]
* statement, then sqlite3_stmt_readonly(X) returns the same value as
* if the EXPLAIN or EXPLAIN QUERY PLAN prefix were omitted.
```

<a id="sym-603426"></a>

## sqlite3_stmt_isexplain

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 4774 · prototype

```
SQLITE_API int sqlite3_stmt_isexplain(sqlite3_stmt * pStmt)
```

[Разбор связанной реализации](symbols-0607.md#sym-606601)

Комментарий исходника

```
* CAPI3REF: Query The EXPLAIN Setting For A Prepared Statement
* METHOD: sqlite3_stmt
*
* ^The sqlite3_stmt_isexplain(S) interface returns 1 if the
* prepared statement S is an EXPLAIN statement, or 2 if the
* statement S is an EXPLAIN QUERY PLAN.
* ^The sqlite3_stmt_isexplain(S) interface returns 0 if S is
* an ordinary statement or a NULL pointer.
```

<a id="sym-603427"></a>

## sqlite3_stmt_explain

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 4809 · prototype

```
SQLITE_API int sqlite3_stmt_explain(sqlite3_stmt * pStmt,int eMode)
```

[Разбор связанной реализации](symbols-0607.md#sym-606602)

Комментарий исходника

```
* CAPI3REF: Change The EXPLAIN Setting For A Prepared Statement
* METHOD: sqlite3_stmt
*
* The sqlite3_stmt_explain(S,E) interface changes the EXPLAIN
* setting for [prepared statement] S.  If E is zero, then S becomes
* a normal prepared statement.  If E is 1, then S behaves as if
* its SQL text began with "[EXPLAIN]".  If E is 2, then S behaves as if
* its SQL text began with "[EXPLAIN QUERY PLAN]".
*
* Calling sqlite3_stmt_explain(S,E) might cause S to be reprepared.
* SQLite tries to avoid a reprepare, but a reprepare might be necessary
* on the first transition into EXPLAIN or EXPLAIN QUERY PLAN mode.
*
* Because of the potential need to reprepare, a call to
* sqlite3_stmt_explain(S,E) will fail with SQLITE_ERROR if S cannot be
* reprepared because it was created using [sqlite3_prepare()] instead of
* the newer [sqlite3_prepare_v2()] or [sqlite3_prepare_v3()] interfaces and
* hence has no saved SQL text with which to reprepare.
*
* Changing the explain setting for a prepared statement does not change
* the original SQL text for the statement.  Hence, if the SQL text originally
* began with EXPLAIN or EXPLAIN QUERY PLAN, but sqlite3_stmt_explain(S,0)
* is called to convert the statement into an ordinary statement, the EXPLAIN
* or EXPLAIN QUERY PLAN keywords will still appear in the sqlite3_sql(S)
* output, even though the statement now acts like a normal SQL statement.
*
* This routine returns SQLITE_OK if the explain mode is successfully
* changed, or an error code if the explain mode could not be changed.
* The explain mode cannot be changed while a statement is active.
* Hence, it is good practice to call [sqlite3_reset(S)]
* immediately prior to calling sqlite3_stmt_explain(S,E).
```

<a id="sym-603428"></a>

## sqlite3_stmt_busy

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 4830 · prototype

```
SQLITE_API int sqlite3_stmt_busy(sqlite3_stmt *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606603)

Комментарий исходника

```
* CAPI3REF: Determine If A Prepared Statement Has Been Reset
* METHOD: sqlite3_stmt
*
* ^The sqlite3_stmt_busy(S) interface returns true (non-zero) if the
* [prepared statement] S has been stepped at least once using
* [sqlite3_step(S)] but has neither run to completion (returned
* [SQLITE_DONE] from [sqlite3_step(S)]) nor
* been reset using [sqlite3_reset(S)].  ^The sqlite3_stmt_busy(S)
* interface returns false if S is a NULL pointer.  If S is not a
* NULL pointer and is not a pointer to a valid [prepared statement]
* object, then the behavior is undefined and probably undesirable.
*
* This interface can be used in combination [sqlite3_next_stmt()]
* to locate all prepared statements associated with a database
* connection that are in need of being reset.  This can be used,
* for example, in diagnostic routines to search for prepared
* statements that are holding a transaction open.
```

<a id="sym-603429"></a>

## sqlite3_bind_blob

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5030 · prototype

```
SQLITE_API int sqlite3_bind_blob(sqlite3_stmt *,int,const void *,int n,void (*)(void *))
```

Комментарий исходника

```
* CAPI3REF: Binding Values To Prepared Statements
* KEYWORDS: {host parameter} {host parameters} {host parameter name}
* KEYWORDS: {SQL parameter} {SQL parameters} {parameter binding}
* METHOD: sqlite3_stmt
*
* ^(In the SQL statement text input to [sqlite3_prepare_v2()] and its variants,
* literals may be replaced by a [parameter] that matches one of following
* templates:
*
* <ul>
* <li>  ?
* <li>  ?NNN
* <li>  :VVV
* <li>  @VVV
* <li>  $VVV
* </ul>
*
* In the templates above, NNN represents an integer literal,
* and VVV represents an alphanumeric identifier.)^  ^The values of these
* parameters (also called "host parameter names" or "SQL parameters")
* can be set using the sqlite3_bind_*() routines defined here.
*
* ^The first argument to the sqlite3_bind_*() routines is always
* a pointer to the [sqlite3_stmt] object returned from
* [sqlite3_prepare_v2()] or its variants.
*
* ^The second argument is the index of the SQL parameter to be set.
* ^The leftmost SQL parameter has an index of 1.  ^When the same named
* SQL parameter is used more than once, second and subsequent
* occurrences have the same index as the first occurrence.
* ^The index for named parameters can be looked up using the
* [sqlite3_bind_parameter_index()] API if desired.  ^The index
* for "?NNN" parameters is the value of NNN.
* ^The NNN value must be between 1 and the [sqlite3_limit()]
* parameter [SQLITE_LIMIT_VARIABLE_NUMBER] (default value: 32766).
*
* ^The third argument is the value to bind to the parameter.
* ^If the third parameter to sqlite3_bind_text() or sqlite3_bind_text16()
* or sqlite3_bind_blob() is a NULL pointer then the fourth parameter
* is ignored and the end result is the same as sqlite3_bind_null().
* ^If the third parameter to sqlite3_bind_text() is not NULL, then
* it should be a pointer to well-formed UTF8 text.
* ^If the third parameter to sqlite3_bind_text16() is not NULL, then
* it should be a pointer to well-formed UTF16 text.
* ^If the third parameter to sqlite3_bind_text64() is not NULL, then
* it should be a pointer to a well-formed unicode string that is
* either UTF8 if the sixth parameter is SQLITE_UTF8, or UTF16
* otherwise.
*
* [[byte-order determination rules]] ^The byte-order of
* UTF16 input text is determined by the byte-order mark (BOM, U+FEFF)
* found in first character, which is removed, or in the absence of a BOM
* the byte order is the native byte order of the host
* machine for sqlite3_bind_text16() or the byte order specified in
* the 6th parameter for sqlite3_bind_text64().)^
* ^If UTF16 input text contains invalid unicode
* characters, then SQLite might change those invalid characters
* into the unicode replacement character: U+FFFD.
*
* ^(In those routines that have a fourth argument, its value is the
* number of bytes in the parameter.  To be clear: the value is the
* number of <u>bytes</u> in the value, not the number of characters.)^
* ^If the fourth parameter to sqlite3_bind_text() or sqlite3_bind_text16()
* is negative, then the length of the string is
* the number of bytes up to the first zero terminator.
* If the fourth parameter to sqlite3_bind_blob() is negative, then
* the behavior is undefined.
* If a non-negative fourth parameter is provided to sqlite3_bind_text()
* or sqlite3_bind_text16() or sqlite3_bind_text64() then
* that parameter must be the byte offset
* where the NUL terminator would occur assuming the string were NUL
* terminated.  If any NUL characters occurs at byte offsets less than
* the value of the fourth parameter then the resulting string value will
* contain embedded NULs.  The result of expressions involving strings
* with embedded NULs is undefined.
*
* ^The fifth argument to the BLOB and string binding interfaces controls
* or indicates the lifetime of the object referenced by the third parameter.
* These three options exist:
* ^ (1) A destructor to dispose of the BLOB or string after SQLite has finished
* with it may be passed. ^It is called to dispose of the BLOB or string even
* if the call to the bind API fails, except the destructor is not called if
* the third parameter is a NULL pointer or the fourth parameter is negative.
* ^ (2) The special constant, [SQLITE_STATIC], may be passed to indicate that
* the application remains responsible for disposing of the object. ^In this
* case, the object and the provided pointer to it must remain valid until
* either the prepared statement is finalized or the same SQL parameter is
* bound to something else, whichever occurs sooner.
* ^ (3) The constant, [SQLITE_TRANSIENT], may be passed to indicate that the
* object is to be copied prior to the return from sqlite3_bind_*(). ^The
* object and pointer to it must remain valid until then. ^SQLite will then
* manage the lifetime of its private copy.
*
* ^The sixth argument to sqlite3_bind_text64() must be one of
* [SQLITE_UTF8], [SQLITE_UTF16], [SQLITE_UTF16BE], or [SQLITE_UTF16LE]
* to specify the encoding of the text in the third parameter.  If
* the sixth argument to sqlite3_bind_text64() is not one of the
* allowed values shown above, or if the text encoding is different
* from the encoding specified by the sixth parameter, then the behavior
* is undefined.
*
* ^The sqlite3_bind_zeroblob() routine binds a BLOB of length N that
* is filled with zeroes.  ^A zeroblob uses a fixed amount of memory
* (just an integer to hold its size) while it is being processed.
* Zeroblobs are intended to serve as placeholders for BLOBs whose
* content is later written using
* [sqlite3_blob_open | incremental BLOB I/O] routines.
* ^A negative value for the zeroblob results in a zero-length BLOB.
*
* ^The sqlite3_bind_pointer(S,I,P,T,D) routine causes the I-th parameter in
* [prepared statement] S to have an SQL value of NULL, but to also be
* associated with the pointer P of type T.  ^D is either a NULL pointer or
* a pointer to a destructor function for P. ^SQLite will invoke the
* destructor D with a single argument of P when it is finished using
* P.  The T parameter should be a static string, preferably a string
* literal. The sqlite3_bind_pointer() routine is part of the
* [pointer passing interface] added for SQLite 3.20.0.
*
* ^If any of the sqlite3_bind_*() routines are called with a NULL pointer
* for the [prepared statement] or with a prepared statement for which
* [sqlite3_step()] has been called more recently than [sqlite3_reset()],
* then the call will return [SQLITE_MISUSE].  If any sqlite3_bind_()
* routine is passed a [prepared statement] that has been finalized, the
* result is undefined and probably harmful.
*
* ^Bindings are not cleared by the [sqlite3_reset()] routine.
* ^Unbound parameters are interpreted as NULL.
*
* ^The sqlite3_bind_* routines return [SQLITE_OK] on success or an
* [error code] if anything goes wrong.
* ^[SQLITE_TOOBIG] might be returned if the size of a string or BLOB
* exceeds limits imposed by [sqlite3_limit]([SQLITE_LIMIT_LENGTH]) or
* [SQLITE_MAX_LENGTH].
* ^[SQLITE_RANGE] is returned if the parameter
* index is out of range.  ^[SQLITE_NOMEM] is returned if malloc() fails.
*
* See also: [sqlite3_bind_parameter_count()],
* [sqlite3_bind_parameter_name()], and [sqlite3_bind_parameter_index()].
```

<a id="sym-603430"></a>

## sqlite3_bind_blob64

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5031 · prototype

```
SQLITE_API int sqlite3_bind_blob64(sqlite3_stmt *,int,const void *,sqlite3_uint64,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-603431"></a>

## sqlite3_bind_double

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5033 · prototype

```
SQLITE_API int sqlite3_bind_double(sqlite3_stmt *,int,double)
```

[Разбор связанной реализации](symbols-0607.md#sym-606582)

<a id="sym-603432"></a>

## sqlite3_bind_int

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5034 · prototype

```
SQLITE_API int sqlite3_bind_int(sqlite3_stmt *,int,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606583)

<a id="sym-603433"></a>

## sqlite3_bind_int64

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5035 · prototype

```
SQLITE_API int sqlite3_bind_int64(sqlite3_stmt *,int,sqlite3_int64)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 92279](symbols-0607.md#sym-606583) · [строка 189322](symbols-0609.md#sym-608131) · [строка 198237](symbols-0609.md#sym-608324) · [строка 198410](symbols-0609.md#sym-608330)

<a id="sym-603434"></a>

## sqlite3_bind_null

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5036 · prototype

```
SQLITE_API int sqlite3_bind_null(sqlite3_stmt *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606585)

<a id="sym-603435"></a>

## sqlite3_bind_text

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5037 · prototype

```
SQLITE_API int sqlite3_bind_text(sqlite3_stmt *,int,const char *,int,void (*)(void *))
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 196940](symbols-0609.md#sym-608295) · [строка 196964](symbols-0609.md#sym-608296) · [строка 199784](symbols-0609.md#sym-608365) · [строка 256186](symbols-0610.md#sym-609827)

<a id="sym-603436"></a>

## sqlite3_bind_text16

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5038 · prototype

```
SQLITE_API int sqlite3_bind_text16(sqlite3_stmt *,int,const void *,int,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-603437"></a>

## sqlite3_bind_text64

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5039 · prototype

```
SQLITE_API int sqlite3_bind_text64(sqlite3_stmt *,int,const char *,sqlite3_uint64,void (*)(void *),unsigned char encoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-603438"></a>

## sqlite3_bind_value

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5041 · prototype

```
SQLITE_API int sqlite3_bind_value(sqlite3_stmt *,int,const sqlite3_value *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606590)

<a id="sym-603439"></a>

## sqlite3_bind_pointer

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5042 · prototype

```
SQLITE_API int sqlite3_bind_pointer(sqlite3_stmt *,int,void *,const char *,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-603440"></a>

## sqlite3_bind_zeroblob

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5043 · prototype

```
SQLITE_API int sqlite3_bind_zeroblob(sqlite3_stmt *,int,int n)
```

[Разбор связанной реализации](symbols-0607.md#sym-606591)

<a id="sym-603441"></a>

## sqlite3_bind_zeroblob64

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5044 · prototype

```
SQLITE_API int sqlite3_bind_zeroblob64(sqlite3_stmt *,int,sqlite3_uint64)
```

[Разбор связанной реализации](symbols-0607.md#sym-606592)

<a id="sym-603442"></a>

## sqlite3_bind_parameter_count

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5065 · prototype

```
SQLITE_API int sqlite3_bind_parameter_count(sqlite3_stmt *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606593)

Комментарий исходника

```
* CAPI3REF: Number Of SQL Parameters
* METHOD: sqlite3_stmt
*
* ^This routine can be used to find the number of [SQL parameters]
* in a [prepared statement].  SQL parameters are tokens of the
* form "?", "?NNN", ":AAA", "$AAA", or "@AAA" that serve as
* placeholders for values that are [sqlite3_bind_blob | bound]
* to the parameters at a later time.
*
* ^(This routine actually returns the index of the largest (rightmost)
* parameter. For all forms except ?NNN, this will correspond to the
* number of unique parameters.  If parameters of the ?NNN form are used,
* there may be gaps in the list.)^
*
* See also: [sqlite3_bind_blob|sqlite3_bind()],
* [sqlite3_bind_parameter_name()], and
* [sqlite3_bind_parameter_index()].
```

<a id="sym-603443"></a>

## sqlite3_bind_parameter_name

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5093 · prototype

```
SQLITE_API const char * sqlite3_bind_parameter_name(sqlite3_stmt *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606594)

Комментарий исходника

```
* CAPI3REF: Name Of A Host Parameter
* METHOD: sqlite3_stmt
*
* ^The sqlite3_bind_parameter_name(P,N) interface returns
* the name of the N-th [SQL parameter] in the [prepared statement] P.
* ^(SQL parameters of the form "?NNN" or ":AAA" or "@AAA" or "$AAA"
* have a name which is the string "?NNN" or ":AAA" or "@AAA" or "$AAA"
* respectively.
* In other words, the initial ":" or "$" or "@" or "?"
* is included as part of the name.)^
* ^Parameters of the form "?" without a following integer have no name
* and are referred to as "nameless" or "anonymous parameters".
*
* ^The first host parameter has an index of 1, not 0.
*
* ^If the value N is out of range or if the N-th parameter is
* nameless, then NULL is returned.  ^The returned string is
* always in UTF-8 encoding even if the named parameter was
* originally specified as UTF-16 in [sqlite3_prepare16()],
* [sqlite3_prepare16_v2()], or [sqlite3_prepare16_v3()].
*
* See also: [sqlite3_bind_blob|sqlite3_bind()],
* [sqlite3_bind_parameter_count()], and
* [sqlite3_bind_parameter_index()].
```

<a id="sym-603444"></a>

## sqlite3_bind_parameter_index

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5111 · prototype

```
SQLITE_API int sqlite3_bind_parameter_index(sqlite3_stmt *,const char * zName)
```

[Разбор связанной реализации](symbols-0607.md#sym-606596)

Комментарий исходника

```
* CAPI3REF: Index Of A Parameter With A Given Name
* METHOD: sqlite3_stmt
*
* ^Return the index of an SQL parameter given its name.  ^The
* index value returned is suitable for use as the second
* parameter to [sqlite3_bind_blob|sqlite3_bind()].  ^A zero
* is returned if no matching parameter is found.  ^The parameter
* name must be given in UTF-8 even if the original statement
* was prepared from UTF-16 text using [sqlite3_prepare16_v2()] or
* [sqlite3_prepare16_v3()].
*
* See also: [sqlite3_bind_blob|sqlite3_bind()],
* [sqlite3_bind_parameter_count()], and
* [sqlite3_bind_parameter_name()].
```

<a id="sym-603445"></a>

## sqlite3_clear_bindings

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5121 · prototype

```
SQLITE_API int sqlite3_clear_bindings(sqlite3_stmt *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606493)

Комментарий исходника

```
* CAPI3REF: Reset All Bindings On A Prepared Statement
* METHOD: sqlite3_stmt
*
* ^Contrary to the intuition of many, [sqlite3_reset()] does not reset
* the [sqlite3_bind_blob | bindings] on a [prepared statement].
* ^Use this routine to reset all host parameters to NULL.
```

<a id="sym-603446"></a>

## sqlite3_column_count

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5137 · prototype

```
SQLITE_API int sqlite3_column_count(sqlite3_stmt * pStmt)
```

[Разбор связанной реализации](symbols-0607.md#sym-606552)

Комментарий исходника

```
* CAPI3REF: Number Of Columns In A Result Set
* METHOD: sqlite3_stmt
*
* ^Return the number of columns in the result set returned by the
* [prepared statement]. ^If this routine returns 0, that means the
* [prepared statement] returns no data (for example an [UPDATE]).
* ^However, just because this routine returns a positive number does not
* mean that one or more rows of data will be returned.  ^A SELECT statement
* will always have a positive sqlite3_column_count() but depending on the
* WHERE clause constraints and the table content, it might return no rows.
*
* See also: [sqlite3_data_count()]
```

<a id="sym-603447"></a>

## sqlite3_column_name

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5166 · prototype

```
SQLITE_API const char * sqlite3_column_name(sqlite3_stmt *,int N)
```

[Разбор связанной реализации](symbols-0607.md#sym-606568)

Комментарий исходника

```
* CAPI3REF: Column Names In A Result Set
* METHOD: sqlite3_stmt
*
* ^These routines return the name assigned to a particular column
* in the result set of a [SELECT] statement.  ^The sqlite3_column_name()
* interface returns a pointer to a zero-terminated UTF-8 string
* and sqlite3_column_name16() returns a pointer to a zero-terminated
* UTF-16 string.  ^The first parameter is the [prepared statement]
* that implements the [SELECT] statement. ^The second parameter is the
* column number.  ^The leftmost column is number 0.
*
* ^The returned string pointer is valid until either the [prepared statement]
* is destroyed by [sqlite3_finalize()] or until the statement is automatically
* reprepared by the first call to [sqlite3_step()] for a particular run
* or until the next call to
* sqlite3_column_name() or sqlite3_column_name16() on the same column.
*
* ^If sqlite3_malloc() fails during the processing of either routine
* (for example during a conversion from UTF-8 to UTF-16) then a
* NULL pointer is returned.
*
* ^The name of a result column is the value of the "AS" clause for
* that column, if there is an AS clause.  If there is no AS clause
* then the name of the column is unspecified and may change from
* one release of SQLite to the next.
```

<a id="sym-603448"></a>

## sqlite3_column_name16

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5167 · prototype

```
SQLITE_API const void * sqlite3_column_name16(sqlite3_stmt *,int N)
```

[Разбор связанной реализации](symbols-0607.md#sym-606569)

<a id="sym-603449"></a>

## sqlite3_column_database_name

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5211 · prototype

```
SQLITE_API const char * sqlite3_column_database_name(sqlite3_stmt *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606572)

Комментарий исходника

```
* CAPI3REF: Source Of Data In A Query Result
* METHOD: sqlite3_stmt
*
* ^These routines provide a means to determine the database, table, and
* table column that is the origin of a particular result column in
* [SELECT] statement.
* ^The name of the database or table or column can be returned as
* either a UTF-8 or UTF-16 string.  ^The _database_ routines return
* the database name, the _table_ routines return the table name, and
* the origin_ routines return the column name.
* ^The returned string is valid until the [prepared statement] is destroyed
* using [sqlite3_finalize()] or until the statement is automatically
* reprepared by the first call to [sqlite3_step()] for a particular run
* or until the same information is requested
* again in a different encoding.
*
* ^The names returned are the original un-aliased names of the
* database, table, and column.
*
* ^The first argument to these interfaces is a [prepared statement].
* ^These functions return information about the Nth result column returned by
* the statement, where N is the second function argument.
* ^The left-most column is column 0 for these routines.
*
* ^If the Nth column returned by the statement is an expression or
* subquery and is not a column value, then all of these functions return
* NULL.  ^These routines might also return NULL if a memory allocation error
* occurs.  ^Otherwise, they return the name of the attached database, table,
* or column that query result column was extracted from.
*
* ^As with all other SQLite APIs, those whose names end with "16" return
* UTF-16 encoded strings and the other functions return UTF-8.
*
* ^These APIs are only available if the library was compiled with the
* [SQLITE_ENABLE_COLUMN_METADATA] C-preprocessor symbol.
*
* If two or more threads call one or more
* [sqlite3_column_database_name | column metadata interfaces]
* for the same [prepared statement] and result column
* at the same time then the results are undefined.
```

<a id="sym-603450"></a>

## sqlite3_column_database_name16

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5212 · prototype

```
SQLITE_API const void * sqlite3_column_database_name16(sqlite3_stmt *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606573)

<a id="sym-603451"></a>

## sqlite3_column_table_name

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5213 · prototype

```
SQLITE_API const char * sqlite3_column_table_name(sqlite3_stmt *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606574)

<a id="sym-603452"></a>

## sqlite3_column_table_name16

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5214 · prototype

```
SQLITE_API const void * sqlite3_column_table_name16(sqlite3_stmt *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606575)

<a id="sym-603453"></a>

## sqlite3_column_origin_name

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5215 · prototype

```
SQLITE_API const char * sqlite3_column_origin_name(sqlite3_stmt *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606576)

<a id="sym-603454"></a>

## sqlite3_column_origin_name16

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5216 · prototype

```
SQLITE_API const void * sqlite3_column_origin_name16(sqlite3_stmt *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606577)

<a id="sym-603455"></a>

## sqlite3_column_decltype

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5248 · prototype

```
SQLITE_API const char * sqlite3_column_decltype(sqlite3_stmt *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606570)

Комментарий исходника

```
* CAPI3REF: Declared Datatype Of A Query Result
* METHOD: sqlite3_stmt
*
* ^(The first parameter is a [prepared statement].
* If this statement is a [SELECT] statement and the Nth column of the
* returned result set of that [SELECT] is a table column (not an
* expression or subquery) then the declared type of the table
* column is returned.)^  ^If the Nth column of the result set is an
* expression or subquery, then a NULL pointer is returned.
* ^The returned string is always UTF-8 encoded.
*
* ^(For example, given the database schema:
*
* CREATE TABLE t1(c1 VARIANT);
*
* and the following statement to be compiled:
*
* SELECT c1 + 1, c1 FROM t1;
*
* this routine would return the string "VARIANT" for the second result
* column (i==1), and a NULL pointer for the first result column (i==0).)^
*
* ^SQLite uses dynamic run-time typing.  ^So just because a column
* is declared to contain a particular type does not mean that the
* data stored in that column is of the declared type.  SQLite is
* strongly typed, but the typing is dynamic not static.  ^Type
* is associated with individual values, not with the containers
* used to hold those values.
```

<a id="sym-603456"></a>

## sqlite3_column_decltype16

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5249 · prototype

```
SQLITE_API const void * sqlite3_column_decltype16(sqlite3_stmt *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606571)

<a id="sym-603457"></a>

## sqlite3_step

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5333 · prototype

```
SQLITE_API int sqlite3_step(sqlite3_stmt *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606538)

Комментарий исходника

```
* CAPI3REF: Evaluate An SQL Statement
* METHOD: sqlite3_stmt
*
* After a [prepared statement] has been prepared using any of
* [sqlite3_prepare_v2()], [sqlite3_prepare_v3()], [sqlite3_prepare16_v2()],
* or [sqlite3_prepare16_v3()] or one of the legacy
* interfaces [sqlite3_prepare()] or [sqlite3_prepare16()], this function
* must be called one or more times to evaluate the statement.
*
* The details of the behavior of the sqlite3_step() interface depend
* on whether the statement was prepared using the newer "vX" interfaces
* [sqlite3_prepare_v3()], [sqlite3_prepare_v2()], [sqlite3_prepare16_v3()],
* [sqlite3_prepare16_v2()] or the older legacy
* interfaces [sqlite3_prepare()] and [sqlite3_prepare16()].  The use of the
* new "vX" interface is recommended for new applications but the legacy
* interface will continue to be supported.
*
* ^In the legacy interface, the return value will be either [SQLITE_BUSY],
* [SQLITE_DONE], [SQLITE_ROW], [SQLITE_ERROR], or [SQLITE_MISUSE].
* ^With the "v2" interface, any of the other [result codes] or
* [extended result codes] might be returned as well.
*
* ^[SQLITE_BUSY] means that the database engine was unable to acquire the
* database locks it needs to do its job.  ^If the statement is a [COMMIT]
* or occurs outside of an explicit transaction, then you can retry the
* statement.  If the statement is not a [COMMIT] and occurs within an
* explicit transaction then you should rollback the transaction before
* continuing.
*
* ^[SQLITE_DONE] means that the statement has finished executing
* successfully.  sqlite3_step() should not be called again on this virtual
* machine without first calling [sqlite3_reset()] to reset the virtual
* machine back to its initial state.
*
* ^If the SQL statement being executed returns any data, then [SQLITE_ROW]
* is returned each time a new row of data is ready for processing by the
* caller. The values may be accessed using the [column access functions].
* sqlite3_step() is called again to retrieve the next row of data.
*
* ^[SQLITE_ERROR] means that a run-time error (such as a constraint
* violation) has occurred.  sqlite3_step() should not be called again on
* the VM. More information may be found by calling [sqlite3_errmsg()].
* ^With the legacy interface, a more specific error code (for example,
* [SQLITE_INTERRUPT], [SQLITE_SCHEMA], [SQLITE_CORRUPT], and so forth)
* can be obtained by calling [sqlite3_reset()] on the
* [prepared statement].  ^In the "v2" interface,
* the more specific error code is returned directly by sqlite3_step().
*
* [SQLITE_MISUSE] means that the this routine was called inappropriately.
* Perhaps it was called on a [prepared statement] that has
* already been [sqlite3_finalize | finalized] or on one that had
* previously returned [SQLITE_ERROR] or [SQLITE_DONE].  Or it could
* be the case that the same database connection is being used by two or
* more threads at the same moment in time.
*
* For all versions of SQLite up to and including 3.6.23.1, a call to
* [sqlite3_reset()] was required after sqlite3_step() returned anything
* other than [SQLITE_ROW] before any subsequent invocation of
* sqlite3_step().  Failure to reset the prepared statement using
* [sqlite3_reset()] would result in an [SQLITE_MISUSE] return from
* sqlite3_step().  But after [version 3.6.23.1] ([dateof:3.6.23.1],
* sqlite3_step() began
* calling [sqlite3_reset()] automatically in this circumstance rather
* than returning [SQLITE_MISUSE].  This is not considered a compatibility
* break because any application that ever receives an SQLITE_MISUSE error
* is broken by definition.  The [SQLITE_OMIT_AUTORESET] compile-time option
* can be used to restore the legacy behavior.
*
* <b>Goofy Interface Alert:</b> In the legacy interface, the sqlite3_step()
* API always returns a generic error code, [SQLITE_ERROR], following any
* error other than [SQLITE_BUSY] and [SQLITE_MISUSE].  You must call
* [sqlite3_reset()] or [sqlite3_finalize()] in order to find one of the
* specific [error codes] that better describes the error.
* We admit that this is a goofy design.  The problem has been fixed
* with the "v2" interface.  If you prepare all of your SQL statements
* using [sqlite3_prepare_v3()] or [sqlite3_prepare_v2()]
* or [sqlite3_prepare16_v2()] or [sqlite3_prepare16_v3()] instead
* of the legacy [sqlite3_prepare()] and [sqlite3_prepare16()] interfaces,
* then the more specific [error codes] are returned directly
* by sqlite3_step().  The use of the "vX" interfaces is recommended.
```

<a id="sym-603458"></a>

## sqlite3_data_count

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5354 · prototype

```
SQLITE_API int sqlite3_data_count(sqlite3_stmt * pStmt)
```

[Разбор связанной реализации](symbols-0607.md#sym-606553)

Комментарий исходника

```
* CAPI3REF: Number of columns in a result set
* METHOD: sqlite3_stmt
*
* ^The sqlite3_data_count(P) interface returns the number of columns in the
* current row of the result set of [prepared statement] P.
* ^If prepared statement P does not have results ready to return
* (via calls to the [sqlite3_column_int | sqlite3_column()] family of
* interfaces) then sqlite3_data_count(P) returns 0.
* ^The sqlite3_data_count(P) routine also returns 0 if P is a NULL pointer.
* ^The sqlite3_data_count(P) routine returns 0 if the previous call to
* [sqlite3_step](P) returned [SQLITE_DONE].  ^The sqlite3_data_count(P)
* will return non-zero if previous call to [sqlite3_step](P) returned
* [SQLITE_ROW], except in the case of the [PRAGMA incremental_vacuum]
* where it always returns zero since each step of that multi-step
* pragma returns 0 columns of data.
*
* See also: [sqlite3_column_count()]
```

<a id="sym-603459"></a>

## sqlite3_column_blob

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5601 · prototype

```
SQLITE_API const void * sqlite3_column_blob(sqlite3_stmt *,int iCol)
```

[Разбор связанной реализации](symbols-0607.md#sym-606557)

Комментарий исходника

```
** ^The number of columns in the result can be determined using
** [sqlite3_column_count()].
**
** If the SQL statement does not currently point to a valid row, or if the
** column index is out of range, the result is undefined.
** These routines may only be called when the most recent call to
** [sqlite3_step()] has returned [SQLITE_ROW] and neither
** [sqlite3_reset()] nor [sqlite3_finalize()] have been called subsequently.
** If any of these routines are called after [sqlite3_reset()] or
** [sqlite3_finalize()] or after [sqlite3_step()] has returned
** something other than [SQLITE_ROW], the results are undefined.
** If [sqlite3_step()] or [sqlite3_reset()] or [sqlite3_finalize()]
** are called from a different thread while any of these routines
** are pending, then the results are undefined.
**
** The first six interfaces (_blob, _double, _int, _int64, _text, and _text16)
** each return the value of a result column in a specific data format.  If
** the result column is not initially in the requested format (for example,
** if the query returns an integer but the sqlite3_column_text() interface
** is used to extract the value) then an automatic type conversion is performed.
**
** ^The sqlite3_column_type() routine returns the
** [SQLITE_INTEGER | datatype code] for the initial data type
** of the result column.  ^The returned value is one of [SQLITE_INTEGER],
** [SQLITE_FLOAT], [SQLITE_TEXT], [SQLITE_BLOB], or [SQLITE_NULL].
** The return value of sqlite3_column_type() can be used to decide which
** of the first six interface should be used to extract the column value.
** The value returned by sqlite3_column_type() is only meaningful if no
** automatic type conversions have occurred for the value in question.
** After a type conversion, the result of calling sqlite3_column_type()
** is undefined, though harmless.  Future
** versions of SQLite may change the behavior of sqlite3_column_type()
** following a type conversion.
**
** If the result is a BLOB or a TEXT string, then the sqlite3_column_bytes()
** or sqlite3_column_bytes16() interfaces can be used to determine the size
** of that BLOB or string.
**
** ^If the result is a BLOB or UTF-8 string then the sqlite3_column_bytes()
** routine returns the number of bytes in that BLOB or string.
** ^If the result is a UTF-16 string, then sqlite3_column_bytes() converts
** the string to UTF-8 and then returns the number of bytes.
** ^If the result is a numeric value then sqlite3_column_bytes() uses
** [sqlite3_snprintf()] to convert that value to a UTF-8 string and returns
** the number of bytes in that string.
** ^If the result is NULL, then sqlite3_column_bytes() returns zero.
**
** ^If the result is a BLOB or UTF-16 string then the sqlite3_column_bytes16()
** routine returns the number of bytes in that BLOB or string.
** ^If the result is a UTF-8 string, then sqlite3_column_bytes16() converts
** the string to UTF-16 and then returns the number of bytes.
** ^If the result is a numeric value then sqlite3_column_bytes16() uses
** [sqlite3_snprintf()] to convert that value to a UTF-16 string and returns
** the number of bytes in that string.
** ^If the result is NULL, then sqlite3_column_bytes16() returns zero.
**
** ^The values returned by [sqlite3_column_bytes()] and
** [sqlite3_column_bytes16()] do not include the zero terminators at the end
** of the string.  ^For clarity: the values returned by
** [sqlite3_column_bytes()] and [sqlite3_column_bytes16()] are the number of
** bytes in the string, not the number of characters.
**
** ^Strings returned by sqlite3_column_text() and sqlite3_column_text16(),
** even empty strings, are always zero-terminated.  ^The return
** value from sqlite3_column_blob() for a zero-length BLOB is a NULL pointer.
**
** ^Strings returned by sqlite3_column_text16() always have the endianness
** which is native to the platform, regardless of the text encoding set
** for the database.
**
** <b>Warning:</b> ^The object returned by [sqlite3_column_value()] is an
** [unprotected sqlite3_value] object.  In a multithreaded environment,
** an unprotected sqlite3_value object may only be used safely with
** [sqlite3_bind_value()] and [sqlite3_result_value()].
** If the [unprotected sqlite3_value] object returned by
** [sqlite3_column_value()] is used in any other way, including calls
** to routines like [sqlite3_value_int()], [sqlite3_value_text()],
** or [sqlite3_value_bytes()], the behavior is not threadsafe.
** Hence, the sqlite3_column_value() interface
** is normally only useful within the implementation of
** [application-defined SQL functions] or [virtual tables], not within
** top-level application code.
**
** These routines may attempt to convert the datatype of the result.
** ^For example, if the internal representation is FLOAT and a text result
** is requested, [sqlite3_snprintf()] is used internally to perform the
** conversion automatically.  ^(The following table details the conversions
** that are applied:
**
** <blockquote>
** <table border="1">
** <tr><th> Internal<br>Type <th> Requested<br>Type <th>  Conversion
**
** <tr><td>  NULL    <td> INTEGER   <td> Result is 0
** <tr><td>  NULL    <td>  FLOAT    <td> Result is 0.0
** <tr><td>  NULL    <td>   TEXT    <td> Result is a NULL pointer
** <tr><td>  NULL    <td>   BLOB    <td> Result is a NULL pointer
** <tr><td> INTEGER  <td>  FLOAT    <td> Convert from integer to float
** <tr><td> INTEGER  <td>   TEXT    <td> ASCII rendering of the integer
** <tr><td> INTEGER  <td>   BLOB    <td> Same as INTEGER->TEXT
** <tr><td>  FLOAT   <td> INTEGER   <td> [CAST] to INTEGER
** <tr><td>  FLOAT   <td>   TEXT    <td> ASCII rendering of the float
** <tr><td>  FLOAT   <td>   BLOB    <td> [CAST] to BLOB
** <tr><td>  TEXT    <td> INTEGER   <td> [CAST] to INTEGER
** <tr><td>  TEXT    <td>  FLOAT    <td> [CAST] to REAL
** <tr><td>  TEXT    <td>   BLOB    <td> No change
** <tr><td>  BLOB    <td> INTEGER   <td> [CAST] to INTEGER
** <tr><td>  BLOB    <td>  FLOAT    <td> [CAST] to REAL
** <tr><td>  BLOB    <td>   TEXT    <td> [CAST] to TEXT, ensure zero terminator
** </table>
** </blockquote>)^
**
** Note that when type conversions occur, pointers returned by prior
** calls to sqlite3_column_blob(), sqlite3_column_text(), and/or
** sqlite3_column_text16() may be invalidated.
** Type conversions and pointer invalidations might occur
** in the following cases:
**
** <ul>
** <li> The initial content is a BLOB and sqlite3_column_text() or
**      sqlite3_column_text16() is called.  A zero-terminator might
**      need to be added to the string.</li>
** <li> The initial content is UTF-8 text and sqlite3_column_bytes16() or
**      sqlite3_column_text16() is called.  The content must be converted
**      to UTF-16.</li>
** <li> The initial content is UTF-16 text and sqlite3_column_bytes() or
**      sqlite3_column_text() is called.  The content must be converted
**      to UTF-8.</li>
** </ul>
**
** ^Conversions between UTF-16be and UTF-16le are always done in place and do
** not invalidate a prior pointer, though of course the content of the buffer
** that the prior pointer references will have been modified.  Other kinds
** of conversion are done in place when it is possible, but sometimes they
** are not possible and in those cases prior pointers are invalidated.
**
** The safest policy is to invoke these routines
** in one of the following ways:
**
** <ul>
**  <li>sqlite3_column_text() followed by sqlite3_column_bytes()</li>
**  <li>sqlite3_column_blob() followed by sqlite3_column_bytes()</li>
**  <li>sqlite3_column_text16() followed by sqlite3_column_bytes16()</li>
** </ul>
**
** In other words, you should call sqlite3_column_text(),
** sqlite3_column_blob(), or sqlite3_column_text16() first to force the result
** into the desired format, then invoke sqlite3_column_bytes() or
** sqlite3_column_bytes16() to find the size of the result.  Do not mix calls
** to sqlite3_column_text() or sqlite3_column_blob() with calls to
** sqlite3_column_bytes16(), and do not mix calls to sqlite3_column_text16()
** with calls to sqlite3_column_bytes().
**
** ^The pointers returned are valid until a type conversion occurs as
** described above, or until [sqlite3_step()] or [sqlite3_reset()] or
** [sqlite3_finalize()] is called.  ^The memory space used to hold strings
** and BLOBs is freed automatically.  Do not pass the pointers returned
** from [sqlite3_column_blob()], [sqlite3_column_text()], etc. into
** [sqlite3_free()].
**
** As long as the input parameters are correct, these routines will only
** fail if an out-of-memory error occurs during a format conversion.
** Only the following subset of interfaces are subject to out-of-memory
** errors:
**
** <ul>
** <li> sqlite3_column_blob()
** <li> sqlite3_column_text()
** <li> sqlite3_column_text16()
** <li> sqlite3_column_bytes()
** <li> sqlite3_column_bytes16()
** </ul>
**
** If an out-of-memory error occurs, then the return value from these
** routines is the same as if the column had contained an SQL NULL value.
** Valid SQL NULL returns can be distinguished from out-of-memory errors
** by invoking the [sqlite3_errcode()] immediately after the suspect
** return value is obtained and before any
** other SQLite interface is called on the same [database connection].
*/
```

<a id="sym-603460"></a>

## sqlite3_column_double

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5602 · prototype

```
SQLITE_API double sqlite3_column_double(sqlite3_stmt *,int iCol)
```

[Разбор связанной реализации](symbols-0607.md#sym-606560)

<a id="sym-603461"></a>

## sqlite3_column_int

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5603 · prototype

```
SQLITE_API int sqlite3_column_int(sqlite3_stmt *,int iCol)
```

[Разбор связанной реализации](symbols-0607.md#sym-606561)

<a id="sym-603462"></a>

## sqlite3_column_int64

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5604 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_column_int64(sqlite3_stmt *,int iCol)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 252971](symbols-0610.md#sym-609728)

<a id="sym-603463"></a>

## sqlite3_column_text

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5605 · prototype

```
SQLITE_API const unsigned char * sqlite3_column_text(sqlite3_stmt *,int iCol)
```

[Разбор связанной реализации](symbols-0607.md#sym-606563)

<a id="sym-603464"></a>

## sqlite3_column_text16

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5606 · prototype

```
SQLITE_API const void * sqlite3_column_text16(sqlite3_stmt *,int iCol)
```

[Разбор связанной реализации](symbols-0607.md#sym-606565)

<a id="sym-603465"></a>

## sqlite3_column_value

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5607 · prototype

```
SQLITE_API sqlite3_value * sqlite3_column_value(sqlite3_stmt *,int iCol)
```

[Разбор связанной реализации](symbols-0607.md#sym-606564)

<a id="sym-603466"></a>

## sqlite3_column_bytes

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5608 · prototype

```
SQLITE_API int sqlite3_column_bytes(sqlite3_stmt *,int iCol)
```

[Разбор связанной реализации](symbols-0607.md#sym-606558)

<a id="sym-603467"></a>

## sqlite3_column_bytes16

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5609 · prototype

```
SQLITE_API int sqlite3_column_bytes16(sqlite3_stmt *,int iCol)
```

[Разбор связанной реализации](symbols-0607.md#sym-606559)

<a id="sym-603468"></a>

## sqlite3_column_type

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5610 · prototype

```
SQLITE_API int sqlite3_column_type(sqlite3_stmt *,int iCol)
```

[Разбор связанной реализации](symbols-0607.md#sym-606566)

<a id="sym-603469"></a>

## sqlite3_finalize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5638 · prototype

```
SQLITE_API int sqlite3_finalize(sqlite3_stmt * pStmt)
```

[Разбор связанной реализации](symbols-0607.md#sym-606491)

Комментарий исходника

```
* CAPI3REF: Destroy A Prepared Statement Object
* DESTRUCTOR: sqlite3_stmt
*
* ^The sqlite3_finalize() function is called to delete a [prepared statement].
* ^If the most recent evaluation of the statement encountered no errors
* or if the statement is never been evaluated, then sqlite3_finalize() returns
* SQLITE_OK.  ^If the most recent evaluation of statement S failed, then
* sqlite3_finalize(S) returns the appropriate [error code] or
* [extended error code].
*
* ^The sqlite3_finalize(S) routine can be called at any point during
* the life cycle of [prepared statement] S:
* before statement S is ever evaluated, after
* one or more calls to [sqlite3_reset()], or after any call
* to [sqlite3_step()] regardless of whether or not the statement has
* completed execution.
*
* ^Invoking sqlite3_finalize() on a NULL pointer is a harmless no-op.
*
* The application must finalize every [prepared statement] in order to avoid
* resource leaks.  It is a grievous error for the application to try to use
* a prepared statement after it has been finalized.  Any use of a prepared
* statement after it has been finalized can result in undefined and
* undesirable behavior such as segfaults and heap corruption.
```

<a id="sym-603470"></a>

## sqlite3_reset

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5677 · prototype

```
SQLITE_API int sqlite3_reset(sqlite3_stmt * pStmt)
```

[Разбор связанной реализации](symbols-0607.md#sym-606492)

Комментарий исходника

```
* CAPI3REF: Reset A Prepared Statement Object
* METHOD: sqlite3_stmt
*
* The sqlite3_reset() function is called to reset a [prepared statement]
* object back to its initial state, ready to be re-executed.
* ^Any SQL statement variables that had values bound to them using
* the [sqlite3_bind_blob | sqlite3_bind_*() API] retain their values.
* Use [sqlite3_clear_bindings()] to reset the bindings.
*
* ^The [sqlite3_reset(S)] interface resets the [prepared statement] S
* back to the beginning of its program.
*
* ^The return code from [sqlite3_reset(S)] indicates whether or not
* the previous evaluation of prepared statement S completed successfully.
* ^If [sqlite3_step(S)] has never before been called on S or if
* [sqlite3_step(S)] has not been called since the previous call
* to [sqlite3_reset(S)], then [sqlite3_reset(S)] will return
* [SQLITE_OK].
*
* ^If the most recent call to [sqlite3_step(S)] for the
* [prepared statement] S indicated an error, then
* [sqlite3_reset(S)] returns an appropriate [error code].
* ^The [sqlite3_reset(S)] interface might also return an [error code]
* if there were no prior errors but the process of resetting
* the prepared statement caused a new error. ^For example, if an
* [INSERT] statement with a [RETURNING] clause is only stepped one time,
* that one call to [sqlite3_step(S)] might return SQLITE_ROW but
* the overall statement might still fail and the [sqlite3_reset(S)] call
* might return SQLITE_BUSY if locking constraints prevent the
* database change from committing.  Therefore, it is important that
* applications check the return code from [sqlite3_reset(S)] even if
* no prior call to [sqlite3_step(S)] indicated a problem.
*
* ^The [sqlite3_reset(S)] interface does not change the values
* of any [sqlite3_bind_blob|bindings] on the [prepared statement] S.
```

<a id="sym-603471"></a>

## sqlite3_create_function

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5803 · prototype

```
SQLITE_API int sqlite3_create_function(sqlite3 * db,const char * zFunctionName,int nArg,int eTextRep,void * pApp,void (* xFunc)(sqlite3_context *,int,sqlite3_value **),void (* xStep)(sqlite3_context *,int,sqlite3_value **),void (* xFinal)(sqlite3_context *))
```

Комментарий исходника

```
* CAPI3REF: Create Or Redefine SQL Functions
* KEYWORDS: {function creation routines}
* METHOD: sqlite3
*
* ^These functions (collectively known as "function creation routines")
* are used to add SQL functions or aggregates or to redefine the behavior
* of existing SQL functions or aggregates. The only differences between
* the three "sqlite3_create_function*" routines are the text encoding
* expected for the second parameter (the name of the function being
* created) and the presence or absence of a destructor callback for
* the application data pointer. Function sqlite3_create_window_function()
* is similar, but allows the user to supply the extra callback functions
* needed by [aggregate window functions].
*
* ^The first parameter is the [database connection] to which the SQL
* function is to be added.  ^If an application uses more than one database
* connection then application-defined SQL functions must be added
* to each database connection separately.
*
* ^The second parameter is the name of the SQL function to be created or
* redefined.  ^The length of the name is limited to 255 bytes in a UTF-8
* representation, exclusive of the zero-terminator.  ^Note that the name
* length limit is in UTF-8 bytes, not characters nor UTF-16 bytes.
* ^Any attempt to create a function with a longer name
* will result in [SQLITE_MISUSE] being returned.
*
* ^The third parameter (nArg)
* is the number of arguments that the SQL function or
* aggregate takes. ^If this parameter is -1, then the SQL function or
* aggregate may take any number of arguments between 0 and the limit
* set by [sqlite3_limit]([SQLITE_LIMIT_FUNCTION_ARG]).  If the third
* parameter is less than -1 or greater than 127 then the behavior is
* undefined.
*
* ^The fourth parameter, eTextRep, specifies what
* [SQLITE_UTF8 | text encoding] this SQL function prefers for
* its parameters.  The application should set this parameter to
* [SQLITE_UTF16LE] if the function implementation invokes
* [sqlite3_value_text16le()] on an input, or [SQLITE_UTF16BE] if the
* implementation invokes [sqlite3_value_text16be()] on an input, or
* [SQLITE_UTF16] if [sqlite3_value_text16()] is used, or [SQLITE_UTF8]
* otherwise.  ^The same SQL function may be registered multiple times using
* different preferred text encodings, with different implementations for
* each encoding.
* ^When multiple implementations of the same function are available, SQLite
* will pick the one that involves the least amount of data conversion.
*
* ^The fourth parameter may optionally be ORed with [SQLITE_DETERMINISTIC]
* to signal that the function will always return the same result given
* the same inputs within a single SQL statement.  Most SQL functions are
* deterministic.  The built-in [random()] SQL function is an example of a
* function that is not deterministic.  The SQLite query planner is able to
* perform additional optimizations on deterministic functions, so use
* of the [SQLITE_DETERMINISTIC] flag is recommended where possible.
*
* ^The fourth parameter may also optionally include the [SQLITE_DIRECTONLY]
* flag, which if present prevents the function from being invoked from
* within VIEWs, TRIGGERs, CHECK constraints, generated column expressions,
* index expressions, or the WHERE clause of partial indexes.
*
* For best security, the [SQLITE_DIRECTONLY] flag is recommended for
* all application-defined SQL functions that do not need to be
* used inside of triggers, view, CHECK constraints, or other elements of
* the database schema.  This flags is especially recommended for SQL
* functions that have side effects or reveal internal application state.
* Without this flag, an attacker might be able to modify the schema of
* a database file to include invocations of the function with parameters
* chosen by the attacker, which the application will then execute when
* the database file is opened and read.
*
* ^(The fifth parameter is an arbitrary pointer.  The implementation of the
* function can gain access to this pointer using [sqlite3_user_data()].)^
*
* ^The sixth, seventh and eighth parameters passed to the three
* "sqlite3_create_function*" functions, xFunc, xStep and xFinal, are
* pointers to C-language functions that implement the SQL function or
* aggregate. ^A scalar SQL function requires an implementation of the xFunc
* callback only; NULL pointers must be passed as the xStep and xFinal
* parameters. ^An aggregate SQL function requires an implementation of xStep
* and xFinal and NULL pointer must be passed for xFunc. ^To delete an existing
* SQL function or aggregate, pass NULL pointers for all three function
* callbacks.
*
* ^The sixth, seventh, eighth and ninth parameters (xStep, xFinal, xValue
* and xInverse) passed to sqlite3_create_window_function are pointers to
* C-language callbacks that implement the new function. xStep and xFinal
* must both be non-NULL. xValue and xInverse may either both be NULL, in
* which case a regular aggregate function is created, or must both be
* non-NULL, in which case the new function may be used as either an aggregate
* or aggregate window function. More details regarding the implementation
* of aggregate window functions are
* [user-defined window functions|available here].
*
* ^(If the final parameter to sqlite3_create_function_v2() or
* sqlite3_create_window_function() is not NULL, then it is destructor for
* the application data pointer. The destructor is invoked when the function
* is deleted, either by being overloaded or when the database connection
* closes.)^ ^The destructor is also invoked if the call to
* sqlite3_create_function_v2() fails.  ^When the destructor callback is
* invoked, it is passed a single argument which is a copy of the application
* data pointer which was the fifth parameter to sqlite3_create_function_v2().
*
* ^It is permitted to register multiple implementations of the same
* functions with the same name but with either differing numbers of
* arguments or differing preferred text encodings.  ^SQLite will use
* the implementation that most closely matches the way in which the
* SQL function is used.  ^A function implementation with a non-negative
* nArg parameter is a better match than a function implementation with
* a negative nArg.  ^A function where the preferred text encoding
* matches the database encoding is a better
* match than a function where the encoding is different.
* ^A function where the encoding difference is between UTF16le and UTF16be
* is a closer match than a function where the encoding difference is
* between UTF8 and UTF16.
*
* ^Built-in functions may be overloaded by new application-defined functions.
*
* ^An application-defined function is permitted to call other
* SQLite interfaces.  However, such calls must not
* close the database connection nor finalize or reset the prepared
* statement in which the function is running.
```

<a id="sym-603472"></a>

## sqlite3_create_function16

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5813 · prototype

```
SQLITE_API int sqlite3_create_function16(sqlite3 * db,const void * zFunctionName,int nArg,int eTextRep,void * pApp,void (* xFunc)(sqlite3_context *,int,sqlite3_value **),void (* xStep)(sqlite3_context *,int,sqlite3_value **),void (* xFinal)(sqlite3_context *))
```

Реализация для этой записи пока не установлена.

<a id="sym-603473"></a>

## sqlite3_create_function_v2

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5823 · prototype

```
SQLITE_API int sqlite3_create_function_v2(sqlite3 * db,const char * zFunctionName,int nArg,int eTextRep,void * pApp,void (* xFunc)(sqlite3_context *,int,sqlite3_value **),void (* xStep)(sqlite3_context *,int,sqlite3_value **),void (* xFinal)(sqlite3_context *),void (* xDestroy)(void *))
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 183288](symbols-0608.md#sym-607936) · [строка 217908](symbols-0609.md#sym-608761) · [строка 217936](symbols-0609.md#sym-608762)

<a id="sym-603474"></a>

## sqlite3_create_window_function

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5834 · prototype

```
SQLITE_API int sqlite3_create_window_function(sqlite3 * db,const char * zFunctionName,int nArg,int eTextRep,void * pApp,void (* xStep)(sqlite3_context *,int,sqlite3_value **),void (* xFinal)(sqlite3_context *),void (* xValue)(sqlite3_context *),void (* xInverse)(sqlite3_context *,int,sqlite3_value **),void (* xDestroy)(void *))
```

[Разбор связанной реализации](symbols-0608.md#sym-607933)

<a id="sym-603475"></a>

## sqlite3_aggregate_count

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5977 · prototype

```
SQLITE_API SQLITE_DEPRECATED int sqlite3_aggregate_count(sqlite3_context *)
```

Реализация для этой записи пока не установлена.

<a id="sym-603476"></a>

## sqlite3_expired

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5978 · prototype

```
SQLITE_API SQLITE_DEPRECATED int sqlite3_expired(sqlite3_stmt *)
```

Реализация для этой записи пока не установлена.

<a id="sym-603477"></a>

## sqlite3_transfer_bindings

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5979 · prototype

```
SQLITE_API SQLITE_DEPRECATED int sqlite3_transfer_bindings(sqlite3_stmt *,sqlite3_stmt *)
```

Реализация для этой записи пока не установлена.

<a id="sym-603478"></a>

## sqlite3_global_recover

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5980 · prototype

```
SQLITE_API SQLITE_DEPRECATED int sqlite3_global_recover(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-603479"></a>

## sqlite3_thread_cleanup

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5981 · prototype

```
SQLITE_API SQLITE_DEPRECATED void sqlite3_thread_cleanup(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-603480"></a>

## sqlite3_memory_alarm

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 5982 · prototype

```
SQLITE_API SQLITE_DEPRECATED int sqlite3_memory_alarm(void (*)(void *,sqlite3_int64,int),void *,sqlite3_int64)
```

Реализация для этой записи пока не установлена.

<a id="sym-603481"></a>

## sqlite3_value_blob

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6114 · prototype

```
SQLITE_API const void * sqlite3_value_blob(sqlite3_value *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606494)

Комментарий исходника

```
* CAPI3REF: Obtaining SQL Values
* METHOD: sqlite3_value
*
* <b>Summary:</b>
* <blockquote><table border=0 cellpadding=0 cellspacing=0>
* <tr><td><b>sqlite3_value_blob</b><td>&rarr;<td>BLOB value
* <tr><td><b>sqlite3_value_double</b><td>&rarr;<td>REAL value
* <tr><td><b>sqlite3_value_int</b><td>&rarr;<td>32-bit INTEGER value
* <tr><td><b>sqlite3_value_int64</b><td>&rarr;<td>64-bit INTEGER value
* <tr><td><b>sqlite3_value_pointer</b><td>&rarr;<td>Pointer value
* <tr><td><b>sqlite3_value_text</b><td>&rarr;<td>UTF-8 TEXT value
* <tr><td><b>sqlite3_value_text16</b><td>&rarr;<td>UTF-16 TEXT value in
* the native byteorder
* <tr><td><b>sqlite3_value_text16be</b><td>&rarr;<td>UTF-16be TEXT value
* <tr><td><b>sqlite3_value_text16le</b><td>&rarr;<td>UTF-16le TEXT value
* <tr><td>&nbsp;<td>&nbsp;<td>&nbsp;
* <tr><td><b>sqlite3_value_bytes</b><td>&rarr;<td>Size of a BLOB
* or a UTF-8 TEXT in bytes
* <tr><td><b>sqlite3_value_bytes16&nbsp;&nbsp;</b>
* <td>&rarr;&nbsp;&nbsp;<td>Size of UTF-16
* TEXT in bytes
* <tr><td><b>sqlite3_value_type</b><td>&rarr;<td>Default
* datatype of the value
* <tr><td><b>sqlite3_value_numeric_type&nbsp;&nbsp;</b>
* <td>&rarr;&nbsp;&nbsp;<td>Best numeric datatype of the value
* <tr><td><b>sqlite3_value_nochange&nbsp;&nbsp;</b>
* <td>&rarr;&nbsp;&nbsp;<td>True if the column is unchanged in an UPDATE
* against a virtual table.
* <tr><td><b>sqlite3_value_frombind&nbsp;&nbsp;</b>
* <td>&rarr;&nbsp;&nbsp;<td>True if value originated from a [bound parameter]
* </table></blockquote>
*
* <b>Details:</b>
*
* These routines extract type, size, and content information from
* [protected sqlite3_value] objects.  Protected sqlite3_value objects
* are used to pass parameter information into the functions that
* implement [application-defined SQL functions] and [virtual tables].
*
* These routines work only with [protected sqlite3_value] objects.
* Any attempt to use these routines on an [unprotected sqlite3_value]
* is not threadsafe.
*
* ^These routines work just like the corresponding [column access functions]
* except that these routines take a single [protected sqlite3_value] object
* pointer instead of a [sqlite3_stmt*] pointer and an integer column number.
*
* ^The sqlite3_value_text16() interface extracts a UTF-16 string
* in the native byte-order of the host machine.  ^The
* sqlite3_value_text16be() and sqlite3_value_text16le() interfaces
* extract UTF-16 strings as big-endian and little-endian respectively.
*
* ^If [sqlite3_value] object V was initialized
* using [sqlite3_bind_pointer(S,I,P,X,D)] or [sqlite3_result_pointer(C,P,X,D)]
* and if X and Y are strings that compare equal according to strcmp(X,Y),
* then sqlite3_value_pointer(V,Y) will return the pointer P.  ^Otherwise,
* sqlite3_value_pointer(V,Y) returns a NULL. The sqlite3_bind_pointer()
* routine is part of the [pointer passing interface] added for SQLite 3.20.0.
*
* ^(The sqlite3_value_type(V) interface returns the
* [SQLITE_INTEGER | datatype code] for the initial datatype of the
* [sqlite3_value] object V. The returned value is one of [SQLITE_INTEGER],
* [SQLITE_FLOAT], [SQLITE_TEXT], [SQLITE_BLOB], or [SQLITE_NULL].)^
* Other interfaces might change the datatype for an sqlite3_value object.
* For example, if the datatype is initially SQLITE_INTEGER and
* sqlite3_value_text(V) is called to extract a text value for that
* integer, then subsequent calls to sqlite3_value_type(V) might return
* SQLITE_TEXT.  Whether or not a persistent internal datatype conversion
* occurs is undefined and may change from one release of SQLite to the next.
*
* ^(The sqlite3_value_numeric_type() interface attempts to apply
* numeric affinity to the value.  This means that an attempt is
* made to convert the value to an integer or floating point.  If
* such a conversion is possible without loss of information (in other
* words, if the value is a string that looks like a number)
* then the conversion is performed.  Otherwise no conversion occurs.
* The [SQLITE_INTEGER | datatype] after conversion is returned.)^
*
* ^Within the [xUpdate] method of a [virtual table], the
* sqlite3_value_nochange(X) interface returns true if and only if
* the column corresponding to X is unchanged by the UPDATE operation
* that the xUpdate method call was invoked to implement and if
* and the prior [xColumn] method call that was invoked to extracted
* the value for that column returned without setting a result (probably
* because it queried [sqlite3_vtab_nochange()] and found that the column
* was unchanging).  ^Within an [xUpdate] method, any value for which
* sqlite3_value_nochange(X) is true will in all other respects appear
* to be a NULL value.  If sqlite3_value_nochange(X) is invoked anywhere other
* than within an [xUpdate] method call for an UPDATE statement, then
* the return value is arbitrary and meaningless.
*
* ^The sqlite3_value_frombind(X) interface returns non-zero if the
* value X originated from one of the [sqlite3_bind_int|sqlite3_bind()]
* interfaces.  ^If X comes from an SQL literal value, or a table column,
* or an expression, then sqlite3_value_frombind(X) returns zero.
*
* Please pay particular attention to the fact that the pointer returned
* from [sqlite3_value_blob()], [sqlite3_value_text()], or
* [sqlite3_value_text16()] can be invalidated by a subsequent call to
* [sqlite3_value_bytes()], [sqlite3_value_bytes16()], [sqlite3_value_text()],
* or [sqlite3_value_text16()].
*
* These routines must be called from the same thread as
* the SQL function that supplied the [sqlite3_value*] parameters.
*
* As long as the input parameter is correct, these routines can only
* fail if an out-of-memory error occurs during a format conversion.
* Only the following subset of interfaces are subject to out-of-memory
* errors:
*
* <ul>
* <li> sqlite3_value_blob()
* <li> sqlite3_value_text()
* <li> sqlite3_value_text16()
* <li> sqlite3_value_text16le()
* <li> sqlite3_value_text16be()
* <li> sqlite3_value_bytes()
* <li> sqlite3_value_bytes16()
* </ul>
*
* If an out-of-memory error occurs, then the return value from these
* routines is the same as if the column had contained an SQL NULL value.
* Valid SQL NULL returns can be distinguished from out-of-memory errors
* by invoking the [sqlite3_errcode()] immediately after the suspect
* return value is obtained and before any
* other SQLite interface is called on the same [database connection].
```

<a id="sym-603482"></a>

## sqlite3_value_double

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6115 · prototype

```
SQLITE_API double sqlite3_value_double(sqlite3_value *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606497)

<a id="sym-603483"></a>

## sqlite3_value_int

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6116 · prototype

```
SQLITE_API int sqlite3_value_int(sqlite3_value *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606498)

<a id="sym-603484"></a>

## sqlite3_value_int64

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6117 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_value_int64(sqlite3_value *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 31492](symbols-0606.md#sym-605076) · [строка 190756](symbols-0609.md#sym-608158) · [строка 252596](symbols-0610.md#sym-609719)

<a id="sym-603485"></a>

## sqlite3_value_pointer

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6118 · prototype

```
SQLITE_API void * sqlite3_value_pointer(sqlite3_value *,const char *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606501)

<a id="sym-603486"></a>

## sqlite3_value_text

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6119 · prototype

```
SQLITE_API const unsigned char * sqlite3_value_text(sqlite3_value *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606502)

<a id="sym-603487"></a>

## sqlite3_value_text16

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6120 · prototype

```
SQLITE_API const void * sqlite3_value_text16(sqlite3_value *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606503)

<a id="sym-603488"></a>

## sqlite3_value_text16le

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6121 · prototype

```
SQLITE_API const void * sqlite3_value_text16le(sqlite3_value *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606505)

<a id="sym-603489"></a>

## sqlite3_value_text16be

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6122 · prototype

```
SQLITE_API const void * sqlite3_value_text16be(sqlite3_value *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606504)

<a id="sym-603490"></a>

## sqlite3_value_bytes

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6123 · prototype

```
SQLITE_API int sqlite3_value_bytes(sqlite3_value *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606495)

<a id="sym-603491"></a>

## sqlite3_value_bytes16

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6124 · prototype

```
SQLITE_API int sqlite3_value_bytes16(sqlite3_value *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606496)

<a id="sym-603492"></a>

## sqlite3_value_type

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6125 · prototype

```
SQLITE_API int sqlite3_value_type(sqlite3_value *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606506)

<a id="sym-603493"></a>

## sqlite3_value_numeric_type

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6126 · prototype

```
SQLITE_API int sqlite3_value_numeric_type(sqlite3_value *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606632)

<a id="sym-603494"></a>

## sqlite3_value_nochange

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6127 · prototype

```
SQLITE_API int sqlite3_value_nochange(sqlite3_value *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606508)

<a id="sym-603495"></a>

## sqlite3_value_frombind

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6128 · prototype

```
SQLITE_API int sqlite3_value_frombind(sqlite3_value *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606509)

<a id="sym-603496"></a>

## sqlite3_value_encoding

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6150 · prototype

```
SQLITE_API int sqlite3_value_encoding(sqlite3_value *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606507)

Комментарий исходника

```
* CAPI3REF: Report the internal text encoding state of an sqlite3_value object
* METHOD: sqlite3_value
*
* ^(The sqlite3_value_encoding(X) interface returns one of [SQLITE_UTF8],
* [SQLITE_UTF16BE], or [SQLITE_UTF16LE] according to the current text encoding
* of the value X, assuming that X has type TEXT.)^  If sqlite3_value_type(X)
* returns something other than SQLITE_TEXT, then the return value from
* sqlite3_value_encoding(X) is meaningless.  ^Calls to
* [sqlite3_value_text(X)], [sqlite3_value_text16(X)], [sqlite3_value_text16be(X)],
* [sqlite3_value_text16le(X)], [sqlite3_value_bytes(X)], or
* [sqlite3_value_bytes16(X)] might change the encoding of the value X and
* thus change the return from subsequent calls to sqlite3_value_encoding(X).
*
* This routine is intended for used by applications that test and validate
* the SQLite implementation.  This routine is inquiring about the opaque
* internal state of an [sqlite3_value] object.  Ordinary applications should
* not need to know what the internal state of an sqlite3_value object is and
* hence should not need to use this interface.
```

<a id="sym-603497"></a>

## sqlite3_value_subtype

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6168 · prototype

```
SQLITE_API unsigned int sqlite3_value_subtype(sqlite3_value *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606500)

Комментарий исходника

```
* CAPI3REF: Finding The Subtype Of SQL Values
* METHOD: sqlite3_value
*
* The sqlite3_value_subtype(V) function returns the subtype for
* an [application-defined SQL function] argument V.  The subtype
* information can be used to pass a limited amount of context from
* one SQL function to another.  Use the [sqlite3_result_subtype()]
* routine to set the subtype for the return value of an SQL function.
*
* Every [application-defined SQL function] that invokes this interface
* should include the [SQLITE_SUBTYPE] property in the text
* encoding argument when the function is [sqlite3_create_function|registered].
* If the [SQLITE_SUBTYPE] property is omitted, then sqlite3_value_subtype()
* might return zero instead of the upstream subtype in some corner cases.
```

<a id="sym-603498"></a>

## sqlite3_value_dup

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6185 · prototype

```
SQLITE_API sqlite3_value * sqlite3_value_dup(const sqlite3_value *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606510)

Комментарий исходника

```
* CAPI3REF: Copy And Free SQL Values
* METHOD: sqlite3_value
*
* ^The sqlite3_value_dup(V) interface makes a copy of the [sqlite3_value]
* object D and returns a pointer to that copy.  ^The [sqlite3_value] returned
* is a [protected sqlite3_value] object even if the input is not.
* ^The sqlite3_value_dup(V) interface returns NULL if V is NULL or if a
* memory allocation fails. ^If V is a [pointer value], then the result
* of sqlite3_value_dup(V) is a NULL value.
*
* ^The sqlite3_value_free(V) interface frees an [sqlite3_value] object
* previously obtained from [sqlite3_value_dup()].  ^If V is a NULL pointer
* then sqlite3_value_free(V) is a harmless no-op.
```

<a id="sym-603499"></a>

## sqlite3_value_free

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6186 · prototype

```
SQLITE_API void sqlite3_value_free(sqlite3_value *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606511)

<a id="sym-603500"></a>

## sqlite3_aggregate_context

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6231 · prototype

```
SQLITE_API void * sqlite3_aggregate_context(sqlite3_context *,int nBytes)
```

[Разбор связанной реализации](symbols-0607.md#sym-606548)

Комментарий исходника

```
* CAPI3REF: Obtain Aggregate Function Context
* METHOD: sqlite3_context
*
* Implementations of aggregate SQL functions use this
* routine to allocate memory for storing their state.
*
* ^The first time the sqlite3_aggregate_context(C,N) routine is called
* for a particular aggregate function, SQLite allocates
* N bytes of memory, zeroes out that memory, and returns a pointer
* to the new memory. ^On second and subsequent calls to
* sqlite3_aggregate_context() for the same aggregate function instance,
* the same buffer is returned.  Sqlite3_aggregate_context() is normally
* called once for each invocation of the xStep callback and then one
* last time when the xFinal callback is invoked.  ^(When no rows match
* an aggregate query, the xStep() callback of the aggregate function
* implementation is never called and xFinal() is called exactly once.
* In those cases, sqlite3_aggregate_context() might be called for the
* first time from within xFinal().)^
*
* ^The sqlite3_aggregate_context(C,N) routine returns a NULL pointer
* when first called if N is less than or equal to zero or if a memory
* allocation error occurs.
*
* ^(The amount of space allocated by sqlite3_aggregate_context(C,N) is
* determined by the N parameter on first successful call.  Changing the
* value of N in any subsequent call to sqlite3_aggregate_context() within
* the same aggregate function instance will not resize the memory
* allocation.)^  Within the xFinal callback, it is customary to set
* N=0 in calls to sqlite3_aggregate_context(C,N) so that no
* pointless memory allocations occur.
*
* ^SQLite automatically frees the memory allocated by
* sqlite3_aggregate_context() when the aggregate query concludes.
*
* The first parameter must be a copy of the
* [sqlite3_context | SQL function context] that is the first parameter
* to the xStep or xFinal callback routine that implements the aggregate
* function.
*
* This routine must be called from the same thread in which
* the aggregate SQL function is running.
```

<a id="sym-603501"></a>

## sqlite3_user_data

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6246 · prototype

```
SQLITE_API void * sqlite3_user_data(sqlite3_context *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606539)

Комментарий исходника

```
* CAPI3REF: User Data For Functions
* METHOD: sqlite3_context
*
* ^The sqlite3_user_data() interface returns a copy of
* the pointer that was the pUserData parameter (the 5th parameter)
* of the [sqlite3_create_function()]
* and [sqlite3_create_function16()] routines that originally
* registered the application defined function.
*
* This routine must be called from the same thread in which
* the application-defined function is running.
```

<a id="sym-603502"></a>

## sqlite3_context_db_handle

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6258 · prototype

```
SQLITE_API sqlite3 * sqlite3_context_db_handle(sqlite3_context *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606540)

Комментарий исходника

```
* CAPI3REF: Database Connection For Functions
* METHOD: sqlite3_context
*
* ^The sqlite3_context_db_handle() interface returns a copy of
* the pointer to the [database connection] (the 1st parameter)
* of the [sqlite3_create_function()]
* and [sqlite3_create_function16()] routines that originally
* registered the application defined function.
```

<a id="sym-603503"></a>

## sqlite3_get_auxdata

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6327 · prototype

```
SQLITE_API void * sqlite3_get_auxdata(sqlite3_context *,int N)
```

[Разбор связанной реализации](symbols-0607.md#sym-606549)

Комментарий исходника

```
* CAPI3REF: Function Auxiliary Data
* METHOD: sqlite3_context
*
* These functions may be used by (non-aggregate) SQL functions to
* associate auxiliary data with argument values. If the same argument
* value is passed to multiple invocations of the same SQL function during
* query execution, under some circumstances the associated auxiliary data
* might be preserved.  An example of where this might be useful is in a
* regular-expression matching function. The compiled version of the regular
* expression can be stored as auxiliary data associated with the pattern string.
* Then as long as the pattern string remains the same,
* the compiled regular expression can be reused on multiple
* invocations of the same function.
*
* ^The sqlite3_get_auxdata(C,N) interface returns a pointer to the auxiliary data
* associated by the sqlite3_set_auxdata(C,N,P,X) function with the Nth argument
* value to the application-defined function.  ^N is zero for the left-most
* function argument.  ^If there is no auxiliary data
* associated with the function argument, the sqlite3_get_auxdata(C,N) interface
* returns a NULL pointer.
*
* ^The sqlite3_set_auxdata(C,N,P,X) interface saves P as auxiliary data for the
* N-th argument of the application-defined function.  ^Subsequent
* calls to sqlite3_get_auxdata(C,N) return P from the most recent
* sqlite3_set_auxdata(C,N,P,X) call if the auxiliary data is still valid or
* NULL if the auxiliary data has been discarded.
* ^After each call to sqlite3_set_auxdata(C,N,P,X) where X is not NULL,
* SQLite will invoke the destructor function X with parameter P exactly
* once, when the auxiliary data is discarded.
* SQLite is free to discard the auxiliary data at any time, including: <ul>
* <li> ^(when the corresponding function parameter changes)^, or
* <li> ^(when [sqlite3_reset()] or [sqlite3_finalize()] is called for the
*      SQL statement)^, or
* <li> ^(when sqlite3_set_auxdata() is invoked again on the same
*       parameter)^, or
* <li> ^(during the original sqlite3_set_auxdata() call when a memory
*      allocation error occurs.)^
* <li> ^(during the original sqlite3_set_auxdata() call if the function
*      is evaluated during query planning instead of during query execution,
*      as sometimes happens with [SQLITE_ENABLE_STAT4].)^ </ul>
*
* Note the last two bullets in particular.  The destructor X in
* sqlite3_set_auxdata(C,N,P,X) might be called immediately, before the
* sqlite3_set_auxdata() interface even returns.  Hence sqlite3_set_auxdata()
* should be called near the end of the function implementation and the
* function implementation should not make any use of P after
* sqlite3_set_auxdata() has been called.  Furthermore, a call to
* sqlite3_get_auxdata() that occurs immediately after a corresponding call
* to sqlite3_set_auxdata() might still return NULL if an out-of-memory
* condition occurred during the sqlite3_set_auxdata() call or if the
* function is being evaluated during query planning rather than during
* query execution.
*
* ^(In practice, auxiliary data is preserved between function calls for
* function parameters that are compile-time constants, including literal
* values and [parameters] and expressions composed from the same.)^
*
* The value of the N parameter to these interfaces should be non-negative.
* Future enhancements may make use of negative N values to define new
* kinds of function caching behavior.
*
* These routines must be called from the same thread in which
* the SQL function is running.
*
* See also: [sqlite3_get_clientdata()] and [sqlite3_set_clientdata()].
```

<a id="sym-603504"></a>

## sqlite3_set_auxdata

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6328 · prototype

```
SQLITE_API void sqlite3_set_auxdata(sqlite3_context *,int N,void *,void (*)(void *))
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 206573](symbols-0609.md#sym-608500) · [строка 218259](symbols-0609.md#sym-608769)

<a id="sym-603505"></a>

## sqlite3_get_clientdata

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6383 · prototype

```
SQLITE_API void * sqlite3_get_clientdata(sqlite3 *,const char *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607972)

Комментарий исходника

```
* CAPI3REF: Database Connection Client Data
* METHOD: sqlite3
*
* These functions are used to associate one or more named pointers
* with a [database connection].
* A call to sqlite3_set_clientdata(D,N,P,X) causes the pointer P
* to be attached to [database connection] D using name N.  Subsequent
* calls to sqlite3_get_clientdata(D,N) will return a copy of pointer P
* or a NULL pointer if there were no prior calls to
* sqlite3_set_clientdata() with the same values of D and N.
* Names are compared using strcmp() and are thus case sensitive.
*
* If P and X are both non-NULL, then the destructor X is invoked with
* argument P on the first of the following occurrences:
* <ul>
* <li> An out-of-memory error occurs during the call to
*      sqlite3_set_clientdata() which attempts to register pointer P.
* <li> A subsequent call to sqlite3_set_clientdata(D,N,P,X) is made
*      with the same D and N parameters.
* <li> The database connection closes.  SQLite does not make any guarantees
*      about the order in which destructors are called, only that all
*      destructors will be called exactly once at some point during the
*      database connection closing process.
* </ul>
*
* SQLite does not do anything with client data other than invoke
* destructors on the client data at the appropriate time.  The intended
* use for client data is to provide a mechanism for wrapper libraries
* to store additional information about an SQLite database connection.
*
* There is no limit (other than available memory) on the number of different
* client data pointers (with different names) that can be attached to a
* single database connection.  However, the implementation is optimized
* for the case of having only one or two different client data names.
* Applications and wrapper libraries are discouraged from using more than
* one client data name each.
*
* There is no way to enumerate the client data pointers
* associated with a database connection.  The N parameter can be thought
* of as a secret key such that only code that knows the secret key is able
* to access the associated data.
*
* Security Warning:  These interfaces should not be exposed in scripting
* languages or in other circumstances where it might be possible for an
* an attacker to invoke them.  Any agent that can invoke these interfaces
* can probably also take control of the process.
*
* Database connection client data is only available for SQLite
* version 3.44.0 ([dateof:3.44.0]) and later.
*
* See also: [sqlite3_set_auxdata()] and [sqlite3_get_auxdata()].
```

<a id="sym-603506"></a>

## sqlite3_set_clientdata

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6384 · prototype

```
SQLITE_API int sqlite3_set_clientdata(sqlite3 *,const char *,void *,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-603507"></a>

## sqlite3_result_blob

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6551 · prototype

```
SQLITE_API void sqlite3_result_blob(sqlite3_context *,const void *,int,void (*)(void *))
```

Комментарий исходника

```
* CAPI3REF: Setting The Result Of An SQL Function
* METHOD: sqlite3_context
*
* These routines are used by the xFunc or xFinal callbacks that
* implement SQL functions and aggregates.  See
* [sqlite3_create_function()] and [sqlite3_create_function16()]
* for additional information.
*
* These functions work very much like the [parameter binding] family of
* functions used to bind values to host parameters in prepared statements.
* Refer to the [SQL parameter] documentation for additional information.
*
* ^The sqlite3_result_blob() interface sets the result from
* an application-defined function to be the BLOB whose content is pointed
* to by the second parameter and which is N bytes long where N is the
* third parameter.
*
* ^The sqlite3_result_zeroblob(C,N) and sqlite3_result_zeroblob64(C,N)
* interfaces set the result of the application-defined function to be
* a BLOB containing all zero bytes and N bytes in size.
*
* ^The sqlite3_result_double() interface sets the result from
* an application-defined function to be a floating point value specified
* by its 2nd argument.
*
* ^The sqlite3_result_error() and sqlite3_result_error16() functions
* cause the implemented SQL function to throw an exception.
* ^SQLite uses the string pointed to by the
* 2nd parameter of sqlite3_result_error() or sqlite3_result_error16()
* as the text of an error message.  ^SQLite interprets the error
* message string from sqlite3_result_error() as UTF-8. ^SQLite
* interprets the string from sqlite3_result_error16() as UTF-16 using
* the same [byte-order determination rules] as [sqlite3_bind_text16()].
* ^If the third parameter to sqlite3_result_error()
* or sqlite3_result_error16() is negative then SQLite takes as the error
* message all text up through the first zero character.
* ^If the third parameter to sqlite3_result_error() or
* sqlite3_result_error16() is non-negative then SQLite takes that many
* bytes (not characters) from the 2nd parameter as the error message.
* ^The sqlite3_result_error() and sqlite3_result_error16()
* routines make a private copy of the error message text before
* they return.  Hence, the calling function can deallocate or
* modify the text after they return without harm.
* ^The sqlite3_result_error_code() function changes the error code
* returned by SQLite as a result of an error in a function.  ^By default,
* the error code is SQLITE_ERROR.  ^A subsequent call to sqlite3_result_error()
* or sqlite3_result_error16() resets the error code to SQLITE_ERROR.
*
* ^The sqlite3_result_error_toobig() interface causes SQLite to throw an
* error indicating that a string or BLOB is too long to represent.
*
* ^The sqlite3_result_error_nomem() interface causes SQLite to throw an
* error indicating that a memory allocation failed.
*
* ^The sqlite3_result_int() interface sets the return value
* of the application-defined function to be the 32-bit signed integer
* value given in the 2nd argument.
* ^The sqlite3_result_int64() interface sets the return value
* of the application-defined function to be the 64-bit signed integer
* value given in the 2nd argument.
*
* ^The sqlite3_result_null() interface sets the return value
* of the application-defined function to be NULL.
*
* ^The sqlite3_result_text(), sqlite3_result_text16(),
* sqlite3_result_text16le(), and sqlite3_result_text16be() interfaces
* set the return value of the application-defined function to be
* a text string which is represented as UTF-8, UTF-16 native byte order,
* UTF-16 little endian, or UTF-16 big endian, respectively.
* ^The sqlite3_result_text64() interface sets the return value of an
* application-defined function to be a text string in an encoding
* specified by the fifth (and last) parameter, which must be one
* of [SQLITE_UTF8], [SQLITE_UTF16], [SQLITE_UTF16BE], or [SQLITE_UTF16LE].
* ^SQLite takes the text result from the application from
* the 2nd parameter of the sqlite3_result_text* interfaces.
* ^If the 3rd parameter to any of the sqlite3_result_text* interfaces
* other than sqlite3_result_text64() is negative, then SQLite computes
* the string length itself by searching the 2nd parameter for the first
* zero character.
* ^If the 3rd parameter to the sqlite3_result_text* interfaces
* is non-negative, then as many bytes (not characters) of the text
* pointed to by the 2nd parameter are taken as the application-defined
* function result.  If the 3rd parameter is non-negative, then it
* must be the byte offset into the string where the NUL terminator would
* appear if the string where NUL terminated.  If any NUL characters occur
* in the string at a byte offset that is less than the value of the 3rd
* parameter, then the resulting string will contain embedded NULs and the
* result of expressions operating on strings with embedded NULs is undefined.
* ^If the 4th parameter to the sqlite3_result_text* interfaces
* or sqlite3_result_blob is a non-NULL pointer, then SQLite calls that
* function as the destructor on the text or BLOB result when it has
* finished using that result.
* ^If the 4th parameter to the sqlite3_result_text* interfaces or to
* sqlite3_result_blob is the special constant SQLITE_STATIC, then SQLite
* assumes that the text or BLOB result is in constant space and does not
* copy the content of the parameter nor call a destructor on the content
* when it has finished using that result.
* ^If the 4th parameter to the sqlite3_result_text* interfaces
* or sqlite3_result_blob is the special constant SQLITE_TRANSIENT
* then SQLite makes a copy of the result into space obtained
* from [sqlite3_malloc()] before it returns.
*
* ^For the sqlite3_result_text16(), sqlite3_result_text16le(), and
* sqlite3_result_text16be() routines, and for sqlite3_result_text64()
* when the encoding is not UTF8, if the input UTF16 begins with a
* byte-order mark (BOM, U+FEFF) then the BOM is removed from the
* string and the rest of the string is interpreted according to the
* byte-order specified by the BOM.  ^The byte-order specified by
* the BOM at the beginning of the text overrides the byte-order
* specified by the interface procedure.  ^So, for example, if
* sqlite3_result_text16le() is invoked with text that begins
* with bytes 0xfe, 0xff (a big-endian byte-order mark) then the
* first two bytes of input are skipped and the remaining input
* is interpreted as UTF16BE text.
*
* ^For UTF16 input text to the sqlite3_result_text16(),
* sqlite3_result_text16be(), sqlite3_result_text16le(), and
* sqlite3_result_text64() routines, if the text contains invalid
* UTF16 characters, the invalid characters might be converted
* into the unicode replacement character, U+FFFD.
*
* ^The sqlite3_result_value() interface sets the result of
* the application-defined function to be a copy of the
* [unprotected sqlite3_value] object specified by the 2nd parameter.  ^The
* sqlite3_result_value() interface makes a copy of the [sqlite3_value]
* so that the [sqlite3_value] specified in the parameter may change or
* be deallocated after sqlite3_result_value() returns without harm.
* ^A [protected sqlite3_value] object may always be used where an
* [unprotected sqlite3_value] object is required, so either
* kind of [sqlite3_value] object can be used with this interface.
*
* ^The sqlite3_result_pointer(C,P,T,D) interface sets the result to an
* SQL NULL value, just like [sqlite3_result_null(C)], except that it
* also associates the host-language pointer P or type T with that
* NULL value such that the pointer can be retrieved within an
* [application-defined SQL function] using [sqlite3_value_pointer()].
* ^If the D parameter is not NULL, then it is a pointer to a destructor
* for the P parameter.  ^SQLite invokes D with P as its only argument
* when SQLite is finished with P.  The T parameter should be a static
* string and preferably a string literal. The sqlite3_result_pointer()
* routine is part of the [pointer passing interface] added for SQLite 3.20.0.
*
* If these routines are called from within the different thread
* than the one containing the application-defined function that received
* the [sqlite3_context] pointer, the results are undefined.
```

<a id="sym-603508"></a>

## sqlite3_result_blob64

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6552 · prototype

```
SQLITE_API void sqlite3_result_blob64(sqlite3_context *,const void *,sqlite3_uint64,void (*)(void *))
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 129762](symbols-0608.md#sym-607215)

<a id="sym-603509"></a>

## sqlite3_result_double

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6554 · prototype

```
SQLITE_API void sqlite3_result_double(sqlite3_context *,double)
```

[Разбор связанной реализации](symbols-0607.md#sym-606516)

<a id="sym-603510"></a>

## sqlite3_result_error

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6555 · prototype

```
SQLITE_API void sqlite3_result_error(sqlite3_context *,const char *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606517)

<a id="sym-603511"></a>

## sqlite3_result_error16

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6556 · prototype

```
SQLITE_API void sqlite3_result_error16(sqlite3_context *,const void *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606518)

<a id="sym-603512"></a>

## sqlite3_result_error_toobig

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6557 · prototype

```
SQLITE_API void sqlite3_result_error_toobig(sqlite3_context *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606533)

<a id="sym-603513"></a>

## sqlite3_result_error_nomem

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6558 · prototype

```
SQLITE_API void sqlite3_result_error_nomem(sqlite3_context *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606534)

<a id="sym-603514"></a>

## sqlite3_result_error_code

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6559 · prototype

```
SQLITE_API void sqlite3_result_error_code(sqlite3_context *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606532)

<a id="sym-603515"></a>

## sqlite3_result_int

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6560 · prototype

```
SQLITE_API void sqlite3_result_int(sqlite3_context *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606519)

<a id="sym-603516"></a>

## sqlite3_result_int64

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6561 · prototype

```
SQLITE_API void sqlite3_result_int64(sqlite3_context *,sqlite3_int64)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 25610](symbols-0605.md#sym-604830) · [строка 106199](symbols-0607.md#sym-606728) · [строка 119924](symbols-0608.md#sym-607012) · [строка 129498](symbols-0608.md#sym-607211)

<a id="sym-603517"></a>

## sqlite3_result_null

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6562 · prototype

```
SQLITE_API void sqlite3_result_null(sqlite3_context *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606521)

<a id="sym-603518"></a>

## sqlite3_result_text

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6563 · prototype

```
SQLITE_API void sqlite3_result_text(sqlite3_context *,const char *,int,void (*)(void *))
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 25668](symbols-0605.md#sym-604831) · [строка 25713](symbols-0605.md#sym-604832) · [строка 25747](symbols-0605.md#sym-604833) · [строка 26189](symbols-0605.md#sym-604842)

<a id="sym-603519"></a>

## sqlite3_result_text64

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6564 · prototype

```
SQLITE_API void sqlite3_result_text64(sqlite3_context *,const char *,sqlite3_uint64,void (*)(void *),unsigned char encoding)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 129755](symbols-0608.md#sym-607215) · [строка 130559](symbols-0608.md#sym-607238) · [строка 130587](symbols-0608.md#sym-607239) · [строка 130924](symbols-0608.md#sym-607245)

<a id="sym-603520"></a>

## sqlite3_result_text16

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6566 · prototype

```
SQLITE_API void sqlite3_result_text16(sqlite3_context *,const void *,int,void (*)(void *))
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 218341](symbols-0609.md#sym-608770)

<a id="sym-603521"></a>

## sqlite3_result_text16le

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6567 · prototype

```
SQLITE_API void sqlite3_result_text16le(sqlite3_context *,const void *,int,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-603522"></a>

## sqlite3_result_text16be

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6568 · prototype

```
SQLITE_API void sqlite3_result_text16be(sqlite3_context *,const void *,int,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-603523"></a>

## sqlite3_result_value

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6569 · prototype

```
SQLITE_API void sqlite3_result_value(sqlite3_context *,sqlite3_value *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606529)

<a id="sym-603524"></a>

## sqlite3_result_pointer

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6570 · prototype

```
SQLITE_API void sqlite3_result_pointer(sqlite3_context *,void *,const char *,void (*)(void *))
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 190946](symbols-0609.md#sym-608162) · [строка 217885](symbols-0609.md#sym-608760)

<a id="sym-603525"></a>

## sqlite3_result_zeroblob

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6571 · prototype

```
SQLITE_API void sqlite3_result_zeroblob(sqlite3_context *,int n)
```

[Разбор связанной реализации](symbols-0607.md#sym-606530)

<a id="sym-603526"></a>

## sqlite3_result_zeroblob64

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6572 · prototype

```
SQLITE_API int sqlite3_result_zeroblob64(sqlite3_context *,sqlite3_uint64 n)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 91178](symbols-0607.md#sym-606530)

<a id="sym-603527"></a>

## sqlite3_result_subtype

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6601 · prototype

```
SQLITE_API void sqlite3_result_subtype(sqlite3_context *,unsigned int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606523)

Комментарий исходника

```
* CAPI3REF: Setting The Subtype Of An SQL Function
* METHOD: sqlite3_context
*
* The sqlite3_result_subtype(C,T) function causes the subtype of
* the result from the [application-defined SQL function] with
* [sqlite3_context] C to be the value T.  Only the lower 8 bits
* of the subtype T are preserved in current versions of SQLite;
* higher order bits are discarded.
* The number of subtype bytes preserved by SQLite might increase
* in future releases of SQLite.
*
* Every [application-defined SQL function] that invokes this interface
* should include the [SQLITE_RESULT_SUBTYPE] property in its
* text encoding argument when the SQL function is
* [sqlite3_create_function|registered].  If the [SQLITE_RESULT_SUBTYPE]
* property is omitted from the function that invokes sqlite3_result_subtype(),
* then in some cases the sqlite3_result_subtype() might fail to set
* the result subtype.
*
* If SQLite is compiled with -DSQLITE_STRICT_SUBTYPE=1, then any
* SQL function that invokes the sqlite3_result_subtype() interface
* and that does not have the SQLITE_RESULT_SUBTYPE property will raise
* an error.  Future versions of SQLite might enable -DSQLITE_STRICT_SUBTYPE=1
* by default.
```

<a id="sym-603528"></a>

## sqlite3_create_collation

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6684 · prototype

```
SQLITE_API int sqlite3_create_collation(sqlite3 *,const char * zName,int eTextRep,void * pArg,int (* xCompare)(void *,int,const void *,int,const void *))
```

[Разбор связанной реализации](symbols-0608.md#sym-607967)

Комментарий исходника

```
* CAPI3REF: Define New Collating Sequences
* METHOD: sqlite3
*
* ^These functions add, remove, or modify a [collation] associated
* with the [database connection] specified as the first argument.
*
* ^The name of the collation is a UTF-8 string
* for sqlite3_create_collation() and sqlite3_create_collation_v2()
* and a UTF-16 string in native byte order for sqlite3_create_collation16().
* ^Collation names that compare equal according to [sqlite3_strnicmp()] are
* considered to be the same name.
*
* ^(The third argument (eTextRep) must be one of the constants:
* <ul>
* <li> [SQLITE_UTF8],
* <li> [SQLITE_UTF16LE],
* <li> [SQLITE_UTF16BE],
* <li> [SQLITE_UTF16], or
* <li> [SQLITE_UTF16_ALIGNED].
* </ul>)^
* ^The eTextRep argument determines the encoding of strings passed
* to the collating function callback, xCompare.
* ^The [SQLITE_UTF16] and [SQLITE_UTF16_ALIGNED] values for eTextRep
* force strings to be UTF16 with native byte order.
* ^The [SQLITE_UTF16_ALIGNED] value for eTextRep forces strings to begin
* on an even byte address.
*
* ^The fourth argument, pArg, is an application data pointer that is passed
* through as the first argument to the collating function callback.
*
* ^The fifth argument, xCompare, is a pointer to the collating function.
* ^Multiple collating functions can be registered using the same name but
* with different eTextRep parameters and SQLite will use whichever
* function requires the least amount of data transformation.
* ^If the xCompare argument is NULL then the collating function is
* deleted.  ^When all collating functions having the same name are deleted,
* that collation is no longer usable.
*
* ^The collating function callback is invoked with a copy of the pArg
* application data pointer and with two strings in the encoding specified
* by the eTextRep argument.  The two integer parameters to the collating
* function callback are the length of the two strings, in bytes. The collating
* function must return an integer that is negative, zero, or positive
* if the first string is less than, equal to, or greater than the second,
* respectively.  A collating function must always return the same answer
* given the same inputs.  If two or more collating functions are registered
* to the same collation name (using different eTextRep values) then all
* must give an equivalent answer when invoked with equivalent strings.
* The collating function must obey the following properties for all
* strings A, B, and C:
*
* <ol>
* <li> If A==B then B==A.
* <li> If A==B and B==C then A==C.
* <li> If A&lt;B THEN B&gt;A.
* <li> If A&lt;B and B&lt;C then A&lt;C.
* </ol>
*
* If a collating function fails any of the above constraints and that
* collating function is registered and used, then the behavior of SQLite
* is undefined.
*
* ^The sqlite3_create_collation_v2() works like sqlite3_create_collation()
* with the addition that the xDestroy callback is invoked on pArg when
* the collating function is deleted.
* ^Collating functions are deleted when they are overridden by later
* calls to the collation creation functions or when the
* [database connection] is closed using [sqlite3_close()].
*
* ^The xDestroy callback is <u>not</u> called if the
* sqlite3_create_collation_v2() function fails.  Applications that invoke
* sqlite3_create_collation_v2() with a non-NULL xDestroy argument should
* check the return code and dispose of the application data pointer
* themselves rather than expecting SQLite to deal with it for them.
* This is different from every other SQLite interface.  The inconsistency
* is unfortunate but cannot be changed without breaking backwards
* compatibility.
*
* See also:  [sqlite3_collation_needed()] and [sqlite3_collation_needed16()].
```

<a id="sym-603529"></a>

## sqlite3_create_collation_v2

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6691 · prototype

```
SQLITE_API int sqlite3_create_collation_v2(sqlite3 *,const char * zName,int eTextRep,void * pArg,int (* xCompare)(void *,int,const void *,int,const void *),void (* xDestroy)(void *))
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 184757](symbols-0608.md#sym-607967)

<a id="sym-603530"></a>

## sqlite3_create_collation16

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6699 · prototype

```
SQLITE_API int sqlite3_create_collation16(sqlite3 *,const void * zName,int eTextRep,void * pArg,int (* xCompare)(void *,int,const void *,int,const void *))
```

[Разбор связанной реализации](symbols-0608.md#sym-607969)

<a id="sym-603531"></a>

## sqlite3_collation_needed

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6734 · prototype

```
SQLITE_API int sqlite3_collation_needed(sqlite3 *,void *,void (*)(void *,sqlite3 *,int eTextRep,const char *))
```

Комментарий исходника

```
* CAPI3REF: Collation Needed Callbacks
* METHOD: sqlite3
*
* ^To avoid having to register all collation sequences before a database
* can be used, a single callback function may be registered with the
* [database connection] to be invoked whenever an undefined collation
* sequence is required.
*
* ^If the function is registered using the sqlite3_collation_needed() API,
* then it is passed the names of undefined collation sequences as strings
* encoded in UTF-8. ^If sqlite3_collation_needed16() is used,
* the names are passed as UTF-16 in machine native byte order.
* ^A call to either function replaces the existing collation-needed callback.
*
* ^(When the callback is invoked, the first argument passed is a copy
* of the second argument to sqlite3_collation_needed() or
* sqlite3_collation_needed16().  The second argument is the database
* connection.  The third argument is one of [SQLITE_UTF8], [SQLITE_UTF16BE],
* or [SQLITE_UTF16LE], indicating the most desirable form of the collation
* sequence function required.  The fourth parameter is the name of the
* required collation sequence.)^
*
* The callback function should register the desired collation using
* [sqlite3_create_collation()], [sqlite3_create_collation16()], or
* [sqlite3_create_collation_v2()].
```

<a id="sym-603532"></a>

## sqlite3_collation_needed16

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6739 · prototype

```
SQLITE_API int sqlite3_collation_needed16(sqlite3 *,void *,void (*)(void *,sqlite3 *,int eTextRep,const void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-603533"></a>

## sqlite3_activate_cerod

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6750 · prototype

```
SQLITE_API void sqlite3_activate_cerod(const char * zPassPhrase)
```

Комментарий исходника

```
* Specify the activation key for a CEROD database.  Unless
* activated, none of the CEROD routines will work.
```

<a id="sym-603534"></a>

## sqlite3_sleep

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6779 · prototype

```
SQLITE_API int sqlite3_sleep(int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607985)

Комментарий исходника

```
* CAPI3REF: Suspend Execution For A Short Time
*
* The sqlite3_sleep() function causes the current thread to suspend execution
* for at least a number of milliseconds specified in its parameter.
*
* If the operating system does not support sleep requests with
* millisecond time resolution, then the time will be rounded up to
* the nearest second. The number of milliseconds of sleep actually
* requested from the operating system is returned.
*
* ^SQLite implements this interface by calling the xSleep()
* method of the default [sqlite3_vfs] object.  If the xSleep() method
* of the default VFS is not implemented correctly, or not implemented at
* all, then the behavior of sqlite3_sleep() may deviate from the description
* in the previous paragraphs.
*
* If a negative argument is passed to sqlite3_sleep() the results vary by
* VFS and operating system.  Some system treat a negative argument as an
* instruction to sleep forever.  Others understand it to mean do not sleep
* at all. ^In SQLite version 3.42.0 and later, a negative
* argument passed into sqlite3_sleep() is changed to zero before it is relayed
* down into the xSleep method of the VFS.
```

<a id="sym-603535"></a>

## sqlite3_win32_set_directory

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6895 · prototype

```
SQLITE_API int sqlite3_win32_set_directory(unsigned long type,void * zValue)
```

[Разбор связанной реализации](symbols-0606.md#sym-605500)

Комментарий исходника

```
* CAPI3REF: Win32 Specific Interface
*
* These interfaces are available only on Windows.  The
* [sqlite3_win32_set_directory] interface is used to set the value associated
* with the [sqlite3_temp_directory] or [sqlite3_data_directory] variable, to
* zValue, depending on the value of the type parameter.  The zValue parameter
* should be NULL to cause the previous value to be freed via [sqlite3_free];
* a non-NULL value will be copied into memory obtained from [sqlite3_malloc]
* prior to being used.  The [sqlite3_win32_set_directory] interface returns
* [SQLITE_OK] to indicate success, [SQLITE_ERROR] if the type is unsupported,
* or [SQLITE_NOMEM] if memory could not be allocated.  The value of the
* [sqlite3_data_directory] variable is intended to act as a replacement for
* the current directory on the sub-platforms of Win32 where that concept is
* not present, e.g. WinRT and UWP.  The [sqlite3_win32_set_directory8] and
* [sqlite3_win32_set_directory16] interfaces behave exactly the same as the
* sqlite3_win32_set_directory interface except the string parameter must be
* UTF-8 or UTF-16, respectively.
```

<a id="sym-603536"></a>

## sqlite3_win32_set_directory8

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6899 · prototype

```
SQLITE_API int sqlite3_win32_set_directory8(unsigned long type,const char * zValue)
```

[Разбор связанной реализации](symbols-0606.md#sym-605498)

<a id="sym-603537"></a>

## sqlite3_win32_set_directory16

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6900 · prototype

```
SQLITE_API int sqlite3_win32_set_directory16(unsigned long type,const void * zValue)
```

[Разбор связанной реализации](symbols-0606.md#sym-605499)

<a id="sym-603538"></a>

## sqlite3_get_autocommit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6933 · prototype

```
SQLITE_API int sqlite3_get_autocommit(sqlite3 *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607975)

Комментарий исходника

```
* CAPI3REF: Test For Auto-Commit Mode
* KEYWORDS: {autocommit mode}
* METHOD: sqlite3
*
* ^The sqlite3_get_autocommit() interface returns non-zero or
* zero if the given database connection is or is not in autocommit mode,
* respectively.  ^Autocommit mode is on by default.
* ^Autocommit mode is disabled by a [BEGIN] statement.
* ^Autocommit mode is re-enabled by a [COMMIT] or [ROLLBACK].
*
* If certain kinds of errors occur on a statement within a multi-statement
* transaction (errors including [SQLITE_FULL], [SQLITE_IOERR],
* [SQLITE_NOMEM], [SQLITE_BUSY], and [SQLITE_INTERRUPT]) then the
* transaction might be rolled back automatically.  The only way to
* find out whether SQLite automatically rolled back the transaction after
* an error is to use this function.
*
* If another thread changes the autocommit status of the database
* connection while this routine is running, then the return value
* is undefined.
```

<a id="sym-603539"></a>

## sqlite3_db_handle

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6946 · prototype

```
SQLITE_API sqlite3 * sqlite3_db_handle(sqlite3_stmt *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606599)

Комментарий исходника

```
* CAPI3REF: Find The Database Handle Of A Prepared Statement
* METHOD: sqlite3_stmt
*
* ^The sqlite3_db_handle interface returns the [database connection] handle
* to which a [prepared statement] belongs.  ^The [database connection]
* returned by sqlite3_db_handle is the same [database connection]
* that was the first argument
* to the [sqlite3_prepare_v2()] call (or its variants) that was used to
* create the statement in the first place.
```

<a id="sym-603540"></a>

## sqlite3_db_name

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 6968 · prototype

```
SQLITE_API const char * sqlite3_db_name(sqlite3 * db,int N)
```

[Разбор связанной реализации](symbols-0609.md#sym-608001)

Комментарий исходника

```
* CAPI3REF: Return The Schema Name For A Database Connection
* METHOD: sqlite3
*
* ^The sqlite3_db_name(D,N) interface returns a pointer to the schema name
* for the N-th database on database connection D, or a NULL pointer of N is
* out of range.  An N value of 0 means the main database file.  An N of 1 is
* the "temp" schema.  Larger values of N correspond to various ATTACH-ed
* databases.
*
* Space to hold the string that is returned by sqlite3_db_name() is managed
* by SQLite itself.  The string might be deallocated by any operation that
* changes the schema, including [ATTACH] or [DETACH] or calls to
* [sqlite3_serialize()] or [sqlite3_deserialize()], even operations that
* occur on a different thread.  Applications that need to
* remember the string long-term should make their own copy.  Applications that
* are accessing the same database connection simultaneously on multiple
* threads should mutex-protect calls to this API and should make their own
* private copy of the result prior to releasing the mutex.
```

<a id="sym-603541"></a>

## sqlite3_db_filename

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 7000 · prototype

```
SQLITE_API sqlite3_filename sqlite3_db_filename(sqlite3 * db,const char * zDbName)
```

Комментарий исходника

```
* CAPI3REF: Return The Filename For A Database Connection
* METHOD: sqlite3
*
* ^The sqlite3_db_filename(D,N) interface returns a pointer to the filename
* associated with database N of connection D.
* ^If there is no attached database N on the database
* connection D, or if database N is a temporary or in-memory database, then
* this function will return either a NULL pointer or an empty string.
*
* ^The string value returned by this routine is owned and managed by
* the database connection.  ^The value will be valid until the database N
* is [DETACH]-ed or until the database connection closes.
*
* ^The filename returned by this function is the output of the
* xFullPathname method of the [VFS].  ^In other words, the filename
* will be an absolute pathname, even if the filename used
* to open the database originally was a URI or relative pathname.
*
* If the filename pointer returned by this routine is not NULL, then it
* can be used as the filename input parameter to these routines:
* <ul>
* <li> [sqlite3_uri_parameter()]
* <li> [sqlite3_uri_boolean()]
* <li> [sqlite3_uri_int64()]
* <li> [sqlite3_filename_database()]
* <li> [sqlite3_filename_journal()]
* <li> [sqlite3_filename_wal()]
* </ul>
```

<a id="sym-603542"></a>

## sqlite3_db_readonly

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 7010 · prototype

```
SQLITE_API int sqlite3_db_readonly(sqlite3 * db,const char * zDbName)
```

[Разбор связанной реализации](symbols-0609.md#sym-608003)

Комментарий исходника

```
* CAPI3REF: Determine if a database is read-only
* METHOD: sqlite3
*
* ^The sqlite3_db_readonly(D,N) interface returns 1 if the database N
* of connection D is read-only, 0 if it is read/write, or -1 if N is not
* the name of a database on connection D.
```

<a id="sym-603543"></a>

## sqlite3_txn_state

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 7028 · prototype

```
SQLITE_API int sqlite3_txn_state(sqlite3 *,const char * zSchema)
```

[Разбор связанной реализации](symbols-0608.md#sym-607915)

Комментарий исходника

```
* CAPI3REF: Determine the transaction state of a database
* METHOD: sqlite3
*
* ^The sqlite3_txn_state(D,S) interface returns the current
* [transaction state] of schema S in database connection D.  ^If S is NULL,
* then the highest transaction state of any schema on database connection D
* is returned.  Transaction states are (in order of lowest to highest):
* <ol>
* <li value="0"> SQLITE_TXN_NONE
* <li value="1"> SQLITE_TXN_READ
* <li value="2"> SQLITE_TXN_WRITE
* </ol>
* ^If the S argument to sqlite3_txn_state(D,S) is not the name of
* a valid schema, then -1 is returned.
```

<a id="sym-603544"></a>

## sqlite3_next_stmt

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 7077 · prototype

```
SQLITE_API sqlite3_stmt * sqlite3_next_stmt(sqlite3 * pDb,sqlite3_stmt * pStmt)
```

[Разбор связанной реализации](symbols-0607.md#sym-606604)

Комментарий исходника

```
* CAPI3REF: Find the next prepared statement
* METHOD: sqlite3
*
* ^This interface returns a pointer to the next [prepared statement] after
* pStmt associated with the [database connection] pDb.  ^If pStmt is NULL
* then this interface returns a pointer to the first prepared statement
* associated with the database connection pDb.  ^If no prepared statement
* satisfies the conditions of this routine, it returns NULL.
*
* The [database connection] pointer D in a call to
* [sqlite3_next_stmt(D,S)] must refer to an open database
* connection and in particular must not be a NULL pointer.
```

<a id="sym-603545"></a>

## sqlite3_commit_hook

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 7126 · prototype

```
SQLITE_API void * sqlite3_commit_hook(sqlite3 *,int (*)(void *),void *)
```

Комментарий исходника

```
* CAPI3REF: Commit And Rollback Notification Callbacks
* METHOD: sqlite3
*
* ^The sqlite3_commit_hook() interface registers a callback
* function to be invoked whenever a transaction is [COMMIT | committed].
* ^Any callback set by a previous call to sqlite3_commit_hook()
* for the same database connection is overridden.
* ^The sqlite3_rollback_hook() interface registers a callback
* function to be invoked whenever a transaction is [ROLLBACK | rolled back].
* ^Any callback set by a previous call to sqlite3_rollback_hook()
* for the same database connection is overridden.
* ^The pArg argument is passed through to the callback.
* ^If the callback on a commit hook function returns non-zero,
* then the commit is converted into a rollback.
*
* ^The sqlite3_commit_hook(D,C,P) and sqlite3_rollback_hook(D,C,P) functions
* return the P argument from the previous call of the same function
* on the same [database connection] D, or NULL for
* the first call for each function on D.
*
* The commit and rollback hook callbacks are not reentrant.
* The callback implementation must not do anything that will modify
* the database connection that invoked the callback.  Any actions
* to modify the database connection must be deferred until after the
* completion of the [sqlite3_step()] call that triggered the commit
* or rollback hook in the first place.
* Note that running any other SQL statements, including SELECT statements,
* or merely calling [sqlite3_prepare_v2()] and [sqlite3_step()] will modify
* the database connections for the meaning of "modify" in this paragraph.
*
* ^Registering a NULL function disables the callback.
*
* ^When the commit hook callback routine returns zero, the [COMMIT]
* operation is allowed to continue normally.  ^If the commit hook
* returns non-zero, then the [COMMIT] is converted into a [ROLLBACK].
* ^The rollback hook is invoked on a rollback that results from a commit
* hook returning non-zero, just as it would be with any other rollback.
*
* ^For the purposes of this API, a transaction is said to have been
* rolled back if an explicit "ROLLBACK" statement is executed, or
* an error or constraint causes an implicit rollback to occur.
* ^The rollback callback is not invoked if a transaction is
* automatically rolled back because the database connection is closed.
*
* See also the [sqlite3_update_hook()] interface.
```

<a id="sym-603546"></a>

## sqlite3_rollback_hook

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 7127 · prototype

```
SQLITE_API void * sqlite3_rollback_hook(sqlite3 *,void (*)(void *),void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-603547"></a>

## sqlite3_autovacuum_pages

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 7187 · prototype

```
SQLITE_API int sqlite3_autovacuum_pages(sqlite3 * db,unsigned int (*)(void *,const char *,unsigned int,unsigned int,unsigned int),void *,void (*)(void *))
```

Комментарий исходника

```
* CAPI3REF: Autovacuum Compaction Amount Callback
* METHOD: sqlite3
*
* ^The sqlite3_autovacuum_pages(D,C,P,X) interface registers a callback
* function C that is invoked prior to each autovacuum of the database
* file.  ^The callback is passed a copy of the generic data pointer (P),
* the schema-name of the attached database that is being autovacuumed,
* the size of the database file in pages, the number of free pages,
* and the number of bytes per page, respectively.  The callback should
* return the number of free pages that should be removed by the
* autovacuum.  ^If the callback returns zero, then no autovacuum happens.
* ^If the value returned is greater than or equal to the number of
* free pages, then a complete autovacuum happens.
*
* <p>^If there are multiple ATTACH-ed database files that are being
* modified as part of a transaction commit, then the autovacuum pages
* callback is invoked separately for each file.
*
* <p><b>The callback is not reentrant.</b> The callback function should
* not attempt to invoke any other SQLite interface.  If it does, bad
* things may happen, including segmentation faults and corrupt database
* files.  The callback function should be a simple function that
* does some arithmetic on its input parameters and returns a result.
*
* ^The X parameter to sqlite3_autovacuum_pages(D,C,P,X) is an optional
* destructor for the P parameter.  ^If X is not NULL, then X(P) is
* invoked whenever the database connection closes or when the callback
* is overwritten by another invocation of sqlite3_autovacuum_pages().
*
* <p>^There is only one autovacuum pages callback per database connection.
* ^Each call to the sqlite3_autovacuum_pages() interface overrides all
* previous invocations for that database connection.  ^If the callback
* argument (C) to sqlite3_autovacuum_pages(D,C,P,X) is a NULL pointer,
* then the autovacuum steps callback is canceled.  The return value
* from sqlite3_autovacuum_pages() is normally SQLITE_OK, but might
* be some other error code if something goes wrong.  The current
* implementation will only return SQLITE_OK or SQLITE_MISUSE, but other
* return codes might be added in future releases.
*
* <p>If no autovacuum pages callback is specified (the usual case) or
* a NULL pointer is provided for the callback,
* then the default behavior is to vacuum all free pages.  So, in other
* words, the default behavior is the same as if the callback function
* were something like this:
*
* <blockquote><pre>
* &nbsp;   unsigned int demonstration_autovac_pages_callback(
* &nbsp;     void *pClientData,
* &nbsp;     const char *zSchema,
* &nbsp;     unsigned int nDbPage,
* &nbsp;     unsigned int nFreePage,
* &nbsp;     unsigned int nBytePerPage
* &nbsp;   ){
* &nbsp;     return nFreePage;
* &nbsp;   }
* </pre></blockquote>
```

<a id="sym-603548"></a>

## sqlite3_update_hook

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 7250 · prototype

```
SQLITE_API void * sqlite3_update_hook(sqlite3 *,void (*)(void *,int,char const *,char const *,sqlite3_int64),void *)
```

Комментарий исходника

```
* CAPI3REF: Data Change Notification Callbacks
* METHOD: sqlite3
*
* ^The sqlite3_update_hook() interface registers a callback function
* with the [database connection] identified by the first argument
* to be invoked whenever a row is updated, inserted or deleted in
* a [rowid table].
* ^Any callback set by a previous call to this function
* for the same database connection is overridden.
*
* ^The second argument is a pointer to the function to invoke when a
* row is updated, inserted or deleted in a rowid table.
* ^The first argument to the callback is a copy of the third argument
* to sqlite3_update_hook().
* ^The second callback argument is one of [SQLITE_INSERT], [SQLITE_DELETE],
* or [SQLITE_UPDATE], depending on the operation that caused the callback
* to be invoked.
* ^The third and fourth arguments to the callback contain pointers to the
* database and table name containing the affected row.
* ^The final callback parameter is the [rowid] of the row.
* ^In the case of an update, this is the [rowid] after the update takes place.
*
* ^(The update hook is not invoked when internal system tables are
* modified (i.e. sqlite_sequence).)^
* ^The update hook is not invoked when [WITHOUT ROWID] tables are modified.
*
* ^In the current implementation, the update hook
* is not invoked when conflicting rows are deleted because of an
* [ON CONFLICT | ON CONFLICT REPLACE] clause.  ^Nor is the update hook
* invoked when rows are deleted using the [truncate optimization].
* The exceptions defined in this paragraph might change in a future
* release of SQLite.
*
* Whether the update hook is invoked before or after the
* corresponding change is currently unspecified and may differ
* depending on the type of change. Do not rely on the order of the
* hook call with regards to the final result of the operation which
* triggers the hook.
*
* The update hook implementation must not do anything that will modify
* the database connection that invoked the update hook.  Any actions
* to modify the database connection must be deferred until after the
* completion of the [sqlite3_step()] call that triggered the update hook.
* Note that [sqlite3_prepare_v2()] and [sqlite3_step()] both modify their
* database connections for the meaning of "modify" in this paragraph.
*
* ^The sqlite3_update_hook(D,C,P) function
* returns the P argument from the previous call
* on the same [database connection] D, or NULL for
* the first call on D.
*
* See also the [sqlite3_commit_hook()], [sqlite3_rollback_hook()],
* and [sqlite3_preupdate_hook()] interfaces.
```

<a id="sym-603549"></a>

## sqlite3_enable_shared_cache

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 7300 · prototype

```
SQLITE_API int sqlite3_enable_shared_cache(int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606016)

Комментарий исходника

```
* CAPI3REF: Enable Or Disable Shared Pager Cache
*
* ^(This routine enables or disables the sharing of the database cache
* and schema data structures between [database connection | connections]
* to the same database. Sharing is enabled if the argument is true
* and disabled if the argument is false.)^
*
* This interface is omitted if SQLite is compiled with
* [-DSQLITE_OMIT_SHARED_CACHE].  The [-DSQLITE_OMIT_SHARED_CACHE]
* compile-time option is recommended because the
* [use of shared cache mode is discouraged].
*
* ^Cache sharing is enabled and disabled for an entire process.
* This is a change as of SQLite [version 3.5.0] ([dateof:3.5.0]).
* In prior versions of SQLite,
* sharing was enabled or disabled for each thread separately.
*
* ^(The cache sharing mode set by this interface effects all subsequent
* calls to [sqlite3_open()], [sqlite3_open_v2()], and [sqlite3_open16()].
* Existing database connections continue to use the sharing mode
* that was in effect at the time they were opened.)^
*
* ^(This routine returns [SQLITE_OK] if shared cache was enabled or disabled
* successfully.  An [error code] is returned otherwise.)^
*
* ^Shared cache is disabled by default. It is recommended that it stay
* that way.  In other words, do not use this routine.  This interface
* continues to be provided for historical compatibility, but its use is
* discouraged.  Any use of shared cache is discouraged.  If shared cache
* must be used, it is recommended that shared cache only be enabled for
* individual database connections using the [sqlite3_open_v2()] interface
* with the [SQLITE_OPEN_SHAREDCACHE] flag.
*
* Note: This method is disabled on MacOS X 10.7 and iOS version 5.0
* and will always return SQLITE_MISUSE. On those systems,
* shared cache mode should be enabled per-database connection via
* [sqlite3_open_v2()] with [SQLITE_OPEN_SHAREDCACHE].
*
* This interface is threadsafe on processors where writing a
* 32-bit integer is atomic.
*
* See Also:  [SQLite Shared-Cache Mode]
```

<a id="sym-603550"></a>

## sqlite3_release_memory

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 7316 · prototype

```
SQLITE_API int sqlite3_release_memory(int)
```

[Разбор связанной реализации](symbols-0606.md#sym-605028)

Комментарий исходника

```
* CAPI3REF: Attempt To Free Heap Memory
*
* ^The sqlite3_release_memory() interface attempts to free N bytes
* of heap memory by deallocating non-essential memory allocations
* held by the database library.   Memory used to cache database
* pages to improve performance is an example of non-essential memory.
* ^sqlite3_release_memory() returns the number of bytes actually freed,
* which might be more or less than the amount requested.
* ^The sqlite3_release_memory() routine is a no-op returning zero
* if SQLite is not compiled with [SQLITE_ENABLE_MEMORY_MANAGEMENT].
*
* See also: [sqlite3_db_release_memory()]
```

<a id="sym-603551"></a>

## sqlite3_db_release_memory

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 7330 · prototype

```
SQLITE_API int sqlite3_db_release_memory(sqlite3 *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607897)

Комментарий исходника

```
* CAPI3REF: Free Memory Used By A Database Connection
* METHOD: sqlite3
*
* ^The sqlite3_db_release_memory(D) interface attempts to free as much heap
* memory as possible from database connection D. Unlike the
* [sqlite3_release_memory()] interface, this interface is in effect even
* when the [SQLITE_ENABLE_MEMORY_MANAGEMENT] compile-time option is
* omitted.
*
* See also: [sqlite3_release_memory()]
```

<a id="sym-603552"></a>

## sqlite3_soft_heap_limit64

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 7396 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_soft_heap_limit64(sqlite3_int64 N)
```

[Разбор связанной реализации](symbols-0606.md#sym-605031)

Комментарий исходника

```
* CAPI3REF: Impose A Limit On Heap Size
*
* These interfaces impose limits on the amount of heap memory that will be
* by all database connections within a single process.
*
* ^The sqlite3_soft_heap_limit64() interface sets and/or queries the
* soft limit on the amount of heap memory that may be allocated by SQLite.
* ^SQLite strives to keep heap memory utilization below the soft heap
* limit by reducing the number of pages held in the page cache
* as heap memory usages approaches the limit.
* ^The soft heap limit is "soft" because even though SQLite strives to stay
* below the limit, it will exceed the limit rather than generate
* an [SQLITE_NOMEM] error.  In other words, the soft heap limit
* is advisory only.
*
* ^The sqlite3_hard_heap_limit64(N) interface sets a hard upper bound of
* N bytes on the amount of memory that will be allocated.  ^The
* sqlite3_hard_heap_limit64(N) interface is similar to
* sqlite3_soft_heap_limit64(N) except that memory allocations will fail
* when the hard heap limit is reached.
*
* ^The return value from both sqlite3_soft_heap_limit64() and
* sqlite3_hard_heap_limit64() is the size of
* the heap limit prior to the call, or negative in the case of an
* error.  ^If the argument N is negative
* then no change is made to the heap limit.  Hence, the current
* size of heap limits can be determined by invoking
* sqlite3_soft_heap_limit64(-1) or sqlite3_hard_heap_limit(-1).
*
* ^Setting the heap limits to zero disables the heap limiter mechanism.
*
* ^The soft heap limit may not be greater than the hard heap limit.
* ^If the hard heap limit is enabled and if sqlite3_soft_heap_limit(N)
* is invoked with a value of N that is greater than the hard heap limit,
* the soft heap limit is set to the value of the hard heap limit.
* ^The soft heap limit is automatically enabled whenever the hard heap
* limit is enabled. ^When sqlite3_hard_heap_limit64(N) is invoked and
* the soft heap limit is outside the range of 1..N, then the soft heap
* limit is set to N.  ^Invoking sqlite3_soft_heap_limit64(0) when the
* hard heap limit is enabled makes the soft heap limit equal to the
* hard heap limit.
*
* The memory allocation limits can also be adjusted using
* [PRAGMA soft_heap_limit] and [PRAGMA hard_heap_limit].
*
* ^(The heap limits are not enforced in the current implementation
* if one or more of following conditions are true:
*
* <ul>
* <li> The limit value is set to zero.
* <li> Memory accounting is disabled using a combination of the
*      [sqlite3_config]([SQLITE_CONFIG_MEMSTATUS],...) start-time option and
*      the [SQLITE_DEFAULT_MEMSTATUS] compile-time option.
* <li> An alternative page cache implementation is specified using
*      [sqlite3_config]([SQLITE_CONFIG_PCACHE2],...).
* <li> The page cache allocates from its own memory pool supplied
*      by [sqlite3_config]([SQLITE_CONFIG_PAGECACHE],...) rather than
*      from the heap.
* </ul>)^
*
* The circumstances under which SQLite will enforce the heap limits may
* changes in future releases of SQLite.
```

<a id="sym-603553"></a>

## sqlite3_hard_heap_limit64

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 7397 · prototype

```
SQLITE_API sqlite3_int64 sqlite3_hard_heap_limit64(sqlite3_int64 N)
```

[Разбор связанной реализации](symbols-0606.md#sym-605033)

<a id="sym-603554"></a>

## sqlite3_soft_heap_limit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 7408 · prototype

```
SQLITE_API SQLITE_DEPRECATED void sqlite3_soft_heap_limit(int N)
```

Комментарий исходника

```
* CAPI3REF: Deprecated Soft Heap Limit Interface
* DEPRECATED
*
* This is a deprecated version of the [sqlite3_soft_heap_limit64()]
* interface.  This routine is provided for historical compatibility
* only.  All new applications should use the
* [sqlite3_soft_heap_limit64()] interface rather than this one.
```

<a id="sym-603555"></a>

## sqlite3_table_column_metadata

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 7480 · prototype

```
SQLITE_API int sqlite3_table_column_metadata(sqlite3 * db,const char * zDbName,const char * zTableName,const char * zColumnName,char const ** pzDataType,char const ** pzCollSeq,int * pNotNull,int * pPrimaryKey,int * pAutoinc)
```

[Разбор связанной реализации](symbols-0608.md#sym-607984)

Комментарий исходника

```
* CAPI3REF: Extract Metadata About A Column Of A Table
* METHOD: sqlite3
*
* ^(The sqlite3_table_column_metadata(X,D,T,C,....) routine returns
* information about column C of table T in database D
* on [database connection] X.)^  ^The sqlite3_table_column_metadata()
* interface returns SQLITE_OK and fills in the non-NULL pointers in
* the final five arguments with appropriate values if the specified
* column exists.  ^The sqlite3_table_column_metadata() interface returns
* SQLITE_ERROR if the specified column does not exist.
* ^If the column-name parameter to sqlite3_table_column_metadata() is a
* NULL pointer, then this routine simply checks for the existence of the
* table and returns SQLITE_OK if the table exists and SQLITE_ERROR if it
* does not.  If the table name parameter T in a call to
* sqlite3_table_column_metadata(X,D,T,C,...) is NULL then the result is
* undefined behavior.
*
* ^The column is identified by the second, third and fourth parameters to
* this function. ^(The second parameter is either the name of the database
* (i.e. "main", "temp", or an attached database) containing the specified
* table or NULL.)^ ^If it is NULL, then all attached databases are searched
* for the table using the same algorithm used by the database engine to
* resolve unqualified table references.
*
* ^The third and fourth parameters to this function are the table and column
* name of the desired column, respectively.
*
* ^Metadata is returned by writing to the memory locations passed as the 5th
* and subsequent parameters to this function. ^Any of these arguments may be
* NULL, in which case the corresponding element of metadata is omitted.
*
* ^(<blockquote>
* <table border="1">
* <tr><th> Parameter <th> Output<br>Type <th>  Description
*
* <tr><td> 5th <td> const char* <td> Data type
* <tr><td> 6th <td> const char* <td> Name of default collation sequence
* <tr><td> 7th <td> int         <td> True if column has a NOT NULL constraint
* <tr><td> 8th <td> int         <td> True if column is part of the PRIMARY KEY
* <tr><td> 9th <td> int         <td> True if column is [AUTOINCREMENT]
* </table>
* </blockquote>)^
*
* ^The memory pointed to by the character pointers returned for the
* declaration type and collation sequence is valid until the next
* call to any SQLite API function.
*
* ^If the specified table is actually a view, an [error code] is returned.
*
* ^If the specified column is "rowid", "oid" or "_rowid_" and the table
* is not a [WITHOUT ROWID] table and an
* [INTEGER PRIMARY KEY] column has been explicitly declared, then the output
* parameters are set for the explicitly declared column. ^(If there is no
* [INTEGER PRIMARY KEY] column, then the outputs
* for the [rowid] are set as follows:
*
* <pre>
*     data type: "INTEGER"
*     collation sequence: "BINARY"
*     not null: 0
*     primary key: 1
*     auto increment: 0
* </pre>)^
*
* ^This function causes all database schemas to be read from disk and
* parsed, if that has not already been done, and returns an error if
* any errors are encountered while loading the schema.
```

<a id="sym-603556"></a>

## sqlite3_load_extension

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 7536 · prototype

```
SQLITE_API int sqlite3_load_extension(sqlite3 * db,const char * zFile,const char * zProc,char ** pzErrMsg)
```

[Разбор связанной реализации](symbols-0608.md#sym-607336)

Комментарий исходника

```
* CAPI3REF: Load An Extension
* METHOD: sqlite3
*
* ^This interface loads an SQLite extension library from the named file.
*
* ^The sqlite3_load_extension() interface attempts to load an
* [SQLite extension] library contained in the file zFile.  If
* the file cannot be loaded directly, attempts are made to load
* with various operating-system specific extensions added.
* So for example, if "samplelib" cannot be loaded, then names like
* "samplelib.so" or "samplelib.dylib" or "samplelib.dll" might
* be tried also.
*
* ^The entry point is zProc.
* ^(zProc may be 0, in which case SQLite will try to come up with an
* entry point name on its own.  It first tries "sqlite3_extension_init".
* If that does not work, it constructs a name "sqlite3_X_init" where the
* X is consists of the lower-case equivalent of all ASCII alphabetic
* characters in the filename from the last "/" to the first following
* "." and omitting any initial "lib".)^
* ^The sqlite3_load_extension() interface returns
* [SQLITE_OK] on success and [SQLITE_ERROR] if something goes wrong.
* ^If an error occurs and pzErrMsg is not 0, then the
* [sqlite3_load_extension()] interface shall attempt to
* fill *pzErrMsg with error message text stored in memory
* obtained from [sqlite3_malloc()]. The calling function
* should free this memory by calling [sqlite3_free()].
*
* ^Extension loading must be enabled using
* [sqlite3_enable_load_extension()] or
* [sqlite3_db_config](db,[SQLITE_DBCONFIG_ENABLE_LOAD_EXTENSION],1,NULL)
* prior to calling this API,
* otherwise an error will be returned.
*
* <b>Security warning:</b> It is recommended that the
* [SQLITE_DBCONFIG_ENABLE_LOAD_EXTENSION] method be used to enable only this
* interface.  The use of the [sqlite3_enable_load_extension()] interface
* should be avoided.  This will keep the SQL function [load_extension()]
* disabled and prevent SQL injections from giving attackers
* access to extension loading capabilities.
*
* See also the [load_extension() SQL function].
```

<a id="sym-603557"></a>

## sqlite3_enable_load_extension

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 7568 · prototype

```
SQLITE_API int sqlite3_enable_load_extension(sqlite3 * db,int onoff)
```

[Разбор связанной реализации](symbols-0608.md#sym-607338)

Комментарий исходника

```
* CAPI3REF: Enable Or Disable Extension Loading
* METHOD: sqlite3
*
* ^So as not to open security holes in older applications that are
* unprepared to deal with [extension loading], and as a means of disabling
* [extension loading] while evaluating user-entered SQL, the following API
* is provided to turn the [sqlite3_load_extension()] mechanism on and off.
*
* ^Extension loading is off by default.
* ^Call the sqlite3_enable_load_extension() routine with onoff==1
* to turn extension loading on and call it with onoff==0 to turn
* it back off again.
*
* ^This interface enables or disables both the C-API
* [sqlite3_load_extension()] and the SQL function [load_extension()].
* ^(Use [sqlite3_db_config](db,[SQLITE_DBCONFIG_ENABLE_LOAD_EXTENSION],..)
* to enable or disable only the C-API.)^
*
* <b>Security warning:</b> It is recommended that extension loading
* be enabled using the [SQLITE_DBCONFIG_ENABLE_LOAD_EXTENSION] method
* rather than this interface, so the [load_extension()] SQL function
* remains disabled. This will prevent SQL injections from giving attackers
* access to extension loading capabilities.
```

<a id="sym-603558"></a>

## sqlite3_auto_extension

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 7606 · prototype

```
SQLITE_API int sqlite3_auto_extension(void (* xEntryPoint)(void))
```

Комментарий исходника

```
* CAPI3REF: Automatically Load Statically Linked Extensions
*
* ^This interface causes the xEntryPoint() function to be invoked for
* each new [database connection] that is created.  The idea here is that
* xEntryPoint() is the entry point for a statically linked [SQLite extension]
* that is to be automatically loaded into all new database connections.
*
* ^(Even though the function prototype shows that xEntryPoint() takes
* no arguments and returns void, SQLite invokes xEntryPoint() with three
* arguments and expects an integer result as if the signature of the
* entry point where as follows:
*
* <blockquote><pre>
* &nbsp;  int xEntryPoint(
* &nbsp;    sqlite3 *db,
* &nbsp;    const char **pzErrMsg,
* &nbsp;    const struct sqlite3_api_routines *pThunk
* &nbsp;  );
* </pre></blockquote>)^
*
* If the xEntryPoint routine encounters an error, it should make *pzErrMsg
* point to an appropriate error message (obtained from [sqlite3_mprintf()])
* and return an appropriate [error code].  ^SQLite ensures that *pzErrMsg
* is NULL before calling the xEntryPoint().  ^SQLite will invoke
* [sqlite3_free()] on *pzErrMsg after xEntryPoint() returns.  ^If any
* xEntryPoint() returns an error, the [sqlite3_open()], [sqlite3_open16()],
* or [sqlite3_open_v2()] call that provoked the xEntryPoint() will fail.
*
* ^Calling sqlite3_auto_extension(X) with an entry point X that is already
* on the list of automatic extensions is a harmless no-op. ^No entry point
* will be called more than once for each database connection that is opened.
*
* See also: [sqlite3_reset_auto_extension()]
* and [sqlite3_cancel_auto_extension()]
```

<a id="sym-603559"></a>

## sqlite3_cancel_auto_extension

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 7618 · prototype

```
SQLITE_API int sqlite3_cancel_auto_extension(void (* xEntryPoint)(void))
```

Комментарий исходника

```
* CAPI3REF: Cancel Automatic Extension Loading
*
* ^The [sqlite3_cancel_auto_extension(X)] interface unregisters the
* initialization routine X that was registered using a prior call to
* [sqlite3_auto_extension(X)].  ^The [sqlite3_cancel_auto_extension(X)]
* routine returns 1 if initialization routine X was successfully
* unregistered and it returns 0 if X was not on the list of initialization
* routines.
```

<a id="sym-603560"></a>

## sqlite3_reset_auto_extension

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 7626 · prototype

```
SQLITE_API void sqlite3_reset_auto_extension(void)
```

[Разбор связанной реализации](symbols-0608.md#sym-607341)

Комментарий исходника

```
* CAPI3REF: Reset Automatic Extension Loading
*
* ^This interface disables all automatic extensions previously
* registered using [sqlite3_auto_extension()].
```

<a id="sym-603561"></a>

## sqlite3_create_module

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 7929 · prototype

```
SQLITE_API int sqlite3_create_module(sqlite3 * db,const char * zName,const sqlite3_module * p,void * pClientData)
```

[Разбор связанной реализации](symbols-0608.md#sym-607557)

Комментарий исходника

```
* CAPI3REF: Register A Virtual Table Implementation
* METHOD: sqlite3
*
* ^These routines are used to register a new [virtual table module] name.
* ^Module names must be registered before
* creating a new [virtual table] using the module and before using a
* preexisting [virtual table] for the module.
*
* ^The module name is registered on the [database connection] specified
* by the first parameter.  ^The name of the module is given by the
* second parameter.  ^The third parameter is a pointer to
* the implementation of the [virtual table module].   ^The fourth
* parameter is an arbitrary client data pointer that is passed through
* into the [xCreate] and [xConnect] methods of the virtual table module
* when a new virtual table is be being created or reinitialized.
*
* ^The sqlite3_create_module_v2() interface has a fifth parameter which
* is a pointer to a destructor for the pClientData.  ^SQLite will
* invoke the destructor function (if it is not NULL) when SQLite
* no longer needs the pClientData pointer.  ^The destructor will also
* be invoked if the call to sqlite3_create_module_v2() fails.
* ^The sqlite3_create_module()
* interface is equivalent to sqlite3_create_module_v2() with a NULL
* destructor.
*
* ^If the third parameter (the pointer to the sqlite3_module object) is
* NULL then no new module is created and any existing modules with the
* same name are dropped.
*
* See also: [sqlite3_drop_modules()]
```

<a id="sym-603562"></a>

## sqlite3_create_module_v2

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 7935 · prototype

```
SQLITE_API int sqlite3_create_module_v2(sqlite3 * db,const char * zName,const sqlite3_module * p,void * pClientData,void (* xDestroy)(void *))
```

[Разбор связанной реализации](symbols-0608.md#sym-607558)

<a id="sym-603563"></a>

## sqlite3_drop_modules

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 7955 · prototype

```
SQLITE_API int sqlite3_drop_modules(sqlite3 * db,const char ** azKeep)
```

[Разбор связанной реализации](symbols-0608.md#sym-607559)

Комментарий исходника

```
* CAPI3REF: Remove Unnecessary Virtual Table Implementations
* METHOD: sqlite3
*
* ^The sqlite3_drop_modules(D,L) interface removes all virtual
* table modules from database connection D except those named on list L.
* The L parameter must be either NULL or a pointer to an array of pointers
* to strings where the array is terminated by a single NULL pointer.
* ^If the L parameter is NULL, then all virtual table modules are removed.
*
* See also: [sqlite3_create_module()]
```

<a id="sym-603564"></a>

## sqlite3_declare_vtab

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8015 · prototype

```
SQLITE_API int sqlite3_declare_vtab(sqlite3 *,const char * zSQL)
```

[Разбор связанной реализации](symbols-0608.md#sym-607579)

Комментарий исходника

```
* CAPI3REF: Declare The Schema Of A Virtual Table
*
* ^The [xCreate] and [xConnect] methods of a
* [virtual table module] call this interface
* to declare the format (the names and datatypes of the columns) of
* the virtual tables they implement.
```

<a id="sym-603565"></a>

## sqlite3_overload_function

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8034 · prototype

```
SQLITE_API int sqlite3_overload_function(sqlite3 *,const char * zFuncName,int nArg)
```

[Разбор связанной реализации](symbols-0608.md#sym-607936)

Комментарий исходника

```
* CAPI3REF: Overload A Function For A Virtual Table
* METHOD: sqlite3
*
* ^(Virtual tables can provide alternative implementations of functions
* using the [xFindFunction] method of the [virtual table module].
* But global versions of those functions
* must exist in order to be overloaded.)^
*
* ^(This API makes sure a global version of a function with a particular
* name and number of parameters exists.  If no such function exists
* before this API is called, a new function is created.)^  ^The implementation
* of the new function always causes an exception to be thrown.  So
* the new function is not good for anything by itself.  Its only
* purpose is to be a placeholder function that can be overloaded
* by a [virtual table].
```

<a id="sym-603566"></a>

## sqlite3_blob_open

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8133 · prototype

```
SQLITE_API int sqlite3_blob_open(sqlite3 *,const char * zDb,const char * zTable,const char * zColumn,sqlite3_int64 iRow,int flags,sqlite3_blob ** ppBlob)
```

Комментарий исходника

```
* CAPI3REF: Open A BLOB For Incremental I/O
* METHOD: sqlite3
* CONSTRUCTOR: sqlite3_blob
*
* ^(This interfaces opens a [BLOB handle | handle] to the BLOB located
* in row iRow, column zColumn, table zTable in database zDb;
* in other words, the same BLOB that would be selected by:
*
* <pre>
*     SELECT zColumn FROM zDb.zTable WHERE [rowid] = iRow;
* </pre>)^
*
* ^(Parameter zDb is not the filename that contains the database, but
* rather the symbolic name of the database. For attached databases, this is
* the name that appears after the AS keyword in the [ATTACH] statement.
* For the main database file, the database name is "main". For TEMP
* tables, the database name is "temp".)^
*
* ^If the flags parameter is non-zero, then the BLOB is opened for read
* and write access. ^If the flags parameter is zero, the BLOB is opened for
* read-only access.
*
* ^(On success, [SQLITE_OK] is returned and the new [BLOB handle] is stored
* in *ppBlob. Otherwise an [error code] is returned and, unless the error
* code is SQLITE_MISUSE, *ppBlob is set to NULL.)^ ^This means that, provided
* the API is not misused, it is always safe to call [sqlite3_blob_close()]
* on *ppBlob after this function it returns.
*
* This function fails with SQLITE_ERROR if any of the following are true:
* <ul>
*   <li> ^(Database zDb does not exist)^,
*   <li> ^(Table zTable does not exist within database zDb)^,
*   <li> ^(Table zTable is a WITHOUT ROWID table)^,
*   <li> ^(Column zColumn does not exist)^,
*   <li> ^(Row iRow is not present in the table)^,
*   <li> ^(The specified column of row iRow contains a value that is not
*         a TEXT or BLOB value)^,
*   <li> ^(Column zColumn is part of an index, PRIMARY KEY or UNIQUE
*         constraint and the blob is being opened for read/write access)^,
*   <li> ^([foreign key constraints | Foreign key constraints] are enabled,
*         column zColumn is part of a [child key] definition and the blob is
*         being opened for read/write access)^.
* </ul>
*
* ^Unless it returns SQLITE_MISUSE, this function sets the
* [database connection] error code and message accessible via
* [sqlite3_errcode()] and [sqlite3_errmsg()] and related functions.
*
* A BLOB referenced by sqlite3_blob_open() may be read using the
* [sqlite3_blob_read()] interface and modified by using
* [sqlite3_blob_write()].  The [BLOB handle] can be moved to a
* different row of the same table using the [sqlite3_blob_reopen()]
* interface.  However, the column, table, or database of a [BLOB handle]
* cannot be changed after the [BLOB handle] is opened.
*
* ^(If the row that a BLOB handle points to is modified by an
* [UPDATE], [DELETE], or by [ON CONFLICT] side-effects
* then the BLOB handle is marked as "expired".
* This is true if any column of the row is changed, even a column
* other than the one the BLOB handle is open on.)^
* ^Calls to [sqlite3_blob_read()] and [sqlite3_blob_write()] for
* an expired BLOB handle fail with a return code of [SQLITE_ABORT].
* ^(Changes written into a BLOB prior to the BLOB expiring are not
* rolled back by the expiration of the BLOB.  Such changes will eventually
* commit if the transaction continues to completion.)^
*
* ^Use the [sqlite3_blob_bytes()] interface to determine the size of
* the opened blob.  ^The size of a blob may not be changed by this
* interface.  Use the [UPDATE] SQL command to change the size of a
* blob.
*
* ^The [sqlite3_bind_zeroblob()] and [sqlite3_result_zeroblob()] interfaces
* and the built-in [zeroblob] SQL function may be used to create a
* zero-filled blob to read or write using the incremental-blob interface.
*
* To avoid a resource leak, every open [BLOB handle] should eventually
* be released by a call to [sqlite3_blob_close()].
*
* See also: [sqlite3_blob_close()],
* [sqlite3_blob_reopen()], [sqlite3_blob_read()],
* [sqlite3_blob_bytes()], [sqlite3_blob_write()].
```

<a id="sym-603567"></a>

## sqlite3_blob_reopen

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8166 · prototype

```
SQLITE_API int sqlite3_blob_reopen(sqlite3_blob *,sqlite3_int64)
```

[Разбор связанной реализации](symbols-0607.md#sym-606655)

Комментарий исходника

```
* CAPI3REF: Move a BLOB Handle to a New Row
* METHOD: sqlite3_blob
*
* ^This function is used to move an existing [BLOB handle] so that it points
* to a different row of the same database table. ^The new row is identified
* by the rowid value passed as the second argument. Only the row can be
* changed. ^The database, table and column on which the blob handle is open
* remain the same. Moving an existing [BLOB handle] to a new row is
* faster than closing the existing handle and opening a new one.
*
* ^(The new row must meet the same criteria as for [sqlite3_blob_open()] -
* it must exist and there must be either a blob or text value stored in
* the nominated column.)^ ^If the new row is not present in the table, or if
* it does not contain a blob or text value, or if another error occurs, an
* SQLite error code is returned and the blob handle is considered aborted.
* ^All subsequent calls to [sqlite3_blob_read()], [sqlite3_blob_write()] or
* [sqlite3_blob_reopen()] on an aborted blob handle immediately return
* SQLITE_ABORT. ^Calling [sqlite3_blob_bytes()] on an aborted blob handle
* always returns zero.
*
* ^This function sets the database handle error code and message.
```

<a id="sym-603568"></a>

## sqlite3_blob_close

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8189 · prototype

```
SQLITE_API int sqlite3_blob_close(sqlite3_blob *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606650)

Комментарий исходника

```
* CAPI3REF: Close A BLOB Handle
* DESTRUCTOR: sqlite3_blob
*
* ^This function closes an open [BLOB handle]. ^(The BLOB handle is closed
* unconditionally.  Even if this routine returns an error code, the
* handle is still closed.)^
*
* ^If the blob handle being closed was opened for read-write access, and if
* the database is in auto-commit mode and there are no other open read-write
* blob handles or active write statements, the current transaction is
* committed. ^If an error occurs while committing the transaction, an error
* code is returned and the transaction rolled back.
*
* Calling this function with an argument that is not a NULL pointer or an
* open blob handle results in undefined behavior. ^Calling this routine
* with a null pointer (such as would be returned by a failed call to
* [sqlite3_blob_open()]) is a harmless no-op. ^Otherwise, if this function
* is passed a valid open blob handle, the values returned by the
* sqlite3_errcode() and sqlite3_errmsg() functions are set before returning.
```

<a id="sym-603569"></a>

## sqlite3_blob_bytes

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8205 · prototype

```
SQLITE_API int sqlite3_blob_bytes(sqlite3_blob *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606654)

Комментарий исходника

```
* CAPI3REF: Return The Size Of An Open BLOB
* METHOD: sqlite3_blob
*
* ^Returns the size in bytes of the BLOB accessible via the
* successfully opened [BLOB handle] in its only argument.  ^The
* incremental blob I/O routines can only read or overwriting existing
* blob content; they cannot change the size of a blob.
*
* This routine only works on a [BLOB handle] which has been created
* by a prior successful call to [sqlite3_blob_open()] and which has not
* been closed by [sqlite3_blob_close()].  Passing any other pointer in
* to this routine results in undefined and probably undesirable behavior.
```

<a id="sym-603570"></a>

## sqlite3_blob_read

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8234 · prototype

```
SQLITE_API int sqlite3_blob_read(sqlite3_blob *,void * Z,int N,int iOffset)
```

[Разбор связанной реализации](symbols-0607.md#sym-606652)

Комментарий исходника

```
* CAPI3REF: Read Data From A BLOB Incrementally
* METHOD: sqlite3_blob
*
* ^(This function is used to read data from an open [BLOB handle] into a
* caller-supplied buffer. N bytes of data are copied into buffer Z
* from the open BLOB, starting at offset iOffset.)^
*
* ^If offset iOffset is less than N bytes from the end of the BLOB,
* [SQLITE_ERROR] is returned and no data is read.  ^If N or iOffset is
* less than zero, [SQLITE_ERROR] is returned and no data is read.
* ^The size of the blob (and hence the maximum value of N+iOffset)
* can be determined using the [sqlite3_blob_bytes()] interface.
*
* ^An attempt to read from an expired [BLOB handle] fails with an
* error code of [SQLITE_ABORT].
*
* ^(On success, sqlite3_blob_read() returns SQLITE_OK.
* Otherwise, an [error code] or an [extended error code] is returned.)^
*
* This routine only works on a [BLOB handle] which has been created
* by a prior successful call to [sqlite3_blob_open()] and which has not
* been closed by [sqlite3_blob_close()].  Passing any other pointer in
* to this routine results in undefined and probably undesirable behavior.
*
* See also: [sqlite3_blob_write()].
```

<a id="sym-603571"></a>

## sqlite3_blob_write

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8276 · prototype

```
SQLITE_API int sqlite3_blob_write(sqlite3_blob *,const void * z,int n,int iOffset)
```

[Разбор связанной реализации](symbols-0607.md#sym-606653)

Комментарий исходника

```
* CAPI3REF: Write Data Into A BLOB Incrementally
* METHOD: sqlite3_blob
*
* ^(This function is used to write data into an open [BLOB handle] from a
* caller-supplied buffer. N bytes of data are copied from the buffer Z
* into the open BLOB, starting at offset iOffset.)^
*
* ^(On success, sqlite3_blob_write() returns SQLITE_OK.
* Otherwise, an  [error code] or an [extended error code] is returned.)^
* ^Unless SQLITE_MISUSE is returned, this function sets the
* [database connection] error code and message accessible via
* [sqlite3_errcode()] and [sqlite3_errmsg()] and related functions.
*
* ^If the [BLOB handle] passed as the first argument was not opened for
* writing (the flags parameter to [sqlite3_blob_open()] was zero),
* this function returns [SQLITE_READONLY].
*
* This function may only modify the contents of the BLOB; it is
* not possible to increase the size of a BLOB using this API.
* ^If offset iOffset is less than N bytes from the end of the BLOB,
* [SQLITE_ERROR] is returned and no data is written. The size of the
* BLOB (and hence the maximum value of N+iOffset) can be determined
* using the [sqlite3_blob_bytes()] interface. ^If N or iOffset are less
* than zero [SQLITE_ERROR] is returned and no data is written.
*
* ^An attempt to write to an expired [BLOB handle] fails with an
* error code of [SQLITE_ABORT].  ^Writes to the BLOB that occurred
* before the [BLOB handle] expired are not rolled back by the
* expiration of the handle, though of course those changes might
* have been overwritten by the statement that expired the BLOB handle
* or by other independent statements.
*
* This routine only works on a [BLOB handle] which has been created
* by a prior successful call to [sqlite3_blob_open()] and which has not
* been closed by [sqlite3_blob_close()].  Passing any other pointer in
* to this routine results in undefined and probably undesirable behavior.
*
* See also: [sqlite3_blob_read()].
```

<a id="sym-603572"></a>

## sqlite3_vfs_find

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8307 · prototype

```
SQLITE_API sqlite3_vfs * sqlite3_vfs_find(const char * zVfsName)
```

[Разбор связанной реализации](symbols-0605.md#sym-604881)

Комментарий исходника

```
* CAPI3REF: Virtual File System Objects
*
* A virtual filesystem (VFS) is an [sqlite3_vfs] object
* that SQLite uses to interact
* with the underlying operating system.  Most SQLite builds come with a
* single default VFS that is appropriate for the host computer.
* New VFSes can be registered and existing VFSes can be unregistered.
* The following interfaces are provided.
*
* ^The sqlite3_vfs_find() interface returns a pointer to a VFS given its name.
* ^Names are case sensitive.
* ^Names are zero-terminated UTF-8 strings.
* ^If there is no match, a NULL pointer is returned.
* ^If zVfsName is NULL then the default VFS is returned.
*
* ^New VFSes are registered with sqlite3_vfs_register().
* ^Each new VFS becomes the default VFS if the makeDflt flag is set.
* ^The same VFS can be registered multiple times without injury.
* ^To make an existing VFS into the default VFS, register it again
* with the makeDflt flag set.  If two different VFSes with the
* same name are registered, the behavior is undefined.  If a
* VFS is registered with a name that is NULL or an empty string,
* then the behavior is undefined.
*
* ^Unregister a VFS with the sqlite3_vfs_unregister() interface.
* ^(If the default VFS is unregistered, another VFS is chosen as
* the default.  The choice for the new VFS is arbitrary.)^
```

<a id="sym-603573"></a>

## sqlite3_vfs_register

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8308 · prototype

```
SQLITE_API int sqlite3_vfs_register(sqlite3_vfs *,int makeDflt)
```

[Разбор связанной реализации](symbols-0605.md#sym-604883)

<a id="sym-603574"></a>

## sqlite3_vfs_unregister

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8309 · prototype

```
SQLITE_API int sqlite3_vfs_unregister(sqlite3_vfs *)
```

[Разбор связанной реализации](symbols-0605.md#sym-604884)

<a id="sym-603575"></a>

## sqlite3_mutex_alloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8427 · prototype

```
SQLITE_API sqlite3_mutex * sqlite3_mutex_alloc(int)
```

[Разбор связанной реализации](symbols-0605.md#sym-604976)

Комментарий исходника

```
* CAPI3REF: Mutexes
*
* The SQLite core uses these routines for thread
* synchronization. Though they are intended for internal
* use by SQLite, code that links against SQLite is
* permitted to use any of these routines.
*
* The SQLite source code contains multiple implementations
* of these mutex routines.  An appropriate implementation
* is selected automatically at compile-time.  The following
* implementations are available in the SQLite core:
*
* <ul>
* <li>   SQLITE_MUTEX_PTHREADS
* <li>   SQLITE_MUTEX_W32
* <li>   SQLITE_MUTEX_NOOP
* </ul>
*
* The SQLITE_MUTEX_NOOP implementation is a set of routines
* that does no real locking and is appropriate for use in
* a single-threaded application.  The SQLITE_MUTEX_PTHREADS and
* SQLITE_MUTEX_W32 implementations are appropriate for use on Unix
* and Windows.
*
* If SQLite is compiled with the SQLITE_MUTEX_APPDEF preprocessor
* macro defined (with "-DSQLITE_MUTEX_APPDEF=1"), then no mutex
* implementation is included with the library. In this case the
* application must supply a custom mutex implementation using the
* [SQLITE_CONFIG_MUTEX] option of the sqlite3_config() function
* before calling sqlite3_initialize() or any other public sqlite3_
* function that calls sqlite3_initialize().
*
* ^The sqlite3_mutex_alloc() routine allocates a new
* mutex and returns a pointer to it. ^The sqlite3_mutex_alloc()
* routine returns NULL if it is unable to allocate the requested
* mutex.  The argument to sqlite3_mutex_alloc() must one of these
* integer constants:
*
* <ul>
* <li>  SQLITE_MUTEX_FAST
* <li>  SQLITE_MUTEX_RECURSIVE
* <li>  SQLITE_MUTEX_STATIC_MAIN
* <li>  SQLITE_MUTEX_STATIC_MEM
* <li>  SQLITE_MUTEX_STATIC_OPEN
* <li>  SQLITE_MUTEX_STATIC_PRNG
* <li>  SQLITE_MUTEX_STATIC_LRU
* <li>  SQLITE_MUTEX_STATIC_PMEM
* <li>  SQLITE_MUTEX_STATIC_APP1
* <li>  SQLITE_MUTEX_STATIC_APP2
* <li>  SQLITE_MUTEX_STATIC_APP3
* <li>  SQLITE_MUTEX_STATIC_VFS1
* <li>  SQLITE_MUTEX_STATIC_VFS2
* <li>  SQLITE_MUTEX_STATIC_VFS3
* </ul>
*
* ^The first two constants (SQLITE_MUTEX_FAST and SQLITE_MUTEX_RECURSIVE)
* cause sqlite3_mutex_alloc() to create
* a new mutex.  ^The new mutex is recursive when SQLITE_MUTEX_RECURSIVE
* is used but not necessarily so when SQLITE_MUTEX_FAST is used.
* The mutex implementation does not need to make a distinction
* between SQLITE_MUTEX_RECURSIVE and SQLITE_MUTEX_FAST if it does
* not want to.  SQLite will only request a recursive mutex in
* cases where it really needs one.  If a faster non-recursive mutex
* implementation is available on the host platform, the mutex subsystem
* might return such a mutex in response to SQLITE_MUTEX_FAST.
*
* ^The other allowed parameters to sqlite3_mutex_alloc() (anything other
* than SQLITE_MUTEX_FAST and SQLITE_MUTEX_RECURSIVE) each return
* a pointer to a static preexisting mutex.  ^Nine static mutexes are
* used by the current version of SQLite.  Future versions of SQLite
* may add additional static mutexes.  Static mutexes are for internal
* use by SQLite only.  Applications that use SQLite mutexes should
* use only the dynamic mutexes returned by SQLITE_MUTEX_FAST or
* SQLITE_MUTEX_RECURSIVE.
*
* ^Note that if one of the dynamic mutex parameters (SQLITE_MUTEX_FAST
* or SQLITE_MUTEX_RECURSIVE) is used then sqlite3_mutex_alloc()
* returns a different mutex on every call.  ^For the static
* mutex types, the same mutex is returned on every call that has
* the same type number.
*
* ^The sqlite3_mutex_free() routine deallocates a previously
* allocated dynamic mutex.  Attempting to deallocate a static
* mutex results in undefined behavior.
*
* ^The sqlite3_mutex_enter() and sqlite3_mutex_try() routines attempt
* to enter a mutex.  ^If another thread is already within the mutex,
* sqlite3_mutex_enter() will block and sqlite3_mutex_try() will return
* SQLITE_BUSY.  ^The sqlite3_mutex_try() interface returns [SQLITE_OK]
* upon successful entry.  ^(Mutexes created using
* SQLITE_MUTEX_RECURSIVE can be entered multiple times by the same thread.
* In such cases, the
* mutex must be exited an equal number of times before another thread
* can enter.)^  If the same thread tries to enter any mutex other
* than an SQLITE_MUTEX_RECURSIVE more than once, the behavior is undefined.
*
* ^(Some systems (for example, Windows 95) do not support the operation
* implemented by sqlite3_mutex_try().  On those systems, sqlite3_mutex_try()
* will always return SQLITE_BUSY. In most cases the SQLite core only uses
* sqlite3_mutex_try() as an optimization, so this is acceptable
* behavior. The exceptions are unix builds that set the
* SQLITE_ENABLE_SETLK_TIMEOUT build option. In that case a working
* sqlite3_mutex_try() is required.)^
*
* ^The sqlite3_mutex_leave() routine exits a mutex that was
* previously entered by the same thread.   The behavior
* is undefined if the mutex is not currently entered by the
* calling thread or is not currently allocated.
*
* ^If the argument to sqlite3_mutex_enter(), sqlite3_mutex_try(),
* sqlite3_mutex_leave(), or sqlite3_mutex_free() is a NULL pointer,
* then any of the four routines behaves as a no-op.
*
* See also: [sqlite3_mutex_held()] and [sqlite3_mutex_notheld()].
```

<a id="sym-603576"></a>

## sqlite3_mutex_free

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8428 · prototype

```
SQLITE_API void sqlite3_mutex_free(sqlite3_mutex *)
```

[Разбор связанной реализации](symbols-0605.md#sym-604978)

<a id="sym-603577"></a>

## sqlite3_mutex_enter

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8429 · prototype

```
SQLITE_API void sqlite3_mutex_enter(sqlite3_mutex *)
```

[Разбор связанной реализации](symbols-0605.md#sym-604979)

<a id="sym-603578"></a>

## sqlite3_mutex_try

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8430 · prototype

```
SQLITE_API int sqlite3_mutex_try(sqlite3_mutex *)
```

[Разбор связанной реализации](symbols-0605.md#sym-604980)

<a id="sym-603579"></a>

## sqlite3_mutex_leave

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8431 · prototype

```
SQLITE_API void sqlite3_mutex_leave(sqlite3_mutex *)
```

[Разбор связанной реализации](symbols-0605.md#sym-604981)

<a id="sym-603580"></a>

## sqlite3_mutex_held

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8541 · prototype

```
SQLITE_API int sqlite3_mutex_held(sqlite3_mutex *)
```

[Разбор связанной реализации](symbols-0605.md#sym-604982)

<a id="sym-603581"></a>

## sqlite3_mutex_notheld

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8542 · prototype

```
SQLITE_API int sqlite3_mutex_notheld(sqlite3_mutex *)
```

[Разбор связанной реализации](symbols-0605.md#sym-604983)

<a id="sym-603582"></a>

## sqlite3_db_mutex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8586 · prototype

```
SQLITE_API sqlite3_mutex * sqlite3_db_mutex(sqlite3 *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607896)

Комментарий исходника

```
* CAPI3REF: Retrieve the mutex for a database connection
* METHOD: sqlite3
*
* ^This interface returns a pointer the [sqlite3_mutex] object that
* serializes access to the [database connection] given in the argument
* when the [threading mode] is Serialized.
* ^If the [threading mode] is Single-thread or Multi-thread then this
* routine returns a NULL pointer.
```

<a id="sym-603583"></a>

## sqlite3_file_control

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8629 · prototype

```
SQLITE_API int sqlite3_file_control(sqlite3 *,const char * zDbName,int op,void *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607987)

Комментарий исходника

```
* CAPI3REF: Low-Level Control Of Database Files
* METHOD: sqlite3
* KEYWORDS: {file control}
*
* ^The [sqlite3_file_control()] interface makes a direct call to the
* xFileControl method for the [sqlite3_io_methods] object associated
* with a particular database identified by the second argument. ^The
* name of the database is "main" for the main database or "temp" for the
* TEMP database, or the name that appears after the AS keyword for
* databases that are added using the [ATTACH] SQL command.
* ^A NULL pointer can be used in place of "main" to refer to the
* main database file.
* ^The third and fourth parameters to this routine
* are passed directly through to the second and third parameters of
* the xFileControl method.  ^The return value of the xFileControl
* method becomes the return value of this routine.
*
* A few opcodes for [sqlite3_file_control()] are handled directly
* by the SQLite core and never invoke the
* sqlite3_io_methods.xFileControl method.
* ^The [SQLITE_FCNTL_FILE_POINTER] value for the op parameter causes
* a pointer to the underlying [sqlite3_file] object to be written into
* the space pointed to by the 4th parameter.  The
* [SQLITE_FCNTL_JOURNAL_POINTER] works similarly except that it returns
* the [sqlite3_file] object associated with the journal file instead of
* the main database.  The [SQLITE_FCNTL_VFS_POINTER] opcode returns
* a pointer to the underlying [sqlite3_vfs] object for the file.
* The [SQLITE_FCNTL_DATA_VERSION] returns the data version counter
* from the pager.
*
* ^If the second parameter (zDbName) does not match the name of any
* open database file, then SQLITE_ERROR is returned.  ^This error
* code is not remembered and will not be recalled by [sqlite3_errcode()]
* or [sqlite3_errmsg()].  The underlying xFileControl method might
* also return SQLITE_ERROR.  There is no way to distinguish between
* an incorrect zDbName and an SQLITE_ERROR return from the underlying
* xFileControl method.
*
* See also: [file control opcodes]
```

<a id="sym-603584"></a>

## sqlite3_test_control

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8648 · prototype

```
SQLITE_API int sqlite3_test_control(int op,...)
```

[Разбор связанной реализации](symbols-0608.md#sym-607988)

Комментарий исходника

```
* CAPI3REF: Testing Interface
*
* ^The sqlite3_test_control() interface is used to read out internal
* state of SQLite and to inject faults into SQLite for testing
* purposes.  ^The first parameter is an operation code that determines
* the number, meaning, and operation of all subsequent parameters.
*
* This interface is not for use by applications.  It exists solely
* for verifying the correct operation of the SQLite library.  Depending
* on how the SQLite library is compiled, this interface might not exist.
*
* The details of the operation codes, their meanings, the parameters
* they take, and what they do are all subject to change without notice.
* Unlike most of the SQLite API, this function is not guaranteed to
* operate consistently from one release to the next.
```

<a id="sym-603585"></a>

## sqlite3_keyword_count

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8746 · prototype

```
SQLITE_API int sqlite3_keyword_count(void)
```

[Разбор связанной реализации](symbols-0608.md#sym-607869)

Комментарий исходника

```
* CAPI3REF: SQL Keyword Checking
*
* These routines provide access to the set of SQL language keywords
* recognized by SQLite.  Applications can uses these routines to determine
* whether or not a specific identifier needs to be escaped (for example,
* by enclosing in double-quotes) so as not to confuse the parser.
*
* The sqlite3_keyword_count() interface returns the number of distinct
* keywords understood by SQLite.
*
* The sqlite3_keyword_name(N,Z,L) interface finds the 0-based N-th keyword and
* makes *Z point to that keyword expressed as UTF8 and writes the number
* of bytes in the keyword into *L.  The string that *Z points to is not
* zero-terminated.  The sqlite3_keyword_name(N,Z,L) routine returns
* SQLITE_OK if N is within bounds and SQLITE_ERROR if not. If either Z
* or L are NULL or invalid pointers then calls to
* sqlite3_keyword_name(N,Z,L) result in undefined behavior.
*
* The sqlite3_keyword_check(Z,L) interface checks to see whether or not
* the L-byte UTF8 identifier that Z points to is a keyword, returning non-zero
* if it is and zero if not.
*
* The parser used by SQLite is forgiving.  It is often possible to use
* a keyword as an identifier as long as such use does not result in a
* parsing ambiguity.  For example, the statement
* "CREATE TABLE BEGIN(REPLACE,PRAGMA,END);" is accepted by SQLite, and
* creates a new table named "BEGIN" with three columns named
* "REPLACE", "PRAGMA", and "END".  Nevertheless, best practice is to avoid
* using keywords as identifiers.  Common techniques used to avoid keyword
* name collisions include:
* <ul>
* <li> Put all identifier names inside double-quotes.  This is the official
*      SQL way to escape identifier names.
* <li> Put identifier names inside &#91;...&#93;.  This is not standard SQL,
*      but it is what SQL Server does and so lots of programmers use this
*      technique.
* <li> Begin every identifier with the letter "Z" as no SQL keywords start
*      with "Z".
* <li> Include a digit somewhere in every identifier name.
* </ul>
*
* Note that the number of keywords understood by SQLite can depend on
* compile-time options.  For example, "VACUUM" is not a keyword if
* SQLite is compiled with the [-DSQLITE_OMIT_VACUUM] option.  Also,
* new keywords may be added to future releases of SQLite.
```

<a id="sym-603586"></a>

## sqlite3_keyword_name

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8747 · prototype

```
SQLITE_API int sqlite3_keyword_name(int,const char **,int *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607868)

<a id="sym-603587"></a>

## sqlite3_keyword_check

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8748 · prototype

```
SQLITE_API int sqlite3_keyword_check(const char *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607870)

<a id="sym-603588"></a>

## sqlite3_str_new

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8793 · prototype

```
SQLITE_API sqlite3_str * sqlite3_str_new(sqlite3 *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605097)

Комментарий исходника

```
* CAPI3REF: Create A New Dynamic String Object
* CONSTRUCTOR: sqlite3_str
*
* ^The [sqlite3_str_new(D)] interface allocates and initializes
* a new [sqlite3_str] object.  To avoid memory leaks, the object returned by
* [sqlite3_str_new()] must be freed by a subsequent call to
* [sqlite3_str_finish(X)].
*
* ^The [sqlite3_str_new(D)] interface always returns a pointer to a
* valid [sqlite3_str] object, though in the event of an out-of-memory
* error the returned object might be a special singleton that will
* silently reject new text, always return SQLITE_NOMEM from
* [sqlite3_str_errcode()], always return 0 for
* [sqlite3_str_length()], and always return NULL from
* [sqlite3_str_finish(X)].  It is always safe to use the value
* returned by [sqlite3_str_new(D)] as the sqlite3_str parameter
* to any of the other [sqlite3_str] methods.
*
* The D parameter to [sqlite3_str_new(D)] may be NULL.  If the
* D parameter in [sqlite3_str_new(D)] is not NULL, then the maximum
* length of the string contained in the [sqlite3_str] object will be
* the value set for [sqlite3_limit](D,[SQLITE_LIMIT_LENGTH]) instead
* of [SQLITE_MAX_LENGTH].
```

<a id="sym-603589"></a>

## sqlite3_str_finish

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8808 · prototype

```
SQLITE_API char * sqlite3_str_finish(sqlite3_str *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605091)

Комментарий исходника

```
* CAPI3REF: Finalize A Dynamic String
* DESTRUCTOR: sqlite3_str
*
* ^The [sqlite3_str_finish(X)] interface destroys the sqlite3_str object X
* and returns a pointer to a memory buffer obtained from [sqlite3_malloc64()]
* that contains the constructed string.  The calling application should
* pass the returned value to [sqlite3_free()] to avoid a memory leak.
* ^The [sqlite3_str_finish(X)] interface may return a NULL pointer if any
* errors were encountered during construction of the string.  ^The
* [sqlite3_str_finish(X)] interface will also return a NULL pointer if the
* string in [sqlite3_str] object X is zero bytes long.
```

<a id="sym-603590"></a>

## sqlite3_str_appendf

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8842 · prototype

```
SQLITE_API void sqlite3_str_appendf(sqlite3_str *,const char * zFormat,...)
```

Комментарий исходника

```
* CAPI3REF: Add Content To A Dynamic String
* METHOD: sqlite3_str
*
* These interfaces add content to an sqlite3_str object previously obtained
* from [sqlite3_str_new()].
*
* ^The [sqlite3_str_appendf(X,F,...)] and
* [sqlite3_str_vappendf(X,F,V)] interfaces uses the [built-in printf]
* functionality of SQLite to append formatted text onto the end of
* [sqlite3_str] object X.
*
* ^The [sqlite3_str_append(X,S,N)] method appends exactly N bytes from string S
* onto the end of the [sqlite3_str] object X.  N must be non-negative.
* S must contain at least N non-zero bytes of content.  To append a
* zero-terminated string in its entirety, use the [sqlite3_str_appendall()]
* method instead.
*
* ^The [sqlite3_str_appendall(X,S)] method appends the complete content of
* zero-terminated string S onto the end of [sqlite3_str] object X.
*
* ^The [sqlite3_str_appendchar(X,N,C)] method appends N copies of the
* single-byte character C onto the end of [sqlite3_str] object X.
* ^This method can be used, for example, to add whitespace indentation.
*
* ^The [sqlite3_str_reset(X)] method resets the string under construction
* inside [sqlite3_str] object X back to zero bytes in length.
*
* These methods do not return a result code.  ^If an error occurs, that fact
* is recorded in the [sqlite3_str] object and can be recovered by a
* subsequent call to [sqlite3_str_errcode(X)].
```

<a id="sym-603591"></a>

## sqlite3_str_vappendf

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8843 · prototype

```
SQLITE_API void sqlite3_str_vappendf(sqlite3_str *,const char * zFormat,va_list)
```

[Разбор связанной реализации](symbols-0606.md#sym-605080)

<a id="sym-603592"></a>

## sqlite3_str_append

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8844 · prototype

```
SQLITE_API void sqlite3_str_append(sqlite3_str *,const char * zIn,int N)
```

[Разбор связанной реализации](symbols-0606.md#sym-605086)

<a id="sym-603593"></a>

## sqlite3_str_appendall

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8845 · prototype

```
SQLITE_API void sqlite3_str_appendall(sqlite3_str *,const char * zIn)
```

[Разбор связанной реализации](symbols-0606.md#sym-605087)

<a id="sym-603594"></a>

## sqlite3_str_appendchar

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8846 · prototype

```
SQLITE_API void sqlite3_str_appendchar(sqlite3_str *,int N,char C)
```

[Разбор связанной реализации](symbols-0606.md#sym-605084)

<a id="sym-603595"></a>

## sqlite3_str_reset

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8847 · prototype

```
SQLITE_API void sqlite3_str_reset(sqlite3_str *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 25988](symbols-0605.md#sym-604837) · [строка 31483](symbols-0606.md#sym-605075) · [строка 32341](symbols-0606.md#sym-605083) · [строка 32456](symbols-0606.md#sym-605090)

<a id="sym-603596"></a>

## sqlite3_str_errcode

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8878 · prototype

```
SQLITE_API int sqlite3_str_errcode(sqlite3_str *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605092)

Комментарий исходника

```
* CAPI3REF: Status Of A Dynamic String
* METHOD: sqlite3_str
*
* These interfaces return the current status of an [sqlite3_str] object.
*
* ^If any prior errors have occurred while constructing the dynamic string
* in sqlite3_str X, then the [sqlite3_str_errcode(X)] method will return
* an appropriate error code.  ^The [sqlite3_str_errcode(X)] method returns
* [SQLITE_NOMEM] following any out-of-memory error, or
* [SQLITE_TOOBIG] if the size of the dynamic string exceeds
* [SQLITE_MAX_LENGTH], or [SQLITE_OK] if there have been no errors.
*
* ^The [sqlite3_str_length(X)] method returns the current length, in bytes,
* of the dynamic string under construction in [sqlite3_str] object X.
* ^The length returned by [sqlite3_str_length(X)] does not include the
* zero-termination byte.
*
* ^The [sqlite3_str_value(X)] method returns a pointer to the current
* content of the dynamic string under construction in X.  The value
* returned by [sqlite3_str_value(X)] is managed by the sqlite3_str object X
* and might be freed or altered by any subsequent method on the same
* [sqlite3_str] object.  Applications must not used the pointer returned
* [sqlite3_str_value(X)] after any subsequent method call on the same
* object.  ^Applications may change the content of the string returned
* by [sqlite3_str_value(X)] as long as they do not write into any bytes
* outside the range of 0 to [sqlite3_str_length(X)] and do not read or
* write any byte after any subsequent sqlite3_str method call.
```

<a id="sym-603597"></a>

## sqlite3_str_length

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8879 · prototype

```
SQLITE_API int sqlite3_str_length(sqlite3_str *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605093)

<a id="sym-603598"></a>

## sqlite3_str_value

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8880 · prototype

```
SQLITE_API char * sqlite3_str_value(sqlite3_str *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605094)

<a id="sym-603599"></a>

## sqlite3_status

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8908 · prototype

```
SQLITE_API int sqlite3_status(int op,int * pCurrent,int * pHighwater,int resetFlag)
```

[Разбор связанной реализации](symbols-0605.md#sym-604803)

Комментарий исходника

```
* CAPI3REF: SQLite Runtime Status
*
* ^These interfaces are used to retrieve runtime status information
* about the performance of SQLite, and optionally to reset various
* highwater marks.  ^The first argument is an integer code for
* the specific parameter to measure.  ^(Recognized integer codes
* are of the form [status parameters | SQLITE_STATUS_...].)^
* ^The current value of the parameter is returned into *pCurrent.
* ^The highest recorded value is returned in *pHighwater.  ^If the
* resetFlag is true, then the highest record value is reset after
* *pHighwater is written.  ^(Some parameters do not record the highest
* value.  For those parameters
* nothing is written into *pHighwater and the resetFlag is ignored.)^
* ^(Other parameters record only the highwater mark and not the current
* value.  For these latter parameters nothing is written into *pCurrent.)^
*
* ^The sqlite3_status() and sqlite3_status64() routines return
* SQLITE_OK on success and a non-zero [error code] on failure.
*
* If either the current value or the highwater mark is too large to
* be represented by a 32-bit integer, then the values returned by
* sqlite3_status() are undefined.
*
* See also: [sqlite3_db_status()]
```

<a id="sym-603600"></a>

## sqlite3_status64

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 8909 · prototype

```
SQLITE_API int sqlite3_status64(int op,sqlite3_int64 * pCurrent,sqlite3_int64 * pHighwater,int resetFlag)
```

[Разбор связанной реализации](symbols-0605.md#sym-604802)

<a id="sym-603601"></a>

## sqlite3_db_status

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 9018 · prototype

```
SQLITE_API int sqlite3_db_status(sqlite3 *,int op,int * pCur,int * pHiwtr,int resetFlg)
```

[Разбор связанной реализации](symbols-0605.md#sym-604806)

Комментарий исходника

```
* CAPI3REF: Database Connection Status
* METHOD: sqlite3
*
* ^This interface is used to retrieve runtime status information
* about a single [database connection].  ^The first argument is the
* database connection object to be interrogated.  ^The second argument
* is an integer constant, taken from the set of
* [SQLITE_DBSTATUS options], that
* determines the parameter to interrogate.  The set of
* [SQLITE_DBSTATUS options] is likely
* to grow in future releases of SQLite.
*
* ^The current value of the requested parameter is written into *pCur
* and the highest instantaneous value is written into *pHiwtr.  ^If
* the resetFlg is true, then the highest instantaneous value is
* reset back down to the current value.
*
* ^The sqlite3_db_status() routine returns SQLITE_OK on success and a
* non-zero [error code] on failure.
*
* See also: [sqlite3_status()] and [sqlite3_stmt_status()].
```

<a id="sym-603602"></a>

## sqlite3_stmt_status

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 9171 · prototype

```
SQLITE_API int sqlite3_stmt_status(sqlite3_stmt *,int op,int resetFlg)
```

[Разбор связанной реализации](symbols-0607.md#sym-606605)

Комментарий исходника

```
* CAPI3REF: Prepared Statement Status
* METHOD: sqlite3_stmt
*
* ^(Each prepared statement maintains various
* [SQLITE_STMTSTATUS counters] that measure the number
* of times it has performed specific operations.)^  These counters can
* be used to monitor the performance characteristics of the prepared
* statements.  For example, if the number of table steps greatly exceeds
* the number of table searches or result rows, that would tend to indicate
* that the prepared statement is using a full table scan rather than
* an index.
*
* ^(This interface is used to retrieve and reset counter values from
* a [prepared statement].  The first argument is the prepared statement
* object to be interrogated.  The second argument
* is an integer code for a specific [SQLITE_STMTSTATUS counter]
* to be interrogated.)^
* ^The current value of the requested counter is returned.
* ^If the resetFlg is true, then the counter is reset to zero after this
* interface call returns.
*
* See also: [sqlite3_status()] and [sqlite3_db_status()].
```

<a id="sym-603603"></a>

## sqlite3_backup_init

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 9683 · prototype

```
SQLITE_API sqlite3_backup * sqlite3_backup_init(sqlite3 * pDest,const char * zDestName,sqlite3 * pSource,const char * zSourceName)
```

[Разбор связанной реализации](symbols-0607.md#sym-606244)

Комментарий исходника

```
**
** ^(To perform a backup operation:
**   <ol>
**     <li><b>sqlite3_backup_init()</b> is called once to initialize the
**         backup,
**     <li><b>sqlite3_backup_step()</b> is called one or more times to transfer
**         the data between the two databases, and finally
**     <li><b>sqlite3_backup_finish()</b> is called to release all resources
**         associated with the backup operation.
**   </ol>)^
** There should be exactly one call to sqlite3_backup_finish() for each
** successful call to sqlite3_backup_init().
**
** [[sqlite3_backup_init()]] <b>sqlite3_backup_init()</b>
**
** ^The D and N arguments to sqlite3_backup_init(D,N,S,M) are the
** [database connection] associated with the destination database
** and the database name, respectively.
** ^The database name is "main" for the main database, "temp" for the
** temporary database, or the name specified after the AS keyword in
** an [ATTACH] statement for an attached database.
** ^The S and M arguments passed to
** sqlite3_backup_init(D,N,S,M) identify the [database connection]
** and database name of the source database, respectively.
** ^The source and destination [database connections] (parameters S and D)
** must be different or else sqlite3_backup_init(D,N,S,M) will fail with
** an error.
**
** ^A call to sqlite3_backup_init() will fail, returning NULL, if
** there is already a read or read-write transaction open on the
** destination database.
**
** ^If an error occurs within sqlite3_backup_init(D,N,S,M), then NULL is
** returned and an error code and error message are stored in the
** destination [database connection] D.
** ^The error code and message for the failed call to sqlite3_backup_init()
** can be retrieved using the [sqlite3_errcode()], [sqlite3_errmsg()], and/or
** [sqlite3_errmsg16()] functions.
** ^A successful call to sqlite3_backup_init() returns a pointer to an
** [sqlite3_backup] object.
** ^The [sqlite3_backup] object may be used with the sqlite3_backup_step() and
** sqlite3_backup_finish() functions to perform the specified backup
** operation.
**
** [[sqlite3_backup_step()]] <b>sqlite3_backup_step()</b>
**
** ^Function sqlite3_backup_step(B,N) will copy up to N pages between
** the source and destination databases specified by [sqlite3_backup] object B.
** ^If N is negative, all remaining source pages are copied.
** ^If sqlite3_backup_step(B,N) successfully copies N pages and there
** are still more pages to be copied, then the function returns [SQLITE_OK].
** ^If sqlite3_backup_step(B,N) successfully finishes copying all pages
** from source to destination, then it returns [SQLITE_DONE].
** ^If an error occurs while running sqlite3_backup_step(B,N),
** then an [error code] is returned. ^As well as [SQLITE_OK] and
** [SQLITE_DONE], a call to sqlite3_backup_step() may return [SQLITE_READONLY],
** [SQLITE_NOMEM], [SQLITE_BUSY], [SQLITE_LOCKED], or an
** [SQLITE_IOERR_ACCESS | SQLITE_IOERR_XXX] extended error code.
**
** ^(The sqlite3_backup_step() might return [SQLITE_READONLY] if
** <ol>
** <li> the destination database was opened read-only, or
** <li> the destination database is using write-ahead-log journaling
** and the destination and source page sizes differ, or
** <li> the destination database is an in-memory database and the
** destination and source page sizes differ.
** </ol>)^
**
** ^If sqlite3_backup_step() cannot obtain a required file-system lock, then
** the [sqlite3_busy_handler | busy-handler function]
** is invoked (if one is specified). ^If the
** busy-handler returns non-zero before the lock is available, then
** [SQLITE_BUSY] is returned to the caller. ^In this case the call to
** sqlite3_backup_step() can be retried later. ^If the source
** [database connection]
** is being used to write to the source database when sqlite3_backup_step()
** is called, then [SQLITE_LOCKED] is returned immediately. ^Again, in this
** case the call to sqlite3_backup_step() can be retried later on. ^(If
** [SQLITE_IOERR_ACCESS | SQLITE_IOERR_XXX], [SQLITE_NOMEM], or
** [SQLITE_READONLY] is returned, then
** there is no point in retrying the call to sqlite3_backup_step(). These
** errors are considered fatal.)^  The application must accept
** that the backup operation has failed and pass the backup operation handle
** to the sqlite3_backup_finish() to release associated resources.
**
** ^The first call to sqlite3_backup_step() obtains an exclusive lock
** on the destination file. ^The exclusive lock is not released until either
** sqlite3_backup_finish() is called or the backup operation is complete
** and sqlite3_backup_step() returns [SQLITE_DONE].  ^Every call to
** sqlite3_backup_step() obtains a [shared lock] on the source database that
** lasts for the duration of the sqlite3_backup_step() call.
** ^Because the source database is not locked between calls to
** sqlite3_backup_step(), the source database may be modified mid-way
** through the backup process.  ^If the source database is modified by an
** external process or via a database connection other than the one being
** used by the backup operation, then the backup will be automatically
** restarted by the next call to sqlite3_backup_step(). ^If the source
** database is modified by the using the same database connection as is used
** by the backup operation, then the backup database is automatically
** updated at the same time.
**
** [[sqlite3_backup_finish()]] <b>sqlite3_backup_finish()</b>
**
** When sqlite3_backup_step() has returned [SQLITE_DONE], or when the
** application wishes to abandon the backup operation, the application
** should destroy the [sqlite3_backup] by passing it to sqlite3_backup_finish().
** ^The sqlite3_backup_finish() interfaces releases all
** resources associated with the [sqlite3_backup] object.
** ^If sqlite3_backup_step() has not yet returned [SQLITE_DONE], then any
** active write-transaction on the destination database is rolled back.
** The [sqlite3_backup] object is invalid
** and may not be used following a call to sqlite3_backup_finish().
**
** ^The value returned by sqlite3_backup_finish is [SQLITE_OK] if no
** sqlite3_backup_step() errors occurred, regardless or whether or not
** sqlite3_backup_step() completed.
** ^If an out-of-memory condition or IO error occurred during any prior
** sqlite3_backup_step() call on the same [sqlite3_backup] object, then
** sqlite3_backup_finish() returns the corresponding [error code].
**
** ^A return of [SQLITE_BUSY] or [SQLITE_LOCKED] from sqlite3_backup_step()
** is not a permanent error and does not affect the return value of
** sqlite3_backup_finish().
**
** [[sqlite3_backup_remaining()]] [[sqlite3_backup_pagecount()]]
** <b>sqlite3_backup_remaining() and sqlite3_backup_pagecount()</b>
**
** ^The sqlite3_backup_remaining() routine returns the number of pages still
** to be backed up at the conclusion of the most recent sqlite3_backup_step().
** ^The sqlite3_backup_pagecount() routine returns the total number of pages
** in the source database at the conclusion of the most recent
** sqlite3_backup_step().
** ^(The values returned by these functions are only updated by
** sqlite3_backup_step(). If the source database is modified in a way that
** changes the size of the source database or the number of pages remaining,
** those changes are not reflected in the output of sqlite3_backup_pagecount()
** and sqlite3_backup_remaining() until after the next
** sqlite3_backup_step().)^
**
** <b>Concurrent Usage of Database Handles</b>
**
** ^The source [database connection] may be used by the application for other
** purposes while a backup operation is underway or being initialized.
** ^If SQLite is compiled and configured to support threadsafe database
** connections, then the source database connection may be used concurrently
** from within other threads.
**
** However, the application must guarantee that the destination
** [database connection] is not passed to any other API (by any thread) after
** sqlite3_backup_init() is called and before the corresponding call to
** sqlite3_backup_finish().  SQLite does not currently check to see
** if the application incorrectly accesses the destination [database connection]
** and so no error code is reported, but the operations may malfunction
** nevertheless.  Use of the destination database connection while a
** backup is in progress might also cause a mutex deadlock.
**
** If running in [shared cache mode], the application must
** guarantee that the shared cache used by the destination database
** is not accessed while the backup is running. In practice this means
** that the application must guarantee that the disk file being
** backed up to is not accessed by any connection within the process,
** not just the specific connection that was passed to sqlite3_backup_init().
**
** The [sqlite3_backup] object itself is partially threadsafe. Multiple
** threads may safely make multiple concurrent calls to sqlite3_backup_step().
** However, the sqlite3_backup_remaining() and sqlite3_backup_pagecount()
** APIs are not strictly speaking threadsafe. If they are invoked at the
** same time as another thread is invoking sqlite3_backup_step() it is
** possible that they return invalid values.
**
** <b>Alternatives To Using The Backup API</b>
**
** Other techniques for safely creating a consistent backup of an SQLite
** database include:
**
** <ul>
** <li> The [VACUUM INTO] command.
** <li> The [sqlite3_rsync] utility program.
** </ul>
*/
```

<a id="sym-603604"></a>

## sqlite3_backup_step

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 9689 · prototype

```
SQLITE_API int sqlite3_backup_step(sqlite3_backup * p,int nPage)
```

[Разбор связанной реализации](symbols-0607.md#sym-606249)

<a id="sym-603605"></a>

## sqlite3_backup_finish

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 9690 · prototype

```
SQLITE_API int sqlite3_backup_finish(sqlite3_backup * p)
```

[Разбор связанной реализации](symbols-0607.md#sym-606250)

<a id="sym-603606"></a>

## sqlite3_backup_remaining

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 9691 · prototype

```
SQLITE_API int sqlite3_backup_remaining(sqlite3_backup * p)
```

[Разбор связанной реализации](symbols-0607.md#sym-606251)

<a id="sym-603607"></a>

## sqlite3_backup_pagecount

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 9692 · prototype

```
SQLITE_API int sqlite3_backup_pagecount(sqlite3_backup * p)
```

[Разбор связанной реализации](symbols-0607.md#sym-606252)

<a id="sym-603608"></a>

## sqlite3_unlock_notify

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 9809 · prototype

```
SQLITE_API int sqlite3_unlock_notify(sqlite3 * pBlocked,void (* xNotify)(void ** apArg,int nArg),void * pNotifyArg)
```

Комментарий исходника

```
* CAPI3REF: Unlock Notification
* METHOD: sqlite3
*
* ^When running in shared-cache mode, a database operation may fail with
* an [SQLITE_LOCKED] error if the required locks on the shared-cache or
* individual tables within the shared-cache cannot be obtained. See
* [SQLite Shared-Cache Mode] for a description of shared-cache locking.
* ^This API may be used to register a callback that SQLite will invoke
* when the connection currently holding the required lock relinquishes it.
* ^This API is only available if the library was compiled with the
* [SQLITE_ENABLE_UNLOCK_NOTIFY] C-preprocessor symbol defined.
*
* See Also: [Using the SQLite Unlock Notification Feature].
*
* ^Shared-cache locks are released when a database connection concludes
* its current transaction, either by committing it or rolling it back.
*
* ^When a connection (known as the blocked connection) fails to obtain a
* shared-cache lock and SQLITE_LOCKED is returned to the caller, the
* identity of the database connection (the blocking connection) that
* has locked the required resource is stored internally. ^After an
* application receives an SQLITE_LOCKED error, it may call the
* sqlite3_unlock_notify() method with the blocked connection handle as
* the first argument to register for a callback that will be invoked
* when the blocking connections current transaction is concluded. ^The
* callback is invoked from within the [sqlite3_step] or [sqlite3_close]
* call that concludes the blocking connection's transaction.
*
* ^(If sqlite3_unlock_notify() is called in a multi-threaded application,
* there is a chance that the blocking connection will have already
* concluded its transaction by the time sqlite3_unlock_notify() is invoked.
* If this happens, then the specified callback is invoked immediately,
* from within the call to sqlite3_unlock_notify().)^
*
* ^If the blocked connection is attempting to obtain a write-lock on a
* shared-cache table, and more than one other connection currently holds
* a read-lock on the same table, then SQLite arbitrarily selects one of
* the other connections to use as the blocking connection.
*
* ^(There may be at most one unlock-notify callback registered by a
* blocked connection. If sqlite3_unlock_notify() is called when the
* blocked connection already has a registered unlock-notify callback,
* then the new callback replaces the old.)^ ^If sqlite3_unlock_notify() is
* called with a NULL pointer as its second argument, then any existing
* unlock-notify callback is canceled. ^The blocked connections
* unlock-notify callback may also be canceled by closing the blocked
* connection using [sqlite3_close()].
*
* The unlock-notify callback is not reentrant. If an application invokes
* any sqlite3_xxx API functions from within an unlock-notify callback, a
* crash or deadlock may be the result.
*
* ^Unless deadlock is detected (see below), sqlite3_unlock_notify() always
* returns SQLITE_OK.
*
* <b>Callback Invocation Details</b>
*
* When an unlock-notify callback is registered, the application provides a
* single void* pointer that is passed to the callback when it is invoked.
* However, the signature of the callback function allows SQLite to pass
* it an array of void* context pointers. The first argument passed to
* an unlock-notify callback is a pointer to an array of void* pointers,
* and the second is the number of entries in the array.
*
* When a blocking connection's transaction is concluded, there may be
* more than one blocked connection that has registered for an unlock-notify
* callback. ^If two or more such blocked connections have specified the
* same callback function, then instead of invoking the callback function
* multiple times, it is invoked once with the set of void* context pointers
* specified by the blocked connections bundled together into an array.
* This gives the application an opportunity to prioritize any actions
* related to the set of unblocked database connections.
*
* <b>Deadlock Detection</b>
*
* Assuming that after registering for an unlock-notify callback a
* database waits for the callback to be issued before taking any further
* action (a reasonable assumption), then using this API may cause the
* application to deadlock. For example, if connection X is waiting for
* connection Y's transaction to be concluded, and similarly connection
* Y is waiting on connection X's transaction, then neither connection
* will proceed and the system may remain deadlocked indefinitely.
*
* To avoid this scenario, the sqlite3_unlock_notify() performs deadlock
* detection. ^If a given call to sqlite3_unlock_notify() would put the
* system in a deadlocked state, then SQLITE_LOCKED is returned and no
* unlock-notify callback is registered. The system is said to be in
* a deadlocked state if connection A has registered for an unlock-notify
* callback on the conclusion of connection B's transaction, and connection
* B has itself registered for an unlock-notify callback when connection
* A's transaction is concluded. ^Indirect deadlock is also detected, so
* the system is also considered to be deadlocked if connection B has
* registered for an unlock-notify callback on the conclusion of connection
* C's transaction, where connection C is waiting on connection A. ^Any
* number of levels of indirection are allowed.
*
* <b>The "DROP TABLE" Exception</b>
*
* When a call to [sqlite3_step()] returns SQLITE_LOCKED, it is almost
* always appropriate to call sqlite3_unlock_notify(). There is however,
* one exception. When executing a "DROP TABLE" or "DROP INDEX" statement,
* SQLite checks if there are any currently executing SELECT statements
* that belong to the same connection. If there are, SQLITE_LOCKED is
* returned. In this case there is no "blocking connection", so invoking
* sqlite3_unlock_notify() results in the unlock-notify callback being
* invoked immediately. If the application then re-attempts the "DROP TABLE"
* or "DROP INDEX" query, an infinite loop might be the result.
*
* One way around this problem is to check the extended error code returned
* by an sqlite3_step() call. ^(If there is a blocking connection, then the
* extended error code is set to SQLITE_LOCKED_SHAREDCACHE. Otherwise, in
* the special "DROP TABLE/INDEX" case, the extended error code is just
* SQLITE_LOCKED.)^
```

<a id="sym-603609"></a>

## sqlite3_stricmp

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 9824 · prototype

```
SQLITE_API int sqlite3_stricmp(const char *,const char *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605186)

Комментарий исходника

```
* CAPI3REF: String Comparison
*
* ^The [sqlite3_stricmp()] and [sqlite3_strnicmp()] APIs allow applications
* and extensions to compare the contents of two buffers containing UTF-8
* strings in a case-independent fashion, using the same definition of "case
* independence" that SQLite uses internally when comparing identifiers.
```

<a id="sym-603610"></a>

## sqlite3_strnicmp

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 9825 · prototype

```
SQLITE_API int sqlite3_strnicmp(const char *,const char *,int)
```

[Разбор связанной реализации](symbols-0606.md#sym-605188)

<a id="sym-603611"></a>

## sqlite3_strglob

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 9842 · prototype

```
SQLITE_API int sqlite3_strglob(const char * zGlob,const char * zStr)
```

[Разбор связанной реализации](symbols-0608.md#sym-607226)

Комментарий исходника

```
* CAPI3REF: String Globbing

* ^The [sqlite3_strglob(P,X)] interface returns zero if and only if
* string X matches the [GLOB] pattern P.
* ^The definition of [GLOB] pattern matching used in
* [sqlite3_strglob(P,X)] is the same as for the "X GLOB P" operator in the
* SQL dialect understood by SQLite.  ^The [sqlite3_strglob(P,X)] function
* is case sensitive.
*
* Note that this routine returns zero on a match and non-zero if the strings
* do not match, the same as [sqlite3_stricmp()] and [sqlite3_strnicmp()].
*
* See also: [sqlite3_strlike()].
```

<a id="sym-603612"></a>

## sqlite3_strlike

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 9865 · prototype

```
SQLITE_API int sqlite3_strlike(const char * zGlob,const char * zStr,unsigned int cEsc)
```

[Разбор связанной реализации](symbols-0608.md#sym-607227)

Комментарий исходника

```
* CAPI3REF: String LIKE Matching

* ^The [sqlite3_strlike(P,X,E)] interface returns zero if and only if
* string X matches the [LIKE] pattern P with escape character E.
* ^The definition of [LIKE] pattern matching used in
* [sqlite3_strlike(P,X,E)] is the same as for the "X LIKE P ESCAPE E"
* operator in the SQL dialect understood by SQLite.  ^For "X LIKE P" without
* the ESCAPE clause, set the E parameter of [sqlite3_strlike(P,X,E)] to 0.
* ^As with the LIKE operator, the [sqlite3_strlike(P,X,E)] function is case
* insensitive - equivalent upper and lower case ASCII characters match
* one another.
*
* ^The [sqlite3_strlike(P,X,E)] function matches Unicode characters, though
* only ASCII characters are case folded.
*
* Note that this routine returns zero on a match and non-zero if the strings
* do not match, the same as [sqlite3_stricmp()] and [sqlite3_strnicmp()].
*
* See also: [sqlite3_strglob()].
```

<a id="sym-603613"></a>

## sqlite3_log

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 9888 · prototype

```
SQLITE_API void sqlite3_log(int iErrCode,const char * zFormat,...)
```

[Разбор связанной реализации](symbols-0606.md#sym-605105)

Комментарий исходника

```
* CAPI3REF: Error Logging Interface
*
* ^The [sqlite3_log()] interface writes a message into the [error log]
* established by the [SQLITE_CONFIG_LOG] option to [sqlite3_config()].
* ^If logging is enabled, the zFormat string and subsequent arguments are
* used with [sqlite3_snprintf()] to generate the final output string.
*
* The sqlite3_log() interface is intended for use by extensions such as
* virtual tables, collating functions, and SQL functions.  While there is
* nothing to prevent an application from calling sqlite3_log(), doing so
* is considered bad form.
*
* The zFormat string must not be NULL.
*
* To avoid deadlocks and other threading problems, the sqlite3_log() routine
* will not use dynamically allocated memory.  The log message is stored in
* a fixed-length buffer on the stack.  If the log message is longer than
* a few hundred characters, it will be truncated to the length of the
* buffer.
```

<a id="sym-603614"></a>

## sqlite3_wal_hook

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 9925 · prototype

```
SQLITE_API void * sqlite3_wal_hook(sqlite3 *,int (*)(void *,sqlite3 *,const char *,int),void *)
```

Комментарий исходника

```
* CAPI3REF: Write-Ahead Log Commit Hook
* METHOD: sqlite3
*
* ^The [sqlite3_wal_hook()] function is used to register a callback that
* is invoked each time data is committed to a database in wal mode.
*
* ^(The callback is invoked by SQLite after the commit has taken place and
* the associated write-lock on the database released)^, so the implementation
* may read, write or [checkpoint] the database as required.
*
* ^The first parameter passed to the callback function when it is invoked
* is a copy of the third parameter passed to sqlite3_wal_hook() when
* registering the callback. ^The second is a copy of the database handle.
* ^The third parameter is the name of the database that was written to -
* either "main" or the name of an [ATTACH]-ed database. ^The fourth parameter
* is the number of pages currently in the write-ahead log file,
* including those that were just committed.
*
* The callback function should normally return [SQLITE_OK].  ^If an error
* code is returned, that error will propagate back up through the
* SQLite code base to cause the statement that provoked the callback
* to report an error, though the commit will have still occurred. If the
* callback returns [SQLITE_ROW] or [SQLITE_DONE], or if it returns a value
* that does not correspond to any valid SQLite error code, the results
* are undefined.
*
* A single database handle may have at most a single write-ahead log callback
* registered at one time. ^Calling [sqlite3_wal_hook()] replaces any
* previously registered write-ahead log callback. ^The return value is
* a copy of the third parameter from the previous call, if any, or 0.
* ^Note that the [sqlite3_wal_autocheckpoint()] interface and the
* [wal_autocheckpoint pragma] both invoke [sqlite3_wal_hook()] and will
* overwrite any prior [sqlite3_wal_hook()] settings.
```

<a id="sym-603615"></a>

## sqlite3_wal_autocheckpoint

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 9960 · prototype

```
SQLITE_API int sqlite3_wal_autocheckpoint(sqlite3 * db,int N)
```

[Разбор связанной реализации](symbols-0608.md#sym-607946)

Комментарий исходника

```
* CAPI3REF: Configure an auto-checkpoint
* METHOD: sqlite3
*
* ^The [sqlite3_wal_autocheckpoint(D,N)] is a wrapper around
* [sqlite3_wal_hook()] that causes any database on [database connection] D
* to automatically [checkpoint]
* after committing a transaction if there are N or
* more frames in the [write-ahead log] file.  ^Passing zero or
* a negative value as the nFrame parameter disables automatic
* checkpoints entirely.
*
* ^The callback registered by this function replaces any existing callback
* registered using [sqlite3_wal_hook()].  ^Likewise, registering a callback
* using [sqlite3_wal_hook()] disables the automatic checkpoint mechanism
* configured by this function.
*
* ^The [wal_autocheckpoint pragma] can be used to invoke this interface
* from SQL.
*
* ^Checkpoints initiated by this mechanism are
* [sqlite3_wal_checkpoint_v2|PASSIVE].
*
* ^Every new [database connection] defaults to having the auto-checkpoint
* enabled with a threshold of 1000 or [SQLITE_DEFAULT_WAL_AUTOCHECKPOINT]
* pages.  The use of this interface
* is only necessary if the default setting is found to be suboptimal
* for a particular application.
```

<a id="sym-603616"></a>

## sqlite3_wal_checkpoint

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 9982 · prototype

```
SQLITE_API int sqlite3_wal_checkpoint(sqlite3 * db,const char * zDb)
```

[Разбор связанной реализации](symbols-0608.md#sym-607949)

Комментарий исходника

```
* CAPI3REF: Checkpoint a database
* METHOD: sqlite3
*
* ^(The sqlite3_wal_checkpoint(D,X) is equivalent to
* [sqlite3_wal_checkpoint_v2](D,X,[SQLITE_CHECKPOINT_PASSIVE],0,0).)^
*
* In brief, sqlite3_wal_checkpoint(D,X) causes the content in the
* [write-ahead log] for database X on [database connection] D to be
* transferred into the database file and for the write-ahead log to
* be reset.  See the [checkpointing] documentation for addition
* information.
*
* This interface used to be the only way to cause a checkpoint to
* occur.  But then the newer and more powerful [sqlite3_wal_checkpoint_v2()]
* interface was added.  This interface is retained for backwards
* compatibility and as a convenience for applications that need to manually
* start a callback but which do not need the full power (and corresponding
* complication) of [sqlite3_wal_checkpoint_v2()].
```

<a id="sym-603617"></a>

## sqlite3_wal_checkpoint_v2

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 10076 · prototype

```
SQLITE_API int sqlite3_wal_checkpoint_v2(sqlite3 * db,const char * zDb,int eMode,int * pnLog,int * pnCkpt)
```

[Разбор связанной реализации](symbols-0608.md#sym-607948)

Комментарий исходника

```
* CAPI3REF: Checkpoint a database
* METHOD: sqlite3
*
* ^(The sqlite3_wal_checkpoint_v2(D,X,M,L,C) interface runs a checkpoint
* operation on database X of [database connection] D in mode M.  Status
* information is written back into integers pointed to by L and C.)^
* ^(The M parameter must be a valid [checkpoint mode]:)^
*
* <dl>
* <dt>SQLITE_CHECKPOINT_PASSIVE<dd>
*   ^Checkpoint as many frames as possible without waiting for any database
*   readers or writers to finish, then sync the database file if all frames
*   in the log were checkpointed. ^The [busy-handler callback]
*   is never invoked in the SQLITE_CHECKPOINT_PASSIVE mode.
*   ^On the other hand, passive mode might leave the checkpoint unfinished
*   if there are concurrent readers or writers.
*
* <dt>SQLITE_CHECKPOINT_FULL<dd>
*   ^This mode blocks (it invokes the
*   [sqlite3_busy_handler|busy-handler callback]) until there is no
*   database writer and all readers are reading from the most recent database
*   snapshot. ^It then checkpoints all frames in the log file and syncs the
*   database file. ^This mode blocks new database writers while it is pending,
*   but new database readers are allowed to continue unimpeded.
*
* <dt>SQLITE_CHECKPOINT_RESTART<dd>
*   ^This mode works the same way as SQLITE_CHECKPOINT_FULL with the addition
*   that after checkpointing the log file it blocks (calls the
*   [busy-handler callback])
*   until all readers are reading from the database file only. ^This ensures
*   that the next writer will restart the log file from the beginning.
*   ^Like SQLITE_CHECKPOINT_FULL, this mode blocks new
*   database writer attempts while it is pending, but does not impede readers.
*
* <dt>SQLITE_CHECKPOINT_TRUNCATE<dd>
*   ^This mode works the same way as SQLITE_CHECKPOINT_RESTART with the
*   addition that it also truncates the log file to zero bytes just prior
*   to a successful return.
* </dl>
*
* ^If pnLog is not NULL, then *pnLog is set to the total number of frames in
* the log file or to -1 if the checkpoint could not run because
* of an error or because the database is not in [WAL mode]. ^If pnCkpt is not
* NULL,then *pnCkpt is set to the total number of checkpointed frames in the
* log file (including any that were already checkpointed before the function
* was called) or to -1 if the checkpoint could not run due to an error or
* because the database is not in WAL mode. ^Note that upon successful
* completion of an SQLITE_CHECKPOINT_TRUNCATE, the log file will have been
* truncated to zero bytes and so both *pnLog and *pnCkpt will be set to zero.
*
* ^All calls obtain an exclusive "checkpoint" lock on the database file. ^If
* any other process is running a checkpoint operation at the same time, the
* lock cannot be obtained and SQLITE_BUSY is returned. ^Even if there is a
* busy-handler configured, it will not be invoked in this case.
*
* ^The SQLITE_CHECKPOINT_FULL, RESTART and TRUNCATE modes also obtain the
* exclusive "writer" lock on the database file. ^If the writer lock cannot be
* obtained immediately, and a busy-handler is configured, it is invoked and
* the writer lock retried until either the busy-handler returns 0 or the lock
* is successfully obtained. ^The busy-handler is also invoked while waiting for
* database readers as described above. ^If the busy-handler returns 0 before
* the writer lock is obtained or while waiting for database readers, the
* checkpoint operation proceeds from that point in the same way as
* SQLITE_CHECKPOINT_PASSIVE - checkpointing as many frames as possible
* without blocking any further. ^SQLITE_BUSY is returned in this case.
*
* ^If parameter zDb is NULL or points to a zero length string, then the
* specified operation is attempted on all WAL databases [attached] to
* [database connection] db.  In this case the
* values written to output parameters *pnLog and *pnCkpt are undefined. ^If
* an SQLITE_BUSY error is encountered when processing one or more of the
* attached WAL databases, the operation is still attempted on any remaining
* attached databases and SQLITE_BUSY is returned at the end. ^If any other
* error occurs while processing an attached database, processing is abandoned
* and the error code is returned to the caller immediately. ^If no error
* (SQLITE_BUSY or otherwise) is encountered while processing the attached
* databases, SQLITE_OK is returned.
*
* ^If database zDb is the name of an attached database that is not in WAL
* mode, SQLITE_OK is returned and both *pnLog and *pnCkpt set to -1. ^If
* zDb is not NULL (or a zero length string) and is not the name of any
* attached database, SQLITE_ERROR is returned to the caller.
*
* ^Unless it returns SQLITE_MISUSE,
* the sqlite3_wal_checkpoint_v2() interface
* sets the error information that is queried by
* [sqlite3_errcode()] and [sqlite3_errmsg()].
*
* ^The [PRAGMA wal_checkpoint] command can be used to invoke this interface
* from SQL.
```

<a id="sym-603618"></a>

## sqlite3_vtab_config

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 10116 · prototype

```
SQLITE_API int sqlite3_vtab_config(sqlite3 *,int op,...)
```

[Разбор связанной реализации](symbols-0608.md#sym-607592)

Комментарий исходника

```
* CAPI3REF: Virtual Table Interface Configuration
*
* This function may be called by either the [xConnect] or [xCreate] method
* of a [virtual table] implementation to configure
* various facets of the virtual table interface.
*
* If this interface is invoked outside the context of an xConnect or
* xCreate virtual table method then the behavior is undefined.
*
* In the call sqlite3_vtab_config(D,C,...) the D parameter is the
* [database connection] in which the virtual table is being created and
* which is passed in as the first argument to the [xConnect] or [xCreate]
* method that is invoking sqlite3_vtab_config().  The C parameter is one
* of the [virtual table configuration options].  The presence and meaning
* of parameters after C depend on which [virtual table configuration option]
* is used.
```

<a id="sym-603619"></a>

## sqlite3_vtab_on_conflict

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 10204 · prototype

```
SQLITE_API int sqlite3_vtab_on_conflict(sqlite3 *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607591)

Комментарий исходника

```
* CAPI3REF: Determine The Virtual Table Conflict Policy
*
* This function may only be called from within a call to the [xUpdate] method
* of a [virtual table] implementation for an INSERT or UPDATE operation. ^The
* value returned is one of [SQLITE_ROLLBACK], [SQLITE_IGNORE], [SQLITE_FAIL],
* [SQLITE_ABORT], or [SQLITE_REPLACE], according to the [ON CONFLICT] mode
* of the SQL statement that triggered the call to the [xUpdate] method of the
* [virtual table].
```

<a id="sym-603620"></a>

## sqlite3_vtab_nochange

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 10230 · prototype

```
SQLITE_API int sqlite3_vtab_nochange(sqlite3_context *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606541)

Комментарий исходника

```
* CAPI3REF: Determine If Virtual Table Column Access Is For UPDATE
*
* If the sqlite3_vtab_nochange(X) routine is called within the [xColumn]
* method of a [virtual table], then it might return true if the
* column is being fetched as part of an UPDATE operation during which the
* column value will not change.  The virtual table implementation can use
* this hint as permission to substitute a return value that is less
* expensive to compute and that the corresponding
* [xUpdate] method understands as a "no-change" value.
*
* If the [xColumn] method calls sqlite3_vtab_nochange() and finds that
* the column is not changed by the UPDATE statement, then the xColumn
* method can optionally return without setting a result, without calling
* any of the [sqlite3_result_int|sqlite3_result_xxxxx() interfaces].
* In that case, [sqlite3_value_nochange(X)] will return true for the
* same column in the [xUpdate] method.
*
* The sqlite3_vtab_nochange() routine is an optimization.  Virtual table
* implementations should continue to give a correct answer even if the
* sqlite3_vtab_nochange() interface were to always return false.  In the
* current implementation, the sqlite3_vtab_nochange() interface does always
* returns false for the enhanced [UPDATE FROM] statement.
```

<a id="sym-603621"></a>

## sqlite3_vtab_collation

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 10265 · prototype

```
SQLITE_API const char * sqlite3_vtab_collation(sqlite3_index_info *,int)
```

[Разбор связанной реализации](symbols-0608.md#sym-607747)

Комментарий исходника

```
* CAPI3REF: Determine The Collation For a Virtual Table Constraint
* METHOD: sqlite3_index_info
*
* This function may only be called from within a call to the [xBestIndex]
* method of a [virtual table].  This function returns a pointer to a string
* that is the name of the appropriate collation sequence to use for text
* comparisons on the constraint identified by its arguments.
*
* The first argument must be the pointer to the [sqlite3_index_info] object
* that is the first parameter to the xBestIndex() method. The second argument
* must be an index into the aConstraint[] array belonging to the
* sqlite3_index_info structure passed to xBestIndex.
*
* Important:
* The first parameter must be the same pointer that is passed into the
* xBestMethod() method.  The first parameter may not be a pointer to a
* different [sqlite3_index_info] object, even an exact copy.
*
* The return value is computed as follows:
*
* <ol>
* <li><p> If the constraint comes from a WHERE clause expression that contains
*         a [COLLATE operator], then the name of the collation specified by
*         that COLLATE operator is returned.
* <li><p> If there is no COLLATE operator, but the column that is the subject
*         of the constraint specifies an alternative collating sequence via
*         a [COLLATE clause] on the column definition within the CREATE TABLE
*         statement that was passed into [sqlite3_declare_vtab()], then the
*         name of that alternative collating sequence is returned.
* <li><p> Otherwise, "BINARY" is returned.
* </ol>
```

<a id="sym-603622"></a>

## sqlite3_vtab_distinct

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 10359 · prototype

```
SQLITE_API int sqlite3_vtab_distinct(sqlite3_index_info *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607750)

Комментарий исходника

```
* CAPI3REF: Determine if a virtual table query is DISTINCT
* METHOD: sqlite3_index_info
*
* This API may only be used from within an [xBestIndex|xBestIndex method]
* of a [virtual table] implementation. The result of calling this
* interface from outside of xBestIndex() is undefined and probably harmful.
*
* ^The sqlite3_vtab_distinct() interface returns an integer between 0 and
* 3.  The integer returned by sqlite3_vtab_distinct()
* gives the virtual table additional information about how the query
* planner wants the output to be ordered. As long as the virtual table
* can meet the ordering requirements of the query planner, it may set
* the "orderByConsumed" flag.
*
* <ol><li value="0"><p>
* ^If the sqlite3_vtab_distinct() interface returns 0, that means
* that the query planner needs the virtual table to return all rows in the
* sort order defined by the "nOrderBy" and "aOrderBy" fields of the
* [sqlite3_index_info] object.  This is the default expectation.  If the
* virtual table outputs all rows in sorted order, then it is always safe for
* the xBestIndex method to set the "orderByConsumed" flag, regardless of
* the return value from sqlite3_vtab_distinct().
* <li value="1"><p>
* ^(If the sqlite3_vtab_distinct() interface returns 1, that means
* that the query planner does not need the rows to be returned in sorted order
* as long as all rows with the same values in all columns identified by the
* "aOrderBy" field are adjacent.)^  This mode is used when the query planner
* is doing a GROUP BY.
* <li value="2"><p>
* ^(If the sqlite3_vtab_distinct() interface returns 2, that means
* that the query planner does not need the rows returned in any particular
* order, as long as rows with the same values in all columns identified
* by "aOrderBy" are adjacent.)^  ^(Furthermore, when two or more rows
* contain the same values for all columns identified by "colUsed", all but
* one such row may optionally be omitted from the result.)^
* The virtual table is not required to omit rows that are duplicates
* over the "colUsed" columns, but if the virtual table can do that without
* too much extra effort, it could potentially help the query to run faster.
* This mode is used for a DISTINCT query.
* <li value="3"><p>
* ^(If the sqlite3_vtab_distinct() interface returns 3, that means the
* virtual table must return rows in the order defined by "aOrderBy" as
* if the sqlite3_vtab_distinct() interface had returned 0.  However if
* two or more rows in the result have the same values for all columns
* identified by "colUsed", then all but one such row may optionally be
* omitted.)^  Like when the return value is 2, the virtual table
* is not required to omit rows that are duplicates over the "colUsed"
* columns, but if the virtual table can do that without
* too much extra effort, it could potentially help the query to run faster.
* This mode is used for queries
* that have both DISTINCT and ORDER BY clauses.
* </ol>
*
* <p>The following table summarizes the conditions under which the
* virtual table is allowed to set the "orderByConsumed" flag based on
* the value returned by sqlite3_vtab_distinct().  This table is a
* restatement of the previous four paragraphs:
*
* <table border=1 cellspacing=0 cellpadding=10 width="90%">
* <tr>
* <td valign="top">sqlite3_vtab_distinct() return value
* <td valign="top">Rows are returned in aOrderBy order
* <td valign="top">Rows with the same value in all aOrderBy columns are adjacent
* <td valign="top">Duplicates over all colUsed columns may be omitted
* <tr><td>0<td>yes<td>yes<td>no
* <tr><td>1<td>no<td>yes<td>no
* <tr><td>2<td>no<td>yes<td>yes
* <tr><td>3<td>yes<td>yes<td>yes
* </table>
*
* ^For the purposes of comparing virtual table output values to see if the
* values are same value for sorting purposes, two NULL values are considered
* to be the same.  In other words, the comparison operator is "IS"
* (or "IS NOT DISTINCT FROM") and not "==".
*
* If a virtual table implementation is unable to meet the requirements
* specified above, then it must not set the "orderByConsumed" flag in the
* [sqlite3_index_info] object or an incorrect answer may result.
*
* ^A virtual table implementation is always free to return rows in any order
* it wants, as long as the "orderByConsumed" flag is not set.  ^When the
* the "orderByConsumed" flag is unset, the query planner will add extra
* [bytecode] to ensure that the final results returned by the SQL query are
* ordered correctly.  The use of the "orderByConsumed" flag and the
* sqlite3_vtab_distinct() interface is merely an optimization.  ^Careful
* use of the sqlite3_vtab_distinct() interface and the "orderByConsumed"
* flag might help queries against a virtual table to run faster.  Being
* overly aggressive and setting the "orderByConsumed" flag when it is not
* valid to do so, on the other hand, might cause SQLite to return incorrect
* results.
```

<a id="sym-603623"></a>

## sqlite3_vtab_in

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 10432 · prototype

```
SQLITE_API int sqlite3_vtab_in(sqlite3_index_info *,int iCons,int bHandle)
```

[Разбор связанной реализации](symbols-0608.md#sym-607748)

Комментарий исходника

```
* CAPI3REF: Identify and handle IN constraints in xBestIndex
*
* This interface may only be used from within an
* [xBestIndex|xBestIndex() method] of a [virtual table] implementation.
* The result of invoking this interface from any other context is
* undefined and probably harmful.
*
* ^(A constraint on a virtual table of the form
* "[IN operator|column IN (...)]" is
* communicated to the xBestIndex method as a
* [SQLITE_INDEX_CONSTRAINT_EQ] constraint.)^  If xBestIndex wants to use
* this constraint, it must set the corresponding
* aConstraintUsage[].argvIndex to a positive integer.  ^(Then, under
* the usual mode of handling IN operators, SQLite generates [bytecode]
* that invokes the [xFilter|xFilter() method] once for each value
* on the right-hand side of the IN operator.)^  Thus the virtual table
* only sees a single value from the right-hand side of the IN operator
* at a time.
*
* In some cases, however, it would be advantageous for the virtual
* table to see all values on the right-hand of the IN operator all at
* once.  The sqlite3_vtab_in() interfaces facilitates this in two ways:
*
* <ol>
* <li><p>
*   ^A call to sqlite3_vtab_in(P,N,-1) will return true (non-zero)
*   if and only if the [sqlite3_index_info|P->aConstraint][N] constraint
*   is an [IN operator] that can be processed all at once.  ^In other words,
*   sqlite3_vtab_in() with -1 in the third argument is a mechanism
*   by which the virtual table can ask SQLite if all-at-once processing
*   of the IN operator is even possible.
*
* <li><p>
*   ^A call to sqlite3_vtab_in(P,N,F) with F==1 or F==0 indicates
*   to SQLite that the virtual table does or does not want to process
*   the IN operator all-at-once, respectively.  ^Thus when the third
*   parameter (F) is non-negative, this interface is the mechanism by
*   which the virtual table tells SQLite how it wants to process the
*   IN operator.
* </ol>
*
* ^The sqlite3_vtab_in(P,N,F) interface can be invoked multiple times
* within the same xBestIndex method call.  ^For any given P,N pair,
* the return value from sqlite3_vtab_in(P,N,F) will always be the same
* within the same xBestIndex call.  ^If the interface returns true
* (non-zero), that means that the constraint is an IN operator
* that can be processed all-at-once.  ^If the constraint is not an IN
* operator or cannot be processed all-at-once, then the interface returns
* false.
*
* ^(All-at-once processing of the IN operator is selected if both of the
* following conditions are met:
*
* <ol>
* <li><p> The P->aConstraintUsage[N].argvIndex value is set to a positive
* integer.  This is how the virtual table tells SQLite that it wants to
* use the N-th constraint.
*
* <li><p> The last call to sqlite3_vtab_in(P,N,F) for which F was
* non-negative had F>=1.
* </ol>)^
*
* ^If either or both of the conditions above are false, then SQLite uses
* the traditional one-at-a-time processing strategy for the IN constraint.
* ^If both conditions are true, then the argvIndex-th parameter to the
* xFilter method will be an [sqlite3_value] that appears to be NULL,
* but which can be passed to [sqlite3_vtab_in_first()] and
* [sqlite3_vtab_in_next()] to find all values on the right-hand side
* of the IN constraint.
```

<a id="sym-603624"></a>

## sqlite3_vtab_in_first

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 10479 · prototype

```
SQLITE_API int sqlite3_vtab_in_first(sqlite3_value * pVal,sqlite3_value ** ppOut)
```

[Разбор связанной реализации](symbols-0607.md#sym-606544)

Комментарий исходника

```
* CAPI3REF: Find all elements on the right-hand side of an IN constraint.
*
* These interfaces are only useful from within the
* [xFilter|xFilter() method] of a [virtual table] implementation.
* The result of invoking these interfaces from any other context
* is undefined and probably harmful.
*
* The X parameter in a call to sqlite3_vtab_in_first(X,P) or
* sqlite3_vtab_in_next(X,P) should be one of the parameters to the
* xFilter method which invokes these routines, and specifically
* a parameter that was previously selected for all-at-once IN constraint
* processing use the [sqlite3_vtab_in()] interface in the
* [xBestIndex|xBestIndex method].  ^(If the X parameter is not
* an xFilter argument that was selected for all-at-once IN constraint
* processing, then these routines return [SQLITE_ERROR].)^
*
* ^(Use these routines to access all values on the right-hand side
* of the IN constraint using code like the following:
*
* <blockquote><pre>
* &nbsp;  for(rc=sqlite3_vtab_in_first(pList, &pVal);
* &nbsp;      rc==SQLITE_OK && pVal;
* &nbsp;      rc=sqlite3_vtab_in_next(pList, &pVal)
* &nbsp;  ){
* &nbsp;    // do something with pVal
* &nbsp;  }
* &nbsp;  if( rc!=SQLITE_OK ){
* &nbsp;    // an error has occurred
* &nbsp;  }
* </pre></blockquote>)^
*
* ^On success, the sqlite3_vtab_in_first(X,P) and sqlite3_vtab_in_next(X,P)
* routines return SQLITE_OK and set *P to point to the first or next value
* on the RHS of the IN constraint.  ^If there are no more values on the
* right hand side of the IN constraint, then *P is set to NULL and these
* routines return [SQLITE_DONE].  ^The return value might be
* some other value, such as SQLITE_NOMEM, in the event of a malfunction.
*
* The *ppOut values returned by these routines are only valid until the
* next call to either of these routines or until the end of the xFilter
* method from which these routines were called.  If the virtual table
* implementation needs to retain the *ppOut values for longer, it must make
* copies.  The *ppOut values are [protected sqlite3_value|protected].
```

<a id="sym-603625"></a>

## sqlite3_vtab_in_next

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 10480 · prototype

```
SQLITE_API int sqlite3_vtab_in_next(sqlite3_value * pVal,sqlite3_value ** ppOut)
```

[Разбор связанной реализации](symbols-0607.md#sym-606545)

<a id="sym-603626"></a>

## sqlite3_vtab_rhs_value

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 10522 · prototype

```
SQLITE_API int sqlite3_vtab_rhs_value(sqlite3_index_info *,int,sqlite3_value ** ppVal)
```

[Разбор связанной реализации](symbols-0608.md#sym-607749)

Комментарий исходника

```
* CAPI3REF: Constraint values in xBestIndex()
* METHOD: sqlite3_index_info
*
* This API may only be used from within the [xBestIndex|xBestIndex method]
* of a [virtual table] implementation. The result of calling this interface
* from outside of an xBestIndex method are undefined and probably harmful.
*
* ^When the sqlite3_vtab_rhs_value(P,J,V) interface is invoked from within
* the [xBestIndex] method of a [virtual table] implementation, with P being
* a copy of the [sqlite3_index_info] object pointer passed into xBestIndex and
* J being a 0-based index into P->aConstraint[], then this routine
* attempts to set *V to the value of the right-hand operand of
* that constraint if the right-hand operand is known.  ^If the
* right-hand operand is not known, then *V is set to a NULL pointer.
* ^The sqlite3_vtab_rhs_value(P,J,V) interface returns SQLITE_OK if
* and only if *V is set to a value.  ^The sqlite3_vtab_rhs_value(P,J,V)
* inteface returns SQLITE_NOTFOUND if the right-hand side of the J-th
* constraint is not available.  ^The sqlite3_vtab_rhs_value() interface
* can return an result code other than SQLITE_OK or SQLITE_NOTFOUND if
* something goes wrong.
*
* The sqlite3_vtab_rhs_value() interface is usually only successful if
* the right-hand operand of a constraint is a literal value in the original
* SQL statement.  If the right-hand operand is an expression or a reference
* to some other column or a [host parameter], then sqlite3_vtab_rhs_value()
* will probably return [SQLITE_NOTFOUND].
*
* ^(Some constraints, such as [SQLITE_INDEX_CONSTRAINT_ISNULL] and
* [SQLITE_INDEX_CONSTRAINT_ISNOTNULL], have no right-hand operand.  For such
* constraints, sqlite3_vtab_rhs_value() always returns SQLITE_NOTFOUND.)^
*
* ^The [sqlite3_value] object returned in *V is a protected sqlite3_value
* and remains valid for the duration of the xBestIndex method call.
* ^When xBestIndex returns, the sqlite3_value object returned by
* sqlite3_vtab_rhs_value() is automatically deallocated.
*
* The "_rhs_" in the name of this routine is an abbreviation for
* "Right-Hand Side".
```

<a id="sym-603627"></a>

## sqlite3_stmt_scanstatus

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 10651 · prototype

```
SQLITE_API int sqlite3_stmt_scanstatus(sqlite3_stmt * pStmt,int idx,int iScanStatusOp,void * pOut)
```

[Разбор связанной реализации](symbols-0607.md#sym-606616)

Комментарий исходника

```
* CAPI3REF: Prepared Statement Scan Status
* METHOD: sqlite3_stmt
*
* These interfaces return information about the predicted and measured
* performance for pStmt.  Advanced applications can use this
* interface to compare the predicted and the measured performance and
* issue warnings and/or rerun [ANALYZE] if discrepancies are found.
*
* Since this interface is expected to be rarely used, it is only
* available if SQLite is compiled using the [SQLITE_ENABLE_STMT_SCANSTATUS]
* compile-time option.
*
* The "iScanStatusOp" parameter determines which status information to return.
* The "iScanStatusOp" must be one of the [scanstatus options] or the behavior
* of this interface is undefined. ^The requested measurement is written into
* a variable pointed to by the "pOut" parameter.
*
* The "flags" parameter must be passed a mask of flags. At present only
* one flag is defined - SQLITE_SCANSTAT_COMPLEX. If SQLITE_SCANSTAT_COMPLEX
* is specified, then status information is available for all elements
* of a query plan that are reported by "EXPLAIN QUERY PLAN" output. If
* SQLITE_SCANSTAT_COMPLEX is not specified, then only query plan elements
* that correspond to query loops (the "SCAN..." and "SEARCH..." elements of
* the EXPLAIN QUERY PLAN output) are available. Invoking API
* sqlite3_stmt_scanstatus() is equivalent to calling
* sqlite3_stmt_scanstatus_v2() with a zeroed flags parameter.
*
* Parameter "idx" identifies the specific query element to retrieve statistics
* for. Query elements are numbered starting from zero. A value of -1 may be
* to query for statistics regarding the entire query. ^If idx is out of range
* - less than -1 or greater than or equal to the total number of query
* elements used to implement the statement - a non-zero value is returned and
* the variable that pOut points to is unchanged.
*
* See also: [sqlite3_stmt_scanstatus_reset()]
```

<a id="sym-603628"></a>

## sqlite3_stmt_scanstatus_v2

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 10657 · prototype

```
SQLITE_API int sqlite3_stmt_scanstatus_v2(sqlite3_stmt * pStmt,int idx,int iScanStatusOp,int flags,void * pOut)
```

[Разбор связанной реализации](symbols-0607.md#sym-606615)

<a id="sym-603629"></a>

## sqlite3_stmt_scanstatus_reset

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 10680 · prototype

```
SQLITE_API void sqlite3_stmt_scanstatus_reset(sqlite3_stmt *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606617)

Комментарий исходника

```
* CAPI3REF: Zero Scan-Status Counters
* METHOD: sqlite3_stmt
*
* ^Zero all [sqlite3_stmt_scanstatus()] related event counters.
*
* This API is only available if the library is built with pre-processor
* symbol [SQLITE_ENABLE_STMT_SCANSTATUS] defined.
```

<a id="sym-603630"></a>

## sqlite3_db_cacheflush

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 10713 · prototype

```
SQLITE_API int sqlite3_db_cacheflush(sqlite3 *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607898)

Комментарий исходника

```
* CAPI3REF: Flush caches to disk mid-transaction
* METHOD: sqlite3
*
* ^If a write-transaction is open on [database connection] D when the
* [sqlite3_db_cacheflush(D)] interface invoked, any dirty
* pages in the pager-cache that are not currently in use are written out
* to disk. A dirty page may be in use if a database cursor created by an
* active SQL statement is reading from it, or if it is page 1 of a database
* file (page 1 is always "in use").  ^The [sqlite3_db_cacheflush(D)]
* interface flushes caches for all schemas - "main", "temp", and
* any [attached] databases.
*
* ^If this function needs to obtain extra database locks before dirty pages
* can be flushed to disk, it does so. ^If those locks cannot be obtained
* immediately and there is a busy-handler callback configured, it is invoked
* in the usual manner. ^If the required lock still cannot be obtained, then
* the database is skipped and an attempt made to flush any dirty pages
* belonging to the next (if any) database. ^If any databases are skipped
* because locks cannot be obtained, but no other error occurs, this
* function returns SQLITE_BUSY.
*
* ^If any other error occurs while flushing dirty pages to disk (for
* example an IO error or out-of-memory condition), then processing is
* abandoned and an SQLite [error code] is returned to the caller immediately.
*
* ^Otherwise, if no error occurs, [sqlite3_db_cacheflush()] returns SQLITE_OK.
*
* ^This function does not set the database handle error code or message
* returned by the [sqlite3_errcode()] and [sqlite3_errmsg()] functions.
```

<a id="sym-603631"></a>

## sqlite3_preupdate_hook

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 10812 · prototype

```
SQLITE_API void * sqlite3_preupdate_hook(sqlite3 * db,void (* xPreUpdate)(void * pCtx,sqlite3 * db,int op,char const * zDb,char const * zName,sqlite3_int64 iKey1,sqlite3_int64 iKey2),void *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 228639](symbols-0610.md#sym-609012)

<a id="sym-603632"></a>

## sqlite3_preupdate_old

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 10825 · prototype

```
SQLITE_API int sqlite3_preupdate_old(sqlite3 *,int,sqlite3_value **)
```

[Разбор связанной реализации](symbols-0607.md#sym-606610)

<a id="sym-603633"></a>

## sqlite3_preupdate_count

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 10826 · prototype

```
SQLITE_API int sqlite3_preupdate_count(sqlite3 *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606611)

<a id="sym-603634"></a>

## sqlite3_preupdate_depth

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 10827 · prototype

```
SQLITE_API int sqlite3_preupdate_depth(sqlite3 *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606612)

<a id="sym-603635"></a>

## sqlite3_preupdate_new

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 10828 · prototype

```
SQLITE_API int sqlite3_preupdate_new(sqlite3 *,int,sqlite3_value **)
```

[Разбор связанной реализации](symbols-0607.md#sym-606614)

<a id="sym-603636"></a>

## sqlite3_preupdate_blobwrite

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 10829 · prototype

```
SQLITE_API int sqlite3_preupdate_blobwrite(sqlite3 *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606613)

<a id="sym-603637"></a>

## sqlite3_system_errno

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 10843 · prototype

```
SQLITE_API int sqlite3_system_errno(sqlite3 *)
```

[Разбор связанной реализации](symbols-0608.md#sym-607957)

Комментарий исходника

```
* CAPI3REF: Low-level system error code
* METHOD: sqlite3
*
* ^Attempt to return the underlying operating system error code or error
* number that caused the most recent I/O error or failure to open a file.
* The return value is OS-dependent.  For example, on unix systems, after
* [sqlite3_open_v2()] returns [SQLITE_CANTOPEN], this interface could be
* called to get back the underlying "errno" that caused the problem, such
* as ENOSPC, EAUTH, EISDIR, and so forth.
```

<a id="sym-603638"></a>

## sqlite3_snapshot_get

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 10920 · prototype

```
SQLITE_API SQLITE_EXPERIMENTAL int sqlite3_snapshot_get(sqlite3 * db,const char * zSchema,sqlite3_snapshot ** ppSnapshot)
```

Комментарий исходника

```
* CAPI3REF: Record A Database Snapshot
* CONSTRUCTOR: sqlite3_snapshot
*
* ^The [sqlite3_snapshot_get(D,S,P)] interface attempts to make a
* new [sqlite3_snapshot] object that records the current state of
* schema S in database connection D.  ^On success, the
* [sqlite3_snapshot_get(D,S,P)] interface writes a pointer to the newly
* created [sqlite3_snapshot] object into *P and returns SQLITE_OK.
* If there is not already a read-transaction open on schema S when
* this function is called, one is opened automatically.
*
* If a read-transaction is opened by this function, then it is guaranteed
* that the returned snapshot object may not be invalidated by a database
* writer or checkpointer until after the read-transaction is closed. This
* is not guaranteed if a read-transaction is already open when this
* function is called. In that case, any subsequent write or checkpoint
* operation on the database may invalidate the returned snapshot handle,
* even while the read-transaction remains open.
*
* The following must be true for this function to succeed. If any of
* the following statements are false when sqlite3_snapshot_get() is
* called, SQLITE_ERROR is returned. The final value of *P is undefined
* in this case.
*
* <ul>
*   <li> The database handle must not be in [autocommit mode].
*
*   <li> Schema S of [database connection] D must be a [WAL mode] database.
*
*   <li> There must not be a write transaction open on schema S of database
*        connection D.
*
*   <li> One or more transactions must have been written to the current wal
*        file since it was created on disk (by any connection). This means
*        that a snapshot cannot be taken on a wal mode database with no wal
*        file immediately after it is first opened. At least one transaction
*        must be written to it first.
* </ul>
*
* This function may also return SQLITE_NOMEM.  If it is called with the
* database handle in autocommit mode but fails for some other reason,
* whether or not a read transaction is opened on schema S is undefined.
*
* The [sqlite3_snapshot] object returned from a successful call to
* [sqlite3_snapshot_get()] must be freed using [sqlite3_snapshot_free()]
* to avoid a memory leak.
*
* The [sqlite3_snapshot_get()] interface is only available when the
* [SQLITE_ENABLE_SNAPSHOT] compile-time option is used.
```

<a id="sym-603639"></a>

## sqlite3_snapshot_open

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 10969 · prototype

```
SQLITE_API SQLITE_EXPERIMENTAL int sqlite3_snapshot_open(sqlite3 * db,const char * zSchema,sqlite3_snapshot * pSnapshot)
```

Комментарий исходника

```
* CAPI3REF: Start a read transaction on an historical snapshot
* METHOD: sqlite3_snapshot
*
* ^The [sqlite3_snapshot_open(D,S,P)] interface either starts a new read
* transaction or upgrades an existing one for schema S of
* [database connection] D such that the read transaction refers to
* historical [snapshot] P, rather than the most recent change to the
* database. ^The [sqlite3_snapshot_open()] interface returns SQLITE_OK
* on success or an appropriate [error code] if it fails.
*
* ^In order to succeed, the database connection must not be in
* [autocommit mode] when [sqlite3_snapshot_open(D,S,P)] is called. If there
* is already a read transaction open on schema S, then the database handle
* must have no active statements (SELECT statements that have been passed
* to sqlite3_step() but not sqlite3_reset() or sqlite3_finalize()).
* SQLITE_ERROR is returned if either of these conditions is violated, or
* if schema S does not exist, or if the snapshot object is invalid.
*
* ^A call to sqlite3_snapshot_open() will fail to open if the specified
* snapshot has been overwritten by a [checkpoint]. In this case
* SQLITE_ERROR_SNAPSHOT is returned.
*
* If there is already a read transaction open when this function is
* invoked, then the same read transaction remains open (on the same
* database snapshot) if SQLITE_ERROR, SQLITE_BUSY or SQLITE_ERROR_SNAPSHOT
* is returned. If another error code - for example SQLITE_PROTOCOL or an
* SQLITE_IOERR error code - is returned, then the final state of the
* read transaction is undefined. If SQLITE_OK is returned, then the
* read transaction is now open on database snapshot P.
*
* ^(A call to [sqlite3_snapshot_open(D,S,P)] will fail if the
* database connection D does not know that the database file for
* schema S is in [WAL mode].  A database connection might not know
* that the database file is in [WAL mode] if there has been no prior
* I/O on that database connection, or if the database entered [WAL mode]
* after the most recent I/O on the database connection.)^
* (Hint: Run "[PRAGMA application_id]" against a newly opened
* database connection in order to make it ready to use snapshots.)
*
* The [sqlite3_snapshot_open()] interface is only available when the
* [SQLITE_ENABLE_SNAPSHOT] compile-time option is used.
```

<a id="sym-603640"></a>

## sqlite3_snapshot_free

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 10986 · prototype

```
SQLITE_API SQLITE_EXPERIMENTAL void sqlite3_snapshot_free(sqlite3_snapshot *)
```

Комментарий исходника

```
* CAPI3REF: Destroy a snapshot
* DESTRUCTOR: sqlite3_snapshot
*
* ^The [sqlite3_snapshot_free(P)] interface destroys [sqlite3_snapshot] P.
* The application must eventually free every [sqlite3_snapshot] object
* using this routine to avoid a memory leak.
*
* The [sqlite3_snapshot_free()] interface is only available when the
* [SQLITE_ENABLE_SNAPSHOT] compile-time option is used.
```

<a id="sym-603641"></a>

## sqlite3_snapshot_cmp

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 11013 · prototype

```
SQLITE_API SQLITE_EXPERIMENTAL int sqlite3_snapshot_cmp(sqlite3_snapshot * p1,sqlite3_snapshot * p2)
```

Комментарий исходника

```
* CAPI3REF: Compare the ages of two snapshot handles.
* METHOD: sqlite3_snapshot
*
* The sqlite3_snapshot_cmp(P1, P2) interface is used to compare the ages
* of two valid snapshot handles.
*
* If the two snapshot handles are not associated with the same database
* file, the result of the comparison is undefined.
*
* Additionally, the result of the comparison is only valid if both of the
* snapshot handles were obtained by calling sqlite3_snapshot_get() since the
* last time the wal file was deleted. The wal file is deleted when the
* database is changed back to rollback mode or when the number of database
* clients drops to zero. If either snapshot handle was obtained before the
* wal file was last deleted, the value returned by this function
* is undefined.
*
* Otherwise, this API returns a negative value if P1 refers to an older
* snapshot than P2, zero if the two handles refer to the same database
* snapshot, and a positive value if P1 is a newer snapshot than P2.
*
* This interface is only available if SQLite is compiled with the
* [SQLITE_ENABLE_SNAPSHOT] option.
```

<a id="sym-603642"></a>

## sqlite3_snapshot_recover

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 11041 · prototype

```
SQLITE_API SQLITE_EXPERIMENTAL int sqlite3_snapshot_recover(sqlite3 * db,const char * zDb)
```

Комментарий исходника

```
* CAPI3REF: Recover snapshots from a wal file
* METHOD: sqlite3_snapshot
*
* If a [WAL file] remains on disk after all database connections close
* (either through the use of the [SQLITE_FCNTL_PERSIST_WAL] [file control]
* or because the last process to have the database opened exited without
* calling [sqlite3_close()]) and a new connection is subsequently opened
* on that database and [WAL file], the [sqlite3_snapshot_open()] interface
* will only be able to open the last transaction added to the WAL file
* even though the WAL file contains other valid transactions.
*
* This function attempts to scan the WAL file associated with database zDb
* of database handle db and make all valid snapshots available to
* sqlite3_snapshot_open(). It is an error if there is already a read
* transaction open on the database, or if the database is not a WAL mode
* database.
*
* SQLITE_OK is returned if successful, or an SQLite error code otherwise.
*
* This interface is only available if SQLite is compiled with the
* [SQLITE_ENABLE_SNAPSHOT] option.
```

<a id="sym-603643"></a>

## sqlite3_serialize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 11086 · prototype

```
SQLITE_API unsigned char * sqlite3_serialize(sqlite3 * db,const char * zSchema,sqlite3_int64 * piSize,unsigned int mFlags)
```

[Разбор связанной реализации](symbols-0606.md#sym-605634)

Комментарий исходника

```
* CAPI3REF: Serialize a database
*
* The sqlite3_serialize(D,S,P,F) interface returns a pointer to memory
* that is a serialization of the S database on [database connection] D.
* If P is not a NULL pointer, then the size of the database in bytes
* is written into *P.
*
* For an ordinary on-disk database file, the serialization is just a
* copy of the disk file.  For an in-memory database or a "TEMP" database,
* the serialization is the same sequence of bytes which would be written
* to disk if that database where backed up to disk.
*
* The usual case is that sqlite3_serialize() copies the serialization of
* the database into memory obtained from [sqlite3_malloc64()] and returns
* a pointer to that memory.  The caller is responsible for freeing the
* returned value to avoid a memory leak.  However, if the F argument
* contains the SQLITE_SERIALIZE_NOCOPY bit, then no memory allocations
* are made, and the sqlite3_serialize() function will return a pointer
* to the contiguous memory representation of the database that SQLite
* is currently using for that database, or NULL if the no such contiguous
* memory representation of the database exists.  A contiguous memory
* representation of the database will usually only exist if there has
* been a prior call to [sqlite3_deserialize(D,S,...)] with the same
* values of D and S.
* The size of the database is written into *P even if the
* SQLITE_SERIALIZE_NOCOPY bit is set but no contiguous copy
* of the database exists.
*
* After the call, if the SQLITE_SERIALIZE_NOCOPY bit had been set,
* the returned buffer content will remain accessible and unchanged
* until either the next write operation on the connection or when
* the connection is closed, and applications must not modify the
* buffer. If the bit had been clear, the returned buffer will not
* be accessed by SQLite after the call.
*
* A call to sqlite3_serialize(D,S,P,F) might return NULL even if the
* SQLITE_SERIALIZE_NOCOPY bit is omitted from argument F if a memory
* allocation error occurs.
*
* This interface is omitted if SQLite is compiled with the
* [SQLITE_OMIT_DESERIALIZE] option.
```

<a id="sym-603644"></a>

## sqlite3_deserialize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 11152 · prototype

```
SQLITE_API int sqlite3_deserialize(sqlite3 * db,const char * zSchema,unsigned char * pData,sqlite3_int64 szDb,sqlite3_int64 szBuf,unsigned mFlags)
```

[Разбор связанной реализации](symbols-0606.md#sym-605635)

Комментарий исходника

```
* CAPI3REF: Deserialize a database
*
* The sqlite3_deserialize(D,S,P,N,M,F) interface causes the
* [database connection] D to disconnect from database S and then
* reopen S as an in-memory database based on the serialization contained
* in P.  The serialized database P is N bytes in size.  M is the size of
* the buffer P, which might be larger than N.  If M is larger than N, and
* the SQLITE_DESERIALIZE_READONLY bit is not set in F, then SQLite is
* permitted to add content to the in-memory database as long as the total
* size does not exceed M bytes.
*
* If the SQLITE_DESERIALIZE_FREEONCLOSE bit is set in F, then SQLite will
* invoke sqlite3_free() on the serialization buffer when the database
* connection closes.  If the SQLITE_DESERIALIZE_RESIZEABLE bit is set, then
* SQLite will try to increase the buffer size using sqlite3_realloc64()
* if writes on the database cause it to grow larger than M bytes.
*
* Applications must not modify the buffer P or invalidate it before
* the database connection D is closed.
*
* The sqlite3_deserialize() interface will fail with SQLITE_BUSY if the
* database is currently in a read transaction or is involved in a backup
* operation.
*
* It is not possible to deserialized into the TEMP database.  If the
* S argument to sqlite3_deserialize(D,S,P,N,M,F) is "temp" then the
* function returns SQLITE_ERROR.
*
* The deserialized database should not be in [WAL mode].  If the database
* is in WAL mode, then any attempt to use the database file will result
* in an [SQLITE_CANTOPEN] error.  The application can set the
* [file format version numbers] (bytes 18 and 19) of the input database P
* to 0x01 prior to invoking sqlite3_deserialize(D,S,P,N,M,F) to force the
* database file into rollback mode and work around this limitation.
*
* If sqlite3_deserialize(D,S,P,N,M,F) fails for any reason and if the
* SQLITE_DESERIALIZE_FREEONCLOSE bit is set in argument F, then
* [sqlite3_free()] is invoked on argument P prior to returning.
*
* This interface is omitted if SQLite is compiled with the
* [SQLITE_OMIT_DESERIALIZE] option.
```

<a id="sym-603645"></a>

## sqlite3_rtree_geometry_callback

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 11250 · prototype

```
SQLITE_API int sqlite3_rtree_geometry_callback(sqlite3 * db,const char * zGeom,int (* xGeom)(sqlite3_rtree_geometry *,int,sqlite3_rtree_dbl *,int *),void * pContext)
```

Комментарий исходника

```
* Register a geometry callback named zGeom that can be used as part of an
* R-Tree geometry query as follows:
*
*   SELECT ... FROM <rtree> WHERE <rtree col> MATCH $zGeom(... params ...)
```

<a id="sym-603646"></a>

## sqlite3_rtree_query_callback

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 11276 · prototype

```
SQLITE_API int sqlite3_rtree_query_callback(sqlite3 * db,const char * zQueryFunc,int (* xQueryFunc)(sqlite3_rtree_query_info *),void * pContext,void (* xDestructor)(void *))
```

[Разбор связанной реализации](symbols-0609.md#sym-608762)

Комментарий исходника

```
* Register a 2nd-generation geometry callback named zScore that can be
* used as part of an R-Tree geometry query as follows:
*
*   SELECT ... FROM <rtree> WHERE <rtree col> MATCH $zQueryFunc(... params ...)
```

<a id="sym-603647"></a>

## sqlite3session_create

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 11389 · prototype

```
SQLITE_API int sqlite3session_create(sqlite3 * db,const char * zDb,sqlite3_session ** ppSession)
```

[Разбор связанной реализации](symbols-0610.md#sym-609010)

Комментарий исходника

```
* CAPI3REF: Create A New Session Object
* CONSTRUCTOR: sqlite3_session
*
* Create a new session object attached to database handle db. If successful,
* a pointer to the new object is written to *ppSession and SQLITE_OK is
* returned. If an error occurs, *ppSession is set to NULL and an SQLite
* error code (e.g. SQLITE_NOMEM) is returned.
*
* It is possible to create multiple session objects attached to a single
* database handle.
*
* Session objects created using this function should be deleted using the
* [sqlite3session_delete()] function before the database handle that they
* are attached to is itself closed. If the database handle is closed before
* the session object is deleted, then the results of calling any session
* module function, including [sqlite3session_delete()] on the session object
* are undefined.
*
* Because the session module uses the [sqlite3_preupdate_hook()] API, it
* is not possible for an application to register a pre-update hook on a
* database handle that has one or more session objects attached. Nor is
* it possible to create a session object attached to a database handle for
* which a pre-update hook is already defined. The results of attempting
* either of these things are undefined.
*
* The session object will be used to create changesets for tables in
* database zDb, where zDb is either "main", or "temp", or the name of an
* attached database. It is not an error if database zDb is not attached
* to the database when the session object is created.
```

<a id="sym-603648"></a>

## sqlite3session_delete

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 11408 · prototype

```
SQLITE_API void sqlite3session_delete(sqlite3_session * pSession)
```

[Разбор связанной реализации](symbols-0610.md#sym-609012)

Комментарий исходника

```
* CAPI3REF: Delete A Session Object
* DESTRUCTOR: sqlite3_session
*
* Delete a session object previously allocated using
* [sqlite3session_create()]. Once a session object has been deleted, the
* results of attempting to use pSession with any other session module
* function are undefined.
*
* Session objects must be deleted before the database handle to which they
* are attached is closed. Refer to the documentation for
* [sqlite3session_create()] for details.
```

<a id="sym-603649"></a>

## sqlite3session_object_config

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 11419 · prototype

```
SQLITE_API int sqlite3session_object_config(sqlite3_session *,int op,void * pArg)
```

[Разбор связанной реализации](symbols-0610.md#sym-609036)

Комментарий исходника

```
* CAPI3REF: Configure a Session Object
* METHOD: sqlite3_session
*
* This method is used to configure a session object after it has been
* created. At present the only valid values for the second parameter are
* [SQLITE_SESSION_OBJCONFIG_SIZE] and [SQLITE_SESSION_OBJCONFIG_ROWID].
*
```

<a id="sym-603650"></a>

## sqlite3session_enable

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 11474 · prototype

```
SQLITE_API int sqlite3session_enable(sqlite3_session * pSession,int bEnable)
```

[Разбор связанной реализации](symbols-0610.md#sym-609032)

Комментарий исходника

```
* CAPI3REF: Enable Or Disable A Session Object
* METHOD: sqlite3_session
*
* Enable or disable the recording of changes by a session object. When
* enabled, a session object records changes made to the database. When
* disabled - it does not. A newly created session object is enabled.
* Refer to the documentation for [sqlite3session_changeset()] for further
* details regarding how enabling and disabling a session object affects
* the eventual changesets.
*
* Passing zero to this function disables the session. Passing a value
* greater than zero enables it. Passing a value less than zero is a
* no-op, and may be used to query the current state of the session.
*
* The return value indicates the final state of the session object: 0 if
* the session is disabled, or 1 if it is enabled.
```

<a id="sym-603651"></a>

## sqlite3session_indirect

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 11504 · prototype

```
SQLITE_API int sqlite3session_indirect(sqlite3_session * pSession,int bIndirect)
```

[Разбор связанной реализации](symbols-0610.md#sym-609033)

Комментарий исходника

```
* CAPI3REF: Set Or Clear the Indirect Change Flag
* METHOD: sqlite3_session
*
* Each change recorded by a session object is marked as either direct or
* indirect. A change is marked as indirect if either:
*
* <ul>
*   <li> The session object "indirect" flag is set when the change is
*        made, or
*   <li> The change is made by an SQL trigger or foreign key action
*        instead of directly as a result of a users SQL statement.
* </ul>
*
* If a single row is affected by more than one operation within a session,
* then the change is considered indirect if all operations meet the criteria
* for an indirect change above, or direct otherwise.
*
* This function is used to set, clear or query the session object indirect
* flag.  If the second argument passed to this function is zero, then the
* indirect flag is cleared. If it is greater than zero, the indirect flag
* is set. Passing a value less than zero does not modify the current value
* of the indirect flag, and may be used to query the current state of the
* indirect flag for the specified session object.
*
* The return value indicates the final state of the indirect flag: 0 if
* it is clear, or 1 if it is set.
```

<a id="sym-603652"></a>

## sqlite3session_attach

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 11564 · prototype

```
SQLITE_API int sqlite3session_attach(sqlite3_session * pSession,const char * zTab)
```

[Разбор связанной реализации](symbols-0610.md#sym-609014)

Комментарий исходника

```
* CAPI3REF: Attach A Table To A Session Object
* METHOD: sqlite3_session
*
* If argument zTab is not NULL, then it is the name of a table to attach
* to the session object passed as the first argument. All subsequent changes
* made to the table while the session object is enabled will be recorded. See
* documentation for [sqlite3session_changeset()] for further details.
*
* Or, if argument zTab is NULL, then changes are recorded for all tables
* in the database. If additional tables are added to the database (by
* executing "CREATE TABLE" statements) after this call is made, changes for
* the new tables are also recorded.
*
* Changes can only be recorded for tables that have a PRIMARY KEY explicitly
* defined as part of their CREATE TABLE statement. It does not matter if the
* PRIMARY KEY is an "INTEGER PRIMARY KEY" (rowid alias) or not. The PRIMARY
* KEY may consist of a single column, or may be a composite key.
*
* It is not an error if the named table does not exist in the database. Nor
* is it an error if the named table does not have a PRIMARY KEY. However,
* no changes will be recorded in either of these scenarios.
*
* Changes are not recorded for individual rows that have NULL values stored
* in one or more of their PRIMARY KEY columns.
*
* SQLITE_OK is returned if the call completes without error. Or, if an error
* occurs, an SQLite error code (e.g. SQLITE_NOMEM) is returned.
*
* <h3>Special sqlite_stat1 Handling</h3>
*
* As of SQLite version 3.22.0, the "sqlite_stat1" table is an exception to
* some of the rules above. In SQLite, the schema of sqlite_stat1 is:
*  <pre>
*  &nbsp;     CREATE TABLE sqlite_stat1(tbl,idx,stat)
*  </pre>
*
* Even though sqlite_stat1 does not have a PRIMARY KEY, changes are
* recorded for it as if the PRIMARY KEY is (tbl,idx). Additionally, changes
* are recorded for rows for which (idx IS NULL) is true. However, for such
* rows a zero-length blob (SQL value X'') is stored in the changeset or
* patchset instead of a NULL value. This allows such changesets to be
* manipulated by legacy implementations of sqlite3changeset_invert(),
* concat() and similar.
*
* The sqlite3changeset_apply() function automatically converts the
* zero-length blob back to a NULL value when updating the sqlite_stat1
* table. However, if the application calls sqlite3changeset_new(),
* sqlite3changeset_old() or sqlite3changeset_conflict on a changeset
* iterator directly (including on a changeset iterator passed to a
* conflict-handler callback) then the X'' value is returned. The application
* must translate X'' to NULL itself if required.
*
* Legacy (older than 3.22.0) versions of the sessions module cannot capture
* changes made to the sqlite_stat1 table. Legacy versions of the
* sqlite3changeset_apply() function silently ignore any modifications to the
* sqlite_stat1 table that are part of a changeset or patchset.
```

<a id="sym-603653"></a>

## sqlite3session_table_filter

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 11579 · prototype

```
SQLITE_API void sqlite3session_table_filter(sqlite3_session * pSession,int (* xFilter)(void * pCtx,const char * zTab),void * pCtx)
```

Комментарий исходника

```
* CAPI3REF: Set a table filter on a Session Object.
* METHOD: sqlite3_session
*
* The second argument (xFilter) is the "filter callback". For changes to rows
* in tables that are not attached to the Session object, the filter is called
* to determine whether changes to the table's rows should be tracked or not.
* If xFilter returns 0, changes are not tracked. Note that once a table is
* attached, xFilter will not be called again.
```

<a id="sym-603654"></a>

## sqlite3session_changeset

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 11693 · prototype

```
SQLITE_API int sqlite3session_changeset(sqlite3_session * pSession,int * pnChangeset,void ** ppChangeset)
```

[Разбор связанной реализации](symbols-0610.md#sym-609028)

Комментарий исходника

```
* CAPI3REF: Generate A Changeset From A Session Object
* METHOD: sqlite3_session
*
* Obtain a changeset containing changes to the tables attached to the
* session object passed as the first argument. If successful,
* set *ppChangeset to point to a buffer containing the changeset
* and *pnChangeset to the size of the changeset in bytes before returning
* SQLITE_OK. If an error occurs, set both *ppChangeset and *pnChangeset to
* zero and return an SQLite error code.
*
* A changeset consists of zero or more INSERT, UPDATE and/or DELETE changes,
* each representing a change to a single row of an attached table. An INSERT
* change contains the values of each field of a new database row. A DELETE
* contains the original values of each field of a deleted database row. An
* UPDATE change contains the original values of each field of an updated
* database row along with the updated values for each updated non-primary-key
* column. It is not possible for an UPDATE change to represent a change that
* modifies the values of primary key columns. If such a change is made, it
* is represented in a changeset as a DELETE followed by an INSERT.
*
* Changes are not recorded for rows that have NULL values stored in one or
* more of their PRIMARY KEY columns. If such a row is inserted or deleted,
* no corresponding change is present in the changesets returned by this
* function. If an existing row with one or more NULL values stored in
* PRIMARY KEY columns is updated so that all PRIMARY KEY columns are non-NULL,
* only an INSERT is appears in the changeset. Similarly, if an existing row
* with non-NULL PRIMARY KEY values is updated so that one or more of its
* PRIMARY KEY columns are set to NULL, the resulting changeset contains a
* DELETE change only.
*
* The contents of a changeset may be traversed using an iterator created
* using the [sqlite3changeset_start()] API. A changeset may be applied to
* a database with a compatible schema using the [sqlite3changeset_apply()]
* API.
*
* Within a changeset generated by this function, all changes related to a
* single table are grouped together. In other words, when iterating through
* a changeset or when applying a changeset to a database, all changes related
* to a single table are processed before moving on to the next table. Tables
* are sorted in the same order in which they were attached (or auto-attached)
* to the sqlite3_session object. The order in which the changes related to
* a single table are stored is undefined.
*
* Following a successful call to this function, it is the responsibility of
* the caller to eventually free the buffer that *ppChangeset points to using
* [sqlite3_free()].
*
* <h3>Changeset Generation</h3>
*
* Once a table has been attached to a session object, the session object
* records the primary key values of all new rows inserted into the table.
* It also records the original primary key and other column values of any
* deleted or updated rows. For each unique primary key value, data is only
* recorded once - the first time a row with said primary key is inserted,
* updated or deleted in the lifetime of the session.
*
* There is one exception to the previous paragraph: when a row is inserted,
* updated or deleted, if one or more of its primary key columns contain a
* NULL value, no record of the change is made.
*
* The session object therefore accumulates two types of records - those
* that consist of primary key values only (created when the user inserts
* a new record) and those that consist of the primary key values and the
* original values of other table columns (created when the users deletes
* or updates a record).
*
* When this function is called, the requested changeset is created using
* both the accumulated records and the current contents of the database
* file. Specifically:
*
* <ul>
*   <li> For each record generated by an insert, the database is queried
*        for a row with a matching primary key. If one is found, an INSERT
*        change is added to the changeset. If no such row is found, no change
*        is added to the changeset.
*
*   <li> For each record generated by an update or delete, the database is
*        queried for a row with a matching primary key. If such a row is
*        found and one or more of the non-primary key fields have been
*        modified from their original values, an UPDATE change is added to
*        the changeset. Or, if no such row is found in the table, a DELETE
*        change is added to the changeset. If there is a row with a matching
*        primary key in the database, but all fields contain their original
*        values, no change is added to the changeset.
* </ul>
*
* This means, amongst other things, that if a row is inserted and then later
* deleted while a session object is active, neither the insert nor the delete
* will be present in the changeset. Or if a row is deleted and then later a
* row with the same primary key values inserted while a session object is
* active, the resulting changeset will contain an UPDATE change instead of
* a DELETE and an INSERT.
*
* When a session object is disabled (see the [sqlite3session_enable()] API),
* it does not accumulate records when rows are inserted, updated or deleted.
* This may appear to have some counter-intuitive effects if a single row
* is written to more than once during a session. For example, if a row
* is inserted while a session object is enabled, then later deleted while
* the same session object is disabled, no INSERT record will appear in the
* changeset, even though the delete took place while the session was disabled.
* Or, if one field of a row is updated while a session is disabled, and
* another field of the same row is updated while the session is enabled, the
* resulting changeset will contain an UPDATE change that updates both fields.
```

<a id="sym-603655"></a>

## sqlite3session_changeset_size

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 11713 · prototype

```
SQLITE_API sqlite3_int64 sqlite3session_changeset_size(sqlite3_session * pSession)
```

[Разбор связанной реализации](symbols-0610.md#sym-609037)

Комментарий исходника

```
* CAPI3REF: Return An Upper-limit For The Size Of The Changeset
* METHOD: sqlite3_session
*
* By default, this function always returns 0. For it to return
* a useful result, the sqlite3_session object must have been configured
* to enable this API using sqlite3session_object_config() with the
* SQLITE_SESSION_OBJCONFIG_SIZE verb.
*
* When enabled, this function returns an upper limit, in bytes, for the size
* of the changeset that might be produced if sqlite3session_changeset() were
* called. The final changeset size might be equal to or smaller than the
* size in bytes returned by this function.
```

<a id="sym-603656"></a>

## sqlite3session_diff

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 11772 · prototype

```
SQLITE_API int sqlite3session_diff(sqlite3_session * pSession,const char * zFromDb,const char * zTbl,char ** pzErrMsg)
```

[Разбор связанной реализации](symbols-0610.md#sym-609009)

Комментарий исходника

```
* CAPI3REF: Load The Difference Between Tables Into A Session
* METHOD: sqlite3_session
*
* If it is not already attached to the session object passed as the first
* argument, this function attaches table zTbl in the same manner as the
* [sqlite3session_attach()] function. If zTbl does not exist, or if it
* does not have a primary key, this function is a no-op (but does not return
* an error).
*
* Argument zFromDb must be the name of a database ("main", "temp" etc.)
* attached to the same database handle as the session object that contains
* a table compatible with the table attached to the session by this function.
* A table is considered compatible if it:
*
* <ul>
*   <li> Has the same name,
*   <li> Has the same set of columns declared in the same order, and
*   <li> Has the same PRIMARY KEY definition.
* </ul>
*
* If the tables are not compatible, SQLITE_SCHEMA is returned. If the tables
* are compatible but do not have any PRIMARY KEY columns, it is not an error
* but no changes are added to the session object. As with other session
* APIs, tables without PRIMARY KEYs are simply ignored.
*
* This function adds a set of changes to the session object that could be
* used to update the table in database zFrom (call this the "from-table")
* so that its content is the same as the table attached to the session
* object (call this the "to-table"). Specifically:
*
* <ul>
*   <li> For each row (primary key) that exists in the to-table but not in
*     the from-table, an INSERT record is added to the session object.
*
*   <li> For each row (primary key) that exists in the to-table but not in
*     the from-table, a DELETE record is added to the session object.
*
*   <li> For each row (primary key) that exists in both tables, but features
*     different non-PK values in each, an UPDATE record is added to the
*     session.
* </ul>
*
* To clarify, if this function is called and then a changeset constructed
* using [sqlite3session_changeset()], then after applying that changeset to
* database zFrom the contents of the two compatible tables would be
* identical.
*
* It an error if database zFrom does not exist or does not contain the
* required compatible table.
*
* If the operation is successful, SQLITE_OK is returned. Otherwise, an SQLite
* error code. In this case, if argument pzErrMsg is not NULL, *pzErrMsg
* may be set to point to a buffer containing an English language error
* message. It is the responsibility of the caller to free this buffer using
* sqlite3_free().
```

<a id="sym-603657"></a>

## sqlite3session_patchset

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 11809 · prototype

```
SQLITE_API int sqlite3session_patchset(sqlite3_session * pSession,int * pnPatchset,void ** ppPatchset)
```

[Разбор связанной реализации](symbols-0610.md#sym-609031)

Комментарий исходника

```
* CAPI3REF: Generate A Patchset From A Session Object
* METHOD: sqlite3_session
*
* The differences between a patchset and a changeset are that:
*
* <ul>
*   <li> DELETE records consist of the primary key fields only. The
*        original values of other fields are omitted.
*   <li> The original values of any modified fields are omitted from
*        UPDATE records.
* </ul>
*
* A patchset blob may be used with up to date versions of all
* sqlite3changeset_xxx API functions except for sqlite3changeset_invert(),
* which returns SQLITE_CORRUPT if it is passed a patchset. Similarly,
* attempting to use a patchset blob with old versions of the
* sqlite3changeset_xxx APIs also provokes an SQLITE_CORRUPT error.
*
* Because the non-primary key "old.*" fields are omitted, no
* SQLITE_CHANGESET_DATA conflicts can be detected or reported if a patchset
* is passed to the sqlite3changeset_apply() API. Other conflict types work
* in the same way as for changesets.
*
* Changes within a patchset are ordered in the same way as for changesets
* generated by the sqlite3session_changeset() function (i.e. all changes for
* a single table are grouped together, tables appear in the order in which
* they were attached to the session object).
```

<a id="sym-603658"></a>

## sqlite3session_isempty

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 11830 · prototype

```
SQLITE_API int sqlite3session_isempty(sqlite3_session * pSession)
```

[Разбор связанной реализации](symbols-0610.md#sym-609034)

Комментарий исходника

```
* CAPI3REF: Test if a changeset has recorded any changes.
*
* Return non-zero if no changes to attached tables have been recorded by
* the session object passed as the first argument. Otherwise, if one or
* more changes have been recorded, return zero.
*
* Even if this function returns zero, it is possible that calling
* [sqlite3session_changeset()] on the session handle may still return a
* changeset that contains no changes. This can happen when a row in
* an attached table is modified and then later on the original values
* are restored. However, if this function returns non-zero, then it is
* guaranteed that a call to sqlite3session_changeset() will return a
* changeset containing zero changes.
```

<a id="sym-603659"></a>

## sqlite3session_memory_used

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 11838 · prototype

```
SQLITE_API sqlite3_int64 sqlite3session_memory_used(sqlite3_session * pSession)
```

[Разбор связанной реализации](symbols-0610.md#sym-609035)

Комментарий исходника

```
* CAPI3REF: Query for the amount of heap memory used by a session object.
*
* This API returns the total amount of heap memory in bytes currently
* used by the session object passed as the only argument.
```

<a id="sym-603660"></a>

## sqlite3changeset_start

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 11881 · prototype

```
SQLITE_API int sqlite3changeset_start(sqlite3_changeset_iter ** pp,int nChangeset,void * pChangeset)
```

[Разбор связанной реализации](symbols-0610.md#sym-609039)

Комментарий исходника

```
* CAPI3REF: Create An Iterator To Traverse A Changeset
* CONSTRUCTOR: sqlite3_changeset_iter
*
* Create an iterator used to iterate through the contents of a changeset.
* If successful, *pp is set to point to the iterator handle and SQLITE_OK
* is returned. Otherwise, if an error occurs, *pp is set to zero and an
* SQLite error code is returned.
*
* The following functions can be used to advance and query a changeset
* iterator created by this function:
*
* <ul>
*   <li> [sqlite3changeset_next()]
*   <li> [sqlite3changeset_op()]
*   <li> [sqlite3changeset_new()]
*   <li> [sqlite3changeset_old()]
* </ul>
*
* It is the responsibility of the caller to eventually destroy the iterator
* by passing it to [sqlite3changeset_finalize()]. The buffer containing the
* changeset (pChangeset) must remain valid until after the iterator is
* destroyed.
*
* Assuming the changeset blob was created by one of the
* [sqlite3session_changeset()], [sqlite3changeset_concat()] or
* [sqlite3changeset_invert()] functions, all changes within the changeset
* that apply to a single table are grouped together. This means that when
* an application iterates through a changeset using an iterator created by
* this function, all changes that relate to a single table are visited
* consecutively. There is no chance that the iterator will visit a change
* the applies to table X, then one for table Y, and then later on visit
* another change for table X.
*
* The behavior of sqlite3changeset_start_v2() and its streaming equivalent
* may be modified by passing a combination of
* [SQLITE_CHANGESETSTART_INVERT | supported flags] as the 4th parameter.
*
* Note that the sqlite3changeset_start_v2() API is still <b>experimental</b>
* and therefore subject to change.
```

<a id="sym-603661"></a>

## sqlite3changeset_start_v2

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 11886 · prototype

```
SQLITE_API int sqlite3changeset_start_v2(sqlite3_changeset_iter ** pp,int nChangeset,void * pChangeset,int flags)
```

[Разбор связанной реализации](symbols-0610.md#sym-609040)

<a id="sym-603662"></a>

## sqlite3changeset_next

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 11930 · prototype

```
SQLITE_API int sqlite3changeset_next(sqlite3_changeset_iter * pIter)
```

[Разбор связанной реализации](symbols-0610.md#sym-609053)

Комментарий исходника

```
* CAPI3REF: Advance A Changeset Iterator
* METHOD: sqlite3_changeset_iter
*
* This function may only be used with iterators created by the function
* [sqlite3changeset_start()]. If it is called on an iterator passed to
* a conflict-handler callback by [sqlite3changeset_apply()], SQLITE_MISUSE
* is returned and the call has no effect.
*
* Immediately after an iterator is created by sqlite3changeset_start(), it
* does not point to any change in the changeset. Assuming the changeset
* is not empty, the first call to this function advances the iterator to
* point to the first change in the changeset. Each subsequent call advances
* the iterator to point to the next change in the changeset (if any). If
* no error occurs and the iterator points to a valid change after a call
* to sqlite3changeset_next() has advanced it, SQLITE_ROW is returned.
* Otherwise, if all changes in the changeset have already been visited,
* SQLITE_DONE is returned.
*
* If an error occurs, an SQLite error code is returned. Possible error
* codes include SQLITE_CORRUPT (if the changeset buffer is corrupt) or
* SQLITE_NOMEM.
```

<a id="sym-603663"></a>

## sqlite3changeset_op

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 11964 · prototype

```
SQLITE_API int sqlite3changeset_op(sqlite3_changeset_iter * pIter,const char ** pzTab,int * pnCol,int * pOp,int * pbIndirect)
```

[Разбор связанной реализации](symbols-0610.md#sym-609054)

Комментарий исходника

```
* CAPI3REF: Obtain The Current Operation From A Changeset Iterator
* METHOD: sqlite3_changeset_iter
*
* The pIter argument passed to this function may either be an iterator
* passed to a conflict-handler by [sqlite3changeset_apply()], or an iterator
* created by [sqlite3changeset_start()]. In the latter case, the most recent
* call to [sqlite3changeset_next()] must have returned [SQLITE_ROW]. If this
* is not the case, this function returns [SQLITE_MISUSE].
*
* Arguments pOp, pnCol and pzTab may not be NULL. Upon return, three
* outputs are set through these pointers:
*
* *pOp is set to one of [SQLITE_INSERT], [SQLITE_DELETE] or [SQLITE_UPDATE],
* depending on the type of change that the iterator currently points to;
*
* *pnCol is set to the number of columns in the table affected by the change; and
*
* *pzTab is set to point to a nul-terminated utf-8 encoded string containing
* the name of the table affected by the current change. The buffer remains
* valid until either sqlite3changeset_next() is called on the iterator
* or until the conflict-handler function returns.
*
* If pbIndirect is not NULL, then *pbIndirect is set to true (1) if the change
* is an indirect change, or false (0) otherwise. See the documentation for
* [sqlite3session_indirect()] for a description of direct and indirect
* changes.
*
* If no error occurs, SQLITE_OK is returned. If an error does occur, an
* SQLite error code is returned. The values of the output variables may not
* be trusted in this case.
```

<a id="sym-603664"></a>

## sqlite3changeset_pk

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 11998 · prototype

```
SQLITE_API int sqlite3changeset_pk(sqlite3_changeset_iter * pIter,unsigned char ** pabPK,int * pnCol)
```

[Разбор связанной реализации](symbols-0610.md#sym-609055)

Комментарий исходника

```
* CAPI3REF: Obtain The Primary Key Definition Of A Table
* METHOD: sqlite3_changeset_iter
*
* For each modified table, a changeset includes the following:
*
* <ul>
*   <li> The number of columns in the table, and
*   <li> Which of those columns make up the tables PRIMARY KEY.
* </ul>
*
* This function is used to find which columns comprise the PRIMARY KEY of
* the table modified by the change that iterator pIter currently points to.
* If successful, *pabPK is set to point to an array of nCol entries, where
* nCol is the number of columns in the table. Elements of *pabPK are set to
* 0x01 if the corresponding column is part of the tables primary key, or
* 0x00 if it is not.
*
* If argument pnCol is not NULL, then *pnCol is set to the number of columns
* in the table.
*
* If this function is called when the iterator does not point to a valid
* entry, SQLITE_MISUSE is returned and the output variables zeroed. Otherwise,
* SQLITE_OK is returned and the output variables populated as described
* above.
```

<a id="sym-603665"></a>

## sqlite3changeset_old

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 12029 · prototype

```
SQLITE_API int sqlite3changeset_old(sqlite3_changeset_iter * pIter,int iVal,sqlite3_value ** ppValue)
```

[Разбор связанной реализации](symbols-0610.md#sym-609056)

Комментарий исходника

```
* CAPI3REF: Obtain old.* Values From A Changeset Iterator
* METHOD: sqlite3_changeset_iter
*
* The pIter argument passed to this function may either be an iterator
* passed to a conflict-handler by [sqlite3changeset_apply()], or an iterator
* created by [sqlite3changeset_start()]. In the latter case, the most recent
* call to [sqlite3changeset_next()] must have returned SQLITE_ROW.
* Furthermore, it may only be called if the type of change that the iterator
* currently points to is either [SQLITE_DELETE] or [SQLITE_UPDATE]. Otherwise,
* this function returns [SQLITE_MISUSE] and sets *ppValue to NULL.
*
* Argument iVal must be greater than or equal to 0, and less than the number
* of columns in the table affected by the current change. Otherwise,
* [SQLITE_RANGE] is returned and *ppValue is set to NULL.
*
* If successful, this function sets *ppValue to point to a protected
* sqlite3_value object containing the iVal'th value from the vector of
* original row values stored as part of the UPDATE or DELETE change and
* returns SQLITE_OK. The name of the function comes from the fact that this
* is similar to the "old.*" columns available to update or delete triggers.
*
* If some other error occurs (e.g. an OOM condition), an SQLite error code
* is returned and *ppValue is set to NULL.
```

<a id="sym-603666"></a>

## sqlite3changeset_new

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 12063 · prototype

```
SQLITE_API int sqlite3changeset_new(sqlite3_changeset_iter * pIter,int iVal,sqlite3_value ** ppValue)
```

[Разбор связанной реализации](symbols-0610.md#sym-609057)

Комментарий исходника

```
* CAPI3REF: Obtain new.* Values From A Changeset Iterator
* METHOD: sqlite3_changeset_iter
*
* The pIter argument passed to this function may either be an iterator
* passed to a conflict-handler by [sqlite3changeset_apply()], or an iterator
* created by [sqlite3changeset_start()]. In the latter case, the most recent
* call to [sqlite3changeset_next()] must have returned SQLITE_ROW.
* Furthermore, it may only be called if the type of change that the iterator
* currently points to is either [SQLITE_UPDATE] or [SQLITE_INSERT]. Otherwise,
* this function returns [SQLITE_MISUSE] and sets *ppValue to NULL.
*
* Argument iVal must be greater than or equal to 0, and less than the number
* of columns in the table affected by the current change. Otherwise,
* [SQLITE_RANGE] is returned and *ppValue is set to NULL.
*
* If successful, this function sets *ppValue to point to a protected
* sqlite3_value object containing the iVal'th value from the vector of
* new row values stored as part of the UPDATE or INSERT change and
* returns SQLITE_OK. If the change is an UPDATE and does not include
* a new value for the requested column, *ppValue is set to NULL and
* SQLITE_OK returned. The name of the function comes from the fact that
* this is similar to the "new.*" columns available to update or delete
* triggers.
*
* If some other error occurs (e.g. an OOM condition), an SQLite error code
* is returned and *ppValue is set to NULL.
```

<a id="sym-603667"></a>

## sqlite3changeset_conflict

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 12091 · prototype

```
SQLITE_API int sqlite3changeset_conflict(sqlite3_changeset_iter * pIter,int iVal,sqlite3_value ** ppValue)
```

[Разбор связанной реализации](symbols-0610.md#sym-609058)

Комментарий исходника

```
* CAPI3REF: Obtain Conflicting Row Values From A Changeset Iterator
* METHOD: sqlite3_changeset_iter
*
* This function should only be used with iterator objects passed to a
* conflict-handler callback by [sqlite3changeset_apply()] with either
* [SQLITE_CHANGESET_DATA] or [SQLITE_CHANGESET_CONFLICT]. If this function
* is called on any other iterator, [SQLITE_MISUSE] is returned and *ppValue
* is set to NULL.
*
* Argument iVal must be greater than or equal to 0, and less than the number
* of columns in the table affected by the current change. Otherwise,
* [SQLITE_RANGE] is returned and *ppValue is set to NULL.
*
* If successful, this function sets *ppValue to point to a protected
* sqlite3_value object containing the iVal'th value from the
* "conflicting row" associated with the current conflict-handler callback
* and returns SQLITE_OK.
*
* If some other error occurs (e.g. an OOM condition), an SQLite error code
* is returned and *ppValue is set to NULL.
```

<a id="sym-603668"></a>

## sqlite3changeset_fk_conflicts

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 12108 · prototype

```
SQLITE_API int sqlite3changeset_fk_conflicts(sqlite3_changeset_iter * pIter,int * pnOut)
```

[Разбор связанной реализации](symbols-0610.md#sym-609059)

Комментарий исходника

```
* CAPI3REF: Determine The Number Of Foreign Key Constraint Violations
* METHOD: sqlite3_changeset_iter
*
* This function may only be called with an iterator passed to an
* SQLITE_CHANGESET_FOREIGN_KEY conflict handler callback. In this case
* it sets the output variable to the total number of known foreign key
* violations in the destination database and returns SQLITE_OK.
*
* In all other cases this function returns SQLITE_MISUSE.
```

<a id="sym-603669"></a>

## sqlite3changeset_finalize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 12144 · prototype

```
SQLITE_API int sqlite3changeset_finalize(sqlite3_changeset_iter * pIter)
```

[Разбор связанной реализации](symbols-0610.md#sym-609060)

Комментарий исходника

```
* CAPI3REF: Finalize A Changeset Iterator
* METHOD: sqlite3_changeset_iter
*
* This function is used to finalize an iterator allocated with
* [sqlite3changeset_start()].
*
* This function should only be called on iterators created using the
* [sqlite3changeset_start()] function. If an application calls this
* function with an iterator passed to a conflict-handler by
* [sqlite3changeset_apply()], [SQLITE_MISUSE] is immediately returned and the
* call has no effect.
*
* If an error was encountered within a call to an sqlite3changeset_xxx()
* function (for example an [SQLITE_CORRUPT] in [sqlite3changeset_next()] or an
* [SQLITE_NOMEM] in [sqlite3changeset_new()]) then an error code corresponding
* to that error is returned by this function. Otherwise, SQLITE_OK is
* returned. This is to allow the following pattern (pseudo-code):
*
* <pre>
*   sqlite3changeset_start();
*   while( SQLITE_ROW==sqlite3changeset_next() ){
*     // Do something with change.
*   }
*   rc = sqlite3changeset_finalize();
*   if( rc!=SQLITE_OK ){
*     // An error has occurred
*   }
* </pre>
```

<a id="sym-603670"></a>

## sqlite3changeset_invert

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 12174 · prototype

```
SQLITE_API int sqlite3changeset_invert(int nIn,const void * pIn,int * pnOut,void ** ppOut)
```

[Разбор связанной реализации](symbols-0610.md#sym-609062)

Комментарий исходника

```
* CAPI3REF: Invert A Changeset
*
* This function is used to "invert" a changeset object. Applying an inverted
* changeset to a database reverses the effects of applying the uninverted
* changeset. Specifically:
*
* <ul>
*   <li> Each DELETE change is changed to an INSERT, and
*   <li> Each INSERT change is changed to a DELETE, and
*   <li> For each UPDATE change, the old.* and new.* values are exchanged.
* </ul>
*
* This function does not change the order in which changes appear within
* the changeset. It merely reverses the sense of each individual change.
*
* If successful, a pointer to a buffer containing the inverted changeset
* is stored in *ppOut, the size of the same buffer is stored in *pnOut, and
* SQLITE_OK is returned. If an error occurs, both *pnOut and *ppOut are
* zeroed and an SQLite error code returned.
*
* It is the responsibility of the caller to eventually call sqlite3_free()
* on the *ppOut pointer to free the buffer allocation following a successful
* call to this function.
*
* WARNING/TODO: This function currently assumes that the input is a valid
* changeset. If it is not, the results are undefined.
```

<a id="sym-603671"></a>

## sqlite3changeset_concat

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 12205 · prototype

```
SQLITE_API int sqlite3changeset_concat(int nA,void * pA,int nB,void * pB,int * pnOut,void ** ppOut)
```

[Разбор связанной реализации](symbols-0610.md#sym-609099)

Комментарий исходника

```
* CAPI3REF: Concatenate Two Changeset Objects
*
* This function is used to concatenate two changesets, A and B, into a
* single changeset. The result is a changeset equivalent to applying
* changeset A followed by changeset B.
*
* This function combines the two input changesets using an
* sqlite3_changegroup object. Calling it produces similar results as the
* following code fragment:
*
* <pre>
*   sqlite3_changegroup *pGrp;
*   rc = sqlite3_changegroup_new(&pGrp);
*   if( rc==SQLITE_OK ) rc = sqlite3changegroup_add(pGrp, nA, pA);
*   if( rc==SQLITE_OK ) rc = sqlite3changegroup_add(pGrp, nB, pB);
*   if( rc==SQLITE_OK ){
*     rc = sqlite3changegroup_output(pGrp, pnOut, ppOut);
*   }else{
*     *ppOut = 0;
*     *pnOut = 0;
*   }
* </pre>
*
* Refer to the sqlite3_changegroup documentation below for details.
```

<a id="sym-603672"></a>

## sqlite3changeset_upgrade

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 12218 · prototype

```
SQLITE_API int sqlite3changeset_upgrade(sqlite3 * db,const char * zDb,int nIn,const void * pIn,int * pnOut,void ** ppOut)
```

Комментарий исходника

```
* CAPI3REF: Upgrade the Schema of a Changeset/Patchset
```

<a id="sym-603673"></a>

## sqlite3changegroup_new

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 12271 · prototype

```
SQLITE_API int sqlite3changegroup_new(sqlite3_changegroup ** pp)
```

[Разбор связанной реализации](symbols-0610.md#sym-609091)

Комментарий исходника

```
* CAPI3REF: Create A New Changegroup Object
* CONSTRUCTOR: sqlite3_changegroup
*
* An sqlite3_changegroup object is used to combine two or more changesets
* (or patchsets) into a single changeset (or patchset). A single changegroup
* object may combine changesets or patchsets, but not both. The output is
* always in the same format as the input.
*
* If successful, this function returns SQLITE_OK and populates (*pp) with
* a pointer to a new sqlite3_changegroup object before returning. The caller
* should eventually free the returned object using a call to
* sqlite3changegroup_delete(). If an error occurs, an SQLite error code
* (i.e. SQLITE_NOMEM) is returned and *pp is set to NULL.
*
* The usual usage pattern for an sqlite3_changegroup object is as follows:
*
* <ul>
*   <li> It is created using a call to sqlite3changegroup_new().
*
*   <li> Zero or more changesets (or patchsets) are added to the object
*        by calling sqlite3changegroup_add().
*
*   <li> The result of combining all input changesets together is obtained
*        by the application via a call to sqlite3changegroup_output().
*
*   <li> The object is deleted using a call to sqlite3changegroup_delete().
* </ul>
*
* Any number of calls to add() and output() may be made between the calls to
* new() and delete(), and in any order.
*
* As well as the regular sqlite3changegroup_add() and
* sqlite3changegroup_output() functions, also available are the streaming
* versions sqlite3changegroup_add_strm() and sqlite3changegroup_output_strm().
```

<a id="sym-603674"></a>

## sqlite3changegroup_schema

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 12303 · prototype

```
SQLITE_API int sqlite3changegroup_schema(sqlite3_changegroup *,sqlite3 *,const char * zDb)
```

[Разбор связанной реализации](symbols-0610.md#sym-609092)

Комментарий исходника

```
* CAPI3REF: Add a Schema to a Changegroup
* METHOD: sqlite3_changegroup_schema
*
* This method may be used to optionally enforce the rule that the changesets
* added to the changegroup handle must match the schema of database zDb
* ("main", "temp", or the name of an attached database). If
* sqlite3changegroup_add() is called to add a changeset that is not compatible
* with the configured schema, SQLITE_SCHEMA is returned and the changegroup
* object is left in an undefined state.
*
* A changeset schema is considered compatible with the database schema in
* the same way as for sqlite3changeset_apply(). Specifically, for each
* table in the changeset, there exists a database table with:
*
* <ul>
*   <li> The name identified by the changeset, and
*   <li> at least as many columns as recorded in the changeset, and
*   <li> the primary key columns in the same position as recorded in
*        the changeset.
* </ul>
*
* The output of the changegroup object always has the same schema as the
* database nominated using this function. In cases where changesets passed
* to sqlite3changegroup_add() have fewer columns than the corresponding table
* in the database schema, these are filled in using the default column
* values from the database schema. This makes it possible to combined
* changesets that have different numbers of columns for a single table
* within a changegroup, provided that they are otherwise compatible.
```

<a id="sym-603675"></a>

## sqlite3changegroup_add

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 12386 · prototype

```
SQLITE_API int sqlite3changegroup_add(sqlite3_changegroup *,int nData,void * pData)
```

[Разбор связанной реализации](symbols-0610.md#sym-609093)

Комментарий исходника

```
* CAPI3REF: Add A Changeset To A Changegroup
* METHOD: sqlite3_changegroup
*
* Add all changes within the changeset (or patchset) in buffer pData (size
* nData bytes) to the changegroup.
*
* If the buffer contains a patchset, then all prior calls to this function
* on the same changegroup object must also have specified patchsets. Or, if
* the buffer contains a changeset, so must have the earlier calls to this
* function. Otherwise, SQLITE_ERROR is returned and no changes are added
* to the changegroup.
*
* Rows within the changeset and changegroup are identified by the values in
* their PRIMARY KEY columns. A change in the changeset is considered to
* apply to the same row as a change already present in the changegroup if
* the two rows have the same primary key.
*
* Changes to rows that do not already appear in the changegroup are
* simply copied into it. Or, if both the new changeset and the changegroup
* contain changes that apply to a single row, the final contents of the
* changegroup depends on the type of each change, as follows:
*
* <table border=1 style="margin-left:8ex;margin-right:8ex">
*   <tr><th style="white-space:pre">Existing Change  </th>
*       <th style="white-space:pre">New Change       </th>
*       <th>Output Change
*   <tr><td>INSERT <td>INSERT <td>
*       The new change is ignored. This case does not occur if the new
*       changeset was recorded immediately after the changesets already
*       added to the changegroup.
*   <tr><td>INSERT <td>UPDATE <td>
*       The INSERT change remains in the changegroup. The values in the
*       INSERT change are modified as if the row was inserted by the
*       existing change and then updated according to the new change.
*   <tr><td>INSERT <td>DELETE <td>
*       The existing INSERT is removed from the changegroup. The DELETE is
*       not added.
*   <tr><td>UPDATE <td>INSERT <td>
*       The new change is ignored. This case does not occur if the new
*       changeset was recorded immediately after the changesets already
*       added to the changegroup.
*   <tr><td>UPDATE <td>UPDATE <td>
*       The existing UPDATE remains within the changegroup. It is amended
*       so that the accompanying values are as if the row was updated once
*       by the existing change and then again by the new change.
*   <tr><td>UPDATE <td>DELETE <td>
*       The existing UPDATE is replaced by the new DELETE within the
*       changegroup.
*   <tr><td>DELETE <td>INSERT <td>
*       If one or more of the column values in the row inserted by the
*       new change differ from those in the row deleted by the existing
*       change, the existing DELETE is replaced by an UPDATE within the
*       changegroup. Otherwise, if the inserted row is exactly the same
*       as the deleted row, the existing DELETE is simply discarded.
*   <tr><td>DELETE <td>UPDATE <td>
*       The new change is ignored. This case does not occur if the new
*       changeset was recorded immediately after the changesets already
*       added to the changegroup.
*   <tr><td>DELETE <td>DELETE <td>
*       The new change is ignored. This case does not occur if the new
*       changeset was recorded immediately after the changesets already
*       added to the changegroup.
* </table>
*
* If the new changeset contains changes to a table that is already present
* in the changegroup, then the number of columns and the position of the
* primary key columns for the table must be consistent. If this is not the
* case, this function fails with SQLITE_SCHEMA. Except, if the changegroup
* object has been configured with a database schema using the
* sqlite3changegroup_schema() API, then it is possible to combine changesets
* with different numbers of columns for a single table, provided that
* they are otherwise compatible.
*
* If the input changeset appears to be corrupt and the corruption is
* detected, SQLITE_CORRUPT is returned. Or, if an out-of-memory condition
* occurs during processing, this function returns SQLITE_NOMEM.
*
* In all cases, if an error occurs the state of the final contents of the
* changegroup is undefined. If no error occurs, SQLITE_OK is returned.
```

<a id="sym-603676"></a>

## sqlite3changegroup_add_change

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 12405 · prototype

```
SQLITE_API int sqlite3changegroup_add_change(sqlite3_changegroup *,sqlite3_changeset_iter *)
```

[Разбор связанной реализации](symbols-0610.md#sym-609094)

Комментарий исходника

```
* CAPI3REF: Add A Single Change To A Changegroup
* METHOD: sqlite3_changegroup
*
* This function adds the single change currently indicated by the iterator
* passed as the second argument to the changegroup object. The rules for
* adding the change are just as described for [sqlite3changegroup_add()].
*
* If the change is successfully added to the changegroup, SQLITE_OK is
* returned. Otherwise, an SQLite error code is returned.
*
* The iterator must point to a valid entry when this function is called.
* If it does not, SQLITE_ERROR is returned and no change is added to the
* changegroup. Additionally, the iterator must not have been opened with
* the SQLITE_CHANGESETAPPLY_INVERT flag. In this case SQLITE_ERROR is also
* returned.
```

<a id="sym-603677"></a>

## sqlite3changegroup_output

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 12437 · prototype

```
SQLITE_API int sqlite3changegroup_output(sqlite3_changegroup *,int * pnData,void ** ppData)
```

[Разбор связанной реализации](symbols-0610.md#sym-609095)

Комментарий исходника

```
* CAPI3REF: Obtain A Composite Changeset From A Changegroup
* METHOD: sqlite3_changegroup
*
* Obtain a buffer containing a changeset (or patchset) representing the
* current contents of the changegroup. If the inputs to the changegroup
* were themselves changesets, the output is a changeset. Or, if the
* inputs were patchsets, the output is also a patchset.
*
* As with the output of the sqlite3session_changeset() and
* sqlite3session_patchset() functions, all changes related to a single
* table are grouped together in the output of this function. Tables appear
* in the same order as for the very first changeset added to the changegroup.
* If the second or subsequent changesets added to the changegroup contain
* changes for tables that do not appear in the first changeset, they are
* appended onto the end of the output changeset, again in the order in
* which they are first encountered.
*
* If an error occurs, an SQLite error code is returned and the output
* variables (*pnData) and (*ppData) are set to 0. Otherwise, SQLITE_OK
* is returned and the output variables are set to the size of and a
* pointer to the output buffer, respectively. In this case it is the
* responsibility of the caller to eventually free the buffer using a
* call to sqlite3_free().
```

<a id="sym-603678"></a>

## sqlite3changegroup_delete

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 12447 · prototype

```
SQLITE_API void sqlite3changegroup_delete(sqlite3_changegroup *)
```

[Разбор связанной реализации](symbols-0610.md#sym-609098)

Комментарий исходника

```
* CAPI3REF: Delete A Changegroup Object
* DESTRUCTOR: sqlite3_changegroup
```

<a id="sym-603679"></a>

## sqlite3changeset_apply

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 12607 · prototype

```
SQLITE_API int sqlite3changeset_apply(sqlite3 * db,int nChangeset,void * pChangeset,int (* xFilter)(void * pCtx,const char * zTab),int (* xConflict)(void * pCtx,int eConflict,sqlite3_changeset_iter * p),void * pCtx)
```

[Разбор связанной реализации](symbols-0610.md#sym-609081)

Комментарий исходника

```
* CAPI3REF: Apply A Changeset To A Database
*
* Apply a changeset or patchset to a database. These functions attempt to
* update the "main" database attached to handle db with the changes found in
* the changeset passed via the second and third arguments.
*
* The fourth argument (xFilter) passed to these functions is the "filter
* callback". If it is not NULL, then for each table affected by at least one
* change in the changeset, the filter callback is invoked with
* the table name as the second argument, and a copy of the context pointer
* passed as the sixth argument as the first. If the "filter callback"
* returns zero, then no attempt is made to apply any changes to the table.
* Otherwise, if the return value is non-zero or the xFilter argument to
* is NULL, all changes related to the table are attempted.
*
* For each table that is not excluded by the filter callback, this function
* tests that the target database contains a compatible table. A table is
* considered compatible if all of the following are true:
*
* <ul>
*   <li> The table has the same name as the name recorded in the
*        changeset, and
*   <li> The table has at least as many columns as recorded in the
*        changeset, and
*   <li> The table has primary key columns in the same position as
*        recorded in the changeset.
* </ul>
*
* If there is no compatible table, it is not an error, but none of the
* changes associated with the table are applied. A warning message is issued
* via the sqlite3_log() mechanism with the error code SQLITE_SCHEMA. At most
* one such warning is issued for each table in the changeset.
*
* For each change for which there is a compatible table, an attempt is made
* to modify the table contents according to the UPDATE, INSERT or DELETE
* change. If a change cannot be applied cleanly, the conflict handler
* function passed as the fifth argument to sqlite3changeset_apply() may be
* invoked. A description of exactly when the conflict handler is invoked for
* each type of change is below.
*
* Unlike the xFilter argument, xConflict may not be passed NULL. The results
* of passing anything other than a valid function pointer as the xConflict
* argument are undefined.
*
* Each time the conflict handler function is invoked, it must return one
* of [SQLITE_CHANGESET_OMIT], [SQLITE_CHANGESET_ABORT] or
* [SQLITE_CHANGESET_REPLACE]. SQLITE_CHANGESET_REPLACE may only be returned
* if the second argument passed to the conflict handler is either
* SQLITE_CHANGESET_DATA or SQLITE_CHANGESET_CONFLICT. If the conflict-handler
* returns an illegal value, any changes already made are rolled back and
* the call to sqlite3changeset_apply() returns SQLITE_MISUSE. Different
* actions are taken by sqlite3changeset_apply() depending on the value
* returned by each invocation of the conflict-handler function. Refer to
* the documentation for the three
* [SQLITE_CHANGESET_OMIT|available return values] for details.
*
* <dl>
* <dt>DELETE Changes<dd>
*   For each DELETE change, the function checks if the target database
*   contains a row with the same primary key value (or values) as the
*   original row values stored in the changeset. If it does, and the values
*   stored in all non-primary key columns also match the values stored in
*   the changeset the row is deleted from the target database.
*
*   If a row with matching primary key values is found, but one or more of
*   the non-primary key fields contains a value different from the original
*   row value stored in the changeset, the conflict-handler function is
*   invoked with [SQLITE_CHANGESET_DATA] as the second argument. If the
*   database table has more columns than are recorded in the changeset,
*   only the values of those non-primary key fields are compared against
*   the current database contents - any trailing database table columns
*   are ignored.
*
*   If no row with matching primary key values is found in the database,
*   the conflict-handler function is invoked with [SQLITE_CHANGESET_NOTFOUND]
*   passed as the second argument.
*
*   If the DELETE operation is attempted, but SQLite returns SQLITE_CONSTRAINT
*   (which can only happen if a foreign key constraint is violated), the
*   conflict-handler function is invoked with [SQLITE_CHANGESET_CONSTRAINT]
*   passed as the second argument. This includes the case where the DELETE
*   operation is attempted because an earlier call to the conflict handler
*   function returned [SQLITE_CHANGESET_REPLACE].
*
* <dt>INSERT Changes<dd>
*   For each INSERT change, an attempt is made to insert the new row into
*   the database. If the changeset row contains fewer fields than the
*   database table, the trailing fields are populated with their default
*   values.
*
*   If the attempt to insert the row fails because the database already
*   contains a row with the same primary key values, the conflict handler
*   function is invoked with the second argument set to
*   [SQLITE_CHANGESET_CONFLICT].
*
*   If the attempt to insert the row fails because of some other constraint
*   violation (e.g. NOT NULL or UNIQUE), the conflict handler function is
*   invoked with the second argument set to [SQLITE_CHANGESET_CONSTRAINT].
*   This includes the case where the INSERT operation is re-attempted because
*   an earlier call to the conflict handler function returned
*   [SQLITE_CHANGESET_REPLACE].
*
* <dt>UPDATE Changes<dd>
*   For each UPDATE change, the function checks if the target database
*   contains a row with the same primary key value (or values) as the
*   original row values stored in the changeset. If it does, and the values
*   stored in all modified non-primary key columns also match the values
*   stored in the changeset the row is updated within the target database.
*
*   If a row with matching primary key values is found, but one or more of
*   the modified non-primary key fields contains a value different from an
*   original row value stored in the changeset, the conflict-handler function
*   is invoked with [SQLITE_CHANGESET_DATA] as the second argument. Since
*   UPDATE changes only contain values for non-primary key fields that are
*   to be modified, only those fields need to match the original values to
*   avoid the SQLITE_CHANGESET_DATA conflict-handler callback.
*
*   If no row with matching primary key values is found in the database,
*   the conflict-handler function is invoked with [SQLITE_CHANGESET_NOTFOUND]
*   passed as the second argument.
*
*   If the UPDATE operation is attempted, but SQLite returns
*   SQLITE_CONSTRAINT, the conflict-handler function is invoked with
*   [SQLITE_CHANGESET_CONSTRAINT] passed as the second argument.
*   This includes the case where the UPDATE operation is attempted after
*   an earlier call to the conflict handler function returned
*   [SQLITE_CHANGESET_REPLACE].
* </dl>
*
* It is safe to execute SQL statements, including those that write to the
* table that the callback related to, from within the xConflict callback.
* This can be used to further customize the application's conflict
* resolution strategy.
*
* All changes made by these functions are enclosed in a savepoint transaction.
* If any other error (aside from a constraint failure when attempting to
* write to the target database) occurs, then the savepoint transaction is
* rolled back, restoring the target database to its original state, and an
* SQLite error code returned.
*
* If the output parameters (ppRebase) and (pnRebase) are non-NULL and
* the input is a changeset (not a patchset), then sqlite3changeset_apply_v2()
* may set (*ppRebase) to point to a "rebase" that may be used with the
* sqlite3_rebaser APIs buffer before returning. In this case (*pnRebase)
* is set to the size of the buffer in bytes. It is the responsibility of the
* caller to eventually free any such buffer using sqlite3_free(). The buffer
* is only allocated and populated if one or more conflicts were encountered
* while applying the patchset. See comments surrounding the sqlite3_rebaser
* APIs for further details.
*
* The behavior of sqlite3changeset_apply_v2() and its streaming equivalent
* may be modified by passing a combination of
* [SQLITE_CHANGESETAPPLY_NOSAVEPOINT | supported flags] as the 9th parameter.
*
* Note that the sqlite3changeset_apply_v2() API is still <b>experimental</b>
* and therefore subject to change.
```

<a id="sym-603680"></a>

## sqlite3changeset_apply_v2

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 12622 · prototype

```
SQLITE_API int sqlite3changeset_apply_v2(sqlite3 * db,int nChangeset,void * pChangeset,int (* xFilter)(void * pCtx,const char * zTab),int (* xConflict)(void * pCtx,int eConflict,sqlite3_changeset_iter * p),void * pCtx,void ** ppRebase,int * pnRebase,int flags)
```

[Разбор связанной реализации](symbols-0610.md#sym-609080)

<a id="sym-603681"></a>

## sqlite3rebaser_create

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 12890 · prototype

```
SQLITE_API int sqlite3rebaser_create(sqlite3_rebaser ** ppNew)
```

[Разбор связанной реализации](symbols-0610.md#sym-609104)

Комментарий исходника

```
* CAPI3REF: Create a changeset rebaser object.
* EXPERIMENTAL
*
* Allocate a new changeset rebaser object. If successful, set (*ppNew) to
* point to the new object and return SQLITE_OK. Otherwise, if an error
* occurs, return an SQLite error code (e.g. SQLITE_NOMEM) and set (*ppNew)
* to NULL.
```

<a id="sym-603682"></a>

## sqlite3rebaser_configure

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 12901 · prototype

```
SQLITE_API int sqlite3rebaser_configure(sqlite3_rebaser *,int nRebase,const void * pRebase)
```

[Разбор связанной реализации](symbols-0610.md#sym-609105)

Комментарий исходника

```
* CAPI3REF: Configure a changeset rebaser object.
* EXPERIMENTAL
*
* Configure the changeset rebaser object to rebase changesets according
* to the conflict resolutions described by buffer pRebase (size nRebase
* bytes), which must have been obtained from a previous call to
* sqlite3changeset_apply_v2().
```

<a id="sym-603683"></a>

## sqlite3rebaser_rebase

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 12920 · prototype

```
SQLITE_API int sqlite3rebaser_rebase(sqlite3_rebaser *,int nIn,const void * pIn,int * pnOut,void ** ppOut)
```

[Разбор связанной реализации](symbols-0610.md#sym-609106)

Комментарий исходника

```
* CAPI3REF: Rebase a changeset
* EXPERIMENTAL
*
* Argument pIn must point to a buffer containing a changeset nIn bytes
* in size. This function allocates and populates a buffer with a copy
* of the changeset rebased according to the configuration of the
* rebaser object passed as the first argument. If successful, (*ppOut)
* is set to point to the new buffer containing the rebased changeset and
* (*pnOut) to its size in bytes and SQLITE_OK returned. It is the
* responsibility of the caller to eventually free the new buffer using
* sqlite3_free(). Otherwise, if an error occurs, (*ppOut) and (*pnOut)
* are set to zero and an SQLite error code returned.
```

<a id="sym-603684"></a>

## sqlite3rebaser_delete

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 12934 · prototype

```
SQLITE_API void sqlite3rebaser_delete(sqlite3_rebaser * p)
```

[Разбор связанной реализации](symbols-0610.md#sym-609108)

Комментарий исходника

```
* CAPI3REF: Delete a changeset rebaser object.
* EXPERIMENTAL
*
* Delete the changeset rebaser object and all associated resources. There
* should be one call to this function for each successful invocation
* of sqlite3rebaser_create().
```

<a id="sym-603685"></a>

## sqlite3changeset_apply_strm

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 13026 · prototype

```
SQLITE_API int sqlite3changeset_apply_strm(sqlite3 * db,int (* xInput)(void * pIn,void * pData,int * pnData),void * pIn,int (* xFilter)(void * pCtx,const char * zTab),int (* xConflict)(void * pCtx,int eConflict,sqlite3_changeset_iter * p),void * pCtx)
```

[Разбор связанной реализации](symbols-0610.md#sym-609083)

Комментарий исходника

```
* CAPI3REF: Streaming Versions of API functions.
*
* The six streaming API xxx_strm() functions serve similar purposes to the
* corresponding non-streaming API functions:
*
* <table border=1 style="margin-left:8ex;margin-right:8ex">
*   <tr><th>Streaming function<th>Non-streaming equivalent</th>
*   <tr><td>sqlite3changeset_apply_strm<td>[sqlite3changeset_apply]
*   <tr><td>sqlite3changeset_apply_strm_v2<td>[sqlite3changeset_apply_v2]
*   <tr><td>sqlite3changeset_concat_strm<td>[sqlite3changeset_concat]
*   <tr><td>sqlite3changeset_invert_strm<td>[sqlite3changeset_invert]
*   <tr><td>sqlite3changeset_start_strm<td>[sqlite3changeset_start]
*   <tr><td>sqlite3session_changeset_strm<td>[sqlite3session_changeset]
*   <tr><td>sqlite3session_patchset_strm<td>[sqlite3session_patchset]
* </table>
*
* Non-streaming functions that accept changesets (or patchsets) as input
* require that the entire changeset be stored in a single buffer in memory.
* Similarly, those that return a changeset or patchset do so by returning
* a pointer to a single large buffer allocated using sqlite3_malloc().
* Normally this is convenient. However, if an application running in a
* low-memory environment is required to handle very large changesets, the
* large contiguous memory allocations required can become onerous.
*
* In order to avoid this problem, instead of a single large buffer, input
* is passed to a streaming API functions by way of a callback function that
* the sessions module invokes to incrementally request input data as it is
* required. In all cases, a pair of API function parameters such as
*
*  <pre>
*  &nbsp;     int nChangeset,
*  &nbsp;     void *pChangeset,
*  </pre>
*
* Is replaced by:
*
*  <pre>
*  &nbsp;     int (*xInput)(void *pIn, void *pData, int *pnData),
*  &nbsp;     void *pIn,
*  </pre>
*
* Each time the xInput callback is invoked by the sessions module, the first
* argument passed is a copy of the supplied pIn context pointer. The second
* argument, pData, points to a buffer (*pnData) bytes in size. Assuming no
* error occurs the xInput method should copy up to (*pnData) bytes of data
* into the buffer and set (*pnData) to the actual number of bytes copied
* before returning SQLITE_OK. If the input is completely exhausted, (*pnData)
* should be set to zero to indicate this. Or, if an error occurs, an SQLite
* error code should be returned. In all cases, if an xInput callback returns
* an error, all processing is abandoned and the streaming API function
* returns a copy of the error code to the caller.
*
* In the case of sqlite3changeset_start_strm(), the xInput callback may be
* invoked by the sessions module at any point during the lifetime of the
* iterator. If such an xInput callback returns an error, the iterator enters
* an error state, whereby all subsequent calls to iterator functions
* immediately fail with the same error code as returned by xInput.
*
* Similarly, streaming API functions that return changesets (or patchsets)
* return them in chunks by way of a callback function instead of via a
* pointer to a single large buffer. In this case, a pair of parameters such
* as:
*
*  <pre>
*  &nbsp;     int *pnChangeset,
*  &nbsp;     void **ppChangeset,
*  </pre>
*
* Is replaced by:
*
*  <pre>
*  &nbsp;     int (*xOutput)(void *pOut, const void *pData, int nData),
*  &nbsp;     void *pOut
*  </pre>
*
* The xOutput callback is invoked zero or more times to return data to
* the application. The first parameter passed to each call is a copy of the
* pOut pointer supplied by the application. The second parameter, pData,
* points to a buffer nData bytes in size containing the chunk of output
* data being returned. If the xOutput callback successfully processes the
* supplied data, it should return SQLITE_OK to indicate success. Otherwise,
* it should return some other SQLite error code. In this case processing
* is immediately abandoned and the streaming API function returns a copy
* of the xOutput error code to the application.
*
* The sessions module never invokes an xOutput callback with the third
* parameter set to a value less than or equal to zero. Other than this,
* no guarantees are made as to the size of the chunks of data returned.
```

<a id="sym-603686"></a>

## sqlite3changeset_apply_v2_strm

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 13041 · prototype

```
SQLITE_API int sqlite3changeset_apply_v2_strm(sqlite3 * db,int (* xInput)(void * pIn,void * pData,int * pnData),void * pIn,int (* xFilter)(void * pCtx,const char * zTab),int (* xConflict)(void * pCtx,int eConflict,sqlite3_changeset_iter * p),void * pCtx,void ** ppRebase,int * pnRebase,int flags)
```

[Разбор связанной реализации](symbols-0610.md#sym-609082)

<a id="sym-603687"></a>

## sqlite3changeset_concat_strm

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 13058 · prototype

```
SQLITE_API int sqlite3changeset_concat_strm(int (* xInputA)(void * pIn,void * pData,int * pnData),void * pInA,int (* xInputB)(void * pIn,void * pData,int * pnData),void * pInB,int (* xOutput)(void * pOut,const void * pData,int nData),void * pOut)
```

[Разбор связанной реализации](symbols-0610.md#sym-609100)

<a id="sym-603688"></a>

## sqlite3changeset_invert_strm

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 13066 · prototype

```
SQLITE_API int sqlite3changeset_invert_strm(int (* xInput)(void * pIn,void * pData,int * pnData),void * pIn,int (* xOutput)(void * pOut,const void * pData,int nData),void * pOut)
```

[Разбор связанной реализации](symbols-0610.md#sym-609063)

<a id="sym-603689"></a>

## sqlite3changeset_start_strm

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 13072 · prototype

```
SQLITE_API int sqlite3changeset_start_strm(sqlite3_changeset_iter ** pp,int (* xInput)(void * pIn,void * pData,int * pnData),void * pIn)
```

[Разбор связанной реализации](symbols-0610.md#sym-609041)

<a id="sym-603690"></a>

## sqlite3changeset_start_v2_strm

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 13077 · prototype

```
SQLITE_API int sqlite3changeset_start_v2_strm(sqlite3_changeset_iter ** pp,int (* xInput)(void * pIn,void * pData,int * pnData),void * pIn,int flags)
```

[Разбор связанной реализации](symbols-0610.md#sym-609042)

<a id="sym-603691"></a>

## sqlite3session_changeset_strm

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 13083 · prototype

```
SQLITE_API int sqlite3session_changeset_strm(sqlite3_session * pSession,int (* xOutput)(void * pOut,const void * pData,int nData),void * pOut)
```

[Разбор связанной реализации](symbols-0610.md#sym-609029)

<a id="sym-603692"></a>

## sqlite3session_patchset_strm

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 13088 · prototype

```
SQLITE_API int sqlite3session_patchset_strm(sqlite3_session * pSession,int (* xOutput)(void * pOut,const void * pData,int nData),void * pOut)
```

[Разбор связанной реализации](symbols-0610.md#sym-609030)

<a id="sym-603693"></a>

## sqlite3changegroup_add_strm

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 13093 · prototype

```
SQLITE_API int sqlite3changegroup_add_strm(sqlite3_changegroup *,int (* xInput)(void * pIn,void * pData,int * pnData),void * pIn)
```

[Разбор связанной реализации](symbols-0610.md#sym-609096)

<a id="sym-603694"></a>

## sqlite3changegroup_output_strm

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 13097 · prototype

```
SQLITE_API int sqlite3changegroup_output_strm(sqlite3_changegroup *,int (* xOutput)(void * pOut,const void * pData,int nData),void * pOut)
```

[Разбор связанной реализации](symbols-0610.md#sym-609097)

<a id="sym-603695"></a>

## sqlite3rebaser_rebase_strm

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 13101 · prototype

```
SQLITE_API int sqlite3rebaser_rebase_strm(sqlite3_rebaser * pRebaser,int (* xInput)(void * pIn,void * pData,int * pnData),void * pIn,int (* xOutput)(void * pOut,const void * pData,int nData),void * pOut)
```

[Разбор связанной реализации](symbols-0610.md#sym-609107)

<a id="sym-603696"></a>

## sqlite3session_config

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 13142 · prototype

```
SQLITE_API int sqlite3session_config(int op,void * pArg)
```

[Разбор связанной реализации](symbols-0610.md#sym-609109)

Комментарий исходника

```
* CAPI3REF: Configure global parameters
*
* The sqlite3session_config() interface is used to make global configuration
* changes to the sessions module in order to tune it to the specific needs
* of the application.
*
* The sqlite3session_config() interface is not threadsafe. If it is invoked
* while any other thread is inside any other sessions method then the
* results are undefined. Furthermore, if it is invoked after any sessions
* related objects have been created, the results are also undefined.
*
* The first argument to the sqlite3session_config() function must be one
* of the SQLITE_SESSION_CONFIG_XXX constants defined below. The
* interpretation of the (void*) value passed as the second parameter and
* the effect of calling this function depends on the value of the first
* parameter.
*
* <dl>
* <dt>SQLITE_SESSION_CONFIG_STRMSIZE<dd>
*    By default, the sessions module streaming interfaces attempt to input
*    and output data in approximately 1 KiB chunks. This operand may be used
*    to set and query the value of this configuration setting. The pointer
*    passed as the second argument must point to a value of type (int).
*    If this value is greater than 0, it is used as the new streaming data
*    chunk size for both input and output. Before returning, the (int) value
*    pointed to by pArg is set to the final value of the streaming interface
*    chunk size.
* </dl>
*
* This function returns SQLITE_OK if successful, or an SQLite error code
* otherwise.
```

<a id="sym-603697"></a>

## sqlite3HashInit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 14617 · prototype

```
SQLITE_PRIVATE void sqlite3HashInit(Hash *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605224)

Комментарий исходника

```
* Access routines.  To delete, insert a NULL pointer.
```

<a id="sym-603698"></a>

## sqlite3HashInsert

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 14618 · prototype

```
SQLITE_PRIVATE void * sqlite3HashInsert(Hash *,const char * pKey,void * pData)
```

[Разбор связанной реализации](symbols-0606.md#sym-605232)

<a id="sym-603699"></a>

## sqlite3HashFind

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 14619 · prototype

```
SQLITE_PRIVATE void * sqlite3HashFind(const Hash *,const char * pKey)
```

[Разбор связанной реализации](symbols-0606.md#sym-605231)

<a id="sym-603700"></a>

## sqlite3HashClear

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 14620 · prototype

```
SQLITE_PRIVATE void sqlite3HashClear(Hash *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605225)

<a id="sym-603701"></a>

## sqlite3_wsd_init

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15468 · prototype

```
SQLITE_API int sqlite3_wsd_init(int N,int J)
```

Реализация для этой записи пока не установлена.

<a id="sym-603702"></a>

## sqlite3_wsd_find

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15469 · prototype

```
SQLITE_API void * sqlite3_wsd_find(void * K,int L)
```

Реализация для этой записи пока не установлена.

<a id="sym-603703"></a>

## sqlite3OsInit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15869 · prototype

```
SQLITE_PRIVATE int sqlite3OsInit(void)
```

[Разбор связанной реализации](symbols-0605.md#sym-604880)

Комментарий исходника

```
* Wrapper around OS specific sqlite3_os_init() function.
```

<a id="sym-603704"></a>

## sqlite3OsClose

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15874 · prototype

```
SQLITE_PRIVATE void sqlite3OsClose(sqlite3_file *)
```

[Разбор связанной реализации](symbols-0605.md#sym-604845)

Комментарий исходника

```
* Functions for accessing sqlite3_file methods
```

<a id="sym-603705"></a>

## sqlite3OsRead

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15875 · prototype

```
SQLITE_PRIVATE int sqlite3OsRead(sqlite3_file *,void *,int amt,i64 offset)
```

[Разбор связанной реализации](symbols-0605.md#sym-604846)

<a id="sym-603706"></a>

## sqlite3OsWrite

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15876 · prototype

```
SQLITE_PRIVATE int sqlite3OsWrite(sqlite3_file *,const void *,int amt,i64 offset)
```

[Разбор связанной реализации](symbols-0605.md#sym-604847)

<a id="sym-603707"></a>

## sqlite3OsTruncate

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15877 · prototype

```
SQLITE_PRIVATE int sqlite3OsTruncate(sqlite3_file *,i64 size)
```

[Разбор связанной реализации](symbols-0605.md#sym-604848)

<a id="sym-603708"></a>

## sqlite3OsSync

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15878 · prototype

```
SQLITE_PRIVATE int sqlite3OsSync(sqlite3_file *,int)
```

[Разбор связанной реализации](symbols-0605.md#sym-604849)

<a id="sym-603709"></a>

## sqlite3OsFileSize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15879 · prototype

```
SQLITE_PRIVATE int sqlite3OsFileSize(sqlite3_file *,i64 * pSize)
```

[Разбор связанной реализации](symbols-0605.md#sym-604850)

<a id="sym-603710"></a>

## sqlite3OsLock

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15880 · prototype

```
SQLITE_PRIVATE int sqlite3OsLock(sqlite3_file *,int)
```

[Разбор связанной реализации](symbols-0605.md#sym-604851)

<a id="sym-603711"></a>

## sqlite3OsUnlock

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15881 · prototype

```
SQLITE_PRIVATE int sqlite3OsUnlock(sqlite3_file *,int)
```

[Разбор связанной реализации](symbols-0605.md#sym-604852)

<a id="sym-603712"></a>

## sqlite3OsCheckReservedLock

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15882 · prototype

```
SQLITE_PRIVATE int sqlite3OsCheckReservedLock(sqlite3_file * id,int * pResOut)
```

[Разбор связанной реализации](symbols-0605.md#sym-604853)

<a id="sym-603713"></a>

## sqlite3OsFileControl

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15883 · prototype

```
SQLITE_PRIVATE int sqlite3OsFileControl(sqlite3_file *,int,void *)
```

[Разбор связанной реализации](symbols-0605.md#sym-604854)

<a id="sym-603714"></a>

## sqlite3OsFileControlHint

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15884 · prototype

```
SQLITE_PRIVATE void sqlite3OsFileControlHint(sqlite3_file *,int,void *)
```

[Разбор связанной реализации](symbols-0605.md#sym-604855)

<a id="sym-603715"></a>

## sqlite3OsSectorSize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15886 · prototype

```
SQLITE_PRIVATE int sqlite3OsSectorSize(sqlite3_file * id)
```

[Разбор связанной реализации](symbols-0605.md#sym-604856)

<a id="sym-603716"></a>

## sqlite3OsDeviceCharacteristics

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15887 · prototype

```
SQLITE_PRIVATE int sqlite3OsDeviceCharacteristics(sqlite3_file * id)
```

[Разбор связанной реализации](symbols-0605.md#sym-604857)

<a id="sym-603717"></a>

## sqlite3OsShmMap

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15889 · prototype

```
SQLITE_PRIVATE int sqlite3OsShmMap(sqlite3_file *,int,int,int,void volatile **)
```

[Разбор связанной реализации](symbols-0605.md#sym-604861)

<a id="sym-603718"></a>

## sqlite3OsShmLock

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15890 · prototype

```
SQLITE_PRIVATE int sqlite3OsShmLock(sqlite3_file * id,int,int,int)
```

[Разбор связанной реализации](symbols-0605.md#sym-604858)

<a id="sym-603719"></a>

## sqlite3OsShmBarrier

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15891 · prototype

```
SQLITE_PRIVATE void sqlite3OsShmBarrier(sqlite3_file * id)
```

[Разбор связанной реализации](symbols-0605.md#sym-604859)

<a id="sym-603720"></a>

## sqlite3OsShmUnmap

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15892 · prototype

```
SQLITE_PRIVATE int sqlite3OsShmUnmap(sqlite3_file * id,int)
```

[Разбор связанной реализации](symbols-0605.md#sym-604860)

<a id="sym-603721"></a>

## sqlite3OsFetch

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15894 · prototype

```
SQLITE_PRIVATE int sqlite3OsFetch(sqlite3_file * id,i64,int,void **)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 104433](symbols-0607.md#sym-606684)

<a id="sym-603722"></a>

## sqlite3OsUnfetch

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15895 · prototype

```
SQLITE_PRIVATE int sqlite3OsUnfetch(sqlite3_file *,i64,void *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 59120](symbols-0606.md#sym-605792) · [строка 60462](symbols-0606.md#sym-605811) · [строка 61273](symbols-0606.md#sym-605835) · [строка 61308](symbols-0606.md#sym-605836)

<a id="sym-603723"></a>

## sqlite3OsOpen

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15901 · prototype

```
SQLITE_PRIVATE int sqlite3OsOpen(sqlite3_vfs *,const char *,sqlite3_file *,int,int *)
```

[Разбор связанной реализации](symbols-0605.md#sym-604866)

Комментарий исходника

```
* Functions for accessing sqlite3_vfs methods
```

<a id="sym-603724"></a>

## sqlite3OsDelete

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15902 · prototype

```
SQLITE_PRIVATE int sqlite3OsDelete(sqlite3_vfs *,const char *,int)
```

[Разбор связанной реализации](symbols-0605.md#sym-604867)

<a id="sym-603725"></a>

## sqlite3OsAccess

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15903 · prototype

```
SQLITE_PRIVATE int sqlite3OsAccess(sqlite3_vfs *,const char *,int,int * pResOut)
```

[Разбор связанной реализации](symbols-0605.md#sym-604868)

<a id="sym-603726"></a>

## sqlite3OsFullPathname

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15904 · prototype

```
SQLITE_PRIVATE int sqlite3OsFullPathname(sqlite3_vfs *,const char *,int,char *)
```

[Разбор связанной реализации](symbols-0605.md#sym-604869)

<a id="sym-603727"></a>

## sqlite3OsDlOpen

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15906 · prototype

```
SQLITE_PRIVATE void * sqlite3OsDlOpen(sqlite3_vfs *,const char *)
```

[Разбор связанной реализации](symbols-0605.md#sym-604870)

<a id="sym-603728"></a>

## sqlite3OsDlError

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15907 · prototype

```
SQLITE_PRIVATE void sqlite3OsDlError(sqlite3_vfs *,int,char *)
```

[Разбор связанной реализации](symbols-0605.md#sym-604871)

<a id="sym-603729"></a>

## sqlite3OsDlSym

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15908 · prototype

```
SQLITE_PRIVATE void (*)(void) sqlite3OsDlSym(sqlite3_vfs *,void *,const char *)
```

[Разбор связанной реализации](symbols-0605.md#sym-604872)

<a id="sym-603730"></a>

## sqlite3OsDlClose

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15909 · prototype

```
SQLITE_PRIVATE void sqlite3OsDlClose(sqlite3_vfs *,void *)
```

[Разбор связанной реализации](symbols-0605.md#sym-604873)

<a id="sym-603731"></a>

## sqlite3OsRandomness

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15911 · prototype

```
SQLITE_PRIVATE int sqlite3OsRandomness(sqlite3_vfs *,int,char *)
```

[Разбор связанной реализации](symbols-0605.md#sym-604874)

<a id="sym-603732"></a>

## sqlite3OsSleep

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15912 · prototype

```
SQLITE_PRIVATE int sqlite3OsSleep(sqlite3_vfs *,int)
```

[Разбор связанной реализации](symbols-0605.md#sym-604875)

<a id="sym-603733"></a>

## sqlite3OsGetLastError

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15913 · prototype

```
SQLITE_PRIVATE int sqlite3OsGetLastError(sqlite3_vfs *)
```

[Разбор связанной реализации](symbols-0605.md#sym-604876)

<a id="sym-603734"></a>

## sqlite3OsCurrentTimeInt64

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15914 · prototype

```
SQLITE_PRIVATE int sqlite3OsCurrentTimeInt64(sqlite3_vfs *,sqlite3_int64 *)
```

[Разбор связанной реализации](symbols-0605.md#sym-604877)

<a id="sym-603735"></a>

## sqlite3OsOpenMalloc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15920 · prototype

```
SQLITE_PRIVATE int sqlite3OsOpenMalloc(sqlite3_vfs *,const char *,sqlite3_file **,int,int *)
```

[Разбор связанной реализации](symbols-0605.md#sym-604878)

Комментарий исходника

```
* Convenience functions for opening and closing files using
* sqlite3_malloc() to obtain space for the file-handle structure.
```

<a id="sym-603736"></a>

## sqlite3OsCloseFree

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 15921 · prototype

```
SQLITE_PRIVATE void sqlite3OsCloseFree(sqlite3_file *)
```

[Разбор связанной реализации](symbols-0605.md#sym-604879)

<a id="sym-603737"></a>

## sqlite3PagerOpen

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16045 · prototype

```
SQLITE_PRIVATE int sqlite3PagerOpen(sqlite3_vfs *,Pager ** ppPager,const char *,int,int,int,void (*)(DbPage *))
```

Комментарий исходника

```
Open and close a Pager connection.
```

<a id="sym-603738"></a>

## sqlite3PagerClose

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16054 · prototype

```
SQLITE_PRIVATE int sqlite3PagerClose(Pager * pPager,sqlite3 *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605839)

<a id="sym-603739"></a>

## sqlite3PagerReadFileheader

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16055 · prototype

```
SQLITE_PRIVATE int sqlite3PagerReadFileheader(Pager *,int,unsigned char *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605828)

<a id="sym-603740"></a>

## sqlite3PagerSetBusyHandler

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16058 · prototype

```
SQLITE_PRIVATE void sqlite3PagerSetBusyHandler(Pager *,int (*)(void *),void *)
```

Комментарий исходника

```
Functions used to configure a Pager object.
```

<a id="sym-603741"></a>

## sqlite3PagerSetPagesize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16059 · prototype

```
SQLITE_PRIVATE int sqlite3PagerSetPagesize(Pager *,u32 *,int)
```

[Разбор связанной реализации](symbols-0606.md#sym-605823)

<a id="sym-603742"></a>

## sqlite3PagerMaxPageCount

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16060 · prototype

```
SQLITE_PRIVATE Pgno sqlite3PagerMaxPageCount(Pager *,Pgno)
```

[Разбор связанной реализации](symbols-0606.md#sym-605825)

<a id="sym-603743"></a>

## sqlite3PagerSetCachesize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16061 · prototype

```
SQLITE_PRIVATE void sqlite3PagerSetCachesize(Pager *,int)
```

[Разбор связанной реализации](symbols-0606.md#sym-605815)

<a id="sym-603744"></a>

## sqlite3PagerSetSpillsize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16062 · prototype

```
SQLITE_PRIVATE int sqlite3PagerSetSpillsize(Pager *,int)
```

[Разбор связанной реализации](symbols-0606.md#sym-605816)

<a id="sym-603745"></a>

## sqlite3PagerSetMmapLimit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16063 · prototype

```
SQLITE_PRIVATE void sqlite3PagerSetMmapLimit(Pager *,sqlite3_int64)
```

[Разбор связанной реализации](symbols-0606.md#sym-605818)

<a id="sym-603746"></a>

## sqlite3PagerShrink

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16064 · prototype

```
SQLITE_PRIVATE void sqlite3PagerShrink(Pager *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605819)

<a id="sym-603747"></a>

## sqlite3PagerSetFlags

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16065 · prototype

```
SQLITE_PRIVATE void sqlite3PagerSetFlags(Pager *,unsigned)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 62244](symbols-0606.md#sym-605849) · [строка 73696](symbols-0607.md#sym-606093) · [строка 73905](symbols-0607.md#sym-606102)

<a id="sym-603748"></a>

## sqlite3PagerLockingMode

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16066 · prototype

```
SQLITE_PRIVATE int sqlite3PagerLockingMode(Pager *,int)
```

[Разбор связанной реализации](symbols-0606.md#sym-605895)

<a id="sym-603749"></a>

## sqlite3PagerSetJournalMode

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16067 · prototype

```
SQLITE_PRIVATE int sqlite3PagerSetJournalMode(Pager *,int)
```

[Разбор связанной реализации](symbols-0606.md#sym-605896)

<a id="sym-603750"></a>

## sqlite3PagerGetJournalMode

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16068 · prototype

```
SQLITE_PRIVATE int sqlite3PagerGetJournalMode(Pager *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605897)

<a id="sym-603751"></a>

## sqlite3PagerOkToChangeJournalMode

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16069 · prototype

```
SQLITE_PRIVATE int sqlite3PagerOkToChangeJournalMode(Pager *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605898)

<a id="sym-603752"></a>

## sqlite3PagerJournalSizeLimit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16070 · prototype

```
SQLITE_PRIVATE i64 sqlite3PagerJournalSizeLimit(Pager *,i64)
```

[Разбор связанной реализации](symbols-0606.md#sym-605899)

<a id="sym-603753"></a>

## sqlite3PagerBackupPtr

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16071 · prototype

```
SQLITE_PRIVATE sqlite3_backup ** sqlite3PagerBackupPtr(Pager *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605900)

<a id="sym-603754"></a>

## sqlite3PagerFlush

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16072 · prototype

```
SQLITE_PRIVATE int sqlite3PagerFlush(Pager *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605848)

<a id="sym-603755"></a>

## sqlite3PagerGet

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16075 · prototype

```
SQLITE_PRIVATE int sqlite3PagerGet(Pager * pPager,Pgno pgno,DbPage ** ppPage,int clrFlag)
```

[Разбор связанной реализации](symbols-0606.md#sym-605857)

Комментарий исходника

```
Functions used to obtain and release page references.
```

<a id="sym-603756"></a>

## sqlite3PagerLookup

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16076 · prototype

```
SQLITE_PRIVATE DbPage * sqlite3PagerLookup(Pager * pPager,Pgno pgno)
```

[Разбор связанной реализации](symbols-0606.md#sym-605858)

<a id="sym-603757"></a>

## sqlite3PagerRef

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16077 · prototype

```
SQLITE_PRIVATE void sqlite3PagerRef(DbPage *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605841)

<a id="sym-603758"></a>

## sqlite3PagerUnref

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16078 · prototype

```
SQLITE_PRIVATE void sqlite3PagerUnref(DbPage *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605860)

<a id="sym-603759"></a>

## sqlite3PagerUnrefNotNull

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16079 · prototype

```
SQLITE_PRIVATE void sqlite3PagerUnrefNotNull(DbPage *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605859)

<a id="sym-603760"></a>

## sqlite3PagerUnrefPageOne

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16080 · prototype

```
SQLITE_PRIVATE void sqlite3PagerUnrefPageOne(DbPage *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605861)

<a id="sym-603761"></a>

## sqlite3PagerWrite

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16083 · prototype

```
SQLITE_PRIVATE int sqlite3PagerWrite(DbPage *)
```

Комментарий исходника

```
Operations on page references.
```

<a id="sym-603762"></a>

## sqlite3PagerDontWrite

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16084 · prototype

```
SQLITE_PRIVATE void sqlite3PagerDontWrite(DbPage *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 77515](symbols-0607.md#sym-606175)

<a id="sym-603763"></a>

## sqlite3PagerMovepage

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16085 · prototype

```
SQLITE_PRIVATE int sqlite3PagerMovepage(Pager *,DbPage *,Pgno,int)
```

[Разбор связанной реализации](symbols-0606.md#sym-605891)

<a id="sym-603764"></a>

## sqlite3PagerPageRefcount

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16086 · prototype

```
SQLITE_PRIVATE int sqlite3PagerPageRefcount(DbPage *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605879)

<a id="sym-603765"></a>

## sqlite3PagerGetData

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16087 · prototype

```
SQLITE_PRIVATE void * sqlite3PagerGetData(DbPage *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605893)

<a id="sym-603766"></a>

## sqlite3PagerGetExtra

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16088 · prototype

```
SQLITE_PRIVATE void * sqlite3PagerGetExtra(DbPage *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605894)

<a id="sym-603767"></a>

## sqlite3PagerPagecount

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16091 · prototype

```
SQLITE_PRIVATE void sqlite3PagerPagecount(Pager *,int *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605829)

Комментарий исходника

```
Functions used to manage pager transactions and savepoints.
```

<a id="sym-603768"></a>

## sqlite3PagerBegin

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16092 · prototype

```
SQLITE_PRIVATE int sqlite3PagerBegin(Pager *,int exFlag,int)
```

[Разбор связанной реализации](symbols-0606.md#sym-605863)

<a id="sym-603769"></a>

## sqlite3PagerCommitPhaseOne

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16093 · prototype

```
SQLITE_PRIVATE int sqlite3PagerCommitPhaseOne(Pager *,const char * zSuper,int)
```

[Разбор связанной реализации](symbols-0606.md#sym-605873)

<a id="sym-603770"></a>

## sqlite3PagerExclusiveLock

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16094 · prototype

```
SQLITE_PRIVATE int sqlite3PagerExclusiveLock(Pager *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605872)

<a id="sym-603771"></a>

## sqlite3PagerSync

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16095 · prototype

```
SQLITE_PRIVATE int sqlite3PagerSync(Pager * pPager,const char * zSuper)
```

[Разбор связанной реализации](symbols-0606.md#sym-605871)

<a id="sym-603772"></a>

## sqlite3PagerCommitPhaseTwo

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16096 · prototype

```
SQLITE_PRIVATE int sqlite3PagerCommitPhaseTwo(Pager *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605874)

<a id="sym-603773"></a>

## sqlite3PagerRollback

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16097 · prototype

```
SQLITE_PRIVATE int sqlite3PagerRollback(Pager *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605875)

<a id="sym-603774"></a>

## sqlite3PagerOpenSavepoint

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16098 · prototype

```
SQLITE_PRIVATE int sqlite3PagerOpenSavepoint(Pager * pPager,int n)
```

[Разбор связанной реализации](symbols-0606.md#sym-605884)

<a id="sym-603775"></a>

## sqlite3PagerSavepoint

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16099 · prototype

```
SQLITE_PRIVATE int sqlite3PagerSavepoint(Pager * pPager,int op,int iSavepoint)
```

[Разбор связанной реализации](symbols-0606.md#sym-605885)

<a id="sym-603776"></a>

## sqlite3PagerSharedLock

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16100 · prototype

```
SQLITE_PRIVATE int sqlite3PagerSharedLock(Pager * pPager)
```

[Разбор связанной реализации](symbols-0606.md#sym-605852)

<a id="sym-603777"></a>

## sqlite3PagerCheckpoint

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16103 · prototype

```
SQLITE_PRIVATE int sqlite3PagerCheckpoint(Pager * pPager,sqlite3 *,int,int *,int *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605902)

<a id="sym-603778"></a>

## sqlite3PagerWalSupported

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16104 · prototype

```
SQLITE_PRIVATE int sqlite3PagerWalSupported(Pager * pPager)
```

[Разбор связанной реализации](symbols-0606.md#sym-605904)

<a id="sym-603779"></a>

## sqlite3PagerWalCallback

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16105 · prototype

```
SQLITE_PRIVATE int sqlite3PagerWalCallback(Pager * pPager)
```

[Разбор связанной реализации](symbols-0606.md#sym-605903)

<a id="sym-603780"></a>

## sqlite3PagerOpenWal

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16106 · prototype

```
SQLITE_PRIVATE int sqlite3PagerOpenWal(Pager * pPager,int * pisOpen)
```

[Разбор связанной реализации](symbols-0606.md#sym-605907)

<a id="sym-603781"></a>

## sqlite3PagerCloseWal

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16107 · prototype

```
SQLITE_PRIVATE int sqlite3PagerCloseWal(Pager * pPager,sqlite3 *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605908)

<a id="sym-603782"></a>

## sqlite3PagerSnapshotGet

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16109 · prototype

```
SQLITE_PRIVATE int sqlite3PagerSnapshotGet(Pager *,sqlite3_snapshot ** ppSnapshot)
```

[Разбор связанной реализации](symbols-0606.md#sym-605911)

<a id="sym-603783"></a>

## sqlite3PagerSnapshotOpen

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16110 · prototype

```
SQLITE_PRIVATE int sqlite3PagerSnapshotOpen(Pager *,sqlite3_snapshot * pSnapshot)
```

[Разбор связанной реализации](symbols-0606.md#sym-605912)

<a id="sym-603784"></a>

## sqlite3PagerSnapshotRecover

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16111 · prototype

```
SQLITE_PRIVATE int sqlite3PagerSnapshotRecover(Pager * pPager)
```

[Разбор связанной реализации](symbols-0606.md#sym-605913)

<a id="sym-603785"></a>

## sqlite3PagerSnapshotCheck

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16112 · prototype

```
SQLITE_PRIVATE int sqlite3PagerSnapshotCheck(Pager * pPager,sqlite3_snapshot * pSnapshot)
```

[Разбор связанной реализации](symbols-0606.md#sym-605914)

<a id="sym-603786"></a>

## sqlite3PagerSnapshotUnlock

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16113 · prototype

```
SQLITE_PRIVATE void sqlite3PagerSnapshotUnlock(Pager * pPager)
```

[Разбор связанной реализации](symbols-0606.md#sym-605915)

<a id="sym-603787"></a>

## sqlite3PagerWalWriteLock

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16118 · prototype

```
SQLITE_PRIVATE int sqlite3PagerWalWriteLock(Pager *,int)
```

[Разбор связанной реализации](symbols-0606.md#sym-605909)

<a id="sym-603788"></a>

## sqlite3PagerWalDb

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16119 · prototype

```
SQLITE_PRIVATE void sqlite3PagerWalDb(Pager *,sqlite3 *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605910)

<a id="sym-603789"></a>

## sqlite3PagerDirectReadOk

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16126 · prototype

```
SQLITE_PRIVATE int sqlite3PagerDirectReadOk(Pager * pPager,Pgno pgno)
```

[Разбор связанной реализации](symbols-0606.md#sym-605764)

<a id="sym-603790"></a>

## sqlite3PagerWalFramesize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16130 · prototype

```
SQLITE_PRIVATE int sqlite3PagerWalFramesize(Pager * pPager)
```

[Разбор связанной реализации](symbols-0606.md#sym-605916)

<a id="sym-603791"></a>

## sqlite3PagerIsreadonly

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16134 · prototype

```
SQLITE_PRIVATE u8 sqlite3PagerIsreadonly(Pager *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605876)

Комментарий исходника

```
Functions used to query pager state and configuration.
```

<a id="sym-603792"></a>

## sqlite3PagerDataVersion

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16135 · prototype

```
SQLITE_PRIVATE u32 sqlite3PagerDataVersion(Pager *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605789)

<a id="sym-603793"></a>

## sqlite3PagerRefcount

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16137 · prototype

```
SQLITE_PRIVATE int sqlite3PagerRefcount(Pager *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605877)

<a id="sym-603794"></a>

## sqlite3PagerMemUsed

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16139 · prototype

```
SQLITE_PRIVATE int sqlite3PagerMemUsed(Pager *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605878)

<a id="sym-603795"></a>

## sqlite3PagerFilename

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16140 · prototype

```
SQLITE_PRIVATE const char * sqlite3PagerFilename(const Pager *,int)
```

[Разбор связанной реализации](symbols-0606.md#sym-605886)

<a id="sym-603796"></a>

## sqlite3PagerVfs

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16141 · prototype

```
SQLITE_PRIVATE sqlite3_vfs * sqlite3PagerVfs(Pager *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605887)

<a id="sym-603797"></a>

## sqlite3PagerFile

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16142 · prototype

```
SQLITE_PRIVATE sqlite3_file * sqlite3PagerFile(Pager *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605888)

<a id="sym-603798"></a>

## sqlite3PagerJrnlFile

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16143 · prototype

```
SQLITE_PRIVATE sqlite3_file * sqlite3PagerJrnlFile(Pager *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605889)

<a id="sym-603799"></a>

## sqlite3PagerJournalname

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16144 · prototype

```
SQLITE_PRIVATE const char * sqlite3PagerJournalname(Pager *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605890)

<a id="sym-603800"></a>

## sqlite3PagerTempSpace

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16145 · prototype

```
SQLITE_PRIVATE void * sqlite3PagerTempSpace(Pager *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605824)

<a id="sym-603801"></a>

## sqlite3PagerIsMemdb

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16146 · prototype

```
SQLITE_PRIVATE int sqlite3PagerIsMemdb(Pager *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605882)

<a id="sym-603802"></a>

## sqlite3PagerCacheStat

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16147 · prototype

```
SQLITE_PRIVATE void sqlite3PagerCacheStat(Pager *,int,int,u64 *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605881)

<a id="sym-603803"></a>

## sqlite3PagerClearCache

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16148 · prototype

```
SQLITE_PRIVATE void sqlite3PagerClearCache(Pager *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605901)

<a id="sym-603804"></a>

## sqlite3SectorSize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16149 · prototype

```
SQLITE_PRIVATE int sqlite3SectorSize(sqlite3_file *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605803)

<a id="sym-603805"></a>

## sqlite3PagerTruncateImage

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16152 · prototype

```
SQLITE_PRIVATE void sqlite3PagerTruncateImage(Pager *,Pgno)
```

[Разбор связанной реализации](symbols-0606.md#sym-605833)

Комментарий исходника

```
Functions used to truncate the database file.
```

<a id="sym-603806"></a>

## sqlite3PagerRekey

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16154 · prototype

```
SQLITE_PRIVATE void sqlite3PagerRekey(DbPage *,Pgno,u16)
```

[Разбор связанной реализации](symbols-0606.md#sym-605892)

<a id="sym-603807"></a>

## sqlite3PagerPagenumber

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16158 · prototype

```
SQLITE_PRIVATE Pgno sqlite3PagerPagenumber(DbPage *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605840)

<a id="sym-603808"></a>

## sqlite3PagerIswriteable

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16159 · prototype

```
SQLITE_PRIVATE int sqlite3PagerIswriteable(DbPage *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605868)

<a id="sym-603809"></a>

## sqlite3PagerStats

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16162 · prototype

```
SQLITE_PRIVATE int * sqlite3PagerStats(Pager *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605880)

<a id="sym-603810"></a>

## sqlite3PagerRefdump

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16163 · prototype

```
SQLITE_PRIVATE void sqlite3PagerRefdump(Pager *)
```

Реализация для этой записи пока не установлена.

<a id="sym-603811"></a>

## disable_simulated_io_errors

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16164 · prototype

```
void disable_simulated_io_errors(void)
```

[Разбор связанной реализации](symbols-0606.md#sym-605826)

<a id="sym-603812"></a>

## enable_simulated_io_errors

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16165 · prototype

```
void enable_simulated_io_errors(void)
```

[Разбор связанной реализации](symbols-0606.md#sym-605827)

<a id="sym-603813"></a>

## sqlite3PagerWalSystemErrno

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16172 · prototype

```
SQLITE_PRIVATE int sqlite3PagerWalSystemErrno(Pager *)
```

[Разбор связанной реализации](symbols-0606.md#sym-605917)

<a id="sym-603814"></a>

## sqlite3BtreeOpen

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16225 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeOpen(sqlite3_vfs * pVfs,const char * zFilename,sqlite3 * db,Btree ** ppBtree,int flags,int vfsFlags)
```

[Разбор связанной реализации](symbols-0607.md#sym-606085)

<a id="sym-603815"></a>

## sqlite3BtreeClose

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16245 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeClose(Btree *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606089)

<a id="sym-603816"></a>

## sqlite3BtreeSetCacheSize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16246 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeSetCacheSize(Btree *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606090)

<a id="sym-603817"></a>

## sqlite3BtreeSetSpillSize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16247 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeSetSpillSize(Btree *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606091)

<a id="sym-603818"></a>

## sqlite3BtreeSetMmapLimit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16249 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeSetMmapLimit(Btree *,sqlite3_int64)
```

[Разбор связанной реализации](symbols-0607.md#sym-606092)

<a id="sym-603819"></a>

## sqlite3BtreeSetPagerFlags

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16251 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeSetPagerFlags(Btree *,unsigned)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 121263](symbols-0608.md#sym-607030) · [строка 139767](symbols-0608.md#sym-607353) · [строка 156187](symbols-0608.md#sym-607554)

<a id="sym-603820"></a>

## sqlite3BtreeSetPageSize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16252 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeSetPageSize(Btree * p,int nPagesize,int nReserve,int eFix)
```

[Разбор связанной реализации](symbols-0607.md#sym-606094)

<a id="sym-603821"></a>

## sqlite3BtreeGetPageSize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16253 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeGetPageSize(Btree *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606095)

<a id="sym-603822"></a>

## sqlite3BtreeMaxPageCount

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16254 · prototype

```
SQLITE_PRIVATE Pgno sqlite3BtreeMaxPageCount(Btree *,Pgno)
```

[Разбор связанной реализации](symbols-0607.md#sym-606098)

<a id="sym-603823"></a>

## sqlite3BtreeLastPage

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16255 · prototype

```
SQLITE_PRIVATE Pgno sqlite3BtreeLastPage(Btree *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606077)

<a id="sym-603824"></a>

## sqlite3BtreeSecureDelete

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16256 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeSecureDelete(Btree *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606099)

<a id="sym-603825"></a>

## sqlite3BtreeGetRequestedReserve

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16257 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeGetRequestedReserve(Btree *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606097)

<a id="sym-603826"></a>

## sqlite3BtreeGetReserveNoMutex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16258 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeGetReserveNoMutex(Btree * p)
```

[Разбор связанной реализации](symbols-0607.md#sym-606096)

<a id="sym-603827"></a>

## sqlite3BtreeSetAutoVacuum

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16259 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeSetAutoVacuum(Btree *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606100)

<a id="sym-603828"></a>

## sqlite3BtreeGetAutoVacuum

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16260 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeGetAutoVacuum(Btree *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606101)

<a id="sym-603829"></a>

## sqlite3BtreeBeginTrans

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16261 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeBeginTrans(Btree *,int,int *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606110)

<a id="sym-603830"></a>

## sqlite3BtreeCommitPhaseOne

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16262 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeCommitPhaseOne(Btree *,const char *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606119)

<a id="sym-603831"></a>

## sqlite3BtreeCommitPhaseTwo

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16263 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeCommitPhaseTwo(Btree *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606121)

<a id="sym-603832"></a>

## sqlite3BtreeCommit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16264 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeCommit(Btree *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606122)

<a id="sym-603833"></a>

## sqlite3BtreeRollback

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16265 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeRollback(Btree *,int,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606125)

<a id="sym-603834"></a>

## sqlite3BtreeBeginStmt

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16266 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeBeginStmt(Btree *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606126)

<a id="sym-603835"></a>

## sqlite3BtreeCreateTable

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16267 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeCreateTable(Btree *,Pgno *,int flags)
```

[Разбор связанной реализации](symbols-0607.md#sym-606202)

<a id="sym-603836"></a>

## sqlite3BtreeTxnState

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16268 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeTxnState(Btree *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606226)

<a id="sym-603837"></a>

## sqlite3BtreeIsInBackup

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16269 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeIsInBackup(Btree *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606228)

<a id="sym-603838"></a>

## sqlite3BtreeSchema

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16271 · prototype

```
SQLITE_PRIVATE void * sqlite3BtreeSchema(Btree *,int,void (*)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-603839"></a>

## sqlite3BtreeSchemaLocked

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16272 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeSchemaLocked(Btree * pBtree)
```

[Разбор связанной реализации](symbols-0607.md#sym-606230)

<a id="sym-603840"></a>

## sqlite3BtreeLockTable

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16274 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeLockTable(Btree * pBtree,int iTab,u8 isWriteLock)
```

[Разбор связанной реализации](symbols-0607.md#sym-606231)

<a id="sym-603841"></a>

## sqlite3BtreeSavepoint

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16279 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeSavepoint(Btree *,int,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606127)

Комментарий исходника

```
in vdbe.c and pager.c See https://sqlite.org/lang_savepoint.html
```

<a id="sym-603842"></a>

## sqlite3BtreeCheckpoint

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16283 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeCheckpoint(Btree *,int,int *,int *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606227)

<a id="sym-603843"></a>

## sqlite3BtreeGetFilename

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16286 · prototype

```
SQLITE_PRIVATE const char * sqlite3BtreeGetFilename(Btree *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606224)

<a id="sym-603844"></a>

## sqlite3BtreeGetJournalname

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16287 · prototype

```
SQLITE_PRIVATE const char * sqlite3BtreeGetJournalname(Btree *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606225)

<a id="sym-603845"></a>

## sqlite3BtreeCopyFile

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16288 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeCopyFile(Btree *,Btree *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606256)

<a id="sym-603846"></a>

## sqlite3BtreeIncrVacuum

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16290 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeIncrVacuum(Btree *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606117)

<a id="sym-603847"></a>

## sqlite3BtreeDropTable

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16305 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeDropTable(Btree *,int,int *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606207)

<a id="sym-603848"></a>

## sqlite3BtreeClearTable

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16306 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeClearTable(Btree *,int,i64 *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606204)

<a id="sym-603849"></a>

## sqlite3BtreeClearTableOfCursor

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16307 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeClearTableOfCursor(BtCursor *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606205)

<a id="sym-603850"></a>

## sqlite3BtreeTripAllCursors

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16308 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeTripAllCursors(Btree *,int,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606123)

<a id="sym-603851"></a>

## sqlite3BtreeGetMeta

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16310 · prototype

```
SQLITE_PRIVATE void sqlite3BtreeGetMeta(Btree * pBtree,int idx,u32 * pValue)
```

[Разбор связанной реализации](symbols-0607.md#sym-606208)

<a id="sym-603852"></a>

## sqlite3BtreeUpdateMeta

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16311 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeUpdateMeta(Btree *,int idx,u32 value)
```

[Разбор связанной реализации](symbols-0607.md#sym-606209)

<a id="sym-603853"></a>

## sqlite3BtreeNewDb

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16313 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeNewDb(Btree * p)
```

[Разбор связанной реализации](symbols-0607.md#sym-606108)

<a id="sym-603854"></a>

## sqlite3BtreeCursor

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16414 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeCursor(Btree *,Pgno iTable,int wrFlag,struct KeyInfo *,BtCursor * pCursor)
```

[Разбор связанной реализации](symbols-0607.md#sym-606130)

<a id="sym-603855"></a>

## sqlite3BtreeFakeValidCursor

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16421 · prototype

```
SQLITE_PRIVATE BtCursor * sqlite3BtreeFakeValidCursor(void)
```

[Разбор связанной реализации](symbols-0607.md#sym-606045)

<a id="sym-603856"></a>

## sqlite3BtreeCursorSize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16422 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeCursorSize(void)
```

[Разбор связанной реализации](symbols-0607.md#sym-606131)

<a id="sym-603857"></a>

## sqlite3BtreeClosesWithCursor

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16424 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeClosesWithCursor(Btree *,BtCursor *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606132)

<a id="sym-603858"></a>

## sqlite3BtreeCursorZero

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16426 · prototype

```
SQLITE_PRIVATE void sqlite3BtreeCursorZero(BtCursor *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606133)

<a id="sym-603859"></a>

## sqlite3BtreeCursorHintFlags

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16427 · prototype

```
SQLITE_PRIVATE void sqlite3BtreeCursorHintFlags(BtCursor *,unsigned)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 97795](symbols-0607.md#sym-606647)

<a id="sym-603860"></a>

## sqlite3BtreeCursorHint

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16429 · prototype

```
SQLITE_PRIVATE void sqlite3BtreeCursorHint(BtCursor *,int,...)
```

[Разбор связанной реализации](symbols-0607.md#sym-606047)

<a id="sym-603861"></a>

## sqlite3BtreeCloseCursor

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16432 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeCloseCursor(BtCursor *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606134)

<a id="sym-603862"></a>

## sqlite3BtreeTableMoveto

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16433 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeTableMoveto(BtCursor *,i64 intKey,int bias,int * pRes)
```

[Разбор связанной реализации](symbols-0607.md#sym-606164)

<a id="sym-603863"></a>

## sqlite3BtreeIndexMoveto

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16439 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeIndexMoveto(BtCursor *,UnpackedRecord * pUnKey,int * pRes)
```

[Разбор связанной реализации](symbols-0607.md#sym-606167)

<a id="sym-603864"></a>

## sqlite3BtreeCursorHasMoved

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16444 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeCursorHasMoved(BtCursor *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606044)

<a id="sym-603865"></a>

## sqlite3BtreeCursorRestore

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16445 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeCursorRestore(BtCursor *,int *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606046)

<a id="sym-603866"></a>

## sqlite3BtreeDelete

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16446 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeDelete(BtCursor *,u8 flags)
```

[Разбор связанной реализации](symbols-0607.md#sym-606200)

<a id="sym-603867"></a>

## sqlite3BtreeInsert

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16497 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeInsert(BtCursor *,const BtreePayload * pPayload,int flags,int seekResult)
```

[Разбор связанной реализации](symbols-0607.md#sym-606198)

<a id="sym-603868"></a>

## sqlite3BtreeFirst

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16499 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeFirst(BtCursor *,int * pRes)
```

[Разбор связанной реализации](symbols-0607.md#sym-606160)

<a id="sym-603869"></a>

## sqlite3BtreeLast

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16500 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeLast(BtCursor *,int * pRes)
```

[Разбор связанной реализации](symbols-0607.md#sym-606163)

<a id="sym-603870"></a>

## sqlite3BtreeNext

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16501 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeNext(BtCursor *,int flags)
```

[Разбор связанной реализации](symbols-0607.md#sym-606171)

<a id="sym-603871"></a>

## sqlite3BtreeEof

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16502 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeEof(BtCursor *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606168)

<a id="sym-603872"></a>

## sqlite3BtreePrevious

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16503 · prototype

```
SQLITE_PRIVATE int sqlite3BtreePrevious(BtCursor *,int flags)
```

[Разбор связанной реализации](symbols-0607.md#sym-606173)

<a id="sym-603873"></a>

## sqlite3BtreeIntegerKey

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16504 · prototype

```
SQLITE_PRIVATE i64 sqlite3BtreeIntegerKey(BtCursor *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606140)

<a id="sym-603874"></a>

## sqlite3BtreeCursorPin

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16505 · prototype

```
SQLITE_PRIVATE void sqlite3BtreeCursorPin(BtCursor *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606141)

<a id="sym-603875"></a>

## sqlite3BtreeCursorUnpin

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16506 · prototype

```
SQLITE_PRIVATE void sqlite3BtreeCursorUnpin(BtCursor *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606142)

<a id="sym-603876"></a>

## sqlite3BtreeOffset

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16507 · prototype

```
SQLITE_PRIVATE i64 sqlite3BtreeOffset(BtCursor *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606143)

<a id="sym-603877"></a>

## sqlite3BtreePayload

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16508 · prototype

```
SQLITE_PRIVATE int sqlite3BtreePayload(BtCursor *,u32 offset,u32 amt,void *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606149)

<a id="sym-603878"></a>

## sqlite3BtreePayloadFetch

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16509 · prototype

```
SQLITE_PRIVATE const void * sqlite3BtreePayloadFetch(BtCursor *,u32 * pAmt)
```

[Разбор связанной реализации](symbols-0607.md#sym-606153)

<a id="sym-603879"></a>

## sqlite3BtreePayloadSize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16510 · prototype

```
SQLITE_PRIVATE u32 sqlite3BtreePayloadSize(BtCursor *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606144)

<a id="sym-603880"></a>

## sqlite3BtreeMaxRecordSize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16511 · prototype

```
SQLITE_PRIVATE sqlite3_int64 sqlite3BtreeMaxRecordSize(BtCursor *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606145)

<a id="sym-603881"></a>

## sqlite3BtreeIntegrityCheck

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16513 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeIntegrityCheck(sqlite3 * db,Btree * p,Pgno * aRoot,sqlite3_value * aCnt,int nRoot,int mxErr,int * pnErr,char ** pzOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-603882"></a>

## sqlite3BtreePager

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16523 · prototype

```
SQLITE_PRIVATE struct Pager * sqlite3BtreePager(Btree *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606211)

<a id="sym-603883"></a>

## sqlite3BtreeRowCountEst

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16524 · prototype

```
SQLITE_PRIVATE i64 sqlite3BtreeRowCountEst(BtCursor *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606169)

<a id="sym-603884"></a>

## sqlite3BtreePayloadChecked

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16527 · prototype

```
SQLITE_PRIVATE int sqlite3BtreePayloadChecked(BtCursor *,u32 offset,u32 amt,void *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606151)

<a id="sym-603885"></a>

## sqlite3BtreePutData

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16528 · prototype

```
SQLITE_PRIVATE int sqlite3BtreePutData(BtCursor *,u32 offset,u32 amt,void *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606232)

<a id="sym-603886"></a>

## sqlite3BtreeIncrblobCursor

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16529 · prototype

```
SQLITE_PRIVATE void sqlite3BtreeIncrblobCursor(BtCursor *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606233)

<a id="sym-603887"></a>

## sqlite3BtreeClearCursor

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16531 · prototype

```
SQLITE_PRIVATE void sqlite3BtreeClearCursor(BtCursor *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606041)

<a id="sym-603888"></a>

## sqlite3BtreeSetVersion

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16532 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeSetVersion(Btree * pBt,int iVersion)
```

[Разбор связанной реализации](symbols-0607.md#sym-606234)

<a id="sym-603889"></a>

## sqlite3BtreeCursorHasHint

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16533 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeCursorHasHint(BtCursor *,unsigned int mask)
```

[Разбор связанной реализации](symbols-0607.md#sym-606235)

<a id="sym-603890"></a>

## sqlite3BtreeIsReadonly

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16534 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeIsReadonly(Btree * pBt)
```

[Разбор связанной реализации](symbols-0607.md#sym-606236)

<a id="sym-603891"></a>

## sqlite3HeaderSizeBtree

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16535 · prototype

```
SQLITE_PRIVATE int sqlite3HeaderSizeBtree(void)
```

[Разбор связанной реализации](symbols-0607.md#sym-606237)

<a id="sym-603892"></a>

## sqlite3BtreeSeekCount

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16538 · prototype

```
SQLITE_PRIVATE sqlite3_uint64 sqlite3BtreeSeekCount(Btree *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606017)

<a id="sym-603893"></a>

## sqlite3BtreeCursorIsValid

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16544 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeCursorIsValid(BtCursor *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606138)

<a id="sym-603894"></a>

## sqlite3BtreeCursorIsValidNN

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16546 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeCursorIsValidNN(BtCursor *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606139)

<a id="sym-603895"></a>

## sqlite3BtreeCount

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16548 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeCount(sqlite3 *,BtCursor *,i64 *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606210)

<a id="sym-603896"></a>

## sqlite3BtreeCursorInfo

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16551 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeCursorInfo(BtCursor *,int *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-603897"></a>

## sqlite3BtreeCursorList

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16552 · prototype

```
SQLITE_PRIVATE void sqlite3BtreeCursorList(Btree *)
```

Реализация для этой записи пока не установлена.

<a id="sym-603898"></a>

## sqlite3BtreeCheckpoint

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16556 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeCheckpoint(Btree *,int,int *,int *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606227)

<a id="sym-603899"></a>

## sqlite3BtreeTransferRow

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16559 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeTransferRow(BtCursor *,BtCursor *,i64)
```

[Разбор связанной реализации](symbols-0607.md#sym-606199)

<a id="sym-603900"></a>

## sqlite3BtreeClearCache

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16561 · prototype

```
SQLITE_PRIVATE void sqlite3BtreeClearCache(Btree *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606238)

<a id="sym-603901"></a>

## sqlite3BtreeEnter

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16569 · prototype

```
SQLITE_PRIVATE void sqlite3BtreeEnter(Btree *)
```

[Одноимённые определения макроса](macros.md#macro-2345)

Употребления имени в той же области · [строка 70542](symbols-0607.md#sym-606006) · [строка 70648](symbols-0607.md#sym-606014) · [строка 73575](symbols-0607.md#sym-606089) · [строка 73639](symbols-0607.md#sym-606090)

<a id="sym-603902"></a>

## sqlite3BtreeEnterAll

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16570 · prototype

```
SQLITE_PRIVATE void sqlite3BtreeEnterAll(sqlite3 *)
```

[Одноимённые определения макроса](macros.md#macro-2346)

Употребления имени в той же области · [строка 24301](symbols-0605.md#sym-604806) · [строка 35319](symbols-0606.md#sym-605176) · [строка 102777](symbols-0607.md#sym-606649) · [строка 118241](symbols-0607.md#sym-606990)

<a id="sym-603903"></a>

## sqlite3BtreeSharable

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16571 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeSharable(Btree *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606239)

<a id="sym-603904"></a>

## sqlite3BtreeEnterCursor

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16572 · prototype

```
SQLITE_PRIVATE void sqlite3BtreeEnterCursor(BtCursor *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606014)

<a id="sym-603905"></a>

## sqlite3BtreeConnectionCount

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16573 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeConnectionCount(Btree *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606240)

<a id="sym-603906"></a>

## sqlite3BtreeLeave

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16583 · prototype

```
SQLITE_PRIVATE void sqlite3BtreeLeave(Btree *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606004)

<a id="sym-603907"></a>

## sqlite3BtreeLeaveCursor

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16584 · prototype

```
SQLITE_PRIVATE void sqlite3BtreeLeaveCursor(BtCursor *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606015)

<a id="sym-603908"></a>

## sqlite3BtreeLeaveAll

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16585 · prototype

```
SQLITE_PRIVATE void sqlite3BtreeLeaveAll(sqlite3 *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606009)

<a id="sym-603909"></a>

## sqlite3BtreeHoldsMutex

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16588 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeHoldsMutex(Btree *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606005)

Комментарий исходника

```
These routines are used inside assert() statements only.
```

<a id="sym-603910"></a>

## sqlite3BtreeHoldsAllMutexes

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16589 · prototype

```
SQLITE_PRIVATE int sqlite3BtreeHoldsAllMutexes(sqlite3 *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606010)

<a id="sym-603911"></a>

## sqlite3SchemaMutexHeld

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 16590 · prototype

```
SQLITE_PRIVATE int sqlite3SchemaMutexHeld(sqlite3 *,int,Schema *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606011)

<a id="sym-603912"></a>

## sqlite3VdbeCreate

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17045 · prototype

```
SQLITE_PRIVATE Vdbe * sqlite3VdbeCreate(Parse *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606328)

Комментарий исходника

```
* Prototypes for the VDBE interface.  See comments on the implementation
* for a description of what each of these routines does.
```

<a id="sym-603913"></a>

## sqlite3VdbeParser

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17046 · prototype

```
SQLITE_PRIVATE Parse * sqlite3VdbeParser(Vdbe *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606329)

<a id="sym-603914"></a>

## sqlite3VdbeAddOp0

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17047 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeAddOp0(Vdbe *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606339)

<a id="sym-603915"></a>

## sqlite3VdbeAddOp1

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17048 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeAddOp1(Vdbe *,int,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606340)

<a id="sym-603916"></a>

## sqlite3VdbeAddOp2

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17049 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeAddOp2(Vdbe *,int,int,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606341)

<a id="sym-603917"></a>

## sqlite3VdbeGoto

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17050 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeGoto(Vdbe *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606344)

<a id="sym-603918"></a>

## sqlite3VdbeLoadString

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17051 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeLoadString(Vdbe *,int,const char *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606345)

<a id="sym-603919"></a>

## sqlite3VdbeMultiLoad

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17052 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeMultiLoad(Vdbe *,int,const char *,...)
```

[Разбор связанной реализации](symbols-0607.md#sym-606346)

<a id="sym-603920"></a>

## sqlite3VdbeAddOp3

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17053 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeAddOp3(Vdbe *,int,int,int,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606342)

<a id="sym-603921"></a>

## sqlite3VdbeAddOp4

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17054 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeAddOp4(Vdbe *,int,int,int,int,const char * zP4,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606347)

<a id="sym-603922"></a>

## sqlite3VdbeAddOp4Dup8

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17055 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeAddOp4Dup8(Vdbe *,int,int,int,int,const u8 *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606349)

<a id="sym-603923"></a>

## sqlite3VdbeAddOp4Int

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17056 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeAddOp4Int(Vdbe *,int,int,int,int,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606343)

<a id="sym-603924"></a>

## sqlite3VdbeAddFunctionCall

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17057 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeAddFunctionCall(Parse *,int,int,int,int,const FuncDef *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606348)

<a id="sym-603925"></a>

## sqlite3VdbeEndCoroutine

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17058 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeEndCoroutine(Vdbe *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606355)

<a id="sym-603926"></a>

## sqlite3VdbeVerifyNoMallocRequired

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17060 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeVerifyNoMallocRequired(Vdbe * p,int N)
```

[Разбор связанной реализации](symbols-0607.md#sym-606368)

<a id="sym-603927"></a>

## sqlite3VdbeVerifyNoResultRow

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17061 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeVerifyNoResultRow(Vdbe * p)
```

[Разбор связанной реализации](symbols-0607.md#sym-606369)

<a id="sym-603928"></a>

## sqlite3VdbeVerifyAbortable

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17067 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeVerifyAbortable(Vdbe * p,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606370)

<a id="sym-603929"></a>

## sqlite3VdbeNoJumpsOutsideSubrtn

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17068 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeNoJumpsOutsideSubrtn(Vdbe *,int,int,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606366)

<a id="sym-603930"></a>

## sqlite3VdbeAddOpList

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17073 · prototype

```
SQLITE_PRIVATE VdbeOp * sqlite3VdbeAddOpList(Vdbe *,int nOp,VdbeOpList const * aOp,int iLineno)
```

[Разбор связанной реализации](symbols-0607.md#sym-606372)

<a id="sym-603931"></a>

## sqlite3VdbeExplain

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17075 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeExplain(Parse *,u8,const char *,...)
```

[Разбор связанной реализации](symbols-0607.md#sym-606352)

<a id="sym-603932"></a>

## sqlite3VdbeExplainPop

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17076 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeExplainPop(Parse *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606353)

<a id="sym-603933"></a>

## sqlite3VdbeExplainParent

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17077 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeExplainParent(Parse *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606350)

<a id="sym-603934"></a>

## sqlite3ExplainBreakpoint

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17094 · prototype

```
SQLITE_PRIVATE void sqlite3ExplainBreakpoint(const char *,const char *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606351)

<a id="sym-603935"></a>

## sqlite3VdbeAddParseSchemaOp

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17098 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeAddParseSchemaOp(Vdbe *,int,char *,u16)
```

[Разбор связанной реализации](symbols-0607.md#sym-606354)

<a id="sym-603936"></a>

## sqlite3VdbeChangeOpcode

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17099 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeChangeOpcode(Vdbe *,int addr,u8)
```

[Разбор связанной реализации](symbols-0607.md#sym-606376)

<a id="sym-603937"></a>

## sqlite3VdbeChangeP1

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17100 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeChangeP1(Vdbe *,int addr,int P1)
```

[Разбор связанной реализации](symbols-0607.md#sym-606377)

<a id="sym-603938"></a>

## sqlite3VdbeChangeP2

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17101 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeChangeP2(Vdbe *,int addr,int P2)
```

[Разбор связанной реализации](symbols-0607.md#sym-606378)

<a id="sym-603939"></a>

## sqlite3VdbeChangeP3

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17102 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeChangeP3(Vdbe *,int addr,int P3)
```

[Разбор связанной реализации](symbols-0607.md#sym-606379)

<a id="sym-603940"></a>

## sqlite3VdbeChangeP5

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17103 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeChangeP5(Vdbe *,u16 P5)
```

[Разбор связанной реализации](symbols-0607.md#sym-606380)

<a id="sym-603941"></a>

## sqlite3VdbeTypeofColumn

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17104 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeTypeofColumn(Vdbe *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606381)

<a id="sym-603942"></a>

## sqlite3VdbeJumpHere

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17105 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeJumpHere(Vdbe *,int addr)
```

[Разбор связанной реализации](symbols-0607.md#sym-606382)

<a id="sym-603943"></a>

## sqlite3VdbeJumpHereOrPopInst

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17106 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeJumpHereOrPopInst(Vdbe *,int addr)
```

[Разбор связанной реализации](symbols-0607.md#sym-606383)

<a id="sym-603944"></a>

## sqlite3VdbeChangeToNoop

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17107 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeChangeToNoop(Vdbe *,int addr)
```

[Разбор связанной реализации](symbols-0607.md#sym-606391)

<a id="sym-603945"></a>

## sqlite3VdbeDeletePriorOpcode

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17108 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeDeletePriorOpcode(Vdbe *,u8 op)
```

[Разбор связанной реализации](symbols-0607.md#sym-606392)

<a id="sym-603946"></a>

## sqlite3VdbeReleaseRegisters

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17110 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeReleaseRegisters(Parse *,int addr,int n,u32 mask,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606393)

<a id="sym-603947"></a>

## sqlite3VdbeChangeP4

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17114 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeChangeP4(Vdbe *,int addr,const char * zP4,int N)
```

[Разбор связанной реализации](symbols-0607.md#sym-606395)

<a id="sym-603948"></a>

## sqlite3VdbeAppendP4

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17115 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeAppendP4(Vdbe *,void * pP4,int p4type)
```

[Разбор связанной реализации](symbols-0607.md#sym-606396)

<a id="sym-603949"></a>

## sqlite3VdbeSetP4KeyInfo

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17116 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeSetP4KeyInfo(Parse *,Index *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606397)

<a id="sym-603950"></a>

## sqlite3VdbeUsesBtree

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17117 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeUsesBtree(Vdbe *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606408)

<a id="sym-603951"></a>

## sqlite3VdbeGetOp

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17118 · prototype

```
SQLITE_PRIVATE VdbeOp * sqlite3VdbeGetOp(Vdbe *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606402)

<a id="sym-603952"></a>

## sqlite3VdbeGetLastOp

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17119 · prototype

```
SQLITE_PRIVATE VdbeOp * sqlite3VdbeGetLastOp(Vdbe *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606403)

<a id="sym-603953"></a>

## sqlite3VdbeMakeLabel

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17120 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeMakeLabel(Parse *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606356)

<a id="sym-603954"></a>

## sqlite3VdbeRunOnlyOnce

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17121 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeRunOnlyOnce(Vdbe *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606359)

<a id="sym-603955"></a>

## sqlite3VdbeReusable

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17122 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeReusable(Vdbe *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606360)

<a id="sym-603956"></a>

## sqlite3VdbeDelete

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17123 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeDelete(Vdbe *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606446)

<a id="sym-603957"></a>

## sqlite3VdbeMakeReady

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17124 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeMakeReady(Vdbe *,Parse *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606424)

<a id="sym-603958"></a>

## sqlite3VdbeFinalize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17125 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeFinalize(Vdbe *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606443)

<a id="sym-603959"></a>

## sqlite3VdbeResolveLabel

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17126 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeResolveLabel(Vdbe *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606358)

<a id="sym-603960"></a>

## sqlite3VdbeCurrentAddr

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17127 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeCurrentAddr(Vdbe *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606367)

<a id="sym-603961"></a>

## sqlite3VdbeAssertMayAbort

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17129 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeAssertMayAbort(Vdbe *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606362)

<a id="sym-603962"></a>

## sqlite3VdbeResetStepResult

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17131 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeResetStepResult(Vdbe *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606439)

<a id="sym-603963"></a>

## sqlite3VdbeRewind

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17132 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeRewind(Vdbe *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606423)

<a id="sym-603964"></a>

## sqlite3VdbeReset

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17133 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeReset(Vdbe *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606442)

<a id="sym-603965"></a>

## sqlite3VdbeSetNumCols

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17134 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeSetNumCols(Vdbe *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606431)

<a id="sym-603966"></a>

## sqlite3VdbeSetColName

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17135 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeSetColName(Vdbe *,int,int,const char *,void (*)(void *))
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 128350](symbols-0608.md#sym-607194) · [строка 139719](symbols-0608.md#sym-607350) · [строка 139996](symbols-0608.md#sym-607359) · [строка 145771](symbols-0608.md#sym-607424)

<a id="sym-603967"></a>

## sqlite3VdbeCountChanges

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17136 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeCountChanges(Vdbe *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606476)

<a id="sym-603968"></a>

## sqlite3VdbeDb

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17137 · prototype

```
SQLITE_PRIVATE sqlite3 * sqlite3VdbeDb(Vdbe *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606478)

<a id="sym-603969"></a>

## sqlite3VdbePrepareFlags

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17138 · prototype

```
SQLITE_PRIVATE u8 sqlite3VdbePrepareFlags(Vdbe *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606479)

<a id="sym-603970"></a>

## sqlite3VdbeSetSql

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17139 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeSetSql(Vdbe *,const char * z,int n,u8)
```

[Разбор связанной реализации](symbols-0607.md#sym-606331)

<a id="sym-603971"></a>

## sqlite3VdbeAddDblquoteStr

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17141 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeAddDblquoteStr(sqlite3 *,Vdbe *,const char *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606332)

<a id="sym-603972"></a>

## sqlite3VdbeUsesDoubleQuotedString

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17142 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeUsesDoubleQuotedString(Vdbe *,const char *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606333)

<a id="sym-603973"></a>

## sqlite3VdbeSwap

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17144 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeSwap(Vdbe *,Vdbe *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606334)

<a id="sym-603974"></a>

## sqlite3VdbeTakeOpArray

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17145 · prototype

```
SQLITE_PRIVATE VdbeOp * sqlite3VdbeTakeOpArray(Vdbe *,int *,int *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606371)

<a id="sym-603975"></a>

## sqlite3VdbeGetBoundValue

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17146 · prototype

```
SQLITE_PRIVATE sqlite3_value * sqlite3VdbeGetBoundValue(Vdbe *,int,u8)
```

[Разбор связанной реализации](symbols-0607.md#sym-606480)

<a id="sym-603976"></a>

## sqlite3VdbeSetVarmask

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17147 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeSetVarmask(Vdbe *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606481)

<a id="sym-603977"></a>

## sqlite3VdbeExpandSql

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17149 · prototype

```
SQLITE_PRIVATE char * sqlite3VdbeExpandSql(Vdbe *,const char *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606619)

<a id="sym-603978"></a>

## sqlite3MemCompare

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17151 · prototype

```
SQLITE_PRIVATE int sqlite3MemCompare(const Mem *,const Mem *,const CollSeq *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606466)

<a id="sym-603979"></a>

## sqlite3BlobCompare

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17152 · prototype

```
SQLITE_PRIVATE int sqlite3BlobCompare(const Mem *,const Mem *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 89621](symbols-0607.md#sym-606466)

<a id="sym-603980"></a>

## sqlite3VdbeRecordUnpack

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17154 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeRecordUnpack(KeyInfo *,int,const void *,UnpackedRecord *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606457)

<a id="sym-603981"></a>

## sqlite3VdbeRecordCompare

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17155 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeRecordCompare(int,const void *,UnpackedRecord *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606469)

<a id="sym-603982"></a>

## sqlite3VdbeRecordCompareWithSkip

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17156 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeRecordCompareWithSkip(int,const void *,UnpackedRecord *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606468)

<a id="sym-603983"></a>

## sqlite3VdbeAllocUnpackedRecord

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17157 · prototype

```
SQLITE_PRIVATE UnpackedRecord * sqlite3VdbeAllocUnpackedRecord(KeyInfo *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606456)

<a id="sym-603984"></a>

## sqlite3VdbeFindCompare

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17160 · prototype

```
SQLITE_PRIVATE RecordCompare sqlite3VdbeFindCompare(UnpackedRecord *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606472)

<a id="sym-603985"></a>

## sqlite3VdbeLinkSubProgram

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17162 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeLinkSubProgram(Vdbe *,SubProgram *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606389)

<a id="sym-603986"></a>

## sqlite3VdbeHasSubProgram

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17163 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeHasSubProgram(Vdbe *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606390)

<a id="sym-603987"></a>

## sqlite3MemSetArrayInt64

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17165 · prototype

```
SQLITE_PRIVATE void sqlite3MemSetArrayInt64(sqlite3_value * aMem,int iIdx,i64 val)
```

[Разбор связанной реализации](symbols-0607.md#sym-606294)

<a id="sym-603988"></a>

## sqlite3NotPureFunc

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17167 · prototype

```
SQLITE_PRIVATE int sqlite3NotPureFunc(sqlite3_context *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606482)

<a id="sym-603989"></a>

## sqlite3VdbeBytecodeVtabInit

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17169 · prototype

```
SQLITE_PRIVATE int sqlite3VdbeBytecodeVtabInit(sqlite3 *)
```

Реализация для этой записи пока не установлена.

<a id="sym-603990"></a>

## sqlite3VdbeComment

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17180 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeComment(Vdbe *,const char *,...)
```

[Разбор связанной реализации](symbols-0607.md#sym-606399)

<a id="sym-603991"></a>

## sqlite3VdbeNoopComment

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17182 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeNoopComment(Vdbe *,const char *,...)
```

[Разбор связанной реализации](symbols-0607.md#sym-606400)

<a id="sym-603992"></a>

## sqlite3VdbeSetLineNumber

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17236 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeSetLineNumber(Vdbe *,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606401)

<a id="sym-603993"></a>

## sqlite3VdbeScanStatus

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17262 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeScanStatus(Vdbe *,int,int,int,LogEst,const char *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606373)

<a id="sym-603994"></a>

## sqlite3VdbeScanStatusRange

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17263 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeScanStatusRange(Vdbe *,int,int,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606374)

<a id="sym-603995"></a>

## sqlite3VdbeScanStatusCounters

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17264 · prototype

```
SQLITE_PRIVATE void sqlite3VdbeScanStatusCounters(Vdbe *,int,int,int)
```

[Разбор связанной реализации](symbols-0607.md#sym-606375)

<a id="sym-603996"></a>

## sqlite3VdbePrintOp

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17272 · prototype

```
SQLITE_PRIVATE void sqlite3VdbePrintOp(FILE *,int,VdbeOp *)
```

[Разбор связанной реализации](symbols-0607.md#sym-606412)

<a id="sym-603997"></a>

## sqlite3CursorRangeHintExprCheck

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17276 · prototype

```
SQLITE_PRIVATE int sqlite3CursorRangeHintExprCheck(Walker * pWalker,Expr * pExpr)
```

[Разбор связанной реализации](symbols-0607.md#sym-606483)

<a id="sym-603998"></a>

## sqlite3PcacheInitialize

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17346 · prototype

```
SQLITE_PRIVATE int sqlite3PcacheInitialize(void)
```

[Разбор связанной реализации](symbols-0606.md#sym-605654)

Комментарий исходника

```
Initialize and shutdown the page cache subsystem
```

<a id="sym-603999"></a>

## sqlite3PcacheShutdown

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17347 · prototype

```
SQLITE_PRIVATE void sqlite3PcacheShutdown(void)
```

[Разбор связанной реализации](symbols-0606.md#sym-605655)

<a id="sym-604000"></a>

## sqlite3PCacheBufferSetup

Plugins/Runtime/Database/SQLiteCore/Source/SQLiteCore/Private/sqlite/sqlite3.inl, строка 17352 · prototype

```
SQLITE_PRIVATE void sqlite3PCacheBufferSetup(void *,int sz,int n)
```

[Разбор связанной реализации](symbols-0606.md#sym-605689)

Комментарий исходника

```
Page cache buffer management:
* These routines implement SQLITE_CONFIG_PAGECACHE.
```

