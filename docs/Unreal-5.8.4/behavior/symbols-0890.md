# Записи 889001–890000

[По модулям](README.md) · [Предыдущий том](symbols-0889.md) · [Следующий том](symbols-0891.md)

<a id="sym-889001"></a>

## UAssetDefinition_PropDataAsset::GetIconBrush

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.cpp, строка 43 · function

```
const FSlateBrush * UAssetDefinition_PropDataAsset::GetIconBrush(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 43–46

```
45 Возвращает FPerformanceCaptureStyle::Get().GetBrush("ClassIcon.PCapPropDataAsset")
```

<a id="sym-889002"></a>

## UAssetDefinition_PropDataAsset::GetThumbnailBrush

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.cpp, строка 48 · function

```
const FSlateBrush * UAssetDefinition_PropDataAsset::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 48–51

```
50 Возвращает FPerformanceCaptureStyle::Get().GetBrush("ClassThumbnail.PCapPropDataAsset")
```

<a id="sym-889003"></a>

## UAssetDefinition_SessionTemplateAsset::GetIconBrush

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.cpp, строка 56 · function

```
const FSlateBrush * UAssetDefinition_SessionTemplateAsset::GetIconBrush(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 56–59

```
58 Возвращает FPerformanceCaptureStyle::Get().GetBrush("ClassIcon.PCapSessionTemplate")
```

<a id="sym-889004"></a>

## UAssetDefinition_SessionTemplateAsset::GetThumbnailBrush

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.cpp, строка 61 · function

```
const FSlateBrush * UAssetDefinition_SessionTemplateAsset::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 61–64

```
63 Возвращает FPerformanceCaptureStyle::Get().GetBrush("ClassThumbnail.PCapSessionTemplate")
```

<a id="sym-889005"></a>

## UAssetDefinition_PCapDataWorkflowCustomization::GetIconBrush

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.cpp, строка 69 · function

```
const FSlateBrush * UAssetDefinition_PCapDataWorkflowCustomization::GetIconBrush(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 69–72

```
71 Возвращает FPerformanceCaptureStyle::Get().GetBrush("ClassIcon.PCapWorkflowCustomization")
```

<a id="sym-889006"></a>

## UAssetDefinition_PCapDataWorkflowCustomization::GetThumbnailBrush

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.cpp, строка 74 · function

```
const FSlateBrush * UAssetDefinition_PCapDataWorkflowCustomization::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 74–77

```
76 Возвращает FPerformanceCaptureStyle::Get().GetBrush("ClassThumbnail.PCapWorkflowCustomization")
```

<a id="sym-889007"></a>

## UAssetDefinition_PCapDataTable::GetAssetDisplayName

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.h, строка 23 · function

```
FText UAssetDefinition_PCapDataTable::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "PCapDataTable", "PCap Data Table". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает NSLOCTEXT("AssetDefinition", "PCapDataTable", "PCap Data Table")
```

<a id="sym-889008"></a>

## UAssetDefinition_PCapDataTable::GetAssetColor

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.h, строка 24 · function

```
FLinearColor UAssetDefinition_PCapDataTable::GetAssetColor() const
```

AST · строки 24–24

```
24 Возвращает FLinearColor(FColor(57, 181, 74))
```

<a id="sym-889009"></a>

## UAssetDefinition_PCapDataTable::GetAssetClass

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.h, строка 25 · function

```
TSoftClassPtr<UObject> UAssetDefinition_PCapDataTable::GetAssetClass() const
```

Возвращает результат UPCapDataTable::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает UPCapDataTable::StaticClass()
```

<a id="sym-889010"></a>

## UAssetDefinition_PCapDataTable::GetAssetCategories

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.h, строка 26 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_PCapDataTable::GetAssetCategories() const
```

AST · строки 26–36

```
28 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath( FAssetCategoryPath(NSLOCTEXT("AssetDefinition", "PCapDataTable_AssetCategory", "Virtual Production")), NSLOCTEXT("AssetDefinition", "PCapDataTable_CategorySection", "Performance Capture"), ECategoryMenuType::Section) };
35 Возвращает Categories
```

<a id="sym-889011"></a>

## UAssetDefinition_PCapDataTable::CanImport

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.h, строка 37 · function

```
bool UAssetDefinition_PCapDataTable::CanImport() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-889012"></a>

## UAssetDefinition_PCapDataAsset::GetAssetDisplayName

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.h, строка 47 · function

```
FText UAssetDefinition_PCapDataAsset::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "PCapDataAsset", "PCap DataAsset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает NSLOCTEXT("AssetDefinition", "PCapDataAsset", "PCap DataAsset")
```

<a id="sym-889013"></a>

## UAssetDefinition_PCapDataAsset::GetAssetColor

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.h, строка 48 · function

```
FLinearColor UAssetDefinition_PCapDataAsset::GetAssetColor() const
```

AST · строки 48–48

```
48 Возвращает FLinearColor(FColor(161, 57, 191))
```

<a id="sym-889014"></a>

## UAssetDefinition_PCapDataAsset::GetAssetClass

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.h, строка 49 · function

```
TSoftClassPtr<UObject> UAssetDefinition_PCapDataAsset::GetAssetClass() const
```

Возвращает результат UPCapDataAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает UPCapDataAsset::StaticClass()
```

<a id="sym-889015"></a>

## UAssetDefinition_PCapDataAsset::GetAssetCategories

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.h, строка 50 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_PCapDataAsset::GetAssetCategories() const
```

AST · строки 50–60

```
52 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath( FAssetCategoryPath(NSLOCTEXT("AssetDefinition", "PCapDataAsset_AssetCategory", "Virtual Production")), NSLOCTEXT("AssetDefinition", "PCapDataAsset_CategorySection", "Performance Capture"), ECategoryMenuType::Section) };
59 Возвращает Categories
```

<a id="sym-889016"></a>

## UAssetDefinition_PerformerDataAsset::GetAssetDisplayName

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.h, строка 71 · function

```
FText UAssetDefinition_PerformerDataAsset::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "PCapPerformerDataAsset", "PCap Performer Asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает NSLOCTEXT("AssetDefinition", "PCapPerformerDataAsset", "PCap Performer Asset")
```

<a id="sym-889017"></a>

## UAssetDefinition_PerformerDataAsset::GetIconBrush

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.h, строка 72 · prototype

```
const FSlateBrush * UAssetDefinition_PerformerDataAsset::GetIconBrush(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0889.md#sym-888997)

<a id="sym-889018"></a>

## UAssetDefinition_PerformerDataAsset::GetThumbnailBrush

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.h, строка 73 · prototype

```
const FSlateBrush * UAssetDefinition_PerformerDataAsset::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0889.md#sym-888998)

<a id="sym-889019"></a>

## UAssetDefinition_PerformerDataAsset::GetAssetClass

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.h, строка 74 · function

```
TSoftClassPtr<UObject> UAssetDefinition_PerformerDataAsset::GetAssetClass() const
```

Возвращает результат UPCapPerformerDataAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает UPCapPerformerDataAsset::StaticClass()
```

<a id="sym-889020"></a>

## UAssetDefinition_CharacterDataAsset::GetAssetDisplayName

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.h, строка 85 · function

```
FText UAssetDefinition_CharacterDataAsset::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "PCapCharacterDataAsset", "PCap Character Asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает NSLOCTEXT("AssetDefinition", "PCapCharacterDataAsset", "PCap Character Asset")
```

<a id="sym-889021"></a>

## UAssetDefinition_CharacterDataAsset::GetIconBrush

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.h, строка 86 · prototype

```
const FSlateBrush * UAssetDefinition_CharacterDataAsset::GetIconBrush(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0889.md#sym-888999)

<a id="sym-889022"></a>

## UAssetDefinition_CharacterDataAsset::GetThumbnailBrush

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.h, строка 87 · prototype

```
const FSlateBrush * UAssetDefinition_CharacterDataAsset::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0889.md#sym-889000)

<a id="sym-889023"></a>

## UAssetDefinition_CharacterDataAsset::GetAssetClass

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.h, строка 88 · function

```
TSoftClassPtr<UObject> UAssetDefinition_CharacterDataAsset::GetAssetClass() const
```

Возвращает результат UPCapCharacterDataAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает UPCapCharacterDataAsset::StaticClass()
```

<a id="sym-889024"></a>

## UAssetDefinition_PropDataAsset::GetAssetDisplayName

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.h, строка 99 · function

```
FText UAssetDefinition_PropDataAsset::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "PCapPropDataAsset", "PCap Prop Asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает NSLOCTEXT("AssetDefinition", "PCapPropDataAsset", "PCap Prop Asset")
```

<a id="sym-889025"></a>

## UAssetDefinition_PropDataAsset::GetIconBrush

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.h, строка 100 · prototype

```
const FSlateBrush * UAssetDefinition_PropDataAsset::GetIconBrush(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889001)

<a id="sym-889026"></a>

## UAssetDefinition_PropDataAsset::GetThumbnailBrush

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.h, строка 101 · prototype

```
const FSlateBrush * UAssetDefinition_PropDataAsset::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889002)

<a id="sym-889027"></a>

## UAssetDefinition_PropDataAsset::GetAssetClass

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.h, строка 102 · function

```
TSoftClassPtr<UObject> UAssetDefinition_PropDataAsset::GetAssetClass() const
```

Возвращает результат UPCapPropDataAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает UPCapPropDataAsset::StaticClass()
```

<a id="sym-889028"></a>

## UAssetDefinition_SessionTemplateAsset::GetAssetDisplayName

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.h, строка 113 · function

```
FText UAssetDefinition_SessionTemplateAsset::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "PCapSessionTemplate", "PCap Session Template". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает NSLOCTEXT("AssetDefinition", "PCapSessionTemplate", "PCap Session Template")
```

<a id="sym-889029"></a>

## UAssetDefinition_SessionTemplateAsset::GetIconBrush

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.h, строка 114 · prototype

```
const FSlateBrush * UAssetDefinition_SessionTemplateAsset::GetIconBrush(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889003)

<a id="sym-889030"></a>

## UAssetDefinition_SessionTemplateAsset::GetThumbnailBrush

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.h, строка 115 · prototype

```
const FSlateBrush * UAssetDefinition_SessionTemplateAsset::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889004)

<a id="sym-889031"></a>

## UAssetDefinition_SessionTemplateAsset::GetAssetClass

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.h, строка 116 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SessionTemplateAsset::GetAssetClass() const
```

Возвращает результат UPCapSessionTemplate::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает UPCapSessionTemplate::StaticClass()
```

<a id="sym-889032"></a>

## UAssetDefinition_PCapDataWorkflowCustomization::GetAssetDisplayName

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.h, строка 126 · function

```
FText UAssetDefinition_PCapDataWorkflowCustomization::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "PCapDataAsset", "PCap DataAsset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает NSLOCTEXT("AssetDefinition", "PCapDataAsset", "PCap DataAsset")
```

<a id="sym-889033"></a>

## UAssetDefinition_PCapDataWorkflowCustomization::GetAssetColor

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.h, строка 127 · function

```
FLinearColor UAssetDefinition_PCapDataWorkflowCustomization::GetAssetColor() const
```

AST · строки 127–127

```
127 Возвращает FLinearColor(FColor(161, 57, 191))
```

<a id="sym-889034"></a>

## UAssetDefinition_PCapDataWorkflowCustomization::GetIconBrush

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.h, строка 128 · prototype

```
const FSlateBrush * UAssetDefinition_PCapDataWorkflowCustomization::GetIconBrush(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889005)

<a id="sym-889035"></a>

## UAssetDefinition_PCapDataWorkflowCustomization::GetThumbnailBrush

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.h, строка 129 · prototype

```
const FSlateBrush * UAssetDefinition_PCapDataWorkflowCustomization::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889006)

<a id="sym-889036"></a>

## UAssetDefinition_PCapDataWorkflowCustomization::GetAssetClass

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetDefinition.h, строка 130 · function

```
TSoftClassPtr<UObject> UAssetDefinition_PCapDataWorkflowCustomization::GetAssetClass() const
```

Возвращает результат UPCapWorkflowCustomization::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает UPCapWorkflowCustomization::StaticClass()
```

<a id="sym-889037"></a>

## UPCapDataTableFactory::UPCapDataTableFactory

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.cpp, строка 39 · function

```
UPCapDataTableFactory::UPCapDataTableFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 39–46

```
40 Инициализирует — : Super(ObjectInitializer)
42 Записывает в SupportedClass значение UPCapDataTable::StaticClass()
43 Записывает в bCreateNew значение true
44 Записывает в bEditAfterNew значение true
45 Записывает в Struct значение FPCapRecordBase::StaticStruct()
```

<a id="sym-889038"></a>

## UPCapDataTableFactory::ConfigureProperties

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.cpp, строка 48 · function

```
bool UPCapDataTableFactory::ConfigureProperties()
```

AST · строки 48–210

```
50 Операция — class FDataTableStructFilter : public IStructViewerFilter { public: virtual bool IsStructAllowed(const FStructViewerInitializationOptions& InInitOptions, const UScriptStruct* InStruct, TSharedRef<FStructViewerFilterFuncs> InFilterFuncs) override { return (InStruct->IsChildOf(FPCapRecordBase::StaticStruct()) && (InStruct !=FPCapRecordBase::StaticStruct())); } virtual bool IsUnloadedStructAllowed(const FStructViewerInitializationOptions& InInitOptions, const FSoftObjectPath& InStructPath, TSharedRef<FStructViewerFilterFuncs> InFilterFuncs) override { // Unloaded structs are always User Defined Structs, and User Defined Structs are always allowed // They will be re-validated by IsStructAllowed once loaded during the pick return false; } }
66 Операция — class FDataTableFactoryUI : public TSharedFromThis<FDataTableFactoryUI> { public: FReply OnCreate() { check(ResultStruct); if (PickerWindow.IsValid()) { PickerWindow->RequestDestroyWindow(); } return FReply::Handled(); } FReply OnCancel() { ResultStruct = nullptr; if (PickerWindow.IsValid()) { PickerWindow->RequestDestroyWindow(); } return FReply::Handled(); } bool IsStructSelected() const { return ResultStruct != nullptr; } void OnPickedStruct(const UScriptStruct* ChosenStruct) { ResultStruct = ChosenStruct; StructPickerAnchor->SetIsOpen(false); } FText OnGetComboTextValue() const { return ResultStruct ? FText::AsCultureInvariant(ResultStruct->GetName()) : LOCTEXT("None", "None"); } TSharedRef<SWidget> GenerateStructPicker() { FStructViewerModule& StructViewerModule = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer"); // Fill in options FStructViewerInitializationOptions Options; Options.Mode = EStructViewerMode::StructPicker; Options.StructFilter = MakeShared<FDataTableStructFilter>(); return SNew(SBox) .WidthOverride(330.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0f) .MaxHeight(500) [ SNew(SBorder) .Padding(4) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ StructViewerModule.CreateStructViewer(Options, FOnStructPicked::CreateSP(this, &FDataTableFactoryUI::OnPickedStruct)) ] ] ]; } const UScriptStruct* OpenStructSelector() { FStructViewerModule& StructViewerModule = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer"); ResultStruct = nullptr; // Fill in options FStructViewerInitializationOptions Options; Options.Mode = EStructViewerMode::StructPicker; Options.StructFilter = MakeShared<FDataTableStructFilter>(); PickerWindow = SNew(SWindow) .Title(LOCTEXT("PCapDataTableFactoryOptions", "Pick Performance Capture Table Row Structure")) .ClientSize(FVector2D(350, 100)) .SupportsMinimize(false) .SupportsMaximize(false) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(10) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(StructPickerAnchor, SComboButton) .ContentPadding(FMargin(2,2,2,1)) .MenuPlacement(MenuPlacement_BelowAnchor) .ButtonContent() [ SNew(STextBlock) .Text(this, &FDataTableFactoryUI::OnGetComboTextValue) ] .OnGetMenuContent(this, &FDataTableFactoryUI::GenerateStructPicker) ] +SVerticalBox::Slot() .HAlign(HAlign_Right) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("OK", "OK")) .IsEnabled(this, &FDataTableFactoryUI::IsStructSelected) .OnClicked(this, &FDataTableFactoryUI::OnCreate) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &FDataTableFactoryUI::OnCancel) ] ] ] ]; GEditor->EditorAddModalWindow(PickerWindow.ToSharedRef()); PickerWindow.Reset(); return ResultStruct; } private: TSharedPtr<SWindow> PickerWindow; TSharedPtr<SComboButton> StructPickerAnchor; const UScriptStruct* ResultStruct = nullptr; }
206 Объявляет — TSharedRef<FDataTableFactoryUI> StructSelector = MakeShared<FDataTableFactoryUI>();
207 Записывает в Struct значение StructSelector->OpenStructSelector()
209 Возвращает Struct != nullptr
```

<a id="sym-889039"></a>

## UPCapDataTableFactory::ConfigureProperties::FDataTableStructFilter::IsStructAllowed

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.cpp, строка 53 · function

```
bool UPCapDataTableFactory::ConfigureProperties::FDataTableStructFilter::IsStructAllowed(const FStructViewerInitializationOptions & InInitOptions,const UScriptStruct * InStruct,TSharedRef<FStructViewerFilterFuncs> InFilterFuncs)
```

AST · строки 53–56

```
55 Возвращает (InStruct->IsChildOf(FPCapRecordBase::StaticStruct()) && (InStruct !=FPCapRecordBase::StaticStruct()))
```

<a id="sym-889040"></a>

## UPCapDataTableFactory::ConfigureProperties::FDataTableStructFilter::IsUnloadedStructAllowed

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.cpp, строка 58 · function

```
bool UPCapDataTableFactory::ConfigureProperties::FDataTableStructFilter::IsUnloadedStructAllowed(const FStructViewerInitializationOptions & InInitOptions,const FSoftObjectPath & InStructPath,TSharedRef<FStructViewerFilterFuncs> InFilterFuncs)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–63

```
62 Возвращает false
```

<a id="sym-889041"></a>

## UPCapDataTableFactory::ConfigureProperties::FDataTableFactoryUI::OnCreate

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.cpp, строка 69 · function

```
FReply UPCapDataTableFactory::ConfigureProperties::FDataTableFactoryUI::OnCreate()
```

AST · строки 69–77

```
71 Вызывает check(ResultStruct)
72 Если (PickerWindow.IsValid())
74   Вызывает PickerWindow->RequestDestroyWindow()
76 Возвращает FReply::Handled()
```

<a id="sym-889042"></a>

## UPCapDataTableFactory::ConfigureProperties::FDataTableFactoryUI::OnCancel

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.cpp, строка 79 · function

```
FReply UPCapDataTableFactory::ConfigureProperties::FDataTableFactoryUI::OnCancel()
```

AST · строки 79–87

```
81 Записывает в ResultStruct значение nullptr
82 Если (PickerWindow.IsValid())
84   Вызывает PickerWindow->RequestDestroyWindow()
86 Возвращает FReply::Handled()
```

<a id="sym-889043"></a>

## UPCapDataTableFactory::ConfigureProperties::FDataTableFactoryUI::IsStructSelected

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.cpp, строка 89 · function

```
bool UPCapDataTableFactory::ConfigureProperties::FDataTableFactoryUI::IsStructSelected() const
```

Результат определяет оператор != для левого операнда ResultStruct и правого операнда nullptr.

AST · строки 89–92

```
91 Возвращает ResultStruct != nullptr
```

<a id="sym-889044"></a>

## UPCapDataTableFactory::ConfigureProperties::FDataTableFactoryUI::OnPickedStruct

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.cpp, строка 94 · function

```
void UPCapDataTableFactory::ConfigureProperties::FDataTableFactoryUI::OnPickedStruct(const UScriptStruct * ChosenStruct)
```

AST · строки 94–98

```
96 Записывает в ResultStruct значение ChosenStruct
97 Вызывает StructPickerAnchor->SetIsOpen(false)
```

<a id="sym-889045"></a>

## UPCapDataTableFactory::ConfigureProperties::FDataTableFactoryUI::OnGetComboTextValue

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.cpp, строка 100 · function

```
FText UPCapDataTableFactory::ConfigureProperties::FDataTableFactoryUI::OnGetComboTextValue() const
```

AST · строки 100–105

```
102 Возвращает ResultStruct ? FText::AsCultureInvariant(ResultStruct->GetName()) : LOCTEXT("None", "None")
```

<a id="sym-889046"></a>

## UPCapDataTableFactory::ConfigureProperties::FDataTableFactoryUI::GenerateStructPicker

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.cpp, строка 107 · function

```
TSharedRef<SWidget> UPCapDataTableFactory::ConfigureProperties::FDataTableFactoryUI::GenerateStructPicker()
```

AST · строки 107–134

```
109 Объявляет — FStructViewerModule& StructViewerModule = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer");
112 Объявляет — FStructViewerInitializationOptions Options;
113 Записывает в Options.Mode значение EStructViewerMode::StructPicker
114 Записывает в Options.StructFilter значение MakeShared<FDataTableStructFilter>()
116 Возвращает SNew(SBox) .WidthOverride(330.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0f) .MaxHeight(500) [ SNew(SBorder) .Padding(4) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ StructViewerModule.CreateStructViewer(Options, FOnStructPicked::CreateSP(this, &FDataTableFactoryUI::OnPickedStruct)) ] ] ]
```

<a id="sym-889047"></a>

## UPCapDataTableFactory::ConfigureProperties::FDataTableFactoryUI::OpenStructSelector

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.cpp, строка 136 · function

```
const UScriptStruct * UPCapDataTableFactory::ConfigureProperties::FDataTableFactoryUI::OpenStructSelector()
```

AST · строки 136–198

```
138 Объявляет — FStructViewerModule& StructViewerModule = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer");
139 Записывает в ResultStruct значение nullptr
142 Объявляет — FStructViewerInitializationOptions Options;
143 Записывает в Options.Mode значение EStructViewerMode::StructPicker
144 Записывает в Options.StructFilter значение MakeShared<FDataTableStructFilter>()
146 Записывает в PickerWindow значение SNew(SWindow) .Title(LOCTEXT("PCapDataTableFactoryOptions", "Pick Performance Capture Table Row Structure")) .ClientSize(FVector2D(350, 100)) .SupportsMinimize(false) .SupportsMaximize(false) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(10) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(StructPickerAnchor, SComboButton) .ContentPadding(FMargin(2,2,2,1)) .MenuPlacement(MenuPlacement_BelowAnchor) .ButtonContent() [ SNew(STextBlock) .Text(this, &FDataTableFactoryUI::OnGetComboTextValue) ] .OnGetMenuContent(this, &FDataTableFactoryUI::GenerateStructPicker) ] +SVerticalBox::Slot() .HAlign(HAlign_Right) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("OK", "OK")) .IsEnabled(this, &FDataTableFactoryUI::IsStructSelected) .OnClicked(this, &FDataTableFactoryUI::OnCreate) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("Cancel", "Cancel")) .OnClicked(this, &FDataTableFactoryUI::OnCancel) ] ] ] ]
194 Вызывает GEditor->EditorAddModalWindow(PickerWindow.ToSharedRef())
195 Вызывает PickerWindow.Reset()
197 Возвращает ResultStruct
```

<a id="sym-889048"></a>

## UPCapDataTableFactory::GetDisplayName

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.cpp, строка 212 · function

```
FText UPCapDataTableFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "PCapDataTable_DisplayName", "PCap Data Table". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает LOCTEXT("PCapDataTable_DisplayName", "PCap Data Table")
```

<a id="sym-889049"></a>

## UPCapDataTableFactory::GetToolTip

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.cpp, строка 217 · function

```
FText UPCapDataTableFactory::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "PerformanceCaptureDatatable_Tooltip", "Create a datatable for Performance Capture data management". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает LOCTEXT("PerformanceCaptureDatatable_Tooltip", "Create a datatable for Performance Capture data management")
```

<a id="sym-889050"></a>

## UPCapDataTableFactory::ShouldShowInNewMenu

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.cpp, строка 222 · function

```
bool UPCapDataTableFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 222–225

```
224 Возвращает true
```

<a id="sym-889051"></a>

## UPCapDataTableFactory::GetMenuCategories

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.cpp, строка 227 · function

```
uint32 UPCapDataTableFactory::GetMenuCategories() const
```

AST · строки 227–231

```
229 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
230 Возвращает AssetTools.FindAdvancedAssetCategory("VirtualProduction")
```

<a id="sym-889052"></a>

## UPCapDataTableFactory::GetNewAssetThumbnailOverride

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.cpp, строка 233 · function

```
FName UPCapDataTableFactory::GetNewAssetThumbnailOverride() const
```

AST · строки 233–236

```
235 Возвращает "ClassThumbnail.PCapDataTable"
```

<a id="sym-889053"></a>

## UPCapDataTableFactory::MakeNewDataTable

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.cpp, строка 238 · function

```
UDataTable * UPCapDataTableFactory::MakeNewDataTable(UObject * InParent,FName Name,EObjectFlags Flags)
```

AST · строки 238–253

```
240 Объявляет — UPCapDataTable* NewTable = NewObject<UPCapDataTable>(InParent, Name, Flags);
242 Если (NewTable && FEngineAnalytics::IsAvailable())
244   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
245   Вызывает Attributes.Reserve(3)
246   Вызывает Attributes.Emplace(TEXT("Action"), TEXT("AssetCreated"))
247   Вызывает Attributes.Emplace(TEXT("AssetClass"), UPCapDataTable::StaticClass()->GetName())
248   Вызывает Attributes.Emplace(TEXT("RowStruct"), Struct ? Struct->GetName() : TEXT("None"))
249   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.PerformanceCapture"), Attributes)
252 Возвращает NewTable
```

<a id="sym-889054"></a>

## FPCapClassParentFilter::FPCapClassParentFilter

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.cpp, строка 264 · function

```
FPCapClassParentFilter::FPCapClassParentFilter()
```

AST · строки 264–265

```
265 Инициализирует — : DisallowedClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists | CLASS_HideDropDown)
265 Пустое тело функции.
```

<a id="sym-889055"></a>

## FPCapClassParentFilter::IsClassAllowed

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.cpp, строка 273 · function

```
bool FPCapClassParentFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 273–277

```
275 Возвращает !InClass->HasAnyClassFlags(DisallowedClassFlags) && InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InClass) != EFilterReturn::Failed
```

<a id="sym-889056"></a>

## FPCapClassParentFilter::IsUnloadedClassAllowed

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.cpp, строка 279 · function

```
bool FPCapClassParentFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 279–283

```
281 Возвращает !InUnloadedClassData->HasAnyClassFlags(DisallowedClassFlags) && InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InUnloadedClassData) != EFilterReturn::Failed
```

<a id="sym-889057"></a>

## UPCap_DataAssetFactory::UPCap_DataAssetFactory

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.cpp, строка 292 · function

```
UPCap_DataAssetFactory::UPCap_DataAssetFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 292–298

```
293 Инициализирует — : Super(ObjectInitializer)
295 Записывает в bCreateNew значение true
296 Записывает в bEditAfterNew значение true
297 Записывает в SupportedClass значение UPCapDataAsset::StaticClass()
```

<a id="sym-889058"></a>

## UPCap_DataAssetFactory::ConfigureProperties

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.cpp, строка 300 · function

```
bool UPCap_DataAssetFactory::ConfigureProperties()
```

AST · строки 300–326

```
303 Записывает в DataAssetClass значение nullptr
306 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
309 Объявляет — FClassViewerInitializationOptions Options;
310 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
312 Объявляет — TSharedPtr<FPCapClassParentFilter> Filter = MakeShareable(new FPCapClassParentFilter);
313 Вызывает Filter->AllowedChildrenOfClasses.Add(UPCapDataAsset::StaticClass())
315 Вызывает Options.ClassFilters.Add(Filter.ToSharedRef())
317 Объявляет — const FText TitleText = LOCTEXT("CreatePCapDataAsset", "Pick Class For Performance Capture Data Asset");
318 Объявляет — UClass* ChosenClass = nullptr;
319 Объявляет — const bool bPressedOk = SClassPickerDialog::PickClass(TitleText, Options, ChosenClass, UPCapDataAsset::StaticClass());
321 Если (bPressedOk)
323   Записывает в DataAssetClass значение ChosenClass
325 Возвращает bPressedOk
```

<a id="sym-889059"></a>

## UPCap_DataAssetFactory::FactoryCreateNew

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.cpp, строка 328 · function

```
UObject * UPCap_DataAssetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 328–349

```
330 Объявляет — UPCapDataAsset* NewDataAsset = nullptr;
332 Если (DataAssetClass != nullptr)
334   Записывает в NewDataAsset значение NewObject<UPCapDataAsset>(InParent, DataAssetClass, Name, Flags | RF_Transactional, Context)
336 Вызывает check(NewDataAsset)
338 Если (NewDataAsset && FEngineAnalytics::IsAvailable())
340   Объявляет — const UClass* CreatedClass = DataAssetClass ? DataAssetClass.Get() : NewDataAsset->GetClass();
341   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
342   Вызывает Attributes.Reserve(2)
343   Вызывает Attributes.Emplace(TEXT("Action"), TEXT("AssetCreated"))
344   Вызывает Attributes.Emplace(TEXT("AssetClass"), CreatedClass->GetName())
345   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.PerformanceCapture"), Attributes)
348 Возвращает NewDataAsset
```

<a id="sym-889060"></a>

## UPCap_DataAssetFactory::GetMenuCategories

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.cpp, строка 351 · function

```
uint32 UPCap_DataAssetFactory::GetMenuCategories() const
```

AST · строки 351–355

```
353 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
354 Возвращает AssetTools.FindAdvancedAssetCategory("VirtualProduction")
```

<a id="sym-889061"></a>

## UPCapDataTableFactory::UPCapDataTableFactory

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.h, строка 23 · prototype

```
UPCapDataTableFactory::UPCapDataTableFactory(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0890.md#sym-889037)

<a id="sym-889062"></a>

## UPCapDataTableFactory::ConfigureProperties

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.h, строка 26 · prototype

```
bool UPCapDataTableFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0890.md#sym-889038)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-889063"></a>

## UPCapDataTableFactory::GetDisplayName

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.h, строка 27 · prototype

```
FText UPCapDataTableFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0890.md#sym-889048)

<a id="sym-889064"></a>

## UPCapDataTableFactory::GetToolTip

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.h, строка 28 · prototype

```
FText UPCapDataTableFactory::GetToolTip() const
```

[Разбор связанной реализации](symbols-0890.md#sym-889049)

<a id="sym-889065"></a>

## UPCapDataTableFactory::ShouldShowInNewMenu

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.h, строка 29 · prototype

```
bool UPCapDataTableFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0890.md#sym-889050)

<a id="sym-889066"></a>

## UPCapDataTableFactory::GetMenuCategories

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.h, строка 30 · prototype

```
uint32 UPCapDataTableFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0890.md#sym-889051)

<a id="sym-889067"></a>

## UPCapDataTableFactory::GetNewAssetThumbnailOverride

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.h, строка 31 · prototype

```
FName UPCapDataTableFactory::GetNewAssetThumbnailOverride() const
```

[Разбор связанной реализации](symbols-0890.md#sym-889052)

<a id="sym-889068"></a>

## UPCapDataTableFactory::MakeNewDataTable

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.h, строка 36 · prototype

```
UDataTable * UPCapDataTableFactory::MakeNewDataTable(UObject * InParent,FName Name,EObjectFlags Flags)
```

[Разбор связанной реализации](symbols-0890.md#sym-889053)

<a id="sym-889069"></a>

## UPCap_DataAssetFactory::UPCap_DataAssetFactory

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.h, строка 46 · prototype

```
UPCap_DataAssetFactory::UPCap_DataAssetFactory(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0890.md#sym-889057)

<a id="sym-889070"></a>

## UPCap_DataAssetFactory::ConfigureProperties

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.h, строка 52 · prototype

```
bool UPCap_DataAssetFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0890.md#sym-889058)

Комментарий исходника

```
UFactory interface
```

<a id="sym-889071"></a>

## UPCap_DataAssetFactory::FactoryCreateNew

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.h, строка 53 · prototype

```
UObject * UPCap_DataAssetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0890.md#sym-889059)

<a id="sym-889072"></a>

## UPCap_DataAssetFactory::GetMenuCategories

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapAssetFactory.h, строка 54 · prototype

```
uint32 UPCap_DataAssetFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0890.md#sym-889060)

<a id="sym-889073"></a>

## UPerformanceCaptureBPFunctionLibrary::SanitizeFileString

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapBPFunctionLibrary.cpp, строка 9 · function

```
FString UPerformanceCaptureBPFunctionLibrary::SanitizeFileString(FString InString)
```

AST · строки 9–30

```
11 Объявляет — FString BannedChars = "[]<>{}!\"$£%^&*()+=;:,.?\\/|'@#~ ";
12 Объявляет — FString CleanString = InString;
15 Объявляет — TArray<FString> IgnoredChars;
17 Цикл — for(auto CharIt(BannedChars.CreateConstIterator()); CharIt; ++CharIt)
19   Объявляет — TCHAR Char = *CharIt;
20   Вызывает IgnoredChars.Add(FString(1, &Char))
23 Вызывает IgnoredChars.RemoveAt(IgnoredChars.Num()-1, 1)
25 Перебор — for(FString IgnoredChar : IgnoredChars)
27   Записывает в CleanString значение CleanString.Replace(*IgnoredChar, TEXT(""), ESearchCase::IgnoreCase)
29 Возвращает CleanString
```

<a id="sym-889074"></a>

## UPerformanceCaptureBPFunctionLibrary::SanitizePathString

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapBPFunctionLibrary.cpp, строка 32 · function

```
FString UPerformanceCaptureBPFunctionLibrary::SanitizePathString(FString InString)
```

AST · строки 32–57

```
37 Объявляет — FString BannedChars = "[]<>{}!\"$£%^&*()+=;:,.?|'@#~ ";
38 Объявляет — FString CleanString = InString;
41 Объявляет — TArray<FString> IgnoredChars;
43 Цикл — for(auto CharIt(BannedChars.CreateConstIterator()); CharIt; ++CharIt)
45   Объявляет — TCHAR Char = *CharIt;
46   Вызывает IgnoredChars.Add(FString(1, &Char))
49 Вызывает IgnoredChars.RemoveAt(IgnoredChars.Num()-1, 1)
51 Перебор — for(FString IgnoredChar : IgnoredChars)
53   Записывает в CleanString значение CleanString.Replace(*IgnoredChar, TEXT(""), ESearchCase::IgnoreCase)
55 Возвращает CleanString
```

<a id="sym-889075"></a>

## UPerformanceCaptureBPFunctionLibrary::GetAllActorsWithComponent

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapBPFunctionLibrary.cpp, строка 59 · function

```
void UPerformanceCaptureBPFunctionLibrary::GetAllActorsWithComponent(const UObject * WorldContextObject,TSubclassOf<UActorComponent> Component,TArray<AActor * > & OutActors)
```

AST · строки 59–80

```
61 Вызывает QUICK_SCOPE_CYCLE_COUNTER(ITWBPFactory_GetAllActorsWithComponent)
62 Вызывает OutActors.Reset()
64 Если (!Component)
66   Завершает вызов без значения
69 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
71   Цикл — for (FActorIterator It(World); It; ++It)
73     Объявляет — AActor* Actor = *It;
74     Если (Actor->GetComponentByClass(Component) != nullptr)
76       Вызывает OutActors.Add(Actor)
```

<a id="sym-889076"></a>

## UPerformanceCaptureBPFunctionLibrary::SanitizeFileString

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapBPFunctionLibrary.h, строка 26 · prototype

```
FString UPerformanceCaptureBPFunctionLibrary::SanitizeFileString(FString InString)
```

[Разбор связанной реализации](symbols-0890.md#sym-889073)

Комментарий исходника

```
Returns a string stripped of the following characters []<>{}1!"$£%^&*()+=;:,.?/\|'@#~
@param	InString String you wish to clean
@return	Cleaned string
```

<a id="sym-889077"></a>

## UPerformanceCaptureBPFunctionLibrary::SanitizePathString

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapBPFunctionLibrary.h, строка 34 · prototype

```
FString UPerformanceCaptureBPFunctionLibrary::SanitizePathString(FString InString)
```

[Разбор связанной реализации](symbols-0890.md#sym-889074)

Комментарий исходника

```
Returns a string stripped of the following characters []<>{}1!"$£%^&*()+=;:,.?\|'@#~ Note filepath delimiters are not excluded
@param	InString String you wish to clean
@return	Cleaned string
```

<a id="sym-889078"></a>

## UPerformanceCaptureBPFunctionLibrary::GetAllActorsWithComponent

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapBPFunctionLibrary.h, строка 43 · prototype

```
void UPerformanceCaptureBPFunctionLibrary::GetAllActorsWithComponent(const UObject * WorldContextObject,TSubclassOf<UActorComponent> Component,TArray<AActor * > & OutActors)
```

[Разбор связанной реализации](symbols-0890.md#sym-889075)

Комментарий исходника

```
Find all Actors in the world containing at least one instance of the given component class. 
This is a very slow operation, as it will search over every actor in the world.
@param	Component	Class of component to find. Must be specified or result array will be empty.
@param	OutActors	Output array of Actors of the specified class.
```

<a id="sym-889079"></a>

## UPCapDataTable::UPCapDataTable

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDataTable.cpp, строка 10 · function

```
UPCapDataTable::UPCapDataTable()
```

AST · строки 10–16

```
12 Записывает в RowStruct значение FPCapRecordBase::StaticStruct()
13 Записывает в bStripFromClientBuilds значение true
15 Вызывает OnDataTableChanged().AddUObject(this, &UPCapDataTable::DataTableModified)
```

<a id="sym-889080"></a>

## UPCapDataTable::~UPCapDataTable

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDataTable.cpp, строка 18 · function

```
UPCapDataTable::~UPCapDataTable()
```

AST · строки 18–21

```
19 Пустое тело функции.
```

<a id="sym-889081"></a>

## UPCapDataTable::DataTableModified

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDataTable.cpp, строка 23 · function

```
void UPCapDataTable::DataTableModified() const
```

Передаёт управление OnDatatableModified.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает OnDatatableModified.Broadcast()
```

<a id="sym-889082"></a>

## UPCapDataTable::RemoveTableRow

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDataTable.cpp, строка 28 · function

```
bool UPCapDataTable::RemoveTableRow(FName RowName)
```

Возвращает результат FDataTableEditorUtils::RemoveRow с аргументами this, RowName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает FDataTableEditorUtils::RemoveRow(this, RowName)
```

<a id="sym-889083"></a>

## UPCapDataTable::DuplicateTableRow

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDataTable.cpp, строка 33 · function

```
bool UPCapDataTable::DuplicateTableRow(FName SourceRow,FName NewRow)
```

AST · строки 33–40

```
35 Если (FDataTableEditorUtils::DuplicateRow(this, SourceRow, NewRow) !=NULL)
37   Возвращает true
39 Возвращает false
```

<a id="sym-889084"></a>

## UPCapDataTable::AddTableRow

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDataTable.cpp, строка 42 · function

```
bool UPCapDataTable::AddTableRow(FName NewRow)
```

AST · строки 42–49

```
44 Если (FDataTableEditorUtils::AddRow(this, NewRow) == nullptr)
46   Возвращает false
48 Возвращает true
```

<a id="sym-889085"></a>

## UPCapDataTable::InsertTableRow

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDataTable.cpp, строка 51 · function

```
bool UPCapDataTable::InsertTableRow(FName SelectedRow,FName NewRow,bool bAbove)
```

AST · строки 51–64

```
53 Объявляет — ERowInsertionPosition Position = ERowInsertionPosition::Above;
54 Если (!bAbove)
56   Записывает в Position значение ERowInsertionPosition::Below
59 Если (FDataTableEditorUtils::AddRowAboveOrBelowSelection(this, SelectedRow, NewRow, Position)!=NULL)
61   Возвращает true
63 Возвращает false
```

<a id="sym-889086"></a>

## UPCapDataTable::UpdateTableRow

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDataTable.cpp, строка 66 · function

```
bool UPCapDataTable::UpdateTableRow(const FName & RowName,const FTableRowBase & RowData)
```

AST · строки 66–70

```
68 Вызывает check(0)
69 Возвращает false
```

<a id="sym-889087"></a>

## DEFINE_FUNCTION

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDataTable.cpp, строка 72 · function

```
DEFINE_FUNCTION(UPCapDataTable::execUpdateTableRow)
```

AST · строки 72–138

```
74 Вызывает P_GET_PROPERTY(FNameProperty, RowName)
76 Записывает в Stack.MostRecentPropertyAddress значение nullptr
77 Записывает в Stack.MostRecentPropertyContainer значение nullptr
78 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
79 Объявляет — const uint8* const RowData = Stack.MostRecentPropertyAddress;
80 Объявляет — const FStructProperty* const StructProp = CastField<FStructProperty>(Stack.MostRecentProperty);
82 Операция — P_FINISH
84 Объявляет — bool bSuccess = false;
86 Если (RowName.IsNone())
88   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, NSLOCTEXT("PCapDataTable", "UpdateTableRow_InvalidRowName", "UpdateTableRow: RowName must not be None."));
92   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
94 Иначе
94   Если (!StructProp || !RowData)
96     Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, NSLOCTEXT("PCapDataTable", "UpdateTableRow_MissingData", "UpdateTableRow: RowData could not be resolved."));
100     Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
102   Иначе
104     Объявляет — const UScriptStruct* const RowType = StructProp->Struct;
105     Объявляет — const UScriptStruct* const TableType = P_THIS->GetRowStruct();
107     Если (RowType != TableType)
109       Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, NSLOCTEXT("PCapDataTable", "UpdateTableRow_WrongStruct", "UpdateTableRow: RowData struct type does not match the DataTable's row struct."));
113       Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
115     Иначе
117       Операция — P_NATIVE_BEGIN
118       Вызывает P_THIS->Modify()
120       Если (uint8* ExistingRow = P_THIS->FindRowUnchecked(RowName))
122         Вызывает P_THIS->RowStruct->CopyScriptStruct(ExistingRow, RowData)
123         Вызывает P_THIS->HandleDataTableChanged(RowName)
124         Записывает в bSuccess значение true
125         Вызывает UE_LOG(LogPCap, Display, TEXT("Update table row %s in table %s"), *RowName.ToString(), *RowType->GetFName().ToString())
127       Иначе
129         Вызывает P_THIS->AddRow(RowName, RowData, RowType)
130         Записывает в bSuccess значение true
131         Вызывает UE_LOG(LogPCap, Display, TEXT("Added table row %s in table %s"), *RowName.ToString(), *RowType->GetFName().ToString())
133       Операция — P_NATIVE_END
137 Записывает в *(bool*)RESULT_PARAM значение bSuccess
```

<a id="sym-889088"></a>

## UPCapDataTable::UPCapDataTable

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDataTable.h, строка 18 · prototype

```
UPCapDataTable::UPCapDataTable()
```

[Разбор связанной реализации](symbols-0890.md#sym-889079)

<a id="sym-889089"></a>

## UPCapDataTable::DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDataTable.h, строка 21 · prototype

```
UPCapDataTable::DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnDatatableModified)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDatatableModified). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-889090"></a>

## UPCapDataTable::DataTableModified

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDataTable.h, строка 26 · prototype

```
void UPCapDataTable::DataTableModified() const
```

[Разбор связанной реализации](symbols-0890.md#sym-889081)

Комментарий исходника

```
Emit a callback each time the datatable is modified
```

<a id="sym-889091"></a>

## UPCapDataTable::RemoveTableRow

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDataTable.h, строка 34 · prototype

```
bool UPCapDataTable::RemoveTableRow(FName RowName)
```

[Разбор связанной реализации](symbols-0890.md#sym-889082)

Комментарий исходника

```
Remove a given row from the datatable.
@param RowName The row name to remove.
@return bool Whether operation was successful.
```

<a id="sym-889092"></a>

## UPCapDataTable::DuplicateTableRow

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDataTable.h, строка 43 · prototype

```
bool UPCapDataTable::DuplicateTableRow(FName SourceRow,FName NewRow)
```

[Разбор связанной реализации](symbols-0890.md#sym-889083)

Комментарий исходника

```
Duplicate a given new row to the datatable.
@param SourceRow The row to duplicate.
@param NewRow The unique name for the new row.
@return bool Whether duplication was successful.
```

<a id="sym-889093"></a>

## UPCapDataTable::AddTableRow

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDataTable.h, строка 51 · prototype

```
bool UPCapDataTable::AddTableRow(FName NewRow)
```

[Разбор связанной реализации](symbols-0890.md#sym-889084)

Комментарий исходника

```
Add a given new row to the datatable.
@param NewRow The unique name for the new row.
@return bool Whether operation was successful.
```

<a id="sym-889094"></a>

## UPCapDataTable::InsertTableRow

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDataTable.h, строка 61 · prototype

```
bool UPCapDataTable::InsertTableRow(FName SelectedRow,FName NewRow,bool bAbove)
```

[Разбор связанной реализации](symbols-0890.md#sym-889085)

Комментарий исходника

```
Insert a given new row in to the datatable, above or below the selected row.
@param SelectedRow The row to insert at.
@param NewRow The unique name for the new row.
@param bAbove Insert Above or Below the SelectedRow.
@return bool Whether inserting new row was successful.
```

<a id="sym-889095"></a>

## UPCapDataTable::UpdateTableRow

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDataTable.h, строка 73 · prototype

```
bool UPCapDataTable::UpdateTableRow(const FName & RowName,const FTableRowBase & RowData)
```

[Разбор связанной реализации](symbols-0890.md#sym-889086)

<a id="sym-889096"></a>

## UPCapDataTable::DECLARE_FUNCTION

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDataTable.h, строка 74 · prototype

```
UPCapDataTable::DECLARE_FUNCTION(execUpdateTableRow)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-889097"></a>

## FPCapRecordBase::FPCapRecordBase

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.cpp, строка 13 · function

```
FPCapRecordBase::FPCapRecordBase()
```

AST · строки 13–16

```
14 Инициализирует — : UID(FGuid::NewGuid())
15 Пустое тело функции.
```

<a id="sym-889098"></a>

## FPCapRecordBase::~FPCapRecordBase

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.cpp, строка 18 · function

```
FPCapRecordBase::~FPCapRecordBase()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-889099"></a>

## FPCapRecordBase::OnDataTableChanged

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.cpp, строка 22 · function

```
void FPCapRecordBase::OnDataTableChanged(const UDataTable * InDataTable,const FName InRowName)
```

Передаёт управление FTableRowBase::OnDataTableChanged с аргументами InDataTable, InRowName. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает FTableRowBase::OnDataTableChanged(InDataTable, InRowName)
```

<a id="sym-889100"></a>

## FPCapRecordBase::OnPostDataImport

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.cpp, строка 27 · function

```
void FPCapRecordBase::OnPostDataImport(const UDataTable * InDataTable,const FName InRowName,TArray<FString> & OutCollectedImportProblems)
```

Передаёт управление FTableRowBase::OnPostDataImport с аргументами InDataTable, InRowName, OutCollectedImportProblems. Сам вызов записан как отдельная инструкция.

AST · строки 27–31

```
30 Вызывает FTableRowBase::OnPostDataImport(InDataTable, InRowName, OutCollectedImportProblems)
```

<a id="sym-889101"></a>

## UPCapDataAsset::UPCapDataAsset

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.cpp, строка 33 · function

```
UPCapDataAsset::UPCapDataAsset()
```

Передаёт управление CreateGuid без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает CreateGuid()
```

<a id="sym-889102"></a>

## UPCapDataAsset::CreateGuid

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.cpp, строка 38 · function

```
void UPCapDataAsset::CreateGuid()
```

AST · строки 38–44

```
40 Если (!AssetUID.IsValid())
42   Записывает в AssetUID значение FGuid::NewGuid()
```

<a id="sym-889103"></a>

## UPCapDataAsset::PostDuplicate

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.cpp, строка 46 · function

```
void UPCapDataAsset::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 46–51

```
48 Вызывает Super::PostDuplicate(DuplicateMode)
50 Записывает в AssetUID значение FGuid::NewGuid()
```

<a id="sym-889104"></a>

## UPCapPerformerDataAsset::UPCapPerformerDataAsset

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.cpp, строка 54 · function

```
UPCapPerformerDataAsset::UPCapPerformerDataAsset()
```

AST · строки 54–60

```
55 Инициализирует — : UPCapDataAsset() , PerformerActorClass(ACapturePerformer::StaticClass()) , PerformerColor(1.0f, 1.0f, 1.0f, 1.0f)
59 Пустое тело функции.
```

<a id="sym-889105"></a>

## UPCapCharacterDataAsset::UPCapCharacterDataAsset

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.cpp, строка 63 · function

```
UPCapCharacterDataAsset::UPCapCharacterDataAsset()
```

AST · строки 63–67

```
64 Инициализирует — : UPCapDataAsset() , CaptureCharacterClass(ACaptureCharacter::StaticClass())
66 Пустое тело функции.
```

<a id="sym-889106"></a>

## UPCapCharacterDataAsset::GetAllowedCaptureCharacterActorClasses

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.cpp, строка 69 · function

```
TArray<UClass * > UPCapCharacterDataAsset::GetAllowedCaptureCharacterActorClasses()
```

AST · строки 69–80

```
71 Объявляет — UPerformanceCaptureSettings* Settings = UPerformanceCaptureSettings::GetPerformanceCaptureSettings();
72 Объявляет — TArray<UClass*> AllowedClasses;
73 Вызывает AllowedClasses.Reserve(Settings->AllowedCaptureCharacterActorClasses.Num())
75 Вызывает Algo::TransformIf(Settings->AllowedCaptureCharacterActorClasses, AllowedClasses, [](const TSoftClassPtr<ASkeletalMeshActor>& InSoftClass) { return !InSoftClass.IsNull(); }, [](const TSoftClassPtr<ASkeletalMeshActor>& InSoftClass) -> UClass* { return InSoftClass.LoadSynchronous(); } )
79 Возвращает AllowedClasses
```

<a id="sym-889107"></a>

## UPCapCharacterDataAsset::GetAllowedCaptureCharacterActorClasses::__anonc4a241470102

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.cpp, строка 76 · function

```
UPCapCharacterDataAsset::GetAllowedCaptureCharacterActorClasses::__anonc4a241470102(const TSoftClassPtr<ASkeletalMeshActor>& InSoftClass)
```

Лямбда AST · строки 76–76

```
76 Захват лямбды — []
76 Возвращает !InSoftClass.IsNull()
```

<a id="sym-889108"></a>

## UPCapCharacterDataAsset::GetAllowedCaptureCharacterActorClasses::__anonc4a241470202

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.cpp, строка 77 · function

```
UClass * UPCapCharacterDataAsset::GetAllowedCaptureCharacterActorClasses::__anonc4a241470202(const TSoftClassPtr<ASkeletalMeshActor>& InSoftClass)
```

Лямбда AST · строки 77–77

```
77 Захват лямбды — []
77 Возвращает InSoftClass.LoadSynchronous()
```

<a id="sym-889109"></a>

## UPCapCharacterDataAsset::GetDisallowedCaptureCharacterActorClasses

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.cpp, строка 82 · function

```
TArray<UClass * > UPCapCharacterDataAsset::GetDisallowedCaptureCharacterActorClasses()
```

AST · строки 82–93

```
84 Объявляет — UPerformanceCaptureSettings* Settings = UPerformanceCaptureSettings::GetPerformanceCaptureSettings();
85 Объявляет — TArray<UClass*> DisallowedClasses;
86 Вызывает DisallowedClasses.Reserve(Settings->DisallowedCaptureCharacterActorClasses.Num())
88 Вызывает Algo::TransformIf(Settings->DisallowedCaptureCharacterActorClasses, DisallowedClasses, [](const TSoftClassPtr<ASkeletalMeshActor>& InSoftClass) { return !InSoftClass.IsNull(); }, [](const TSoftClassPtr<ASkeletalMeshActor>& InSoftClass) -> UClass* { return InSoftClass.LoadSynchronous(); } )
92 Возвращает DisallowedClasses
```

<a id="sym-889110"></a>

## UPCapCharacterDataAsset::GetDisallowedCaptureCharacterActorClasses::__anonc4a241470302

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.cpp, строка 89 · function

```
UPCapCharacterDataAsset::GetDisallowedCaptureCharacterActorClasses::__anonc4a241470302(const TSoftClassPtr<ASkeletalMeshActor>& InSoftClass)
```

Лямбда AST · строки 89–89

```
89 Захват лямбды — []
89 Возвращает !InSoftClass.IsNull()
```

<a id="sym-889111"></a>

## UPCapCharacterDataAsset::GetDisallowedCaptureCharacterActorClasses::__anonc4a241470402

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.cpp, строка 90 · function

```
UClass * UPCapCharacterDataAsset::GetDisallowedCaptureCharacterActorClasses::__anonc4a241470402(const TSoftClassPtr<ASkeletalMeshActor>& InSoftClass)
```

Лямбда AST · строки 90–90

```
90 Захват лямбды — []
90 Возвращает InSoftClass.LoadSynchronous()
```

<a id="sym-889112"></a>

## UPCapPropDataAsset::UPCapPropDataAsset

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.cpp, строка 95 · function

```
UPCapPropDataAsset::UPCapPropDataAsset()
```

AST · строки 95–99

```
96 Инициализирует — : UPCapDataAsset() , PropComponentClass(UPCapPropComponent::StaticClass())
98 Пустое тело функции.
```

<a id="sym-889113"></a>

## UPCapPropDataAsset::PostEditChangeProperty

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.cpp, строка 102 · function

```
void UPCapPropDataAsset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 102–159

```
104 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
106 Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UPCapPropDataAsset, bClearEditConditions))
108   Записывает в bClearEditConditions значение false
109   Записывает в bCanSetStaticMesh значение true
110   Записывает в bCanSetSkeletalMesh значение true
111   Записывает в bCanSetCustomPropClass значение true
113 Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UPCapPropDataAsset, PropStaticMesh))
115   Объявляет — FString PrintMe = PropStaticMesh.ToString();
116   Объявляет — bool ValidThing = PropStaticMesh.IsNull();
117   Вызывает UE_LOGF(LogPCap, Display, "Static Mesh is %ls", ( ValidThing ? TEXT("true") : TEXT("false") ))
119   Если (!PropStaticMesh.IsNull())
121     Записывает в bCanSetSkeletalMesh значение false
122     Записывает в bCanSetCustomPropClass значение false
124   Иначе
124     Если (PropStaticMesh.IsNull())
126       Записывает в bCanSetStaticMesh значение true
127       Записывает в bCanSetSkeletalMesh значение true
128       Записывает в bCanSetCustomPropClass значение true
131 Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UPCapPropDataAsset, PropSkeletalMesh))
133   Если (!PropSkeletalMesh.IsNull())
135     Записывает в bCanSetStaticMesh значение false
136     Записывает в bCanSetCustomPropClass значение false
138   Иначе
138     Если (PropSkeletalMesh.IsNull())
140       Записывает в bCanSetStaticMesh значение true
141       Записывает в bCanSetSkeletalMesh значение true
142       Записывает в bCanSetCustomPropClass значение true
145 Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UPCapPropDataAsset, CustomPropClass))
147   Если (!CustomPropClass.IsNull())
149     Записывает в bCanSetStaticMesh значение false
150     Записывает в bCanSetSkeletalMesh значение false
152   Иначе
152     Если (CustomPropClass.IsNull())
154       Записывает в bCanSetStaticMesh значение true
155       Записывает в bCanSetSkeletalMesh значение true
156       Записывает в bCanSetCustomPropClass значение true
```

<a id="sym-889114"></a>

## UPCapPropDataAsset::PostLoad

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.cpp, строка 161 · function

```
void UPCapPropDataAsset::PostLoad()
```

AST · строки 161–165

```
163 Вызывает Super::PostLoad()
164 Вызывает ValidateEditConditions()
```

<a id="sym-889115"></a>

## UPCapPropDataAsset::ValidateEditConditions

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.cpp, строка 167 · function

```
void UPCapPropDataAsset::ValidateEditConditions()
```

AST · строки 167–184

```
169 Если (!CustomPropClass.IsNull())
171   Записывает в bCanSetStaticMesh значение false
172   Записывает в bCanSetSkeletalMesh значение false
174 Если (!PropStaticMesh.IsNull())
176   Записывает в bCanSetSkeletalMesh значение false
177   Записывает в bCanSetCustomPropClass значение false
179 Если (!PropSkeletalMesh.IsNull())
181   Записывает в bCanSetStaticMesh значение false
182   Записывает в bCanSetCustomPropClass значение false
```

<a id="sym-889116"></a>

## FPCapRecordBase::FPCapRecordBase

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.h, строка 36 · prototype

```
FPCapRecordBase::FPCapRecordBase()
```

[Разбор связанной реализации](symbols-0890.md#sym-889097)

<a id="sym-889117"></a>

## FPCapRecordBase::OnDataTableChanged

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.h, строка 41 · prototype

```
void FPCapRecordBase::OnDataTableChanged(const UDataTable * InDataTable,const FName InRowName)
```

[Разбор связанной реализации](symbols-0890.md#sym-889099)

<a id="sym-889118"></a>

## FPCapRecordBase::OnPostDataImport

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.h, строка 43 · prototype

```
void FPCapRecordBase::OnPostDataImport(const UDataTable * InDataTable,const FName InRowName,TArray<FString> & OutCollectedImportProblems)
```

[Разбор связанной реализации](symbols-0890.md#sym-889100)

<a id="sym-889119"></a>

## UPCapDataAsset::UPCapDataAsset

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.h, строка 309 · prototype

```
UPCapDataAsset::UPCapDataAsset()
```

[Разбор связанной реализации](symbols-0890.md#sym-889101)

Комментарий исходника

```
Constructor
```

<a id="sym-889120"></a>

## UPCapDataAsset::CreateGuid

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.h, строка 311 · prototype

```
void UPCapDataAsset::CreateGuid()
```

[Разбор связанной реализации](symbols-0890.md#sym-889102)

<a id="sym-889121"></a>

## UPCapDataAsset::PostDuplicate

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.h, строка 313 · prototype

```
void UPCapDataAsset::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-0890.md#sym-889103)

<a id="sym-889122"></a>

## UPCapDataAsset::GetAssetUID

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.h, строка 316 · function

```
FGuid UPCapDataAsset::GetAssetUID() const
```

AST · строки 316–316

```
316 Возвращает AssetUID
```

<a id="sym-889123"></a>

## UPCapPerformerDataAsset::UPCapPerformerDataAsset

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.h, строка 333 · prototype

```
UPCapPerformerDataAsset::UPCapPerformerDataAsset()
```

[Разбор связанной реализации](symbols-0890.md#sym-889104)

Комментарий исходника

```
Constructor
```

<a id="sym-889124"></a>

## UPCapCharacterDataAsset::UPCapCharacterDataAsset

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.h, строка 373 · prototype

```
UPCapCharacterDataAsset::UPCapCharacterDataAsset()
```

[Разбор связанной реализации](symbols-0890.md#sym-889105)

Комментарий исходника

```
Mocap Character Data asset. This class is intended to track and encapsulate the properties and assets that make up a character */
UCLASS(Blueprintable, BlueprintType)
class UPCapCharacterDataAsset : public UPCapDataAsset
{
GENERATED_BODY()

public:

// Capture Character Constructor
```

<a id="sym-889125"></a>

## UPCapCharacterDataAsset::GetAllowedCaptureCharacterActorClasses

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.h, строка 411 · prototype

```
TArray<UClass * > UPCapCharacterDataAsset::GetAllowedCaptureCharacterActorClasses()
```

[Разбор связанной реализации](symbols-0890.md#sym-889106)

<a id="sym-889126"></a>

## UPCapCharacterDataAsset::GetDisallowedCaptureCharacterActorClasses

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.h, строка 414 · prototype

```
TArray<UClass * > UPCapCharacterDataAsset::GetDisallowedCaptureCharacterActorClasses()
```

[Разбор связанной реализации](symbols-0890.md#sym-889109)

<a id="sym-889127"></a>

## UPCapPropDataAsset::UPCapPropDataAsset

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.h, строка 425 · prototype

```
UPCapPropDataAsset::UPCapPropDataAsset()
```

[Разбор связанной реализации](symbols-0890.md#sym-889112)

Комментарий исходника

```
Prop DataAsset*/
UCLASS(Blueprintable, BlueprintType)
class UPCapPropDataAsset : public UPCapDataAsset
{
GENERATED_BODY()

public:
// Prop DataAsset Constructor
```

<a id="sym-889128"></a>

## UPCapPropDataAsset::PostEditChangeProperty

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.h, строка 465 · prototype

```
void UPCapPropDataAsset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0890.md#sym-889113)

<a id="sym-889129"></a>

## UPCapPropDataAsset::PostLoad

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.h, строка 467 · prototype

```
void UPCapPropDataAsset::PostLoad()
```

[Разбор связанной реализации](symbols-0890.md#sym-889114)

<a id="sym-889130"></a>

## UPCapPropDataAsset::ValidateEditConditions

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.h, строка 480 · prototype

```
void UPCapPropDataAsset::ValidateEditConditions()
```

[Разбор связанной реализации](symbols-0890.md#sym-889115)

<a id="sym-889131"></a>

## UPerformanceCaptureDatabaseHelper::CreateRecord

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.h, строка 496 · prototype

```
void UPerformanceCaptureDatabaseHelper::CreateRecord()
```

Явное объявление · строки 496–496

```
496 Объявляет событие UPerformanceCaptureDatabaseHelper::CreateRecord для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-889132"></a>

## UPerformanceCaptureDatabaseHelper::DeleteRecord

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapDatabase.h, строка 499 · prototype

```
void UPerformanceCaptureDatabaseHelper::DeleteRecord()
```

Явное объявление · строки 499–499

```
499 Объявляет событие UPerformanceCaptureDatabaseHelper::DeleteRecord для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-889133"></a>

## UPCapMVVMResolver::CreateInstance

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapMVVMResolver.cpp, строка 12 · function

```
UObject * UPCapMVVMResolver::CreateInstance(const UClass * ExpectedType,const UUserWidget * UserWidget,const UMVVMView * View) const
```

AST · строки 12–28

```
14 Объявляет — const UPerformanceCaptureSettings* Settings = UPerformanceCaptureSettings::GetPerformanceCaptureSettings();
15 Объявляет — const UPerformanceCaptureSubsystem* Subsystem = GEngine->GetEngineSubsystem<UPerformanceCaptureSubsystem>();
16 Объявляет — const UMVVMViewModelCollectionObject* Collection = Subsystem->GetViewModelCollection();
19 Если (UClass* ViewModelClass = Settings->ViewModelClass.LoadSynchronous())
21   Объявляет — FMVVMViewModelContext Context;
22   Записывает в Context.ContextClass значение ViewModelClass
23   Записывает в Context.ContextName значение "PerformanceCaptureWorkflow"
25   Возвращает Collection->FindViewModelInstance(Context)
27 Возвращает Super::CreateInstance(ExpectedType, UserWidget, View)
```

<a id="sym-889134"></a>

## UPCapNamingTokens::UPCapNamingTokens

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapNamingTokens.cpp, строка 11 · function

```
UPCapNamingTokens::UPCapNamingTokens()
```

AST · строки 11–14

```
13 Записывает в Namespace значение GetPCapNamespace()
```

<a id="sym-889135"></a>

## UPCapNamingTokens::~UPCapNamingTokens

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapNamingTokens.cpp, строка 16 · function

```
UPCapNamingTokens::~UPCapNamingTokens()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-889136"></a>

## UPCapNamingTokens::OnCreateDefaultTokens

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapNamingTokens.cpp, строка 20 · function

```
void UPCapNamingTokens::OnCreateDefaultTokens(TArray<FNamingTokenData> & Tokens)
```

AST · строки 20–104

```
22 Вызывает Super::OnCreateDefaultTokens(Tokens)
24 Вызывает Tokens.Add( { TEXT("session"), LOCTEXT("PCapTokenSession", "Session"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this] { if (Context && Context->SessionTemplate) { return FText::FromString(Context->SessionTemplate->SessionName); } UE_LOGF(LogPCap, Verbose, "Attempted to evaluate token but no valid context is available."); return FText::GetEmpty(); }) })
40 Вызывает Tokens.Add( { TEXT("sessionToken"), LOCTEXT("PCapTokenSessionToken", "SessionToken"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this] { if (Context && Context->SessionTemplate) { return FText::FromString(Context->SessionTemplate->SessionToken.Output); } UE_LOGF(LogPCap, Verbose, "Attempted to evaluate token but no valid context is available."); return FText::GetEmpty(); }) })
56 Вызывает Tokens.Add( { TEXT("production"), LOCTEXT("PCapTokenProduction", "Production"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this] { if (Context) { return FText::FromString(Context->SessionTemplate->ProductionName); } UE_LOGF(LogPCap, Verbose, "Attempted to evaluate token but no valid context is available."); return FText::GetEmpty(); }) })
73 Вызывает Tokens.Add( { TEXT("pcapRootFolder"), LOCTEXT("PCapTokenRootFolder", "RootFolder"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this] { if (Context) { return FText::FromString(Context->SessionTemplate->TemplateRootFolder.Path); } UE_LOGF(LogPCap, Verbose, "Attempted to evaluate token but no valid context is available."); return FText::GetEmpty(); }) })
89 Вызывает Tokens.Add( { TEXT("sessionFolder"), LOCTEXT("PCapTokenSessionFolder", "SessionFolder"), FNamingTokenData::FTokenProcessorDelegateNative::CreateLambda([this] { if (Context) { return FText::FromString(Context->SessionTemplate->SessionFolder.FolderPathOutput); } UE_LOGF(LogPCap, Verbose, "Attempted to evaluate token but no valid context is available."); return FText::GetEmpty(); }) })
```

<a id="sym-889137"></a>

## UPCapNamingTokens::OnCreateDefaultTokens::__anon959e50200102

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapNamingTokens.cpp, строка 28 · function

```
UPCapNamingTokens::OnCreateDefaultTokens::__anon959e50200102
```

Лямбда AST · строки 28–37

```
27 Захват лямбды — [this]
29 Если (Context && Context->SessionTemplate)
31   Возвращает FText::FromString(Context->SessionTemplate->SessionName)
34 Вызывает UE_LOGF(LogPCap, Verbose, "Attempted to evaluate token but no valid context is available.")
36 Возвращает FText::GetEmpty()
```

<a id="sym-889138"></a>

## UPCapNamingTokens::OnCreateDefaultTokens::__anon959e50200202

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapNamingTokens.cpp, строка 44 · function

```
UPCapNamingTokens::OnCreateDefaultTokens::__anon959e50200202
```

Лямбда AST · строки 44–53

```
43 Захват лямбды — [this]
45 Если (Context && Context->SessionTemplate)
47   Возвращает FText::FromString(Context->SessionTemplate->SessionToken.Output)
50 Вызывает UE_LOGF(LogPCap, Verbose, "Attempted to evaluate token but no valid context is available.")
52 Возвращает FText::GetEmpty()
```

<a id="sym-889139"></a>

## UPCapNamingTokens::OnCreateDefaultTokens::__anon959e50200302

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapNamingTokens.cpp, строка 60 · function

```
UPCapNamingTokens::OnCreateDefaultTokens::__anon959e50200302
```

Лямбда AST · строки 60–70

```
59 Захват лямбды — [this]
61 Если (Context)
63   Возвращает FText::FromString(Context->SessionTemplate->ProductionName)
67 Вызывает UE_LOGF(LogPCap, Verbose, "Attempted to evaluate token but no valid context is available.")
69 Возвращает FText::GetEmpty()
```

<a id="sym-889140"></a>

## UPCapNamingTokens::OnCreateDefaultTokens::__anon959e50200402

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapNamingTokens.cpp, строка 77 · function

```
UPCapNamingTokens::OnCreateDefaultTokens::__anon959e50200402
```

Лямбда AST · строки 77–86

```
76 Захват лямбды — [this]
78 Если (Context)
80   Возвращает FText::FromString(Context->SessionTemplate->TemplateRootFolder.Path)
83 Вызывает UE_LOGF(LogPCap, Verbose, "Attempted to evaluate token but no valid context is available.")
85 Возвращает FText::GetEmpty()
```

<a id="sym-889141"></a>

## UPCapNamingTokens::OnCreateDefaultTokens::__anon959e50200502

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapNamingTokens.cpp, строка 93 · function

```
UPCapNamingTokens::OnCreateDefaultTokens::__anon959e50200502
```

Лямбда AST · строки 93–102

```
92 Захват лямбды — [this]
94 Если (Context)
96   Возвращает FText::FromString(Context->SessionTemplate->SessionFolder.FolderPathOutput)
98 Вызывает UE_LOGF(LogPCap, Verbose, "Attempted to evaluate token but no valid context is available.")
100 Возвращает FText::GetEmpty()
```

<a id="sym-889142"></a>

## UPCapNamingTokens::OnPreEvaluate_Implementation

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapNamingTokens.cpp, строка 106 · function

```
void UPCapNamingTokens::OnPreEvaluate_Implementation(const FNamingTokensEvaluationData & InEvaluationData)
```

AST · строки 106–113

```
108 Вызывает Super::OnPreEvaluate_Implementation(InEvaluationData)
110 Объявляет — UPCapNamingTokensContext* MatchingContext = nullptr;
111 Вызывает InEvaluationData.Contexts.FindItemByClass<UPCapNamingTokensContext>(&MatchingContext)
112 Записывает в Context значение MatchingContext
```

<a id="sym-889143"></a>

## UPCapNamingTokens::OnPostEvaluate_Implementation

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapNamingTokens.cpp, строка 115 · function

```
void UPCapNamingTokens::OnPostEvaluate_Implementation()
```

AST · строки 115–119

```
117 Вызывает Super::OnPostEvaluate_Implementation()
118 Записывает в Context значение nullptr
```

<a id="sym-889144"></a>

## UPCapNamingTokens::UPCapNamingTokens

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapNamingTokens.h, строка 21 · prototype

```
UPCapNamingTokens::UPCapNamingTokens()
```

[Разбор связанной реализации](symbols-0890.md#sym-889134)

<a id="sym-889145"></a>

## UPCapNamingTokens::GetPCapNamespace

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapNamingTokens.h, строка 24 · function

```
FString UPCapNamingTokens::GetPCapNamespace()
```

Возвращает результат TEXT с аргументами "pcap". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает TEXT("pcap")
```

<a id="sym-889146"></a>

## UPCapNamingTokens::OnCreateDefaultTokens

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapNamingTokens.h, строка 32 · prototype

```
void UPCapNamingTokens::OnCreateDefaultTokens(TArray<FNamingTokenData> & Tokens)
```

[Разбор связанной реализации](symbols-0890.md#sym-889136)

Комментарий исходника

```
~Begin UNamingTokens
```

<a id="sym-889147"></a>

## UPCapNamingTokens::OnPreEvaluate_Implementation

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapNamingTokens.h, строка 33 · prototype

```
void UPCapNamingTokens::OnPreEvaluate_Implementation(const FNamingTokensEvaluationData & InEvaluationData)
```

[Разбор связанной реализации](symbols-0890.md#sym-889142)

<a id="sym-889148"></a>

## UPCapNamingTokens::OnPostEvaluate_Implementation

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapNamingTokens.h, строка 34 · prototype

```
void UPCapNamingTokens::OnPostEvaluate_Implementation()
```

[Разбор связанной реализации](symbols-0890.md#sym-889143)

<a id="sym-889149"></a>

## UPCapSessionTemplate::UPCapSessionTemplate

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSessionTemplate.cpp, строка 9 · function

```
UPCapSessionTemplate::UPCapSessionTemplate(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–14

```
11 Записывает в bIsEditable значение true
12 Записывает в NamingTokensContext значение NewObject<UPCapNamingTokensContext>()
13 Записывает в SubsequenceDirectory.Template значение FString("{takeName}_Subscenes")
```

<a id="sym-889150"></a>

## UPCapSessionTemplate::PostLoad

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSessionTemplate.cpp, строка 16 · function

```
void UPCapSessionTemplate::PostLoad()
```

Передаёт управление Super::PostLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–20

```
18 Вызывает Super::PostLoad()
```

<a id="sym-889151"></a>

## UPCapSessionTemplate::PostEditChangeProperty

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSessionTemplate.cpp, строка 22 · function

```
void UPCapSessionTemplate::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 22–30

```
24 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
26 Если (PropertyChangedEvent.Property != nullptr)
28   Вызывает UpdateAllFields()
```

<a id="sym-889152"></a>

## UPCapSessionTemplate::UpdateAllFields

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSessionTemplate.cpp, строка 32 · function

```
void UPCapSessionTemplate::UpdateAllFields()
```

AST · строки 32–65

```
35 Если (bIsEditable)
38   Записывает в SessionToken значение UpdateStringTemplate(SessionToken)
40   Записывает в SessionFolder значение UpdateFolderPathTemplate(SessionFolder)
41   Записывает в CommonFolder значение UpdateFolderPathTemplate(CommonFolder)
42   Записывает в CharacterFolder значение UpdateFolderPathTemplate(CharacterFolder)
43   Записывает в IngestFolder значение UpdateFolderPathTemplate(IngestFolder)
44   Записывает в PerformerFolder значение UpdateFolderPathTemplate(PerformerFolder)
45   Записывает в PropFolder значение UpdateFolderPathTemplate(PropFolder)
46   Записывает в SceneFolder значение UpdateFolderPathTemplate(SceneFolder)
47   Записывает в TakeFolder значение UpdateFolderPathTemplate(TakeFolder)
49   Перебор — for (TPair<FName, FPCapTokenisedFolderPath>& Pair : AdditionalFolders)
51     Записывает в Pair.Value значение UpdateFolderPathTemplate(Pair.Value)
55   Записывает в TakeSaveName значение UpdateStringTemplate(TakeSaveName)
56   Записывает в AnimationTrackName значение UpdateStringTemplate(AnimationTrackName)
57   Записывает в AnimationAssetName значение UpdateStringTemplate(AnimationAssetName)
58   Записывает в AnimationSubDirectory значение UpdateStringTemplate(AnimationSubDirectory)
59   Записывает в SubsequenceDirectory значение UpdateStringTemplate(SubsequenceDirectory)
60   Записывает в AudioSourceName значение UpdateStringTemplate(AudioSourceName)
61   Записывает в AudioTrackName значение UpdateStringTemplate(AudioTrackName)
62   Записывает в AudioAssetName значение UpdateStringTemplate(AudioAssetName)
63   Записывает в AudioSubDirectory значение UpdateStringTemplate(AudioSubDirectory)
```

<a id="sym-889153"></a>

## UPCapSessionTemplate::UpdateStringTemplate

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSessionTemplate.cpp, строка 67 · function

```
FPCapTokenisedString UPCapSessionTemplate::UpdateStringTemplate(FPCapTokenisedString & InTokenisedTemplate)
```

AST · строки 67–90

```
69 Объявляет — FPCapTokenisedString Template = InTokenisedTemplate;
71 Если (!NamingTokensContext)
73   Записывает в NamingTokensContext значение NewObject<UPCapNamingTokensContext>()
76 Если (bIsEditable && NamingTokensContext)
78   Записывает в NamingTokensContext->SessionTemplate значение this
80   Объявляет — FNamingTokenFilterArgs NamingTokenFilters;
81   Записывает в NamingTokenFilters.AdditionalNamespacesToInclude значение { FString("pcap") , FString("tr")}
83   Объявляет — FNamingTokenResultData NamingTokenResultData = GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>()->EvaluateTokenText(FText::FromString(Template.Template), NamingTokenFilters, {NamingTokensContext});
85   Записывает в Template.Output значение UPerformanceCaptureBPFunctionLibrary::SanitizeFileString(NamingTokenResultData.EvaluatedText.ToString())
88 Возвращает Template
```

<a id="sym-889154"></a>

## UPCapSessionTemplate::UpdateFolderPathTemplate

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSessionTemplate.cpp, строка 92 · function

```
FPCapTokenisedFolderPath UPCapSessionTemplate::UpdateFolderPathTemplate(FPCapTokenisedFolderPath & InFolderPathTokenisedTemplate)
```

AST · строки 92–113

```
94 Объявляет — FPCapTokenisedFolderPath Template = InFolderPathTokenisedTemplate;
95 Если (!NamingTokensContext)
97   Записывает в NamingTokensContext значение NewObject<UPCapNamingTokensContext>()
100 Если (bIsEditable && NamingTokensContext)
102   Записывает в NamingTokensContext->SessionTemplate значение this
104   Объявляет — FNamingTokenFilterArgs NamingTokenFilters;
105   Записывает в NamingTokenFilters.AdditionalNamespacesToInclude значение { FString("pcap") }
107   Объявляет — FNamingTokenResultData NamingTokenResultData = GEngine->GetEngineSubsystem<UNamingTokensEngineSubsystem>()->EvaluateTokenText(FText::FromString(Template.FolderPathTemplate), NamingTokenFilters, {NamingTokensContext});
109   Записывает в Template.FolderPathOutput значение UPerformanceCaptureBPFunctionLibrary::SanitizePathString(NamingTokenResultData.EvaluatedText.ToString())
112 Возвращает Template
```

<a id="sym-889155"></a>

## FPCapTokenisedString::FPCapTokenisedString

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSessionTemplate.h, строка 19 · prototype

```
FPCapTokenisedString::FPCapTokenisedString()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-889156"></a>

## FPCapTokenisedFolderPath::FPCapTokenisedFolderPath

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSessionTemplate.h, строка 34 · prototype

```
FPCapTokenisedFolderPath::FPCapTokenisedFolderPath()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-889157"></a>

## UPCapSessionTemplate::UPCapSessionTemplate

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSessionTemplate.h, строка 54 · prototype

```
UPCapSessionTemplate::UPCapSessionTemplate(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0890.md#sym-889149)

<a id="sym-889158"></a>

## UPCapSessionTemplate::PostLoad

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSessionTemplate.h, строка 69 · prototype

```
void UPCapSessionTemplate::PostLoad()
```

[Разбор связанной реализации](symbols-0890.md#sym-889150)

<a id="sym-889159"></a>

## UPCapSessionTemplate::SetRootFolder

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSessionTemplate.h, строка 87 · function

```
void UPCapSessionTemplate::SetRootFolder(FDirectoryPath NewRootPath)
```

AST · строки 87–91

```
89 Записывает в TemplateRootFolder значение NewRootPath
90 Вызывает UpdateAllFields()
```

<a id="sym-889160"></a>

## UPCapSessionTemplate::GetRootFolder

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSessionTemplate.h, строка 98 · function

```
FDirectoryPath UPCapSessionTemplate::GetRootFolder()
```

AST · строки 98–101

```
100 Возвращает TemplateRootFolder
```

<a id="sym-889161"></a>

## UPCapSessionTemplate::GetSessionName

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSessionTemplate.h, строка 108 · function

```
FString UPCapSessionTemplate::GetSessionName()
```

AST · строки 108–111

```
110 Возвращает SessionName
```

<a id="sym-889162"></a>

## UPCapSessionTemplate::SetSessionName

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSessionTemplate.h, строка 118 · function

```
void UPCapSessionTemplate::SetSessionName(FString NewSessionName)
```

AST · строки 118–122

```
120 Записывает в SessionName значение NewSessionName
121 Вызывает UpdateAllFields()
```

<a id="sym-889163"></a>

## UPCapSessionTemplate::GetProductionName

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSessionTemplate.h, строка 129 · function

```
FString UPCapSessionTemplate::GetProductionName()
```

AST · строки 129–132

```
131 Возвращает ProductionName
```

<a id="sym-889164"></a>

## UPCapSessionTemplate::SetProductionName

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSessionTemplate.h, строка 139 · function

```
void UPCapSessionTemplate::SetProductionName(FString NewProductionName)
```

AST · строки 139–143

```
141 Записывает в ProductionName значение NewProductionName
142 Вызывает UpdateAllFields()
```

<a id="sym-889165"></a>

## UPCapSessionTemplate::PostEditChangeProperty

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSessionTemplate.h, строка 307 · prototype

```
void UPCapSessionTemplate::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0890.md#sym-889151)

<a id="sym-889166"></a>

## UPCapSessionTemplate::UpdateAllFields

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSessionTemplate.h, строка 314 · prototype

```
void UPCapSessionTemplate::UpdateAllFields()
```

[Разбор связанной реализации](symbols-0890.md#sym-889152)

Комментарий исходника

```
Update all members and ensure illegal characters are removed.
```

<a id="sym-889167"></a>

## UPCapSessionTemplate::UpdateStringTemplate

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSessionTemplate.h, строка 321 · prototype

```
FPCapTokenisedString UPCapSessionTemplate::UpdateStringTemplate(FPCapTokenisedString & TokenisedTemplate)
```

[Разбор связанной реализации](symbols-0890.md#sym-889153)

Комментарий исходника

```
Update string token from the given template.
@param TokenisedTemplate 
@return Updated string token struct.
```

<a id="sym-889168"></a>

## UPCapSessionTemplate::UpdateFolderPathTemplate

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSessionTemplate.h, строка 328 · prototype

```
FPCapTokenisedFolderPath UPCapSessionTemplate::UpdateFolderPathTemplate(FPCapTokenisedFolderPath & FolderPathTokenisedTemplate)
```

[Разбор связанной реализации](symbols-0890.md#sym-889154)

Комментарий исходника

```
Upate a token for a folder path.
@param FolderPathTokenisedTemplate 
@return Updated folder path struct.
```

<a id="sym-889169"></a>

## UPerformanceCaptureSettings::GetPerformanceCaptureSettings

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSettings.cpp, строка 16 · function

```
UPerformanceCaptureSettings * UPerformanceCaptureSettings::GetPerformanceCaptureSettings()
```

AST · строки 16–19

```
18 Возвращает GetMutableDefault<UPerformanceCaptureSettings>()
```

<a id="sym-889170"></a>

## UPerformanceCaptureSettings::ShowPerformanceCaptureProjectSettings

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSettings.cpp, строка 22 · function

```
void UPerformanceCaptureSettings::ShowPerformanceCaptureProjectSettings()
```

AST · строки 22–26

```
24 Объявляет — ISettingsModule& SettingsModule = FModuleManager::LoadModuleChecked<ISettingsModule>("Settings");
25 Вызывает SettingsModule.ShowViewer("Project", "Plugins","PerformanceCapture")
```

<a id="sym-889171"></a>

## UPerformanceCaptureSettings::SetSessionTable

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSettings.cpp, строка 29 · function

```
void UPerformanceCaptureSettings::SetSessionTable(TSoftObjectPtr<UPCapDataTable> NewDataTable)
```

AST · строки 29–37

```
31 Записывает в SessionTable значение NewDataTable
33 Объявляет — FProperty* SessionTableProperty = FindFieldChecked<FProperty>(UPerformanceCaptureSettings::StaticClass(),GET_MEMBER_NAME_CHECKED(UPerformanceCaptureSettings, SessionTable));
34 Объявляет — FPropertyChangedEvent PCapSessionTableChangedEvent = FPropertyChangedEvent(SessionTableProperty, EPropertyChangeType::ValueSet);
35 Вызывает PostEditChangeProperty(PCapSessionTableChangedEvent)
36 Вызывает TryUpdateDefaultConfigFile()
```

<a id="sym-889172"></a>

## UPerformanceCaptureSettings::SetProductionTable

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSettings.cpp, строка 39 · function

```
void UPerformanceCaptureSettings::SetProductionTable(TSoftObjectPtr<UPCapDataTable> NewDataTable)
```

AST · строки 39–46

```
41 Записывает в ProductionTable значение NewDataTable
42 Объявляет — FProperty* ProductionTableProperty = FindFieldChecked<FProperty>(UPerformanceCaptureSettings::StaticClass(),GET_MEMBER_NAME_CHECKED(UPerformanceCaptureSettings, ProductionTable));
43 Объявляет — FPropertyChangedEvent PCapProductionTableChangedEvent = FPropertyChangedEvent(ProductionTableProperty, EPropertyChangeType::ValueSet);
44 Вызывает PostEditChangeProperty(PCapProductionTableChangedEvent)
45 Вызывает TryUpdateDefaultConfigFile()
```

<a id="sym-889173"></a>

## UPerformanceCaptureSettings::SetDefaultSessionTemplate

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSettings.cpp, строка 48 · function

```
void UPerformanceCaptureSettings::SetDefaultSessionTemplate(TSoftObjectPtr<UPCapSessionTemplate> NewSessionTemplate)
```

AST · строки 48–55

```
50 Записывает в DefaultSessionTemplate значение NewSessionTemplate
51 Объявляет — FProperty* DefaultSessionTemplateProperty = FindFieldChecked<FProperty>(UPerformanceCaptureSettings::StaticClass(), GET_MEMBER_NAME_CHECKED(UPerformanceCaptureSettings, DefaultSessionTemplate));
52 Объявляет — FPropertyChangedEvent PCapDefaultSessionTemplateChangedEvent = FPropertyChangedEvent(DefaultSessionTemplateProperty, EPropertyChangeType::ValueSet);
53 Вызывает PostEditChangeProperty(PCapDefaultSessionTemplateChangedEvent)
54 Вызывает TryUpdateDefaultConfigFile()
```

<a id="sym-889174"></a>

## UPerformanceCaptureSettings::PostEditChangeProperty

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSettings.cpp, строка 58 · function

```
void UPerformanceCaptureSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 58–66

```
60 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
62 Если (PropertyChangedEvent.Property !=nullptr)
64   Вызывает OnPCapSettingsChanged.Broadcast()
```

<a id="sym-889175"></a>

## UPerformanceCaptureSettings::GetPerformanceCaptureSettings

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSettings.h, строка 35 · prototype

```
UPerformanceCaptureSettings * UPerformanceCaptureSettings::GetPerformanceCaptureSettings()
```

[Разбор связанной реализации](symbols-0890.md#sym-889169)

Комментарий исходника

```
Get the Performance Capture settings uobject
@return Settings Object.
```

<a id="sym-889176"></a>

## UPerformanceCaptureSettings::ShowPerformanceCaptureProjectSettings

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSettings.h, строка 41 · prototype

```
void UPerformanceCaptureSettings::ShowPerformanceCaptureProjectSettings()
```

[Разбор связанной реализации](symbols-0890.md#sym-889170)

Комментарий исходника

```
Open the project settings panel and show the Performance Capture section.
```

<a id="sym-889177"></a>

## UPerformanceCaptureSettings::SetSessionTable

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSettings.h, строка 100 · prototype

```
void UPerformanceCaptureSettings::SetSessionTable(TSoftObjectPtr<UPCapDataTable> NewDataTable)
```

[Разбор связанной реализации](symbols-0890.md#sym-889171)

Комментарий исходника

```
Set the session table in Performance Capture settings. 
@param NewDataTable Datatable ref. Must be of the FPCapSession struct type.
```

<a id="sym-889178"></a>

## UPerformanceCaptureSettings::SetProductionTable

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSettings.h, строка 107 · prototype

```
void UPerformanceCaptureSettings::SetProductionTable(TSoftObjectPtr<UPCapDataTable> NewDataTable)
```

[Разбор связанной реализации](symbols-0890.md#sym-889172)

Комментарий исходника

```
Set the production table in Performance Capture Settings.
@param NewDataTable Datatable ref. Must be of the FPCapProduction struct type.
```

<a id="sym-889179"></a>

## UPerformanceCaptureSettings::SetDefaultSessionTemplate

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSettings.h, строка 114 · prototype

```
void UPerformanceCaptureSettings::SetDefaultSessionTemplate(TSoftObjectPtr<UPCapSessionTemplate> NewSessionTemplate)
```

[Разбор связанной реализации](symbols-0890.md#sym-889173)

Комментарий исходника

```
Set the default session template in Performance Capture Settings.
@param NewSessionTemplate Session Template data asset ref.
```

<a id="sym-889180"></a>

## UPerformanceCaptureSettings::DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSettings.h, строка 118 · prototype

```
UPerformanceCaptureSettings::DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnPCapSettingsChanged)
```

Явное объявление · строки 118–118

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPCapSettingsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-889181"></a>

## UPerformanceCaptureSettings::PostEditChangeProperty

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSettings.h, строка 126 · prototype

```
void UPerformanceCaptureSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0890.md#sym-889174)

<a id="sym-889182"></a>

## UPerformanceCaptureSubsystem::Initialize

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.cpp, строка 18 · function

```
void UPerformanceCaptureSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 18–25

```
20 Вызывает Super::Initialize(Collection)
22 Записывает в ViewModelCollection значение NewObject<UMVVMViewModelCollectionObject>(this)
24 Записывает в EngineInitCompleteDelegate значение FCoreDelegates::OnFEngineLoopInitComplete.AddUObject(this,&UPerformanceCaptureSubsystem::OnEngineInitComplete)
```

<a id="sym-889183"></a>

## UPerformanceCaptureSubsystem::OnEngineInitComplete

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.cpp, строка 27 · function

```
void UPerformanceCaptureSubsystem::OnEngineInitComplete()
```

AST · строки 27–82

```
30 Вызывает EngineInitCompleteDelegate.Reset()
32 Вызывает InitiateDatabaseHelper()
33 Вызывает InitiateViewModelCollection()
35 Объявляет — const UPerformanceCaptureSettings* Settings = UPerformanceCaptureSettings::GetPerformanceCaptureSettings();
38 Объявляет — UClass* StageRootClass = Settings->StageRoot.LoadSynchronous();
41 Объявляет — UEditorUtilityWidgetBlueprint* MocapManagerUI = Settings->MocapManagerUI.LoadSynchronous();
44 Записывает в AssetRegistry значение &FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get()
46 Вызывает AssetRegistry->OnAssetRemoved().AddUObject(this, &UPerformanceCaptureSubsystem::OnAssetRemoved)
47 Вызывает AssetRegistry->OnAssetRenamed().AddUObject(this, &UPerformanceCaptureSubsystem::OnAssetRenamed)
48 Вызывает AssetRegistry->OnAssetAdded().AddUObject(this, &UPerformanceCaptureSubsystem::OnAssetAdded)
49 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddUObject(this, &UPerformanceCaptureSubsystem::OnObjectPropertyChanged)
51 Ветка препроцессора — #if WITH_EDITOR
52   Если (GEditor)
54     Если (UTransBuffer* TransactionBuffer = Cast<UTransBuffer>(GEditor->Trans))
56       Вызывает TransactionBuffer->OnUndo().AddUObject(this, &UPerformanceCaptureSubsystem::OnEditorUndo)
57       Вызывает TransactionBuffer->OnRedo().AddUObject(this, &UPerformanceCaptureSubsystem::OnEditorRedo)
60     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OnAssetOpenedInEditor().AddUObject(this, &UPerformanceCaptureSubsystem::OnAssetOpened)
61     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OnAssetClosedInEditor().AddUObject(this, &UPerformanceCaptureSubsystem::OnAssetClosed)
66 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
67 Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
69   Объявляет — ILiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
70   Вызывает LiveLinkClient.OnLiveLinkSubjectStateChanged().AddUObject(this, &UPerformanceCaptureSubsystem::OnLiveLinkSubjectUpdated)
71   Вызывает LiveLinkClient.OnLiveLinkSubjectAdded().AddUObject(this, &UPerformanceCaptureSubsystem::OnLiveLinkSubjectAdded)
72   Вызывает LiveLinkClient.OnLiveLinkSubjectRemoved().AddUObject(this, &UPerformanceCaptureSubsystem::OnLiveLinkSubjectRemoved)
73   Вызывает LiveLinkClient.OnLiveLinkSubjectEnabledChanged().AddUObject(this, &UPerformanceCaptureSubsystem::OnLiveLinkSubjectEnableChanged)
77 Если (GEngine)
79   Вызывает GEngine->OnCustomTimeStepChanged().AddUObject(this, &UPerformanceCaptureSubsystem::OnCustomTimestepProviderChanged)
80   Вызывает GEngine->OnTimecodeProviderChanged().AddUObject(this, &UPerformanceCaptureSubsystem::OnTimecodeProviderChanged)
```

<a id="sym-889184"></a>

## UPerformanceCaptureSubsystem::InitiateDatabaseHelper

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.cpp, строка 84 · function

```
void UPerformanceCaptureSubsystem::InitiateDatabaseHelper()
```

AST · строки 84–92

```
87 Объявляет — const UPerformanceCaptureSettings* Settings = UPerformanceCaptureSettings::GetPerformanceCaptureSettings();
88 Если (UClass* HelperClass = Settings->DatabaseHelperClass.LoadSynchronous())
90   Записывает в DatabaseHelper значение NewObject<UPerformanceCaptureDatabaseHelper>(GetTransientPackage(), HelperClass)
```

<a id="sym-889185"></a>

## UPerformanceCaptureSubsystem::InitiateViewModelCollection

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.cpp, строка 94 · function

```
void UPerformanceCaptureSubsystem::InitiateViewModelCollection()
```

AST · строки 94–106

```
97 Объявляет — const UPerformanceCaptureSettings* Settings = UPerformanceCaptureSettings::GetPerformanceCaptureSettings();
98 Если (UClass* ViewModelClass = Settings->ViewModelClass.LoadSynchronous())
100   Записывает в PerformanceCaptureViewModel значение NewObject<UMVVMViewModelBase>(GetTransientPackage(), ViewModelClass)
101   Объявляет — FMVVMViewModelContext Context;
102   Записывает в Context.ContextClass значение ViewModelClass
103   Записывает в Context.ContextName значение "PerformanceCaptureWorkflow"
104   Вызывает ViewModelCollection->AddViewModelInstance(Context, PerformanceCaptureViewModel)
```

<a id="sym-889186"></a>

## UPerformanceCaptureSubsystem::OnAssetRemoved

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.cpp, строка 108 · function

```
void UPerformanceCaptureSubsystem::OnAssetRemoved(const FAssetData & InAssetData) const
```

Передаёт управление OnPCapAssetRemoved.Broadcast с аргументами InAssetData. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает OnPCapAssetRemoved.Broadcast(InAssetData)
```

<a id="sym-889187"></a>

## UPerformanceCaptureSubsystem::OnAssetRenamed

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.cpp, строка 113 · function

```
void UPerformanceCaptureSubsystem::OnAssetRenamed(const FAssetData & InAssetData,const FString & OldName) const
```

Передаёт управление OnPCapAssetRenamed.Broadcast с аргументами InAssetData, OldName. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает OnPCapAssetRenamed.Broadcast(InAssetData, OldName)
```

<a id="sym-889188"></a>

## UPerformanceCaptureSubsystem::OnAssetAdded

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.cpp, строка 118 · function

```
void UPerformanceCaptureSubsystem::OnAssetAdded(const FAssetData & InAssetData) const
```

Передаёт управление OnPCapAssetAdded.Broadcast с аргументами InAssetData. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает OnPCapAssetAdded.Broadcast(InAssetData)
```

<a id="sym-889189"></a>

## UPerformanceCaptureSubsystem::OnObjectPropertyChanged

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.cpp, строка 123 · function

```
void UPerformanceCaptureSubsystem::OnObjectPropertyChanged(UObject * Asset,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 123–130

```
125 Объявляет — AActor* Actor = Cast<AActor>(Asset);
126 Если (Actor)
128   Вызывает OnPCapActorModified.Broadcast(Actor)
```

<a id="sym-889190"></a>

## UPerformanceCaptureSubsystem::OnEditorUndo

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.cpp, строка 132 · function

```
void UPerformanceCaptureSubsystem::OnEditorUndo(const FTransactionContext & TransactionContext,bool bSucceeded) const
```

AST · строки 132–138

```
134 Если (bSucceeded)
136   Вызывает OnPCapEditorUndo.Broadcast(true)
```

<a id="sym-889191"></a>

## UPerformanceCaptureSubsystem::OnEditorRedo

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.cpp, строка 140 · function

```
void UPerformanceCaptureSubsystem::OnEditorRedo(const FTransactionContext & TransactionContext,bool bSucceeded) const
```

AST · строки 140–146

```
142 Если (bSucceeded)
144   Вызывает OnPCapEditorRedo.Broadcast(true)
```

<a id="sym-889192"></a>

## UPerformanceCaptureSubsystem::OnAssetOpened

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.cpp, строка 148 · function

```
void UPerformanceCaptureSubsystem::OnAssetOpened(UObject * Object,IAssetEditorInstance * Instance) const
```

Передаёт управление OnPCapAssetEditorOpen.Broadcast с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает OnPCapAssetEditorOpen.Broadcast(Object)
```

<a id="sym-889193"></a>

## UPerformanceCaptureSubsystem::OnAssetClosed

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.cpp, строка 153 · function

```
void UPerformanceCaptureSubsystem::OnAssetClosed(UObject * Object,IAssetEditorInstance * Instance) const
```

Передаёт управление OnPCapAssetEditorClose.Broadcast с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 153–156

```
155 Вызывает OnPCapAssetEditorClose.Broadcast(Object)
```

<a id="sym-889194"></a>

## UPerformanceCaptureSubsystem::OnLiveLinkSubjectUpdated

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.cpp, строка 158 · function

```
void UPerformanceCaptureSubsystem::OnLiveLinkSubjectUpdated(FLiveLinkSubjectKey Subject,ELiveLinkSubjectState State) const
```

Передаёт управление OnPCapLiveLinkSubjectUpdate.Broadcast с аргументами Subject, State. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает OnPCapLiveLinkSubjectUpdate.Broadcast(Subject, State)
```

<a id="sym-889195"></a>

## UPerformanceCaptureSubsystem::OnLiveLinkSubjectRemoved

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.cpp, строка 163 · function

```
void UPerformanceCaptureSubsystem::OnLiveLinkSubjectRemoved(FLiveLinkSubjectKey Subject) const
```

Передаёт управление OnPCapLiveLinkSubjectRemoved.Broadcast с аргументами Subject. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает OnPCapLiveLinkSubjectRemoved.Broadcast(Subject)
```

<a id="sym-889196"></a>

## UPerformanceCaptureSubsystem::OnLiveLinkSubjectAdded

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.cpp, строка 168 · function

```
void UPerformanceCaptureSubsystem::OnLiveLinkSubjectAdded(FLiveLinkSubjectKey Subject) const
```

Передаёт управление OnPCapLiveLinkSubjectAdded.Broadcast с аргументами Subject. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает OnPCapLiveLinkSubjectAdded.Broadcast(Subject)
```

<a id="sym-889197"></a>

## UPerformanceCaptureSubsystem::OnLiveLinkSubjectEnableChanged

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.cpp, строка 173 · function

```
void UPerformanceCaptureSubsystem::OnLiveLinkSubjectEnableChanged(FLiveLinkSubjectKey Subject,bool NewEnabled) const
```

Передаёт управление OnPCapLiveLinkSubjectEnableChanged.Broadcast с аргументами Subject, NewEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает OnPCapLiveLinkSubjectEnableChanged.Broadcast(Subject, NewEnabled)
```

<a id="sym-889198"></a>

## UPerformanceCaptureSubsystem::OnTimecodeProviderChanged

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.cpp, строка 178 · function

```
void UPerformanceCaptureSubsystem::OnTimecodeProviderChanged() const
```

Передаёт управление OnPCapTimecodeProviderChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 178–181

```
180 Вызывает OnPCapTimecodeProviderChanged.Broadcast()
```

<a id="sym-889199"></a>

## UPerformanceCaptureSubsystem::OnCustomTimestepProviderChanged

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.cpp, строка 183 · function

```
void UPerformanceCaptureSubsystem::OnCustomTimestepProviderChanged() const
```

Передаёт управление OnPCapCustomTimestepProviderChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 183–186

```
185 Вызывает OnPCapCustomTimestepProviderChanged.Broadcast()
```

<a id="sym-889200"></a>

## UPerformanceCaptureSubsystem::Initialize

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.h, строка 33 · prototype

```
void UPerformanceCaptureSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0890.md#sym-889182)

Комментарий исходника

```
~Begin UEditorSubsystem
```

<a id="sym-889201"></a>

## UPerformanceCaptureSubsystem::GetDatabaseHelper

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.h, строка 41 · function

```
UPerformanceCaptureDatabaseHelper * UPerformanceCaptureSubsystem::GetDatabaseHelper() const
```

AST · строки 41–44

```
43 Возвращает DatabaseHelper
```

<a id="sym-889202"></a>

## UPerformanceCaptureSubsystem::GetViewModelCollection

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.h, строка 51 · function

```
UMVVMViewModelCollectionObject * UPerformanceCaptureSubsystem::GetViewModelCollection() const
```

AST · строки 51–54

```
53 Возвращает ViewModelCollection
```

<a id="sym-889203"></a>

## UPerformanceCaptureSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.h, строка 61 · prototype

```
UPerformanceCaptureSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnPCapAssetRemoved,FAssetData,DeletedAsset)
```

Явное объявление · строки 61–61

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPCapAssetRemoved,FAssetData,DeletedAsset). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-889204"></a>

## UPerformanceCaptureSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.h, строка 69 · prototype

```
UPerformanceCaptureSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnPCapAssetRenamed,FAssetData,RenamedAsset,FString,OldName)
```

Явное объявление · строки 69–69

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPCapAssetRenamed,FAssetData,RenamedAsset,FString,OldName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-889205"></a>

## UPerformanceCaptureSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.h, строка 77 · prototype

```
UPerformanceCaptureSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnPCapAssetAdded,FAssetData,NewAsset)
```

Явное объявление · строки 77–77

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPCapAssetAdded,FAssetData,NewAsset). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-889206"></a>

## UPerformanceCaptureSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.h, строка 85 · prototype

```
UPerformanceCaptureSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnPCapActorModified,AActor *,Actor)
```

Явное объявление · строки 85–85

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPCapActorModified,AActor *,Actor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-889207"></a>

## UPerformanceCaptureSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.h, строка 93 · prototype

```
UPerformanceCaptureSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnPCapEditorUndo,bool,bSuccess)
```

Явное объявление · строки 93–93

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPCapEditorUndo,bool,bSuccess). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-889208"></a>

## UPerformanceCaptureSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.h, строка 101 · prototype

```
UPerformanceCaptureSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnPCapEditorRedo,bool,bSuccess)
```

Явное объявление · строки 101–101

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPCapEditorRedo,bool,bSuccess). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-889209"></a>

## UPerformanceCaptureSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.h, строка 109 · prototype

```
UPerformanceCaptureSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnPCapAssetEditorOpen,UObject *,Asset)
```

Явное объявление · строки 109–109

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPCapAssetEditorOpen,UObject *,Asset). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-889210"></a>

## UPerformanceCaptureSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.h, строка 117 · prototype

```
UPerformanceCaptureSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnPCapAssetEditorClose,UObject *,Asset)
```

Явное объявление · строки 117–117

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPCapAssetEditorClose,UObject *,Asset). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-889211"></a>

## UPerformanceCaptureSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.h, строка 125 · prototype

```
UPerformanceCaptureSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnPCapLiveLinkSubjectUpdate,FLiveLinkSubjectKey,Subject,ELiveLinkSubjectState,State)
```

Явное объявление · строки 125–125

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPCapLiveLinkSubjectUpdate,FLiveLinkSubjectKey,Subject,ELiveLinkSubjectState,State). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-889212"></a>

## UPerformanceCaptureSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.h, строка 133 · prototype

```
UPerformanceCaptureSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnPCapLiveLinkSubjectAdded,FLiveLinkSubjectKey,Subject)
```

Явное объявление · строки 133–133

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPCapLiveLinkSubjectAdded,FLiveLinkSubjectKey,Subject). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-889213"></a>

## UPerformanceCaptureSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.h, строка 141 · prototype

```
UPerformanceCaptureSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnPCapLiveLinkSubjectRemoved,FLiveLinkSubjectKey,Subject)
```

Явное объявление · строки 141–141

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPCapLiveLinkSubjectRemoved,FLiveLinkSubjectKey,Subject). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-889214"></a>

## UPerformanceCaptureSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.h, строка 149 · prototype

```
UPerformanceCaptureSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnPCapLiveLinkSubjectEnableChanged,FLiveLinkSubjectKey,Subject,bool,NewEnabled)
```

Явное объявление · строки 149–149

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPCapLiveLinkSubjectEnableChanged,FLiveLinkSubjectKey,Subject,bool,NewEnabled). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-889215"></a>

## UPerformanceCaptureSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.h, строка 157 · prototype

```
UPerformanceCaptureSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnPCapTimecodeProviderChanged)
```

Явное объявление · строки 157–157

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPCapTimecodeProviderChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-889216"></a>

## UPerformanceCaptureSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.h, строка 165 · prototype

```
UPerformanceCaptureSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnPCapCustomTimestepProviderChanged)
```

Явное объявление · строки 165–165

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPCapCustomTimestepProviderChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-889217"></a>

## UPerformanceCaptureSubsystem::OnEngineInitComplete

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.h, строка 174 · prototype

```
void UPerformanceCaptureSubsystem::OnEngineInitComplete()
```

[Разбор связанной реализации](symbols-0890.md#sym-889183)

<a id="sym-889218"></a>

## UPerformanceCaptureSubsystem::InitiateDatabaseHelper

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.h, строка 176 · prototype

```
void UPerformanceCaptureSubsystem::InitiateDatabaseHelper()
```

[Разбор связанной реализации](symbols-0890.md#sym-889184)

<a id="sym-889219"></a>

## UPerformanceCaptureSubsystem::InitiateViewModelCollection

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.h, строка 178 · prototype

```
void UPerformanceCaptureSubsystem::InitiateViewModelCollection()
```

[Разбор связанной реализации](symbols-0890.md#sym-889185)

<a id="sym-889220"></a>

## UPerformanceCaptureSubsystem::OnAssetRemoved

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.h, строка 194 · prototype

```
void UPerformanceCaptureSubsystem::OnAssetRemoved(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889186)

<a id="sym-889221"></a>

## UPerformanceCaptureSubsystem::OnAssetRenamed

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.h, строка 196 · prototype

```
void UPerformanceCaptureSubsystem::OnAssetRenamed(const FAssetData & InAssetData,const FString & NewName) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889187)

<a id="sym-889222"></a>

## UPerformanceCaptureSubsystem::OnAssetAdded

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.h, строка 198 · prototype

```
void UPerformanceCaptureSubsystem::OnAssetAdded(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889188)

<a id="sym-889223"></a>

## UPerformanceCaptureSubsystem::OnObjectPropertyChanged

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.h, строка 200 · prototype

```
void UPerformanceCaptureSubsystem::OnObjectPropertyChanged(UObject * Asset,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0890.md#sym-889189)

<a id="sym-889224"></a>

## UPerformanceCaptureSubsystem::OnEditorUndo

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.h, строка 202 · prototype

```
void UPerformanceCaptureSubsystem::OnEditorUndo(const FTransactionContext & TransactionContext,bool Succeeded) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889190)

<a id="sym-889225"></a>

## UPerformanceCaptureSubsystem::OnEditorRedo

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.h, строка 204 · prototype

```
void UPerformanceCaptureSubsystem::OnEditorRedo(const FTransactionContext & TransactionContext,bool Succeeded) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889191)

<a id="sym-889226"></a>

## UPerformanceCaptureSubsystem::OnAssetOpened

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.h, строка 206 · prototype

```
void UPerformanceCaptureSubsystem::OnAssetOpened(UObject * Object,IAssetEditorInstance * Instance) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889192)

<a id="sym-889227"></a>

## UPerformanceCaptureSubsystem::OnAssetClosed

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.h, строка 208 · prototype

```
void UPerformanceCaptureSubsystem::OnAssetClosed(UObject * Object,IAssetEditorInstance * Instance) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889193)

<a id="sym-889228"></a>

## UPerformanceCaptureSubsystem::OnLiveLinkSubjectUpdated

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.h, строка 210 · prototype

```
void UPerformanceCaptureSubsystem::OnLiveLinkSubjectUpdated(FLiveLinkSubjectKey Subject,ELiveLinkSubjectState State) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889194)

<a id="sym-889229"></a>

## UPerformanceCaptureSubsystem::OnLiveLinkSubjectAdded

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.h, строка 212 · prototype

```
void UPerformanceCaptureSubsystem::OnLiveLinkSubjectAdded(FLiveLinkSubjectKey Subject) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889196)

<a id="sym-889230"></a>

## UPerformanceCaptureSubsystem::OnLiveLinkSubjectRemoved

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.h, строка 214 · prototype

```
void UPerformanceCaptureSubsystem::OnLiveLinkSubjectRemoved(FLiveLinkSubjectKey Subject) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889195)

<a id="sym-889231"></a>

## UPerformanceCaptureSubsystem::OnLiveLinkSubjectEnableChanged

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.h, строка 216 · prototype

```
void UPerformanceCaptureSubsystem::OnLiveLinkSubjectEnableChanged(FLiveLinkSubjectKey Subject,bool NewEnabled) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889197)

<a id="sym-889232"></a>

## UPerformanceCaptureSubsystem::OnTimecodeProviderChanged

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.h, строка 218 · prototype

```
void UPerformanceCaptureSubsystem::OnTimecodeProviderChanged() const
```

[Разбор связанной реализации](symbols-0890.md#sym-889198)

<a id="sym-889233"></a>

## UPerformanceCaptureSubsystem::OnCustomTimestepProviderChanged

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapSubsystem.h, строка 220 · prototype

```
void UPerformanceCaptureSubsystem::OnCustomTimestepProviderChanged() const
```

[Разбор связанной реализации](symbols-0890.md#sym-889199)

<a id="sym-889234"></a>

## UPCapWorkflowCustomization::GetAllowedPanelWidgetClasses

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapWorkflowCustomization.cpp, строка 6 · function

```
TArray<UClass * > UPCapWorkflowCustomization::GetAllowedPanelWidgetClasses()
```

AST · строки 6–16

```
8 Объявляет — UPerformanceCaptureSettings* Settings = UPerformanceCaptureSettings::GetPerformanceCaptureSettings();
9 Объявляет — TArray<UClass*> AllowedClasses;
10 Вызывает AllowedClasses.Reserve(1)
11 Если (Settings != nullptr && !Settings->WorkflowPhaseUIBaseClass.IsNull())
13   Вызывает AllowedClasses.Emplace(Settings->WorkflowPhaseUIBaseClass.LoadSynchronous())
15 Возвращает AllowedClasses
```

<a id="sym-889235"></a>

## UPCapWorkflowCustomization::PostEditChangeProperty

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapWorkflowCustomization.cpp, строка 19 · function

```
void UPCapWorkflowCustomization::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 19–27

```
21 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
23 Если (PropertyChangedEvent.Property != nullptr)
25   Вызывает OnPCapCustomizationModified.Broadcast()
```

<a id="sym-889236"></a>

## UPCapWorkflowCustomization::DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapWorkflowCustomization.h, строка 56 · prototype

```
UPCapWorkflowCustomization::DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnPCapCustomizationModified)
```

Явное объявление · строки 56–56

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPCapCustomizationModified). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-889237"></a>

## UPCapWorkflowCustomization::PostEditChangeProperty

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapWorkflowCustomization.h, строка 62 · prototype

```
void UPCapWorkflowCustomization::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0890.md#sym-889235)

<a id="sym-889238"></a>

## UPCapWorkflowCustomization::GetAllowedPanelWidgetClasses

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PCapWorkflowCustomization.h, строка 69 · prototype

```
TArray<UClass * > UPCapWorkflowCustomization::GetAllowedPanelWidgetClasses()
```

[Разбор связанной реализации](symbols-0890.md#sym-889234)

<a id="sym-889239"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PerformanceCapture.cpp, строка 31 · prototype

```
DEFINE_LOG_CATEGORY(LogPCap)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-889240"></a>

## FPerformanceCaptureModule::StartupModule

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PerformanceCapture.cpp, строка 35 · function

```
void FPerformanceCaptureModule::StartupModule()
```

AST · строки 35–70

```
37 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
39   Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "PerformanceCapture", LOCTEXT("RuntimeSettingsName", "Performance Capture"), LOCTEXT("RuntimeSettingsDescription", "Performance Capture"), GetMutableDefault<UPerformanceCaptureSettings>())
42 Вызывает FPerformanceCaptureStyle::Initialize()
43 Вызывает FPerformanceCaptureStyle::ReloadTextures()
45 Вызывает FPerformanceCaptureCommands::Register()
47 Записывает в PluginCommands значение MakeShared<FUICommandList>()
49 Вызывает PluginCommands->MapAction( FPerformanceCaptureCommands::Get().OpenPluginWindow, FExecuteAction::CreateRaw(this, &FPerformanceCaptureModule::PluginButtonClicked), FCanExecuteAction())
54 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(PerformanceCapturePanelTabName, FOnSpawnTab::CreateRaw(this, &FPerformanceCaptureModule::OnSpawnMocapManager)) .SetDisplayName(NSLOCTEXT("PerformanceCapture", "MocapManagerTabTitle", "Mocap Manager")) .SetTooltipText(NSLOCTEXT("PerformanceCapture", "PerformanceCaptureTooltipText", "Open the Mocap Manager tab")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetLevelEditorVirtualProductionCategory()) .SetMenuType(ETabSpawnerMenuType::Enabled) .SetIcon(FSlateIcon(FPerformanceCaptureStyle::GetStyleSetName(), "PerformanceCapture.MocapManagerTabIcon", "PerformanceCapture.MocapManagerTabIcon.Small") )
62 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
63 Вызывает MessageLogModule.RegisterLogListing(MessageLogName, LOCTEXT("MessageLogPerformanceCaptureName", "PerformanceCapture"))
65 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
66 Вызывает AssetTools.RegisterAdvancedAssetCategory("VirtualProduction", LOCTEXT("VirtualProductionCategory", "Virtual Production"))
68 Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
69 Вызывает MainFrameModule.OnMainFrameCreationFinished().AddRaw(this, &FPerformanceCaptureModule::OnMainFrameCreationFinished)
```

<a id="sym-889241"></a>

## FPerformanceCaptureModule::ShutdownModule

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PerformanceCapture.cpp, строка 72 · function

```
void FPerformanceCaptureModule::ShutdownModule()
```

AST · строки 72–96

```
75 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
77   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "PerformanceCapture")
81 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(PerformanceCapturePanelTabName)
83 Если (IMainFrameModule* MainFrameModule = FModuleManager::GetModulePtr<IMainFrameModule>("MainFrame"))
85   Вызывает MainFrameModule->OnMainFrameCreationFinished().RemoveAll(this)
88 Вызывает UToolMenus::UnRegisterStartupCallback(this)
90 Вызывает UToolMenus::UnregisterOwner(this)
92 Вызывает FPerformanceCaptureStyle::Shutdown()
94 Вызывает FPerformanceCaptureCommands::Unregister()
```

<a id="sym-889242"></a>

## FPerformanceCaptureModule::OnMainFrameCreationFinished

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PerformanceCapture.cpp, строка 98 · function

```
void FPerformanceCaptureModule::OnMainFrameCreationFinished(TSharedPtr<SWindow> InRootWindow,bool bIsNewProjectWindow)
```

Выполняет присваивание bEditorStartupInProgress из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–101

```
100 Записывает в bEditorStartupInProgress значение false
```

<a id="sym-889243"></a>

## FPerformanceCaptureModule::OnSpawnMocapManager

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PerformanceCapture.cpp, строка 103 · function

```
TSharedRef<SDockTab> FPerformanceCaptureModule::OnSpawnMocapManager(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 103–154

```
105 Объявляет — const UPerformanceCaptureSettings* Settings = GetDefault<UPerformanceCaptureSettings>();
107 Если (Settings)
109   Объявляет — const bool bWidgetLoaded = Settings->MocapManagerUI.IsValid();
112   Если (FEngineAnalytics::IsAvailable())
114     Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
115     Вызывает Attributes.Reserve(3)
116     Вызывает Attributes.Emplace(TEXT("Action"), TEXT("MocapManagerTabSpawned"))
117     Вызывает Attributes.Emplace(TEXT("Trigger"), bEditorStartupInProgress ? TEXT("LayoutRestore") : TEXT("UserInvoked"))
118     Вызывает Attributes.Emplace(TEXT("WidgetLoaded"), bWidgetLoaded)
119     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.PerformanceCapture"), Attributes)
122   Если (bWidgetLoaded)
124     Объявляет — UEditorUtilityWidgetBlueprint* MocapManagerEW = LoadObject<UEditorUtilityWidgetBlueprint>(nullptr, *Settings->MocapManagerUI.ToString(), nullptr, LOAD_None, nullptr);
126     Объявляет — TSharedRef<SDockTab> TabWidget = MocapManagerEW->SpawnEditorUITab(SpawnTabArgs);
128     Возвращает TabWidget
134 Объявляет — FText WidgetText = FText::Format( LOCTEXT("WindowWidgetText", "Performance Capture Project settings missing a valid UI Widget"), FText::FromString(TEXT("FPerformanceCaptureModule::OnSpawnMocapManager")), FText::FromString(TEXT("PerformanceCapture.cpp")) );
140 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ // Put your tab content here! SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(WidgetText) ] ]
```

<a id="sym-889244"></a>

## FPerformanceCaptureModule::PluginButtonClicked

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PerformanceCapture.cpp, строка 156 · function

```
void FPerformanceCaptureModule::PluginButtonClicked()
```

AST · строки 156–159

```
158 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(PerformanceCapturePanelTabName)
```

<a id="sym-889245"></a>

## FPerformanceCaptureCommands::RegisterCommands

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PerformanceCaptureCommands.cpp, строка 7 · function

```
void FPerformanceCaptureCommands::RegisterCommands()
```

AST · строки 7–10

```
9 Вызывает UI_COMMAND(OpenPluginWindow, "Mocap Manager", "Open Mocap Manager", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-889246"></a>

## FPerformanceCaptureStyle::Initialize

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PerformanceCaptureStyle.cpp, строка 16 · function

```
void FPerformanceCaptureStyle::Initialize()
```

AST · строки 16–23

```
18 Если (!StyleInstance.IsValid())
20   Записывает в StyleInstance значение Create()
21   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-889247"></a>

## FPerformanceCaptureStyle::Shutdown

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PerformanceCaptureStyle.cpp, строка 25 · function

```
void FPerformanceCaptureStyle::Shutdown()
```

AST · строки 25–30

```
27 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
28 Вызывает ensure(StyleInstance.IsUnique())
29 Вызывает StyleInstance.Reset()
```

<a id="sym-889248"></a>

## FPerformanceCaptureStyle::GetStyleSetName

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PerformanceCaptureStyle.cpp, строка 32 · function

```
FName FPerformanceCaptureStyle::GetStyleSetName()
```

AST · строки 32–36

```
34 Объявляет — static FName StyleSetName(TEXT("PerformanceCaptureStyle"));
35 Возвращает StyleSetName
```

<a id="sym-889249"></a>

## FPerformanceCaptureStyle::Create

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PerformanceCaptureStyle.cpp, строка 42 · function

```
TSharedRef<FSlateStyleSet> FPerformanceCaptureStyle::Create()
```

AST · строки 42–80

```
44 Объявляет — TSharedRef< FSlateStyleSet > Style = MakeShareable(new FSlateStyleSet("PerformanceCaptureStyle"));
45 Вызывает Style->SetContentRoot(IPluginManager::Get().FindPlugin("PerformanceCaptureWorkflow")->GetBaseDir() / TEXT("Resources"))
49 Вызывает Style->Set("PerformanceCapture.OpenPluginWindow", new IMAGE_BRUSH_SVG(TEXT("ButtonIcon"), Icon20x20))
51 Вызывает Style->Set("PerformanceCapture.MocapManagerTabIcon", new IMAGE_BRUSH_SVG(TEXT("ButtonIcon"), Icon20x20))
53 Вызывает Style->Set("PerformanceCapture.MocapManagerTabIcon.Small", new IMAGE_BRUSH_SVG(TEXT("ButtonIcon"), Icon16x16))
55 Вызывает Style->Set("ClassThumbnail.PCapDataTable", new IMAGE_BRUSH_SVG(TEXT("DataTableThumbnail"), Icon64x64))
57 Вызывает Style->Set("ClassIcon.PCapDataTable", new IMAGE_BRUSH_SVG(TEXT("DataTableIcon"), Icon16x16))
59 Вызывает Style->Set("ClassThumbnail.PCapPerformerDataAsset", new IMAGE_BRUSH_SVG(TEXT("PerformerDataAsset"), Icon64x64))
61 Вызывает Style->Set("ClassIcon.PCapPerformerDataAsset", new IMAGE_BRUSH_SVG(TEXT("PerformerDataAsset"), Icon16x16))
63 Вызывает Style->Set("ClassThumbnail.PCapCharacterDataAsset", new IMAGE_BRUSH_SVG(TEXT("CharacterDataAsset"), Icon64x64))
65 Вызывает Style->Set("ClassIcon.PCapCharacterDataAsset", new IMAGE_BRUSH_SVG(TEXT("CharacterDataAsset"), Icon16x16))
67 Вызывает Style->Set("ClassThumbnail.PCapPropDataAsset", new IMAGE_BRUSH_SVG(TEXT("PropDataAsset"), Icon64x64))
69 Вызывает Style->Set("ClassIcon.PCapPropDataAsset", new IMAGE_BRUSH_SVG(TEXT("PropDataAsset"), Icon16x16))
71 Вызывает Style->Set("ClassThumbnail.PCapSessionTemplate", new IMAGE_BRUSH_SVG(TEXT("PcapSessionTemplate_64"), Icon64x64))
73 Вызывает Style->Set("ClassIcon.PCapSessionTemplate", new IMAGE_BRUSH_SVG(TEXT("PcapSessionTemplate_16"), Icon16x16))
75 Вызывает Style->Set("ClassThumbnail.PCapWorkflowCustomization", new IMAGE_BRUSH_SVG(TEXT("WorkflowIcon"), Icon64x64))
77 Вызывает Style->Set("ClassIcon.PCapWorkflowCustomization", new IMAGE_BRUSH_SVG(TEXT("WorkflowIcon"), Icon16x16))
79 Возвращает Style
```

<a id="sym-889250"></a>

## FPerformanceCaptureStyle::ReloadTextures

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PerformanceCaptureStyle.cpp, строка 82 · function

```
void FPerformanceCaptureStyle::ReloadTextures()
```

AST · строки 82–88

```
84 Если (FSlateApplication::IsInitialized())
86   Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-889251"></a>

## FPerformanceCaptureStyle::Get

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/PerformanceCaptureStyle.cpp, строка 90 · function

```
const ISlateStyle & FPerformanceCaptureStyle::Get()
```

Границы Ctags · строки 90–93

```
92 Возвращает *StyleInstance
```

<a id="sym-889252"></a>

## UPCapBoneVisualiser::UPCapBoneVisualiser

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/Visualizers/PCapBoneVisualizer.cpp, строка 13 · function

```
UPCapBoneVisualiser::UPCapBoneVisualiser(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–22

```
15 Записывает в PrimaryComponentTick.bCanEverTick значение true
16 Записывает в bTickInEditor значение true
17 Записывает в VisualizationType значение EBoneVisualType::Joint
18 Записывает в Color значение FLinearColor(0.5,0.5,0.5,1.0)
19 Вызывает UPrimitiveComponent::SetCollisionEnabled(ECollisionEnabled::NoCollision)
20 Записывает в bAlwaysCreatePhysicsState значение false
21 Вызывает SetCastShadow(false)
```

<a id="sym-889253"></a>

## UPCapBoneVisualiser::OnRegister

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/Visualizers/PCapBoneVisualizer.cpp, строка 24 · function

```
void UPCapBoneVisualiser::OnRegister()
```

AST · строки 24–54

```
26 Вызывает Super::OnRegister()
28 Объявляет — AActor* OwnerActor = GetOwner();
30 Если (OwnerActor)
32   Записывает в SkinnedMeshComponent значение OwnerActor->GetComponentByClass<USkinnedMeshComponent>()
35 Вызывает ClearInstances()
37 Если (SkinnedMeshComponent)
39   Объявляет — TArray<FTransform> BoneTransforms = GetBoneTransforms(SkinnedMeshComponent);
40   Вызывает AddInstances(BoneTransforms, false, true, false)
42   Если (!DynamicMaterial)
44     Объявляет — UMaterialInterface* BaseMaterial = GetMaterial(0);
45     Если (BaseMaterial)
47       Записывает в DynamicMaterial значение CreateDynamicMaterialInstance(0, BaseMaterial, TEXT("MaterialInstance"))
48       Вызывает SetMaterial(0, DynamicMaterial)
49       Вызывает DynamicMaterial->ClearParameterValues()
50       Вызывает DynamicMaterial->SetVectorParameterValue(FName(TEXT("Color")), Color)
```

<a id="sym-889254"></a>

## UPCapBoneVisualiser::OnUnregister

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/Visualizers/PCapBoneVisualizer.cpp, строка 56 · function

```
void UPCapBoneVisualiser::OnUnregister()
```

AST · строки 56–61

```
58 Вызывает Super::OnUnregister()
60 Вызывает ClearInstances()
```

<a id="sym-889255"></a>

## UPCapBoneVisualiser::TickComponent

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/Visualizers/PCapBoneVisualizer.cpp, строка 63 · function

```
void UPCapBoneVisualiser::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 63–86

```
65 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
67 Если (SkinnedMeshComponent)
69   Выбор ветви — switch (VisualizationType)
71     Ветка EBoneVisualType::Bone
73       Вызывает BatchUpdateInstancesTransforms(0, GetBoneTransforms(SkinnedMeshComponent), true, true, false)
75       Выходит из ближайшего цикла или switch — break;
76     Ветка EBoneVisualType::Joint
78       Вызывает BatchUpdateInstancesTransforms(0, GetJointTransforms(SkinnedMeshComponent), true, true, false)
81       Выходит из ближайшего цикла или switch — break;
82     Ветка default
83       Вызывает checkNoEntry()
```

<a id="sym-889256"></a>

## UPCapBoneVisualiser::GetJointTransforms

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/Visualizers/PCapBoneVisualizer.cpp, строка 88 · function

```
TArray<FTransform> UPCapBoneVisualiser::GetJointTransforms(USkinnedMeshComponent * InSkinnedMeshComponent) const
```

AST · строки 88–103

```
90 Объявляет — TArray<FTransform> FoundTransforms;
92 Если (InSkinnedMeshComponent)
94   Объявляет — FTransform BoneTransform;
96   Цикл — for (int32 i = 0; i < InSkinnedMeshComponent->GetNumBones(); i++ )
98     Записывает в BoneTransform значение InSkinnedMeshComponent->GetBoneTransform(InSkinnedMeshComponent->GetBoneName(i))
99     Вызывает FoundTransforms.Add(BoneTransform)
102 Возвращает FoundTransforms
```

<a id="sym-889257"></a>

## UPCapBoneVisualiser::GetBoneTransforms

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/Visualizers/PCapBoneVisualizer.cpp, строка 105 · function

```
TArray<FTransform> UPCapBoneVisualiser::GetBoneTransforms(USkinnedMeshComponent * InSkinnedMeshComponent) const
```

AST · строки 105–127

```
107 Объявляет — TArray<FTransform> FoundTransforms;
108 Если (InSkinnedMeshComponent)
110   Объявляет — FTransform BoneTransform;
111   Объявляет — FTransform ParentBoneTransform;
112   Объявляет — double BoneLength;
113   Объявляет — FVector Aim = FVector( 0, 0, 1);
115   Цикл — for (int32 i = 0; i < InSkinnedMeshComponent->GetNumBones(); i++ )
117     Записывает в BoneTransform значение InSkinnedMeshComponent->GetBoneTransform(InSkinnedMeshComponent->GetBoneName(i))
118     Записывает в ParentBoneTransform значение InSkinnedMeshComponent->GetBoneTransform(InSkinnedMeshComponent->GetParentBone(InSkinnedMeshComponent->GetBoneName(i)))
119     Записывает в BoneLength значение FVector::Distance(BoneTransform.GetLocation(), ParentBoneTransform.GetLocation())
120     Вызывает BoneTransform.SetScale3D(FVector(1, 1, BoneLength))
121     Объявляет — FQuat DiffRotation = AnimationCore::SolveAim(BoneTransform, ParentBoneTransform.GetLocation(), Aim.GetSafeNormal(), false, FVector(1, 1, 1), float(0));
122     Вызывает BoneTransform.SetRotation(DiffRotation)
123     Вызывает FoundTransforms.Add(BoneTransform)
126 Возвращает FoundTransforms
```

<a id="sym-889258"></a>

## UPCapBoneVisualiser::UpdateColor

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/Visualizers/PCapBoneVisualizer.cpp, строка 129 · function

```
void UPCapBoneVisualiser::UpdateColor(FLinearColor NewColor)
```

AST · строки 129–136

```
131 Записывает в Color значение NewColor
132 Если (DynamicMaterial)
134   Вызывает DynamicMaterial->SetVectorParameterValue(FName(TEXT("Color")), Color)
```

<a id="sym-889259"></a>

## UPCapBoneVisualiser::PostEditChangeProperty

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/Visualizers/PCapBoneVisualizer.cpp, строка 138 · function

```
void UPCapBoneVisualiser::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 138–149

```
140 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
142 Если (PropertyChangedEvent.Property != nullptr)
144   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UPCapBoneVisualiser, Color))
146     Вызывает UpdateColor(Color)
```

<a id="sym-889260"></a>

## UPCapBoneVisualiser::UPCapBoneVisualiser

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/Visualizers/PCapBoneVisualizer.h, строка 27 · prototype

```
UPCapBoneVisualiser::UPCapBoneVisualiser(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0890.md#sym-889252)

Комментарий исходника

```
Sets default values for this component's properties
```

<a id="sym-889261"></a>

## UPCapBoneVisualiser::TickComponent

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/Visualizers/PCapBoneVisualizer.h, строка 30 · prototype

```
void UPCapBoneVisualiser::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0890.md#sym-889255)

Комментарий исходника

```
Called every frame
```

<a id="sym-889262"></a>

## UPCapBoneVisualiser::GetJointTransforms

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/Visualizers/PCapBoneVisualizer.h, строка 33 · prototype

```
TArray<FTransform> UPCapBoneVisualiser::GetJointTransforms(USkinnedMeshComponent * InSkinnedMeshComponent) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889256)

Комментарий исходника

```
Get all the transforms from the Skinned Mesh component.
```

<a id="sym-889263"></a>

## UPCapBoneVisualiser::GetBoneTransforms

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/Visualizers/PCapBoneVisualizer.h, строка 36 · prototype

```
TArray<FTransform> UPCapBoneVisualiser::GetBoneTransforms(USkinnedMeshComponent * InSkinnedMeshComponent) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889257)

Комментарий исходника

```
Get all the bones' transforms for drawing a joint (point to point mesh).
```

<a id="sym-889264"></a>

## UPCapBoneVisualiser::UpdateColor

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/Visualizers/PCapBoneVisualizer.h, строка 55 · prototype

```
void UPCapBoneVisualiser::UpdateColor(FLinearColor NewColor)
```

[Разбор связанной реализации](symbols-0890.md#sym-889258)

Комментарий исходника

```
Update the color for this bone visaulizer.
@param NewColor New color to apply in the material.
```

<a id="sym-889265"></a>

## UPCapBoneVisualiser::PostEditChangeProperty

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/Visualizers/PCapBoneVisualizer.h, строка 59 · prototype

```
void UPCapBoneVisualiser::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0890.md#sym-889259)

<a id="sym-889266"></a>

## UPCapBoneVisualiser::OnRegister

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/Visualizers/PCapBoneVisualizer.h, строка 64 · prototype

```
void UPCapBoneVisualiser::OnRegister()
```

[Разбор связанной реализации](symbols-0890.md#sym-889253)

<a id="sym-889267"></a>

## UPCapBoneVisualiser::OnUnregister

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Private/Visualizers/PCapBoneVisualizer.h, строка 65 · prototype

```
void UPCapBoneVisualiser::OnUnregister()
```

[Разбор связанной реализации](symbols-0890.md#sym-889254)

<a id="sym-889268"></a>

## UPCapMVVMResolver::CreateInstance

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Public/PCapMVVMResolver.h, строка 20 · prototype

```
UObject * UPCapMVVMResolver::CreateInstance(const UClass * ExpectedType,const UUserWidget * UserWidget,const UMVVMView * View) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889133)

<a id="sym-889269"></a>

## UPCapViewmodel::Initialize

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Public/PCapViewmodel.h, строка 20 · prototype

```
void UPCapViewmodel::Initialize()
```

Явное объявление · строки 20–20

```
20 Объявляет событие UPCapViewmodel::Initialize для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-889270"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Public/PerformanceCapture.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPCap,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-889271"></a>

## FPerformanceCaptureModule::StartupModule

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Public/PerformanceCapture.h, строка 19 · prototype

```
void FPerformanceCaptureModule::StartupModule()
```

[Разбор связанной реализации](symbols-0890.md#sym-889240)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-889272"></a>

## FPerformanceCaptureModule::ShutdownModule

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Public/PerformanceCapture.h, строка 20 · prototype

```
void FPerformanceCaptureModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0890.md#sym-889241)

<a id="sym-889273"></a>

## FPerformanceCaptureModule::PluginButtonClicked

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Public/PerformanceCapture.h, строка 23 · prototype

```
void FPerformanceCaptureModule::PluginButtonClicked()
```

[Разбор связанной реализации](symbols-0890.md#sym-889244)

Комментарий исходника

```
This function will be bound to Command (by default it will bring up plugin window)
```

<a id="sym-889274"></a>

## FPerformanceCaptureModule::OnSpawnMocapManager

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Public/PerformanceCapture.h, строка 29 · prototype

```
TSharedRef<class SDockTab> FPerformanceCaptureModule::OnSpawnMocapManager(const class FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0890.md#sym-889243)

<a id="sym-889275"></a>

## FPerformanceCaptureModule::OnMainFrameCreationFinished

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Public/PerformanceCapture.h, строка 31 · prototype

```
void FPerformanceCaptureModule::OnMainFrameCreationFinished(TSharedPtr<class SWindow> InRootWindow,bool bIsNewProjectWindow)
```

[Разбор связанной реализации](symbols-0890.md#sym-889242)

<a id="sym-889276"></a>

## FPerformanceCaptureCommands::FPerformanceCaptureCommands

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Public/PerformanceCaptureCommands.h, строка 13 · function

```
FPerformanceCaptureCommands::FPerformanceCaptureCommands()
```

AST · строки 13–16

```
14 Инициализирует — : TCommands<FPerformanceCaptureCommands>(TEXT("PerformanceCapture"), NSLOCTEXT("Contexts", "PerformanceCapture", "PerformanceCaptureWorkflow Plugin"), NAME_None, FPerformanceCaptureStyle::GetStyleSetName())
15 Пустое тело функции.
```

<a id="sym-889277"></a>

## FPerformanceCaptureCommands::RegisterCommands

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Public/PerformanceCaptureCommands.h, строка 19 · prototype

```
void FPerformanceCaptureCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0890.md#sym-889245)

Комментарий исходника

```
TCommands<> interface
```

<a id="sym-889278"></a>

## FPerformanceCaptureStyle::Initialize

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Public/PerformanceCaptureStyle.h, строка 16 · prototype

```
void FPerformanceCaptureStyle::Initialize()
```

[Разбор связанной реализации](symbols-0890.md#sym-889246)

<a id="sym-889279"></a>

## FPerformanceCaptureStyle::Shutdown

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Public/PerformanceCaptureStyle.h, строка 18 · prototype

```
void FPerformanceCaptureStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0890.md#sym-889247)

<a id="sym-889280"></a>

## FPerformanceCaptureStyle::ReloadTextures

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Public/PerformanceCaptureStyle.h, строка 21 · prototype

```
void FPerformanceCaptureStyle::ReloadTextures()
```

[Разбор связанной реализации](symbols-0890.md#sym-889250)

Комментарий исходника

```
reloads textures used by slate renderer
```

<a id="sym-889281"></a>

## FPerformanceCaptureStyle::Get

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Public/PerformanceCaptureStyle.h, строка 24 · prototype

```
const ISlateStyle & FPerformanceCaptureStyle::Get()
```

[Разбор связанной реализации](symbols-0890.md#sym-889251)

Комментарий исходника

```
@return The Slate style set for the editor
```

<a id="sym-889282"></a>

## FPerformanceCaptureStyle::GetStyleSetName

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Public/PerformanceCaptureStyle.h, строка 26 · prototype

```
FName FPerformanceCaptureStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0890.md#sym-889248)

<a id="sym-889283"></a>

## FPerformanceCaptureStyle::Create

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflow/Public/PerformanceCaptureStyle.h, строка 33 · prototype

```
TSharedRef<class FSlateStyleSet> FPerformanceCaptureStyle::Create()
```

[Разбор связанной реализации](symbols-0890.md#sym-889249)

<a id="sym-889284"></a>

## FAnimNode_LiveLinkProp::FAnimNode_LiveLinkProp

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/AnimNode_LiveLinkProp.cpp, строка 15 · function

```
FAnimNode_LiveLinkProp::FAnimNode_LiveLinkProp()
```

AST · строки 15–19

```
16 Инициализирует — : LiveLinkClient_AnyThread(nullptr) , CachedDeltaTime(0.0f)
18 Пустое тело функции.
```

<a id="sym-889285"></a>

## FAnimNode_LiveLinkProp::BuildPoseFromAnimData

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/AnimNode_LiveLinkProp.cpp, строка 21 · function

```
void FAnimNode_LiveLinkProp::BuildPoseFromAnimData(const FLiveLinkSubjectFrameData & LiveLinkData,FPoseContext & Output)
```

AST · строки 21–58

```
23 Объявляет — const FLiveLinkSkeletonStaticData* SkeletonData = LiveLinkData.StaticData.Cast<FLiveLinkSkeletonStaticData>();
24 Объявляет — const FLiveLinkAnimationFrameData* FrameData = LiveLinkData.FrameData.Cast<FLiveLinkAnimationFrameData>();
25 Вызывает check(SkeletonData)
26 Вызывает check(FrameData)
29 Объявляет — const TArray<FName>& SourceBoneNames = SkeletonData->GetBoneNames();
31 Если (SkeletonData->BoneNames.Num() == FrameData->Transforms.Num())
34   Цикл — for (int32 i = 0; i < SourceBoneNames.Num(); ++i)
36     Объявляет — FName BoneName = SourceBoneNames[i];
38     Объявляет — FTransform LiveLinkTransform = FrameData->Transforms[i];
39     Вызывает LiveLinkTransform.SetLocation(FrameData->Transforms[i].GetLocation() * GlobalScale)
41     Объявляет — FTransform BoneTransform = OffsetTransform * LiveLinkTransform ;
43     Вызывает BoneTransform.SetLocation(BoneTransform.GetLocation() + DynamicConstraintOffset)
45     Объявляет — int32 MeshIndex = Output.Pose.GetBoneContainer().GetPoseBoneIndexForBoneName(BoneName);
46     Если (MeshIndex != INDEX_NONE)
48       Объявляет — FCompactPoseBoneIndex CompactPoseBoneIndex = Output.Pose.GetBoneContainer().MakeCompactPoseIndex(FMeshPoseBoneIndex(MeshIndex));
49       Если (CompactPoseBoneIndex != INDEX_NONE)
51         Записывает в Output.Pose[CompactPoseBoneIndex] значение BoneTransform
57 Записывает в CachedDeltaTime значение 0.0f
```

<a id="sym-889286"></a>

## FAnimNode_LiveLinkProp::Initialize_AnyThread

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/AnimNode_LiveLinkProp.cpp, строка 60 · function

```
void FAnimNode_LiveLinkProp::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST · строки 60–68

```
62 Вызывает InputPose.Initialize(Context)
64 Если (CachedLiveLinkFrameData.IsValid() == false)
66   Записывает в CachedLiveLinkFrameData значение MakeShared<FLiveLinkSubjectFrameData>()
```

<a id="sym-889287"></a>

## FAnimNode_LiveLinkProp::PreUpdate

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/AnimNode_LiveLinkProp.cpp, строка 70 · function

```
void FAnimNode_LiveLinkProp::PreUpdate(const UAnimInstance * InAnimInstance)
```

AST · строки 70–79

```
72 Объявляет — ILiveLinkClient* ThisFrameClient = nullptr;
73 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
74 Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
76   Записывает в ThisFrameClient значение &IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName)
78 Записывает в LiveLinkClient_AnyThread значение ThisFrameClient
```

<a id="sym-889288"></a>

## FAnimNode_LiveLinkProp::Update_AnyThread

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/AnimNode_LiveLinkProp.cpp, строка 81 · function

```
void FAnimNode_LiveLinkProp::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST · строки 81–90

```
83 Вызывает InputPose.Update(Context)
85 Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
87 Обновляет CachedDeltaTime операцией += с Context.GetDeltaTime()
89 Вызывает TRACE_ANIM_NODE_VALUE(Context, TEXT("SubjectName"), LiveLinkSubjectName.Name)
```

<a id="sym-889289"></a>

## FAnimNode_LiveLinkProp::Evaluate_AnyThread

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/AnimNode_LiveLinkProp.cpp, строка 92 · function

```
void FAnimNode_LiveLinkProp::Evaluate_AnyThread(FPoseContext & Output)
```

AST · строки 92–134

```
94 Вызывает InputPose.Evaluate(Output)
96 Если (!LiveLinkClient_AnyThread)
98   Завершает вызов без значения
101 Объявляет — FLiveLinkSubjectFrameData SubjectFrameData;
103 Если (bDoLiveLinkEvaluation)
106   Записывает в CachedEvaluatedRole значение nullptr
108   Объявляет — TSubclassOf<ULiveLinkRole> SubjectRole = LiveLinkClient_AnyThread->GetSubjectRole_AnyThread(LiveLinkSubjectName);
109   Если (SubjectRole)
111     Если (LiveLinkClient_AnyThread->DoesSubjectSupportsRole_AnyThread(LiveLinkSubjectName, ULiveLinkAnimationRole::StaticClass()))
114       Если (LiveLinkClient_AnyThread->EvaluateFrame_AnyThread(LiveLinkSubjectName, ULiveLinkAnimationRole::StaticClass(), SubjectFrameData))
116         Вызывает BuildPoseFromAnimData(SubjectFrameData, Output)
117         Записывает в CachedEvaluatedRole значение ULiveLinkAnimationRole::StaticClass()
120     Записывает в CachedLiveLinkFrameData->StaticData значение MoveTemp(SubjectFrameData.StaticData)
121     Записывает в CachedLiveLinkFrameData->FrameData значение MoveTemp(SubjectFrameData.FrameData)
124 Иначе
126   Если (CachedLiveLinkFrameData && CachedEvaluatedRole)
128     Если (CachedEvaluatedRole == ULiveLinkAnimationRole::StaticClass())
130       Вызывает BuildPoseFromAnimData(*CachedLiveLinkFrameData, Output)
```

<a id="sym-889290"></a>

## FAnimNode_LiveLinkProp::CacheBones_AnyThread

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/AnimNode_LiveLinkProp.cpp, строка 136 · function

```
void FAnimNode_LiveLinkProp::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST · строки 136–140

```
138 Вызывает Super::CacheBones_AnyThread(Context)
139 Вызывает InputPose.CacheBones(Context)
```

<a id="sym-889291"></a>

## FAnimNode_LiveLinkProp::GatherDebugData

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/AnimNode_LiveLinkProp.cpp, строка 142 · function

```
void FAnimNode_LiveLinkProp::GatherDebugData(FNodeDebugData & DebugData)
```

AST · строки 142–148

```
144 Объявляет — FString DebugLine = FString::Printf(TEXT("LiveLink Prop - SubjectName: %s"), *LiveLinkSubjectName.ToString());
146 Вызывает DebugData.AddDebugItem(DebugLine)
147 Вызывает InputPose.GatherDebugData(DebugData)
```

<a id="sym-889292"></a>

## FAnimNode_LiveLinkProp::FAnimNode_LiveLinkProp

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/AnimNode_LiveLinkProp.h, строка 51 · prototype

```
FAnimNode_LiveLinkProp::FAnimNode_LiveLinkProp()
```

[Разбор связанной реализации](symbols-0890.md#sym-889284)

<a id="sym-889293"></a>

## FAnimNode_LiveLinkProp::Initialize_AnyThread

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/AnimNode_LiveLinkProp.h, строка 54 · prototype

```
void FAnimNode_LiveLinkProp::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-0890.md#sym-889286)

Комментарий исходника

```
~ FAnimNode_Base interface
```

<a id="sym-889294"></a>

## FAnimNode_LiveLinkProp::PreUpdate

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/AnimNode_LiveLinkProp.h, строка 55 · prototype

```
void FAnimNode_LiveLinkProp::PreUpdate(const UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-0890.md#sym-889287)

<a id="sym-889295"></a>

## FAnimNode_LiveLinkProp::Update_AnyThread

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/AnimNode_LiveLinkProp.h, строка 56 · prototype

```
void FAnimNode_LiveLinkProp::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0890.md#sym-889288)

<a id="sym-889296"></a>

## FAnimNode_LiveLinkProp::Evaluate_AnyThread

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/AnimNode_LiveLinkProp.h, строка 57 · prototype

```
void FAnimNode_LiveLinkProp::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-0890.md#sym-889289)

<a id="sym-889297"></a>

## FAnimNode_LiveLinkProp::CacheBones_AnyThread

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/AnimNode_LiveLinkProp.h, строка 58 · prototype

```
void FAnimNode_LiveLinkProp::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-0890.md#sym-889290)

<a id="sym-889298"></a>

## FAnimNode_LiveLinkProp::GatherDebugData

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/AnimNode_LiveLinkProp.h, строка 59 · prototype

```
void FAnimNode_LiveLinkProp::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-0890.md#sym-889291)

<a id="sym-889299"></a>

## FAnimNode_LiveLinkProp::HasPreUpdate

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/AnimNode_LiveLinkProp.h, строка 60 · function

```
bool FAnimNode_LiveLinkProp::HasPreUpdate() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–60

```
60 Возвращает true
```

<a id="sym-889300"></a>

## FAnimNode_LiveLinkProp::BuildPoseFromAnimData

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/AnimNode_LiveLinkProp.h, строка 65 · prototype

```
void FAnimNode_LiveLinkProp::BuildPoseFromAnimData(const FLiveLinkSubjectFrameData & LiveLinkData,FPoseContext & Output)
```

[Разбор связанной реализации](symbols-0890.md#sym-889285)

<a id="sym-889301"></a>

## UPCapPropComponent::UPCapPropComponent

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropComponent.cpp, строка 22 · function

```
UPCapPropComponent::UPCapPropComponent()
```

AST · строки 22–29

```
23 Инициализирует — : bIsDirty(true)
25 Записывает в PrimaryComponentTick.bCanEverTick значение true
26 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение true
27 Записывает в PrimaryComponentTick.TickGroup значение ETickingGroup::TG_PrePhysics
28 Записывает в bTickInEditor значение true
```

<a id="sym-889302"></a>

## UPCapPropComponent::~UPCapPropComponent

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropComponent.cpp, строка 31 · function

```
UPCapPropComponent::~UPCapPropComponent()
```

AST · строки 31–34

```
32 Пустое тело функции.
```

<a id="sym-889303"></a>

## UPCapPropComponent::GetControlledComponent

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropComponent.cpp, строка 36 · function

```
USceneComponent * UPCapPropComponent::GetControlledComponent() const
```

AST · строки 36–44

```
38 Если (ControlledComponent.GetComponent(GetOwner()))
40   Возвращает Cast<USceneComponent>(ControlledComponent.GetComponent(GetOwner()))
43 Возвращает nullptr
```

<a id="sym-889304"></a>

## UPCapPropComponent::SetControlledComponent

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropComponent.cpp, строка 46 · function

```
void UPCapPropComponent::SetControlledComponent(USceneComponent * InComponent)
```

AST · строки 46–53

```
49 Если (InComponent->GetOwner() == this->GetOwner())
51   Записывает в ControlledComponent.OverrideComponent значение InComponent
```

<a id="sym-889305"></a>

## UPCapPropComponent::SetLiveLinkSubject

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropComponent.cpp, строка 55 · function

```
void UPCapPropComponent::SetLiveLinkSubject(FLiveLinkSubjectName Subject)
```

AST · строки 55–61

```
57 Записывает в SubjectName значение Subject
60 Вызывает InitiateAnimation()
```

<a id="sym-889306"></a>

## UPCapPropComponent::GetLiveLinkSubject

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropComponent.cpp, строка 63 · function

```
FLiveLinkSubjectName UPCapPropComponent::GetLiveLinkSubject() const
```

AST · строки 63–66

```
65 Возвращает SubjectName
```

<a id="sym-889307"></a>

## UPCapPropComponent::SetEvaluateLiveLinkData

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropComponent.cpp, строка 68 · function

```
void UPCapPropComponent::SetEvaluateLiveLinkData(bool bEvaluate)
```

AST · строки 68–83

```
70 Записывает в bEvaluateLiveLink значение bEvaluate
73 Объявляет — USkeletalMeshComponent* ControlledMesh = Cast<USkeletalMeshComponent>(ControlledComponent.GetComponent(GetOwner()));
74 Если (IsValid(ControlledMesh))
76   Объявляет — UPCapPropLiveLinkAnimInstance* LiveLinkAnimInstance = Cast<UPCapPropLiveLinkAnimInstance>( ControlledMesh->GetAnimInstance());
78   Если (LiveLinkAnimInstance)
80     Вызывает LiveLinkAnimInstance->EnableLiveLinkEvaluation(bEvaluateLiveLink)
```

<a id="sym-889308"></a>

## UPCapPropComponent::GetEvaluateLiveLinkData

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropComponent.cpp, строка 85 · function

```
bool UPCapPropComponent::GetEvaluateLiveLinkData()
```

AST · строки 85–88

```
87 Возвращает bEvaluateLiveLink
```

<a id="sym-889309"></a>

## UPCapPropComponent::SetOffsetTransform

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropComponent.cpp, строка 90 · function

```
void UPCapPropComponent::SetOffsetTransform(FTransform NewOffset)
```

AST · строки 90–103

```
92 Записывает в OffsetTransform значение NewOffset
95 Объявляет — TObjectPtr<USkeletalMeshComponent> ControlledMesh = Cast<USkeletalMeshComponent>(ControlledComponent.GetComponent(GetOwner()));
96 Если (IsValid(ControlledMesh))
98   Если (UPCapPropLiveLinkAnimInstance* LiveLinkAnimInstance = Cast<UPCapPropLiveLinkAnimInstance>(ControlledMesh->GetAnimInstance()))
100     Вызывает LiveLinkAnimInstance->SetOffsetTransform(OffsetTransform)
```

<a id="sym-889310"></a>

## UPCapPropComponent::SetGlobalScale

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropComponent.cpp, строка 105 · function

```
void UPCapPropComponent::SetGlobalScale(float NewGlobalScale)
```

AST · строки 105–118

```
107 Записывает в GlobalScale значение NewGlobalScale
110 Объявляет — TObjectPtr<USkeletalMeshComponent> ControlledMesh = Cast<USkeletalMeshComponent>(ControlledComponent.GetComponent(GetOwner()));
111 Если (IsValid(ControlledMesh))
113   Если (UPCapPropLiveLinkAnimInstance* LiveLinkAnimInstance = Cast<UPCapPropLiveLinkAnimInstance>(ControlledMesh->GetAnimInstance()))
115     Вызывает LiveLinkAnimInstance->SetGlobalScale(GlobalScale)
```

<a id="sym-889311"></a>

## UPCapPropComponent::GetAttachBones

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropComponent.cpp, строка 120 · function

```
TArray<FName> UPCapPropComponent::GetAttachBones() const
```

AST · строки 120–157

```
122 Объявляет — TArray<FName> FoundIKChainBones;
124 Перебор — for (TSoftObjectPtr<ACaptureCharacter> Character : DynamicAttachmentCharacters)
126   Если (Character.IsValid())
128     Если (const UIKRetargeter* Retargeter = Character.Get()->GetRetargetComponent()->RetargetAsset)
130       Если (const UIKRigDefinition* TargetIKRig = Retargeter->GetIKRig(ERetargetSourceOrTarget::Target))
132         Объявляет — TArray<FName> ChainNames = TargetIKRig->GetRetargetChainNames();
134         Перебор — for (FName ChainName : ChainNames)
136           Если (bAllowOnlyIKBones)
138             Если (const FBoneChain* Chain = TargetIKRig->GetRetargetChainByName(ChainName); Chain->IKGoalName != NAME_None)
140               Вызывает FoundIKChainBones.AddUnique(Chain->StartBone.BoneName)
141               Вызывает FoundIKChainBones.AddUnique(Chain->EndBone.BoneName)
144           Иначе
146             Объявляет — const FBoneChain* Chain = TargetIKRig->GetRetargetChainByName(ChainName);
147             Вызывает FoundIKChainBones.AddUnique(Chain->StartBone.BoneName)
148             Вызывает FoundIKChainBones.AddUnique(Chain->EndBone.BoneName)
156 Возвращает FoundIKChainBones
```

<a id="sym-889312"></a>

## UPCapPropComponent::CalculateDynamicOffset_Implementation

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropComponent.cpp, строка 159 · function

```
FVector UPCapPropComponent::CalculateDynamicOffset_Implementation()
```

AST · строки 159–163

```
161 Объявляет — FVector ReturnValue = FVector::ZeroVector;
162 Возвращает ReturnValue
```

<a id="sym-889313"></a>

## UPCapPropComponent::OnRegister

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropComponent.cpp, строка 165 · function

```
void UPCapPropComponent::OnRegister()
```

AST · строки 165–183

```
167 Вызывает Super::OnRegister()
168 Записывает в bIsDirty значение true
170 Вызывает GetOwner()->Tags.AddUnique(TEXT("PCapProp"))
173 Если (ControlledComponent.GetComponent(GetOwner()))
175   Вызывает Cast<USceneComponent>(ControlledComponent.GetComponent(GetOwner()))->SetMobility(EComponentMobility::Movable)
178 Объявляет — TObjectPtr<USkeletalMeshComponent> ControlledMesh = Cast<USkeletalMeshComponent>(ControlledComponent.GetComponent(GetOwner()));
179 Если (ControlledMesh && bIsDirty)
181   Вызывает InitiateAnimation()
```

<a id="sym-889314"></a>

## UPCapPropComponent::DestroyComponent

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropComponent.cpp, строка 185 · function

```
void UPCapPropComponent::DestroyComponent(bool bPromoteChildren)
```

AST · строки 185–190

```
187 Вызывает ResetAnimInstance()
189 Вызывает Super::DestroyComponent(bPromoteChildren)
```

<a id="sym-889315"></a>

## UPCapPropComponent::PostEditChangeProperty

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropComponent.cpp, строка 193 · function

```
void UPCapPropComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 193–217

```
195 Если (PropertyChangedEvent.Property != nullptr)
197   Если (ControlledComponent.GetComponent(GetOwner()))
199     Вызывает Cast<USceneComponent>(ControlledComponent.GetComponent(GetOwner()))->SetMobility(EComponentMobility::Movable)
201   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UPCapPropComponent, OffsetTransform))
203     Вызывает SetOffsetTransform(OffsetTransform)
205   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UPCapPropComponent, ControlledComponent))
207     Вызывает ResetAnimInstance()
208     Записывает в bIsDirty значение true
210   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UPCapPropComponent, SubjectName))
212     Вызывает ResetAnimInstance()
213     Записывает в bIsDirty значение true
216 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-889316"></a>

## UPCapPropComponent::TickComponent

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropComponent.cpp, строка 220 · function

```
void UPCapPropComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 220–339

```
223 Записывает в DynamicConstraintOffset значение CalculateDynamicOffset()
226 Если (!bIsSpawnableCache.IsSet() || bIsDirty)
228   Объявляет — static const FName SequencerActorTag(TEXT("SequencerActor"));
229   Объявляет — const AActor* OwningActor = GetOwner();
231   Записывает в bIsSpawnableCache значение OwningActor && OwningActor->ActorHasTag(SequencerActorTag)
233   Если (*bIsSpawnableCache)
235     Записывает в bEvaluateLiveLink значение false
236     Записывает в bIsControlledBySequencer значение true
240 Объявляет — FTransform GlobalScaleTransform = FTransform::Identity;
241 Вызывает GlobalScaleTransform.SetScale3D(FVector(GlobalScale, GlobalScale, GlobalScale))
243 Если (!bIsControlledBySequencer)
246   Объявляет — const TObjectPtr<UStaticMeshComponent> ControlledMesh = Cast<UStaticMeshComponent>(ControlledComponent.GetComponent(GetOwner()));
247   Если (ControlledMesh)
249     Объявляет — FLiveLinkSubjectFrameData SubjectFrameData;
251     Объявляет — ILiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
253     Вызывает LiveLinkClient.EvaluateFrame_AnyThread(SubjectName, LiveLinkClient.GetSubjectRole_AnyThread(SubjectName), SubjectFrameData)
255     Если (LiveLinkClient.GetSubjectRole_AnyThread(SubjectName) == ULiveLinkAnimationRole::StaticClass())
257       Объявляет — const FLiveLinkAnimationFrameData* FrameData = SubjectFrameData.FrameData.Cast<FLiveLinkAnimationFrameData>();
258       Если (FrameData && bEvaluateLiveLink)
260         Записывает в CachedLiveLinkTransform значение FrameData->Transforms[0]
261         Записывает в FinalTransform значение CachedLiveLinkTransform
264       Если (bUseDynamicConstraint)
266         Вызывает FinalTransform.SetComponents(CachedLiveLinkTransform.GetRotation(),(CachedLiveLinkTransform.GetLocation() * GlobalScale) + DynamicConstraintOffset, CachedLiveLinkTransform.GetScale3D())
268       Иначе
270         Вызывает FinalTransform.SetComponents(CachedLiveLinkTransform.GetRotation(),(CachedLiveLinkTransform.GetLocation() * GlobalScale), CachedLiveLinkTransform.GetScale3D())
273       Вызывает GetControlledComponent()->SetRelativeTransform(OffsetTransform * FinalTransform, false, nullptr, ETeleportType::None)
275     Иначе
275       Если (LiveLinkClient.GetSubjectRole_AnyThread(SubjectName) == ULiveLinkTransformRole::StaticClass())
277         Объявляет — const FLiveLinkTransformFrameData* FrameData = SubjectFrameData.FrameData.Cast<FLiveLinkTransformFrameData>();
278         Если (FrameData && bEvaluateLiveLink)
280           Записывает в CachedLiveLinkTransform значение FrameData->Transform
283         Если (bUseDynamicConstraint)
285           Вызывает FinalTransform.SetComponents(CachedLiveLinkTransform.GetRotation(),(CachedLiveLinkTransform.GetLocation() * GlobalScale) + DynamicConstraintOffset, CachedLiveLinkTransform.GetScale3D())
287         Иначе
289           Вызывает FinalTransform.SetComponents(CachedLiveLinkTransform.GetRotation(),(CachedLiveLinkTransform.GetLocation() * GlobalScale), CachedLiveLinkTransform.GetScale3D())
292         Вызывает GetControlledComponent()->SetRelativeTransform(OffsetTransform * FinalTransform, false, nullptr, ETeleportType::None)
296   Объявляет — const TObjectPtr<USkeletalMeshComponent> ControlledSkelmesh = Cast<USkeletalMeshComponent>(ControlledComponent.GetComponent(GetOwner()));
297   Если (ControlledSkelmesh)
299     Объявляет — FLiveLinkSubjectFrameData SkelSubjectFrameData;
301     Объявляет — ILiveLinkClient& SkelLiveLinkClient = IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
303     Вызывает SkelLiveLinkClient.EvaluateFrame_AnyThread(SubjectName, SkelLiveLinkClient.GetSubjectRole_AnyThread(SubjectName), SkelSubjectFrameData)
304     Если (SkelLiveLinkClient.GetSubjectRole_AnyThread(SubjectName) == ULiveLinkTransformRole::StaticClass())
306       Объявляет — const FLiveLinkTransformFrameData* FrameData = SkelSubjectFrameData.FrameData.Cast<FLiveLinkTransformFrameData>();
307       Если (FrameData && bEvaluateLiveLink)
309         Записывает в CachedLiveLinkTransform значение FrameData->Transform
312       Если (bUseDynamicConstraint)
314         Вызывает FinalTransform.SetComponents(CachedLiveLinkTransform.GetRotation(),(CachedLiveLinkTransform.GetLocation() * GlobalScale) + DynamicConstraintOffset, CachedLiveLinkTransform.GetScale3D())
316       Иначе
318         Вызывает FinalTransform.SetComponents(CachedLiveLinkTransform.GetRotation(),(CachedLiveLinkTransform.GetLocation() * GlobalScale), CachedLiveLinkTransform.GetScale3D())
321       Вызывает GetControlledComponent()->SetRelativeTransform(OffsetTransform * FinalTransform, false, nullptr, ETeleportType::None)
324     Если ((SkelLiveLinkClient.GetSubjectRole_AnyThread(SubjectName) == ULiveLinkAnimationRole::StaticClass()) && bIsDirty)
326       Вызывает InitiateAnimation()
329     Если (bUseDynamicConstraint && ControlledSkelmesh)
331       Если (UPCapPropLiveLinkAnimInstance* AnimInstance = Cast<UPCapPropLiveLinkAnimInstance>(ControlledSkelmesh->GetAnimInstance()))
333         Вызывает AnimInstance->SetDynamicConstraintVector(DynamicConstraintOffset)
338 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
```

<a id="sym-889317"></a>

## UPCapPropComponent::InitiateAnimation

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropComponent.cpp, строка 341 · function

```
void UPCapPropComponent::InitiateAnimation()
```

AST · строки 341–371

```
343 Объявляет — TObjectPtr<USkeletalMeshComponent> ControlledMesh = Cast<USkeletalMeshComponent>(ControlledComponent.GetComponent(GetOwner()));
344 Объявляет — ILiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
346 Объявляет — FTransform GlobalScaleTransform = FTransform::Identity;
347 Вызывает GlobalScaleTransform.SetScale3D(FVector(GlobalScale, GlobalScale, GlobalScale))
350 Если (IsValid(ControlledMesh) && LiveLinkClient.GetSubjectRole_AnyThread(SubjectName) == ULiveLinkAnimationRole::StaticClass())
352   Вызывает ControlledMesh->SetAnimInstanceClass(UPCapPropLiveLinkAnimInstance::StaticClass())
353   Вызывает ControlledMesh->InitAnim(true /*bForceReinit*/)
354   Вызывает ControlledMesh->SetUpdateAnimationInEditor(true)
355   Записывает в ControlledMesh->bPropagateCurvesToFollowers значение true
356   Записывает в ControlledMesh->VisibilityBasedAnimTickOption значение EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones
357   Если (ControlledMesh)
359     Объявляет — UPCapPropLiveLinkAnimInstance* AnimInstance = Cast<UPCapPropLiveLinkAnimInstance>(ControlledMesh->GetAnimInstance());
360     Если (AnimInstance)
362       Вызывает AnimInstance->SetSubject(SubjectName)
363       Вызывает AnimInstance->EnableLiveLinkEvaluation(bEvaluateLiveLink)
364       Вызывает AnimInstance->SetOffsetTransform(OffsetTransform)
365       Вызывает AnimInstance->SetGlobalScale(GlobalScale)
366       Вызывает AnimInstance->SetDynamicConstraintVector(FVector::ZeroVector)
367       Записывает в bIsDirty значение false
```

<a id="sym-889318"></a>

## UPCapPropComponent::ResetAnimInstance

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropComponent.cpp, строка 373 · function

```
void UPCapPropComponent::ResetAnimInstance() const
```

AST · строки 373–382

```
375 Объявляет — TObjectPtr<USkeletalMeshComponent> ControlledMesh = Cast<USkeletalMeshComponent>(ControlledComponent.GetComponent(GetOwner()));
376 Если (ControlledMesh)
378   Вызывает ControlledMesh->SetAnimInstanceClass(nullptr)
379   Вызывает ControlledMesh->InitAnim(true /*bForceReinit*/)
380   Вызывает ControlledMesh->SetUpdateAnimationInEditor(true)
```

<a id="sym-889319"></a>

## FPCapPropLiveLinkAnimInstanceProxy::Initialize

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropLiveLinkAnimInstance.cpp, строка 13 · function

```
void FPCapPropLiveLinkAnimInstanceProxy::Initialize(UAnimInstance * InAnimInstance)
```

AST · строки 13–18

```
15 Вызывает FAnimInstanceProxy::Initialize(InAnimInstance)
16 Объявляет — FAnimationInitializeContext InitContext(this);
17 Вызывает PoseNode.Initialize_AnyThread(InitContext)
```

<a id="sym-889320"></a>

## FPCapPropLiveLinkAnimInstanceProxy::PreUpdate

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropLiveLinkAnimInstance.cpp, строка 20 · function

```
void FPCapPropLiveLinkAnimInstanceProxy::PreUpdate(UAnimInstance * InAnimInstance,float DeltaSeconds)
```

AST · строки 20–28

```
22 Вызывает Super::PreUpdate(InAnimInstance, DeltaSeconds)
24 Если (PoseNode.HasPreUpdate())
26   Вызывает PoseNode.PreUpdate(InAnimInstance)
```

<a id="sym-889321"></a>

## FPCapPropLiveLinkAnimInstanceProxy::Evaluate

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropLiveLinkAnimInstance.cpp, строка 30 · function

```
bool FPCapPropLiveLinkAnimInstanceProxy::Evaluate(FPoseContext & Output)
```

AST · строки 30–35

```
32 Вызывает PoseNode.Evaluate_AnyThread(Output)
34 Возвращает true
```

<a id="sym-889322"></a>

## FPCapPropLiveLinkAnimInstanceProxy::UpdateAnimationNode

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropLiveLinkAnimInstance.cpp, строка 37 · function

```
void FPCapPropLiveLinkAnimInstanceProxy::UpdateAnimationNode(const FAnimationUpdateContext & InContext)
```

AST · строки 37–42

```
39 Вызывает UpdateCounter.Increment()
41 Вызывает PoseNode.Update_AnyThread(InContext)
```

<a id="sym-889323"></a>

## UPCapPropLiveLinkAnimInstance::CreateAnimInstanceProxy

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropLiveLinkAnimInstance.cpp, строка 47 · function

```
FAnimInstanceProxy * UPCapPropLiveLinkAnimInstance::CreateAnimInstanceProxy()
```

AST · строки 47–50

```
49 Возвращает new FPCapPropLiveLinkAnimInstanceProxy(this)
```

<a id="sym-889324"></a>

## UPCapPropLiveLinkAnimInstance::DestroyAnimInstanceProxy

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropLiveLinkAnimInstance.cpp, строка 52 · function

```
void UPCapPropLiveLinkAnimInstance::DestroyAnimInstanceProxy(FAnimInstanceProxy * InProxy)
```

Передаёт управление Super::DestroyAnimInstanceProxy с аргументами InProxy. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает Super::DestroyAnimInstanceProxy(InProxy)
```

<a id="sym-889325"></a>

## FPCapPropLiveLinkAnimInstanceProxy::FPCapPropLiveLinkAnimInstanceProxy

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropLiveLinkAnimInstance.h, строка 19 · function

```
FPCapPropLiveLinkAnimInstanceProxy::FPCapPropLiveLinkAnimInstanceProxy()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-889326"></a>

## FPCapPropLiveLinkAnimInstanceProxy::FPCapPropLiveLinkAnimInstanceProxy

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropLiveLinkAnimInstance.h, строка 23 · function

```
FPCapPropLiveLinkAnimInstanceProxy::FPCapPropLiveLinkAnimInstanceProxy(UAnimInstance * InAnimInstance)
```

AST · строки 23–26

```
24 Инициализирует — : FAnimInstanceProxy(InAnimInstance)
25 Пустое тело функции.
```

<a id="sym-889327"></a>

## FPCapPropLiveLinkAnimInstanceProxy::Initialize

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropLiveLinkAnimInstance.h, строка 28 · prototype

```
void FPCapPropLiveLinkAnimInstanceProxy::Initialize(UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-0890.md#sym-889319)

<a id="sym-889328"></a>

## FPCapPropLiveLinkAnimInstanceProxy::PreUpdate

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropLiveLinkAnimInstance.h, строка 29 · prototype

```
void FPCapPropLiveLinkAnimInstanceProxy::PreUpdate(UAnimInstance * InAnimInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0890.md#sym-889320)

<a id="sym-889329"></a>

## FPCapPropLiveLinkAnimInstanceProxy::Evaluate

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropLiveLinkAnimInstance.h, строка 30 · prototype

```
bool FPCapPropLiveLinkAnimInstanceProxy::Evaluate(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-0890.md#sym-889321)

<a id="sym-889330"></a>

## FPCapPropLiveLinkAnimInstanceProxy::UpdateAnimationNode

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropLiveLinkAnimInstance.h, строка 31 · prototype

```
void FPCapPropLiveLinkAnimInstanceProxy::UpdateAnimationNode(const FAnimationUpdateContext & InContext)
```

[Разбор связанной реализации](symbols-0890.md#sym-889322)

<a id="sym-889331"></a>

## UPCapPropLiveLinkAnimInstance::SetSubject

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropLiveLinkAnimInstance.h, строка 47 · function

```
void UPCapPropLiveLinkAnimInstance::SetSubject(FLiveLinkSubjectName SubjectName)
```

AST · строки 47–50

```
49 Записывает в GetProxyOnGameThread<FPCapPropLiveLinkAnimInstanceProxy>().PoseNode.LiveLinkSubjectName значение SubjectName
```

<a id="sym-889332"></a>

## UPCapPropLiveLinkAnimInstance::EnableLiveLinkEvaluation

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropLiveLinkAnimInstance.h, строка 53 · function

```
void UPCapPropLiveLinkAnimInstance::EnableLiveLinkEvaluation(bool bDoEnable)
```

AST · строки 53–56

```
55 Записывает в GetProxyOnGameThread<FPCapPropLiveLinkAnimInstanceProxy>().PoseNode.bDoLiveLinkEvaluation значение bDoEnable
```

<a id="sym-889333"></a>

## UPCapPropLiveLinkAnimInstance::SetOffsetTransform

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropLiveLinkAnimInstance.h, строка 59 · function

```
void UPCapPropLiveLinkAnimInstance::SetOffsetTransform(FTransform Offset)
```

AST · строки 59–62

```
61 Записывает в GetProxyOnGameThread<FPCapPropLiveLinkAnimInstanceProxy>().PoseNode.OffsetTransform значение Offset
```

<a id="sym-889334"></a>

## UPCapPropLiveLinkAnimInstance::SetDynamicConstraintVector

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropLiveLinkAnimInstance.h, строка 65 · function

```
void UPCapPropLiveLinkAnimInstance::SetDynamicConstraintVector(FVector DynamicOffset)
```

AST · строки 65–68

```
67 Записывает в GetProxyOnGameThread<FPCapPropLiveLinkAnimInstanceProxy>().PoseNode.DynamicConstraintOffset значение DynamicOffset
```

<a id="sym-889335"></a>

## UPCapPropLiveLinkAnimInstance::SetGlobalScale

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropLiveLinkAnimInstance.h, строка 71 · function

```
void UPCapPropLiveLinkAnimInstance::SetGlobalScale(float GlobalScale)
```

AST · строки 71–74

```
73 Записывает в GetProxyOnGameThread<FPCapPropLiveLinkAnimInstanceProxy>().PoseNode.GlobalScale значение GlobalScale
```

<a id="sym-889336"></a>

## UPCapPropLiveLinkAnimInstance::GetEnableLiveLinkEvaluation

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropLiveLinkAnimInstance.h, строка 77 · function

```
bool UPCapPropLiveLinkAnimInstance::GetEnableLiveLinkEvaluation()
```

AST · строки 77–80

```
79 Возвращает GetProxyOnGameThread<FPCapPropLiveLinkAnimInstanceProxy>().PoseNode.bDoLiveLinkEvaluation
```

<a id="sym-889337"></a>

## UPCapPropLiveLinkAnimInstance::CreateAnimInstanceProxy

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropLiveLinkAnimInstance.h, строка 83 · prototype

```
FAnimInstanceProxy * UPCapPropLiveLinkAnimInstance::CreateAnimInstanceProxy()
```

[Разбор связанной реализации](symbols-0890.md#sym-889323)

<a id="sym-889338"></a>

## UPCapPropLiveLinkAnimInstance::DestroyAnimInstanceProxy

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapPropLiveLinkAnimInstance.h, строка 84 · prototype

```
void UPCapPropLiveLinkAnimInstance::DestroyAnimInstanceProxy(FAnimInstanceProxy * InProxy)
```

[Разбор связанной реализации](symbols-0890.md#sym-889324)

<a id="sym-889339"></a>

## APerformanceCaptureStageRoot::APerformanceCaptureStageRoot

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapStageRoot.cpp, строка 12 · function

```
APerformanceCaptureStageRoot::APerformanceCaptureStageRoot(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–56

```
13 Инициализирует — : Super(ObjectInitializer)
16 Записывает в PrimaryActorTick.bCanEverTick значение true
18 Объявляет — USceneComponent* SceneRoot = CreateDefaultSubobject<USceneComponent>("Root");
19 Вызывает SetRootComponent(SceneRoot)
20 Записывает в MapCaptureComponent значение CreateDefaultSubobject<USceneCaptureComponent2D>("MapCaptureComponent")
21 Вызывает MapCaptureComponent->SetupAttachment(GetRootComponent())
22 Вызывает MapCaptureComponent->SetRelativeLocationAndRotation(FVector(0.0f, 0.0f, 500.0f), FRotator(-90.0f, 0.0f, -90.0f))
25 Записывает в MapCaptureComponent->bCaptureEveryFrame значение false
26 Записывает в MapCaptureComponent->bCaptureOnMovement значение true
27 Записывает в MapCaptureComponent->CaptureSource значение SCS_BaseColor
28 Записывает в MapCaptureComponent->ProjectionType значение ECameraProjectionMode::Orthographic
29 Записывает в MapCaptureComponent->OrthoWidth значение 1024.0f
30 Записывает в MapCaptureComponent->bUpdateOrthoPlanes значение true
33 Объявляет — ConstructorHelpers::FObjectFinder<UTextureRenderTarget2D> MapTexture(TEXT("/PerformanceCaptureWorkflow/Stage/RT_OrthoView.RT_OrthoView"));
34 Если (MapTexture.Succeeded())
36   Записывает в MapCaptureComponent->TextureTarget значение MapTexture.Object
39 Записывает в DecalComponent значение CreateDefaultSubobject<UDecalComponent>("Decal")
40 Вызывает DecalComponent->SetupAttachment(GetRootComponent())
41 Вызывает DecalComponent->SetRelativeLocationAndRotation(FVector(0.0f, 0.0f, -100.0f), FRotator(0.0f, 0.0f, -90.0f))
44 Объявляет — ConstructorHelpers::FObjectFinder<UMaterialInterface> DecalMaterial(TEXT("/PerformanceCaptureWorkflow/Stage/MI_ProcGrid.MI_ProcGrid"));
45 Если (DecalMaterial.Succeeded())
47   Вызывает DecalComponent->SetDecalMaterial(DecalMaterial.Object)
50 Записывает в DecalComponent->DecalSize значение FVector(256.0f, 256.0f, 256.0f)
51 Вызывает DecalComponent->SetVisibility(false)
54 Записывает в StageMeshParent значение CreateDefaultSubobject<USceneComponent>("StageMeshParent")
55 Вызывает StageMeshParent->SetupAttachment(GetRootComponent())
```

<a id="sym-889340"></a>

## UPCapWorkflowRuntimeFunctionLibrary::GetSourceRig

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapWorkflowRuntimeFunctionLibrary.cpp, строка 10 · function

```
const UIKRigDefinition * UPCapWorkflowRuntimeFunctionLibrary::GetSourceRig(const UIKRetargeter * InRetargetAsset)
```

AST · строки 10–17

```
12 Если (InRetargetAsset)
14   Возвращает InRetargetAsset->GetIKRig(ERetargetSourceOrTarget::Source)
16 Возвращает nullptr
```

<a id="sym-889341"></a>

## UPCapWorkflowRuntimeFunctionLibrary::GetTargetRig

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapWorkflowRuntimeFunctionLibrary.cpp, строка 19 · function

```
const UIKRigDefinition * UPCapWorkflowRuntimeFunctionLibrary::GetTargetRig(const UIKRetargeter * InRetargetAsset)
```

AST · строки 19–26

```
21 Если (InRetargetAsset)
23   Возвращает InRetargetAsset->GetIKRig(ERetargetSourceOrTarget::Target)
25 Возвращает nullptr
```

<a id="sym-889342"></a>

## UPCapWorkflowRuntimeFunctionLibrary::GetRetargetChains

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapWorkflowRuntimeFunctionLibrary.cpp, строка 28 · function

```
TArray<FBoneChain> UPCapWorkflowRuntimeFunctionLibrary::GetRetargetChains(const UIKRigDefinition * InIKRig)
```

AST · строки 28–35

```
30 Если (InIKRig)
32   Возвращает InIKRig->GetRetargetChains()
34 Возвращает TArray<FBoneChain>()
```

<a id="sym-889343"></a>

## UPCapWorkflowRuntimeFunctionLibrary::GetChainStartBone

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapWorkflowRuntimeFunctionLibrary.cpp, строка 37 · function

```
FName UPCapWorkflowRuntimeFunctionLibrary::GetChainStartBone(const UIKRigDefinition * InIKRig,const FName ChainName)
```

AST с фрагментами · строки 37–51

```
39 Объявляет — FName FoundBone = NAME_None;
40 Если (InIKRig)
42   Объявляет — const FBoneChain* Chain = InIKRig->GetRetargetChainByName(ChainName);
43   Если (!Chain)
45     Вызывает UE_LOGF(LogPCapRuntime, Verbose, "Retarget chain not found: %ls.", *ChainName.ToString())
46     Возвращает NAME_None
48   Записывает в FoundBone значение Chain->StartBone.BoneName
50 Возвращает FoundBone
```

<a id="sym-889344"></a>

## UPCapWorkflowRuntimeFunctionLibrary::GetChainEndBone

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapWorkflowRuntimeFunctionLibrary.cpp, строка 53 · function

```
FName UPCapWorkflowRuntimeFunctionLibrary::GetChainEndBone(const UIKRigDefinition * InIKRig,const FName ChainName)
```

AST с фрагментами · строки 53–67

```
55 Объявляет — FName FoundBone = NAME_None;
56 Если (InIKRig)
58   Объявляет — const FBoneChain* Chain = InIKRig->GetRetargetChainByName(ChainName);
59   Если (!Chain)
61     Вызывает UE_LOGF(LogPCapRuntime, Verbose, "Retarget chain not found: %ls.", *ChainName.ToString())
62     Возвращает NAME_None
64   Записывает в FoundBone значение Chain->EndBone.BoneName
66 Возвращает FoundBone
```

<a id="sym-889345"></a>

## UPCapWorkflowRuntimeFunctionLibrary::GetChainFromBone

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapWorkflowRuntimeFunctionLibrary.cpp, строка 69 · function

```
FName UPCapWorkflowRuntimeFunctionLibrary::GetChainFromBone(const UIKRigDefinition * InIKRig,const FName InBoneName)
```

AST · строки 69–87

```
71 Объявляет — FName ChainName = NAME_None;
73 Если (InIKRig)
75   Объявляет — TArray<FBoneChain> Chains = InIKRig->GetRetargetChains();
77   Перебор — for (FBoneChain Chain : Chains)
79     Если (InBoneName == Chain.StartBone.BoneName || InBoneName == Chain.EndBone.BoneName)
81       Записывает в ChainName значение Chain.ChainName
82       Возвращает ChainName
86 Возвращает ChainName
```

<a id="sym-889346"></a>

## UPCapWorkflowRuntimeFunctionLibrary::GetChainPair

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapWorkflowRuntimeFunctionLibrary.cpp, строка 89 · function

```
FName UPCapWorkflowRuntimeFunctionLibrary::GetChainPair(UIKRetargeter * InRetargetAsset,const FName InChainName,const ERetargetSourceOrTarget SourceOrTarget)
```

AST · строки 89–106

```
92 Объявляет — FName ChainName = NAME_None;
94 Если (InRetargetAsset && InChainName!=NAME_None)
96   Если (const FIKRetargetFKChainsOp* FKOp = InRetargetAsset->GetFirstRetargetOpOfType<FIKRetargetFKChainsOp>())
98     Объявляет — const FIKRetargetFKChainsOpSettings& ChainsSettings = FKOp->Settings;
99     Если (const FRetargetChainPair* ChainPair = ChainsSettings.ChainMapping.FindChainPair(InChainName,SourceOrTarget))
101       Записывает в ChainName значение ChainPair->SourceChainName
105 Возвращает ChainName
```

<a id="sym-889347"></a>

## UPCapWorkflowRuntimeFunctionLibrary::GetSourceRig

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapWorkflowRuntimeFunctionLibrary.h, строка 21 · prototype

```
const UIKRigDefinition * UPCapWorkflowRuntimeFunctionLibrary::GetSourceRig(const UIKRetargeter * InRetargetAsset)
```

[Разбор связанной реализации](symbols-0890.md#sym-889340)

Комментарий исходника

```
Get the source IK rig from an IKRetargeter asset.
```

<a id="sym-889348"></a>

## UPCapWorkflowRuntimeFunctionLibrary::GetTargetRig

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapWorkflowRuntimeFunctionLibrary.h, строка 27 · prototype

```
const UIKRigDefinition * UPCapWorkflowRuntimeFunctionLibrary::GetTargetRig(const UIKRetargeter * InRetargetAsset)
```

[Разбор связанной реализации](symbols-0890.md#sym-889341)

Комментарий исходника

```
Get the target IK rig from an IKRetargeter asset.
```

<a id="sym-889349"></a>

## UPCapWorkflowRuntimeFunctionLibrary::GetRetargetChains

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapWorkflowRuntimeFunctionLibrary.h, строка 33 · prototype

```
TArray<FBoneChain> UPCapWorkflowRuntimeFunctionLibrary::GetRetargetChains(const UIKRigDefinition * InIKRig)
```

[Разбор связанной реализации](symbols-0890.md#sym-889342)

Комментарий исходника

```
Get all the chains in the given IKRig Asset.
```

<a id="sym-889350"></a>

## UPCapWorkflowRuntimeFunctionLibrary::GetChainStartBone

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapWorkflowRuntimeFunctionLibrary.h, строка 39 · prototype

```
FName UPCapWorkflowRuntimeFunctionLibrary::GetChainStartBone(const UIKRigDefinition * InIKRig,const FName ChainName)
```

[Разбор связанной реализации](symbols-0890.md#sym-889343)

Комментарий исходника

```
Returns the bone name at the start of a given chain.
```

<a id="sym-889351"></a>

## UPCapWorkflowRuntimeFunctionLibrary::GetChainEndBone

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapWorkflowRuntimeFunctionLibrary.h, строка 45 · prototype

```
FName UPCapWorkflowRuntimeFunctionLibrary::GetChainEndBone(const UIKRigDefinition * InIKRig,const FName ChainName)
```

[Разбор связанной реализации](symbols-0890.md#sym-889344)

Комментарий исходника

```
Returns the bone name at the end of a given chain.
```

<a id="sym-889352"></a>

## UPCapWorkflowRuntimeFunctionLibrary::GetChainFromBone

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapWorkflowRuntimeFunctionLibrary.h, строка 51 · prototype

```
FName UPCapWorkflowRuntimeFunctionLibrary::GetChainFromBone(const UIKRigDefinition * InIKRig,const FName InBoneName)
```

[Разбор связанной реализации](symbols-0890.md#sym-889345)

Комментарий исходника

```
Returns the first chain the given bone name is a member of.
```

<a id="sym-889353"></a>

## UPCapWorkflowRuntimeFunctionLibrary::GetChainPair

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PCapWorkflowRuntimeFunctionLibrary.h, строка 57 · prototype

```
FName UPCapWorkflowRuntimeFunctionLibrary::GetChainPair(UIKRetargeter * InRetargetAsset,const FName InChainName,const ERetargetSourceOrTarget SourceOrTarget)
```

[Разбор связанной реализации](symbols-0890.md#sym-889346)

Комментарий исходника

```
Get the corresponding source or target chain from a given chain name.
```

<a id="sym-889354"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PerformanceCaptureWorkflowRuntime.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogPCapRuntime)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-889355"></a>

## FPerformanceCaptureWorkflowRuntimeModule::StartupModule

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PerformanceCaptureWorkflowRuntime.cpp, строка 8 · function

```
void FPerformanceCaptureWorkflowRuntimeModule::StartupModule()
```

AST · строки 8–11

```
9 Пустое тело функции.
```

<a id="sym-889356"></a>

## FPerformanceCaptureWorkflowRuntimeModule::ShutdownModule

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Private/PerformanceCaptureWorkflowRuntime.cpp, строка 13 · function

```
void FPerformanceCaptureWorkflowRuntimeModule::ShutdownModule()
```

AST · строки 13–16

```
14 Пустое тело функции.
```

<a id="sym-889357"></a>

## UPCapPropComponent::UPCapPropComponent

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Public/PCapPropComponent.h, строка 23 · prototype

```
UPCapPropComponent::UPCapPropComponent()
```

[Разбор связанной реализации](symbols-0890.md#sym-889301)

Комментарий исходника

```
Constructor
```

<a id="sym-889358"></a>

## UPCapPropComponent::~UPCapPropComponent

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Public/PCapPropComponent.h, строка 25 · prototype

```
UPCapPropComponent::~UPCapPropComponent()
```

[Разбор связанной реализации](symbols-0890.md#sym-889302)

Комментарий исходника

```
Destructor
```

<a id="sym-889359"></a>

## UPCapPropComponent::GetControlledComponent

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Public/PCapPropComponent.h, строка 74 · prototype

```
USceneComponent * UPCapPropComponent::GetControlledComponent() const
```

[Разбор связанной реализации](symbols-0890.md#sym-889303)

Комментарий исходника

```
Returns the component controlled by this component. Can return null.
```

<a id="sym-889360"></a>

## UPCapPropComponent::SetControlledComponent

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Public/PCapPropComponent.h, строка 80 · prototype

```
void UPCapPropComponent::SetControlledComponent(USceneComponent * InComponent)
```

[Разбор связанной реализации](symbols-0890.md#sym-889304)

Комментарий исходника

```
Sets the component controlled by this component. Component must be within the same actor as this Prop component.
```

<a id="sym-889361"></a>

## UPCapPropComponent::SetLiveLinkSubject

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Public/PCapPropComponent.h, строка 87 · prototype

```
void UPCapPropComponent::SetLiveLinkSubject(FLiveLinkSubjectName Subject)
```

[Разбор связанной реализации](symbols-0890.md#sym-889305)

Комментарий исходника

```
Set the Live Link subject used by this prop component. 
@param Subject Live Link Subject Name
```

<a id="sym-889362"></a>

## UPCapPropComponent::GetLiveLinkSubject

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Public/PCapPropComponent.h, строка 94 · prototype

```
FLiveLinkSubjectName UPCapPropComponent::GetLiveLinkSubject() const
```

[Разбор связанной реализации](symbols-0890.md#sym-889306)

Комментарий исходника

```
Get the LiveLink Subject Name.
@return FLiveLinkSubjectName Current LiveLink Subject.
```

<a id="sym-889363"></a>

## UPCapPropComponent::SetEvaluateLiveLinkData

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Public/PCapPropComponent.h, строка 101 · prototype

```
void UPCapPropComponent::SetEvaluateLiveLinkData(bool bEvaluateLinkLink)
```

[Разбор связанной реализации](symbols-0890.md#sym-889307)

Комментарий исходника

```
Set the LiveLink data to update the Skeletal Mesh pose.
@param bEvaluateLinkLink Drive or pause the Controlled Mesh from LiveLink Subject data.
```

<a id="sym-889364"></a>

## UPCapPropComponent::GetEvaluateLiveLinkData

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Public/PCapPropComponent.h, строка 108 · prototype

```
bool UPCapPropComponent::GetEvaluateLiveLinkData()
```

[Разбор связанной реализации](symbols-0890.md#sym-889308)

Комментарий исходника

```
Get the LiveLink Evaluation State. Subject must have the Animation Role Type.
@return bool Is LiveLink data being evaluated.
```

<a id="sym-889365"></a>

## UPCapPropComponent::SetOffsetTransform

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Public/PCapPropComponent.h, строка 115 · prototype

```
void UPCapPropComponent::SetOffsetTransform(FTransform NewOffset)
```

[Разбор связанной реализации](symbols-0890.md#sym-889309)

Комментарий исходника

```
Update the local space offset to this prop's Live Link pose. 
@param NewOffset Offset Transform.
```

<a id="sym-889366"></a>

## UPCapPropComponent::SetGlobalScale

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Public/PCapPropComponent.h, строка 122 · prototype

```
void UPCapPropComponent::SetGlobalScale(float NewGlobalScale)
```

[Разбор связанной реализации](symbols-0890.md#sym-889310)

Комментарий исходника

```
Update the scale factor applied to the incoming Live Link poses 
@param NewGlobalScale Global Scale.
```

<a id="sym-889367"></a>

## UPCapPropComponent::GetAttachBones

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Public/PCapPropComponent.h, строка 154 · prototype

```
TArray<FName> UPCapPropComponent::GetAttachBones() const
```

[Разбор связанной реализации](symbols-0890.md#sym-889311)

Комментарий исходника

```
Return a list of bones from the given list of DynamicAttachmentCharacters.
@return List of bones to use in DynamicConstraintAttachBones variable
```

<a id="sym-889368"></a>

## UPCapPropComponent::CalculateDynamicOffset

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Public/PCapPropComponent.h, строка 162 · prototype

```
FVector UPCapPropComponent::CalculateDynamicOffset()
```

Явное объявление · строки 162–162

```
162 Событие UPCapPropComponent::CalculateDynamicOffset допускает переопределение в Blueprint. Нативная точка реализации — CalculateDynamicOffset_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0890.md#sym-889312)

<a id="sym-889369"></a>

## UPCapPropComponent::OnRegister

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Public/PCapPropComponent.h, строка 167 · prototype

```
void UPCapPropComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0890.md#sym-889313)

Комментарий исходника

```
~ Begin UActorComponent interface
```

<a id="sym-889370"></a>

## UPCapPropComponent::DestroyComponent

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Public/PCapPropComponent.h, строка 168 · prototype

```
void UPCapPropComponent::DestroyComponent(bool bPromoteChildren)
```

[Разбор связанной реализации](symbols-0890.md#sym-889314)

<a id="sym-889371"></a>

## UPCapPropComponent::PostEditChangeProperty

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Public/PCapPropComponent.h, строка 173 · prototype

```
void UPCapPropComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0890.md#sym-889315)

<a id="sym-889372"></a>

## UPCapPropComponent::TickComponent

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Public/PCapPropComponent.h, строка 180 · prototype

```
void UPCapPropComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0890.md#sym-889316)

Комментарий исходника

```
Called every frame
```

<a id="sym-889373"></a>

## UPCapPropComponent::InitiateAnimation

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Public/PCapPropComponent.h, строка 182 · prototype

```
void UPCapPropComponent::InitiateAnimation()
```

[Разбор связанной реализации](symbols-0890.md#sym-889317)

<a id="sym-889374"></a>

## UPCapPropComponent::ResetAnimInstance

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Public/PCapPropComponent.h, строка 184 · prototype

```
void UPCapPropComponent::ResetAnimInstance() const
```

[Разбор связанной реализации](symbols-0890.md#sym-889318)

<a id="sym-889375"></a>

## APerformanceCaptureStageRoot::APerformanceCaptureStageRoot

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Public/PCapStageRoot.h, строка 23 · prototype

```
APerformanceCaptureStageRoot::APerformanceCaptureStageRoot(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0890.md#sym-889339)

Комментарий исходника

```
Sets default values for this actor's properties
```

<a id="sym-889376"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Public/PerformanceCaptureWorkflowRuntime.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPCapRuntime,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-889377"></a>

## FPerformanceCaptureWorkflowRuntimeModule::StartupModule

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Public/PerformanceCaptureWorkflowRuntime.h, строка 12 · prototype

```
void FPerformanceCaptureWorkflowRuntimeModule::StartupModule()
```

[Разбор связанной реализации](symbols-0890.md#sym-889355)

<a id="sym-889378"></a>

## FPerformanceCaptureWorkflowRuntimeModule::ShutdownModule

Plugins/VirtualProduction/PerformanceCaptureWorkflow/Source/PerformanceCaptureWorkflowRuntime/Public/PerformanceCaptureWorkflowRuntime.h, строка 13 · prototype

```
void FPerformanceCaptureWorkflowRuntimeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0890.md#sym-889356)

<a id="sym-889379"></a>

## UPropertyAnimatorBounce::SetInvertEffect

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorBounce.cpp, строка 11 · function

```
void UPropertyAnimatorBounce::SetInvertEffect(bool bInvert)
```

AST · строки 11–20

```
13 Если (bInvertEffect == bInvert)
15   Завершает вызов без значения
18 Записывает в bInvertEffect значение bInvert
19 Вызывает OnInvertEffect()
```

<a id="sym-889380"></a>

## UPropertyAnimatorBounce::OnAnimatorRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorBounce.cpp, строка 22 · function

```
void UPropertyAnimatorBounce::OnAnimatorRegistered(FPropertyAnimatorCoreMetadata & InMetadata)
```

AST · строки 22–28

```
24 Вызывает Super::OnAnimatorRegistered(InMetadata)
26 Записывает в InMetadata.Name значение TEXT("Bounce")
27 Записывает в InMetadata.DisplayName значение LOCTEXT("AnimatorDisplayName", "Bounce")
```

<a id="sym-889381"></a>

## UPropertyAnimatorBounce::EvaluateProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorBounce.cpp, строка 30 · function

```
bool UPropertyAnimatorBounce::EvaluateProperty(const FPropertyAnimatorCoreData & InPropertyData,UPropertyAnimatorCoreContext * InContext,FInstancedPropertyBag & InParameters,FInstancedPropertyBag & OutEvaluationResult) const
```

AST · строки 30–45

```
32 Объявляет — const double Frequency = InParameters.GetValueDouble(FrequencyParameterName).GetValue();
33 Объявляет — const double TimeElapsed = InParameters.GetValueDouble(TimeElapsedParameterName).GetValue();
35 Объявляет — double TimeProgress = FMath::Wrap(TimeElapsed, 0.0, 1.0 / Frequency);
37 Записывает в TimeProgress значение bInvertEffect ? TimeProgress : 1 - TimeProgress
39 Объявляет — const double EasingValue = UE::PropertyAnimator::Easing::Bounce(TimeProgress, EPropertyAnimatorEasingType::In);
41 Вызывает InParameters.AddProperty(AlphaParameterName, EPropertyBagPropertyType::Float)
42 Вызывает InParameters.SetValueFloat(AlphaParameterName, EasingValue)
44 Возвращает InContext->EvaluateProperty(InPropertyData, InParameters, OutEvaluationResult)
```

<a id="sym-889382"></a>

## UPropertyAnimatorClock::RegisterFormat

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 17 · function

```
void UPropertyAnimatorClock::RegisterFormat(const TCHAR InChar,TFunction<FString (const FDateTime &)> InFormatter)
```

Передаёт управление UE::Private::Animator::FormatFunctions.Add с аргументами InChar, InFormatter. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает UE::Private::Animator::FormatFunctions.Add(InChar, InFormatter)
```

<a id="sym-889383"></a>

## UPropertyAnimatorClock::UnregisterFormat

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 22 · function

```
void UPropertyAnimatorClock::UnregisterFormat(const TCHAR InChar)
```

Передаёт управление UE::Private::Animator::FormatFunctions.Remove с аргументами InChar. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает UE::Private::Animator::FormatFunctions.Remove(InChar)
```

<a id="sym-889384"></a>

## UPropertyAnimatorClock::UPropertyAnimatorClock

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 27 · function

```
UPropertyAnimatorClock::UPropertyAnimatorClock()
```

AST · строки 27–61

```
29 Если (IsTemplate())
31   Вызывает RegisterFormat(TEXT('a'), [](const FDateTime& InDateTime)->FString{ return InDateTime.ToFormattedString(TEXT("%a")); })
32   Вызывает RegisterFormat(TEXT('A'), [](const FDateTime& InDateTime)->FString{ return InDateTime.ToFormattedString(TEXT("%A")); })
33   Вызывает RegisterFormat(TEXT('w'), [](const FDateTime& InDateTime)->FString{ return InDateTime.ToFormattedString(TEXT("%w")); })
34   Вызывает RegisterFormat(TEXT('y'), [](const FDateTime& InDateTime)->FString{ return InDateTime.ToFormattedString(TEXT("%y")); })
35   Вызывает RegisterFormat(TEXT('Y'), [](const FDateTime& InDateTime)->FString{ return InDateTime.ToFormattedString(TEXT("%Y")); })
36   Вызывает RegisterFormat(TEXT('b'), [](const FDateTime& InDateTime)->FString{ return InDateTime.ToFormattedString(TEXT("%b")); })
37   Вызывает RegisterFormat(TEXT('B'), [](const FDateTime& InDateTime)->FString{ return InDateTime.ToFormattedString(TEXT("%B")); })
38   Вызывает RegisterFormat(TEXT('m'), [](const FDateTime& InDateTime)->FString{ return InDateTime.ToFormattedString(TEXT("%m")); })
39   Вызывает RegisterFormat(TEXT('n'), [](const FDateTime& InDateTime)->FString{ return FString::FromInt(InDateTime.GetMonth()); })
40   Вызывает RegisterFormat(TEXT('d'), [](const FDateTime& InDateTime)->FString{ return InDateTime.ToFormattedString(TEXT("%d")); })
41   Вызывает RegisterFormat(TEXT('e'), [](const FDateTime& InDateTime)->FString{ return InDateTime.ToFormattedString(TEXT("%e")); })
42   Вызывает RegisterFormat(TEXT('j'), [](const FDateTime& InDateTime)->FString{ return InDateTime.ToFormattedString(TEXT("%j")); })
43   Вызывает RegisterFormat(TEXT('J'), [](const FDateTime& InDateTime)->FString{ return FString::FromInt(InDateTime.GetDayOfYear()); })
44   Вызывает RegisterFormat(TEXT('l'), [](const FDateTime& InDateTime)->FString{ return InDateTime.ToFormattedString(TEXT("%l")); })
45   Вызывает RegisterFormat(TEXT('I'), [](const FDateTime& InDateTime)->FString{ return InDateTime.ToFormattedString(TEXT("%I")); })
46   Вызывает RegisterFormat(TEXT('H'), [](const FDateTime& InDateTime)->FString{ return InDateTime.ToFormattedString(TEXT("%H")); })
47   Вызывает RegisterFormat(TEXT('h'), [](const FDateTime& InDateTime)->FString{ return FString::FromInt(InDateTime.GetHour()); })
48   Вызывает RegisterFormat(TEXT('o'), [](const FDateTime& InDateTime)->FString{ return LexToString(InDateTime.GetTicks() / ETimespan::TicksPerHour); })
49   Вызывает RegisterFormat(TEXT('M'), [](const FDateTime& InDateTime)->FString{ return InDateTime.ToFormattedString(TEXT("%M")); })
50   Вызывает RegisterFormat(TEXT('N'), [](const FDateTime& InDateTime)->FString{ return FString::FromInt(InDateTime.GetMinute()); })
51   Вызывает RegisterFormat(TEXT('i'), [](const FDateTime& InDateTime)->FString{ return LexToString(InDateTime.GetTicks() / ETimespan::TicksPerMinute); })
52   Вызывает RegisterFormat(TEXT('S'), [](const FDateTime& InDateTime)->FString{ return InDateTime.ToFormattedString(TEXT("%S")); })
53   Вызывает RegisterFormat(TEXT('s'), [](const FDateTime& InDateTime)->FString{ return FString::FromInt(InDateTime.GetSecond()); })
54   Вызывает RegisterFormat(TEXT('c'), [](const FDateTime& InDateTime)->FString{ return LexToString(InDateTime.GetTicks() / ETimespan::TicksPerSecond); })
55   Вызывает RegisterFormat(TEXT('f'), [](const FDateTime& InDateTime)->FString{ return InDateTime.ToString(TEXT("%s")); })
56   Вызывает RegisterFormat(TEXT('F'), [](const FDateTime& InDateTime)->FString{ return FString::FromInt(InDateTime.GetMillisecond()); })
57   Вызывает RegisterFormat(TEXT('p'), [](const FDateTime& InDateTime)->FString{ return InDateTime.ToFormattedString(TEXT("%p")); })
58   Вызывает RegisterFormat(TEXT('P'), [](const FDateTime& InDateTime)->FString{ return InDateTime.ToFormattedString(TEXT("%P")); })
59   Вызывает RegisterFormat(TEXT('t'), [](const FDateTime& InDateTime)->FString{ return LexToString(InDateTime.GetTicks()); })
```

<a id="sym-889385"></a>

## UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b50102

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 31 · function

```
FString UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b50102(const FDateTime& InDateTime)
```

Лямбда AST · строки 31–31

```
31 Захват лямбды — []
31 Возвращает InDateTime.ToFormattedString(TEXT("%a"))
```

<a id="sym-889386"></a>

## UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b50202

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 32 · function

```
FString UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b50202(const FDateTime& InDateTime)
```

Лямбда AST · строки 32–32

```
32 Захват лямбды — []
32 Возвращает InDateTime.ToFormattedString(TEXT("%A"))
```

<a id="sym-889387"></a>

## UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b50302

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 33 · function

```
FString UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b50302(const FDateTime& InDateTime)
```

Лямбда AST · строки 33–33

```
33 Захват лямбды — []
33 Возвращает InDateTime.ToFormattedString(TEXT("%w"))
```

<a id="sym-889388"></a>

## UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b50402

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 34 · function

```
FString UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b50402(const FDateTime& InDateTime)
```

Лямбда AST · строки 34–34

```
34 Захват лямбды — []
34 Возвращает InDateTime.ToFormattedString(TEXT("%y"))
```

<a id="sym-889389"></a>

## UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b50502

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 35 · function

```
FString UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b50502(const FDateTime& InDateTime)
```

Лямбда AST · строки 35–35

```
35 Захват лямбды — []
35 Возвращает InDateTime.ToFormattedString(TEXT("%Y"))
```

<a id="sym-889390"></a>

## UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b50602

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 36 · function

```
FString UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b50602(const FDateTime& InDateTime)
```

Лямбда AST · строки 36–36

```
36 Захват лямбды — []
36 Возвращает InDateTime.ToFormattedString(TEXT("%b"))
```

<a id="sym-889391"></a>

## UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b50702

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 37 · function

```
FString UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b50702(const FDateTime& InDateTime)
```

Лямбда AST · строки 37–37

```
37 Захват лямбды — []
37 Возвращает InDateTime.ToFormattedString(TEXT("%B"))
```

<a id="sym-889392"></a>

## UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b50802

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 38 · function

```
FString UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b50802(const FDateTime& InDateTime)
```

Лямбда AST · строки 38–38

```
38 Захват лямбды — []
38 Возвращает InDateTime.ToFormattedString(TEXT("%m"))
```

<a id="sym-889393"></a>

## UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b50902

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 39 · function

```
FString UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b50902(const FDateTime& InDateTime)
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — []
39 Возвращает FString::FromInt(InDateTime.GetMonth())
```

<a id="sym-889394"></a>

## UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b50a02

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 40 · function

```
FString UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b50a02(const FDateTime& InDateTime)
```

Лямбда AST · строки 40–40

```
40 Захват лямбды — []
40 Возвращает InDateTime.ToFormattedString(TEXT("%d"))
```

<a id="sym-889395"></a>

## UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b50b02

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 41 · function

```
FString UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b50b02(const FDateTime& InDateTime)
```

Лямбда AST · строки 41–41

```
41 Захват лямбды — []
41 Возвращает InDateTime.ToFormattedString(TEXT("%e"))
```

<a id="sym-889396"></a>

## UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b50c02

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 42 · function

```
FString UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b50c02(const FDateTime& InDateTime)
```

Лямбда AST · строки 42–42

```
42 Захват лямбды — []
42 Возвращает InDateTime.ToFormattedString(TEXT("%j"))
```

<a id="sym-889397"></a>

## UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b50d02

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 43 · function

```
FString UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b50d02(const FDateTime& InDateTime)
```

Лямбда AST · строки 43–43

```
43 Захват лямбды — []
43 Возвращает FString::FromInt(InDateTime.GetDayOfYear())
```

<a id="sym-889398"></a>

## UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b50e02

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 44 · function

```
FString UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b50e02(const FDateTime& InDateTime)
```

Лямбда AST · строки 44–44

```
44 Захват лямбды — []
44 Возвращает InDateTime.ToFormattedString(TEXT("%l"))
```

<a id="sym-889399"></a>

## UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b50f02

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 45 · function

```
FString UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b50f02(const FDateTime& InDateTime)
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — []
45 Возвращает InDateTime.ToFormattedString(TEXT("%I"))
```

<a id="sym-889400"></a>

## UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b51002

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 46 · function

```
FString UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b51002(const FDateTime& InDateTime)
```

Лямбда AST · строки 46–46

```
46 Захват лямбды — []
46 Возвращает InDateTime.ToFormattedString(TEXT("%H"))
```

<a id="sym-889401"></a>

## UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b51102

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 47 · function

```
FString UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b51102(const FDateTime& InDateTime)
```

Лямбда AST · строки 47–47

```
47 Захват лямбды — []
47 Возвращает FString::FromInt(InDateTime.GetHour())
```

<a id="sym-889402"></a>

## UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b51202

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 48 · function

```
FString UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b51202(const FDateTime& InDateTime)
```

Лямбда AST · строки 48–48

```
48 Захват лямбды — []
48 Возвращает LexToString(InDateTime.GetTicks() / ETimespan::TicksPerHour)
```

<a id="sym-889403"></a>

## UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b51302

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 49 · function

```
FString UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b51302(const FDateTime& InDateTime)
```

Лямбда AST · строки 49–49

```
49 Захват лямбды — []
49 Возвращает InDateTime.ToFormattedString(TEXT("%M"))
```

<a id="sym-889404"></a>

## UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b51402

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 50 · function

```
FString UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b51402(const FDateTime& InDateTime)
```

Лямбда AST · строки 50–50

```
50 Захват лямбды — []
50 Возвращает FString::FromInt(InDateTime.GetMinute())
```

<a id="sym-889405"></a>

## UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b51502

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 51 · function

```
FString UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b51502(const FDateTime& InDateTime)
```

Лямбда AST · строки 51–51

```
51 Захват лямбды — []
51 Возвращает LexToString(InDateTime.GetTicks() / ETimespan::TicksPerMinute)
```

<a id="sym-889406"></a>

## UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b51602

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 52 · function

```
FString UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b51602(const FDateTime& InDateTime)
```

Лямбда AST · строки 52–52

```
52 Захват лямбды — []
52 Возвращает InDateTime.ToFormattedString(TEXT("%S"))
```

<a id="sym-889407"></a>

## UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b51702

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 53 · function

```
FString UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b51702(const FDateTime& InDateTime)
```

Лямбда AST · строки 53–53

```
53 Захват лямбды — []
53 Возвращает FString::FromInt(InDateTime.GetSecond())
```

<a id="sym-889408"></a>

## UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b51802

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 54 · function

```
FString UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b51802(const FDateTime& InDateTime)
```

Лямбда AST · строки 54–54

```
54 Захват лямбды — []
54 Возвращает LexToString(InDateTime.GetTicks() / ETimespan::TicksPerSecond)
```

<a id="sym-889409"></a>

## UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b51902

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 55 · function

```
FString UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b51902(const FDateTime& InDateTime)
```

Лямбда AST · строки 55–55

```
55 Захват лямбды — []
55 Возвращает InDateTime.ToString(TEXT("%s"))
```

<a id="sym-889410"></a>

## UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b51a02

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 56 · function

```
FString UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b51a02(const FDateTime& InDateTime)
```

Лямбда AST · строки 56–56

```
56 Захват лямбды — []
56 Возвращает FString::FromInt(InDateTime.GetMillisecond())
```

<a id="sym-889411"></a>

## UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b51b02

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 57 · function

```
FString UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b51b02(const FDateTime& InDateTime)
```

Лямбда AST · строки 57–57

```
57 Захват лямбды — []
57 Возвращает InDateTime.ToFormattedString(TEXT("%p"))
```

<a id="sym-889412"></a>

## UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b51c02

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 58 · function

```
FString UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b51c02(const FDateTime& InDateTime)
```

Лямбда AST · строки 58–58

```
58 Захват лямбды — []
58 Возвращает InDateTime.ToFormattedString(TEXT("%P"))
```

<a id="sym-889413"></a>

## UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b51d02

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 59 · function

```
FString UPropertyAnimatorClock::UPropertyAnimatorClock::__anonace059b51d02(const FDateTime& InDateTime)
```

Лямбда AST · строки 59–59

```
59 Захват лямбды — []
59 Возвращает LexToString(InDateTime.GetTicks())
```

<a id="sym-889414"></a>

## UPropertyAnimatorClock::SetDisplayFormat

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 63 · function

```
void UPropertyAnimatorClock::SetDisplayFormat(const FString & InDisplayFormat)
```

Выполняет присваивание DisplayFormat из InDisplayFormat. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–66

```
65 Записывает в DisplayFormat значение InDisplayFormat
```

<a id="sym-889415"></a>

## UPropertyAnimatorClock::SetDisplayMask

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 68 · function

```
void UPropertyAnimatorClock::SetDisplayMask(const FString & InPadding)
```

Выполняет присваивание DisplayMask из InPadding. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–71

```
70 Записывает в DisplayMask значение InPadding
```

<a id="sym-889416"></a>

## UPropertyAnimatorClock::FormatDateTime

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 73 · function

```
FString UPropertyAnimatorClock::FormatDateTime(const FDateTime & InDateTime,const FString & InDisplayFormat,const FString & InMask)
```

AST · строки 73–100

```
75 Объявляет — TStringBuilder<256> Builder;
77 Цикл — for (int32 CharIndex = 0; CharIndex < InDisplayFormat.Len(); ++CharIndex)
79   Если (InDisplayFormat[CharIndex] == TEXT('%') && CharIndex + 1 < InDisplayFormat.Len())
81     Если (const TFunction<FString(const FDateTime&)>* Formatter = UE::Private::Animator::FormatFunctions.Find(InDisplayFormat[CharIndex + 1]))
83       Вызывает Builder.Append((*Formatter)(InDateTime))
86     Операция — ++CharIndex
88   Иначе
90     Вызывает Builder.AppendChar(InDisplayFormat[CharIndex])
94 Если (Builder.Len() < InMask.Len())
96   Вызывает Builder.Prepend(InMask.Left(InMask.Len() - Builder.Len()))
99 Возвращает FString(Builder)
```

<a id="sym-889417"></a>

## UPropertyAnimatorClock::OnAnimatorRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 102 · function

```
void UPropertyAnimatorClock::OnAnimatorRegistered(FPropertyAnimatorCoreMetadata & InMetadata)
```

AST · строки 102–108

```
104 Вызывает Super::OnAnimatorRegistered(InMetadata)
106 Записывает в InMetadata.Name значение TEXT("Clock")
107 Записывает в InMetadata.DisplayName значение LOCTEXT("AnimatorDisplayName", "Clock")
```

<a id="sym-889418"></a>

## UPropertyAnimatorClock::EvaluateProperties

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 110 · function

```
void UPropertyAnimatorClock::EvaluateProperties(FInstancedPropertyBag & InParameters)
```

AST · строки 110–132

```
112 Объявляет — const double TimeElapsed = InParameters.GetValueDouble(TimeElapsedParameterName).GetValue();
114 Объявляет — const FTimespan ElapsedTimeSpan = FTimespan::FromSeconds(TimeElapsed);
115 Объявляет — const FDateTime DateTime(ElapsedTimeSpan > FTimespan::Zero() ? ElapsedTimeSpan.GetTicks() : 0);
116 Объявляет — const FString FormattedDateTime = FormatDateTime(DateTime, DisplayFormat, DisplayMask);
118 Вызывает EvaluateEachLinkedProperty([this, FormattedDateTime]( UPropertyAnimatorCoreContext* InContext , const FPropertyAnimatorCoreData& InResolvedProperty , FInstancedPropertyBag& InEvaluatedValues , int32 InRangeIndex , int32 InRangeMax)->bool { const FName PropertyHash = InResolvedProperty.GetLocatorPathHash(); InEvaluatedValues.AddProperty(PropertyHash, EPropertyBagPropertyType::String); InEvaluatedValues.SetValueString(PropertyHash, FormattedDateTime); return true; })
```

<a id="sym-889419"></a>

## UPropertyAnimatorClock::EvaluateProperties::__anonace059b51e02

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 124 · function

```
bool UPropertyAnimatorClock::EvaluateProperties::__anonace059b51e02( UPropertyAnimatorCoreContext* InContext , const FPropertyAnimatorCoreData& InResolvedProperty , FInstancedPropertyBag& InEvaluatedValues , int32 InRangeIndex , int32 InRangeMax)
```

Лямбда AST · строки 124–131

```
118 Захват лямбды — [this, FormattedDateTime]
125 Объявляет — const FName PropertyHash = InResolvedProperty.GetLocatorPathHash();
127 Вызывает InEvaluatedValues.AddProperty(PropertyHash, EPropertyBagPropertyType::String)
128 Вызывает InEvaluatedValues.SetValueString(PropertyHash, FormattedDateTime)
130 Возвращает true
```

<a id="sym-889420"></a>

## UPropertyAnimatorClock::ImportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 134 · function

```
bool UPropertyAnimatorClock::ImportPreset(const UPropertyAnimatorCorePresetBase * InPreset,const TSharedRef<FPropertyAnimatorCorePresetArchive> & InValue)
```

AST · строки 134–152

```
136 Если (Super::ImportPreset(InPreset, InValue) && InValue->IsObject())
138   Объявляет — const TSharedPtr<FPropertyAnimatorCorePresetObjectArchive> AnimatorArchive = InValue->AsMutableObject();
140   Объявляет — FString DisplayFormatValue = DisplayFormat;
141   Вызывает AnimatorArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorClock, DisplayFormat), DisplayFormatValue)
142   Вызывает SetDisplayFormat(DisplayFormatValue)
144   Объявляет — FString DisplayMaskValue = DisplayMask;
145   Вызывает AnimatorArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorClock, DisplayMask), DisplayMaskValue)
146   Вызывает SetDisplayMask(DisplayMaskValue)
148   Возвращает true
151 Возвращает false
```

<a id="sym-889421"></a>

## UPropertyAnimatorClock::ExportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorClock.cpp, строка 154 · function

```
bool UPropertyAnimatorClock::ExportPreset(const UPropertyAnimatorCorePresetBase * InPreset,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

AST · строки 154–167

```
156 Если (Super::ExportPreset(InPreset, OutValue) && OutValue->IsObject())
158   Объявляет — const TSharedPtr<FPropertyAnimatorCorePresetObjectArchive> AnimatorArchive = OutValue->AsMutableObject();
160   Вызывает AnimatorArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorClock, DisplayFormat), DisplayFormat)
161   Вызывает AnimatorArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorClock, DisplayMask), DisplayMask)
163   Возвращает true
166 Возвращает false
```

<a id="sym-889422"></a>

## FPropertyAnimatorCounterFormat::EnsureCharactersLength

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCounter.cpp, строка 11 · function

```
void FPropertyAnimatorCounterFormat::EnsureCharactersLength()
```

AST · строки 11–27

```
13 Если (DecimalCharacter.Len() > 1)
15   Вызывает DecimalCharacter.RemoveAt(1, DecimalCharacter.Len() - 1)
18 Если (PaddingCharacter.Len() > 1)
20   Вызывает PaddingCharacter.RemoveAt(1, PaddingCharacter.Len() - 1)
23 Если (GroupingCharacter.Len() > 1)
25   Вызывает GroupingCharacter.RemoveAt(1, GroupingCharacter.Len() - 1)
```

<a id="sym-889423"></a>

## FPropertyAnimatorCounterFormat::FormatNumber

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCounter.cpp, строка 29 · function

```
FString FPropertyAnimatorCounterFormat::FormatNumber(double InNumber) const
```

AST · строки 29–118

```
31 Объявляет — const bool bPositive = InNumber >= 0;
32 Записывает в InNumber значение FMath::Abs(InNumber)
34 Если (RoundingMode != EPropertyAnimatorCounterRoundingMode::None)
36   Выбор ветви — switch (RoundingMode)
38     Ветка EPropertyAnimatorCounterRoundingMode::Round
39       Записывает в InNumber значение FMath::RoundToDouble(InNumber)
40       Выходит из ближайшего цикла или switch — break;
41     Ветка EPropertyAnimatorCounterRoundingMode::Floor
42       Записывает в InNumber значение FMath::FloorToDouble(InNumber)
43       Выходит из ближайшего цикла или switch — break;
44     Ветка EPropertyAnimatorCounterRoundingMode::Ceil
45       Записывает в InNumber значение FMath::CeilToDouble(InNumber)
46       Выходит из ближайшего цикла или switch — break;
47     Ветка default
48       Выходит из ближайшего цикла или switch — break;
52 Объявляет — const int32 IntegerCount = MinIntegerCount;
53 Объявляет — const int32 DecimalCount = MaxDecimalCount;
55 Объявляет — FString IntegerPart = LexToString(FMath::TruncToInt(InNumber));
56 Объявляет — FString DecimalPart;
58 Если (IntegerPart.Len() > IntegerCount && bTruncate)
60   Вызывает IntegerPart.RemoveAt(0, IntegerPart.Len() - IntegerCount)
63 Если (DecimalCount > 0)
65   Записывает в DecimalPart значение FString::SanitizeFloat(FMath::Fractional(InNumber))
67   Вызывает DecimalPart.RemoveFromStart(TEXT("0."))
69   Если (DecimalPart.Len() < DecimalCount)
71     Вызывает DecimalPart.InsertAt(DecimalPart.Len() - 1, FString::ChrN(DecimalCount - DecimalPart.Len(), TEXT('0')))
74   Если (DecimalPart.Len() > DecimalCount)
76     Вызывает DecimalPart.RemoveAt(DecimalCount, DecimalPart.Len())
79   Если (!DecimalCharacter.IsEmpty())
81     Вызывает DecimalPart.InsertAt(0, DecimalCharacter[0])
85 Если (!PaddingCharacter.IsEmpty() && IntegerPart.Len() < IntegerCount)
87   Вызывает IntegerPart.InsertAt(0, FString::ChrN(IntegerCount - IntegerPart.Len(), PaddingCharacter[0]))
90 Если (!GroupingCharacter.IsEmpty() && GroupingSize > 0)
92   Объявляет — int32 ThousandsIndex = IntegerPart.Len() - 1;
93   Объявляет — int32 ThousandsCount = 0;
94   Цикл с условием — while (ThousandsIndex > 0)
96     Если (IntegerPart[ThousandsIndex] != TEXT('.'))
98       Операция — ThousandsCount++
100       Если (FMath::Modulo(ThousandsCount, GroupingSize) == 0 && ThousandsIndex != 0)
102         Вызывает IntegerPart.InsertAt(ThousandsIndex, GroupingCharacter[0])
106     Операция — ThousandsIndex--
110 Объявляет — FString NumberString = IntegerPart + DecimalPart;
112 Если (bUseSign)
114   Вызывает NumberString.InsertAt(0, bPositive ? TEXT('+') : TEXT('-'))
117 Возвращает NumberString
```

<a id="sym-889424"></a>

## UPropertyAnimatorCounter::UPropertyAnimatorCounter

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCounter.cpp, строка 120 · function

```
UPropertyAnimatorCounter::UPropertyAnimatorCounter()
```

AST · строки 120–131

```
122 Если (!IsTemplate())
124   Объявляет — const TArray<FName> AvailableNames = GetAvailableFormatNames();
126   Если (!AvailableNames.IsEmpty())
128     Записывает в PresetFormatName значение AvailableNames[0]
```

<a id="sym-889425"></a>

## UPropertyAnimatorCounter::SetDisplayPattern

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCounter.cpp, строка 133 · function

```
void UPropertyAnimatorCounter::SetDisplayPattern(const FText & InPattern)
```

Выполняет присваивание DisplayPattern из InPattern. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 133–136

```
135 Записывает в DisplayPattern значение InPattern
```

<a id="sym-889426"></a>

## UPropertyAnimatorCounter::SetUseCustomFormat

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCounter.cpp, строка 138 · function

```
void UPropertyAnimatorCounter::SetUseCustomFormat(bool bInUseCustom)
```

AST · строки 138–147

```
140 Если (bUseCustomFormat == bInUseCustom)
142   Завершает вызов без значения
145 Записывает в bUseCustomFormat значение bInUseCustom
146 Вызывает OnUseCustomFormatChanged()
```

<a id="sym-889427"></a>

## UPropertyAnimatorCounter::SetPresetFormatName

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCounter.cpp, строка 149 · function

```
void UPropertyAnimatorCounter::SetPresetFormatName(FName InPresetName)
```

AST · строки 149–162

```
151 Если (InPresetName.IsEqual(PresetFormatName))
153   Завершает вызов без значения
156 Если (!GetAvailableFormatNames().Contains(InPresetName))
158   Завершает вызов без значения
161 Записывает в PresetFormatName значение InPresetName
```

<a id="sym-889428"></a>

## UPropertyAnimatorCounter::SetCustomFormat

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCounter.cpp, строка 164 · function

```
void UPropertyAnimatorCounter::SetCustomFormat(const FPropertyAnimatorCounterFormat * InFormat)
```

AST · строки 164–176

```
166 Если (InFormat)
168   Записывает в CustomFormat значение TInstancedStruct<FPropertyAnimatorCounterFormat>::Make(*InFormat)
170 Иначе
172   Вызывает CustomFormat.Reset()
175 Вызывает OnCustomFormatChanged()
```

<a id="sym-889429"></a>

## UPropertyAnimatorCounter::GetCustomFormat

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCounter.cpp, строка 178 · function

```
const FPropertyAnimatorCounterFormat * UPropertyAnimatorCounter::GetCustomFormat() const
```

AST · строки 178–181

```
180 Возвращает CustomFormat.GetPtr<FPropertyAnimatorCounterFormat>()
```

<a id="sym-889430"></a>

## UPropertyAnimatorCounter::FormatNumber

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCounter.cpp, строка 183 · function

```
FString UPropertyAnimatorCounter::FormatNumber(double InNumber) const
```

AST · строки 183–193

```
185 Объявляет — FText Output = FText::GetEmpty();
187 Если (const FPropertyAnimatorCounterFormat* Format = GetFormat())
189   Записывает в Output значение FText::Format(DisplayPattern, FText::FromString(Format->FormatNumber(InNumber)))
192 Возвращает Output.ToString()
```

<a id="sym-889431"></a>

## UPropertyAnimatorCounter::GetFormat

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCounter.cpp, строка 195 · function

```
const FPropertyAnimatorCounterFormat * UPropertyAnimatorCounter::GetFormat() const
```

AST · строки 195–208

```
197 Если (bUseCustomFormat)
199   Возвращает CustomFormat.GetPtr<FPropertyAnimatorCounterFormat>()
202 Если (const UPropertyAnimatorSettings* AnimatorSettings = GetDefault<UPropertyAnimatorSettings>())
204   Возвращает AnimatorSettings->GetCounterFormat(PresetFormatName)
207 Возвращает nullptr
```

<a id="sym-889432"></a>

## UPropertyAnimatorCounter::GetUseCustomFormatPropertyName

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCounter.cpp, строка 211 · function

```
FName UPropertyAnimatorCounter::GetUseCustomFormatPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UPropertyAnimatorCounter, bUseCustomFormat. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает GET_MEMBER_NAME_CHECKED(UPropertyAnimatorCounter, bUseCustomFormat)
```

<a id="sym-889433"></a>

## UPropertyAnimatorCounter::PostEditChangeProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCounter.cpp, строка 216 · function

```
void UPropertyAnimatorCounter::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 216–232

```
218 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
220 Объявляет — const FName MemberName = InPropertyChangedEvent.GetMemberPropertyName();
223 Если (InPropertyChangedEvent.Property && InPropertyChangedEvent.Property->GetOwnerStruct() == FPropertyAnimatorCounterFormat::StaticStruct())
226   Вызывает OnCustomFormatChanged()
228 Иначе
228   Если (MemberName == GET_MEMBER_NAME_CHECKED(UPropertyAnimatorCounter, bUseCustomFormat))
230     Вызывает OnUseCustomFormatChanged()
```

<a id="sym-889434"></a>

## UPropertyAnimatorCounter::OpenPropertyAnimatorSettings

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCounter.cpp, строка 234 · function

```
void UPropertyAnimatorCounter::OpenPropertyAnimatorSettings()
```

AST · строки 234–240

```
236 Если (const UPropertyAnimatorSettings* AnimatorSettings = GetDefault<UPropertyAnimatorSettings>())
238   Вызывает AnimatorSettings->OpenSettings()
```

<a id="sym-889435"></a>

## UPropertyAnimatorCounter::SaveCustomFormatAsPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCounter.cpp, строка 242 · function

```
void UPropertyAnimatorCounter::SaveCustomFormatAsPreset()
```

AST · строки 242–256

```
244 Если (const FPropertyAnimatorCounterFormat* Format = CustomFormat.GetPtr<FPropertyAnimatorCounterFormat>())
246   Если (UPropertyAnimatorSettings* AnimatorSettings = GetMutableDefault<UPropertyAnimatorSettings>())
248     Если (AnimatorSettings->AddCounterFormat(*Format))
250       Записывает в PresetFormatName значение Format->FormatName
251       Записывает в bUseCustomFormat значение false
252       Вызывает CustomFormat.Reset()
```

<a id="sym-889436"></a>

## UPropertyAnimatorCounter::OnAnimatorRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCounter.cpp, строка 259 · function

```
void UPropertyAnimatorCounter::OnAnimatorRegistered(FPropertyAnimatorCoreMetadata & InMetadata)
```

AST · строки 259–265

```
261 Вызывает Super::OnAnimatorRegistered(InMetadata)
263 Записывает в InMetadata.Name значение TEXT("Counter")
264 Записывает в InMetadata.DisplayName значение LOCTEXT("AnimatorDisplayName", "Counter")
```

<a id="sym-889437"></a>

## UPropertyAnimatorCounter::EvaluateProperties

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCounter.cpp, строка 267 · function

```
void UPropertyAnimatorCounter::EvaluateProperties(FInstancedPropertyBag & InParameters)
```

AST · строки 267–285

```
269 Объявляет — const double TimeElapsed = InParameters.GetValueDouble(TimeElapsedParameterName).GetValue();
271 Вызывает EvaluateEachLinkedProperty([this, TimeElapsed]( UPropertyAnimatorCoreContext* InContext , const FPropertyAnimatorCoreData& InResolvedProperty , FInstancedPropertyBag& InEvaluatedValues , int32 InRangeIndex , int32 InRangeMax)->bool { const FName PropertyHash = InResolvedProperty.GetLocatorPathHash(); InEvaluatedValues.AddProperty(PropertyHash, EPropertyBagPropertyType::String); InEvaluatedValues.SetValueString(PropertyHash, FormatNumber(TimeElapsed)); return true; })
```

<a id="sym-889438"></a>

## UPropertyAnimatorCounter::EvaluateProperties::__anon8a3f0d890102

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCounter.cpp, строка 277 · function

```
bool UPropertyAnimatorCounter::EvaluateProperties::__anon8a3f0d890102( UPropertyAnimatorCoreContext* InContext , const FPropertyAnimatorCoreData& InResolvedProperty , FInstancedPropertyBag& InEvaluatedValues , int32 InRangeIndex , int32 InRangeMax)
```

Лямбда AST · строки 277–284

```
271 Захват лямбды — [this, TimeElapsed]
278 Объявляет — const FName PropertyHash = InResolvedProperty.GetLocatorPathHash();
280 Вызывает InEvaluatedValues.AddProperty(PropertyHash, EPropertyBagPropertyType::String)
281 Вызывает InEvaluatedValues.SetValueString(PropertyHash, FormatNumber(TimeElapsed))
283 Возвращает true
```

<a id="sym-889439"></a>

## UPropertyAnimatorCounter::ImportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCounter.cpp, строка 287 · function

```
bool UPropertyAnimatorCounter::ImportPreset(const UPropertyAnimatorCorePresetBase * InPreset,const TSharedRef<FPropertyAnimatorCorePresetArchive> & InValue)
```

AST · строки 287–338

```
289 Если (Super::ImportPreset(InPreset, InValue) && InValue->IsObject())
291   Объявляет — const TSharedPtr<FPropertyAnimatorCorePresetObjectArchive> AnimatorArchive = InValue->AsMutableObject();
293   Объявляет — FString DisplayPatternValue = DisplayPattern.ToString();
294   Вызывает AnimatorArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCounter, DisplayPattern), DisplayPatternValue)
295   Вызывает SetDisplayPattern(FText::FromString(DisplayPatternValue))
297   Объявляет — FString PresetFormatNameValue = PresetFormatName.ToString();
298   Вызывает AnimatorArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCounter, PresetFormatName), PresetFormatNameValue)
299   Объявляет — FName NewPresetFormatName(PresetFormatNameValue);
300   Вызывает SetPresetFormatName(NewPresetFormatName)
302   Если (!PresetFormatName.IsEqual(NewPresetFormatName))
304     Объявляет — FPropertyAnimatorCounterFormat Format;
305     Записывает в Format.FormatName значение NewPresetFormatName
307     Объявляет — uint64 IntegerCount = Format.MinIntegerCount;
308     Вызывает AnimatorArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(FPropertyAnimatorCounterFormat, MinIntegerCount), IntegerCount)
309     Записывает в Format.MinIntegerCount значение IntegerCount
311     Объявляет — uint64 DecimalCount = Format.MaxDecimalCount;
312     Вызывает AnimatorArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(FPropertyAnimatorCounterFormat, MaxDecimalCount), DecimalCount)
313     Записывает в Format.MaxDecimalCount значение DecimalCount
315     Объявляет — uint64 GroupingSize = Format.GroupingSize;
316     Вызывает AnimatorArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(FPropertyAnimatorCounterFormat, GroupingSize), GroupingSize)
317     Записывает в Format.GroupingSize значение GroupingSize
319     Вызывает AnimatorArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(FPropertyAnimatorCounterFormat, DecimalCharacter), Format.DecimalCharacter)
320     Вызывает AnimatorArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(FPropertyAnimatorCounterFormat, GroupingCharacter), Format.GroupingCharacter)
321     Вызывает AnimatorArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(FPropertyAnimatorCounterFormat, PaddingCharacter), Format.PaddingCharacter)
323     Объявляет — uint64 RoundingModeValue = static_cast<uint64>(Format.RoundingMode);
324     Вызывает AnimatorArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(FPropertyAnimatorCounterFormat, RoundingMode), RoundingModeValue)
325     Записывает в Format.RoundingMode значение static_cast<EPropertyAnimatorCounterRoundingMode>(RoundingModeValue)
327     Вызывает AnimatorArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(FPropertyAnimatorCounterFormat, bUseSign), Format.bUseSign)
328     Вызывает AnimatorArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(FPropertyAnimatorCounterFormat, bTruncate), Format.bTruncate)
330     Вызывает SetUseCustomFormat(true)
331     Вызывает SetCustomFormat(&Format)
334   Возвращает true
337 Возвращает false
```

<a id="sym-889440"></a>

## UPropertyAnimatorCounter::ExportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCounter.cpp, строка 340 · function

```
bool UPropertyAnimatorCounter::ExportPreset(const UPropertyAnimatorCorePresetBase * InPreset,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

AST · строки 340–366

```
342 Если (Super::ExportPreset(InPreset, OutValue) && OutValue->IsObject())
344   Объявляет — const TSharedPtr<FPropertyAnimatorCorePresetObjectArchive> AnimatorArchive = OutValue->AsMutableObject();
346   Вызывает AnimatorArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCounter, DisplayPattern), DisplayPattern.ToString())
348   Если (const FPropertyAnimatorCounterFormat* Format = GetFormat())
350     Вызывает AnimatorArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCounter, PresetFormatName), bUseCustomFormat ? Format->FormatName.ToString() : PresetFormatName.ToString())
351     Вызывает AnimatorArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(FPropertyAnimatorCounterFormat, MinIntegerCount), static_cast<uint64>(Format->MinIntegerCount))
352     Вызывает AnimatorArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(FPropertyAnimatorCounterFormat, MaxDecimalCount), static_cast<uint64>(Format->MaxDecimalCount))
353     Вызывает AnimatorArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(FPropertyAnimatorCounterFormat, GroupingSize), static_cast<uint64>(Format->GroupingSize))
354     Вызывает AnimatorArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(FPropertyAnimatorCounterFormat, DecimalCharacter), Format->DecimalCharacter)
355     Вызывает AnimatorArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(FPropertyAnimatorCounterFormat, GroupingCharacter), Format->GroupingCharacter)
356     Вызывает AnimatorArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(FPropertyAnimatorCounterFormat, PaddingCharacter), Format->PaddingCharacter)
357     Вызывает AnimatorArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(FPropertyAnimatorCounterFormat, RoundingMode), static_cast<uint64>(Format->RoundingMode))
358     Вызывает AnimatorArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(FPropertyAnimatorCounterFormat, bUseSign), Format->bUseSign)
359     Вызывает AnimatorArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(FPropertyAnimatorCounterFormat, bTruncate), Format->bTruncate)
362   Возвращает true
365 Возвращает false
```

<a id="sym-889441"></a>

## UPropertyAnimatorCounter::GetAvailableFormatNames

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCounter.cpp, строка 368 · function

```
TArray<FName> UPropertyAnimatorCounter::GetAvailableFormatNames() const
```

AST · строки 368–378

```
370 Объявляет — TArray<FName> FormatNames;
372 Если (const UPropertyAnimatorSettings* AnimatorSettings = GetDefault<UPropertyAnimatorSettings>())
374   Записывает в FormatNames значение AnimatorSettings->GetCounterFormatNames().Array()
377 Возвращает FormatNames
```

<a id="sym-889442"></a>

## UPropertyAnimatorCounter::OnCustomFormatChanged

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCounter.cpp, строка 380 · function

```
void UPropertyAnimatorCounter::OnCustomFormatChanged()
```

AST · строки 380–386

```
382 Если (FPropertyAnimatorCounterFormat* Format = CustomFormat.GetMutablePtr<FPropertyAnimatorCounterFormat>())
384   Вызывает Format->EnsureCharactersLength()
```

<a id="sym-889443"></a>

## UPropertyAnimatorCounter::OnUseCustomFormatChanged

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCounter.cpp, строка 388 · function

```
void UPropertyAnimatorCounter::OnUseCustomFormatChanged()
```

AST · строки 388–398

```
391 Если (bUseCustomFormat && !CustomFormat.IsValid())
393   Если (const UPropertyAnimatorSettings* AnimatorSettings = GetDefault<UPropertyAnimatorSettings>())
395     Записывает в CustomFormat значение TInstancedStruct<FPropertyAnimatorCounterFormat>::Make(*AnimatorSettings->GetCounterFormat(PresetFormatName))
```

<a id="sym-889444"></a>

## UPropertyAnimatorCurve::UPropertyAnimatorCurve

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCurve.cpp, строка 12 · function

```
UPropertyAnimatorCurve::UPropertyAnimatorCurve()
```

AST · строки 12–28

```
14 Объявляет — static const ConstructorHelpers::FObjectFinder<UPropertyAnimatorWaveCurve> BaseCurve(TEXT("/Script/PropertyAnimator.PropertyAnimatorWaveCurve'/PropertyAnimator/Waves/Constant.Constant'"));
16 Если (BaseCurve.Succeeded())
18   Записывает в WaveCurve значение BaseCurve.Object
21 Объявляет — static const ConstructorHelpers::FObjectFinder<UPropertyAnimatorEaseCurve> LinearCurve(TEXT("/Script/PropertyAnimator.PropertyAnimatorEaseCurve'/PropertyAnimator/Eases/Linear.Linear'"));
23 Если (LinearCurve.Succeeded())
25   Записывает в EaseIn.EaseCurve значение LinearCurve.Object
26   Записывает в EaseOut.EaseCurve значение LinearCurve.Object
```

<a id="sym-889445"></a>

## UPropertyAnimatorCurve::SetWaveCurve

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCurve.cpp, строка 30 · function

```
void UPropertyAnimatorCurve::SetWaveCurve(UPropertyAnimatorWaveCurve * InCurve)
```

Выполняет присваивание WaveCurve из InCurve. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–33

```
32 Записывает в WaveCurve значение InCurve
```

<a id="sym-889446"></a>

## UPropertyAnimatorCurve::SetEaseInEnabled

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCurve.cpp, строка 35 · function

```
void UPropertyAnimatorCurve::SetEaseInEnabled(bool bInEnabled)
```

Выполняет присваивание bEaseInEnabled из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–38

```
37 Записывает в bEaseInEnabled значение bInEnabled
```

<a id="sym-889447"></a>

## UPropertyAnimatorCurve::SetEaseIn

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCurve.cpp, строка 40 · function

```
void UPropertyAnimatorCurve::SetEaseIn(const FPropertyAnimatorCurveEasing & InEasing)
```

Выполняет присваивание EaseIn из InEasing. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–43

```
42 Записывает в EaseIn значение InEasing
```

<a id="sym-889448"></a>

## UPropertyAnimatorCurve::SetEaseOutEnabled

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCurve.cpp, строка 45 · function

```
void UPropertyAnimatorCurve::SetEaseOutEnabled(bool bInEnabled)
```

Выполняет присваивание bEaseOutEnabled из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–48

```
47 Записывает в bEaseOutEnabled значение bInEnabled
```

<a id="sym-889449"></a>

## UPropertyAnimatorCurve::SetEaseOut

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCurve.cpp, строка 50 · function

```
void UPropertyAnimatorCurve::SetEaseOut(const FPropertyAnimatorCurveEasing & InEasing)
```

Выполняет присваивание EaseOut из InEasing. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–53

```
52 Записывает в EaseOut значение InEasing
```

<a id="sym-889450"></a>

## UPropertyAnimatorCurve::PostEditChangeProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCurve.cpp, строка 56 · function

```
void UPropertyAnimatorCurve::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 56–70

```
58 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
60 Объявляет — const FName MemberName = InPropertyChangedEvent.GetMemberPropertyName();
62 Если (MemberName == GET_MEMBER_NAME_CHECKED(UPropertyAnimatorCurve, EaseIn))
64   Вызывает OnEaseInChanged()
66 Иначе
66   Если (MemberName == GET_MEMBER_NAME_CHECKED(UPropertyAnimatorCurve, EaseOut))
68     Вызывает OnEaseOutChanged()
```

<a id="sym-889451"></a>

## UPropertyAnimatorCurve::OnAnimatorRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCurve.cpp, строка 73 · function

```
void UPropertyAnimatorCurve::OnAnimatorRegistered(FPropertyAnimatorCoreMetadata & InMetadata)
```

AST · строки 73–79

```
75 Вызывает Super::OnAnimatorRegistered(InMetadata)
77 Записывает в InMetadata.Name значение TEXT("Curve")
78 Записывает в InMetadata.DisplayName значение LOCTEXT("AnimatorDisplayName", "Curve")
```

<a id="sym-889452"></a>

## UPropertyAnimatorCurve::EvaluateProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCurve.cpp, строка 81 · function

```
bool UPropertyAnimatorCurve::EvaluateProperty(const FPropertyAnimatorCoreData & InPropertyData,UPropertyAnimatorCoreContext * InContext,FInstancedPropertyBag & InParameters,FInstancedPropertyBag & OutEvaluationResult) const
```

AST · строки 81–126

```
83 Если (!WaveCurve)
85   Возвращает false
88 Объявляет — const FRichCurve& SampleCurve = WaveCurve->FloatCurve;
90 Объявляет — float MinTime = 0;
91 Объявляет — float MaxTime = 0;
92 Вызывает SampleCurve.GetTimeRange(MinTime, MaxTime)
94 Объявляет — float MinValue = 0;
95 Объявляет — float MaxValue = 0;
96 Вызывает SampleCurve.GetValueRange(MinValue, MaxValue)
98 Объявляет — const double TimeElapsed = InParameters.GetValueDouble(TimeElapsedParameterName).GetValue();
99 Объявляет — const double Frequency = InParameters.GetValueDouble(FrequencyParameterName).GetValue();
100 Объявляет — const double Period = 1.0 / Frequency;
102 Объявляет — const double SampleTime = FMath::Wrap(TimeElapsed, 0.0, Period);
103 Объявляет — const float NormalizedSampleTime = FMath::GetMappedRangeValueClamped(FVector2D(0, Period), FVector2D(MinTime, MaxTime), SampleTime);
105 Объявляет — const float SampleValue = SampleCurve.Eval(NormalizedSampleTime);
106 Объявляет — float SampleValueNormalized = FMath::GetMappedRangeValueClamped(FVector2D(MinValue, MaxValue), FVector2D(0, 1), SampleValue);
108 Если (bEaseInEnabled && EaseIn.EaseCurve && SampleTime < EaseIn.EaseDuration)
110   Объявляет — const FRichCurve& EaseCurve = EaseIn.EaseCurve->FloatCurve;
111   Объявляет — const float EaseTimeNormalized = FMath::GetMappedRangeValueClamped(FVector2D(0, EaseIn.EaseDuration), FVector2D(0, 1), SampleTime);
112   Обновляет SampleValueNormalized операцией *= с EaseCurve.Eval(EaseTimeNormalized)
115 Если (bEaseOutEnabled && EaseOut.EaseCurve && SampleTime > (CycleDuration - EaseOut.EaseDuration))
117   Объявляет — const FRichCurve& EaseCurve = EaseOut.EaseCurve->FloatCurve;
118   Объявляет — const float EaseTimeNormalized = 1 - FMath::GetMappedRangeValueClamped(FVector2D(CycleDuration - EaseOut.EaseDuration, CycleDuration), FVector2D(0, 1), SampleTime);
119   Обновляет SampleValueNormalized операцией *= с EaseCurve.Eval(EaseTimeNormalized)
122 Вызывает InParameters.AddProperty(AlphaParameterName, EPropertyBagPropertyType::Float)
123 Вызывает InParameters.SetValueFloat(AlphaParameterName, SampleValueNormalized)
125 Возвращает InContext->EvaluateProperty(InPropertyData, InParameters, OutEvaluationResult)
```

<a id="sym-889453"></a>

## UPropertyAnimatorCurve::ImportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCurve.cpp, строка 128 · function

```
bool UPropertyAnimatorCurve::ImportPreset(const UPropertyAnimatorCorePresetBase * InPreset,const TSharedRef<FPropertyAnimatorCorePresetArchive> & InValue)
```

AST · строки 128–194

```
130 Если (Super::ImportPreset(InPreset, InValue) && InValue->IsObject())
132   Объявляет — TSharedPtr<FPropertyAnimatorCorePresetObjectArchive> AnimatorArchive = InValue->AsMutableObject();
134   Объявляет — FString WaveCurveValue;
135   Вызывает AnimatorArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCurve, WaveCurve), WaveCurveValue)
137   Если (UPropertyAnimatorWaveCurve* Curve = LoadObject<UPropertyAnimatorWaveCurve>(nullptr, *WaveCurveValue))
139     Вызывает SetWaveCurve(Curve)
142   Объявляет — bool bEaseInEnabledValue = bEaseInEnabled;
143   Вызывает AnimatorArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCurve, bEaseInEnabled), bEaseInEnabledValue)
144   Вызывает SetEaseInEnabled(bEaseInEnabledValue)
146   Объявляет — bool bEaseOutEnabledValue = bEaseOutEnabled;
147   Вызывает AnimatorArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCurve, bEaseOutEnabled), bEaseOutEnabledValue)
148   Вызывает SetEaseOutEnabled(bEaseOutEnabledValue)
150   Объявляет — TSharedPtr<FPropertyAnimatorCorePresetArchive> EaseInArchive;
151   Вызывает AnimatorArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCurve, EaseIn), EaseInArchive)
153   Если (const TSharedPtr<FPropertyAnimatorCorePresetObjectArchive> EaseInObject = EaseInArchive->AsMutableObject())
155     Объявляет — FString EaseCurvePath;
156     Вызывает EaseInObject->Get(GET_MEMBER_NAME_STRING_CHECKED(FPropertyAnimatorCurveEasing, EaseCurve), EaseCurvePath)
158     Объявляет — double EaseDuration;
159     Вызывает EaseInObject->Get(GET_MEMBER_NAME_STRING_CHECKED(FPropertyAnimatorCurveEasing, EaseDuration), EaseDuration)
161     Если (UPropertyAnimatorEaseCurve* EaseCurve = LoadObject<UPropertyAnimatorEaseCurve>(nullptr, *EaseCurvePath))
163       Объявляет — FPropertyAnimatorCurveEasing Easing;
164       Записывает в Easing.EaseCurve значение EaseCurve
165       Записывает в Easing.EaseDuration значение EaseDuration
166       Вызывает SetEaseIn(Easing)
170   Объявляет — TSharedPtr<FPropertyAnimatorCorePresetArchive> EaseOutArchive;
171   Вызывает AnimatorArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCurve, EaseOut), EaseOutArchive)
173   Если (const TSharedPtr<FPropertyAnimatorCorePresetObjectArchive> EaseOutObject = EaseOutArchive->AsMutableObject())
175     Объявляет — FString EaseCurvePath;
176     Вызывает EaseOutObject->Get(GET_MEMBER_NAME_STRING_CHECKED(FPropertyAnimatorCurveEasing, EaseCurve), EaseCurvePath)
178     Объявляет — double EaseDuration;
179     Вызывает EaseOutObject->Get(GET_MEMBER_NAME_STRING_CHECKED(FPropertyAnimatorCurveEasing, EaseDuration), EaseDuration)
181     Если (UPropertyAnimatorEaseCurve* EaseCurve = LoadObject<UPropertyAnimatorEaseCurve>(nullptr, *EaseCurvePath))
183       Объявляет — FPropertyAnimatorCurveEasing Easing;
184       Записывает в Easing.EaseCurve значение EaseCurve
185       Записывает в Easing.EaseDuration значение EaseDuration
186       Вызывает SetEaseOut(Easing)
190   Возвращает true
193 Возвращает false
```

<a id="sym-889454"></a>

## UPropertyAnimatorCurve::ExportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCurve.cpp, строка 196 · function

```
bool UPropertyAnimatorCurve::ExportPreset(const UPropertyAnimatorCorePresetBase * InPreset,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

AST · строки 196–230

```
198 Если (Super::ExportPreset(InPreset, OutValue) && OutValue->IsObject())
200   Объявляет — TSharedPtr<FPropertyAnimatorCorePresetObjectArchive> AnimatorArchive = OutValue->AsMutableObject();
202   Если (WaveCurve)
204     Вызывает AnimatorArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCurve, WaveCurve), WaveCurve.GetPath())
207   Вызывает AnimatorArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCurve, bEaseInEnabled), bEaseInEnabled)
208   Вызывает AnimatorArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCurve, bEaseOutEnabled), bEaseOutEnabled)
210   Если (EaseIn.EaseCurve)
212     Объявляет — TSharedRef<FPropertyAnimatorCorePresetObjectArchive> EaseObject = InPreset->GetArchiveImplementation()->CreateObject();
213     Вызывает EaseObject->Set(GET_MEMBER_NAME_STRING_CHECKED(FPropertyAnimatorCurveEasing, EaseCurve), EaseIn.EaseCurve.GetPath())
214     Вызывает EaseObject->Set(GET_MEMBER_NAME_STRING_CHECKED(FPropertyAnimatorCurveEasing, EaseDuration), EaseIn.EaseDuration)
215     Вызывает AnimatorArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCurve, EaseIn), EaseObject)
218   Если (EaseOut.EaseCurve)
220     Объявляет — TSharedRef<FPropertyAnimatorCorePresetObjectArchive> EaseObject = InPreset->GetArchiveImplementation()->CreateObject();
221     Вызывает EaseObject->Set(GET_MEMBER_NAME_STRING_CHECKED(FPropertyAnimatorCurveEasing, EaseCurve), EaseOut.EaseCurve.GetPath())
222     Вызывает EaseObject->Set(GET_MEMBER_NAME_STRING_CHECKED(FPropertyAnimatorCurveEasing, EaseDuration), EaseOut.EaseDuration)
223     Вызывает AnimatorArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCurve, EaseOut), EaseObject)
226   Возвращает true
229 Возвращает false
```

<a id="sym-889455"></a>

## UPropertyAnimatorCurve::OnEaseInChanged

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCurve.cpp, строка 232 · function

```
void UPropertyAnimatorCurve::OnEaseInChanged()
```

AST · строки 232–235

```
234 Записывает в EaseIn.EaseDuration значение FMath::Clamp(EaseIn.EaseDuration, 0, CycleDuration - EaseOut.EaseDuration)
```

<a id="sym-889456"></a>

## UPropertyAnimatorCurve::OnEaseOutChanged

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCurve.cpp, строка 237 · function

```
void UPropertyAnimatorCurve::OnEaseOutChanged()
```

AST · строки 237–240

```
239 Записывает в EaseOut.EaseDuration значение FMath::Clamp(EaseOut.EaseDuration, 0, CycleDuration - EaseIn.EaseDuration)
```

<a id="sym-889457"></a>

## UPropertyAnimatorCurve::OnCycleDurationChanged

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorCurve.cpp, строка 242 · function

```
void UPropertyAnimatorCurve::OnCycleDurationChanged()
```

AST · строки 242–248

```
244 Вызывает Super::OnCycleDurationChanged()
246 Вызывает OnEaseInChanged()
247 Вызывает OnEaseOutChanged()
```

<a id="sym-889458"></a>

## UPropertyAnimatorNumericBase::PostEditChangeProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorNumericBase.cpp, строка 15 · function

```
void UPropertyAnimatorNumericBase::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 15–29

```
17 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
19 Объявляет — const FName MemberName = InPropertyChangedEvent.GetMemberPropertyName();
21 Объявляет — static const FName RandomTimeOffsetName = GET_MEMBER_NAME_CHECKED(UPropertyAnimatorNumericBase, bRandomTimeOffset);
22 Объявляет — static const FName SeedName = GET_MEMBER_NAME_CHECKED(UPropertyAnimatorNumericBase, Seed);
24 Если (MemberName == SeedName || MemberName == RandomTimeOffsetName)
27   Вызывает OnSeedChanged()
```

<a id="sym-889459"></a>

## UPropertyAnimatorNumericBase::SetMagnitude

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorNumericBase.cpp, строка 32 · function

```
void UPropertyAnimatorNumericBase::SetMagnitude(float InMagnitude)
```

AST · строки 32–41

```
34 Если (FMath::IsNearlyEqual(Magnitude, InMagnitude))
36   Завершает вызов без значения
39 Записывает в Magnitude значение InMagnitude
40 Вызывает OnMagnitudeChanged()
```

<a id="sym-889460"></a>

## UPropertyAnimatorNumericBase::SetCycleDuration

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorNumericBase.cpp, строка 43 · function

```
void UPropertyAnimatorNumericBase::SetCycleDuration(float InCycleDuration)
```

AST · строки 43–52

```
45 Если (FMath::IsNearlyEqual(CycleDuration, InCycleDuration))
47   Завершает вызов без значения
50 Записывает в CycleDuration значение InCycleDuration
51 Вызывает OnCycleDurationChanged()
```

<a id="sym-889461"></a>

## UPropertyAnimatorNumericBase::SetCycleGapDuration

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorNumericBase.cpp, строка 54 · function

```
void UPropertyAnimatorNumericBase::SetCycleGapDuration(float InCycleGap)
```

AST · строки 54–57

```
56 Записывает в CycleGapDuration значение FMath::Max(0, InCycleGap)
```

<a id="sym-889462"></a>

## UPropertyAnimatorNumericBase::SetCycleMode

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorNumericBase.cpp, строка 59 · function

```
void UPropertyAnimatorNumericBase::SetCycleMode(EPropertyAnimatorCycleMode InMode)
```

AST · строки 59–68

```
61 Если (CycleMode == InMode)
63   Завершает вызов без значения
66 Записывает в CycleMode значение InMode
67 Вызывает OnCycleModeChanged()
```

<a id="sym-889463"></a>

## UPropertyAnimatorNumericBase::SetRandomTimeOffset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorNumericBase.cpp, строка 70 · function

```
void UPropertyAnimatorNumericBase::SetRandomTimeOffset(bool bInOffset)
```

AST · строки 70–79

```
72 Если (bRandomTimeOffset == bInOffset)
74   Завершает вызов без значения
77 Записывает в bRandomTimeOffset значение bInOffset
78 Вызывает OnSeedChanged()
```

<a id="sym-889464"></a>

## UPropertyAnimatorNumericBase::SetSeed

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorNumericBase.cpp, строка 81 · function

```
void UPropertyAnimatorNumericBase::SetSeed(int32 InSeed)
```

AST · строки 81–90

```
83 Если (Seed == InSeed)
85   Завершает вызов без значения
88 Записывает в Seed значение InSeed
89 Вызывает OnSeedChanged()
```

<a id="sym-889465"></a>

## UPropertyAnimatorNumericBase::GetPropertyContextClass

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorNumericBase.cpp, строка 92 · function

```
TSubclassOf<UPropertyAnimatorCoreContext> UPropertyAnimatorNumericBase::GetPropertyContextClass(const FPropertyAnimatorCoreData & InProperty)
```

AST · строки 92–110

```
94 Если (InProperty.IsA<FStructProperty>())
96   Объявляет — const FName TypeName = InProperty.GetLeafPropertyTypeName();
98   Если (TypeName == NAME_Rotator)
100     Возвращает UPropertyAnimatorRotatorContext::StaticClass()
103   Если (TypeName == NAME_Vector)
105     Возвращает UPropertyAnimatorVectorContext::StaticClass()
109 Возвращает UPropertyAnimatorFloatContext::StaticClass()
```

<a id="sym-889466"></a>

## UPropertyAnimatorNumericBase::IsPropertySupported

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorNumericBase.cpp, строка 112 · function

```
EPropertyAnimatorPropertySupport UPropertyAnimatorNumericBase::IsPropertySupported(const FPropertyAnimatorCoreData & InPropertyData) const
```

AST · строки 112–147

```
114 Объявляет — const FName TypeName = InPropertyData.GetLeafPropertyTypeName();
116 Если (InPropertyData.IsA<FFloatProperty>() || InPropertyData.IsA<FDoubleProperty>())
118   Возвращает EPropertyAnimatorPropertySupport::Complete
121 Если (InPropertyData.IsA<FStructProperty>())
123   Если (TypeName == NAME_Rotator)
125     Возвращает EPropertyAnimatorPropertySupport::Complete
128   Если (TypeName == NAME_Vector)
130     Возвращает EPropertyAnimatorPropertySupport::Complete
135 Если (UPropertyAnimatorCoreSubsystem* AnimatorSubsystem = UPropertyAnimatorCoreSubsystem::Get())
137   Объявляет — static const FPropertyBagPropertyDesc AnimatorTypeDesc("", EPropertyBagPropertyType::Float);
138   Объявляет — const FPropertyBagPropertyDesc PropertyTypeDesc("", InPropertyData.GetLeafProperty());
140   Если (AnimatorSubsystem->IsConversionSupported(AnimatorTypeDesc, PropertyTypeDesc))
142     Возвращает EPropertyAnimatorPropertySupport::Incomplete
146 Возвращает Super::IsPropertySupported(InPropertyData)
```

<a id="sym-889467"></a>

## UPropertyAnimatorNumericBase::EvaluateProperties

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorNumericBase.cpp, строка 149 · function

```
void UPropertyAnimatorNumericBase::EvaluateProperties(FInstancedPropertyBag & InParameters)
```

AST · строки 149–279

```
151 Объявляет — const float AnimatorMagnitude = Magnitude * InParameters.GetValueFloat(MagnitudeParameterName).GetValue();
152 Объявляет — double TimeElapsed = InParameters.GetValueDouble(TimeElapsedParameterName).GetValue();
153 Записывает в RandomStream значение FRandomStream(Seed)
155 Вызывает EvaluateEachLinkedProperty([this, &TimeElapsed, &AnimatorMagnitude, &InParameters]( UPropertyAnimatorCoreContext* InOptions , const FPropertyAnimatorCoreData& InResolvedProperty , FInstancedPropertyBag& InEvaluatedValues , int32 InRangeIndex , int32 InRangeMax)->bool { const double RandomTimeOffset = bRandomTimeOffset ? RandomStream.GetFraction() : 0; const int32 RangeIndex = InRangeIndex + 1; const int32 RangeMax = InRangeMax + 1; const double TimeOffset = InOptions->GetTimeOffset() / RangeMax; double PropertyTimeElapsed = TimeElapsed + RandomTimeOffset; double Frequency = CycleDuration != 0 ? 1.0 / static_cast<double>(CycleDuration) : 0.0; // handle time offset for range if (TimeOffset >= 0.0) { // positive offset: last element starts first PropertyTimeElapsed += RangeIndex * TimeOffset; } else { // negative offset: first element starts first PropertyTimeElapsed += (InRangeMax - InRangeIndex) * FMath::Abs(TimeOffset); } // wrap for do once if (CycleMode == EPropertyAnimatorCycleMode::DoOnce) { if (PropertyTimeElapsed < 0.0) { PropertyTimeElapsed = 0.0; } else if (PropertyTimeElapsed > CycleDuration) { PropertyTimeElapsed = CycleDuration - UE_KINDA_SMALL_NUMBER; } } else { // wrap negative time if (PropertyTimeElapsed < 0.0) { double Period = CycleDuration + CycleGapDuration; if (CycleMode == EPropertyAnimatorCycleMode::PingPong) { Period = 2.0 * CycleDuration + 2.0 * CycleGapDuration; } PropertyTimeElapsed = FMath::Wrap(PropertyTimeElapsed, 0.0, Period); if (PropertyTimeElapsed < 0.0) { PropertyTimeElapsed += Period; } } if (CycleMode == EPropertyAnimatorCycleMode::Loop) { const double Period = CycleDuration + CycleGapDuration - UE_KINDA_SMALL_NUMBER; const double TimeInPeriod = FMath::Wrap(PropertyTimeElapsed, 0.0, Period); if (TimeInPeriod <= CycleDuration) { // active phase PropertyTimeElapsed = TimeInPeriod; } else { // gap phase PropertyTimeElapsed = CycleDuration - UE_KINDA_SMALL_NUMBER; } } else if (CycleMode == EPropertyAnimatorCycleMode::PingPong) { const double Period = 2.0 * CycleDuration + 2.0 * CycleGapDuration - UE_KINDA_SMALL_NUMBER; const double TimeInPeriod = FMath::Wrap(PropertyTimeElapsed, 0.0, Period); if (TimeInPeriod < CycleDuration) { // forward phase PropertyTimeElapsed = TimeInPeriod; } else if (TimeInPeriod < CycleDuration + CycleGapDuration) { // forward gap hold PropertyTimeElapsed = CycleDuration - UE_KINDA_SMALL_NUMBER; } else if (TimeInPeriod < 2.0 * CycleDuration + CycleGapDuration) { // backward phase PropertyTimeElapsed = 2.0 * CycleDuration + CycleGapDuration - TimeInPeriod; } else { // backward gap hold PropertyTimeElapsed = 0.0; } } else if (CycleMode == EPropertyAnimatorCycleMode::None) { Frequency = 1; } } if (Magnitude != 0 && CycleDuration > 0 && InOptions->GetMagnitude() != 0) { // Frequency InParameters.AddProperty(FrequencyParameterName, EPropertyBagPropertyType::Float); InParameters.SetValueFloat(FrequencyParameterName, Frequency); // Time Elapsed InParameters.SetValueDouble(TimeElapsedParameterName, PropertyTimeElapsed); // Magnitude InParameters.SetValueFloat(MagnitudeParameterName, AnimatorMagnitude * InOptions->GetMagnitude()); return EvaluateProperty(InResolvedProperty, InOptions, InParameters, InEvaluatedValues); } return false; })
```

<a id="sym-889468"></a>

## UPropertyAnimatorNumericBase::EvaluateProperties::__anonce62e3770102

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorNumericBase.cpp, строка 161 · function

```
bool UPropertyAnimatorNumericBase::EvaluateProperties::__anonce62e3770102( UPropertyAnimatorCoreContext* InOptions , const FPropertyAnimatorCoreData& InResolvedProperty , FInstancedPropertyBag& InEvaluatedValues , int32 InRangeIndex , int32 InRangeMax)
```

Лямбда AST · строки 161–278

```
155 Захват лямбды — [this, &TimeElapsed, &AnimatorMagnitude, &InParameters]
162 Объявляет — const double RandomTimeOffset = bRandomTimeOffset ? RandomStream.GetFraction() : 0;
164 Объявляет — const int32 RangeIndex = InRangeIndex + 1;
165 Объявляет — const int32 RangeMax = InRangeMax + 1;
166 Объявляет — const double TimeOffset = InOptions->GetTimeOffset() / RangeMax;
167 Объявляет — double PropertyTimeElapsed = TimeElapsed + RandomTimeOffset;
168 Объявляет — double Frequency = CycleDuration != 0 ? 1.0 / static_cast<double>(CycleDuration) : 0.0;
171 Если (TimeOffset >= 0.0)
174   Обновляет PropertyTimeElapsed операцией += с RangeIndex * TimeOffset
176 Иначе
179   Обновляет PropertyTimeElapsed операцией += с (InRangeMax - InRangeIndex) * FMath::Abs(TimeOffset)
183 Если (CycleMode == EPropertyAnimatorCycleMode::DoOnce)
185   Если (PropertyTimeElapsed < 0.0)
187     Записывает в PropertyTimeElapsed значение 0.0
189   Иначе
189     Если (PropertyTimeElapsed > CycleDuration)
191       Записывает в PropertyTimeElapsed значение CycleDuration - UE_KINDA_SMALL_NUMBER
194 Иначе
197   Если (PropertyTimeElapsed < 0.0)
199     Объявляет — double Period = CycleDuration + CycleGapDuration;
200     Если (CycleMode == EPropertyAnimatorCycleMode::PingPong)
202       Записывает в Period значение 2.0 * CycleDuration + 2.0 * CycleGapDuration
205     Записывает в PropertyTimeElapsed значение FMath::Wrap(PropertyTimeElapsed, 0.0, Period)
206     Если (PropertyTimeElapsed < 0.0)
208       Обновляет PropertyTimeElapsed операцией += с Period
212   Если (CycleMode == EPropertyAnimatorCycleMode::Loop)
214     Объявляет — const double Period = CycleDuration + CycleGapDuration - UE_KINDA_SMALL_NUMBER;
215     Объявляет — const double TimeInPeriod = FMath::Wrap(PropertyTimeElapsed, 0.0, Period);
217     Если (TimeInPeriod <= CycleDuration)
220       Записывает в PropertyTimeElapsed значение TimeInPeriod
222     Иначе
225       Записывает в PropertyTimeElapsed значение CycleDuration - UE_KINDA_SMALL_NUMBER
228   Иначе
228     Если (CycleMode == EPropertyAnimatorCycleMode::PingPong)
230       Объявляет — const double Period = 2.0 * CycleDuration + 2.0 * CycleGapDuration - UE_KINDA_SMALL_NUMBER;
231       Объявляет — const double TimeInPeriod = FMath::Wrap(PropertyTimeElapsed, 0.0, Period);
233       Если (TimeInPeriod < CycleDuration)
236         Записывает в PropertyTimeElapsed значение TimeInPeriod
238       Иначе
238         Если (TimeInPeriod < CycleDuration + CycleGapDuration)
241           Записывает в PropertyTimeElapsed значение CycleDuration - UE_KINDA_SMALL_NUMBER
243         Иначе
243           Если (TimeInPeriod < 2.0 * CycleDuration + CycleGapDuration)
246             Записывает в PropertyTimeElapsed значение 2.0 * CycleDuration + CycleGapDuration - TimeInPeriod
248           Иначе
251             Записывает в PropertyTimeElapsed значение 0.0
254     Иначе
254       Если (CycleMode == EPropertyAnimatorCycleMode::None)
256         Записывает в Frequency значение 1
260 Если (Magnitude != 0 && CycleDuration > 0 && InOptions->GetMagnitude() != 0)
265   Вызывает InParameters.AddProperty(FrequencyParameterName, EPropertyBagPropertyType::Float)
266   Вызывает InParameters.SetValueFloat(FrequencyParameterName, Frequency)
269   Вызывает InParameters.SetValueDouble(TimeElapsedParameterName, PropertyTimeElapsed)
272   Вызывает InParameters.SetValueFloat(MagnitudeParameterName, AnimatorMagnitude * InOptions->GetMagnitude())
274   Возвращает EvaluateProperty(InResolvedProperty, InOptions, InParameters, InEvaluatedValues)
277 Возвращает false
```

<a id="sym-889469"></a>

## UPropertyAnimatorNumericBase::OnPropertyLinked

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorNumericBase.cpp, строка 281 · function

```
void UPropertyAnimatorNumericBase::OnPropertyLinked(UPropertyAnimatorCoreContext * InLinkedProperty,EPropertyAnimatorPropertySupport InSupport)
```

AST с фрагментами · строки 281–299

```
283 Вызывает Super::OnPropertyLinked(InLinkedProperty, InSupport)
285 Если (EnumHasAnyFlags(InSupport, EPropertyAnimatorPropertySupport::Incomplete))
287   Если (const UPropertyAnimatorCoreSubsystem* AnimatorSubsystem = UPropertyAnimatorCoreSubsystem::Get())
289     Объявляет — static const FPropertyBagPropertyDesc AnimatorTypeDesc("", EPropertyBagPropertyType::Float);
290     Объявляет — const FPropertyBagPropertyDesc PropertyTypeDesc("", InLinkedProperty->GetAnimatedProperty().GetLeafProperty());
292     Объявляет — const TSet<UPropertyAnimatorCoreConverterBase*> Converters = AnimatorSubsystem->GetSupportedConverters(AnimatorTypeDesc, PropertyTypeDesc);
294     Вызывает check(!Converters.IsEmpty())
296     Вызывает InLinkedProperty->SetConverterClass(Converters.Array()[0]->GetClass())
```

<a id="sym-889470"></a>

## UPropertyAnimatorNumericBase::IsTimeSourceSupported

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorNumericBase.cpp, строка 301 · function

```
bool UPropertyAnimatorNumericBase::IsTimeSourceSupported(UPropertyAnimatorCoreTimeSourceBase * InTimeSource) const
```

AST · строки 301–304

```
303 Возвращает !InTimeSource->IsA<UPropertyAnimatorCoreSystemTimeSource>()
```

<a id="sym-889471"></a>

## UPropertyAnimatorNumericBase::OnAnimatorRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorNumericBase.cpp, строка 306 · function

```
void UPropertyAnimatorNumericBase::OnAnimatorRegistered(FPropertyAnimatorCoreMetadata & InMetadata)
```

AST · строки 306–311

```
308 Вызывает Super::OnAnimatorRegistered(InMetadata)
310 Записывает в InMetadata.Category значение TEXT("Numeric")
```

<a id="sym-889472"></a>

## UPropertyAnimatorNumericBase::ImportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorNumericBase.cpp, строка 313 · function

```
bool UPropertyAnimatorNumericBase::ImportPreset(const UPropertyAnimatorCorePresetBase * InPreset,const TSharedRef<FPropertyAnimatorCorePresetArchive> & InValue)
```

AST · строки 313–350

```
315 Если (Super::ImportPreset(InPreset, InValue) && InValue->IsObject())
317   Объявляет — const TSharedPtr<FPropertyAnimatorCorePresetObjectArchive> AnimatorArchive = InValue->AsMutableObject();
319   Объявляет — double MagnitudeValue = Magnitude;
320   Вызывает AnimatorArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorNumericBase, Magnitude), MagnitudeValue)
321   Вызывает SetMagnitude(MagnitudeValue)
323   Если (CycleMode != EPropertyAnimatorCycleMode::None)
325     Объявляет — uint64 CycleModeValue = static_cast<uint64>(CycleMode);
326     Вызывает AnimatorArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorNumericBase, CycleMode), CycleModeValue)
327     Вызывает SetCycleMode(static_cast<EPropertyAnimatorCycleMode>(CycleModeValue))
329     Объявляет — double CycleDurationValue = CycleDuration;
330     Вызывает AnimatorArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorNumericBase, CycleDuration), CycleDurationValue)
331     Вызывает SetCycleDuration(CycleDurationValue)
333     Объявляет — double CycleGapDurationValue = CycleGapDuration;
334     Вызывает AnimatorArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorNumericBase, CycleGapDuration), CycleGapDurationValue)
335     Вызывает SetCycleGapDuration(CycleGapDurationValue)
338   Объявляет — bool bRandomTimeOffsetValue = bRandomTimeOffset;
339   Вызывает AnimatorArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorNumericBase, bRandomTimeOffset), bRandomTimeOffsetValue)
340   Вызывает SetRandomTimeOffset(bRandomTimeOffsetValue)
342   Объявляет — int64 SeedValue = Seed;
343   Вызывает AnimatorArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorNumericBase, Seed), SeedValue)
344   Вызывает SetSeed(SeedValue)
346   Возвращает true
349 Возвращает false
```

<a id="sym-889473"></a>

## UPropertyAnimatorNumericBase::ExportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorNumericBase.cpp, строка 352 · function

```
bool UPropertyAnimatorNumericBase::ExportPreset(const UPropertyAnimatorCorePresetBase * InPreset,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

AST · строки 352–374

```
354 Если (Super::ExportPreset(InPreset, OutValue) && OutValue->IsObject())
356   Объявляет — const TSharedPtr<FPropertyAnimatorCorePresetObjectArchive> AnimatorArchive = OutValue->AsMutableObject();
358   Вызывает AnimatorArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorNumericBase, Magnitude), Magnitude)
360   Если (CycleMode != EPropertyAnimatorCycleMode::None)
362     Вызывает AnimatorArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorNumericBase, CycleMode), static_cast<uint64>(CycleMode))
363     Вызывает AnimatorArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorNumericBase, CycleDuration), CycleDuration)
364     Вызывает AnimatorArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorNumericBase, CycleGapDuration), CycleGapDuration)
367   Вызывает AnimatorArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorNumericBase, bRandomTimeOffset), bRandomTimeOffset)
368   Вызывает AnimatorArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorNumericBase, Seed), static_cast<int64>(Seed))
370   Возвращает true
373 Возвращает false
```

<a id="sym-889474"></a>

## UPropertyAnimatorOscillate::SetOscillateFunction

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorOscillate.cpp, строка 10 · function

```
void UPropertyAnimatorOscillate::SetOscillateFunction(EPropertyAnimatorOscillateFunction InFunction)
```

Выполняет присваивание OscillateFunction из InFunction. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 10–13

```
12 Записывает в OscillateFunction значение InFunction
```

<a id="sym-889475"></a>

## UPropertyAnimatorOscillate::OnAnimatorRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorOscillate.cpp, строка 15 · function

```
void UPropertyAnimatorOscillate::OnAnimatorRegistered(FPropertyAnimatorCoreMetadata & InMetadata)
```

AST · строки 15–21

```
17 Вызывает Super::OnAnimatorRegistered(InMetadata)
19 Записывает в InMetadata.Name значение TEXT("Oscillate")
20 Записывает в InMetadata.DisplayName значение LOCTEXT("AnimatorDisplayName", "Oscillate")
```

<a id="sym-889476"></a>

## UPropertyAnimatorOscillate::EvaluateProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorOscillate.cpp, строка 23 · function

```
bool UPropertyAnimatorOscillate::EvaluateProperty(const FPropertyAnimatorCoreData & InPropertyData,UPropertyAnimatorCoreContext * InContext,FInstancedPropertyBag & InParameters,FInstancedPropertyBag & OutEvaluationResult) const
```

AST · строки 23–65

```
25 Объявляет — double WaveResult = 0.f;
27 Объявляет — using namespace UE::PropertyAnimator;
29 Объявляет — const float Frequency = InParameters.GetValueDouble(FrequencyParameterName).GetValue();
30 Объявляет — const double TimeElapsed = InParameters.GetValueDouble(TimeElapsedParameterName).GetValue();
32 Объявляет — constexpr double Amplitude = 1;
33 Объявляет — constexpr double Offset = 0;
35 Выбор ветви — switch (OscillateFunction)
37   Ветка EPropertyAnimatorOscillateFunction::Sine
38     Записывает в WaveResult значение Wave::Sine(TimeElapsed, Amplitude, Frequency, Offset)
39     Выходит из ближайшего цикла или switch — break;
40   Ветка EPropertyAnimatorOscillateFunction::Cosine
41     Записывает в WaveResult значение Wave::Cosine(TimeElapsed, Amplitude, Frequency, Offset)
42     Выходит из ближайшего цикла или switch — break;
43   Ветка EPropertyAnimatorOscillateFunction::Square
44     Записывает в WaveResult значение Wave::Square(TimeElapsed, Amplitude, Frequency, Offset)
45     Выходит из ближайшего цикла или switch — break;
46   Ветка EPropertyAnimatorOscillateFunction::InvertedSquare
47     Записывает в WaveResult значение Wave::InvertedSquare(TimeElapsed, Amplitude, Frequency, Offset)
48     Выходит из ближайшего цикла или switch — break;
49   Ветка EPropertyAnimatorOscillateFunction::Sawtooth
50     Записывает в WaveResult значение Wave::Sawtooth(TimeElapsed, Amplitude, Frequency, Offset)
51     Выходит из ближайшего цикла или switch — break;
52   Ветка EPropertyAnimatorOscillateFunction::Triangle
53     Записывает в WaveResult значение Wave::Triangle(TimeElapsed, Amplitude, Frequency, Offset)
54     Выходит из ближайшего цикла или switch — break;
55   Ветка default
56     Вызывает checkNoEntry()
59 Объявляет — const double NormalizedResult = FMath::GetMappedRangeValueClamped(FVector2D(-1, 1), FVector2D(0, 1), WaveResult);
61 Вызывает InParameters.AddProperty(AlphaParameterName, EPropertyBagPropertyType::Float)
62 Вызывает InParameters.SetValueFloat(AlphaParameterName, NormalizedResult)
64 Возвращает InContext->EvaluateProperty(InPropertyData, InParameters, OutEvaluationResult)
```

<a id="sym-889477"></a>

## UPropertyAnimatorPulse::SetEasingFunction

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorPulse.cpp, строка 10 · function

```
void UPropertyAnimatorPulse::SetEasingFunction(EPropertyAnimatorEasingFunction InEasingFunction)
```

Выполняет присваивание EasingFunction из InEasingFunction. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 10–13

```
12 Записывает в EasingFunction значение InEasingFunction
```

<a id="sym-889478"></a>

## UPropertyAnimatorPulse::SetEasingType

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorPulse.cpp, строка 15 · function

```
void UPropertyAnimatorPulse::SetEasingType(EPropertyAnimatorEasingType InEasingType)
```

Выполняет присваивание EasingType из InEasingType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 15–18

```
17 Записывает в EasingType значение InEasingType
```

<a id="sym-889479"></a>

## UPropertyAnimatorPulse::OnAnimatorRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorPulse.cpp, строка 20 · function

```
void UPropertyAnimatorPulse::OnAnimatorRegistered(FPropertyAnimatorCoreMetadata & InMetadata)
```

AST · строки 20–26

```
22 Вызывает Super::OnAnimatorRegistered(InMetadata)
24 Записывает в InMetadata.Name значение TEXT("Pulse")
25 Записывает в InMetadata.DisplayName значение LOCTEXT("AnimatorDisplayName", "Pulse")
```

<a id="sym-889480"></a>

## UPropertyAnimatorPulse::EvaluateProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorPulse.cpp, строка 28 · function

```
bool UPropertyAnimatorPulse::EvaluateProperty(const FPropertyAnimatorCoreData & InPropertyData,UPropertyAnimatorCoreContext * InContext,FInstancedPropertyBag & InParameters,FInstancedPropertyBag & OutEvaluationResult) const
```

AST · строки 28–48

```
30 Объявляет — const float Frequency = InParameters.GetValueDouble(FrequencyParameterName).GetValue();
31 Объявляет — const double TimeElapsed = InParameters.GetValueDouble(TimeElapsedParameterName).GetValue();
33 Объявляет — constexpr double Amplitude = 1;
34 Объявляет — constexpr double Offset = 0;
36 Объявляет — const double WaveResult = UE::PropertyAnimator::Wave::Triangle(TimeElapsed, Amplitude, Frequency, Offset);
39 Объявляет — const float NormalizedWaveProgress = FMath::GetMappedRangeValueClamped(FVector2D(-1, 1), FVector2D(0, 1), WaveResult);
42 Объявляет — const float EasingResult = UE::PropertyAnimator::Easing::Ease(NormalizedWaveProgress, EasingFunction, EasingType);
44 Вызывает InParameters.AddProperty(AlphaParameterName, EPropertyBagPropertyType::Float)
45 Вызывает InParameters.SetValueFloat(AlphaParameterName, EasingResult)
47 Возвращает InContext->EvaluateProperty(InPropertyData, InParameters, OutEvaluationResult)
```

<a id="sym-889481"></a>

## UPropertyAnimatorSoundWave::UPropertyAnimatorSoundWave

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorSoundWave.cpp, строка 12 · function

```
UPropertyAnimatorSoundWave::UPropertyAnimatorSoundWave()
```

Выполняет присваивание CycleMode из EPropertyAnimatorCycleMode::None. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 12–15

```
14 Записывает в CycleMode значение EPropertyAnimatorCycleMode::None
```

<a id="sym-889482"></a>

## UPropertyAnimatorSoundWave::SetSampledSoundWave

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorSoundWave.cpp, строка 17 · function

```
void UPropertyAnimatorSoundWave::SetSampledSoundWave(USoundWave * InSoundWave)
```

AST · строки 17–26

```
19 Если (SampledSoundWave == InSoundWave)
21   Завершает вызов без значения
24 Записывает в SampledSoundWave значение InSoundWave
25 Вызывает OnSampledSoundWaveChanged()
```

<a id="sym-889483"></a>

## UPropertyAnimatorSoundWave::SetLoop

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorSoundWave.cpp, строка 28 · function

```
void UPropertyAnimatorSoundWave::SetLoop(bool bInLoop)
```

Выполняет присваивание bLoop из bInLoop. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–31

```
30 Записывает в bLoop значение bInLoop
```

<a id="sym-889484"></a>

## UPropertyAnimatorSoundWave::PostEditChangeProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorSoundWave.cpp, строка 34 · function

```
void UPropertyAnimatorSoundWave::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 34–44

```
36 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
38 Объявляет — const FName MemberName = PropertyChangedEvent.GetMemberPropertyName();
40 Если (MemberName == GET_MEMBER_NAME_CHECKED(UPropertyAnimatorSoundWave, SampledSoundWave))
42   Вызывает OnSampledSoundWaveChanged()
```

<a id="sym-889485"></a>

## UPropertyAnimatorSoundWave::OnSampledSoundWaveChanged

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorSoundWave.cpp, строка 47 · function

```
void UPropertyAnimatorSoundWave::OnSampledSoundWaveChanged()
```

AST · строки 47–62

```
49 Если (!AudioAnalyzer)
51   Записывает в AudioAnalyzer значение NewObject<ULoudnessNRT>(this)
54 Записывает в AudioAnalyzer->Sound значение SampledSoundWave
56 Ветка препроцессора — #if WITH_EDITOR
58   Объявляет — FProperty* SoundProperty = FindFProperty<FProperty>(ULoudnessNRT::StaticClass(), GET_MEMBER_NAME_CHECKED(ULoudnessNRT, Sound));
59   Объявляет — FPropertyChangedEvent PropertyChangedEvent(SoundProperty, EPropertyChangeType::ValueSet);
60   Вызывает AudioAnalyzer->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-889486"></a>

## UPropertyAnimatorSoundWave::OnAnimatorRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorSoundWave.cpp, строка 64 · function

```
void UPropertyAnimatorSoundWave::OnAnimatorRegistered(FPropertyAnimatorCoreMetadata & InMetadata)
```

AST · строки 64–70

```
66 Вызывает Super::OnAnimatorRegistered(InMetadata)
68 Записывает в InMetadata.Name значение TEXT("SoundWave")
69 Записывает в InMetadata.DisplayName значение LOCTEXT("AnimatorDisplayName", "SoundWave")
```

<a id="sym-889487"></a>

## UPropertyAnimatorSoundWave::EvaluateProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorSoundWave.cpp, строка 72 · function

```
bool UPropertyAnimatorSoundWave::EvaluateProperty(const FPropertyAnimatorCoreData & InPropertyData,UPropertyAnimatorCoreContext * InContext,FInstancedPropertyBag & InParameters,FInstancedPropertyBag & OutEvaluationResult) const
```

AST · строки 72–98

```
74 Если (AudioAnalyzer && AudioAnalyzer->DurationInSeconds > 0)
76   Объявляет — double SampleTime = InParameters.GetValueDouble(TimeElapsedParameterName).GetValue();
78   Если ((SampleTime >= 0 && SampleTime <= AudioAnalyzer->DurationInSeconds) || bLoop)
80     Записывает в SampleTime значение FMath::Wrap<double>(SampleTime, 0.0, AudioAnalyzer->DurationInSeconds)
82     Если (SampleTime < 0)
84       Записывает в SampleTime значение AudioAnalyzer->DurationInSeconds + SampleTime
87     Объявляет — float NormalizedLoudness = 0.f;
88     Вызывает AudioAnalyzer->GetNormalizedLoudnessAtTime(SampleTime, NormalizedLoudness)
90     Вызывает InParameters.AddProperty(AlphaParameterName, EPropertyBagPropertyType::Float)
91     Вызывает InParameters.SetValueFloat(AlphaParameterName, NormalizedLoudness)
93     Возвращает InContext->EvaluateProperty(InPropertyData, InParameters, OutEvaluationResult)
97 Возвращает false
```

<a id="sym-889488"></a>

## UPropertyAnimatorSoundWave::ImportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorSoundWave.cpp, строка 100 · function

```
bool UPropertyAnimatorSoundWave::ImportPreset(const UPropertyAnimatorCorePresetBase * InPreset,const TSharedRef<FPropertyAnimatorCorePresetArchive> & InValue)
```

AST · строки 100–122

```
102 Если (Super::ImportPreset(InPreset, InValue) && InValue->IsObject())
104   Объявляет — const TSharedPtr<FPropertyAnimatorCorePresetObjectArchive> AnimatorArchive = InValue->AsMutableObject();
106   Объявляет — FString SoundWaveValue;
107   Вызывает AnimatorArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorSoundWave, SampledSoundWave), SoundWaveValue)
109   Если (USoundWave* SoundWave = LoadObject<USoundWave>(nullptr, *SoundWaveValue))
111     Вызывает SetSampledSoundWave(SoundWave)
114   Объявляет — bool bLoopValue = bLoop;
115   Вызывает AnimatorArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorSoundWave, bLoop), bLoop)
116   Вызывает SetLoop(bLoopValue)
118   Возвращает true
121 Возвращает false
```

<a id="sym-889489"></a>

## UPropertyAnimatorSoundWave::ExportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorSoundWave.cpp, строка 124 · function

```
bool UPropertyAnimatorSoundWave::ExportPreset(const UPropertyAnimatorCorePresetBase * InPreset,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

AST · строки 124–141

```
126 Если (Super::ExportPreset(InPreset, OutValue) && OutValue->IsObject())
128   Объявляет — const TSharedPtr<FPropertyAnimatorCorePresetObjectArchive> AnimatorArchive = OutValue->AsMutableObject();
130   Если (SampledSoundWave)
132     Вызывает AnimatorArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorSoundWave, SampledSoundWave), SampledSoundWave.GetPath())
135   Вызывает AnimatorArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorSoundWave, bLoop), bLoop)
137   Возвращает true
140 Возвращает false
```

<a id="sym-889490"></a>

## UPropertyAnimatorTextBase::IsPropertySupported

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorTextBase.cpp, строка 8 · function

```
EPropertyAnimatorPropertySupport UPropertyAnimatorTextBase::IsPropertySupported(const FPropertyAnimatorCoreData & InPropertyData) const
```

AST · строки 8–28

```
10 Если (InPropertyData.IsA<FStrProperty>())
12   Возвращает EPropertyAnimatorPropertySupport::Complete
16 Если (UPropertyAnimatorCoreSubsystem* AnimatorSubsystem = UPropertyAnimatorCoreSubsystem::Get())
18   Объявляет — static const FPropertyBagPropertyDesc AnimatorTypeDesc("", EPropertyBagPropertyType::String);
19   Объявляет — const FPropertyBagPropertyDesc PropertyTypeDesc("", InPropertyData.GetLeafProperty());
21   Если (AnimatorSubsystem->IsConversionSupported(AnimatorTypeDesc, PropertyTypeDesc))
23     Возвращает EPropertyAnimatorPropertySupport::Incomplete
27 Возвращает Super::IsPropertySupported(InPropertyData)
```

<a id="sym-889491"></a>

## UPropertyAnimatorTextBase::OnPropertyLinked

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorTextBase.cpp, строка 30 · function

```
void UPropertyAnimatorTextBase::OnPropertyLinked(UPropertyAnimatorCoreContext * InLinkedProperty,EPropertyAnimatorPropertySupport InSupport)
```

AST с фрагментами · строки 30–48

```
32 Вызывает Super::OnPropertyLinked(InLinkedProperty, InSupport)
34 Если (EnumHasAnyFlags(InSupport, EPropertyAnimatorPropertySupport::Incomplete))
36   Если (const UPropertyAnimatorCoreSubsystem* AnimatorSubsystem = UPropertyAnimatorCoreSubsystem::Get())
38     Объявляет — static const FPropertyBagPropertyDesc AnimatorTypeDesc("", EPropertyBagPropertyType::String);
40     Объявляет — const FPropertyAnimatorCoreData& Property = InLinkedProperty->GetAnimatedProperty();
41     Объявляет — const FPropertyBagPropertyDesc PropertyTypeDesc("", Property.GetLeafProperty());
42     Объявляет — const TSet<UPropertyAnimatorCoreConverterBase*> Converters = AnimatorSubsystem->GetSupportedConverters(AnimatorTypeDesc, PropertyTypeDesc);
43     Вызывает check(!Converters.IsEmpty())
45     Вызывает InLinkedProperty->SetConverterClass(Converters.Array()[0]->GetClass())
```

<a id="sym-889492"></a>

## UPropertyAnimatorTextBase::OnAnimatorRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorTextBase.cpp, строка 50 · function

```
void UPropertyAnimatorTextBase::OnAnimatorRegistered(FPropertyAnimatorCoreMetadata & InMetadata)
```

AST · строки 50–55

```
52 Вызывает Super::OnAnimatorRegistered(InMetadata)
54 Записывает в InMetadata.Category значение TEXT("Text")
```

<a id="sym-889493"></a>

## UPropertyAnimatorTime::OnAnimatorRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorTime.cpp, строка 10 · function

```
void UPropertyAnimatorTime::OnAnimatorRegistered(FPropertyAnimatorCoreMetadata & InMetadata)
```

AST · строки 10–16

```
12 Вызывает Super::OnAnimatorRegistered(InMetadata)
14 Записывает в InMetadata.Name значение TEXT("Time")
15 Записывает в InMetadata.DisplayName значение LOCTEXT("AnimatorDisplayName", "Time")
```

<a id="sym-889494"></a>

## UPropertyAnimatorTime::EvaluateProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorTime.cpp, строка 18 · function

```
bool UPropertyAnimatorTime::EvaluateProperty(const FPropertyAnimatorCoreData & InPropertyData,UPropertyAnimatorCoreContext * InContext,FInstancedPropertyBag & InParameters,FInstancedPropertyBag & OutEvaluationResult) const
```

AST · строки 18–30

```
20 Объявляет — const double TimeElapsed = InParameters.GetValueDouble(TimeElapsedParameterName).GetValue();
21 Объявляет — const double Frequency = InParameters.GetValueDouble(FrequencyParameterName).GetValue();
22 Объявляет — const double TimePeriod = 1.f / Frequency;
23 Объявляет — const double TimeProgress = FMath::Wrap(TimeElapsed, 0.0, TimePeriod);
24 Объявляет — const float NormalizedValue = FMath::GetMappedRangeValueClamped(FVector2f(0, TimePeriod), FVector2f(0, 1), TimeProgress);
26 Вызывает InParameters.AddProperty(AlphaParameterName, EPropertyBagPropertyType::Float)
27 Вызывает InParameters.SetValueFloat(AlphaParameterName, NormalizedValue)
29 Возвращает InContext->EvaluateProperty(InPropertyData, InParameters, OutEvaluationResult)
```

<a id="sym-889495"></a>

## UPropertyAnimatorWiggle::UPropertyAnimatorWiggle

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorWiggle.cpp, строка 11 · function

```
UPropertyAnimatorWiggle::UPropertyAnimatorWiggle()
```

AST · строки 11–18

```
13 Объявляет — static int32 SeedIncrement = 0;
15 Записывает в bRandomTimeOffset значение true
16 Записывает в Seed значение SeedIncrement++
17 Записывает в CycleMode значение EPropertyAnimatorCycleMode::None
```

<a id="sym-889496"></a>

## UPropertyAnimatorWiggle::SetFrequency

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorWiggle.cpp, строка 20 · function

```
void UPropertyAnimatorWiggle::SetFrequency(float InFrequency)
```

AST · строки 20–23

```
22 Записывает в Frequency значение FMath::Max(0, InFrequency)
```

<a id="sym-889497"></a>

## UPropertyAnimatorWiggle::OnAnimatorRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorWiggle.cpp, строка 25 · function

```
void UPropertyAnimatorWiggle::OnAnimatorRegistered(FPropertyAnimatorCoreMetadata & InMetadata)
```

AST · строки 25–31

```
27 Вызывает Super::OnAnimatorRegistered(InMetadata)
29 Записывает в InMetadata.Name значение TEXT("Wiggle")
30 Записывает в InMetadata.DisplayName значение LOCTEXT("AnimatorDisplayName", "Wiggle")
```

<a id="sym-889498"></a>

## UPropertyAnimatorWiggle::EvaluateProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorWiggle.cpp, строка 33 · function

```
bool UPropertyAnimatorWiggle::EvaluateProperty(const FPropertyAnimatorCoreData & InPropertyData,UPropertyAnimatorCoreContext * InContext,FInstancedPropertyBag & InParameters,FInstancedPropertyBag & OutEvaluationResult) const
```

AST · строки 33–47

```
35 Объявляет — const double TimeElapsed = InParameters.GetValueDouble(TimeElapsedParameterName).GetValue();
38 Объявляет — const double WaveResult = UE::PropertyAnimator::Wave::Perlin(TimeElapsed, 1.f, Frequency, 0.f);
41 Объявляет — const float NormalizedValue = FMath::GetMappedRangeValueClamped(FVector2D(-1, 1), FVector2D(0, 1), WaveResult);
43 Вызывает InParameters.AddProperty(AlphaParameterName, EPropertyBagPropertyType::Float)
44 Вызывает InParameters.SetValueFloat(AlphaParameterName, NormalizedValue)
46 Возвращает InContext->EvaluateProperty(InPropertyData, InParameters, OutEvaluationResult)
```

<a id="sym-889499"></a>

## UPropertyAnimatorWiggle::ImportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorWiggle.cpp, строка 49 · function

```
bool UPropertyAnimatorWiggle::ImportPreset(const UPropertyAnimatorCorePresetBase * InPreset,const TSharedRef<FPropertyAnimatorCorePresetArchive> & InValue)
```

AST · строки 49–63

```
51 Если (Super::ImportPreset(InPreset, InValue) && InValue->IsObject())
53   Объявляет — const TSharedPtr<FPropertyAnimatorCorePresetObjectArchive> AnimatorArchive = InValue->AsMutableObject();
55   Объявляет — double FrequencyValue = Frequency;
56   Вызывает AnimatorArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorWiggle, Frequency), FrequencyValue)
57   Вызывает SetFrequency(FrequencyValue)
59   Возвращает true
62 Возвращает false
```

<a id="sym-889500"></a>

## UPropertyAnimatorWiggle::ExportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Animators/PropertyAnimatorWiggle.cpp, строка 65 · function

```
bool UPropertyAnimatorWiggle::ExportPreset(const UPropertyAnimatorCorePresetBase * InPreset,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

AST · строки 65–77

```
67 Если (Super::ExportPreset(InPreset, OutValue) && OutValue->IsObject())
69   Объявляет — const TSharedPtr<FPropertyAnimatorCorePresetObjectArchive> AnimatorArchive = OutValue->AsMutableObject();
71   Вызывает AnimatorArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorWiggle, Frequency), Frequency)
73   Возвращает true
76 Возвращает false
```

<a id="sym-889501"></a>

## FPropertyAnimatorEasingDoubleChannel::Evaluate

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Easing/PropertyAnimatorEasingDoubleChannel.cpp, строка 9 · function

```
double FPropertyAnimatorEasingDoubleChannel::Evaluate(double InBaseSeconds,double InSeconds) const
```

Возвращает результат Evaluate с аргументами Parameters, InBaseSeconds, InSeconds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает Evaluate(Parameters, InBaseSeconds, InSeconds)
```

<a id="sym-889502"></a>

## FPropertyAnimatorEasingDoubleChannel::Evaluate

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Easing/PropertyAnimatorEasingDoubleChannel.cpp, строка 14 · function

```
bool FPropertyAnimatorEasingDoubleChannel::Evaluate(const UMovieSceneSection * InSection,FFrameTime InTime,double & OutValue) const
```

AST · строки 14–27

```
16 Если (ensure(InSection))
18   Если (const UMovieScene* MovieScene = InSection->GetTypedOuter<UMovieScene>())
20     Объявляет — FFrameRate TickResolution = MovieScene->GetTickResolution();
21     Объявляет — FFrameTime BaseTime = FPropertyAnimatorMovieSceneUtils::GetBaseTime(*InSection, *MovieScene);
22     Записывает в OutValue значение Evaluate(Parameters, TickResolution.AsSeconds(BaseTime), TickResolution.AsSeconds(InTime))
23     Возвращает true
26 Возвращает false
```

<a id="sym-889503"></a>

## FPropertyAnimatorEasingDoubleChannel::Evaluate

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Easing/PropertyAnimatorEasingDoubleChannel.cpp, строка 29 · function

```
double FPropertyAnimatorEasingDoubleChannel::Evaluate(const FPropertyAnimatorEasingParameters & InParameters,double InBaseSeconds,double InSeconds)
```

AST · строки 29–43

```
31 Объявляет — double Progress = 0.0;
33 Если (!FMath::IsNearlyZero(InParameters.EasingTime))
35   Записывает в Progress значение (InSeconds + InParameters.OffsetX - InBaseSeconds) / InParameters.EasingTime
36   Записывает в Progress значение FMath::Clamp(Progress, 0.0, 1.0)
40 Записывает в Progress значение 1.0 - Progress
42 Возвращает InParameters.OffsetY + (InParameters.Amplitude * UE::PropertyAnimator::Easing::Ease(Progress, InParameters.EasingFunction, InParameters.EasingType))
```

<a id="sym-889504"></a>

## UE::MovieScene::FPropertyAnimatorEvaluateEasingDoubleChannels::ForEachEntity

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Easing/PropertyAnimatorEasingDoubleChannelEvaluatorSystem.cpp, строка 20 · function

```
void UE::MovieScene::FPropertyAnimatorEvaluateEasingDoubleChannels::ForEachEntity(double InBaseSeconds,double InSeconds,const FPropertyAnimatorEasingParameters & InEasingParameters,double & OutResult)
```

AST · строки 20–23

```
22 Записывает в OutResult значение FPropertyAnimatorEasingDoubleChannel::Evaluate(InEasingParameters, InBaseSeconds, InSeconds)
```

<a id="sym-889505"></a>

## UPropertyAnimatorEasingDoubleChannelEvaluatorSystem::UPropertyAnimatorEasingDoubleChannelEvaluatorSystem

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Easing/PropertyAnimatorEasingDoubleChannelEvaluatorSystem.cpp, строка 27 · function

```
UPropertyAnimatorEasingDoubleChannelEvaluatorSystem::UPropertyAnimatorEasingDoubleChannelEvaluatorSystem(const FObjectInitializer & InObjectInitializer)
```

AST · строки 27–52

```
28 Инициализирует — : Super(InObjectInitializer)
30 Объявляет — using namespace UE::MovieScene;
32 Записывает в SystemCategories значение EEntitySystemCategory::ChannelEvaluators
33 Записывает в Phase значение ESystemPhase::Instantiation | ESystemPhase::Scheduling
35 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
36 Объявляет — const FPropertyAnimatorComponentTypes* PropertyAnimatorComponents = FPropertyAnimatorComponentTypes::Get();
38 Записывает в RelevantComponent значение PropertyAnimatorComponents->EasingParameters
40 Если (HasAnyFlags(RF_ClassDefaultObject))
43   Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(BuiltInComponents->DoubleResult); ++Index)
45     Вызывает DefineComponentProducer(UPropertyAnimatorEasingDoubleChannelEvaluatorSystem::StaticClass(), BuiltInComponents->DoubleResult[Index])
48   Вызывает DefineImplicitPrerequisite(UMovieSceneEvalTimeSystem::StaticClass(), GetClass())
49   Вызывает DefineImplicitPrerequisite(UMovieSceneBaseValueEvaluatorSystem::StaticClass(), GetClass())
50   Вызывает DefineImplicitPrerequisite(GetClass(), UMovieScenePiecewiseDoubleBlenderSystem::StaticClass())
```

<a id="sym-889506"></a>

## UPropertyAnimatorEasingDoubleChannelEvaluatorSystem::OnSchedulePersistentTasks

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Easing/PropertyAnimatorEasingDoubleChannelEvaluatorSystem.cpp, строка 54 · function

```
void UPropertyAnimatorEasingDoubleChannelEvaluatorSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * InTaskScheduler)
```

AST · строки 54–72

```
56 Объявляет — using namespace UE::MovieScene;
58 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
59 Объявляет — const FPropertyAnimatorComponentTypes* PropertyAnimatorComponents = FPropertyAnimatorComponentTypes::Get();
61 Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(BuiltInComponents->DoubleResult); ++Index)
63   Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->BaseValueEvalSeconds) .Read(BuiltInComponents->EvalSeconds) .Read(PropertyAnimatorComponents->EasingParameters) .Write(BuiltInComponents->DoubleResult[Index]) .FilterNone({ BuiltInComponents->Tags.Ignored }) .SetStat(GET_STATID(MovieSceneEval_EvaluatePropertyAnimatorEasingDoubleChannelTask)) .Fork_PerEntity<FPropertyAnimatorEvaluateEasingDoubleChannels>(&Linker->EntityManager, InTaskScheduler)
```

<a id="sym-889507"></a>

## UPropertyAnimatorEasingDoubleChannelEvaluatorSystem::OnRun

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Easing/PropertyAnimatorEasingDoubleChannelEvaluatorSystem.cpp, строка 74 · function

```
void UPropertyAnimatorEasingDoubleChannelEvaluatorSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & InSubsequents)
```

AST · строки 74–111

```
76 Объявляет — using namespace UE::MovieScene;
78 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
79 Объявляет — const FPropertyAnimatorComponentTypes* PropertyAnimatorComponents = FPropertyAnimatorComponentTypes::Get();
81 Объявляет — TSharedRef<FMovieSceneEntitySystemRunner> Runner = Linker->GetRunner();
83 Если (Runner->GetCurrentPhase() == ESystemPhase::Instantiation)
85   Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(BuiltInComponents->DoubleResult); ++Index)
87     Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->BaseValueEvalSeconds) .Read(BuiltInComponents->BaseValueEvalSeconds) .Read(PropertyAnimatorComponents->EasingParameters) .Write(BuiltInComponents->BaseDouble[Index]) .FilterAll({ BuiltInComponents->Tags.NeedsLink }) .FilterNone({ BuiltInComponents->Tags.Ignored }) .RunInline_PerEntity(&Linker->EntityManager, FPropertyAnimatorEvaluateEasingDoubleChannels())
97 Иначе
97   Если (Runner->GetCurrentPhase() == ESystemPhase::Evaluation)
99     Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(BuiltInComponents->DoubleResult); ++Index)
101       Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->BaseValueEvalSeconds) .Read(BuiltInComponents->EvalSeconds) .Read(PropertyAnimatorComponents->EasingParameters) .Write(BuiltInComponents->DoubleResult[Index]) .FilterNone({ BuiltInComponents->Tags.Ignored }) .SetStat(GET_STATID(MovieSceneEval_EvaluatePropertyAnimatorEasingDoubleChannelTask)) .Dispatch_PerEntity<FPropertyAnimatorEvaluateEasingDoubleChannels>(&Linker->EntityManager, InPrerequisites, &InSubsequents)
```

<a id="sym-889508"></a>

## UPropertyAnimatorEasingDoubleChannelEvaluatorSystem::UPropertyAnimatorEasingDoubleChannelEvaluatorSystem

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Easing/PropertyAnimatorEasingDoubleChannelEvaluatorSystem.h, строка 15 · prototype

```
UPropertyAnimatorEasingDoubleChannelEvaluatorSystem::UPropertyAnimatorEasingDoubleChannelEvaluatorSystem(const FObjectInitializer & InObjectInitializer)
```

[Разбор связанной реализации](symbols-0890.md#sym-889505)

<a id="sym-889509"></a>

## UPropertyAnimatorEasingDoubleChannelEvaluatorSystem::OnSchedulePersistentTasks

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Easing/PropertyAnimatorEasingDoubleChannelEvaluatorSystem.h, строка 18 · prototype

```
void UPropertyAnimatorEasingDoubleChannelEvaluatorSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * InTaskScheduler)
```

[Разбор связанной реализации](symbols-0890.md#sym-889506)

Комментарий исходника

```
~ Begin UMovieSceneEntitySystem
```

<a id="sym-889510"></a>

## UPropertyAnimatorEasingDoubleChannelEvaluatorSystem::OnRun

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Easing/PropertyAnimatorEasingDoubleChannelEvaluatorSystem.h, строка 19 · prototype

```
void UPropertyAnimatorEasingDoubleChannelEvaluatorSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & InSubsequents)
```

[Разбор связанной реализации](symbols-0890.md#sym-889507)

<a id="sym-889511"></a>

## UPropertyAnimatorEasingDoubleChannelOverrideContainer::SupportsOverride

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Easing/PropertyAnimatorEasingDoubleChannelOverrideContainer.cpp, строка 8 · function

```
bool UPropertyAnimatorEasingDoubleChannelOverrideContainer::SupportsOverride(FName InDefaultChannelTypeName) const
```

AST · строки 8–11

```
10 Возвращает FMovieSceneDoubleChannel::StaticStruct()->GetFName() == InDefaultChannelTypeName
```

<a id="sym-889512"></a>

## UPropertyAnimatorEasingDoubleChannelOverrideContainer::ImportEntityImpl

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Easing/PropertyAnimatorEasingDoubleChannelOverrideContainer.cpp, строка 13 · function

```
void UPropertyAnimatorEasingDoubleChannelOverrideContainer::ImportEntityImpl(const UE::MovieScene::FChannelOverrideEntityImportParams & InOverrideParams,const UE::MovieScene::FEntityImportParams & InImportParams,UE::MovieScene::FImportedEntity * OutImportedEntity)
```

AST · строки 13–28

```
17 Объявляет — using namespace UE::MovieScene;
19 Объявляет — const FPropertyAnimatorComponentTypes* PropertyAnimatorComponents = FPropertyAnimatorComponentTypes::Get();
21 Объявляет — TComponentTypeID<double> ResultComponent = InOverrideParams.ResultComponent.ReinterpretCast<double>();
23 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .Add(PropertyAnimatorComponents->EasingParameters, EasingChannel.Parameters) .Add(ResultComponent, TNumericLimits<double>::Max()) )
```

<a id="sym-889513"></a>

## UPropertyAnimatorEasingDoubleChannelOverrideContainer::GetChannel

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Easing/PropertyAnimatorEasingDoubleChannelOverrideContainer.cpp, строка 30 · function

```
const FMovieSceneChannel * UPropertyAnimatorEasingDoubleChannelOverrideContainer::GetChannel() const
```

Применяет унарный оператор & к EasingChannel и возвращает результат.

AST · строки 30–33

```
32 Возвращает &EasingChannel
```

<a id="sym-889514"></a>

## UPropertyAnimatorEasingDoubleChannelOverrideContainer::GetChannel

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Easing/PropertyAnimatorEasingDoubleChannelOverrideContainer.cpp, строка 35 · function

```
FMovieSceneChannel * UPropertyAnimatorEasingDoubleChannelOverrideContainer::GetChannel()
```

Применяет унарный оператор & к EasingChannel и возвращает результат.

AST · строки 35–38

```
37 Возвращает &EasingChannel
```

<a id="sym-889515"></a>

## UPropertyAnimatorEasingDoubleChannelOverrideContainer::AddChannelProxy

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Easing/PropertyAnimatorEasingDoubleChannelOverrideContainer.cpp, строка 41 · function

```
FMovieSceneChannelHandle UPropertyAnimatorEasingDoubleChannelOverrideContainer::AddChannelProxy(FName InChannelName,FMovieSceneChannelProxyData & InProxyData,const FMovieSceneChannelMetaData & InMetaData)
```

Возвращает результат InProxyData.AddWithDefaultEditorData с аргументами EasingChannel, InMetaData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–46

```
45 Возвращает InProxyData.AddWithDefaultEditorData(EasingChannel, InMetaData)
```

<a id="sym-889516"></a>

## UPropertyAnimatorEasingDoubleChannelOverrideContainer::AddChannelProxy

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Easing/PropertyAnimatorEasingDoubleChannelOverrideContainer.cpp, строка 48 · function

```
void UPropertyAnimatorEasingDoubleChannelOverrideContainer::AddChannelProxy(FName InChannelName,FMovieSceneChannelProxyData & InProxyData)
```

Передаёт управление InProxyData.Add с аргументами EasingChannel. Сам вызов записан как отдельная инструкция.

AST · строки 48–52

```
51 Вызывает InProxyData.Add(EasingChannel)
```

<a id="sym-889517"></a>

## UPropertyAnimatorEasingDoubleChannelOverrideContainer::SupportsOverride

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Easing/PropertyAnimatorEasingDoubleChannelOverrideContainer.h, строка 16 · prototype

```
bool UPropertyAnimatorEasingDoubleChannelOverrideContainer::SupportsOverride(FName InDefaultChannelTypeName) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889511)

Комментарий исходника

```
~ Begin UMovieSceneChannelOverrideContainer
```

<a id="sym-889518"></a>

## UPropertyAnimatorEasingDoubleChannelOverrideContainer::ImportEntityImpl

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Easing/PropertyAnimatorEasingDoubleChannelOverrideContainer.h, строка 17 · prototype

```
void UPropertyAnimatorEasingDoubleChannelOverrideContainer::ImportEntityImpl(const UE::MovieScene::FChannelOverrideEntityImportParams & InOverrideParams,const UE::MovieScene::FEntityImportParams & InImportParams,UE::MovieScene::FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-0890.md#sym-889512)

<a id="sym-889519"></a>

## UPropertyAnimatorEasingDoubleChannelOverrideContainer::GetChannel

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Easing/PropertyAnimatorEasingDoubleChannelOverrideContainer.h, строка 18 · prototype

```
const FMovieSceneChannel * UPropertyAnimatorEasingDoubleChannelOverrideContainer::GetChannel() const
```

[Разбор связанной реализации](symbols-0890.md#sym-889513)

<a id="sym-889520"></a>

## UPropertyAnimatorEasingDoubleChannelOverrideContainer::GetChannel

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Easing/PropertyAnimatorEasingDoubleChannelOverrideContainer.h, строка 19 · prototype

```
FMovieSceneChannel * UPropertyAnimatorEasingDoubleChannelOverrideContainer::GetChannel()
```

[Разбор связанной реализации](symbols-0890.md#sym-889514)

<a id="sym-889521"></a>

## UPropertyAnimatorEasingDoubleChannelOverrideContainer::AddChannelProxy

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Easing/PropertyAnimatorEasingDoubleChannelOverrideContainer.h, строка 21 · prototype

```
FMovieSceneChannelHandle UPropertyAnimatorEasingDoubleChannelOverrideContainer::AddChannelProxy(FName InChannelName,FMovieSceneChannelProxyData & InProxyData,const FMovieSceneChannelMetaData & InMetaData)
```

[Разбор связанной реализации](symbols-0890.md#sym-889515)

<a id="sym-889522"></a>

## UPropertyAnimatorEasingDoubleChannelOverrideContainer::AddChannelProxy

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Easing/PropertyAnimatorEasingDoubleChannelOverrideContainer.h, строка 23 · prototype

```
void UPropertyAnimatorEasingDoubleChannelOverrideContainer::AddChannelProxy(FName InChannelName,FMovieSceneChannelProxyData & InProxyData)
```

[Разбор связанной реализации](symbols-0890.md#sym-889516)

<a id="sym-889523"></a>

## FPropertyAnimatorComponentTypes::Get

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/PropertyAnimatorComponentTypes.cpp, строка 14 · function

```
FPropertyAnimatorComponentTypes * FPropertyAnimatorComponentTypes::Get()
```

AST · строки 14–22

```
16 Если (!GPropertyAnimatorComponentTypes.IsValid())
18   Вызывает check(!GPropertyAnimatorComponentTypesDestroyed)
19   Вызывает GPropertyAnimatorComponentTypes.Reset(new FPropertyAnimatorComponentTypes)
21 Возвращает GPropertyAnimatorComponentTypes.Get()
```

<a id="sym-889524"></a>

## FPropertyAnimatorComponentTypes::Destroy

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/PropertyAnimatorComponentTypes.cpp, строка 24 · function

```
void FPropertyAnimatorComponentTypes::Destroy()
```

AST · строки 24–28

```
26 Вызывает GPropertyAnimatorComponentTypes.Reset()
27 Записывает в GPropertyAnimatorComponentTypesDestroyed значение true
```

<a id="sym-889525"></a>

## FPropertyAnimatorComponentTypes::FPropertyAnimatorComponentTypes

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/PropertyAnimatorComponentTypes.cpp, строка 30 · function

```
FPropertyAnimatorComponentTypes::FPropertyAnimatorComponentTypes()
```

AST · строки 30–46

```
32 Объявляет — using namespace UE::MovieScene;
34 Объявляет — FComponentRegistry* ComponentRegistry = UMovieSceneEntitySystemLinker::GetComponents();
35 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
37 Вызывает ComponentRegistry->NewComponentType(&WaveParameters, TEXT("Wave Parameters"))
38 Вызывает ComponentRegistry->NewComponentType(&EasingParameters, TEXT("Easing Parameters"))
40 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(WaveParameters)
41 Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(WaveParameters, BuiltInComponents->EvalSeconds)
43 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(EasingParameters)
44 Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(EasingParameters, BuiltInComponents->EvalSeconds)
45 Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(EasingParameters, BuiltInComponents->BaseValueEvalSeconds)
```

<a id="sym-889526"></a>

## FPropertyAnimatorComponentTypes::Get

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/PropertyAnimatorComponentTypes.h, строка 13 · prototype

```
FPropertyAnimatorComponentTypes * FPropertyAnimatorComponentTypes::Get()
```

[Разбор связанной реализации](symbols-0890.md#sym-889523)

<a id="sym-889527"></a>

## FPropertyAnimatorComponentTypes::Destroy

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/PropertyAnimatorComponentTypes.h, строка 15 · prototype

```
void FPropertyAnimatorComponentTypes::Destroy()
```

[Разбор связанной реализации](symbols-0890.md#sym-889524)

<a id="sym-889528"></a>

## FPropertyAnimatorComponentTypes::FPropertyAnimatorComponentTypes

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/PropertyAnimatorComponentTypes.h, строка 22 · prototype

```
FPropertyAnimatorComponentTypes::FPropertyAnimatorComponentTypes()
```

[Разбор связанной реализации](symbols-0890.md#sym-889525)

<a id="sym-889529"></a>

## FPropertyAnimatorMovieSceneUtils::GetBaseTime

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/PropertyAnimatorMovieSceneUtils.cpp, строка 10 · function

```
FFrameTime FPropertyAnimatorMovieSceneUtils::GetBaseTime(const UMovieSceneSection & InSection,const UMovieScene & InMovieScene)
```

AST · строки 10–23

```
12 Объявляет — const TRange<FFrameNumber> PlaybackRange = InMovieScene.GetPlaybackRange();
13 Объявляет — const TRange<FFrameNumber> SectionRange = InSection.GetTrueRange();
15 Если (SectionRange.HasLowerBound())
17   Возвращает SectionRange.GetLowerBoundValue()
20 Возвращает PlaybackRange.HasLowerBound() ? PlaybackRange.GetLowerBoundValue() : FFrameNumber(0)
```

<a id="sym-889530"></a>

## FPropertyAnimatorMovieSceneUtils::GetBaseSeconds

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/PropertyAnimatorMovieSceneUtils.cpp, строка 25 · function

```
double FPropertyAnimatorMovieSceneUtils::GetBaseSeconds(const UMovieSceneSection & InSection)
```

AST · строки 25–34

```
27 Если (const UMovieScene* MovieScene = InSection.GetTypedOuter<UMovieScene>())
29   Объявляет — FFrameRate TickResolution = MovieScene->GetTickResolution();
30   Объявляет — FFrameTime BaseTime = GetBaseTime(InSection, *MovieScene);
31   Возвращает TickResolution.AsSeconds(BaseTime)
33 Возвращает 0.0
```

<a id="sym-889531"></a>

## FPropertyAnimatorWaveDoubleChannel::Evaluate

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Wave/PropertyAnimatorWaveDoubleChannel.cpp, строка 8 · function

```
double FPropertyAnimatorWaveDoubleChannel::Evaluate(double InBaseSeconds,double InSeconds) const
```

Возвращает результат Evaluate с аргументами Parameters, InSeconds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает Evaluate(Parameters, InSeconds)
```

<a id="sym-889532"></a>

## FPropertyAnimatorWaveDoubleChannel::Evaluate

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Wave/PropertyAnimatorWaveDoubleChannel.cpp, строка 13 · function

```
bool FPropertyAnimatorWaveDoubleChannel::Evaluate(const UMovieSceneSection * InSection,FFrameTime InTime,double & OutValue) const
```

AST · строки 13–25

```
15 Если (ensure(InSection))
17   Если (UMovieScene* MovieScene = InSection->GetTypedOuter<UMovieScene>())
19     Объявляет — const FFrameRate TickResolution = MovieScene->GetTickResolution();
20     Записывает в OutValue значение Evaluate(Parameters, TickResolution.AsSeconds(InTime))
21     Возвращает true
24 Возвращает false
```

<a id="sym-889533"></a>

## FPropertyAnimatorWaveDoubleChannel::Evaluate

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Wave/PropertyAnimatorWaveDoubleChannel.cpp, строка 27 · function

```
double FPropertyAnimatorWaveDoubleChannel::Evaluate(const FPropertyAnimatorWaveParameters & InParameters,double InSeconds)
```

AST · строки 27–34

```
29 Возвращает InParameters.OffsetY + UE::PropertyAnimator::Wave::Wave(InSeconds , InParameters.Amplitude , InParameters.Frequency , InParameters.OffsetX , InParameters.WaveFunction)
```

<a id="sym-889534"></a>

## UE::MovieScene::FPropertyAnimatorEvaluateWaveDoubleChannels::ForEachEntity

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Wave/PropertyAnimatorWaveDoubleChannelEvaluatorSystem.cpp, строка 20 · function

```
void UE::MovieScene::FPropertyAnimatorEvaluateWaveDoubleChannels::ForEachEntity(double InSeconds,const FPropertyAnimatorWaveParameters & InWaveParameters,double & OutResult)
```

AST · строки 20–23

```
22 Записывает в OutResult значение FPropertyAnimatorWaveDoubleChannel::Evaluate(InWaveParameters, InSeconds)
```

<a id="sym-889535"></a>

## UPropertyAnimatorWaveDoubleChannelEvaluatorSystem::UPropertyAnimatorWaveDoubleChannelEvaluatorSystem

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Wave/PropertyAnimatorWaveDoubleChannelEvaluatorSystem.cpp, строка 27 · function

```
UPropertyAnimatorWaveDoubleChannelEvaluatorSystem::UPropertyAnimatorWaveDoubleChannelEvaluatorSystem(const FObjectInitializer & InObjectInitializer)
```

AST · строки 27–52

```
28 Инициализирует — : Super(InObjectInitializer)
30 Объявляет — using namespace UE::MovieScene;
32 Записывает в SystemCategories значение EEntitySystemCategory::ChannelEvaluators
33 Записывает в Phase значение ESystemPhase::Instantiation | ESystemPhase::Scheduling
35 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
36 Объявляет — const FPropertyAnimatorComponentTypes* PropertyAnimatorComponents = FPropertyAnimatorComponentTypes::Get();
38 Записывает в RelevantComponent значение PropertyAnimatorComponents->WaveParameters
40 Если (HasAnyFlags(RF_ClassDefaultObject))
43   Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(BuiltInComponents->DoubleResult); ++Index)
45     Вызывает DefineComponentProducer(UPropertyAnimatorWaveDoubleChannelEvaluatorSystem::StaticClass(), BuiltInComponents->DoubleResult[Index])
48   Вызывает DefineImplicitPrerequisite(UMovieSceneEvalTimeSystem::StaticClass(), GetClass())
49   Вызывает DefineImplicitPrerequisite(UMovieSceneBaseValueEvaluatorSystem::StaticClass(), GetClass())
50   Вызывает DefineImplicitPrerequisite(GetClass(), UMovieScenePiecewiseDoubleBlenderSystem::StaticClass())
```

<a id="sym-889536"></a>

## UPropertyAnimatorWaveDoubleChannelEvaluatorSystem::OnSchedulePersistentTasks

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Wave/PropertyAnimatorWaveDoubleChannelEvaluatorSystem.cpp, строка 54 · function

```
void UPropertyAnimatorWaveDoubleChannelEvaluatorSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * InTaskScheduler)
```

AST · строки 54–71

```
56 Объявляет — using namespace UE::MovieScene;
58 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
59 Объявляет — const FPropertyAnimatorComponentTypes* PropertyAnimatorComponents = FPropertyAnimatorComponentTypes::Get();
61 Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(BuiltInComponents->DoubleResult); ++Index)
63   Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->EvalSeconds) .Read(PropertyAnimatorComponents->WaveParameters) .Write(BuiltInComponents->DoubleResult[Index]) .FilterNone({ BuiltInComponents->Tags.Ignored }) .SetStat(GET_STATID(MovieSceneEval_EvaluatePropertyAnimatorWaveDoubleChannelTask)) .Fork_PerEntity<FPropertyAnimatorEvaluateWaveDoubleChannels>(&Linker->EntityManager, InTaskScheduler)
```

<a id="sym-889537"></a>

## UPropertyAnimatorWaveDoubleChannelEvaluatorSystem::OnRun

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Wave/PropertyAnimatorWaveDoubleChannelEvaluatorSystem.cpp, строка 73 · function

```
void UPropertyAnimatorWaveDoubleChannelEvaluatorSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & InSubsequents)
```

AST · строки 73–108

```
75 Объявляет — using namespace UE::MovieScene;
77 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
78 Объявляет — const FPropertyAnimatorComponentTypes* PropertyAnimatorComponents = FPropertyAnimatorComponentTypes::Get();
80 Объявляет — TSharedRef<FMovieSceneEntitySystemRunner> Runner = Linker->GetRunner();
82 Если (Runner->GetCurrentPhase() == ESystemPhase::Instantiation)
84   Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(BuiltInComponents->DoubleResult); ++Index)
86     Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->BaseValueEvalSeconds) .Read(PropertyAnimatorComponents->WaveParameters) .Write(BuiltInComponents->BaseDouble[Index]) .FilterAll({ BuiltInComponents->Tags.NeedsLink }) .FilterNone({ BuiltInComponents->Tags.Ignored }) .RunInline_PerEntity(&Linker->EntityManager, FPropertyAnimatorEvaluateWaveDoubleChannels())
95 Иначе
95   Если (Runner->GetCurrentPhase() == ESystemPhase::Evaluation)
97     Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(BuiltInComponents->DoubleResult); ++Index)
99       Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->EvalSeconds) .Read(PropertyAnimatorComponents->WaveParameters) .Write(BuiltInComponents->DoubleResult[Index]) .FilterNone({ BuiltInComponents->Tags.Ignored }) .SetStat(GET_STATID(MovieSceneEval_EvaluatePropertyAnimatorWaveDoubleChannelTask)) .Dispatch_PerEntity<FPropertyAnimatorEvaluateWaveDoubleChannels>(&Linker->EntityManager, InPrerequisites, &InSubsequents)
```

<a id="sym-889538"></a>

## UPropertyAnimatorWaveDoubleChannelEvaluatorSystem::UPropertyAnimatorWaveDoubleChannelEvaluatorSystem

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Wave/PropertyAnimatorWaveDoubleChannelEvaluatorSystem.h, строка 15 · prototype

```
UPropertyAnimatorWaveDoubleChannelEvaluatorSystem::UPropertyAnimatorWaveDoubleChannelEvaluatorSystem(const FObjectInitializer & InObjectInitializer)
```

[Разбор связанной реализации](symbols-0890.md#sym-889535)

<a id="sym-889539"></a>

## UPropertyAnimatorWaveDoubleChannelEvaluatorSystem::OnSchedulePersistentTasks

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Wave/PropertyAnimatorWaveDoubleChannelEvaluatorSystem.h, строка 18 · prototype

```
void UPropertyAnimatorWaveDoubleChannelEvaluatorSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * InTaskScheduler)
```

[Разбор связанной реализации](symbols-0890.md#sym-889536)

Комментарий исходника

```
~ Begin UMovieSceneEntitySystem
```

<a id="sym-889540"></a>

## UPropertyAnimatorWaveDoubleChannelEvaluatorSystem::OnRun

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Wave/PropertyAnimatorWaveDoubleChannelEvaluatorSystem.h, строка 19 · prototype

```
void UPropertyAnimatorWaveDoubleChannelEvaluatorSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & InSubsequents)
```

[Разбор связанной реализации](symbols-0890.md#sym-889537)

<a id="sym-889541"></a>

## UPropertyAnimatorWaveDoubleChannelOverrideContainer::SupportsOverride

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Wave/PropertyAnimatorWaveDoubleChannelOverrideContainer.cpp, строка 8 · function

```
bool UPropertyAnimatorWaveDoubleChannelOverrideContainer::SupportsOverride(FName InDefaultChannelTypeName) const
```

AST · строки 8–11

```
10 Возвращает FMovieSceneDoubleChannel::StaticStruct()->GetFName() == InDefaultChannelTypeName
```

<a id="sym-889542"></a>

## UPropertyAnimatorWaveDoubleChannelOverrideContainer::ImportEntityImpl

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Wave/PropertyAnimatorWaveDoubleChannelOverrideContainer.cpp, строка 13 · function

```
void UPropertyAnimatorWaveDoubleChannelOverrideContainer::ImportEntityImpl(const UE::MovieScene::FChannelOverrideEntityImportParams & InOverrideParams,const UE::MovieScene::FEntityImportParams & InImportParams,UE::MovieScene::FImportedEntity * OutImportedEntity)
```

AST · строки 13–28

```
17 Объявляет — using namespace UE::MovieScene;
19 Объявляет — const FPropertyAnimatorComponentTypes* PropertyAnimatorComponents = FPropertyAnimatorComponentTypes::Get();
21 Объявляет — TComponentTypeID<double> ResultComponent = InOverrideParams.ResultComponent.ReinterpretCast<double>();
23 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .Add(PropertyAnimatorComponents->WaveParameters, WaveChannel.Parameters) .Add(ResultComponent, TNumericLimits<double>::Max()) )
```

<a id="sym-889543"></a>

## UPropertyAnimatorWaveDoubleChannelOverrideContainer::GetChannel

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Wave/PropertyAnimatorWaveDoubleChannelOverrideContainer.cpp, строка 30 · function

```
const FMovieSceneChannel * UPropertyAnimatorWaveDoubleChannelOverrideContainer::GetChannel() const
```

Применяет унарный оператор & к WaveChannel и возвращает результат.

AST · строки 30–33

```
32 Возвращает &WaveChannel
```

<a id="sym-889544"></a>

## UPropertyAnimatorWaveDoubleChannelOverrideContainer::GetChannel

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Wave/PropertyAnimatorWaveDoubleChannelOverrideContainer.cpp, строка 35 · function

```
FMovieSceneChannel * UPropertyAnimatorWaveDoubleChannelOverrideContainer::GetChannel()
```

Применяет унарный оператор & к WaveChannel и возвращает результат.

AST · строки 35–38

```
37 Возвращает &WaveChannel
```

<a id="sym-889545"></a>

## UPropertyAnimatorWaveDoubleChannelOverrideContainer::AddChannelProxy

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Wave/PropertyAnimatorWaveDoubleChannelOverrideContainer.cpp, строка 41 · function

```
FMovieSceneChannelHandle UPropertyAnimatorWaveDoubleChannelOverrideContainer::AddChannelProxy(FName InChannelName,FMovieSceneChannelProxyData & InProxyData,const FMovieSceneChannelMetaData & InMetaData)
```

Возвращает результат InProxyData.AddWithDefaultEditorData с аргументами WaveChannel, InMetaData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–46

```
45 Возвращает InProxyData.AddWithDefaultEditorData(WaveChannel, InMetaData)
```

<a id="sym-889546"></a>

## UPropertyAnimatorWaveDoubleChannelOverrideContainer::AddChannelProxy

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Wave/PropertyAnimatorWaveDoubleChannelOverrideContainer.cpp, строка 48 · function

```
void UPropertyAnimatorWaveDoubleChannelOverrideContainer::AddChannelProxy(FName InChannelName,FMovieSceneChannelProxyData & InProxyData)
```

Передаёт управление InProxyData.Add с аргументами WaveChannel. Сам вызов записан как отдельная инструкция.

AST · строки 48–52

```
51 Вызывает InProxyData.Add(WaveChannel)
```

<a id="sym-889547"></a>

## UPropertyAnimatorWaveDoubleChannelOverrideContainer::SupportsOverride

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Wave/PropertyAnimatorWaveDoubleChannelOverrideContainer.h, строка 16 · prototype

```
bool UPropertyAnimatorWaveDoubleChannelOverrideContainer::SupportsOverride(FName InDefaultChannelTypeName) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889541)

Комментарий исходника

```
~ Begin UMovieSceneChannelOverrideContainer
```

<a id="sym-889548"></a>

## UPropertyAnimatorWaveDoubleChannelOverrideContainer::ImportEntityImpl

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Wave/PropertyAnimatorWaveDoubleChannelOverrideContainer.h, строка 17 · prototype

```
void UPropertyAnimatorWaveDoubleChannelOverrideContainer::ImportEntityImpl(const UE::MovieScene::FChannelOverrideEntityImportParams & InOverrideParams,const UE::MovieScene::FEntityImportParams & InImportParams,UE::MovieScene::FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-0890.md#sym-889542)

<a id="sym-889549"></a>

## UPropertyAnimatorWaveDoubleChannelOverrideContainer::GetChannel

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Wave/PropertyAnimatorWaveDoubleChannelOverrideContainer.h, строка 18 · prototype

```
const FMovieSceneChannel * UPropertyAnimatorWaveDoubleChannelOverrideContainer::GetChannel() const
```

[Разбор связанной реализации](symbols-0890.md#sym-889543)

<a id="sym-889550"></a>

## UPropertyAnimatorWaveDoubleChannelOverrideContainer::GetChannel

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Wave/PropertyAnimatorWaveDoubleChannelOverrideContainer.h, строка 19 · prototype

```
FMovieSceneChannel * UPropertyAnimatorWaveDoubleChannelOverrideContainer::GetChannel()
```

[Разбор связанной реализации](symbols-0890.md#sym-889544)

<a id="sym-889551"></a>

## UPropertyAnimatorWaveDoubleChannelOverrideContainer::AddChannelProxy

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Wave/PropertyAnimatorWaveDoubleChannelOverrideContainer.h, строка 21 · prototype

```
FMovieSceneChannelHandle UPropertyAnimatorWaveDoubleChannelOverrideContainer::AddChannelProxy(FName InChannelName,FMovieSceneChannelProxyData & InProxyData,const FMovieSceneChannelMetaData & InMetaData)
```

[Разбор связанной реализации](symbols-0890.md#sym-889545)

<a id="sym-889552"></a>

## UPropertyAnimatorWaveDoubleChannelOverrideContainer::AddChannelProxy

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/MovieScene/Wave/PropertyAnimatorWaveDoubleChannelOverrideContainer.h, строка 23 · prototype

```
void UPropertyAnimatorWaveDoubleChannelOverrideContainer::AddChannelProxy(FName InChannelName,FMovieSceneChannelProxyData & InProxyData)
```

[Разбор связанной реализации](symbols-0890.md#sym-889546)

<a id="sym-889553"></a>

## UPropertyAnimatorPresetLocation::OnPresetRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetLocation.cpp, строка 11 · function

```
void UPropertyAnimatorPresetLocation::OnPresetRegistered()
```

AST · строки 11–16

```
13 Вызывает Super::OnPresetRegistered()
15 Записывает в PresetDisplayName значение LOCTEXT("PresetDisplayName", "Location")
```

<a id="sym-889554"></a>

## UPropertyAnimatorPresetLocation::GetPresetProperties

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetLocation.cpp, строка 18 · function

```
void UPropertyAnimatorPresetLocation::GetPresetProperties(const AActor * InActor,const UPropertyAnimatorCoreBase * InAnimator,TSet<FPropertyAnimatorCoreData> & OutProperties) const
```

AST · строки 18–30

```
20 Если (!InActor->GetRootComponent())
22   Завершает вызов без значения
25 Объявляет — const FName LocationPropertyName = USceneComponent::GetRelativeLocationPropertyName();
26 Объявляет — FProperty* LocationProperty = FindFProperty<FProperty>(USceneComponent::StaticClass(), LocationPropertyName);
27 Вызывает check(LocationProperty)
29 Вызывает OutProperties.Add(FPropertyAnimatorCoreData(InActor->GetRootComponent(), LocationProperty, nullptr))
```

<a id="sym-889555"></a>

## UPropertyAnimatorPresetLocation::OnPresetApplied

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetLocation.cpp, строка 32 · function

```
void UPropertyAnimatorPresetLocation::OnPresetApplied(UPropertyAnimatorCoreBase * InAnimator,const TSet<FPropertyAnimatorCoreData> & InProperties)
```

AST · строки 32–51

```
34 Вызывает Super::OnPresetApplied(InAnimator, InProperties)
36 Перебор — for (const FPropertyAnimatorCoreData& Property : InProperties)
38   Если (UPropertyAnimatorFloatContext* FloatContext = InAnimator->GetLinkedPropertyContext<UPropertyAnimatorFloatContext>(Property))
40     Вызывает FloatContext->SetMode(EPropertyAnimatorCoreMode::Additive)
41     Вызывает FloatContext->SetAmplitudeMin(-100.f)
42     Вызывает FloatContext->SetAmplitudeMax(100.f)
44   Иначе
44     Если (UPropertyAnimatorVectorContext* VectorContext = InAnimator->GetLinkedPropertyContext<UPropertyAnimatorVectorContext>(Property))
46       Вызывает VectorContext->SetMode(EPropertyAnimatorCoreMode::Additive)
47       Вызывает VectorContext->SetAmplitudeMin(FVector(0, 0, -100.f))
48       Вызывает VectorContext->SetAmplitudeMax(FVector(0, 0, 100.f))
```

<a id="sym-889556"></a>

## UPropertyAnimatorPresetLocation::UPropertyAnimatorPresetLocation

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetLocation.h, строка 20 · function

```
UPropertyAnimatorPresetLocation::UPropertyAnimatorPresetLocation()
```

AST · строки 20–23

```
22 Записывает в PresetName значение TEXT("Location")
```

<a id="sym-889557"></a>

## UPropertyAnimatorPresetLocation::OnPresetRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetLocation.h, строка 27 · prototype

```
void UPropertyAnimatorPresetLocation::OnPresetRegistered()
```

[Разбор связанной реализации](symbols-0890.md#sym-889553)

Комментарий исходника

```
~ Begin UPropertyAnimatorCorePresetBase
```

<a id="sym-889558"></a>

## UPropertyAnimatorPresetLocation::GetPresetProperties

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetLocation.h, строка 28 · prototype

```
void UPropertyAnimatorPresetLocation::GetPresetProperties(const AActor * InActor,const UPropertyAnimatorCoreBase * InAnimator,TSet<FPropertyAnimatorCoreData> & OutProperties) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889554)

<a id="sym-889559"></a>

## UPropertyAnimatorPresetLocation::OnPresetApplied

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetLocation.h, строка 29 · prototype

```
void UPropertyAnimatorPresetLocation::OnPresetApplied(UPropertyAnimatorCoreBase * InAnimator,const TSet<FPropertyAnimatorCoreData> & InProperties)
```

[Разбор связанной реализации](symbols-0890.md#sym-889555)

<a id="sym-889560"></a>

## UPropertyAnimatorPresetLocation::LoadPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetLocation.h, строка 30 · function

```
bool UPropertyAnimatorPresetLocation::LoadPreset()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-889561"></a>

## UPropertyAnimatorPresetRotation::OnPresetRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetRotation.cpp, строка 11 · function

```
void UPropertyAnimatorPresetRotation::OnPresetRegistered()
```

AST · строки 11–16

```
13 Вызывает Super::OnPresetRegistered()
15 Записывает в PresetDisplayName значение LOCTEXT("PresetDisplayName", "Rotation")
```

<a id="sym-889562"></a>

## UPropertyAnimatorPresetRotation::GetPresetProperties

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetRotation.cpp, строка 18 · function

```
void UPropertyAnimatorPresetRotation::GetPresetProperties(const AActor * InActor,const UPropertyAnimatorCoreBase * InAnimator,TSet<FPropertyAnimatorCoreData> & OutProperties) const
```

AST · строки 18–30

```
20 Если (!InActor->GetRootComponent())
22   Завершает вызов без значения
25 Объявляет — const FName RotationPropertyName = USceneComponent::GetRelativeRotationPropertyName();
26 Объявляет — FProperty* RotationProperty = FindFProperty<FProperty>(USceneComponent::StaticClass(), RotationPropertyName);
27 Вызывает check(RotationProperty)
29 Вызывает OutProperties.Add(FPropertyAnimatorCoreData(InActor->GetRootComponent(), RotationProperty, nullptr))
```

<a id="sym-889563"></a>

## UPropertyAnimatorPresetRotation::OnPresetApplied

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetRotation.cpp, строка 32 · function

```
void UPropertyAnimatorPresetRotation::OnPresetApplied(UPropertyAnimatorCoreBase * InAnimator,const TSet<FPropertyAnimatorCoreData> & InProperties)
```

AST · строки 32–51

```
34 Вызывает Super::OnPresetApplied(InAnimator, InProperties)
36 Перебор — for (const FPropertyAnimatorCoreData& Property : InProperties)
38   Если (UPropertyAnimatorFloatContext* Context = InAnimator->GetLinkedPropertyContext<UPropertyAnimatorFloatContext>(Property))
40     Вызывает Context->SetMode(EPropertyAnimatorCoreMode::Absolute)
41     Вызывает Context->SetAmplitudeMin(-90.f)
42     Вызывает Context->SetAmplitudeMax(90.f)
44   Иначе
44     Если (UPropertyAnimatorRotatorContext* RotatorContext = InAnimator->GetLinkedPropertyContext<UPropertyAnimatorRotatorContext>(Property))
46       Вызывает RotatorContext->SetMode(EPropertyAnimatorCoreMode::Absolute)
47       Вызывает RotatorContext->SetAmplitudeMin(FRotator(0, -90, 0))
48       Вызывает RotatorContext->SetAmplitudeMax(FRotator(0, 90, 0))
```

<a id="sym-889564"></a>

## UPropertyAnimatorPresetRotation::UPropertyAnimatorPresetRotation

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetRotation.h, строка 20 · function

```
UPropertyAnimatorPresetRotation::UPropertyAnimatorPresetRotation()
```

AST · строки 20–23

```
22 Записывает в PresetName значение TEXT("Rotation")
```

<a id="sym-889565"></a>

## UPropertyAnimatorPresetRotation::OnPresetRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetRotation.h, строка 27 · prototype

```
void UPropertyAnimatorPresetRotation::OnPresetRegistered()
```

[Разбор связанной реализации](symbols-0890.md#sym-889561)

Комментарий исходника

```
~ Begin UPropertyAnimatorCorePresetBase
```

<a id="sym-889566"></a>

## UPropertyAnimatorPresetRotation::GetPresetProperties

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetRotation.h, строка 28 · prototype

```
void UPropertyAnimatorPresetRotation::GetPresetProperties(const AActor * InActor,const UPropertyAnimatorCoreBase * InAnimator,TSet<FPropertyAnimatorCoreData> & OutProperties) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889562)

<a id="sym-889567"></a>

## UPropertyAnimatorPresetRotation::OnPresetApplied

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetRotation.h, строка 29 · prototype

```
void UPropertyAnimatorPresetRotation::OnPresetApplied(UPropertyAnimatorCoreBase * InAnimator,const TSet<FPropertyAnimatorCoreData> & InProperties)
```

[Разбор связанной реализации](symbols-0890.md#sym-889563)

<a id="sym-889568"></a>

## UPropertyAnimatorPresetRotation::LoadPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetRotation.h, строка 30 · function

```
bool UPropertyAnimatorPresetRotation::LoadPreset()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-889569"></a>

## UPropertyAnimatorPresetScale::OnPresetRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetScale.cpp, строка 11 · function

```
void UPropertyAnimatorPresetScale::OnPresetRegistered()
```

AST · строки 11–16

```
13 Вызывает Super::OnPresetRegistered()
15 Записывает в PresetDisplayName значение LOCTEXT("PresetDisplayName", "Scale")
```

<a id="sym-889570"></a>

## UPropertyAnimatorPresetScale::GetPresetProperties

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetScale.cpp, строка 18 · function

```
void UPropertyAnimatorPresetScale::GetPresetProperties(const AActor * InActor,const UPropertyAnimatorCoreBase * InAnimator,TSet<FPropertyAnimatorCoreData> & OutProperties) const
```

AST · строки 18–30

```
20 Если (!InActor->GetRootComponent())
22   Завершает вызов без значения
25 Объявляет — const FName ScalePropertyName = USceneComponent::GetRelativeScale3DPropertyName();
26 Объявляет — FProperty* ScaleProperty = FindFProperty<FProperty>(USceneComponent::StaticClass(), ScalePropertyName);
27 Вызывает check(ScaleProperty)
29 Вызывает OutProperties.Add(FPropertyAnimatorCoreData(InActor->GetRootComponent(), ScaleProperty, nullptr))
```

<a id="sym-889571"></a>

## UPropertyAnimatorPresetScale::OnPresetApplied

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetScale.cpp, строка 32 · function

```
void UPropertyAnimatorPresetScale::OnPresetApplied(UPropertyAnimatorCoreBase * InAnimator,const TSet<FPropertyAnimatorCoreData> & InProperties)
```

AST · строки 32–51

```
34 Вызывает Super::OnPresetApplied(InAnimator, InProperties)
36 Перебор — for (const FPropertyAnimatorCoreData& Property : InProperties)
38   Если (UPropertyAnimatorFloatContext* Context = InAnimator->GetLinkedPropertyContext<UPropertyAnimatorFloatContext>(Property))
40     Вызывает Context->SetMode(EPropertyAnimatorCoreMode::Absolute)
41     Вызывает Context->SetAmplitudeMin(0.f)
42     Вызывает Context->SetAmplitudeMax(1.f)
44   Иначе
44     Если (UPropertyAnimatorVectorContext* VectorContext = InAnimator->GetLinkedPropertyContext<UPropertyAnimatorVectorContext>(Property))
46       Вызывает VectorContext->SetMode(EPropertyAnimatorCoreMode::Absolute)
47       Вызывает VectorContext->SetAmplitudeMin(FVector::ZeroVector)
48       Вызывает VectorContext->SetAmplitudeMax(FVector::OneVector)
```

<a id="sym-889572"></a>

## UPropertyAnimatorPresetScale::UPropertyAnimatorPresetScale

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetScale.h, строка 20 · function

```
UPropertyAnimatorPresetScale::UPropertyAnimatorPresetScale()
```

AST · строки 20–23

```
22 Записывает в PresetName значение TEXT("Scale")
```

<a id="sym-889573"></a>

## UPropertyAnimatorPresetScale::OnPresetRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetScale.h, строка 27 · prototype

```
void UPropertyAnimatorPresetScale::OnPresetRegistered()
```

[Разбор связанной реализации](symbols-0890.md#sym-889569)

Комментарий исходника

```
~ Begin UPropertyAnimatorCorePresetBase
```

<a id="sym-889574"></a>

## UPropertyAnimatorPresetScale::GetPresetProperties

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetScale.h, строка 28 · prototype

```
void UPropertyAnimatorPresetScale::GetPresetProperties(const AActor * InActor,const UPropertyAnimatorCoreBase * InAnimator,TSet<FPropertyAnimatorCoreData> & OutProperties) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889570)

<a id="sym-889575"></a>

## UPropertyAnimatorPresetScale::OnPresetApplied

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetScale.h, строка 29 · prototype

```
void UPropertyAnimatorPresetScale::OnPresetApplied(UPropertyAnimatorCoreBase * InAnimator,const TSet<FPropertyAnimatorCoreData> & InProperties)
```

[Разбор связанной реализации](symbols-0890.md#sym-889571)

<a id="sym-889576"></a>

## UPropertyAnimatorPresetScale::LoadPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetScale.h, строка 30 · function

```
bool UPropertyAnimatorPresetScale::LoadPreset()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-889577"></a>

## UPropertyAnimatorPresetText::OnPresetRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetText.cpp, строка 11 · function

```
void UPropertyAnimatorPresetText::OnPresetRegistered()
```

AST · строки 11–16

```
13 Вызывает Super::OnPresetRegistered()
15 Записывает в PresetDisplayName значение LOCTEXT("PresetDisplayName", "Text")
```

<a id="sym-889578"></a>

## UPropertyAnimatorPresetText::GetPresetProperties

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetText.cpp, строка 18 · function

```
void UPropertyAnimatorPresetText::GetPresetProperties(const AActor * InActor,const UPropertyAnimatorCoreBase * InAnimator,TSet<FPropertyAnimatorCoreData> & OutProperties) const
```

AST · строки 18–31

```
20 Объявляет — const UText3DComponent* TextComponent = InActor->FindComponentByClass<UText3DComponent>();
21 Если (!TextComponent)
23   Завершает вызов без значения
26 Объявляет — static const FName TextPropertyName(TEXT("Text"));
27 Объявляет — FProperty* TextProperty = FindFProperty<FProperty>(UText3DComponent::StaticClass(), TextPropertyName);
28 Вызывает check(TextProperty)
30 Вызывает OutProperties.Add(FPropertyAnimatorCoreData(InActor->GetRootComponent(), TextProperty, nullptr))
```

<a id="sym-889579"></a>

## UPropertyAnimatorPresetText::OnPresetApplied

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetText.cpp, строка 33 · function

```
void UPropertyAnimatorPresetText::OnPresetApplied(UPropertyAnimatorCoreBase * InAnimator,const TSet<FPropertyAnimatorCoreData> & InProperties)
```

AST · строки 33–44

```
35 Вызывает Super::OnPresetApplied(InAnimator, InProperties)
37 Перебор — for (const FPropertyAnimatorCoreData& Property : InProperties)
39   Если (UPropertyAnimatorCoreContext* Context = InAnimator->GetLinkedPropertyContext<UPropertyAnimatorCoreContext>(Property))
41     Вызывает Context->SetMode(EPropertyAnimatorCoreMode::Absolute)
```

<a id="sym-889580"></a>

## UPropertyAnimatorPresetText::UPropertyAnimatorPresetText

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetText.h, строка 20 · function

```
UPropertyAnimatorPresetText::UPropertyAnimatorPresetText()
```

AST · строки 20–23

```
22 Записывает в PresetName значение TEXT("Text")
```

<a id="sym-889581"></a>

## UPropertyAnimatorPresetText::OnPresetRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetText.h, строка 27 · prototype

```
void UPropertyAnimatorPresetText::OnPresetRegistered()
```

[Разбор связанной реализации](symbols-0890.md#sym-889577)

Комментарий исходника

```
~ Begin UPropertyAnimatorCorePresetBase
```

<a id="sym-889582"></a>

## UPropertyAnimatorPresetText::GetPresetProperties

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetText.h, строка 28 · prototype

```
void UPropertyAnimatorPresetText::GetPresetProperties(const AActor * InActor,const UPropertyAnimatorCoreBase * InAnimator,TSet<FPropertyAnimatorCoreData> & OutProperties) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889578)

<a id="sym-889583"></a>

## UPropertyAnimatorPresetText::OnPresetApplied

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetText.h, строка 29 · prototype

```
void UPropertyAnimatorPresetText::OnPresetApplied(UPropertyAnimatorCoreBase * InAnimator,const TSet<FPropertyAnimatorCoreData> & InProperties)
```

[Разбор связанной реализации](symbols-0890.md#sym-889579)

<a id="sym-889584"></a>

## UPropertyAnimatorPresetText::LoadPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetText.h, строка 30 · function

```
bool UPropertyAnimatorPresetText::LoadPreset()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-889585"></a>

## UPropertyAnimatorPresetTextLocation::OnPresetRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetTextLocation.cpp, строка 13 · function

```
void UPropertyAnimatorPresetTextLocation::OnPresetRegistered()
```

AST · строки 13–18

```
15 Вызывает Super::OnPresetRegistered()
17 Записывает в PresetDisplayName значение LOCTEXT("PresetDisplayName", "TextCharacterLocation")
```

<a id="sym-889586"></a>

## UPropertyAnimatorPresetTextLocation::GetPresetProperties

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetTextLocation.cpp, строка 20 · function

```
void UPropertyAnimatorPresetTextLocation::GetPresetProperties(const AActor * InActor,const UPropertyAnimatorCoreBase * InAnimator,TSet<FPropertyAnimatorCoreData> & OutProperties) const
```

AST · строки 20–33

```
22 Объявляет — UText3DComponent* TextComponent = InActor->FindComponentByClass<UText3DComponent>();
23 Если (!TextComponent)
25   Завершает вызов без значения
28 Объявляет — const FName LocationPropertyName = UText3DCharacterBase::GetRelativeLocationPropertyName();
29 Объявляет — FProperty* LocationProperty = FindFProperty<FProperty>(UText3DCharacterBase::StaticClass(), LocationPropertyName);
30 Вызывает check(LocationProperty)
32 Вызывает OutProperties.Add(FPropertyAnimatorCoreData(TextComponent, LocationProperty, nullptr, UPropertyAnimatorTextResolver::StaticClass()))
```

<a id="sym-889587"></a>

## UPropertyAnimatorPresetTextLocation::UPropertyAnimatorPresetTextLocation

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetTextLocation.h, строка 20 · function

```
UPropertyAnimatorPresetTextLocation::UPropertyAnimatorPresetTextLocation()
```

AST · строки 20–23

```
22 Записывает в PresetName значение TEXT("TextCharacterLocation")
```

<a id="sym-889588"></a>

## UPropertyAnimatorPresetTextLocation::OnPresetRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetTextLocation.h, строка 27 · prototype

```
void UPropertyAnimatorPresetTextLocation::OnPresetRegistered()
```

[Разбор связанной реализации](symbols-0890.md#sym-889585)

Комментарий исходника

```
~ Begin UPropertyAnimatorCorePresetBase
```

<a id="sym-889589"></a>

## UPropertyAnimatorPresetTextLocation::GetPresetProperties

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetTextLocation.h, строка 28 · prototype

```
void UPropertyAnimatorPresetTextLocation::GetPresetProperties(const AActor * InActor,const UPropertyAnimatorCoreBase * InAnimator,TSet<FPropertyAnimatorCoreData> & OutProperties) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889586)

<a id="sym-889590"></a>

## UPropertyAnimatorPresetTextRotation::OnPresetRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetTextRotation.cpp, строка 13 · function

```
void UPropertyAnimatorPresetTextRotation::OnPresetRegistered()
```

AST · строки 13–18

```
15 Вызывает Super::OnPresetRegistered()
17 Записывает в PresetDisplayName значение LOCTEXT("PresetDisplayName", "TextCharacterRotation")
```

<a id="sym-889591"></a>

## UPropertyAnimatorPresetTextRotation::GetPresetProperties

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetTextRotation.cpp, строка 20 · function

```
void UPropertyAnimatorPresetTextRotation::GetPresetProperties(const AActor * InActor,const UPropertyAnimatorCoreBase * InAnimator,TSet<FPropertyAnimatorCoreData> & OutProperties) const
```

AST · строки 20–33

```
22 Объявляет — UText3DComponent* TextComponent = InActor->FindComponentByClass<UText3DComponent>();
23 Если (!TextComponent)
25   Завершает вызов без значения
28 Объявляет — const FName RotationPropertyName = UText3DCharacterBase::GetRelativeRotationPropertyName();
29 Объявляет — FProperty* RotationProperty = FindFProperty<FProperty>(UText3DCharacterBase::StaticClass(), RotationPropertyName);
30 Вызывает check(RotationProperty)
32 Вызывает OutProperties.Add(FPropertyAnimatorCoreData(TextComponent, RotationProperty, nullptr, UPropertyAnimatorTextResolver::StaticClass()))
```

<a id="sym-889592"></a>

## UPropertyAnimatorPresetTextRotation::UPropertyAnimatorPresetTextRotation

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetTextRotation.h, строка 20 · function

```
UPropertyAnimatorPresetTextRotation::UPropertyAnimatorPresetTextRotation()
```

AST · строки 20–23

```
22 Записывает в PresetName значение TEXT("TextCharacterRotation")
```

<a id="sym-889593"></a>

## UPropertyAnimatorPresetTextRotation::OnPresetRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetTextRotation.h, строка 27 · prototype

```
void UPropertyAnimatorPresetTextRotation::OnPresetRegistered()
```

[Разбор связанной реализации](symbols-0890.md#sym-889590)

Комментарий исходника

```
~ Begin UPropertyAnimatorCorePresetBase
```

<a id="sym-889594"></a>

## UPropertyAnimatorPresetTextRotation::GetPresetProperties

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetTextRotation.h, строка 28 · prototype

```
void UPropertyAnimatorPresetTextRotation::GetPresetProperties(const AActor * InActor,const UPropertyAnimatorCoreBase * InAnimator,TSet<FPropertyAnimatorCoreData> & OutProperties) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889591)

<a id="sym-889595"></a>

## UPropertyAnimatorPresetTextScale::OnPresetRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetTextScale.cpp, строка 13 · function

```
void UPropertyAnimatorPresetTextScale::OnPresetRegistered()
```

AST · строки 13–18

```
15 Вызывает Super::OnPresetRegistered()
17 Записывает в PresetDisplayName значение LOCTEXT("PresetDisplayName", "TextCharacterScale")
```

<a id="sym-889596"></a>

## UPropertyAnimatorPresetTextScale::GetPresetProperties

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetTextScale.cpp, строка 20 · function

```
void UPropertyAnimatorPresetTextScale::GetPresetProperties(const AActor * InActor,const UPropertyAnimatorCoreBase * InAnimator,TSet<FPropertyAnimatorCoreData> & OutProperties) const
```

AST · строки 20–33

```
22 Объявляет — UText3DComponent* TextComponent = InActor->FindComponentByClass<UText3DComponent>();
23 Если (!TextComponent)
25   Завершает вызов без значения
28 Объявляет — const FName ScalePropertyName = UText3DCharacterBase::GetRelativeScalePropertyName();
29 Объявляет — FProperty* ScaleProperty = FindFProperty<FProperty>(UText3DCharacterBase::StaticClass(), ScalePropertyName);
30 Вызывает check(ScaleProperty)
32 Вызывает OutProperties.Add(FPropertyAnimatorCoreData(TextComponent, ScaleProperty, nullptr, UPropertyAnimatorTextResolver::StaticClass()))
```

<a id="sym-889597"></a>

## UPropertyAnimatorPresetTextScale::UPropertyAnimatorPresetTextScale

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetTextScale.h, строка 20 · function

```
UPropertyAnimatorPresetTextScale::UPropertyAnimatorPresetTextScale()
```

AST · строки 20–23

```
22 Записывает в PresetName значение TEXT("TextCharacterScale")
```

<a id="sym-889598"></a>

## UPropertyAnimatorPresetTextScale::OnPresetRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetTextScale.h, строка 27 · prototype

```
void UPropertyAnimatorPresetTextScale::OnPresetRegistered()
```

[Разбор связанной реализации](symbols-0890.md#sym-889595)

Комментарий исходника

```
~ Begin UPropertyAnimatorCorePresetBase
```

<a id="sym-889599"></a>

## UPropertyAnimatorPresetTextScale::GetPresetProperties

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetTextScale.h, строка 28 · prototype

```
void UPropertyAnimatorPresetTextScale::GetPresetProperties(const AActor * InActor,const UPropertyAnimatorCoreBase * InAnimator,TSet<FPropertyAnimatorCoreData> & OutProperties) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889596)

<a id="sym-889600"></a>

## UPropertyAnimatorPresetTextVisibility::OnPresetRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetTextVisibility.cpp, строка 12 · function

```
void UPropertyAnimatorPresetTextVisibility::OnPresetRegistered()
```

AST · строки 12–17

```
14 Вызывает Super::OnPresetRegistered()
16 Записывает в PresetDisplayName значение LOCTEXT("PresetDisplayName", "TextCharacterVisibility")
```

<a id="sym-889601"></a>

## UPropertyAnimatorPresetTextVisibility::GetPresetProperties

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetTextVisibility.cpp, строка 19 · function

```
void UPropertyAnimatorPresetTextVisibility::GetPresetProperties(const AActor * InActor,const UPropertyAnimatorCoreBase * InAnimator,TSet<FPropertyAnimatorCoreData> & OutProperties) const
```

AST · строки 19–32

```
21 Объявляет — UText3DComponent* TextComponent = InActor->FindComponentByClass<UText3DComponent>();
22 Если (!TextComponent)
24   Завершает вызов без значения
27 Объявляет — const FName VisibilityPropertyName = UText3DCharacterBase::GetVisiblePropertyName();
28 Объявляет — FProperty* VisibilityProperty = FindFProperty<FProperty>(UText3DCharacterBase::StaticClass(), VisibilityPropertyName);
29 Вызывает check(VisibilityProperty)
31 Вызывает OutProperties.Add(FPropertyAnimatorCoreData(TextComponent, VisibilityProperty, nullptr, UPropertyAnimatorTextResolver::StaticClass()))
```

<a id="sym-889602"></a>

## UPropertyAnimatorPresetTextVisibility::UPropertyAnimatorPresetTextVisibility

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetTextVisibility.h, строка 20 · function

```
UPropertyAnimatorPresetTextVisibility::UPropertyAnimatorPresetTextVisibility()
```

AST · строки 20–23

```
22 Записывает в PresetName значение TEXT("TextCharacterVisibility")
```

<a id="sym-889603"></a>

## UPropertyAnimatorPresetTextVisibility::OnPresetRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetTextVisibility.h, строка 27 · prototype

```
void UPropertyAnimatorPresetTextVisibility::OnPresetRegistered()
```

[Разбор связанной реализации](symbols-0890.md#sym-889600)

Комментарий исходника

```
~ Begin UPropertyAnimatorCorePresetBase
```

<a id="sym-889604"></a>

## UPropertyAnimatorPresetTextVisibility::GetPresetProperties

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetTextVisibility.h, строка 28 · prototype

```
void UPropertyAnimatorPresetTextVisibility::GetPresetProperties(const AActor * InActor,const UPropertyAnimatorCoreBase * InAnimator,TSet<FPropertyAnimatorCoreData> & OutProperties) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889601)

<a id="sym-889605"></a>

## UPropertyAnimatorPresetVisibility::OnPresetRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetVisibility.cpp, строка 10 · function

```
void UPropertyAnimatorPresetVisibility::OnPresetRegistered()
```

AST · строки 10–15

```
12 Вызывает Super::OnPresetRegistered()
14 Записывает в PresetDisplayName значение LOCTEXT("PresetDisplayName", "Visibility")
```

<a id="sym-889606"></a>

## UPropertyAnimatorPresetVisibility::GetPresetProperties

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetVisibility.cpp, строка 17 · function

```
void UPropertyAnimatorPresetVisibility::GetPresetProperties(const AActor * InActor,const UPropertyAnimatorCoreBase * InAnimator,TSet<FPropertyAnimatorCoreData> & OutProperties) const
```

AST · строки 17–29

```
19 Если (!InActor->GetRootComponent())
21   Завершает вызов без значения
24 Объявляет — const FName VisibilityPropertyName = USceneComponent::GetVisiblePropertyName();
25 Объявляет — FProperty* VisibilityProperty = FindFProperty<FProperty>(USceneComponent::StaticClass(), VisibilityPropertyName);
26 Вызывает check(VisibilityProperty)
28 Вызывает OutProperties.Add(FPropertyAnimatorCoreData(InActor->GetRootComponent(), VisibilityProperty, nullptr))
```

<a id="sym-889607"></a>

## UPropertyAnimatorPresetVisibility::OnPresetApplied

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetVisibility.cpp, строка 31 · function

```
void UPropertyAnimatorPresetVisibility::OnPresetApplied(UPropertyAnimatorCoreBase * InAnimator,const TSet<FPropertyAnimatorCoreData> & InProperties)
```

AST · строки 31–48

```
33 Вызывает Super::OnPresetApplied(InAnimator, InProperties)
35 Перебор — for (const FPropertyAnimatorCoreData& Property : InProperties)
37   Если (UPropertyAnimatorCoreContext* Context = InAnimator->GetLinkedPropertyContext<UPropertyAnimatorCoreContext>(Property))
39     Если (FBoolConverterRule* ConverterRule = Context->GetConverterRule<FBoolConverterRule>())
41       Вызывает ConverterRule->TrueConditions.Empty()
43       Объявляет — FBoolConverterCondition NewCondition(EBoolConverterComparison::Greater, 0);
44       Вызывает ConverterRule->TrueConditions.Add(NewCondition)
```

<a id="sym-889608"></a>

## UPropertyAnimatorPresetVisibility::UPropertyAnimatorPresetVisibility

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetVisibility.h, строка 20 · function

```
UPropertyAnimatorPresetVisibility::UPropertyAnimatorPresetVisibility()
```

AST · строки 20–23

```
22 Записывает в PresetName значение TEXT("Visibility")
```

<a id="sym-889609"></a>

## UPropertyAnimatorPresetVisibility::OnPresetRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetVisibility.h, строка 27 · prototype

```
void UPropertyAnimatorPresetVisibility::OnPresetRegistered()
```

[Разбор связанной реализации](symbols-0890.md#sym-889605)

Комментарий исходника

```
~ Begin UPropertyAnimatorCorePresetBase
```

<a id="sym-889610"></a>

## UPropertyAnimatorPresetVisibility::GetPresetProperties

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetVisibility.h, строка 28 · prototype

```
void UPropertyAnimatorPresetVisibility::GetPresetProperties(const AActor * InActor,const UPropertyAnimatorCoreBase * InAnimator,TSet<FPropertyAnimatorCoreData> & OutProperties) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889606)

<a id="sym-889611"></a>

## UPropertyAnimatorPresetVisibility::OnPresetApplied

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetVisibility.h, строка 29 · prototype

```
void UPropertyAnimatorPresetVisibility::OnPresetApplied(UPropertyAnimatorCoreBase * InAnimator,const TSet<FPropertyAnimatorCoreData> & InProperties)
```

[Разбор связанной реализации](symbols-0890.md#sym-889607)

<a id="sym-889612"></a>

## UPropertyAnimatorPresetVisibility::LoadPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Presets/PropertyAnimatorPresetVisibility.h, строка 30 · function

```
bool UPropertyAnimatorPresetVisibility::LoadPreset()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-889613"></a>

## UPropertyAnimatorFloatContext::SetAmplitudeMin

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorFloatContext.cpp, строка 7 · function

```
void UPropertyAnimatorFloatContext::SetAmplitudeMin(double InAmplitude)
```

AST · строки 7–10

```
9 Записывает в AmplitudeMin значение GetClampedAmplitude(InAmplitude)
```

<a id="sym-889614"></a>

## UPropertyAnimatorFloatContext::SetAmplitudeMax

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorFloatContext.cpp, строка 12 · function

```
void UPropertyAnimatorFloatContext::SetAmplitudeMax(double InAmplitude)
```

AST · строки 12–15

```
14 Записывает в AmplitudeMax значение GetClampedAmplitude(InAmplitude)
```

<a id="sym-889615"></a>

## UPropertyAnimatorFloatContext::PostEditChangeProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorFloatContext.cpp, строка 18 · function

```
void UPropertyAnimatorFloatContext::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 18–32

```
20 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
22 Объявляет — const FName MemberPropertyName = InPropertyChangedEvent.GetMemberPropertyName();
24 Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UPropertyAnimatorFloatContext, AmplitudeMin))
26   Вызывает SetAmplitudeMin(AmplitudeMin)
28 Иначе
28   Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UPropertyAnimatorFloatContext, AmplitudeMax))
30     Вызывает SetAmplitudeMax(AmplitudeMax)
```

<a id="sym-889616"></a>

## UPropertyAnimatorFloatContext::EvaluateProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorFloatContext.cpp, строка 35 · function

```
bool UPropertyAnimatorFloatContext::EvaluateProperty(const FPropertyAnimatorCoreData & InProperty,const FInstancedPropertyBag & InAnimatorResult,FInstancedPropertyBag & OutEvaluatedValues)
```

AST · строки 35–49

```
37 Объявляет — const TValueOrError<float, EPropertyBagResult> AlphaResult = InAnimatorResult.GetValueFloat(UPropertyAnimatorCoreBase::AlphaParameterName);
38 Объявляет — const TValueOrError<float, EPropertyBagResult> MagnitudeResult = InAnimatorResult.GetValueFloat(UPropertyAnimatorCoreBase::MagnitudeParameterName);
40 Если (AlphaResult.HasValue())
42   Объявляет — const FName PropertyHash = InProperty.GetLocatorPathHash();
43   Вызывает OutEvaluatedValues.AddProperty(PropertyHash, EPropertyBagPropertyType::Double)
44   Вызывает OutEvaluatedValues.SetValueFloat(PropertyHash, MagnitudeResult.GetValue() * FMath::Lerp(AmplitudeMin, AmplitudeMax, AlphaResult.GetValue()))
45   Возвращает true
48 Возвращает false
```

<a id="sym-889617"></a>

## UPropertyAnimatorFloatContext::OnAnimatedPropertyLinked

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorFloatContext.cpp, строка 51 · function

```
void UPropertyAnimatorFloatContext::OnAnimatedPropertyLinked()
```

AST с фрагментами · строки 51–88

```
53 Вызывает Super::OnAnimatedPropertyLinked()
55 Вызывает AmplitudeClampMin.Reset()
56 Вызывает AmplitudeClampMax.Reset()
58 Ветка препроцессора — #if WITH_EDITOR
59   Объявляет — const FPropertyAnimatorCoreData& Property = GetAnimatedProperty();
60   Объявляет — const FProperty* LeafProperty = Property.GetLeafProperty();
62   Вызывает checkf(LeafProperty, TEXT("Animated leaf property must be valid"))
65   Если (LeafProperty->IsA<FNumericProperty>())
67     Если (LeafProperty->HasMetaData(TEXT("ClampMin")))
69       Записывает в AmplitudeMin значение LeafProperty->GetFloatMetaData(FName("ClampMin"))
70       Записывает в AmplitudeClampMin значение AmplitudeMin
72     Иначе
72       Если (LeafProperty->HasMetaData(TEXT("UIMin")))
74         Записывает в AmplitudeMin значение LeafProperty->GetFloatMetaData(FName("UIMin"))
77     Если (LeafProperty->HasMetaData(TEXT("ClampMax")))
79       Записывает в AmplitudeMax значение LeafProperty->GetFloatMetaData(FName("ClampMax"))
80       Записывает в AmplitudeClampMax значение AmplitudeMax
82     Иначе
82       Если (LeafProperty->HasMetaData(TEXT("UIMax")))
84         Записывает в AmplitudeMax значение LeafProperty->GetFloatMetaData(FName("UIMax"))
```

<a id="sym-889618"></a>

## UPropertyAnimatorFloatContext::ImportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorFloatContext.cpp, строка 90 · function

```
bool UPropertyAnimatorFloatContext::ImportPreset(const UPropertyAnimatorCorePresetBase * InPreset,const TSharedRef<FPropertyAnimatorCorePresetArchive> & InValue)
```

AST · строки 90–108

```
92 Если (Super::ImportPreset(InPreset, InValue) && InValue->IsObject())
94   Объявляет — const TSharedPtr<FPropertyAnimatorCorePresetObjectArchive> ContextArchive = InValue->AsMutableObject();
96   Объявляет — double AmplitudeMinValue = AmplitudeMin;
97   Вызывает ContextArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorFloatContext, AmplitudeMin), AmplitudeMinValue)
98   Вызывает SetAmplitudeMin(AmplitudeMinValue)
100   Объявляет — double AmplitudeMaxValue = AmplitudeMax;
101   Вызывает ContextArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorFloatContext, AmplitudeMax), AmplitudeMaxValue)
102   Вызывает SetAmplitudeMax(AmplitudeMaxValue)
104   Возвращает true
107 Возвращает false
```

<a id="sym-889619"></a>

## UPropertyAnimatorFloatContext::ExportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorFloatContext.cpp, строка 110 · function

```
bool UPropertyAnimatorFloatContext::ExportPreset(const UPropertyAnimatorCorePresetBase * InPreset,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

AST · строки 110–123

```
112 Если (Super::ExportPreset(InPreset, OutValue) && OutValue->IsObject())
114   Объявляет — const TSharedPtr<FPropertyAnimatorCorePresetObjectArchive> ContextArchive = OutValue->AsMutableObject();
116   Вызывает ContextArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorFloatContext, AmplitudeMin), AmplitudeMin)
117   Вызывает ContextArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorFloatContext, AmplitudeMax), AmplitudeMax)
119   Возвращает true
122 Возвращает false
```

<a id="sym-889620"></a>

## UPropertyAnimatorFloatContext::GetClampedAmplitude

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorFloatContext.cpp, строка 125 · function

```
double UPropertyAnimatorFloatContext::GetClampedAmplitude(double InAmplitude)
```

AST · строки 125–138

```
127 Если (AmplitudeClampMin.IsSet())
129   Записывает в InAmplitude значение FMath::Max(InAmplitude, AmplitudeClampMin.GetValue())
132 Если (AmplitudeClampMax.IsSet())
134   Записывает в InAmplitude значение FMath::Min(InAmplitude, AmplitudeClampMax.GetValue())
137 Возвращает InAmplitude
```

<a id="sym-889621"></a>

## UPropertyAnimatorRotatorContext::SetAmplitudeMin

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorRotatorContext.cpp, строка 7 · function

```
void UPropertyAnimatorRotatorContext::SetAmplitudeMin(const FRotator & InAmplitude)
```

AST · строки 7–10

```
9 Записывает в AmplitudeMin значение GetClampedAmplitude(InAmplitude)
```

<a id="sym-889622"></a>

## UPropertyAnimatorRotatorContext::SetAmplitudeMax

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorRotatorContext.cpp, строка 12 · function

```
void UPropertyAnimatorRotatorContext::SetAmplitudeMax(const FRotator & InAmplitude)
```

AST · строки 12–15

```
14 Записывает в AmplitudeMax значение GetClampedAmplitude(InAmplitude)
```

<a id="sym-889623"></a>

## UPropertyAnimatorRotatorContext::PostEditChangeProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorRotatorContext.cpp, строка 18 · function

```
void UPropertyAnimatorRotatorContext::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 18–32

```
20 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
22 Объявляет — const FName MemberPropertyName = InPropertyChangedEvent.GetMemberPropertyName();
24 Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UPropertyAnimatorRotatorContext, AmplitudeMin))
26   Вызывает SetAmplitudeMin(AmplitudeMin)
28 Иначе
28   Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UPropertyAnimatorRotatorContext, AmplitudeMax))
30     Вызывает SetAmplitudeMax(AmplitudeMax)
```

<a id="sym-889624"></a>

## UPropertyAnimatorRotatorContext::EvaluateProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorRotatorContext.cpp, строка 35 · function

```
bool UPropertyAnimatorRotatorContext::EvaluateProperty(const FPropertyAnimatorCoreData & InProperty,const FInstancedPropertyBag & InAnimatorResult,FInstancedPropertyBag & OutEvaluatedValues)
```

AST · строки 35–49

```
37 Объявляет — const TValueOrError<float, EPropertyBagResult> AlphaResult = InAnimatorResult.GetValueFloat(UPropertyAnimatorCoreBase::AlphaParameterName);
38 Объявляет — const TValueOrError<float, EPropertyBagResult> MagnitudeResult = InAnimatorResult.GetValueFloat(UPropertyAnimatorCoreBase::MagnitudeParameterName);
40 Если (AlphaResult.HasValue())
42   Объявляет — const FName PropertyHash = InProperty.GetLocatorPathHash();
43   Вызывает OutEvaluatedValues.AddProperty(PropertyHash, EPropertyBagPropertyType::Struct, TBaseStructure<FRotator>::Get())
44   Вызывает OutEvaluatedValues.SetValueStruct(PropertyHash, MagnitudeResult.GetValue() * FMath::LerpRange(AmplitudeMin, AmplitudeMax, AlphaResult.GetValue()))
45   Возвращает true
48 Возвращает false
```

<a id="sym-889625"></a>

## UPropertyAnimatorRotatorContext::OnAnimatedPropertyLinked

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorRotatorContext.cpp, строка 51 · function

```
void UPropertyAnimatorRotatorContext::OnAnimatedPropertyLinked()
```

AST с фрагментами · строки 51–88

```
53 Вызывает Super::OnAnimatedPropertyLinked()
55 Вызывает AmplitudeClampMin.Reset()
56 Вызывает AmplitudeClampMax.Reset()
58 Ветка препроцессора — #if WITH_EDITOR
59   Объявляет — const FPropertyAnimatorCoreData& Property = GetAnimatedProperty();
60   Объявляет — const FProperty* LeafProperty = Property.GetLeafProperty();
62   Вызывает checkf(LeafProperty, TEXT("Animated leaf property must be valid"))
65   Если (LeafProperty->IsA<FStructProperty>())
67     Если (LeafProperty->HasMetaData(TEXT("ClampMin")))
69       Записывает в AmplitudeMin значение FRotator(LeafProperty->GetFloatMetaData(FName("ClampMin")))
70       Записывает в AmplitudeClampMin значение AmplitudeMin
72     Иначе
72       Если (LeafProperty->HasMetaData(TEXT("UIMin")))
74         Записывает в AmplitudeMin значение FRotator(LeafProperty->GetFloatMetaData(FName("UIMin")))
77     Если (LeafProperty->HasMetaData(TEXT("ClampMax")))
79       Записывает в AmplitudeMax значение FRotator(LeafProperty->GetFloatMetaData(FName("ClampMax")))
80       Записывает в AmplitudeClampMax значение AmplitudeMax
82     Иначе
82       Если (LeafProperty->HasMetaData(TEXT("UIMax")))
84         Записывает в AmplitudeMax значение FRotator(LeafProperty->GetFloatMetaData(FName("UIMax")))
```

<a id="sym-889626"></a>

## UPropertyAnimatorRotatorContext::ImportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorRotatorContext.cpp, строка 90 · function

```
bool UPropertyAnimatorRotatorContext::ImportPreset(const UPropertyAnimatorCorePresetBase * InPreset,const TSharedRef<FPropertyAnimatorCorePresetArchive> & InValue)
```

AST · строки 90–112

```
92 Если (Super::ImportPreset(InPreset, InValue) && InValue->IsObject())
94   Объявляет — const TSharedPtr<FPropertyAnimatorCorePresetObjectArchive> ContextArchive = InValue->AsMutableObject();
96   Объявляет — FString AmplitudeMinValue = AmplitudeMin.ToString();
97   Вызывает ContextArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorRotatorContext, AmplitudeMin), AmplitudeMinValue)
98   Объявляет — FRotator ParseAmplitudeMin;
99   Вызывает ParseAmplitudeMin.InitFromString(AmplitudeMinValue)
100   Вызывает SetAmplitudeMin(ParseAmplitudeMin)
102   Объявляет — FString AmplitudeMaxValue = AmplitudeMax.ToString();
103   Вызывает ContextArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorRotatorContext, AmplitudeMax), AmplitudeMaxValue)
104   Объявляет — FRotator ParseAmplitudeMax;
105   Вызывает ParseAmplitudeMax.InitFromString(AmplitudeMaxValue)
106   Вызывает SetAmplitudeMax(ParseAmplitudeMax)
108   Возвращает true
111 Возвращает false
```

<a id="sym-889627"></a>

## UPropertyAnimatorRotatorContext::ExportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorRotatorContext.cpp, строка 114 · function

```
bool UPropertyAnimatorRotatorContext::ExportPreset(const UPropertyAnimatorCorePresetBase * InPreset,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

AST · строки 114–127

```
116 Если (Super::ExportPreset(InPreset, OutValue) && OutValue->IsObject())
118   Объявляет — const TSharedPtr<FPropertyAnimatorCorePresetObjectArchive> ContextArchive = OutValue->AsMutableObject();
120   Вызывает ContextArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorRotatorContext, AmplitudeMin), AmplitudeMin.ToString())
121   Вызывает ContextArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorRotatorContext, AmplitudeMax), AmplitudeMax.ToString())
123   Возвращает true
126 Возвращает false
```

<a id="sym-889628"></a>

## UPropertyAnimatorRotatorContext::GetClampedAmplitude

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorRotatorContext.cpp, строка 129 · function

```
FRotator UPropertyAnimatorRotatorContext::GetClampedAmplitude(FRotator InAmplitude)
```

AST · строки 129–150

```
131 Если (AmplitudeClampMin.IsSet())
133   Объявляет — const FRotator& MinAmplitude = AmplitudeClampMin.GetValue();
135   Записывает в InAmplitude.Roll значение FMath::Max(InAmplitude.Roll, MinAmplitude.Roll)
136   Записывает в InAmplitude.Pitch значение FMath::Max(InAmplitude.Pitch, MinAmplitude.Pitch)
137   Записывает в InAmplitude.Yaw значение FMath::Max(InAmplitude.Yaw, MinAmplitude.Yaw)
140 Если (AmplitudeClampMax.IsSet())
142   Объявляет — const FRotator& MaxAmplitude = AmplitudeClampMax.GetValue();
144   Записывает в InAmplitude.Roll значение FMath::Min(InAmplitude.Roll, MaxAmplitude.Roll)
145   Записывает в InAmplitude.Pitch значение FMath::Min(InAmplitude.Pitch, MaxAmplitude.Pitch)
146   Записывает в InAmplitude.Yaw значение FMath::Min(InAmplitude.Yaw, MaxAmplitude.Yaw)
149 Возвращает InAmplitude
```

<a id="sym-889629"></a>

## UPropertyAnimatorTextResolver::SetUnit

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.cpp, строка 10 · function

```
void UPropertyAnimatorTextResolver::SetUnit(EPropertyAnimatorTextResolverRangeUnit InUnit)
```

Выполняет присваивание Unit из InUnit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 10–13

```
12 Записывает в Unit значение InUnit
```

<a id="sym-889630"></a>

## UPropertyAnimatorTextResolver::SetPercentageRange

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.cpp, строка 15 · function

```
void UPropertyAnimatorTextResolver::SetPercentageRange(float InPercentageRange)
```

AST · строки 15–18

```
17 Записывает в PercentageRange значение FMath::Clamp(InPercentageRange, 0.f, 100.f)
```

<a id="sym-889631"></a>

## UPropertyAnimatorTextResolver::SetPercentageOffset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.cpp, строка 20 · function

```
void UPropertyAnimatorTextResolver::SetPercentageOffset(float InPercentageOffset)
```

Выполняет присваивание PercentageOffset из InPercentageOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–23

```
22 Записывает в PercentageOffset значение InPercentageOffset
```

<a id="sym-889632"></a>

## UPropertyAnimatorTextResolver::SetCharacterRangeCount

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.cpp, строка 25 · function

```
void UPropertyAnimatorTextResolver::SetCharacterRangeCount(int32 InCharacterRangeCount)
```

AST · строки 25–28

```
27 Записывает в CharacterRangeCount значение FMath::Max(InCharacterRangeCount, 0)
```

<a id="sym-889633"></a>

## UPropertyAnimatorTextResolver::SetCharacterOffsetCount

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.cpp, строка 30 · function

```
void UPropertyAnimatorTextResolver::SetCharacterOffsetCount(int32 InCharacterOffsetCount)
```

Выполняет присваивание CharacterOffsetCount из InCharacterOffsetCount. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–33

```
32 Записывает в CharacterOffsetCount значение InCharacterOffsetCount
```

<a id="sym-889634"></a>

## UPropertyAnimatorTextResolver::SetWordRangeCount

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.cpp, строка 35 · function

```
void UPropertyAnimatorTextResolver::SetWordRangeCount(int32 InWordRangeCount)
```

AST · строки 35–38

```
37 Записывает в WordRangeCount значение FMath::Max(InWordRangeCount, 0)
```

<a id="sym-889635"></a>

## UPropertyAnimatorTextResolver::SetWordOffsetCount

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.cpp, строка 40 · function

```
void UPropertyAnimatorTextResolver::SetWordOffsetCount(int32 InWordOffsetCount)
```

Выполняет присваивание WordOffsetCount из InWordOffsetCount. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–43

```
42 Записывает в WordOffsetCount значение InWordOffsetCount
```

<a id="sym-889636"></a>

## UPropertyAnimatorTextResolver::SetDirection

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.cpp, строка 45 · function

```
void UPropertyAnimatorTextResolver::SetDirection(EPropertyAnimatorTextResolverRangeDirection InDirection)
```

Выполняет присваивание Direction из InDirection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–48

```
47 Записывает в Direction значение InDirection
```

<a id="sym-889637"></a>

## UPropertyAnimatorTextResolver::FixUpProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.cpp, строка 50 · function

```
bool UPropertyAnimatorTextResolver::FixUpProperty(FPropertyAnimatorCoreData & InOldProperty)
```

AST · строки 50–74

```
52 Если (InOldProperty.GetPropertyResolver() != this)
54   Возвращает false
57 Объявляет — TSet<FPropertyAnimatorCoreData> TemplateProperties;
58 Объявляет — const TArray<FName> SearchPaths = InOldProperty.GetChainPropertyNames();
59 Вызывает GetTemplateProperties(InOldProperty.GetOwningActor(), TemplateProperties, &SearchPaths)
61 Если (TemplateProperties.Num() != 1)
63   Возвращает false
66 Объявляет — FPropertyAnimatorCoreData TemplateProperty = TemplateProperties.Array()[0];
67 Если (TemplateProperty == InOldProperty)
69   Возвращает false
72 Записывает в InOldProperty значение TemplateProperty
73 Возвращает true
```

<a id="sym-889638"></a>

## UPropertyAnimatorTextResolver::GetTemplateProperties

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.cpp, строка 76 · function

```
void UPropertyAnimatorTextResolver::GetTemplateProperties(UObject * InContext,TSet<FPropertyAnimatorCoreData> & OutProperties,const TArray<FName> * InSearchPath)
```

AST · строки 76–146

```
78 Объявляет — const AActor* Actor = Cast<AActor>(InContext);
79 Если (!Actor)
81   Завершает вызов без значения
84 Объявляет — UText3DComponent* TextComponent = Actor->FindComponentByClass<UText3DComponent>();
85 Если (!TextComponent)
87   Завершает вызов без значения
90 Объявляет — TArray<FPropertyAnimatorCoreData> TemplateProperties;
91 Вызывает TemplateProperties.Reserve(4)
93 Объявляет — FProperty* RelativeLocation = FindFProperty<FProperty>(UText3DCharacterBase::StaticClass(), UText3DCharacterBase::GetRelativeLocationPropertyName());
94 Объявляет — FPropertyAnimatorCoreData RelativeLocationProperty(TextComponent, RelativeLocation, nullptr, GetClass());
95 Вызывает TemplateProperties.Add(RelativeLocationProperty)
97 Объявляет — FProperty* RelativeRotation = FindFProperty<FProperty>(UText3DCharacterBase::StaticClass(), UText3DCharacterBase::GetRelativeRotationPropertyName());
98 Объявляет — FPropertyAnimatorCoreData RelativeRotationProperty(TextComponent, RelativeRotation, nullptr, GetClass());
99 Вызывает TemplateProperties.Add(RelativeRotationProperty)
101 Объявляет — FProperty* RelativeScale = FindFProperty<FProperty>(UText3DCharacterBase::StaticClass(), UText3DCharacterBase::GetRelativeScalePropertyName());
102 Объявляет — FPropertyAnimatorCoreData RelativeScaleProperty(TextComponent, RelativeScale, nullptr, GetClass());
103 Вызывает TemplateProperties.Add(RelativeScaleProperty)
105 Объявляет — FProperty* Visible = FindFProperty<FProperty>(UText3DCharacterBase::StaticClass(), UText3DCharacterBase::GetVisiblePropertyName());
106 Объявляет — FPropertyAnimatorCoreData VisibleProperty(TextComponent, Visible, nullptr, GetClass());
107 Вызывает TemplateProperties.Add(VisibleProperty)
109 Если (!InSearchPath || InSearchPath->IsEmpty())
111   Вызывает OutProperties.Append(TemplateProperties)
112   Завершает вызов без значения
115 Цикл с условием — while (!TemplateProperties.IsEmpty())
117   Объявляет — FPropertyAnimatorCoreData TemplateProperty = TemplateProperties.Pop();
118   Объявляет — const TArray<FName> ChainPropertyNames = TemplateProperty.GetChainPropertyNames();
119   Перебор — for (TConstEnumerateRef<FName> TemplatePathPart : EnumerateRange(ChainPropertyNames))
121     Если (!InSearchPath->IsValidIndex(TemplatePathPart.GetIndex()))
123       Выходит из ближайшего цикла или switch — break;
126     Объявляет — const FName& SearchPathPart = (*InSearchPath)[TemplatePathPart.GetIndex()];
127     Если (SearchPathPart != (*TemplatePathPart))
129       Выходит из ближайшего цикла или switch — break;
132     Если (ChainPropertyNames.Num() < InSearchPath->Num())
134       Объявляет — int32 DepthSearch = InSearchPath->Num() - ChainPropertyNames.Num();
135       Вызывает TemplateProperties.Append(TemplateProperty.GetChildrenProperties(DepthSearch))
136       Выходит из ближайшего цикла или switch — break;
139     Если (TemplatePathPart.GetIndex() == InSearchPath->Num() - 1)
141       Вызывает OutProperties.Add(TemplateProperty)
142       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-889639"></a>

## UPropertyAnimatorTextResolver::ResolveTemplateProperties

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.cpp, строка 148 · function

```
void UPropertyAnimatorTextResolver::ResolveTemplateProperties(const FPropertyAnimatorCoreData & InTemplateProperty,TArray<FPropertyAnimatorCoreData> & OutProperties,bool bInForEvaluation)
```

AST · строки 148–308

```
150 Если (!InTemplateProperty.IsResolvable())
152   Завершает вызов без значения
155 Объявляет — const UText3DComponent* TextComponent = Cast<UText3DComponent>(InTemplateProperty.GetOwningComponent());
156 Если (!TextComponent)
158   Завершает вызов без значения
161 Объявляет — const TArray<FProperty*> ChainProperties = InTemplateProperty.GetChainProperties();
164 Вызывает TextComponent->ForEachCharacter([this, &OutProperties, &ChainProperties](UText3DCharacterBase* InCharacter, uint16 InIndex, uint16 InCount) { FPropertyAnimatorCoreData CharacterProperty(InCharacter, ChainProperties); OutProperties.Emplace(CharacterProperty); })
170 Если (!bInForEvaluation || OutProperties.IsEmpty())
172   Завершает вызов без значения
175 Объявляет — const int32 MaxIndex = OutProperties.Num();
176 Объявляет — int32 BeginIndex = 0;
177 Объявляет — int32 EndIndex = 0;
179 Выбор ветви — switch (Unit)
181   Ветка EPropertyAnimatorTextResolverRangeUnit::Percentage
183     Объявляет — const float Range = PercentageRange / 100.f;
184     Объявляет — const float Offset = PercentageOffset / 100.f;
186     Объявляет — const int32 RangeCount = FMath::Clamp(FMath::RoundToInt(MaxIndex * Range), 0, MaxIndex);
187     Объявляет — int32 RangeOffset = FMath::RoundToInt(MaxIndex * Offset);
189     Объявляет — int32 CharacterStart = 0;
190     Объявляет — int32 CharacterEnd = RangeCount;
192     Если (Direction == EPropertyAnimatorTextResolverRangeDirection::RightToLeft)
194       Записывает в CharacterStart значение MaxIndex - RangeCount
195       Записывает в CharacterEnd значение MaxIndex
196       Обновляет RangeOffset операцией *= с -1
198     Иначе
198       Если (Direction == EPropertyAnimatorTextResolverRangeDirection::FromCenter)
200         Объявляет — const int32 CharacterMid = MaxIndex / 2;
201         Объявляет — const int32 ExpansionLeft = RangeCount / 2;
202         Объявляет — const int32 ExpansionRight = RangeCount - ExpansionLeft;
203         Записывает в CharacterStart значение CharacterMid - ExpansionLeft
204         Записывает в CharacterEnd значение CharacterMid + ExpansionRight
207     Записывает в BeginIndex значение CharacterStart + RangeOffset
208     Записывает в EndIndex значение CharacterEnd + RangeOffset
210     Выходит из ближайшего цикла или switch — break;
212   Ветка EPropertyAnimatorTextResolverRangeUnit::Character
214     Объявляет — const int32 RangeCount = CharacterRangeCount;
215     Объявляет — int32 RangeOffset = CharacterOffsetCount;
216     Объявляет — int32 CharacterStart = 0;
217     Объявляет — int32 CharacterEnd = CharacterRangeCount - 1;
219     Если (Direction == EPropertyAnimatorTextResolverRangeDirection::RightToLeft)
221       Записывает в CharacterStart значение MaxIndex - RangeCount
222       Записывает в CharacterEnd значение MaxIndex
223       Обновляет RangeOffset операцией *= с -1
225     Иначе
225       Если (Direction == EPropertyAnimatorTextResolverRangeDirection::FromCenter)
227         Объявляет — const int32 CharacterMid = MaxIndex / 2;
228         Объявляет — const int32 ExpansionLeft = RangeCount / 2;
229         Объявляет — const int32 ExpansionRight = RangeCount - ExpansionLeft;
230         Записывает в CharacterStart значение CharacterMid - ExpansionLeft
231         Записывает в CharacterEnd значение CharacterMid + ExpansionRight
234     Записывает в BeginIndex значение CharacterStart + RangeOffset
235     Записывает в EndIndex значение CharacterEnd + RangeOffset
237     Выходит из ближайшего цикла или switch — break;
239   Ветка EPropertyAnimatorTextResolverRangeUnit::Word
241     Объявляет — const FText3DStatistics& TextStats = TextComponent->GetStatistics();
243     Если (TextStats.Words.IsEmpty())
245       Выходит из ближайшего цикла или switch — break;
248     Объявляет — const int32 WordCount = TextStats.Words.Num();
249     Объявляет — const int32 RangeCount = FMath::Clamp(WordRangeCount, 0, WordCount);
250     Объявляет — int32 WordOffset = WordOffsetCount;
252     Объявляет — int32 WordStart = 0;
253     Объявляет — int32 WordEnd = RangeCount - 1;
255     Если (Direction == EPropertyAnimatorTextResolverRangeDirection::RightToLeft)
257       Записывает в WordStart значение WordCount - RangeCount
258       Записывает в WordEnd значение WordCount - 1
259       Обновляет WordOffset операцией *= с -1
261     Иначе
261       Если (Direction == EPropertyAnimatorTextResolverRangeDirection::FromCenter)
263         Объявляет — const int32 WordMid = WordCount / 2;
264         Объявляет — const int32 ExpansionLeft = RangeCount / 2;
265         Объявляет — const int32 ExpansionRight = RangeCount - ExpansionLeft;
267         Записывает в WordStart значение WordMid - ExpansionLeft
268         Записывает в WordEnd значение WordMid + ExpansionRight - 1
271     Обновляет WordStart операцией += с WordOffset
272     Обновляет WordEnd операцией += с WordOffset
274     Если (TextStats.Words.IsValidIndex(WordStart))
276       Записывает в BeginIndex значение TextStats.Words[WordStart].RenderRange.BeginIndex
279     Если (TextStats.Words.IsValidIndex(WordEnd))
281       Записывает в EndIndex значение TextStats.Words[WordEnd].RenderRange.EndIndex
283     Иначе
283       Если (WordEnd >= WordCount && WordStart < WordCount)
285         Записывает в EndIndex значение TextStats.Words.Last().RenderRange.EndIndex
288     Выходит из ближайшего цикла или switch — break;
291 Если (EndIndex < 0 || BeginIndex > EndIndex || BeginIndex == EndIndex || BeginIndex > MaxIndex)
293   Вызывает OutProperties.Empty()
294   Завершает вызов без значения
298 Если (EndIndex < MaxIndex)
300   Вызывает OutProperties.RemoveAt(EndIndex, MaxIndex - EndIndex)
304 Если (BeginIndex > 0 && BeginIndex <= MaxIndex)
306   Вызывает OutProperties.RemoveAt(0, BeginIndex)
```

<a id="sym-889640"></a>

## UPropertyAnimatorTextResolver::ResolveTemplateProperties::__anon7a41889f0102

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.cpp, строка 165 · function

```
UPropertyAnimatorTextResolver::ResolveTemplateProperties::__anon7a41889f0102(UText3DCharacterBase* InCharacter, uint16 InIndex, uint16 InCount)
```

Лямбда AST · строки 165–168

```
164 Захват лямбды — [this, &OutProperties, &ChainProperties]
166 Объявляет — FPropertyAnimatorCoreData CharacterProperty(InCharacter, ChainProperties);
167 Вызывает OutProperties.Emplace(CharacterProperty)
```

<a id="sym-889641"></a>

## UPropertyAnimatorTextResolver::ImportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.cpp, строка 310 · function

```
bool UPropertyAnimatorTextResolver::ImportPreset(const UPropertyAnimatorCorePresetBase * InPreset,const TSharedRef<FPropertyAnimatorCorePresetArchive> & InValue)
```

AST · строки 310–366

```
312 Если (Super::ImportPreset(InPreset, InValue) && InValue->IsObject())
314   Объявляет — const TSharedPtr<FPropertyAnimatorCorePresetObjectArchive> ResolverArchive = InValue->AsMutableObject();
316   Объявляет — uint64 UnitValue = static_cast<uint64>(Unit);
317   Вызывает ResolverArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorTextResolver, Unit), UnitValue)
318   Вызывает SetUnit(static_cast<EPropertyAnimatorTextResolverRangeUnit>(UnitValue))
321   Объявляет — double PercentageRangeValue = PercentageRange;
322   Вызывает ResolverArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorTextResolver, PercentageRange), PercentageRangeValue)
323   Вызывает SetPercentageRange(PercentageRangeValue)
327   Объявляет — double PercentageOffsetValue = PercentageOffset;
328   Вызывает ResolverArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorTextResolver, PercentageOffset), PercentageOffsetValue)
329   Вызывает SetPercentageOffset(PercentageOffsetValue)
333   Объявляет — int64 CharacterRangeCountValue = CharacterRangeCount;
334   Вызывает ResolverArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorTextResolver, CharacterRangeCount), CharacterRangeCountValue)
335   Вызывает SetCharacterRangeCount(CharacterRangeCountValue)
339   Объявляет — int64 CharacterOffsetCountValue = CharacterOffsetCount;
340   Вызывает ResolverArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorTextResolver, CharacterOffsetCount), CharacterOffsetCountValue)
341   Вызывает SetCharacterOffsetCount(CharacterOffsetCountValue)
345   Объявляет — int64 WordRangeCountValue = WordRangeCount;
346   Вызывает ResolverArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorTextResolver, WordRangeCount), WordRangeCountValue)
347   Вызывает SetWordRangeCount(WordRangeCountValue)
351   Объявляет — int64 WordOffsetCountValue = WordOffsetCount;
352   Вызывает ResolverArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorTextResolver, WordOffsetCount), WordOffsetCountValue)
353   Вызывает SetWordOffsetCount(WordOffsetCountValue)
357   Объявляет — uint64 DirectionValue = static_cast<uint64>(Direction);
358   Вызывает ResolverArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorTextResolver, Direction), DirectionValue)
359   Вызывает SetDirection(static_cast<EPropertyAnimatorTextResolverRangeDirection>(DirectionValue))
362   Возвращает true
365 Возвращает false
```

<a id="sym-889642"></a>

## UPropertyAnimatorTextResolver::ExportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.cpp, строка 368 · function

```
bool UPropertyAnimatorTextResolver::ExportPreset(const UPropertyAnimatorCorePresetBase * InPreset,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

AST · строки 368–387

```
370 Если (Super::ExportPreset(InPreset, OutValue) && OutValue->IsObject())
372   Объявляет — const TSharedPtr<FPropertyAnimatorCorePresetObjectArchive> ResolverArchive = OutValue->AsMutableObject();
374   Вызывает ResolverArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorTextResolver, Unit), static_cast<uint64>(Unit))
375   Вызывает ResolverArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorTextResolver, PercentageRange), PercentageRange)
376   Вызывает ResolverArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorTextResolver, PercentageOffset), PercentageOffset)
377   Вызывает ResolverArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorTextResolver, CharacterRangeCount), static_cast<int64>(CharacterRangeCount))
378   Вызывает ResolverArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorTextResolver, CharacterOffsetCount), static_cast<int64>(CharacterOffsetCount))
379   Вызывает ResolverArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorTextResolver, WordRangeCount), static_cast<int64>(WordRangeCount))
380   Вызывает ResolverArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorTextResolver, WordOffsetCount), static_cast<int64>(WordOffsetCount))
381   Вызывает ResolverArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorTextResolver, Direction), static_cast<uint64>(Direction))
383   Возвращает true
386 Возвращает false
```

<a id="sym-889643"></a>

## UPropertyAnimatorTextResolver::UPropertyAnimatorTextResolver

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.h, строка 37 · function

```
UPropertyAnimatorTextResolver::UPropertyAnimatorTextResolver()
```

AST · строки 37–39

```
38 Инициализирует — : UPropertyAnimatorCoreResolver(TEXT("TextChars"))
39 Пустое тело функции.
```

<a id="sym-889644"></a>

## UPropertyAnimatorTextResolver::SetUnit

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.h, строка 41 · prototype

```
void UPropertyAnimatorTextResolver::SetUnit(EPropertyAnimatorTextResolverRangeUnit InUnit)
```

[Разбор связанной реализации](symbols-0890.md#sym-889629)

<a id="sym-889645"></a>

## UPropertyAnimatorTextResolver::GetUnit

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.h, строка 42 · function

```
EPropertyAnimatorTextResolverRangeUnit UPropertyAnimatorTextResolver::GetUnit() const
```

AST · строки 42–45

```
44 Возвращает Unit
```

<a id="sym-889646"></a>

## UPropertyAnimatorTextResolver::GetPercentageRange

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.h, строка 47 · function

```
float UPropertyAnimatorTextResolver::GetPercentageRange() const
```

AST · строки 47–50

```
49 Возвращает PercentageRange
```

<a id="sym-889647"></a>

## UPropertyAnimatorTextResolver::SetPercentageRange

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.h, строка 52 · prototype

```
void UPropertyAnimatorTextResolver::SetPercentageRange(float InPercentageRange)
```

[Разбор связанной реализации](symbols-0890.md#sym-889630)

<a id="sym-889648"></a>

## UPropertyAnimatorTextResolver::GetPercentageOffset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.h, строка 54 · function

```
float UPropertyAnimatorTextResolver::GetPercentageOffset() const
```

AST · строки 54–57

```
56 Возвращает PercentageOffset
```

<a id="sym-889649"></a>

## UPropertyAnimatorTextResolver::SetPercentageOffset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.h, строка 59 · prototype

```
void UPropertyAnimatorTextResolver::SetPercentageOffset(float InPercentageOffset)
```

[Разбор связанной реализации](symbols-0890.md#sym-889631)

<a id="sym-889650"></a>

## UPropertyAnimatorTextResolver::GetCharacterRangeCount

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.h, строка 61 · function

```
int32 UPropertyAnimatorTextResolver::GetCharacterRangeCount() const
```

AST · строки 61–64

```
63 Возвращает CharacterRangeCount
```

<a id="sym-889651"></a>

## UPropertyAnimatorTextResolver::SetCharacterRangeCount

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.h, строка 66 · prototype

```
void UPropertyAnimatorTextResolver::SetCharacterRangeCount(int32 InCharacterRangeCount)
```

[Разбор связанной реализации](symbols-0890.md#sym-889632)

<a id="sym-889652"></a>

## UPropertyAnimatorTextResolver::GetCharacterOffsetCount

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.h, строка 68 · function

```
int32 UPropertyAnimatorTextResolver::GetCharacterOffsetCount() const
```

AST · строки 68–71

```
70 Возвращает CharacterOffsetCount
```

<a id="sym-889653"></a>

## UPropertyAnimatorTextResolver::SetCharacterOffsetCount

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.h, строка 73 · prototype

```
void UPropertyAnimatorTextResolver::SetCharacterOffsetCount(int32 InCharacterOffsetCount)
```

[Разбор связанной реализации](symbols-0890.md#sym-889633)

<a id="sym-889654"></a>

## UPropertyAnimatorTextResolver::GetWordRangeCount

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.h, строка 75 · function

```
int32 UPropertyAnimatorTextResolver::GetWordRangeCount() const
```

AST · строки 75–78

```
77 Возвращает WordRangeCount
```

<a id="sym-889655"></a>

## UPropertyAnimatorTextResolver::SetWordRangeCount

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.h, строка 80 · prototype

```
void UPropertyAnimatorTextResolver::SetWordRangeCount(int32 InWordRangeCount)
```

[Разбор связанной реализации](symbols-0890.md#sym-889634)

<a id="sym-889656"></a>

## UPropertyAnimatorTextResolver::GetWordOffsetCount

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.h, строка 82 · function

```
int32 UPropertyAnimatorTextResolver::GetWordOffsetCount() const
```

AST · строки 82–85

```
84 Возвращает WordOffsetCount
```

<a id="sym-889657"></a>

## UPropertyAnimatorTextResolver::SetWordOffsetCount

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.h, строка 87 · prototype

```
void UPropertyAnimatorTextResolver::SetWordOffsetCount(int32 InWordOffsetCount)
```

[Разбор связанной реализации](symbols-0890.md#sym-889635)

<a id="sym-889658"></a>

## UPropertyAnimatorTextResolver::SetDirection

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.h, строка 89 · prototype

```
void UPropertyAnimatorTextResolver::SetDirection(EPropertyAnimatorTextResolverRangeDirection InDirection)
```

[Разбор связанной реализации](symbols-0890.md#sym-889636)

<a id="sym-889659"></a>

## UPropertyAnimatorTextResolver::GetDirection

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.h, строка 90 · function

```
EPropertyAnimatorTextResolverRangeDirection UPropertyAnimatorTextResolver::GetDirection() const
```

AST · строки 90–93

```
92 Возвращает Direction
```

<a id="sym-889660"></a>

## UPropertyAnimatorTextResolver::FixUpProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.h, строка 97 · prototype

```
bool UPropertyAnimatorTextResolver::FixUpProperty(FPropertyAnimatorCoreData & InOldProperty)
```

[Разбор связанной реализации](symbols-0890.md#sym-889637)

Комментарий исходника

```
~ Begin UPropertyAnimatorCoreResolver
```

<a id="sym-889661"></a>

## UPropertyAnimatorTextResolver::GetTemplateProperties

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.h, строка 98 · prototype

```
void UPropertyAnimatorTextResolver::GetTemplateProperties(UObject * InContext,TSet<FPropertyAnimatorCoreData> & OutProperties,const TArray<FName> * InSearchPath)
```

[Разбор связанной реализации](symbols-0890.md#sym-889638)

<a id="sym-889662"></a>

## UPropertyAnimatorTextResolver::ResolveTemplateProperties

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.h, строка 99 · prototype

```
void UPropertyAnimatorTextResolver::ResolveTemplateProperties(const FPropertyAnimatorCoreData & InTemplateProperty,TArray<FPropertyAnimatorCoreData> & OutProperties,bool bInForEvaluation)
```

[Разбор связанной реализации](symbols-0890.md#sym-889639)

<a id="sym-889663"></a>

## UPropertyAnimatorTextResolver::ImportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.h, строка 100 · prototype

```
bool UPropertyAnimatorTextResolver::ImportPreset(const UPropertyAnimatorCorePresetBase * InPreset,const TSharedRef<FPropertyAnimatorCorePresetArchive> & InValue)
```

[Разбор связанной реализации](symbols-0890.md#sym-889641)

<a id="sym-889664"></a>

## UPropertyAnimatorTextResolver::ExportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorTextResolver.h, строка 101 · prototype

```
bool UPropertyAnimatorTextResolver::ExportPreset(const UPropertyAnimatorCorePresetBase * InPreset,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889642)

<a id="sym-889665"></a>

## UPropertyAnimatorVectorContext::SetAmplitudeMin

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorVectorContext.cpp, строка 7 · function

```
void UPropertyAnimatorVectorContext::SetAmplitudeMin(const FVector & InAmplitude)
```

AST · строки 7–10

```
9 Записывает в AmplitudeMin значение GetClampedAmplitude(InAmplitude)
```

<a id="sym-889666"></a>

## UPropertyAnimatorVectorContext::SetAmplitudeMax

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorVectorContext.cpp, строка 12 · function

```
void UPropertyAnimatorVectorContext::SetAmplitudeMax(const FVector & InAmplitude)
```

AST · строки 12–15

```
14 Записывает в AmplitudeMax значение GetClampedAmplitude(InAmplitude)
```

<a id="sym-889667"></a>

## UPropertyAnimatorVectorContext::PostEditChangeProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorVectorContext.cpp, строка 18 · function

```
void UPropertyAnimatorVectorContext::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 18–32

```
20 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
22 Объявляет — const FName MemberPropertyName = InPropertyChangedEvent.GetMemberPropertyName();
24 Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UPropertyAnimatorVectorContext, AmplitudeMin))
26   Вызывает SetAmplitudeMin(AmplitudeMin)
28 Иначе
28   Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UPropertyAnimatorVectorContext, AmplitudeMax))
30     Вызывает SetAmplitudeMax(AmplitudeMax)
```

<a id="sym-889668"></a>

## UPropertyAnimatorVectorContext::EvaluateProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorVectorContext.cpp, строка 35 · function

```
bool UPropertyAnimatorVectorContext::EvaluateProperty(const FPropertyAnimatorCoreData & InProperty,const FInstancedPropertyBag & InAnimatorResult,FInstancedPropertyBag & OutEvaluatedValues)
```

AST · строки 35–49

```
37 Объявляет — const TValueOrError<float, EPropertyBagResult> AlphaResult = InAnimatorResult.GetValueFloat(UPropertyAnimatorCoreBase::AlphaParameterName);
38 Объявляет — const TValueOrError<float, EPropertyBagResult> MagnitudeResult = InAnimatorResult.GetValueFloat(UPropertyAnimatorCoreBase::MagnitudeParameterName);
40 Если (AlphaResult.HasValue())
42   Объявляет — const FName PropertyHash = InProperty.GetLocatorPathHash();
43   Вызывает OutEvaluatedValues.AddProperty(PropertyHash, EPropertyBagPropertyType::Struct, TBaseStructure<FVector>::Get())
44   Вызывает OutEvaluatedValues.SetValueStruct(PropertyHash, MagnitudeResult.GetValue() * FMath::Lerp(AmplitudeMin, AmplitudeMax, AlphaResult.GetValue()))
45   Возвращает true
48 Возвращает false
```

<a id="sym-889669"></a>

## UPropertyAnimatorVectorContext::OnAnimatedPropertyLinked

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorVectorContext.cpp, строка 51 · function

```
void UPropertyAnimatorVectorContext::OnAnimatedPropertyLinked()
```

AST с фрагментами · строки 51–88

```
53 Вызывает Super::OnAnimatedPropertyLinked()
55 Вызывает AmplitudeClampMin.Reset()
56 Вызывает AmplitudeClampMax.Reset()
58 Ветка препроцессора — #if WITH_EDITOR
59   Объявляет — const FPropertyAnimatorCoreData& Property = GetAnimatedProperty();
60   Объявляет — const FProperty* LeafProperty = Property.GetLeafProperty();
62   Вызывает checkf(LeafProperty, TEXT("Animated leaf property must be valid"))
65   Если (LeafProperty->IsA<FStructProperty>())
67     Если (LeafProperty->HasMetaData(TEXT("ClampMin")))
69       Записывает в AmplitudeMin значение FVector(LeafProperty->GetFloatMetaData(FName("ClampMin")))
70       Записывает в AmplitudeClampMin значение AmplitudeMin
72     Иначе
72       Если (LeafProperty->HasMetaData(TEXT("UIMin")))
74         Записывает в AmplitudeMin значение FVector(LeafProperty->GetFloatMetaData(FName("UIMin")))
77     Если (LeafProperty->HasMetaData(TEXT("ClampMax")))
79       Записывает в AmplitudeMax значение FVector(LeafProperty->GetFloatMetaData(FName("ClampMax")))
80       Записывает в AmplitudeClampMax значение AmplitudeMax
82     Иначе
82       Если (LeafProperty->HasMetaData(TEXT("UIMax")))
84         Записывает в AmplitudeMax значение FVector(LeafProperty->GetFloatMetaData(FName("UIMax")))
```

<a id="sym-889670"></a>

## UPropertyAnimatorVectorContext::ImportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorVectorContext.cpp, строка 90 · function

```
bool UPropertyAnimatorVectorContext::ImportPreset(const UPropertyAnimatorCorePresetBase * InPreset,const TSharedRef<FPropertyAnimatorCorePresetArchive> & InValue)
```

AST · строки 90–112

```
92 Если (Super::ImportPreset(InPreset, InValue) && InValue->IsObject())
94   Объявляет — const TSharedPtr<FPropertyAnimatorCorePresetObjectArchive> ContextArchive = InValue->AsMutableObject();
96   Объявляет — FString AmplitudeMinValue = AmplitudeMin.ToString();
97   Вызывает ContextArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorVectorContext, AmplitudeMin), AmplitudeMinValue)
98   Объявляет — FVector ParseAmplitudeMin;
99   Вызывает ParseAmplitudeMin.InitFromString(AmplitudeMinValue)
100   Вызывает SetAmplitudeMin(ParseAmplitudeMin)
102   Объявляет — FString AmplitudeMaxValue = AmplitudeMax.ToString();
103   Вызывает ContextArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorVectorContext, AmplitudeMax), AmplitudeMaxValue)
104   Объявляет — FVector ParseAmplitudeMax;
105   Вызывает ParseAmplitudeMax.InitFromString(AmplitudeMaxValue)
106   Вызывает SetAmplitudeMax(ParseAmplitudeMax)
108   Возвращает true
111 Возвращает false
```

<a id="sym-889671"></a>

## UPropertyAnimatorVectorContext::ExportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorVectorContext.cpp, строка 114 · function

```
bool UPropertyAnimatorVectorContext::ExportPreset(const UPropertyAnimatorCorePresetBase * InPreset,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

AST · строки 114–127

```
116 Если (Super::ExportPreset(InPreset, OutValue) && OutValue->IsObject())
118   Объявляет — const TSharedPtr<FPropertyAnimatorCorePresetObjectArchive> ContextArchive = OutValue->AsMutableObject();
120   Вызывает ContextArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorVectorContext, AmplitudeMin), AmplitudeMin.ToString())
121   Вызывает ContextArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorVectorContext, AmplitudeMax), AmplitudeMax.ToString())
123   Возвращает true
126 Возвращает false
```

<a id="sym-889672"></a>

## UPropertyAnimatorVectorContext::GetClampedAmplitude

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Properties/PropertyAnimatorVectorContext.cpp, строка 129 · function

```
FVector UPropertyAnimatorVectorContext::GetClampedAmplitude(FVector InAmplitude)
```

AST · строки 129–144

```
131 Если (AmplitudeClampMin.IsSet())
133   Объявляет — const FVector& MinAmplitude = AmplitudeClampMin.GetValue();
134   Записывает в InAmplitude значение InAmplitude.ComponentMax(MinAmplitude)
137 Если (AmplitudeClampMax.IsSet())
139   Объявляет — const FVector& MaxAmplitude = AmplitudeClampMax.GetValue();
140   Записывает в InAmplitude значение InAmplitude.ComponentMin(MaxAmplitude)
143 Возвращает InAmplitude
```

<a id="sym-889673"></a>

## UE::PropertyAnimator::Easing::Ease

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/PropertyAnimatorShared.cpp, строка 25 · function

```
float UE::PropertyAnimator::Easing::Ease(float InProgress,EPropertyAnimatorEasingFunction InFunction,EPropertyAnimatorEasingType InType)
```

AST · строки 25–28

```
27 Возвращает GEasingFunctions[InFunction](InProgress, InType)
```

<a id="sym-889674"></a>

## UE::PropertyAnimator::Easing::Linear

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/PropertyAnimatorShared.cpp, строка 30 · function

```
float UE::PropertyAnimator::Easing::Linear(float InProgress,EPropertyAnimatorEasingType InType)
```

AST · строки 30–33

```
32 Возвращает InProgress
```

<a id="sym-889675"></a>

## UE::PropertyAnimator::Easing::Sine

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/PropertyAnimatorShared.cpp, строка 35 · function

```
float UE::PropertyAnimator::Easing::Sine(float InProgress,EPropertyAnimatorEasingType InType)
```

AST · строки 35–49

```
37 Выбор ветви — switch (InType)
39   Ветка EPropertyAnimatorEasingType::In
40     Возвращает 1 - FMath::Cos((InProgress * PI) / 2)
42   Ветка EPropertyAnimatorEasingType::Out
43     Возвращает FMath::Sin((InProgress * PI) / 2)
45   Ветка EPropertyAnimatorEasingType::InOut
46     Возвращает -(FMath::Cos(InProgress * PI) - 1) / 2
48 Возвращает 0.f
```

<a id="sym-889676"></a>

## UE::PropertyAnimator::Easing::Quad

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/PropertyAnimatorShared.cpp, строка 51 · function

```
float UE::PropertyAnimator::Easing::Quad(float InProgress,EPropertyAnimatorEasingType InType)
```

AST · строки 51–65

```
53 Выбор ветви — switch (InType)
55   Ветка EPropertyAnimatorEasingType::In
56     Возвращает InProgress * InProgress
58   Ветка EPropertyAnimatorEasingType::Out
59     Возвращает 1 - (1 - InProgress) * (1 - InProgress)
61   Ветка EPropertyAnimatorEasingType::InOut
62     Возвращает InProgress < 0.5 ? 2 * InProgress * InProgress : 1 - FMath::Pow(-2 * InProgress + 2, 2) / 2
64 Возвращает 0.f
```

<a id="sym-889677"></a>

## UE::PropertyAnimator::Easing::Cubic

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/PropertyAnimatorShared.cpp, строка 67 · function

```
float UE::PropertyAnimator::Easing::Cubic(float InProgress,EPropertyAnimatorEasingType InType)
```

AST · строки 67–81

```
69 Выбор ветви — switch (InType)
71   Ветка EPropertyAnimatorEasingType::In
72     Возвращает InProgress * InProgress * InProgress
74   Ветка EPropertyAnimatorEasingType::Out
75     Возвращает 1 - FMath::Pow(1 - InProgress, 3)
77   Ветка EPropertyAnimatorEasingType::InOut
78     Возвращает InProgress < 0.5 ? 4 * InProgress * InProgress * InProgress : 1 - FMath::Pow(-2 * InProgress + 2, 3) / 2
80 Возвращает 0.f
```

<a id="sym-889678"></a>

## UE::PropertyAnimator::Easing::Quart

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/PropertyAnimatorShared.cpp, строка 83 · function

```
float UE::PropertyAnimator::Easing::Quart(float InProgress,EPropertyAnimatorEasingType InType)
```

AST · строки 83–97

```
85 Выбор ветви — switch (InType)
87   Ветка EPropertyAnimatorEasingType::In
88     Возвращает InProgress * InProgress * InProgress * InProgress
90   Ветка EPropertyAnimatorEasingType::Out
91     Возвращает 1 - FMath::Pow(1 - InProgress, 4)
93   Ветка EPropertyAnimatorEasingType::InOut
94     Возвращает InProgress < 0.5 ? 8 * InProgress * InProgress * InProgress * InProgress : 1 - FMath::Pow(-2 * InProgress + 2, 4) / 2
96 Возвращает 0.f
```

<a id="sym-889679"></a>

## UE::PropertyAnimator::Easing::Quint

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/PropertyAnimatorShared.cpp, строка 99 · function

```
float UE::PropertyAnimator::Easing::Quint(float InProgress,EPropertyAnimatorEasingType InType)
```

AST · строки 99–113

```
101 Выбор ветви — switch (InType)
103   Ветка EPropertyAnimatorEasingType::In
104     Возвращает InProgress * InProgress * InProgress * InProgress * InProgress
106   Ветка EPropertyAnimatorEasingType::Out
107     Возвращает 1 - FMath::Pow(1 - InProgress, 5)
109   Ветка EPropertyAnimatorEasingType::InOut
110     Возвращает InProgress < 0.5 ? 16 * InProgress * InProgress * InProgress * InProgress * InProgress : 1 - FMath::Pow(-2 * InProgress + 2, 5) / 2
112 Возвращает 0.f
```

<a id="sym-889680"></a>

## UE::PropertyAnimator::Easing::Expo

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/PropertyAnimatorShared.cpp, строка 115 · function

```
float UE::PropertyAnimator::Easing::Expo(float InProgress,EPropertyAnimatorEasingType InType)
```

AST · строки 115–144

```
117 Выбор ветви — switch (InType)
119   Ветка EPropertyAnimatorEasingType::In
120     Возвращает InProgress == 0 ? 0 : FMath::Pow(2, 10 * InProgress - 10)
122   Ветка EPropertyAnimatorEasingType::Out
123     Возвращает InProgress == 1 ? 1 : 1 - FMath::Pow(2, -10 * InProgress)
125   Ветка EPropertyAnimatorEasingType::InOut
126     Если (InProgress == 0)
128       Возвращает 0.f
130     Иначе
130       Если (InProgress == 1)
132         Возвращает 1.f
134       Иначе
134         Если (InProgress < 0.5)
136           Возвращает FMath::Pow(2, 20 * InProgress - 10) / 2
138         Иначе
140           Возвращает (2 - FMath::Pow(2, -20 * InProgress + 10)) / 2
143 Возвращает 0.f
```

<a id="sym-889681"></a>

## UE::PropertyAnimator::Easing::Circ

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/PropertyAnimatorShared.cpp, строка 146 · function

```
float UE::PropertyAnimator::Easing::Circ(float InProgress,EPropertyAnimatorEasingType InType)
```

AST · строки 146–162

```
148 Выбор ветви — switch (InType)
150   Ветка EPropertyAnimatorEasingType::In
151     Возвращает 1 - FMath::Sqrt(1 - FMath::Pow(InProgress, 2))
153   Ветка EPropertyAnimatorEasingType::Out
154     Возвращает FMath::Sqrt(1 - FMath::Pow(InProgress - 1, 2))
156   Ветка EPropertyAnimatorEasingType::InOut
157     Возвращает InProgress < 0.5 ? (1 - FMath::Sqrt(1 - FMath::Pow(2 * InProgress, 2))) / 2 : (FMath::Sqrt(1 - FMath::Pow(-2 * InProgress + 2, 2)) + 1) / 2
161 Возвращает 0.f
```

<a id="sym-889682"></a>

## UE::PropertyAnimator::Easing::Back

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/PropertyAnimatorShared.cpp, строка 164 · function

```
float UE::PropertyAnimator::Easing::Back(float InProgress,EPropertyAnimatorEasingType InType)
```

AST · строки 164–184

```
166 Объявляет — constexpr float C1 = 1.70158f;
167 Объявляет — constexpr float C2 = C1 * 1.525f;
168 Объявляет — constexpr float C3 = C1 + 1.0f;
170 Выбор ветви — switch (InType)
172   Ветка EPropertyAnimatorEasingType::In
173     Возвращает C3 * InProgress * InProgress * InProgress - C1 * InProgress * InProgress
175   Ветка EPropertyAnimatorEasingType::Out
176     Возвращает 1 + C3 * FMath::Pow(InProgress - 1, 3) + C1 * FMath::Pow(InProgress - 1, 2)
178   Ветка EPropertyAnimatorEasingType::InOut
179     Возвращает InProgress < 0.5 ? (FMath::Pow(2 * InProgress, 2) * ((C2 + 1) * 2 * InProgress - C2)) / 2 : (FMath::Pow(2 * InProgress - 2, 2) * ((C2 + 1) * (InProgress * 2 - 2) + C2) + 2) / 2
183 Возвращает 0.f
```

<a id="sym-889683"></a>

## UE::PropertyAnimator::Easing::Elastic

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/PropertyAnimatorShared.cpp, строка 186 · function

```
float UE::PropertyAnimator::Easing::Elastic(float InProgress,EPropertyAnimatorEasingType InType)
```

AST · строки 186–219

```
188 Объявляет — constexpr float C4 = (2 * PI) / 3.0f;
189 Объявляет — constexpr float C5 = (2 * PI) / 4.5f;
191 Если (InProgress == 0)
193   Возвращает 0.f
195 Иначе
195   Если (InProgress == 1)
197     Возвращает 1.f
200 Выбор ветви — switch (InType)
202   Ветка EPropertyAnimatorEasingType::In
203     Возвращает -FMath::Pow(2, 10 * InProgress - 10) * FMath::Sin((InProgress * 10 - 10.75) * C4)
205   Ветка EPropertyAnimatorEasingType::Out
206     Возвращает FMath::Pow(2, -10 * InProgress) * FMath::Sin((InProgress * 10 - 0.75) * C4) + 1
208   Ветка EPropertyAnimatorEasingType::InOut
209     Если (InProgress < 0.5)
211       Возвращает -(FMath::Pow(2, 20 * InProgress - 10) * FMath::Sin((20 * InProgress - 11.125) * C5)) / 2
213     Иначе
215       Возвращает (FMath::Pow(2, -20 * InProgress + 10) * FMath::Sin((20 * InProgress - 11.125) * C5)) / 2 + 1
218 Возвращает 0.f
```

<a id="sym-889684"></a>

## UE::PropertyAnimator::Easing::Bounce

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/PropertyAnimatorShared.cpp, строка 221 · function

```
float UE::PropertyAnimator::Easing::Bounce(float InProgress,EPropertyAnimatorEasingType InType)
```

AST · строки 221–258

```
223 Объявляет — constexpr float N1 = 7.5625f;
224 Объявляет — constexpr float D1 = 2.75f;
226 Выбор ветви — switch (InType)
228   Ветка EPropertyAnimatorEasingType::In
229     Возвращает 1 - Bounce(1 - InProgress, EPropertyAnimatorEasingType::Out)
231   Ветка EPropertyAnimatorEasingType::Out
232     Если (InProgress < 1 / D1)
234       Возвращает N1 * InProgress * InProgress
236     Иначе
236       Если (InProgress < 2 / D1)
238         Обновляет InProgress операцией -= с 1.5f / D1
239         Возвращает N1 * InProgress * InProgress + 0.75f
241       Иначе
241         Если (InProgress < 2.5f / D1)
243           Обновляет InProgress операцией -= с 2.25f / D1
244           Возвращает N1 * InProgress * InProgress + 0.9375f
246         Иначе
248           Обновляет InProgress операцией -= с 2.625f / D1
249           Возвращает N1 * InProgress * InProgress + 0.984375f
252   Ветка EPropertyAnimatorEasingType::InOut
253     Возвращает InProgress < 0.5 ? (1 - Bounce(1 - 2 * InProgress, EPropertyAnimatorEasingType::Out)) / 2 : (1 + Bounce(2 * InProgress - 1, EPropertyAnimatorEasingType::Out)) / 2
257 Возвращает 0.f
```

<a id="sym-889685"></a>

## UE::PropertyAnimator::Wave::Wave

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/PropertyAnimatorShared.cpp, строка 273 · function

```
double UE::PropertyAnimator::Wave::Wave(double InTime,double InAmplitude,double InFrequency,double InOffset,EPropertyAnimatorWaveFunction InFunction)
```

AST · строки 273–276

```
275 Возвращает GWaveFunctions[InFunction](InTime, InAmplitude, InFrequency, InOffset)
```

<a id="sym-889686"></a>

## UE::PropertyAnimator::Wave::Sine

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/PropertyAnimatorShared.cpp, строка 278 · function

```
double UE::PropertyAnimator::Wave::Sine(double InTime,double InAmplitude,double InFrequency,double InOffset)
```

AST · строки 278–281

```
280 Возвращает InAmplitude * FMath::Sin(2 * PI * InFrequency * InTime + InOffset)
```

<a id="sym-889687"></a>

## UE::PropertyAnimator::Wave::Cosine

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/PropertyAnimatorShared.cpp, строка 283 · function

```
double UE::PropertyAnimator::Wave::Cosine(double InTime,double InAmplitude,double InFrequency,double InOffset)
```

AST · строки 283–286

```
285 Возвращает InAmplitude * FMath::Cos(2 * PI * InFrequency * InTime + InOffset)
```

<a id="sym-889688"></a>

## UE::PropertyAnimator::Wave::Square

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/PropertyAnimatorShared.cpp, строка 288 · function

```
double UE::PropertyAnimator::Wave::Square(double InTime,double InAmplitude,double InFrequency,double InOffset)
```

AST · строки 288–291

```
290 Возвращает InAmplitude * FMath::Sign(FMath::Sin(2 * PI * InFrequency * InTime + InOffset))
```

<a id="sym-889689"></a>

## UE::PropertyAnimator::Wave::InvertedSquare

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/PropertyAnimatorShared.cpp, строка 293 · function

```
double UE::PropertyAnimator::Wave::InvertedSquare(double InTime,double InAmplitude,double InFrequency,double InOffset)
```

Возвращает результат Square с аргументами InTime, -InAmplitude, InFrequency, InOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–296

```
295 Возвращает Square(InTime, -InAmplitude, InFrequency, InOffset)
```

<a id="sym-889690"></a>

## UE::PropertyAnimator::Wave::Sawtooth

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/PropertyAnimatorShared.cpp, строка 298 · function

```
double UE::PropertyAnimator::Wave::Sawtooth(double InTime,double InAmplitude,double InFrequency,double InOffset)
```

AST · строки 298–301

```
300 Возвращает InAmplitude * (2 * FMath::Wrap(InTime + InOffset, 0.0, 1.0f / InFrequency) * InFrequency - 1)
```

<a id="sym-889691"></a>

## UE::PropertyAnimator::Wave::Triangle

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/PropertyAnimatorShared.cpp, строка 303 · function

```
double UE::PropertyAnimator::Wave::Triangle(double InTime,double InAmplitude,double InFrequency,double InOffset)
```

AST · строки 303–311

```
305 Объявляет — const double Period = 1.0 / InFrequency;
306 Объявляет — const double NormalizedTime = FMath::Wrap(InTime + InOffset, 0.0, Period) / Period;
308 Возвращает (NormalizedTime >= 0.5) ? 2 * FMath::GetMappedRangeValueClamped(FVector2D(0.5, 1), FVector2D(1, 0), NormalizedTime) - 1 : 2 * FMath::GetMappedRangeValueClamped(FVector2D(0, 0.5), FVector2D(0, 1), NormalizedTime) - 1
```

<a id="sym-889692"></a>

## UE::PropertyAnimator::Wave::Bounce

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/PropertyAnimatorShared.cpp, строка 313 · function

```
double UE::PropertyAnimator::Wave::Bounce(double InTime,double InAmplitude,double InFrequency,double InOffset)
```

AST · строки 313–321

```
315 Объявляет — const double Period = 1.0 / InFrequency;
316 Объявляет — const double NormalizedTime = FMath::Wrap(InTime + InOffset, 0.0, Period) / Period;
318 Возвращает (NormalizedTime < 0.5) ? (4.0 * InAmplitude * NormalizedTime - InAmplitude) : (-4.0 * InAmplitude * NormalizedTime + 3.0 * InAmplitude)
```

<a id="sym-889693"></a>

## UE::PropertyAnimator::Wave::Pulse

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/PropertyAnimatorShared.cpp, строка 323 · function

```
double UE::PropertyAnimator::Wave::Pulse(double InTime,double InAmplitude,double InFrequency,double InOffset)
```

AST · строки 323–331

```
325 Объявляет — const double Period = 1.0 / InFrequency;
326 Объявляет — constexpr double DutyCycle = 0.2;
327 Объявляет — const double Time = DutyCycle * Period;
328 Объявляет — const double NormalizedTime = FMath::Wrap(InTime + InOffset, 0.0, Period);
330 Возвращает (NormalizedTime < Time) ? InAmplitude : -InAmplitude
```

<a id="sym-889694"></a>

## UE::PropertyAnimator::Wave::Perlin

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/PropertyAnimatorShared.cpp, строка 333 · function

```
double UE::PropertyAnimator::Wave::Perlin(double InTime,double InAmplitude,double InFrequency,double InOffset)
```

AST · строки 333–336

```
335 Возвращает InAmplitude * static_cast<double>(FMath::PerlinNoise1D(InTime * InFrequency + InOffset))
```

<a id="sym-889695"></a>

## UPropertyAnimatorSettings::UPropertyAnimatorSettings

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Settings/PropertyAnimatorSettings.cpp, строка 10 · function

```
UPropertyAnimatorSettings::UPropertyAnimatorSettings()
```

AST · строки 10–28

```
12 Записывает в CategoryName значение TEXT("Motion Design")
13 Записывает в SectionName значение TEXT("Property Animator")
15 Объявляет — FPropertyAnimatorCounterFormat DefaultFormat;
16 Записывает в DefaultFormat.FormatName значение TEXT("Default")
17 Записывает в DefaultFormat.bTruncate значение false
18 Записывает в DefaultFormat.bUseSign значение false
19 Записывает в DefaultFormat.DecimalCharacter значение TEXT(".")
20 Записывает в DefaultFormat.PaddingCharacter значение TEXT("0")
21 Записывает в DefaultFormat.GroupingCharacter значение TEXT(",")
22 Записывает в DefaultFormat.RoundingMode значение EPropertyAnimatorCounterRoundingMode::None
23 Записывает в DefaultFormat.MaxDecimalCount значение 3
24 Записывает в DefaultFormat.MinIntegerCount значение 7
25 Записывает в DefaultFormat.GroupingSize значение 3
27 Вызывает CounterFormatPresets.Add(DefaultFormat)
```

<a id="sym-889696"></a>

## UPropertyAnimatorSettings::GetCounterFormatNames

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Settings/PropertyAnimatorSettings.cpp, строка 30 · function

```
TSet<FName> UPropertyAnimatorSettings::GetCounterFormatNames() const
```

AST · строки 30–38

```
32 Объявляет — TSet<FName> FormatNames;
33 Вызывает Algo::Transform(CounterFormatPresets, FormatNames, [](const FPropertyAnimatorCounterFormat& InFormat) { return InFormat.FormatName; })
37 Возвращает FormatNames
```

<a id="sym-889697"></a>

## UPropertyAnimatorSettings::GetCounterFormatNames::__anon184c26bd0102

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Settings/PropertyAnimatorSettings.cpp, строка 34 · function

```
UPropertyAnimatorSettings::GetCounterFormatNames::__anon184c26bd0102(const FPropertyAnimatorCounterFormat& InFormat)
```

Лямбда AST · строки 34–36

```
33 Захват лямбды — []
35 Возвращает InFormat.FormatName
```

<a id="sym-889698"></a>

## UPropertyAnimatorSettings::GetCounterFormat

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Settings/PropertyAnimatorSettings.cpp, строка 40 · function

```
const FPropertyAnimatorCounterFormat * UPropertyAnimatorSettings::GetCounterFormat(FName InName) const
```

AST · строки 40–48

```
42 Если (const FPropertyAnimatorCounterFormat* Format = CounterFormatPresets.Find(FPropertyAnimatorCounterFormat(InName)))
44   Возвращает Format
47 Возвращает nullptr
```

<a id="sym-889699"></a>

## UPropertyAnimatorSettings::AddCounterFormat

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Settings/PropertyAnimatorSettings.cpp, строка 51 · function

```
bool UPropertyAnimatorSettings::AddCounterFormat(const FPropertyAnimatorCounterFormat & InNewFormat,bool bInOverride,bool bInSaveConfig)
```

AST · строки 51–80

```
53 Если (InNewFormat.FormatName.IsNone())
55   Возвращает false
58 Если (bInOverride)
60   Вызывает CounterFormatPresets.Remove(InNewFormat)
63 Объявляет — bool bAlreadyInSet = false;
64 Объявляет — FPropertyAnimatorCounterFormat& NewFormat = CounterFormatPresets.FindOrAdd(InNewFormat, &bAlreadyInSet);
66 Вызывает NewFormat.EnsureCharactersLength()
68 Если (!bAlreadyInSet)
70   Если (bInSaveConfig)
72     Вызывает SaveConfig()
73     Вызывает TryUpdateDefaultConfigFile()
76   Возвращает true
79 Возвращает false
```

<a id="sym-889700"></a>

## UPropertyAnimatorSettings::OpenSettings

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Settings/PropertyAnimatorSettings.cpp, строка 82 · function

```
void UPropertyAnimatorSettings::OpenSettings() const
```

AST · строки 82–88

```
84 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>(TEXT("Settings")))
86   Вызывает SettingsModule->ShowViewer(GetContainerName(), GetCategoryName(), GetSectionName())
```

<a id="sym-889701"></a>

## UPropertyAnimatorSettings::PostEditChangeProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Settings/PropertyAnimatorSettings.cpp, строка 90 · function

```
void UPropertyAnimatorSettings::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 90–101

```
92 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
94 Объявляет — const FName MemberName = InPropertyChangedEvent.GetMemberPropertyName();
96 Если (MemberName == GET_MEMBER_NAME_CHECKED(UPropertyAnimatorSettings, CounterFormatPresets) && InPropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
99   Вызывает OnCounterFormatsChanged()
```

<a id="sym-889702"></a>

## UPropertyAnimatorSettings::OnCounterFormatsChanged

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Settings/PropertyAnimatorSettings.cpp, строка 104 · function

```
void UPropertyAnimatorSettings::OnCounterFormatsChanged()
```

AST · строки 104–110

```
106 Перебор — for (FPropertyAnimatorCounterFormat& Format : CounterFormatPresets)
108   Вызывает Format.EnsureCharactersLength()
```

<a id="sym-889703"></a>

## UPropertyAnimatorSettings::UPropertyAnimatorSettings

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Settings/PropertyAnimatorSettings.h, строка 16 · prototype

```
UPropertyAnimatorSettings::UPropertyAnimatorSettings()
```

[Разбор связанной реализации](symbols-0890.md#sym-889695)

<a id="sym-889704"></a>

## UPropertyAnimatorSettings::GetCounterFormatNames

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Settings/PropertyAnimatorSettings.h, строка 18 · prototype

```
TSet<FName> UPropertyAnimatorSettings::GetCounterFormatNames() const
```

[Разбор связанной реализации](symbols-0890.md#sym-889696)

<a id="sym-889705"></a>

## UPropertyAnimatorSettings::GetCounterFormat

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Settings/PropertyAnimatorSettings.h, строка 19 · prototype

```
const FPropertyAnimatorCounterFormat * UPropertyAnimatorSettings::GetCounterFormat(FName InName) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889698)

<a id="sym-889706"></a>

## UPropertyAnimatorSettings::AddCounterFormat

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Settings/PropertyAnimatorSettings.h, строка 22 · prototype

```
bool UPropertyAnimatorSettings::AddCounterFormat(const FPropertyAnimatorCounterFormat & InNewFormat,bool bInOverride=true,bool bInSaveConfig=true)
```

[Разбор связанной реализации](symbols-0890.md#sym-889699)

<a id="sym-889707"></a>

## UPropertyAnimatorSettings::OpenSettings

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Settings/PropertyAnimatorSettings.h, строка 23 · prototype

```
void UPropertyAnimatorSettings::OpenSettings() const
```

[Разбор связанной реализации](symbols-0890.md#sym-889700)

<a id="sym-889708"></a>

## UPropertyAnimatorSettings::PostEditChangeProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Settings/PropertyAnimatorSettings.h, строка 29 · prototype

```
void UPropertyAnimatorSettings::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0890.md#sym-889701)

<a id="sym-889709"></a>

## UPropertyAnimatorSettings::OnCounterFormatsChanged

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Private/Settings/PropertyAnimatorSettings.h, строка 33 · prototype

```
void UPropertyAnimatorSettings::OnCounterFormatsChanged()
```

[Разбор связанной реализации](symbols-0890.md#sym-889702)

<a id="sym-889710"></a>

## UPropertyAnimatorBounce::SetInvertEffect

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorBounce.h, строка 17 · prototype

```
void UPropertyAnimatorBounce::SetInvertEffect(bool bInvert)
```

[Разбор связанной реализации](symbols-0890.md#sym-889379)

<a id="sym-889711"></a>

## UPropertyAnimatorBounce::GetInvertEffect

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorBounce.h, строка 18 · function

```
bool UPropertyAnimatorBounce::GetInvertEffect() const
```

AST · строки 18–21

```
20 Возвращает bInvertEffect
```

<a id="sym-889712"></a>

## UPropertyAnimatorBounce::OnInvertEffect

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorBounce.h, строка 24 · function

```
void UPropertyAnimatorBounce::OnInvertEffect()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-889713"></a>

## UPropertyAnimatorBounce::OnAnimatorRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorBounce.h, строка 27 · prototype

```
void UPropertyAnimatorBounce::OnAnimatorRegistered(FPropertyAnimatorCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0890.md#sym-889380)

Комментарий исходника

```
~ Begin UPropertyAnimatorFloatBase
```

<a id="sym-889714"></a>

## UPropertyAnimatorBounce::EvaluateProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorBounce.h, строка 28 · prototype

```
bool UPropertyAnimatorBounce::EvaluateProperty(const FPropertyAnimatorCoreData & InPropertyData,UPropertyAnimatorCoreContext * InContext,FInstancedPropertyBag & InParameters,FInstancedPropertyBag & OutEvaluationResult) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889381)

<a id="sym-889715"></a>

## UPropertyAnimatorClock::RegisterFormat

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorClock.h, строка 29 · prototype

```
void UPropertyAnimatorClock::RegisterFormat(TCHAR InChar,TFunction<FString (const FDateTime &)> InFormatter)
```

[Разбор связанной реализации](symbols-0890.md#sym-889382)

<a id="sym-889716"></a>

## UPropertyAnimatorClock::UnregisterFormat

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorClock.h, строка 30 · prototype

```
void UPropertyAnimatorClock::UnregisterFormat(TCHAR InChar)
```

[Разбор связанной реализации](symbols-0890.md#sym-889383)

<a id="sym-889717"></a>

## UPropertyAnimatorClock::FormatDateTime

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorClock.h, строка 31 · prototype

```
FString UPropertyAnimatorClock::FormatDateTime(const FDateTime & InDateTime,const FString & InDisplayFormat,const FString & InMask)
```

[Разбор связанной реализации](symbols-0890.md#sym-889416)

<a id="sym-889718"></a>

## UPropertyAnimatorClock::UPropertyAnimatorClock

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorClock.h, строка 33 · prototype

```
UPropertyAnimatorClock::UPropertyAnimatorClock()
```

[Разбор связанной реализации](symbols-0890.md#sym-889384)

<a id="sym-889719"></a>

## UPropertyAnimatorClock::SetDisplayFormat

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorClock.h, строка 35 · prototype

```
void UPropertyAnimatorClock::SetDisplayFormat(const FString & InDisplayFormat)
```

[Разбор связанной реализации](symbols-0890.md#sym-889414)

<a id="sym-889720"></a>

## UPropertyAnimatorClock::GetDisplayFormat

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorClock.h, строка 36 · function

```
const FString & UPropertyAnimatorClock::GetDisplayFormat() const
```

Границы Ctags · строки 36–39

```
38 Возвращает DisplayFormat
```

<a id="sym-889721"></a>

## UPropertyAnimatorClock::SetDisplayMask

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorClock.h, строка 41 · prototype

```
void UPropertyAnimatorClock::SetDisplayMask(const FString & InPadding)
```

[Разбор связанной реализации](symbols-0890.md#sym-889415)

<a id="sym-889722"></a>

## UPropertyAnimatorClock::GetDisplayMask

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorClock.h, строка 42 · function

```
const FString & UPropertyAnimatorClock::GetDisplayMask() const
```

Границы Ctags · строки 42–45

```
44 Возвращает DisplayMask
```

<a id="sym-889723"></a>

## UPropertyAnimatorClock::OnAnimatorRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorClock.h, строка 49 · prototype

```
void UPropertyAnimatorClock::OnAnimatorRegistered(FPropertyAnimatorCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0890.md#sym-889417)

Комментарий исходника

```
~ Begin UPropertyAnimatorCoreBase
```

<a id="sym-889724"></a>

## UPropertyAnimatorClock::EvaluateProperties

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorClock.h, строка 50 · prototype

```
void UPropertyAnimatorClock::EvaluateProperties(FInstancedPropertyBag & InParameters)
```

[Разбор связанной реализации](symbols-0890.md#sym-889418)

<a id="sym-889725"></a>

## UPropertyAnimatorClock::ImportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorClock.h, строка 51 · prototype

```
bool UPropertyAnimatorClock::ImportPreset(const UPropertyAnimatorCorePresetBase * InPreset,const TSharedRef<FPropertyAnimatorCorePresetArchive> & InValue)
```

[Разбор связанной реализации](symbols-0890.md#sym-889420)

<a id="sym-889726"></a>

## UPropertyAnimatorClock::ExportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorClock.h, строка 52 · prototype

```
bool UPropertyAnimatorClock::ExportPreset(const UPropertyAnimatorCorePresetBase * InPreset,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889421)

<a id="sym-889727"></a>

## FPropertyAnimatorCounterFormat::FPropertyAnimatorCounterFormat

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCounter.h, строка 25 · prototype

```
FPropertyAnimatorCounterFormat::FPropertyAnimatorCounterFormat()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-889728"></a>

## FPropertyAnimatorCounterFormat::FPropertyAnimatorCounterFormat

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCounter.h, строка 27 · function

```
FPropertyAnimatorCounterFormat::FPropertyAnimatorCounterFormat(FName InFormatName)
```

AST · строки 27–29

```
28 Инициализирует — : FormatName(InFormatName)
29 Пустое тело функции.
```

<a id="sym-889729"></a>

## FPropertyAnimatorCounterFormat::EnsureCharactersLength

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCounter.h, строка 72 · prototype

```
void FPropertyAnimatorCounterFormat::EnsureCharactersLength()
```

[Разбор связанной реализации](symbols-0890.md#sym-889422)

Комментарий исходника

```
Clamp custom characters to one char only
```

<a id="sym-889730"></a>

## FPropertyAnimatorCounterFormat::FormatNumber

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCounter.h, строка 75 · prototype

```
FString FPropertyAnimatorCounterFormat::FormatNumber(double InNumber) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889423)

Комментарий исходника

```
Format a number using these options
```

<a id="sym-889731"></a>

## GetTypeHash

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCounter.h, строка 77 · function

```
uint32 GetTypeHash(const FPropertyAnimatorCounterFormat & InItem)
```

Возвращает результат GetTypeHash с аргументами InItem.FormatName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает GetTypeHash(InItem.FormatName)
```

<a id="sym-889732"></a>

## FPropertyAnimatorCounterFormat::operator ==

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCounter.h, строка 82 · function

```
bool FPropertyAnimatorCounterFormat::operator ==(const FPropertyAnimatorCounterFormat & InOther) const
```

Возвращает результат FormatName.IsEqual с аргументами InOther.FormatName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает FormatName.IsEqual(InOther.FormatName)
```

<a id="sym-889733"></a>

## FPropertyAnimatorCounterFormat::operator !=

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCounter.h, строка 87 · function

```
bool FPropertyAnimatorCounterFormat::operator !=(const FPropertyAnimatorCounterFormat & InOther) const
```

AST · строки 87–90

```
89 Возвращает !FormatName.IsEqual(InOther.FormatName)
```

<a id="sym-889734"></a>

## UPropertyAnimatorCounter::GetUseCustomFormatPropertyName

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCounter.h, строка 101 · prototype

```
FName UPropertyAnimatorCounter::GetUseCustomFormatPropertyName()
```

[Разбор связанной реализации](symbols-0890.md#sym-889432)

<a id="sym-889735"></a>

## UPropertyAnimatorCounter::UPropertyAnimatorCounter

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCounter.h, строка 104 · prototype

```
UPropertyAnimatorCounter::UPropertyAnimatorCounter()
```

[Разбор связанной реализации](symbols-0890.md#sym-889424)

<a id="sym-889736"></a>

## UPropertyAnimatorCounter::SetDisplayPattern

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCounter.h, строка 106 · prototype

```
void UPropertyAnimatorCounter::SetDisplayPattern(const FText & InPattern)
```

[Разбор связанной реализации](symbols-0890.md#sym-889425)

<a id="sym-889737"></a>

## UPropertyAnimatorCounter::GetDisplayPattern

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCounter.h, строка 107 · function

```
const FText & UPropertyAnimatorCounter::GetDisplayPattern() const
```

Границы Ctags · строки 107–110

```
109 Возвращает DisplayPattern
```

<a id="sym-889738"></a>

## UPropertyAnimatorCounter::SetUseCustomFormat

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCounter.h, строка 112 · prototype

```
void UPropertyAnimatorCounter::SetUseCustomFormat(bool bInUseCustom)
```

[Разбор связанной реализации](symbols-0890.md#sym-889426)

<a id="sym-889739"></a>

## UPropertyAnimatorCounter::GetUseCustomFormat

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCounter.h, строка 113 · function

```
bool UPropertyAnimatorCounter::GetUseCustomFormat() const
```

AST · строки 113–116

```
115 Возвращает bUseCustomFormat
```

<a id="sym-889740"></a>

## UPropertyAnimatorCounter::SetPresetFormatName

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCounter.h, строка 118 · prototype

```
void UPropertyAnimatorCounter::SetPresetFormatName(FName InPresetName)
```

[Разбор связанной реализации](symbols-0890.md#sym-889427)

<a id="sym-889741"></a>

## UPropertyAnimatorCounter::GetPresetFormatName

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCounter.h, строка 119 · function

```
FName UPropertyAnimatorCounter::GetPresetFormatName() const
```

AST · строки 119–122

```
121 Возвращает PresetFormatName
```

<a id="sym-889742"></a>

## UPropertyAnimatorCounter::SetCustomFormat

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCounter.h, строка 124 · prototype

```
void UPropertyAnimatorCounter::SetCustomFormat(const FPropertyAnimatorCounterFormat * InFormat)
```

[Разбор связанной реализации](symbols-0890.md#sym-889428)

<a id="sym-889743"></a>

## UPropertyAnimatorCounter::GetCustomFormat

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCounter.h, строка 125 · prototype

```
const FPropertyAnimatorCounterFormat * UPropertyAnimatorCounter::GetCustomFormat() const
```

[Разбор связанной реализации](symbols-0890.md#sym-889429)

<a id="sym-889744"></a>

## UPropertyAnimatorCounter::FormatNumber

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCounter.h, строка 128 · prototype

```
FString UPropertyAnimatorCounter::FormatNumber(double InNumber) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889430)

<a id="sym-889745"></a>

## UPropertyAnimatorCounter::GetFormat

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCounter.h, строка 129 · prototype

```
const FPropertyAnimatorCounterFormat * UPropertyAnimatorCounter::GetFormat() const
```

[Разбор связанной реализации](symbols-0890.md#sym-889431)

<a id="sym-889746"></a>

## UPropertyAnimatorCounter::PostEditChangeProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCounter.h, строка 133 · prototype

```
void UPropertyAnimatorCounter::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0890.md#sym-889433)

<a id="sym-889747"></a>

## UPropertyAnimatorCounter::OnAnimatorRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCounter.h, строка 138 · prototype

```
void UPropertyAnimatorCounter::OnAnimatorRegistered(FPropertyAnimatorCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0890.md#sym-889436)

Комментарий исходника

```
~ Begin UPropertyAnimatorCoreBase
```

<a id="sym-889748"></a>

## UPropertyAnimatorCounter::EvaluateProperties

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCounter.h, строка 139 · prototype

```
void UPropertyAnimatorCounter::EvaluateProperties(FInstancedPropertyBag & InParameters)
```

[Разбор связанной реализации](symbols-0890.md#sym-889437)

<a id="sym-889749"></a>

## UPropertyAnimatorCounter::ImportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCounter.h, строка 140 · prototype

```
bool UPropertyAnimatorCounter::ImportPreset(const UPropertyAnimatorCorePresetBase * InPreset,const TSharedRef<FPropertyAnimatorCorePresetArchive> & InValue)
```

[Разбор связанной реализации](symbols-0890.md#sym-889439)

<a id="sym-889750"></a>

## UPropertyAnimatorCounter::ExportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCounter.h, строка 141 · prototype

```
bool UPropertyAnimatorCounter::ExportPreset(const UPropertyAnimatorCorePresetBase * InPreset,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889440)

<a id="sym-889751"></a>

## UPropertyAnimatorCounter::GetAvailableFormatNames

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCounter.h, строка 145 · prototype

```
TArray<FName> UPropertyAnimatorCounter::GetAvailableFormatNames() const
```

[Разбор связанной реализации](symbols-0890.md#sym-889441)

<a id="sym-889752"></a>

## UPropertyAnimatorCounter::OpenPropertyAnimatorSettings

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCounter.h, строка 149 · prototype

```
void UPropertyAnimatorCounter::OpenPropertyAnimatorSettings()
```

[Разбор связанной реализации](symbols-0890.md#sym-889434)

<a id="sym-889753"></a>

## UPropertyAnimatorCounter::SaveCustomFormatAsPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCounter.h, строка 152 · prototype

```
void UPropertyAnimatorCounter::SaveCustomFormatAsPreset()
```

[Разбор связанной реализации](symbols-0890.md#sym-889435)

<a id="sym-889754"></a>

## UPropertyAnimatorCounter::OnUseCustomFormatChanged

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCounter.h, строка 155 · prototype

```
void UPropertyAnimatorCounter::OnUseCustomFormatChanged()
```

[Разбор связанной реализации](symbols-0890.md#sym-889443)

<a id="sym-889755"></a>

## UPropertyAnimatorCounter::OnCustomFormatChanged

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCounter.h, строка 156 · prototype

```
void UPropertyAnimatorCounter::OnCustomFormatChanged()
```

[Разбор связанной реализации](symbols-0890.md#sym-889442)

<a id="sym-889756"></a>

## UPropertyAnimatorCurve::UPropertyAnimatorCurve

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCurve.h, строка 32 · prototype

```
UPropertyAnimatorCurve::UPropertyAnimatorCurve()
```

[Разбор связанной реализации](symbols-0890.md#sym-889444)

<a id="sym-889757"></a>

## UPropertyAnimatorCurve::SetWaveCurve

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCurve.h, строка 34 · prototype

```
void UPropertyAnimatorCurve::SetWaveCurve(UPropertyAnimatorWaveCurve * InCurve)
```

[Разбор связанной реализации](symbols-0890.md#sym-889445)

<a id="sym-889758"></a>

## UPropertyAnimatorCurve::GetWaveCurve

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCurve.h, строка 36 · function

```
UPropertyAnimatorWaveCurve * UPropertyAnimatorCurve::GetWaveCurve() const
```

AST · строки 36–39

```
38 Возвращает WaveCurve
```

<a id="sym-889759"></a>

## UPropertyAnimatorCurve::SetEaseInEnabled

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCurve.h, строка 41 · prototype

```
void UPropertyAnimatorCurve::SetEaseInEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0890.md#sym-889446)

<a id="sym-889760"></a>

## UPropertyAnimatorCurve::GetEaseInEnabled

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCurve.h, строка 43 · function

```
bool UPropertyAnimatorCurve::GetEaseInEnabled() const
```

AST · строки 43–46

```
45 Возвращает bEaseInEnabled
```

<a id="sym-889761"></a>

## UPropertyAnimatorCurve::SetEaseIn

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCurve.h, строка 48 · prototype

```
void UPropertyAnimatorCurve::SetEaseIn(const FPropertyAnimatorCurveEasing & InEasing)
```

[Разбор связанной реализации](symbols-0890.md#sym-889447)

<a id="sym-889762"></a>

## UPropertyAnimatorCurve::GetEaseIn

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCurve.h, строка 50 · function

```
const FPropertyAnimatorCurveEasing & UPropertyAnimatorCurve::GetEaseIn() const
```

Границы Ctags · строки 50–53

```
52 Возвращает EaseIn
```

<a id="sym-889763"></a>

## UPropertyAnimatorCurve::SetEaseOutEnabled

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCurve.h, строка 55 · prototype

```
void UPropertyAnimatorCurve::SetEaseOutEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0890.md#sym-889448)

<a id="sym-889764"></a>

## UPropertyAnimatorCurve::GetEaseOutEnabled

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCurve.h, строка 57 · function

```
bool UPropertyAnimatorCurve::GetEaseOutEnabled() const
```

AST · строки 57–60

```
59 Возвращает bEaseOutEnabled
```

<a id="sym-889765"></a>

## UPropertyAnimatorCurve::SetEaseOut

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCurve.h, строка 62 · prototype

```
void UPropertyAnimatorCurve::SetEaseOut(const FPropertyAnimatorCurveEasing & InEasing)
```

[Разбор связанной реализации](symbols-0890.md#sym-889449)

<a id="sym-889766"></a>

## UPropertyAnimatorCurve::GetEaseOut

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCurve.h, строка 64 · function

```
const FPropertyAnimatorCurveEasing & UPropertyAnimatorCurve::GetEaseOut() const
```

Границы Ctags · строки 64–67

```
66 Возвращает EaseOut
```

<a id="sym-889767"></a>

## UPropertyAnimatorCurve::PostEditChangeProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCurve.h, строка 72 · prototype

```
void UPropertyAnimatorCurve::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0890.md#sym-889450)

<a id="sym-889768"></a>

## UPropertyAnimatorCurve::OnAnimatorRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCurve.h, строка 77 · prototype

```
void UPropertyAnimatorCurve::OnAnimatorRegistered(FPropertyAnimatorCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0890.md#sym-889451)

Комментарий исходника

```
~ Begin UPropertyAnimatorFloatBase
```

<a id="sym-889769"></a>

## UPropertyAnimatorCurve::EvaluateProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCurve.h, строка 78 · prototype

```
bool UPropertyAnimatorCurve::EvaluateProperty(const FPropertyAnimatorCoreData & InPropertyData,UPropertyAnimatorCoreContext * InContext,FInstancedPropertyBag & InParameters,FInstancedPropertyBag & OutEvaluationResult) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889452)

<a id="sym-889770"></a>

## UPropertyAnimatorCurve::ImportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCurve.h, строка 79 · prototype

```
bool UPropertyAnimatorCurve::ImportPreset(const UPropertyAnimatorCorePresetBase * InPreset,const TSharedRef<FPropertyAnimatorCorePresetArchive> & InValue)
```

[Разбор связанной реализации](symbols-0890.md#sym-889453)

<a id="sym-889771"></a>

## UPropertyAnimatorCurve::ExportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCurve.h, строка 80 · prototype

```
bool UPropertyAnimatorCurve::ExportPreset(const UPropertyAnimatorCorePresetBase * InPreset,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889454)

<a id="sym-889772"></a>

## UPropertyAnimatorCurve::OnEaseInChanged

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCurve.h, строка 83 · prototype

```
void UPropertyAnimatorCurve::OnEaseInChanged()
```

[Разбор связанной реализации](symbols-0890.md#sym-889455)

<a id="sym-889773"></a>

## UPropertyAnimatorCurve::OnEaseOutChanged

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCurve.h, строка 84 · prototype

```
void UPropertyAnimatorCurve::OnEaseOutChanged()
```

[Разбор связанной реализации](symbols-0890.md#sym-889456)

<a id="sym-889774"></a>

## UPropertyAnimatorCurve::OnCycleDurationChanged

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorCurve.h, строка 85 · prototype

```
void UPropertyAnimatorCurve::OnCycleDurationChanged()
```

[Разбор связанной реализации](symbols-0890.md#sym-889457)

<a id="sym-889775"></a>

## UPropertyAnimatorNumericBase::SetMagnitude

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorNumericBase.h, строка 32 · prototype

```
void UPropertyAnimatorNumericBase::SetMagnitude(float InMagnitude)
```

[Разбор связанной реализации](symbols-0890.md#sym-889459)

<a id="sym-889776"></a>

## UPropertyAnimatorNumericBase::GetMagnitude

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorNumericBase.h, строка 33 · function

```
float UPropertyAnimatorNumericBase::GetMagnitude() const
```

AST · строки 33–36

```
35 Возвращает Magnitude
```

<a id="sym-889777"></a>

## UPropertyAnimatorNumericBase::SetCycleMode

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorNumericBase.h, строка 38 · prototype

```
void UPropertyAnimatorNumericBase::SetCycleMode(EPropertyAnimatorCycleMode InMode)
```

[Разбор связанной реализации](symbols-0890.md#sym-889462)

<a id="sym-889778"></a>

## UPropertyAnimatorNumericBase::GetCycleMode

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorNumericBase.h, строка 39 · function

```
EPropertyAnimatorCycleMode UPropertyAnimatorNumericBase::GetCycleMode() const
```

AST · строки 39–42

```
41 Возвращает CycleMode
```

<a id="sym-889779"></a>

## UPropertyAnimatorNumericBase::SetCycleDuration

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorNumericBase.h, строка 44 · prototype

```
void UPropertyAnimatorNumericBase::SetCycleDuration(float InCycleDuration)
```

[Разбор связанной реализации](symbols-0890.md#sym-889460)

<a id="sym-889780"></a>

## UPropertyAnimatorNumericBase::GetCycleDuration

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorNumericBase.h, строка 45 · function

```
float UPropertyAnimatorNumericBase::GetCycleDuration() const
```

AST · строки 45–48

```
47 Возвращает CycleDuration
```

<a id="sym-889781"></a>

## UPropertyAnimatorNumericBase::SetCycleGapDuration

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorNumericBase.h, строка 50 · prototype

```
void UPropertyAnimatorNumericBase::SetCycleGapDuration(float InCycleGap)
```

[Разбор связанной реализации](symbols-0890.md#sym-889461)

<a id="sym-889782"></a>

## UPropertyAnimatorNumericBase::GetCycleGapDuration

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorNumericBase.h, строка 51 · function

```
float UPropertyAnimatorNumericBase::GetCycleGapDuration() const
```

AST · строки 51–54

```
53 Возвращает CycleGapDuration
```

<a id="sym-889783"></a>

## UPropertyAnimatorNumericBase::SetRandomTimeOffset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorNumericBase.h, строка 56 · prototype

```
void UPropertyAnimatorNumericBase::SetRandomTimeOffset(bool bInOffset)
```

[Разбор связанной реализации](symbols-0890.md#sym-889463)

<a id="sym-889784"></a>

## UPropertyAnimatorNumericBase::GetRandomTimeOffset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorNumericBase.h, строка 57 · function

```
bool UPropertyAnimatorNumericBase::GetRandomTimeOffset() const
```

AST · строки 57–60

```
59 Возвращает bRandomTimeOffset
```

<a id="sym-889785"></a>

## UPropertyAnimatorNumericBase::SetSeed

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorNumericBase.h, строка 62 · prototype

```
void UPropertyAnimatorNumericBase::SetSeed(int32 InSeed)
```

[Разбор связанной реализации](symbols-0890.md#sym-889464)

<a id="sym-889786"></a>

## UPropertyAnimatorNumericBase::GetSeed

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorNumericBase.h, строка 63 · function

```
int32 UPropertyAnimatorNumericBase::GetSeed() const
```

AST · строки 63–66

```
65 Возвращает Seed
```

<a id="sym-889787"></a>

## UPropertyAnimatorNumericBase::PostEditChangeProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorNumericBase.h, строка 71 · prototype

```
void UPropertyAnimatorNumericBase::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0890.md#sym-889458)

<a id="sym-889788"></a>

## UPropertyAnimatorNumericBase::OnMagnitudeChanged

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorNumericBase.h, строка 75 · function

```
void UPropertyAnimatorNumericBase::OnMagnitudeChanged()
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-889789"></a>

## UPropertyAnimatorNumericBase::OnCycleDurationChanged

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorNumericBase.h, строка 76 · function

```
void UPropertyAnimatorNumericBase::OnCycleDurationChanged()
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-889790"></a>

## UPropertyAnimatorNumericBase::OnCycleModeChanged

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorNumericBase.h, строка 77 · function

```
void UPropertyAnimatorNumericBase::OnCycleModeChanged()
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-889791"></a>

## UPropertyAnimatorNumericBase::OnSeedChanged

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorNumericBase.h, строка 78 · function

```
void UPropertyAnimatorNumericBase::OnSeedChanged()
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-889792"></a>

## UPropertyAnimatorNumericBase::GetPropertyContextClass

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorNumericBase.h, строка 81 · prototype

```
TSubclassOf<UPropertyAnimatorCoreContext> UPropertyAnimatorNumericBase::GetPropertyContextClass(const FPropertyAnimatorCoreData & InProperty)
```

[Разбор связанной реализации](symbols-0890.md#sym-889465)

Комментарий исходника

```
~ Begin UPropertyAnimatorCoreBase
```

<a id="sym-889793"></a>

## UPropertyAnimatorNumericBase::IsPropertySupported

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorNumericBase.h, строка 82 · prototype

```
EPropertyAnimatorPropertySupport UPropertyAnimatorNumericBase::IsPropertySupported(const FPropertyAnimatorCoreData & InPropertyData) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889466)

<a id="sym-889794"></a>

## UPropertyAnimatorNumericBase::EvaluateProperties

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorNumericBase.h, строка 83 · prototype

```
void UPropertyAnimatorNumericBase::EvaluateProperties(FInstancedPropertyBag & InParameters)
```

[Разбор связанной реализации](symbols-0890.md#sym-889467)

<a id="sym-889795"></a>

## UPropertyAnimatorNumericBase::OnPropertyLinked

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorNumericBase.h, строка 84 · prototype

```
void UPropertyAnimatorNumericBase::OnPropertyLinked(UPropertyAnimatorCoreContext * InLinkedProperty,EPropertyAnimatorPropertySupport InSupport)
```

[Разбор связанной реализации](symbols-0890.md#sym-889469)

<a id="sym-889796"></a>

## UPropertyAnimatorNumericBase::IsTimeSourceSupported

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorNumericBase.h, строка 85 · prototype

```
bool UPropertyAnimatorNumericBase::IsTimeSourceSupported(UPropertyAnimatorCoreTimeSourceBase * InTimeSource) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889470)

<a id="sym-889797"></a>

## UPropertyAnimatorNumericBase::OnAnimatorRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorNumericBase.h, строка 86 · prototype

```
void UPropertyAnimatorNumericBase::OnAnimatorRegistered(FPropertyAnimatorCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0890.md#sym-889471)

<a id="sym-889798"></a>

## UPropertyAnimatorNumericBase::ImportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorNumericBase.h, строка 87 · prototype

```
bool UPropertyAnimatorNumericBase::ImportPreset(const UPropertyAnimatorCorePresetBase * InPreset,const TSharedRef<FPropertyAnimatorCorePresetArchive> & InValue)
```

[Разбор связанной реализации](symbols-0890.md#sym-889472)

<a id="sym-889799"></a>

## UPropertyAnimatorNumericBase::ExportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorNumericBase.h, строка 88 · prototype

```
bool UPropertyAnimatorNumericBase::ExportPreset(const UPropertyAnimatorCorePresetBase * InPreset,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889473)

<a id="sym-889800"></a>

## UPropertyAnimatorNumericBase::EvaluateProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorNumericBase.h, строка 92 · function

```
bool UPropertyAnimatorNumericBase::EvaluateProperty(const FPropertyAnimatorCoreData & InPropertyData,UPropertyAnimatorCoreContext * InContext,FInstancedPropertyBag & InParameters,FInstancedPropertyBag & OutEvaluationResult) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 92–95

```
94 Возвращает false
```

<a id="sym-889801"></a>

## UPropertyAnimatorOscillate::SetOscillateFunction

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorOscillate.h, строка 28 · prototype

```
void UPropertyAnimatorOscillate::SetOscillateFunction(EPropertyAnimatorOscillateFunction InFunction)
```

[Разбор связанной реализации](symbols-0890.md#sym-889474)

<a id="sym-889802"></a>

## UPropertyAnimatorOscillate::GetOscillateFunction

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorOscillate.h, строка 29 · function

```
EPropertyAnimatorOscillateFunction UPropertyAnimatorOscillate::GetOscillateFunction() const
```

AST · строки 29–32

```
31 Возвращает OscillateFunction
```

<a id="sym-889803"></a>

## UPropertyAnimatorOscillate::OnAnimatorRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorOscillate.h, строка 36 · prototype

```
void UPropertyAnimatorOscillate::OnAnimatorRegistered(FPropertyAnimatorCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0890.md#sym-889475)

Комментарий исходника

```
~ Begin UPropertyAnimatorFloatBase
```

<a id="sym-889804"></a>

## UPropertyAnimatorOscillate::EvaluateProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorOscillate.h, строка 37 · prototype

```
bool UPropertyAnimatorOscillate::EvaluateProperty(const FPropertyAnimatorCoreData & InPropertyData,UPropertyAnimatorCoreContext * InContext,FInstancedPropertyBag & InParameters,FInstancedPropertyBag & OutEvaluationResult) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889476)

<a id="sym-889805"></a>

## UPropertyAnimatorPulse::SetEasingFunction

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorPulse.h, строка 20 · prototype

```
void UPropertyAnimatorPulse::SetEasingFunction(EPropertyAnimatorEasingFunction InEasingFunction)
```

[Разбор связанной реализации](symbols-0890.md#sym-889477)

<a id="sym-889806"></a>

## UPropertyAnimatorPulse::GetEasingFunction

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorPulse.h, строка 21 · function

```
EPropertyAnimatorEasingFunction UPropertyAnimatorPulse::GetEasingFunction() const
```

AST · строки 21–24

```
23 Возвращает EasingFunction
```

<a id="sym-889807"></a>

## UPropertyAnimatorPulse::SetEasingType

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorPulse.h, строка 26 · prototype

```
void UPropertyAnimatorPulse::SetEasingType(EPropertyAnimatorEasingType InEasingType)
```

[Разбор связанной реализации](symbols-0890.md#sym-889478)

<a id="sym-889808"></a>

## UPropertyAnimatorPulse::GetEasingType

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorPulse.h, строка 27 · function

```
EPropertyAnimatorEasingType UPropertyAnimatorPulse::GetEasingType() const
```

AST · строки 27–30

```
29 Возвращает EasingType
```

<a id="sym-889809"></a>

## UPropertyAnimatorPulse::OnAnimatorRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorPulse.h, строка 34 · prototype

```
void UPropertyAnimatorPulse::OnAnimatorRegistered(FPropertyAnimatorCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0890.md#sym-889479)

Комментарий исходника

```
~ Begin UPropertyAnimatorFloatBase
```

<a id="sym-889810"></a>

## UPropertyAnimatorPulse::EvaluateProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorPulse.h, строка 35 · prototype

```
bool UPropertyAnimatorPulse::EvaluateProperty(const FPropertyAnimatorCoreData & InPropertyData,UPropertyAnimatorCoreContext * InContext,FInstancedPropertyBag & InParameters,FInstancedPropertyBag & OutEvaluationResult) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889480)

<a id="sym-889811"></a>

## UPropertyAnimatorSoundWave::UPropertyAnimatorSoundWave

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorSoundWave.h, строка 20 · prototype

```
UPropertyAnimatorSoundWave::UPropertyAnimatorSoundWave()
```

[Разбор связанной реализации](symbols-0890.md#sym-889481)

<a id="sym-889812"></a>

## UPropertyAnimatorSoundWave::SetSampledSoundWave

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorSoundWave.h, строка 22 · prototype

```
void UPropertyAnimatorSoundWave::SetSampledSoundWave(USoundWave * InSoundWave)
```

[Разбор связанной реализации](symbols-0890.md#sym-889482)

<a id="sym-889813"></a>

## UPropertyAnimatorSoundWave::GetSampledSoundWave

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorSoundWave.h, строка 23 · function

```
USoundWave * UPropertyAnimatorSoundWave::GetSampledSoundWave() const
```

AST · строки 23–26

```
25 Возвращает SampledSoundWave
```

<a id="sym-889814"></a>

## UPropertyAnimatorSoundWave::SetLoop

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorSoundWave.h, строка 28 · prototype

```
void UPropertyAnimatorSoundWave::SetLoop(bool bInLoop)
```

[Разбор связанной реализации](symbols-0890.md#sym-889483)

<a id="sym-889815"></a>

## UPropertyAnimatorSoundWave::GetLoop

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorSoundWave.h, строка 29 · function

```
bool UPropertyAnimatorSoundWave::GetLoop() const
```

AST · строки 29–32

```
31 Возвращает bLoop
```

<a id="sym-889816"></a>

## UPropertyAnimatorSoundWave::PostEditChangeProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorSoundWave.h, строка 37 · prototype

```
void UPropertyAnimatorSoundWave::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0890.md#sym-889484)

<a id="sym-889817"></a>

## UPropertyAnimatorSoundWave::OnSampledSoundWaveChanged

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorSoundWave.h, строка 41 · prototype

```
void UPropertyAnimatorSoundWave::OnSampledSoundWaveChanged()
```

[Разбор связанной реализации](symbols-0890.md#sym-889485)

<a id="sym-889818"></a>

## UPropertyAnimatorSoundWave::OnAnimatorRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorSoundWave.h, строка 44 · prototype

```
void UPropertyAnimatorSoundWave::OnAnimatorRegistered(FPropertyAnimatorCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0890.md#sym-889486)

Комментарий исходника

```
~ Begin UPropertyAnimatorFloatBase
```

<a id="sym-889819"></a>

## UPropertyAnimatorSoundWave::EvaluateProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorSoundWave.h, строка 45 · prototype

```
bool UPropertyAnimatorSoundWave::EvaluateProperty(const FPropertyAnimatorCoreData & InPropertyData,UPropertyAnimatorCoreContext * InContext,FInstancedPropertyBag & InParameters,FInstancedPropertyBag & OutEvaluationResult) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889487)

<a id="sym-889820"></a>

## UPropertyAnimatorSoundWave::ImportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorSoundWave.h, строка 46 · prototype

```
bool UPropertyAnimatorSoundWave::ImportPreset(const UPropertyAnimatorCorePresetBase * InPreset,const TSharedRef<FPropertyAnimatorCorePresetArchive> & InValue)
```

[Разбор связанной реализации](symbols-0890.md#sym-889488)

<a id="sym-889821"></a>

## UPropertyAnimatorSoundWave::ExportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorSoundWave.h, строка 47 · prototype

```
bool UPropertyAnimatorSoundWave::ExportPreset(const UPropertyAnimatorCorePresetBase * InPreset,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889489)

<a id="sym-889822"></a>

## UPropertyAnimatorTextBase::IsPropertySupported

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorTextBase.h, строка 18 · prototype

```
EPropertyAnimatorPropertySupport UPropertyAnimatorTextBase::IsPropertySupported(const FPropertyAnimatorCoreData & InPropertyData) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889490)

Комментарий исходника

```
~ Begin UPropertyAnimatorCoreBase
```

<a id="sym-889823"></a>

## UPropertyAnimatorTextBase::OnPropertyLinked

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorTextBase.h, строка 19 · prototype

```
void UPropertyAnimatorTextBase::OnPropertyLinked(UPropertyAnimatorCoreContext * InLinkedProperty,EPropertyAnimatorPropertySupport InSupport)
```

[Разбор связанной реализации](symbols-0890.md#sym-889491)

<a id="sym-889824"></a>

## UPropertyAnimatorTextBase::OnAnimatorRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorTextBase.h, строка 20 · prototype

```
void UPropertyAnimatorTextBase::OnAnimatorRegistered(FPropertyAnimatorCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0890.md#sym-889492)

<a id="sym-889825"></a>

## UPropertyAnimatorTime::OnAnimatorRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorTime.h, строка 18 · prototype

```
void UPropertyAnimatorTime::OnAnimatorRegistered(FPropertyAnimatorCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0890.md#sym-889493)

Комментарий исходника

```
~ Begin UPropertyAnimatorFloatBase
```

<a id="sym-889826"></a>

## UPropertyAnimatorTime::EvaluateProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorTime.h, строка 19 · prototype

```
bool UPropertyAnimatorTime::EvaluateProperty(const FPropertyAnimatorCoreData & InPropertyData,UPropertyAnimatorCoreContext * InContext,FInstancedPropertyBag & InParameters,FInstancedPropertyBag & OutEvaluationResult) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889494)

<a id="sym-889827"></a>

## UPropertyAnimatorWiggle::UPropertyAnimatorWiggle

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorWiggle.h, строка 17 · prototype

```
UPropertyAnimatorWiggle::UPropertyAnimatorWiggle()
```

[Разбор связанной реализации](symbols-0890.md#sym-889495)

<a id="sym-889828"></a>

## UPropertyAnimatorWiggle::SetFrequency

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorWiggle.h, строка 19 · prototype

```
void UPropertyAnimatorWiggle::SetFrequency(float InFrequency)
```

[Разбор связанной реализации](symbols-0890.md#sym-889496)

<a id="sym-889829"></a>

## UPropertyAnimatorWiggle::GetFrequency

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorWiggle.h, строка 20 · function

```
float UPropertyAnimatorWiggle::GetFrequency() const
```

AST · строки 20–23

```
22 Возвращает Frequency
```

<a id="sym-889830"></a>

## UPropertyAnimatorWiggle::OnAnimatorRegistered

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorWiggle.h, строка 27 · prototype

```
void UPropertyAnimatorWiggle::OnAnimatorRegistered(FPropertyAnimatorCoreMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0890.md#sym-889497)

Комментарий исходника

```
~ Begin UPropertyAnimatorFloatBase
```

<a id="sym-889831"></a>

## UPropertyAnimatorWiggle::EvaluateProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorWiggle.h, строка 28 · prototype

```
bool UPropertyAnimatorWiggle::EvaluateProperty(const FPropertyAnimatorCoreData & InPropertyData,UPropertyAnimatorCoreContext * InContext,FInstancedPropertyBag & InParameters,FInstancedPropertyBag & OutEvaluationResult) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889498)

<a id="sym-889832"></a>

## UPropertyAnimatorWiggle::ImportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorWiggle.h, строка 29 · prototype

```
bool UPropertyAnimatorWiggle::ImportPreset(const UPropertyAnimatorCorePresetBase * InPreset,const TSharedRef<FPropertyAnimatorCorePresetArchive> & InValue)
```

[Разбор связанной реализации](symbols-0890.md#sym-889499)

<a id="sym-889833"></a>

## UPropertyAnimatorWiggle::ExportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Animators/PropertyAnimatorWiggle.h, строка 30 · prototype

```
bool UPropertyAnimatorWiggle::ExportPreset(const UPropertyAnimatorCorePresetBase * InPreset,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889500)

<a id="sym-889834"></a>

## FPropertyAnimatorEasingDoubleChannel::FPropertyAnimatorEasingDoubleChannel

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/MovieScene/Easing/PropertyAnimatorEasingDoubleChannel.h, строка 20 · prototype

```
FPropertyAnimatorEasingDoubleChannel::FPropertyAnimatorEasingDoubleChannel()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-889835"></a>

## FPropertyAnimatorEasingDoubleChannel::Evaluate

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/MovieScene/Easing/PropertyAnimatorEasingDoubleChannel.h, строка 22 · prototype

```
double FPropertyAnimatorEasingDoubleChannel::Evaluate(double InBaseSeconds,double InSeconds) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889501)

<a id="sym-889836"></a>

## FPropertyAnimatorEasingDoubleChannel::Evaluate

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/MovieScene/Easing/PropertyAnimatorEasingDoubleChannel.h, строка 24 · prototype

```
bool FPropertyAnimatorEasingDoubleChannel::Evaluate(const UMovieSceneSection * InSection,FFrameTime InTime,double & OutValue) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889502)

<a id="sym-889837"></a>

## FPropertyAnimatorEasingDoubleChannel::Evaluate

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/MovieScene/Easing/PropertyAnimatorEasingDoubleChannel.h, строка 26 · prototype

```
double FPropertyAnimatorEasingDoubleChannel::Evaluate(const FPropertyAnimatorEasingParameters & InParameters,double InBaseSeconds,double InSeconds)
```

[Разбор связанной реализации](symbols-0890.md#sym-889503)

<a id="sym-889838"></a>

## EvaluateChannel

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/MovieScene/Easing/PropertyAnimatorEasingDoubleChannel.h, строка 41 · function

```
bool EvaluateChannel(const UMovieSceneSection * InSection,const FPropertyAnimatorEasingDoubleChannel * InChannel,FFrameTime InTime,double & OutValue)
```

Возвращает результат InChannel->Evaluate с аргументами InSection, InTime, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает InChannel->Evaluate(InSection, InTime, OutValue)
```

<a id="sym-889839"></a>

## FPropertyAnimatorMovieSceneUtils::GetBaseTime

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/MovieScene/PropertyAnimatorMovieSceneUtils.h, строка 12 · prototype

```
FFrameTime FPropertyAnimatorMovieSceneUtils::GetBaseTime(const UMovieSceneSection & InSection,const UMovieScene & InMovieScene)
```

[Разбор связанной реализации](symbols-0890.md#sym-889529)

<a id="sym-889840"></a>

## FPropertyAnimatorMovieSceneUtils::GetBaseSeconds

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/MovieScene/PropertyAnimatorMovieSceneUtils.h, строка 14 · prototype

```
double FPropertyAnimatorMovieSceneUtils::GetBaseSeconds(const UMovieSceneSection & InSection)
```

[Разбор связанной реализации](symbols-0890.md#sym-889530)

<a id="sym-889841"></a>

## FPropertyAnimatorWaveDoubleChannel::FPropertyAnimatorWaveDoubleChannel

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/MovieScene/Wave/PropertyAnimatorWaveDoubleChannel.h, строка 20 · prototype

```
FPropertyAnimatorWaveDoubleChannel::FPropertyAnimatorWaveDoubleChannel()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-889842"></a>

## FPropertyAnimatorWaveDoubleChannel::Evaluate

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/MovieScene/Wave/PropertyAnimatorWaveDoubleChannel.h, строка 22 · prototype

```
double FPropertyAnimatorWaveDoubleChannel::Evaluate(double InBaseSeconds,double InSeconds) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889531)

<a id="sym-889843"></a>

## FPropertyAnimatorWaveDoubleChannel::Evaluate

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/MovieScene/Wave/PropertyAnimatorWaveDoubleChannel.h, строка 24 · prototype

```
bool FPropertyAnimatorWaveDoubleChannel::Evaluate(const UMovieSceneSection * InSection,FFrameTime InTime,double & OutValue) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889532)

<a id="sym-889844"></a>

## FPropertyAnimatorWaveDoubleChannel::Evaluate

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/MovieScene/Wave/PropertyAnimatorWaveDoubleChannel.h, строка 26 · prototype

```
double FPropertyAnimatorWaveDoubleChannel::Evaluate(const FPropertyAnimatorWaveParameters & InParameters,double InSeconds)
```

[Разбор связанной реализации](symbols-0890.md#sym-889533)

<a id="sym-889845"></a>

## EvaluateChannel

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/MovieScene/Wave/PropertyAnimatorWaveDoubleChannel.h, строка 41 · function

```
bool EvaluateChannel(const UMovieSceneSection * InSection,const FPropertyAnimatorWaveDoubleChannel * InChannel,FFrameTime InTime,double & OutValue)
```

Возвращает результат InChannel->Evaluate с аргументами InSection, InTime, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает InChannel->Evaluate(InSection, InTime, OutValue)
```

<a id="sym-889846"></a>

## UPropertyAnimatorFloatContext::SetAmplitudeMin

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Properties/PropertyAnimatorFloatContext.h, строка 15 · prototype

```
void UPropertyAnimatorFloatContext::SetAmplitudeMin(double InAmplitude)
```

[Разбор связанной реализации](symbols-0890.md#sym-889613)

<a id="sym-889847"></a>

## UPropertyAnimatorFloatContext::GetAmplitudeMin

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Properties/PropertyAnimatorFloatContext.h, строка 16 · function

```
double UPropertyAnimatorFloatContext::GetAmplitudeMin() const
```

AST · строки 16–19

```
18 Возвращает AmplitudeMin
```

<a id="sym-889848"></a>

## UPropertyAnimatorFloatContext::SetAmplitudeMax

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Properties/PropertyAnimatorFloatContext.h, строка 21 · prototype

```
void UPropertyAnimatorFloatContext::SetAmplitudeMax(double InAmplitude)
```

[Разбор связанной реализации](symbols-0890.md#sym-889614)

<a id="sym-889849"></a>

## UPropertyAnimatorFloatContext::GetAmplitudeMax

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Properties/PropertyAnimatorFloatContext.h, строка 22 · function

```
double UPropertyAnimatorFloatContext::GetAmplitudeMax() const
```

AST · строки 22–25

```
24 Возвращает AmplitudeMax
```

<a id="sym-889850"></a>

## UPropertyAnimatorFloatContext::PostEditChangeProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Properties/PropertyAnimatorFloatContext.h, строка 30 · prototype

```
void UPropertyAnimatorFloatContext::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0890.md#sym-889615)

<a id="sym-889851"></a>

## UPropertyAnimatorFloatContext::EvaluateProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Properties/PropertyAnimatorFloatContext.h, строка 35 · prototype

```
bool UPropertyAnimatorFloatContext::EvaluateProperty(const FPropertyAnimatorCoreData & InProperty,const FInstancedPropertyBag & InAnimatorResult,FInstancedPropertyBag & OutEvaluatedValues)
```

[Разбор связанной реализации](symbols-0890.md#sym-889616)

Комментарий исходника

```
~ Begin UPropertyAnimatorCoreContext
```

<a id="sym-889852"></a>

## UPropertyAnimatorFloatContext::OnAnimatedPropertyLinked

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Properties/PropertyAnimatorFloatContext.h, строка 36 · prototype

```
void UPropertyAnimatorFloatContext::OnAnimatedPropertyLinked()
```

[Разбор связанной реализации](symbols-0890.md#sym-889617)

<a id="sym-889853"></a>

## UPropertyAnimatorFloatContext::ImportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Properties/PropertyAnimatorFloatContext.h, строка 37 · prototype

```
bool UPropertyAnimatorFloatContext::ImportPreset(const UPropertyAnimatorCorePresetBase * InPreset,const TSharedRef<FPropertyAnimatorCorePresetArchive> & InValue)
```

[Разбор связанной реализации](symbols-0890.md#sym-889618)

<a id="sym-889854"></a>

## UPropertyAnimatorFloatContext::ExportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Properties/PropertyAnimatorFloatContext.h, строка 38 · prototype

```
bool UPropertyAnimatorFloatContext::ExportPreset(const UPropertyAnimatorCorePresetBase * InPreset,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889619)

<a id="sym-889855"></a>

## UPropertyAnimatorFloatContext::GetClampedAmplitude

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Properties/PropertyAnimatorFloatContext.h, строка 41 · prototype

```
double UPropertyAnimatorFloatContext::GetClampedAmplitude(double InAmplitude)
```

[Разбор связанной реализации](symbols-0890.md#sym-889620)

<a id="sym-889856"></a>

## UPropertyAnimatorRotatorContext::SetAmplitudeMin

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Properties/PropertyAnimatorRotatorContext.h, строка 15 · prototype

```
void UPropertyAnimatorRotatorContext::SetAmplitudeMin(const FRotator & InAmplitude)
```

[Разбор связанной реализации](symbols-0890.md#sym-889621)

<a id="sym-889857"></a>

## UPropertyAnimatorRotatorContext::GetAmplitudeMin

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Properties/PropertyAnimatorRotatorContext.h, строка 16 · function

```
const FRotator & UPropertyAnimatorRotatorContext::GetAmplitudeMin() const
```

Границы Ctags · строки 16–19

```
18 Возвращает AmplitudeMin
```

<a id="sym-889858"></a>

## UPropertyAnimatorRotatorContext::SetAmplitudeMax

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Properties/PropertyAnimatorRotatorContext.h, строка 21 · prototype

```
void UPropertyAnimatorRotatorContext::SetAmplitudeMax(const FRotator & InAmplitude)
```

[Разбор связанной реализации](symbols-0890.md#sym-889622)

<a id="sym-889859"></a>

## UPropertyAnimatorRotatorContext::GetAmplitudeMax

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Properties/PropertyAnimatorRotatorContext.h, строка 22 · function

```
const FRotator & UPropertyAnimatorRotatorContext::GetAmplitudeMax() const
```

Границы Ctags · строки 22–25

```
24 Возвращает AmplitudeMax
```

<a id="sym-889860"></a>

## UPropertyAnimatorRotatorContext::PostEditChangeProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Properties/PropertyAnimatorRotatorContext.h, строка 30 · prototype

```
void UPropertyAnimatorRotatorContext::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0890.md#sym-889623)

<a id="sym-889861"></a>

## UPropertyAnimatorRotatorContext::EvaluateProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Properties/PropertyAnimatorRotatorContext.h, строка 35 · prototype

```
bool UPropertyAnimatorRotatorContext::EvaluateProperty(const FPropertyAnimatorCoreData & InProperty,const FInstancedPropertyBag & InAnimatorResult,FInstancedPropertyBag & OutEvaluatedValues)
```

[Разбор связанной реализации](symbols-0890.md#sym-889624)

Комментарий исходника

```
~ Begin UPropertyAnimatorCoreContext
```

<a id="sym-889862"></a>

## UPropertyAnimatorRotatorContext::OnAnimatedPropertyLinked

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Properties/PropertyAnimatorRotatorContext.h, строка 36 · prototype

```
void UPropertyAnimatorRotatorContext::OnAnimatedPropertyLinked()
```

[Разбор связанной реализации](symbols-0890.md#sym-889625)

<a id="sym-889863"></a>

## UPropertyAnimatorRotatorContext::ImportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Properties/PropertyAnimatorRotatorContext.h, строка 37 · prototype

```
bool UPropertyAnimatorRotatorContext::ImportPreset(const UPropertyAnimatorCorePresetBase * InPreset,const TSharedRef<FPropertyAnimatorCorePresetArchive> & InValue)
```

[Разбор связанной реализации](symbols-0890.md#sym-889626)

<a id="sym-889864"></a>

## UPropertyAnimatorRotatorContext::ExportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Properties/PropertyAnimatorRotatorContext.h, строка 38 · prototype

```
bool UPropertyAnimatorRotatorContext::ExportPreset(const UPropertyAnimatorCorePresetBase * InPreset,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889627)

<a id="sym-889865"></a>

## UPropertyAnimatorRotatorContext::GetClampedAmplitude

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Properties/PropertyAnimatorRotatorContext.h, строка 41 · prototype

```
FRotator UPropertyAnimatorRotatorContext::GetClampedAmplitude(FRotator InAmplitude)
```

[Разбор связанной реализации](symbols-0890.md#sym-889628)

<a id="sym-889866"></a>

## UPropertyAnimatorVectorContext::SetAmplitudeMin

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Properties/PropertyAnimatorVectorContext.h, строка 15 · prototype

```
void UPropertyAnimatorVectorContext::SetAmplitudeMin(const FVector & InAmplitude)
```

[Разбор связанной реализации](symbols-0890.md#sym-889665)

<a id="sym-889867"></a>

## UPropertyAnimatorVectorContext::GetAmplitudeMin

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Properties/PropertyAnimatorVectorContext.h, строка 16 · function

```
const FVector & UPropertyAnimatorVectorContext::GetAmplitudeMin() const
```

Границы Ctags · строки 16–19

```
18 Возвращает AmplitudeMin
```

<a id="sym-889868"></a>

## UPropertyAnimatorVectorContext::SetAmplitudeMax

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Properties/PropertyAnimatorVectorContext.h, строка 21 · prototype

```
void UPropertyAnimatorVectorContext::SetAmplitudeMax(const FVector & InAmplitude)
```

[Разбор связанной реализации](symbols-0890.md#sym-889666)

<a id="sym-889869"></a>

## UPropertyAnimatorVectorContext::GetAmplitudeMax

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Properties/PropertyAnimatorVectorContext.h, строка 22 · function

```
const FVector & UPropertyAnimatorVectorContext::GetAmplitudeMax() const
```

Границы Ctags · строки 22–25

```
24 Возвращает AmplitudeMax
```

<a id="sym-889870"></a>

## UPropertyAnimatorVectorContext::PostEditChangeProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Properties/PropertyAnimatorVectorContext.h, строка 30 · prototype

```
void UPropertyAnimatorVectorContext::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0890.md#sym-889667)

<a id="sym-889871"></a>

## UPropertyAnimatorVectorContext::EvaluateProperty

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Properties/PropertyAnimatorVectorContext.h, строка 35 · prototype

```
bool UPropertyAnimatorVectorContext::EvaluateProperty(const FPropertyAnimatorCoreData & InProperty,const FInstancedPropertyBag & InAnimatorResult,FInstancedPropertyBag & OutEvaluatedValues)
```

[Разбор связанной реализации](symbols-0890.md#sym-889668)

Комментарий исходника

```
~ Begin UPropertyAnimatorCoreContext
```

<a id="sym-889872"></a>

## UPropertyAnimatorVectorContext::OnAnimatedPropertyLinked

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Properties/PropertyAnimatorVectorContext.h, строка 36 · prototype

```
void UPropertyAnimatorVectorContext::OnAnimatedPropertyLinked()
```

[Разбор связанной реализации](symbols-0890.md#sym-889669)

<a id="sym-889873"></a>

## UPropertyAnimatorVectorContext::ImportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Properties/PropertyAnimatorVectorContext.h, строка 37 · prototype

```
bool UPropertyAnimatorVectorContext::ImportPreset(const UPropertyAnimatorCorePresetBase * InPreset,const TSharedRef<FPropertyAnimatorCorePresetArchive> & InValue)
```

[Разбор связанной реализации](symbols-0890.md#sym-889670)

<a id="sym-889874"></a>

## UPropertyAnimatorVectorContext::ExportPreset

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Properties/PropertyAnimatorVectorContext.h, строка 38 · prototype

```
bool UPropertyAnimatorVectorContext::ExportPreset(const UPropertyAnimatorCorePresetBase * InPreset,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889671)

<a id="sym-889875"></a>

## UPropertyAnimatorVectorContext::GetClampedAmplitude

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/Properties/PropertyAnimatorVectorContext.h, строка 41 · prototype

```
FVector UPropertyAnimatorVectorContext::GetClampedAmplitude(FVector InAmplitude)
```

[Разбор связанной реализации](symbols-0890.md#sym-889672)

<a id="sym-889876"></a>

## UE::PropertyAnimator::Easing::Ease

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/PropertyAnimatorShared.h, строка 52 · prototype

```
float UE::PropertyAnimator::Easing::Ease(float InProgress,EPropertyAnimatorEasingFunction InFunction,EPropertyAnimatorEasingType InType)
```

[Разбор связанной реализации](symbols-0890.md#sym-889673)

<a id="sym-889877"></a>

## UE::PropertyAnimator::Easing::Linear

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/PropertyAnimatorShared.h, строка 54 · prototype

```
float UE::PropertyAnimator::Easing::Linear(float InProgress,EPropertyAnimatorEasingType InType)
```

[Разбор связанной реализации](symbols-0890.md#sym-889674)

<a id="sym-889878"></a>

## UE::PropertyAnimator::Easing::Sine

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/PropertyAnimatorShared.h, строка 55 · prototype

```
float UE::PropertyAnimator::Easing::Sine(float InProgress,EPropertyAnimatorEasingType InType)
```

[Разбор связанной реализации](symbols-0890.md#sym-889675)

<a id="sym-889879"></a>

## UE::PropertyAnimator::Easing::Quad

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/PropertyAnimatorShared.h, строка 56 · prototype

```
float UE::PropertyAnimator::Easing::Quad(float InProgress,EPropertyAnimatorEasingType InType)
```

[Разбор связанной реализации](symbols-0890.md#sym-889676)

<a id="sym-889880"></a>

## UE::PropertyAnimator::Easing::Cubic

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/PropertyAnimatorShared.h, строка 57 · prototype

```
float UE::PropertyAnimator::Easing::Cubic(float InProgress,EPropertyAnimatorEasingType InType)
```

[Разбор связанной реализации](symbols-0890.md#sym-889677)

<a id="sym-889881"></a>

## UE::PropertyAnimator::Easing::Quart

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/PropertyAnimatorShared.h, строка 58 · prototype

```
float UE::PropertyAnimator::Easing::Quart(float InProgress,EPropertyAnimatorEasingType InType)
```

[Разбор связанной реализации](symbols-0890.md#sym-889678)

<a id="sym-889882"></a>

## UE::PropertyAnimator::Easing::Quint

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/PropertyAnimatorShared.h, строка 59 · prototype

```
float UE::PropertyAnimator::Easing::Quint(float InProgress,EPropertyAnimatorEasingType InType)
```

[Разбор связанной реализации](symbols-0890.md#sym-889679)

<a id="sym-889883"></a>

## UE::PropertyAnimator::Easing::Expo

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/PropertyAnimatorShared.h, строка 60 · prototype

```
float UE::PropertyAnimator::Easing::Expo(float InProgress,EPropertyAnimatorEasingType InType)
```

[Разбор связанной реализации](symbols-0890.md#sym-889680)

<a id="sym-889884"></a>

## UE::PropertyAnimator::Easing::Circ

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/PropertyAnimatorShared.h, строка 61 · prototype

```
float UE::PropertyAnimator::Easing::Circ(float InProgress,EPropertyAnimatorEasingType InType)
```

[Разбор связанной реализации](symbols-0890.md#sym-889681)

<a id="sym-889885"></a>

## UE::PropertyAnimator::Easing::Back

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/PropertyAnimatorShared.h, строка 62 · prototype

```
float UE::PropertyAnimator::Easing::Back(float InProgress,EPropertyAnimatorEasingType InType)
```

[Разбор связанной реализации](symbols-0890.md#sym-889682)

<a id="sym-889886"></a>

## UE::PropertyAnimator::Easing::Elastic

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/PropertyAnimatorShared.h, строка 63 · prototype

```
float UE::PropertyAnimator::Easing::Elastic(float InProgress,EPropertyAnimatorEasingType InType)
```

[Разбор связанной реализации](symbols-0890.md#sym-889683)

<a id="sym-889887"></a>

## UE::PropertyAnimator::Easing::Bounce

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/PropertyAnimatorShared.h, строка 64 · prototype

```
float UE::PropertyAnimator::Easing::Bounce(float InProgress,EPropertyAnimatorEasingType InType)
```

[Разбор связанной реализации](symbols-0890.md#sym-889684)

<a id="sym-889888"></a>

## UE::PropertyAnimator::Wave::Wave

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/PropertyAnimatorShared.h, строка 70 · prototype

```
double UE::PropertyAnimator::Wave::Wave(double InTime,double InAmplitude,double InFrequency,double InOffset,EPropertyAnimatorWaveFunction InFunction)
```

[Разбор связанной реализации](symbols-0890.md#sym-889685)

<a id="sym-889889"></a>

## UE::PropertyAnimator::Wave::Sine

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/PropertyAnimatorShared.h, строка 72 · prototype

```
double UE::PropertyAnimator::Wave::Sine(double InTime,double InAmplitude,double InFrequency,double InOffset)
```

[Разбор связанной реализации](symbols-0890.md#sym-889686)

<a id="sym-889890"></a>

## UE::PropertyAnimator::Wave::Cosine

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/PropertyAnimatorShared.h, строка 73 · prototype

```
double UE::PropertyAnimator::Wave::Cosine(double InTime,double InAmplitude,double InFrequency,double InOffset)
```

[Разбор связанной реализации](symbols-0890.md#sym-889687)

<a id="sym-889891"></a>

## UE::PropertyAnimator::Wave::Square

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/PropertyAnimatorShared.h, строка 74 · prototype

```
double UE::PropertyAnimator::Wave::Square(double InTime,double InAmplitude,double InFrequency,double InOffset)
```

[Разбор связанной реализации](symbols-0890.md#sym-889688)

<a id="sym-889892"></a>

## UE::PropertyAnimator::Wave::InvertedSquare

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/PropertyAnimatorShared.h, строка 75 · prototype

```
double UE::PropertyAnimator::Wave::InvertedSquare(double InTime,double InAmplitude,double InFrequency,double InOffset)
```

[Разбор связанной реализации](symbols-0890.md#sym-889689)

<a id="sym-889893"></a>

## UE::PropertyAnimator::Wave::Sawtooth

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/PropertyAnimatorShared.h, строка 76 · prototype

```
double UE::PropertyAnimator::Wave::Sawtooth(double InTime,double InAmplitude,double InFrequency,double InOffset)
```

[Разбор связанной реализации](symbols-0890.md#sym-889690)

<a id="sym-889894"></a>

## UE::PropertyAnimator::Wave::Triangle

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/PropertyAnimatorShared.h, строка 77 · prototype

```
double UE::PropertyAnimator::Wave::Triangle(double InTime,double InAmplitude,double InFrequency,double InOffset)
```

[Разбор связанной реализации](symbols-0890.md#sym-889691)

<a id="sym-889895"></a>

## UE::PropertyAnimator::Wave::Bounce

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/PropertyAnimatorShared.h, строка 78 · prototype

```
double UE::PropertyAnimator::Wave::Bounce(double InTime,double InAmplitude,double InFrequency,double InOffset)
```

[Разбор связанной реализации](symbols-0890.md#sym-889692)

<a id="sym-889896"></a>

## UE::PropertyAnimator::Wave::Pulse

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/PropertyAnimatorShared.h, строка 79 · prototype

```
double UE::PropertyAnimator::Wave::Pulse(double InTime,double InAmplitude,double InFrequency,double InOffset)
```

[Разбор связанной реализации](symbols-0890.md#sym-889693)

<a id="sym-889897"></a>

## UE::PropertyAnimator::Wave::Perlin

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimator/Public/PropertyAnimatorShared.h, строка 80 · prototype

```
double UE::PropertyAnimator::Wave::Perlin(double InTime,double InAmplitude,double InFrequency,double InOffset)
```

[Разбор связанной реализации](symbols-0890.md#sym-889694)

<a id="sym-889898"></a>

## FPropertyAnimatorEditorCounterDetailCustomization::CustomizeDetails

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Customizations/PropertyAnimatorEditorCounterDetailCustomization.cpp, строка 8 · function

```
void FPropertyAnimatorEditorCounterDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 8–22

```
10 Записывает в UseCustomFormatHandle значение InDetailBuilder.GetProperty( UPropertyAnimatorCounter::GetUseCustomFormatPropertyName(), UPropertyAnimatorCounter::StaticClass() )
15 Если (!UseCustomFormatHandle->IsValidHandle())
17   Завершает вызов без значения
21 Вызывает UseCustomFormatHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FPropertyAnimatorEditorCounterDetailCustomization::OnConditionPropertyChanged))
```

<a id="sym-889899"></a>

## FPropertyAnimatorEditorCounterDetailCustomization::OnConditionPropertyChanged

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Customizations/PropertyAnimatorEditorCounterDetailCustomization.cpp, строка 24 · function

```
void FPropertyAnimatorEditorCounterDetailCustomization::OnConditionPropertyChanged() const
```

AST · строки 24–33

```
26 Если (UseCustomFormatHandle.IsValid() && UseCustomFormatHandle->IsValidHandle())
28   Если (const TSharedPtr<IPropertyHandle> ParentPropertyHandle = UseCustomFormatHandle->GetParentHandle())
30     Вызывает ParentPropertyHandle->RequestRebuildChildren()
```

<a id="sym-889900"></a>

## FPropertyAnimatorEditorCounterDetailCustomization::MakeInstance

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Customizations/PropertyAnimatorEditorCounterDetailCustomization.h, строка 14 · function

```
TSharedRef<IDetailCustomization> FPropertyAnimatorEditorCounterDetailCustomization::MakeInstance()
```

AST · строки 14–17

```
16 Возвращает MakeShared<FPropertyAnimatorEditorCounterDetailCustomization>()
```

<a id="sym-889901"></a>

## FPropertyAnimatorEditorCounterDetailCustomization::CustomizeDetails

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Customizations/PropertyAnimatorEditorCounterDetailCustomization.h, строка 20 · prototype

```
void FPropertyAnimatorEditorCounterDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0890.md#sym-889898)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-889902"></a>

## FPropertyAnimatorEditorCounterDetailCustomization::OnConditionPropertyChanged

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Customizations/PropertyAnimatorEditorCounterDetailCustomization.h, строка 24 · prototype

```
void FPropertyAnimatorEditorCounterDetailCustomization::OnConditionPropertyChanged() const
```

[Разбор связанной реализации](symbols-0890.md#sym-889899)

<a id="sym-889903"></a>

## FPropertyAnimatorEditorModule::StartupModule

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/PropertyAnimatorEditorModule.cpp, строка 13 · function

```
void FPropertyAnimatorEditorModule::StartupModule()
```

AST · строки 13–25

```
15 Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
16 Вызывает RegisterCurveChannelInterface<FPropertyAnimatorWaveDoubleChannel>(SequencerModule)
17 Вызывает RegisterCurveChannelInterface<FPropertyAnimatorEasingDoubleChannel>(SequencerModule)
20 Вызывает FPropertyAnimatorEditorStyle::Get()
22 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
23 Вызывает PropertyModule.RegisterCustomClassLayout(UPropertyAnimatorCounter::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FPropertyAnimatorEditorCounterDetailCustomization::MakeInstance))
```

<a id="sym-889904"></a>

## FPropertyAnimatorEditorModule::ShutdownModule

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/PropertyAnimatorEditorModule.cpp, строка 27 · function

```
void FPropertyAnimatorEditorModule::ShutdownModule()
```

AST · строки 27–34

```
29 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor") && UObjectInitialized())
31   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
32   Вызывает PropertyModule.UnregisterCustomClassLayout(UPropertyAnimatorCounter::StaticClass()->GetFName())
```

<a id="sym-889905"></a>

## FPropertyAnimatorEditorModule::StartupModule

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/PropertyAnimatorEditorModule.h, строка 16 · prototype

```
void FPropertyAnimatorEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0890.md#sym-889903)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-889906"></a>

## FPropertyAnimatorEditorModule::ShutdownModule

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/PropertyAnimatorEditorModule.h, строка 17 · prototype

```
void FPropertyAnimatorEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0890.md#sym-889904)

<a id="sym-889907"></a>

## FPropertyAnimatorEditorModule::RegisterCurveChannelInterface

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/PropertyAnimatorEditorModule.h, строка 21 · function

```
void FPropertyAnimatorEditorModule::RegisterCurveChannelInterface(ISequencerModule & InSequencerModule)
```

AST · строки 21–26

```
23 Операция — using FMenuExtensionType = TPropertyAnimatorEditorCurveSectionMenuExtension<InCurveChannelType>;
24 Операция — using FChannelInterfaceType = TPropertyAnimatorEditorCurveChannelInterface<InCurveChannelType, FMenuExtensionType>;
25 Вызывает InSequencerModule.RegisterChannelInterface<InCurveChannelType>(MakeUnique<FChannelInterfaceType>())
```

<a id="sym-889908"></a>

## TPropertyAnimatorEditorCurveChannelInterface::AddOrUpdateKey_Raw

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveChannelInterface.h, строка 25 · function

```
FKeyHandle TPropertyAnimatorEditorCurveChannelInterface::AddOrUpdateKey_Raw(FMovieSceneChannel *,UMovieSceneSection *,const void *,FFrameNumber,ISequencer &,const FGuid &,FTrackInstancePropertyBindings *) const
```

Возвращает результат FKeyHandle::Invalid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает FKeyHandle::Invalid()
```

<a id="sym-889909"></a>

## TPropertyAnimatorEditorCurveChannelInterface::DeleteKeys_Raw

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveChannelInterface.h, строка 26 · function

```
void TPropertyAnimatorEditorCurveChannelInterface::DeleteKeys_Raw(FMovieSceneChannel *,TConstArrayView<FKeyHandle>,FFrameNumber) const
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-889910"></a>

## TPropertyAnimatorEditorCurveChannelInterface::CopyKeys_Raw

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveChannelInterface.h, строка 27 · function

```
void TPropertyAnimatorEditorCurveChannelInterface::CopyKeys_Raw(FMovieSceneChannel *,const UMovieSceneSection *,FName,FMovieSceneClipboardBuilder &,TConstArrayView<FKeyHandle>) const
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-889911"></a>

## TPropertyAnimatorEditorCurveChannelInterface::PasteKeys_Raw

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveChannelInterface.h, строка 28 · function

```
void TPropertyAnimatorEditorCurveChannelInterface::PasteKeys_Raw(FMovieSceneChannel *,UMovieSceneSection *,const FMovieSceneClipboardKeyTrack &,const FMovieSceneClipboardEnvironment &,const FSequencerPasteEnvironment &,TArray<FKeyHandle> &) const
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-889912"></a>

## TPropertyAnimatorEditorCurveChannelInterface::GetKeyStruct_Raw

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveChannelInterface.h, строка 29 · function

```
TSharedPtr<FStructOnScope> TPropertyAnimatorEditorCurveChannelInterface::GetKeyStruct_Raw(FMovieSceneChannelHandle,FKeyHandle) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 29–29

```
29 Возвращает nullptr
```

<a id="sym-889913"></a>

## TPropertyAnimatorEditorCurveChannelInterface::CanCreateKeyEditor_Raw

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveChannelInterface.h, строка 30 · function

```
bool TPropertyAnimatorEditorCurveChannelInterface::CanCreateKeyEditor_Raw(const FMovieSceneChannel *) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-889914"></a>

## TPropertyAnimatorEditorCurveChannelInterface::ExtendKeyMenu_Raw

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveChannelInterface.h, строка 31 · function

```
void TPropertyAnimatorEditorCurveChannelInterface::ExtendKeyMenu_Raw(FMenuBuilder &,TSharedPtr<FExtender>,TConstArrayView<FExtendKeyMenuParams>,TWeakPtr<ISequencer>) const
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-889915"></a>

## TPropertyAnimatorEditorCurveChannelInterface::DrawKeys_Raw

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveChannelInterface.h, строка 32 · function

```
void TPropertyAnimatorEditorCurveChannelInterface::DrawKeys_Raw(FMovieSceneChannel *,TConstArrayView<FKeyHandle>,const UMovieSceneSection *,TArrayView<FKeyDrawParams>) const
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-889916"></a>

## TPropertyAnimatorEditorCurveChannelInterface::ShouldShowCurve_Raw

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveChannelInterface.h, строка 33 · function

```
bool TPropertyAnimatorEditorCurveChannelInterface::ShouldShowCurve_Raw(const FMovieSceneChannel *,UMovieSceneSection *) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-889917"></a>

## TPropertyAnimatorEditorCurveChannelInterface::SupportsCurveEditorModels_Raw

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveChannelInterface.h, строка 34 · function

```
bool TPropertyAnimatorEditorCurveChannelInterface::SupportsCurveEditorModels_Raw(const FMovieSceneChannelHandle &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-889918"></a>

## TPropertyAnimatorEditorCurveChannelInterface::CreateCurveEditorModel_Raw

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveChannelInterface.h, строка 35 · function

```
TUniquePtr<FCurveModel> TPropertyAnimatorEditorCurveChannelInterface::CreateCurveEditorModel_Raw(const FMovieSceneChannelHandle &,const UE::Sequencer::FCreateCurveEditorModelParams & Params) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 35–35

```
35 Возвращает nullptr
```

<a id="sym-889919"></a>

## TPropertyAnimatorEditorCurveChannelInterface::CreateChannelModel_Raw

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveChannelInterface.h, строка 36 · function

```
TSharedPtr<UE::Sequencer::FChannelModel> TPropertyAnimatorEditorCurveChannelInterface::CreateChannelModel_Raw(const FMovieSceneChannelHandle &,const UE::Sequencer::FSectionModel & InSection,FName) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 36–36

```
36 Возвращает nullptr
```

<a id="sym-889920"></a>

## TPropertyAnimatorEditorCurveChannelInterface::CreateChannelView_Raw

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveChannelInterface.h, строка 37 · function

```
TSharedPtr<UE::Sequencer::STrackAreaLaneView> TPropertyAnimatorEditorCurveChannelInterface::CreateChannelView_Raw(const FMovieSceneChannelHandle &,TWeakPtr<UE::Sequencer::FChannelModel>,const UE::Sequencer::FCreateTrackLaneViewParams &) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 37–37

```
37 Возвращает nullptr
```

<a id="sym-889921"></a>

## TPropertyAnimatorEditorCurveChannelInterface::ExtendSectionMenu_Raw

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveChannelInterface.h, строка 38 · prototype

```
void TPropertyAnimatorEditorCurveChannelInterface::ExtendSectionMenu_Raw(FMenuBuilder & MenuBuilder,TSharedPtr<FExtender> InMenuExtender,TConstArrayView<FMovieSceneChannelHandle> InChannels,const TArray<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections,TWeakPtr<ISequencer> InWeakSequencer) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889925)

<a id="sym-889922"></a>

## TPropertyAnimatorEditorCurveChannelInterface::ExtendSidebarMenu_Raw

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveChannelInterface.h, строка 39 · prototype

```
TSharedPtr<ISidebarChannelExtension> TPropertyAnimatorEditorCurveChannelInterface::ExtendSidebarMenu_Raw(FMenuBuilder & MenuBuilder,TSharedPtr<FExtender> InMenuExtender,TConstArrayView<FMovieSceneChannelHandle> InChannels,const TArray<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections,TWeakPtr<ISequencer> InWeakSequencer) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889927)

<a id="sym-889923"></a>

## TPropertyAnimatorEditorCurveChannelInterface::DrawExtra_Raw

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveChannelInterface.h, строка 40 · prototype

```
int32 TPropertyAnimatorEditorCurveChannelInterface::DrawExtra_Raw(FMovieSceneChannel * InChannel,const UMovieSceneSection * InOwner,const FSequencerChannelPaintArgs & InPaintArgs,int32 InLayerId) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889928)

<a id="sym-889924"></a>

## TPropertyAnimatorEditorCurveChannelInterface::CreateKeyEditor_Raw

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveChannelInterface.h, строка 41 · prototype

```
TSharedRef<SWidget> TPropertyAnimatorEditorCurveChannelInterface::CreateKeyEditor_Raw(const FMovieSceneChannelHandle & InChannel,const UE::Sequencer::FCreateKeyEditorParams & Params) const
```

[Разбор связанной реализации](symbols-0890.md#sym-889929)

<a id="sym-889925"></a>

## TPropertyAnimatorEditorCurveChannelInterface::ExtendSectionMenu_Raw

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveChannelInterface.h, строка 46 · function

```
void TPropertyAnimatorEditorCurveChannelInterface::ExtendSectionMenu_Raw(FMenuBuilder & MenuBuilder,TSharedPtr<FExtender> InMenuExtender,TConstArrayView<FMovieSceneChannelHandle> InChannels,const TArray<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections,TWeakPtr<ISequencer> InWeakSequencer) const
```

AST · строки 46–59

```
52 Объявляет — TSharedRef<FPropertyAnimatorEditorCurveSectionMenuExtension> Extension = MakeShared<FMenuExtensionType>(InChannels, InWeakSections);
54 Вызывает InMenuExtender->AddMenuExtension(TEXT("SequencerChannels"), EExtensionHook::First, nullptr , FMenuExtensionDelegate::CreateLambda([Extension](FMenuBuilder& InInnerMenuBuilder) { Extension->ExtendMenu(InInnerMenuBuilder, true); }))
```

<a id="sym-889926"></a>

## TPropertyAnimatorEditorCurveChannelInterface::ExtendSectionMenu_Raw::__anon92ce27e80102

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveChannelInterface.h, строка 56 · function

```
TPropertyAnimatorEditorCurveChannelInterface::ExtendSectionMenu_Raw::__anon92ce27e80102(FMenuBuilder& InInnerMenuBuilder)
```

Лямбда AST · строки 56–58

```
55 Захват лямбды — [Extension]
57 Вызывает Extension->ExtendMenu(InInnerMenuBuilder, true)
```

<a id="sym-889927"></a>

## TPropertyAnimatorEditorCurveChannelInterface::ExtendSidebarMenu_Raw

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveChannelInterface.h, строка 62 · function

```
TSharedPtr<ISidebarChannelExtension> TPropertyAnimatorEditorCurveChannelInterface::ExtendSidebarMenu_Raw(FMenuBuilder & MenuBuilder,TSharedPtr<FExtender> InMenuExtender,TConstArrayView<FMovieSceneChannelHandle> InChannels,const TArray<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections,TWeakPtr<ISequencer> InWeakSequencer) const
```

AST · строки 62–71

```
68 Объявляет — const TSharedRef<FMenuExtensionType> Extension = MakeShared<FMenuExtensionType>(InChannels, InWeakSections);
69 Вызывает Extension->ExtendMenu(MenuBuilder, false)
70 Возвращает Extension
```

<a id="sym-889928"></a>

## TPropertyAnimatorEditorCurveChannelInterface::DrawExtra_Raw

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveChannelInterface.h, строка 74 · function

```
int32 TPropertyAnimatorEditorCurveChannelInterface::DrawExtra_Raw(FMovieSceneChannel * InChannel,const UMovieSceneSection * InOwner,const FSequencerChannelPaintArgs & InPaintArgs,int32 InLayerId) const
```

AST · строки 74–114

```
79 Если (!InOwner)
81   Возвращает InLayerId
84 Объявляет — using namespace UE::Sequencer;
86 Объявляет — FLinearColor FillColor(1, 1, 1, 0.334f);
88 Объявляет — TArray<FVector2D> CurvePoints;
89 Вызывает CurvePoints.Reserve(InPaintArgs.Geometry.Size.X / 2.0)
91 Объявляет — const FChannelType* Channel = static_cast<const FChannelType*>(InChannel);
93 Объявляет — const double Amplitude = Channel->Parameters.Amplitude;
94 Объявляет — const double YScale = (Amplitude != 0) ? (InPaintArgs.Geometry.Size.Y / Amplitude / 2.0) : 1;
95 Объявляет — const double YOffset = (InPaintArgs.Geometry.Size.Y * 0.5) + (Channel->Parameters.OffsetY * YScale);
96 Объявляет — const double BaseSeconds = FPropertyAnimatorMovieSceneUtils::GetBaseSeconds(*InOwner);
98 Цикл — for (float X = 0.f; X < InPaintArgs.Geometry.Size.X; X += 2.f)
100   Объявляет — double Seconds = InPaintArgs.TimeToPixel.PixelToSeconds(X);
101   Объявляет — double Y = Channel->Evaluate(BaseSeconds, Seconds);
102   Вызывает CurvePoints.Add(FVector2D(X, YOffset - (Y * YScale)))
105 Вызывает FSlateDrawElement::MakeLines(InPaintArgs.DrawElements , InLayerId , InPaintArgs.Geometry.ToPaintGeometry() , CurvePoints , ESlateDrawEffect::PreMultipliedAlpha , FillColor , /*bAntialias*/true)
113 Возвращает InLayerId + 1
```

<a id="sym-889929"></a>

## TPropertyAnimatorEditorCurveChannelInterface::CreateKeyEditor_Raw

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveChannelInterface.h, строка 117 · function

```
TSharedRef<SWidget> TPropertyAnimatorEditorCurveChannelInterface::CreateKeyEditor_Raw(const FMovieSceneChannelHandle & InChannel,const UE::Sequencer::FCreateKeyEditorParams & Params) const
```

AST · строки 117–132

```
120 Объявляет — const TMovieSceneExternalValue<FCurveValueType>* ExternalValue = InChannel.Cast<FChannelType>().GetExtendedEditorData();
121 Если (!ExternalValue)
123   Возвращает SNullWidget::NullWidget
126 Возвращает SNew(SKeyEditorWidget, FKeyEditor(Params.ObjectBindingID , InChannel.Cast<FChannelType>() , Params.OwningSection , Params.Sequencer , Params.PropertyBindings , ExternalValue->OnGetExternalValue))
```

<a id="sym-889930"></a>

## FPropertyAnimatorEditorCurveSectionMenuExtension::FChannelNotifyHook::NotifyPreChange

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveSectionMenuExtension.cpp, строка 19 · function

```
void FPropertyAnimatorEditorCurveSectionMenuExtension::FChannelNotifyHook::NotifyPreChange(FProperty * InPropertyAboutToChange)
```

Границы Ctags · строки 19–30

```
21 Если (UObject* ObjectToModify = ObjectToModifyWeak.Get())
23   Записывает в TransactionIndex значение GEditor->BeginTransaction(FText::Format(LOCTEXT("EditProperty", "Edit {0}"), InPropertyAboutToChange->GetDisplayNameText()))
24   Вызывает ObjectToModify->Modify()
26 Иначе
28   Записывает в TransactionIndex значение INDEX_NONE
```

<a id="sym-889931"></a>

## FPropertyAnimatorEditorCurveSectionMenuExtension::FChannelNotifyHook::NotifyPostChange

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveSectionMenuExtension.cpp, строка 32 · function

```
void FPropertyAnimatorEditorCurveSectionMenuExtension::FChannelNotifyHook::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

Границы Ctags · строки 32–39

```
35 Если (TransactionIndex != INDEX_NONE)
37   Вызывает GEditor->EndTransaction()
```

<a id="sym-889932"></a>

## FPropertyAnimatorEditorCurveSectionMenuExtension::FPropertyAnimatorEditorCurveSectionMenuExtension

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveSectionMenuExtension.cpp, строка 41 · function

```
FPropertyAnimatorEditorCurveSectionMenuExtension::FPropertyAnimatorEditorCurveSectionMenuExtension(TConstArrayView<FMovieSceneChannelHandle> InChannelHandles,const TConstArrayView<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections)
```

AST · строки 41–46

```
42 Инициализирует — : ChannelHandles(InChannelHandles) , WeakSections(InWeakSections)
45 Вызывает Initialize()
```

<a id="sym-889933"></a>

## FPropertyAnimatorEditorCurveSectionMenuExtension::ExtendMenu

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveSectionMenuExtension.cpp, строка 48 · function

```
TSharedPtr<ISidebarChannelExtension> FPropertyAnimatorEditorCurveSectionMenuExtension::ExtendMenu(FMenuBuilder & InMenuBuilder,const bool bInSubMenu)
```

AST · строки 48–85

```
50 Объявляет — TSharedRef<FPropertyAnimatorEditorCurveSectionMenuExtension> This = SharedThis(this);
52 Объявляет — FText MenuTitle = LOCTEXT("ChannelsMenuLabel", "Curve Channels");
53 Объявляет — FText MenuTooltip = LOCTEXT("ChannelsMenuTooltip", "Edit parameters for curve channels");
55 Если (ChannelHandles.Num() > 1)
57   Если (bInSubMenu)
59     Вызывает InMenuBuilder.AddSubMenu(MenuTitle, MenuTooltip, FNewMenuDelegate::CreateLambda([This](FMenuBuilder& InInnerMenuBuilder) { This->BuildChannelsMenu(InInnerMenuBuilder); }))
64   Иначе
66     Вызывает This->BuildChannelsMenu(InMenuBuilder)
69 Иначе
69   Если (ChannelHandles.Num() == 1)
71     Если (bInSubMenu)
73       Вызывает InMenuBuilder.AddSubMenu(MenuTitle, MenuTooltip, FNewMenuDelegate::CreateLambda([This](FMenuBuilder& InInnerMenuBuilder) { This->BuildParametersMenu(InInnerMenuBuilder, 0); }))
78     Иначе
80       Вызывает This->BuildParametersMenu(InMenuBuilder, 0)
84 Возвращает This
```

<a id="sym-889934"></a>

## FPropertyAnimatorEditorCurveSectionMenuExtension::ExtendMenu::__anon480935e00102

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveSectionMenuExtension.cpp, строка 60 · function

```
FPropertyAnimatorEditorCurveSectionMenuExtension::ExtendMenu::__anon480935e00102(FMenuBuilder& InInnerMenuBuilder)
```

Лямбда AST · строки 60–62

```
59 Захват лямбды — [This]
61 Вызывает This->BuildChannelsMenu(InInnerMenuBuilder)
```

<a id="sym-889935"></a>

## FPropertyAnimatorEditorCurveSectionMenuExtension::ExtendMenu::__anon480935e00202

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveSectionMenuExtension.cpp, строка 74 · function

```
FPropertyAnimatorEditorCurveSectionMenuExtension::ExtendMenu::__anon480935e00202(FMenuBuilder& InInnerMenuBuilder)
```

Лямбда AST · строки 74–76

```
73 Захват лямбды — [This]
75 Вызывает This->BuildParametersMenu(InInnerMenuBuilder, 0)
```

<a id="sym-889936"></a>

## FPropertyAnimatorEditorCurveSectionMenuExtension::Initialize

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveSectionMenuExtension.cpp, строка 87 · function

```
void FPropertyAnimatorEditorCurveSectionMenuExtension::Initialize()
```

AST · строки 87–130

```
92 Объявляет — TArray<FMovieSceneChannelProxy*> ChannelProxies;
93 Перебор — for (const TWeakObjectPtr<UMovieSceneSection>& WeakSection : WeakSections)
95   Вызывает ChannelProxies.Add(&WeakSection->GetChannelProxy())
98 Перебор — for (const FMovieSceneChannelHandle& ChannelHandle : ChannelHandles)
100   Объявляет — int32 SectionIndex = ChannelProxies.Find(ChannelHandle.GetChannelProxy());
101   Вызывает ChannelHandleSectionIndexes.Add(SectionIndex)
103   Объявляет — TWeakObjectPtr<UMovieSceneSection> WeakSection = WeakSections[SectionIndex];
104   Если (!WeakSection.IsValid())
106     Переходит к следующей итерации — continue;
109   Объявляет — UObject* ObjectToModify = WeakSection.Get();
111   Объявляет — IMovieSceneChannelOverrideProvider* ChannelOverrideProvider = Cast<IMovieSceneChannelOverrideProvider>(WeakSection);
113   Объявляет — UMovieSceneSectionChannelOverrideRegistry* ChannelOverrideRegistry = ChannelOverrideProvider ? ChannelOverrideProvider->GetChannelOverrideRegistry(false) : nullptr;
117   Если (ChannelOverrideRegistry)
119     Объявляет — const FName ChannelName = ChannelHandle.GetMetaData()->Name;
120     Объявляет — UMovieSceneChannelOverrideContainer* ChannelOverrideContainer = ChannelOverrideRegistry->GetChannel(ChannelName);
121     Если (ChannelOverrideContainer)
123       Вызывает ensureMsgf(ChannelOverrideContainer->GetChannel() == ChannelHandle.Get(), TEXT("Mismatched channel override!"))
124       Записывает в ObjectToModify значение ChannelOverrideContainer
128   Вызывает NotifyHooks.Add(FChannelNotifyHook(ObjectToModify))
```

<a id="sym-889937"></a>

## FPropertyAnimatorEditorCurveSectionMenuExtension::BuildChannelsMenu

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveSectionMenuExtension.cpp, строка 132 · function

```
void FPropertyAnimatorEditorCurveSectionMenuExtension::BuildChannelsMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 132–165

```
134 Объявляет — const bool bMultipleSections = WeakSections.Num() > 1;
136 Объявляет — TSharedRef<FPropertyAnimatorEditorCurveSectionMenuExtension> This = SharedThis(this);
138 Объявляет — FText SectionMenuTooltip = LOCTEXT("SectionMenuTooltip", "Edit parameters for curve channels");
140 Цикл — for (int32 Index = 0; Index < ChannelHandles.Num(); ++Index)
142   Объявляет — const int32 SectionIndex(ChannelHandleSectionIndexes[Index]);
144   Объявляет — const FMovieSceneChannelHandle ChannelHandle(ChannelHandles[Index]);
146   Если (bMultipleSections)
148     Вызывает InMenuBuilder.AddSubMenu(FText::Format(LOCTEXT("ChannelAndSectionSelectMenu", "Section{0}.{1}"), SectionIndex + 1, FText::FromName(ChannelHandle.GetMetaData()->Name)) , SectionMenuTooltip , FNewMenuDelegate::CreateLambda([This, Index](FMenuBuilder& InInnerMenuBuilder) { This->BuildParametersMenu(InInnerMenuBuilder, Index); }))
155   Иначе
157     Вызывает InMenuBuilder.AddSubMenu(FText::FromName(ChannelHandle.GetMetaData()->Name) , SectionMenuTooltip , FNewMenuDelegate::CreateLambda([This, Index](FMenuBuilder& InInnerMenuBuilder) { This->BuildParametersMenu(InInnerMenuBuilder, Index); }))
```

<a id="sym-889938"></a>

## FPropertyAnimatorEditorCurveSectionMenuExtension::BuildChannelsMenu::__anon480935e00302

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveSectionMenuExtension.cpp, строка 151 · function

```
FPropertyAnimatorEditorCurveSectionMenuExtension::BuildChannelsMenu::__anon480935e00302(FMenuBuilder& InInnerMenuBuilder)
```

Лямбда AST · строки 151–153

```
150 Захват лямбды — [This, Index]
152 Вызывает This->BuildParametersMenu(InInnerMenuBuilder, Index)
```

<a id="sym-889939"></a>

## FPropertyAnimatorEditorCurveSectionMenuExtension::BuildChannelsMenu::__anon480935e00402

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveSectionMenuExtension.cpp, строка 160 · function

```
FPropertyAnimatorEditorCurveSectionMenuExtension::BuildChannelsMenu::__anon480935e00402(FMenuBuilder& InInnerMenuBuilder)
```

Лямбда AST · строки 160–162

```
159 Захват лямбды — [This, Index]
161 Вызывает This->BuildParametersMenu(InInnerMenuBuilder, Index)
```

<a id="sym-889940"></a>

## FPropertyAnimatorEditorCurveSectionMenuExtension::BuildParametersMenu

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveSectionMenuExtension.cpp, строка 167 · function

```
void FPropertyAnimatorEditorCurveSectionMenuExtension::BuildParametersMenu(FMenuBuilder & InMenuBuilder,int32 InChannelHandleIndex)
```

AST · строки 167–210

```
169 Если (!ensure(ChannelHandles.IsValidIndex(InChannelHandleIndex)))
171   Завершает вызов без значения
174 Объявляет — FMovieSceneChannelHandle ChannelHandle(ChannelHandles[InChannelHandleIndex]);
176 Объявляет — UStruct* Struct;
177 Объявляет — uint8* Memory;
178 Если (!GetParameterStructData(ChannelHandle, Struct, Memory))
180   Завершает вызов без значения
183 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
185 Объявляет — FDetailsViewArgs DetailsViewArgs;
186 Записывает в DetailsViewArgs.bAllowSearch значение false
187 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
188 Записывает в DetailsViewArgs.bHideSelectionTip значение true
189 Записывает в DetailsViewArgs.bShowOptions значение false
190 Записывает в DetailsViewArgs.bShowScrollBar значение false
193 Записывает в DetailsViewArgs.NotifyHook значение &NotifyHooks[InChannelHandleIndex]
195 Объявляет — FStructureDetailsViewArgs StructureDetailsViewArgs;
196 Записывает в StructureDetailsViewArgs.bShowObjects значение true
197 Записывает в StructureDetailsViewArgs.bShowAssets значение true
198 Записывает в StructureDetailsViewArgs.bShowClasses значение true
199 Записывает в StructureDetailsViewArgs.bShowInterfaces значение true
201 Объявляет — TSharedRef<FStructOnScope> StructData = MakeShared<FStructOnScope>(Struct, Memory);
202 Объявляет — TSharedRef<IStructureDetailsView> DetailsView = PropertyEditorModule.CreateStructureDetailView(DetailsViewArgs , StructureDetailsViewArgs , StructData);
206 Вызывает InMenuBuilder.AddWidget(DetailsView->GetWidget().ToSharedRef() , FText::GetEmpty() , /*bNoIndent*/true , /*bSearchable*/false)
```

<a id="sym-889941"></a>

## FPropertyAnimatorEditorCurveSectionMenuExtension::FChannelNotifyHook::FChannelNotifyHook

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveSectionMenuExtension.h, строка 19 · function

```
FPropertyAnimatorEditorCurveSectionMenuExtension::FChannelNotifyHook::FChannelNotifyHook(UObject * InObjectToModify)
```

AST · строки 19–22

```
20 Инициализирует — : ObjectToModifyWeak(InObjectToModify)
21 Пустое тело функции.
```

<a id="sym-889942"></a>

## FPropertyAnimatorEditorCurveSectionMenuExtension::FChannelNotifyHook::NotifyPreChange

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveSectionMenuExtension.h, строка 25 · prototype

```
void FPropertyAnimatorEditorCurveSectionMenuExtension::FChannelNotifyHook::NotifyPreChange(FProperty * InPropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0890.md#sym-889930)

Комментарий исходника

```
~ Begin FNotifyHook
```

<a id="sym-889943"></a>

## FPropertyAnimatorEditorCurveSectionMenuExtension::FChannelNotifyHook::NotifyPostChange

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveSectionMenuExtension.h, строка 26 · prototype

```
void FPropertyAnimatorEditorCurveSectionMenuExtension::FChannelNotifyHook::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

[Разбор связанной реализации](symbols-0890.md#sym-889931)

<a id="sym-889944"></a>

## FPropertyAnimatorEditorCurveSectionMenuExtension::FPropertyAnimatorEditorCurveSectionMenuExtension

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveSectionMenuExtension.h, строка 34 · prototype

```
FPropertyAnimatorEditorCurveSectionMenuExtension::FPropertyAnimatorEditorCurveSectionMenuExtension(TConstArrayView<FMovieSceneChannelHandle> InChannelHandles,const TConstArrayView<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections)
```

[Разбор связанной реализации](symbols-0890.md#sym-889932)

<a id="sym-889945"></a>

## FPropertyAnimatorEditorCurveSectionMenuExtension::~FPropertyAnimatorEditorCurveSectionMenuExtension

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveSectionMenuExtension.h, строка 35 · prototype

```
FPropertyAnimatorEditorCurveSectionMenuExtension::~FPropertyAnimatorEditorCurveSectionMenuExtension()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-889946"></a>

## FPropertyAnimatorEditorCurveSectionMenuExtension::GetParameterStructData

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveSectionMenuExtension.h, строка 37 · prototype

```
bool FPropertyAnimatorEditorCurveSectionMenuExtension::GetParameterStructData(FMovieSceneChannelHandle InChannelHandle,UStruct * & OutStruct,uint8 * & OutData) const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-889947"></a>

## FPropertyAnimatorEditorCurveSectionMenuExtension::ExtendMenu

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveSectionMenuExtension.h, строка 39 · prototype

```
TSharedPtr<ISidebarChannelExtension> FPropertyAnimatorEditorCurveSectionMenuExtension::ExtendMenu(FMenuBuilder & InMenuBuilder,const bool bInSubMenu)
```

[Разбор связанной реализации](symbols-0890.md#sym-889933)

<a id="sym-889948"></a>

## FPropertyAnimatorEditorCurveSectionMenuExtension::Initialize

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveSectionMenuExtension.h, строка 42 · prototype

```
void FPropertyAnimatorEditorCurveSectionMenuExtension::Initialize()
```

[Разбор связанной реализации](symbols-0890.md#sym-889936)

<a id="sym-889949"></a>

## FPropertyAnimatorEditorCurveSectionMenuExtension::BuildChannelsMenu

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveSectionMenuExtension.h, строка 44 · prototype

```
void FPropertyAnimatorEditorCurveSectionMenuExtension::BuildChannelsMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0890.md#sym-889937)

<a id="sym-889950"></a>

## FPropertyAnimatorEditorCurveSectionMenuExtension::BuildParametersMenu

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveSectionMenuExtension.h, строка 46 · prototype

```
void FPropertyAnimatorEditorCurveSectionMenuExtension::BuildParametersMenu(FMenuBuilder & InMenuBuilder,int32 InChannelHandleIndex)
```

[Разбор связанной реализации](symbols-0890.md#sym-889940)

<a id="sym-889951"></a>

## TPropertyAnimatorEditorCurveSectionMenuExtension::TPropertyAnimatorEditorCurveSectionMenuExtension

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveSectionMenuExtension.h, строка 61 · function

```
TPropertyAnimatorEditorCurveSectionMenuExtension::TPropertyAnimatorEditorCurveSectionMenuExtension(const TConstArrayView<FMovieSceneChannelHandle> & InChannelHandles,const TConstArrayView<TWeakObjectPtr<UMovieSceneSection>> & InWeakSections)
```

AST · строки 61–64

```
62 Инициализирует — : FPropertyAnimatorEditorCurveSectionMenuExtension(InChannelHandles, InWeakSections)
63 Пустое тело функции.
```

<a id="sym-889952"></a>

## TPropertyAnimatorEditorCurveSectionMenuExtension::GetParameterStruct

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveSectionMenuExtension.h, строка 67 · function

```
UStruct * TPropertyAnimatorEditorCurveSectionMenuExtension::GetParameterStruct(const InParameterType & InParameters) const
```

Возвращает результат InParameterType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает InParameterType::StaticStruct()
```

<a id="sym-889953"></a>

## TPropertyAnimatorEditorCurveSectionMenuExtension::GetParameterStructData

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Sequencer/PropertyAnimatorEditorCurveSectionMenuExtension.h, строка 72 · function

```
bool TPropertyAnimatorEditorCurveSectionMenuExtension::GetParameterStructData(FMovieSceneChannelHandle InChannelHandle,UStruct * & OutStruct,uint8 * & OutData) const
```

AST · строки 72–81

```
74 Если (InChannelType* Channel = InChannelHandle.Cast<InChannelType>().Get())
76   Записывает в OutStruct значение GetParameterStruct(Channel->Parameters)
77   Записывает в OutData значение reinterpret_cast<uint8*>(&Channel->Parameters)
78   Возвращает true
80 Возвращает false
```

<a id="sym-889954"></a>

## FPropertyAnimatorEditorStyle::FPropertyAnimatorEditorStyle

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Styles/PropertyAnimatorEditorStyle.cpp, строка 12 · function

```
FPropertyAnimatorEditorStyle::FPropertyAnimatorEditorStyle()
```

AST · строки 12–29

```
13 Инициализирует — : FSlateStyleSet(UE_MODULE_NAME)
15 Объявляет — const FVector2f Icon16x16(16.f, 16.f);
17 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME);
19 Вызывает check(Plugin.IsValid())
21 Записывает в ContentRootDir значение FPaths::Combine(Plugin->GetBaseDir(), TEXT("Resources"))
23 Вызывает Set("ClassIcon.PropertyAnimatorCurveWave", new IMAGE_BRUSH_SVG("Animators/Bounce", Icon16x16))
24 Вызывает Set("ClassIcon.PropertyAnimatorSoundWave", new IMAGE_BRUSH("Animators/SoundWave", Icon16x16))
25 Вызывает Set("ClassIcon.PropertyAnimatorTime", new IMAGE_BRUSH_SVG("Animators/Time", Icon16x16))
26 Вызывает Set("ClassIcon.PropertyAnimatorWiggle", new IMAGE_BRUSH_SVG("Animators/Wiggle", Icon16x16))
28 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-889955"></a>

## FPropertyAnimatorEditorStyle::~FPropertyAnimatorEditorStyle

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Styles/PropertyAnimatorEditorStyle.cpp, строка 31 · function

```
FPropertyAnimatorEditorStyle::~FPropertyAnimatorEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-889956"></a>

## FPropertyAnimatorEditorStyle::FPropertyAnimatorEditorStyle

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Styles/PropertyAnimatorEditorStyle.h, строка 10 · prototype

```
FPropertyAnimatorEditorStyle::FPropertyAnimatorEditorStyle()
```

[Разбор связанной реализации](symbols-0890.md#sym-889954)

<a id="sym-889957"></a>

## FPropertyAnimatorEditorStyle::Get

Plugins/VirtualProduction/PropertyAnimator/Source/PropertyAnimatorEditor/Private/Styles/PropertyAnimatorEditorStyle.h, строка 14 · function

```
FPropertyAnimatorEditorStyle & FPropertyAnimatorEditorStyle::Get()
```

Границы Ctags · строки 14–18

```
16 Объявляет — static FPropertyAnimatorEditorStyle StyleSet;
17 Возвращает StyleSet
```

<a id="sym-889958"></a>

## UPropertyAnimatorCoreBase::GetAnimatorEnabledPropertyName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 26 · function

```
FName UPropertyAnimatorCoreBase::GetAnimatorEnabledPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UPropertyAnimatorCoreBase, bAnimatorEnabled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает GET_MEMBER_NAME_CHECKED(UPropertyAnimatorCoreBase, bAnimatorEnabled)
```

<a id="sym-889959"></a>

## UPropertyAnimatorCoreBase::GetLinkedPropertiesPropertyName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 31 · function

```
FName UPropertyAnimatorCoreBase::GetLinkedPropertiesPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UPropertyAnimatorCoreBase, LinkedProperties. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает GET_MEMBER_NAME_CHECKED(UPropertyAnimatorCoreBase, LinkedProperties)
```

<a id="sym-889960"></a>

## UPropertyAnimatorCoreBase::UPropertyAnimatorCoreBase

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 37 · function

```
UPropertyAnimatorCoreBase::UPropertyAnimatorCoreBase()
```

AST · строки 37–49

```
39 Если (!IsTemplate())
41   Записывает в Metadata значение GetClass()->GetDefaultObject<UPropertyAnimatorCoreBase>()->Metadata
43   Ветка препроцессора — #if WITH_EDITOR
44     Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddUObject(this, &UPropertyAnimatorCoreBase::OnObjectReplaced)
45     Вызывает FEditorDelegates::PreSaveWorldWithContext.AddUObject(this, &UPropertyAnimatorCoreBase::OnPreSaveWorld)
46     Вызывает FEditorDelegates::PreBeginPIE.AddUObject(this, &UPropertyAnimatorCoreBase::OnPreBeginPIE)
```

<a id="sym-889961"></a>

## UPropertyAnimatorCoreBase::GetAnimatorComponent

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 51 · function

```
UPropertyAnimatorCoreComponent * UPropertyAnimatorCoreBase::GetAnimatorComponent() const
```

AST · строки 51–54

```
53 Возвращает GetTypedOuter<UPropertyAnimatorCoreComponent>()
```

<a id="sym-889962"></a>

## UPropertyAnimatorCoreBase::UpdateAnimatorDisplayName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 56 · function

```
void UPropertyAnimatorCoreBase::UpdateAnimatorDisplayName()
```

AST · строки 56–102

```
58 Объявляет — TArray<FString> PropertiesNames;
59 Перебор — for (const FPropertyAnimatorCoreData& LinkedProperty : GetLinkedProperties())
61   Вызывает PropertiesNames.Add(LinkedProperty.GetPropertyDisplayName())
64 Объявляет — auto FindCommonPrefix = [](const TConstArrayView<FString>& InNames)->FString { if (InNames.IsEmpty()) { return FString(); } FString CommonPrefix = InNames[0]; for (int32 Index = 1; Index < InNames.Num(); ++Index) { const FString& CurrentString = InNames[Index]; int32 CommonChars = 0; while (CommonChars < CommonPrefix.Len() && CommonChars < CurrentString.Len() && CommonPrefix[CommonChars] == CurrentString[CommonChars]) { ++CommonChars; } CommonPrefix = CommonPrefix.Left(CommonChars); } return CommonPrefix; };
91 Объявляет — FString CommonPrefix = FindCommonPrefix(PropertiesNames);
92 Записывает в CommonPrefix значение CommonPrefix.TrimChar(*TEXT("."))
94 Если (CommonPrefix.IsEmpty())
96   Вызывает SetAnimatorDisplayName(GetFName())
98 Иначе
100   Вызывает SetAnimatorDisplayName(FName(GetAnimatorMetadata()->Name.ToString() + TEXT("_") + CommonPrefix))
```

<a id="sym-889963"></a>

## UPropertyAnimatorCoreBase::UpdateAnimatorDisplayName::__anon0f7d8dbf0102

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 65 · function

```
FString UPropertyAnimatorCoreBase::UpdateAnimatorDisplayName::__anon0f7d8dbf0102(const TConstArrayView<FString>& InNames)
```

Лямбда AST · строки 65–89

```
64 Захват лямбды — []
66 Если (InNames.IsEmpty())
68   Возвращает FString()
71 Объявляет — FString CommonPrefix = InNames[0];
73 Цикл — for (int32 Index = 1; Index < InNames.Num(); ++Index)
75   Объявляет — const FString& CurrentString = InNames[Index];
77   Объявляет — int32 CommonChars = 0;
78   Цикл с условием — while (CommonChars < CommonPrefix.Len() && CommonChars < CurrentString.Len() && CommonPrefix[CommonChars] == CurrentString[CommonChars])
82     Операция — ++CommonChars
85   Записывает в CommonPrefix значение CommonPrefix.Left(CommonChars)
88 Возвращает CommonPrefix
```

<a id="sym-889964"></a>

## UPropertyAnimatorCoreBase::GetLinkedPropertyContext

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 104 · function

```
UPropertyAnimatorCoreContext * UPropertyAnimatorCoreBase::GetLinkedPropertyContext(const FPropertyAnimatorCoreData & InProperty) const
```

AST · строки 104–112

```
106 Объявляет — const TObjectPtr<UPropertyAnimatorCoreContext>* PropertyOptions = LinkedProperties.FindByPredicate([&InProperty](const UPropertyAnimatorCoreContext* InOptions) { return InOptions && InOptions->GetAnimatedProperty() == InProperty; });
111 Возвращает PropertyOptions ? *PropertyOptions : nullptr
```

<a id="sym-889965"></a>

## UPropertyAnimatorCoreBase::GetLinkedPropertyContext::__anon0f7d8dbf0202

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 107 · function

```
UPropertyAnimatorCoreBase::GetLinkedPropertyContext::__anon0f7d8dbf0202(const UPropertyAnimatorCoreContext* InOptions)
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — [&InProperty]
108 Возвращает InOptions && InOptions->GetAnimatedProperty() == InProperty
```

<a id="sym-889966"></a>

## UPropertyAnimatorCoreBase::PostCDOContruct

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 114 · function

```
void UPropertyAnimatorCoreBase::PostCDOContruct()
```

AST · строки 114–137

```
116 Вызывает Super::PostCDOContruct()
118 Если (IsTemplate() && !Metadata.IsValid())
120   Записывает в Metadata значение MakeShared<FPropertyAnimatorCoreMetadata>()
122   Ветка препроцессора — #if WITH_EDITOR
123     Объявляет — const UClass* AnimatorClass = GetClass();
124     Записывает в Metadata->DisplayName значение AnimatorClass->GetDisplayNameText()
125     Записывает в Metadata->Description значение AnimatorClass->GetToolTipText()
128   Вызывает OnAnimatorRegistered(*Metadata)
130   Если (Metadata->DisplayName.IsEmpty())
132     Записывает в Metadata->DisplayName значение FText::FromName(Metadata->Name)
135   Вызывает SetAnimatorDisplayName(Metadata->Name)
```

<a id="sym-889967"></a>

## UPropertyAnimatorCoreBase::BeginDestroy

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 139 · function

```
void UPropertyAnimatorCoreBase::BeginDestroy()
```

AST · строки 139–148

```
141 Вызывает Super::BeginDestroy()
143 Ветка препроцессора — #if WITH_EDITOR
144   Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
145   Вызывает FEditorDelegates::PreSaveWorldWithContext.RemoveAll(this)
146   Вызывает FEditorDelegates::PreBeginPIE.RemoveAll(this)
```

<a id="sym-889968"></a>

## UPropertyAnimatorCoreBase::PostLoad

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 150 · function

```
void UPropertyAnimatorCoreBase::PostLoad()
```

AST с фрагментами · строки 150–169

```
152 Вызывает Super::PostLoad()
154 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Migrate deprecated property if (TimeSources.IsEmpty())
159 Вызывает TimeSourcesInstances.GenerateValueArray(TimeSources)
162 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS OnTimeSourceNameChanged();
166 Вызывает CleanLinkedProperties()
168 Вызывает OnAnimatorEnabledChanged(EPropertyAnimatorCoreUpdateEvent::Load)
```

<a id="sym-889969"></a>

## UPropertyAnimatorCoreBase::PostEditImport

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 171 · function

```
void UPropertyAnimatorCoreBase::PostEditImport()
```

AST · строки 171–177

```
173 Вызывает Super::PostEditImport()
175 Вызывает OnTimeSourceNameChanged()
176 Вызывает ResolvePropertiesOwner()
```

<a id="sym-889970"></a>

## UPropertyAnimatorCoreBase::PreDuplicate

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 179 · function

```
void UPropertyAnimatorCoreBase::PreDuplicate(FObjectDuplicationParameters & InParams)
```

AST · строки 179–184

```
181 Вызывает Super::PreDuplicate(InParams)
183 Вызывает RestoreProperties()
```

<a id="sym-889971"></a>

## UPropertyAnimatorCoreBase::PostDuplicate

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 186 · function

```
void UPropertyAnimatorCoreBase::PostDuplicate(EDuplicateMode::Type InMode)
```

AST · строки 186–192

```
188 Вызывает Super::PostDuplicate(InMode)
190 Вызывает OnTimeSourceNameChanged()
191 Вызывает ResolvePropertiesOwner()
```

<a id="sym-889972"></a>

## UPropertyAnimatorCoreBase::PreEditUndo

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 195 · function

```
void UPropertyAnimatorCoreBase::PreEditUndo()
```

AST · строки 195–200

```
197 Вызывает Super::PreEditUndo()
199 Вызывает RestoreProperties()
```

<a id="sym-889973"></a>

## UPropertyAnimatorCoreBase::PostEditUndo

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 202 · function

```
void UPropertyAnimatorCoreBase::PostEditUndo()
```

AST · строки 202–207

```
204 Вызывает Super::PostEditUndo()
206 Вызывает RestoreProperties()
```

<a id="sym-889974"></a>

## UPropertyAnimatorCoreBase::PreEditChange

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 209 · function

```
void UPropertyAnimatorCoreBase::PreEditChange(FProperty * InPropertyAboutToChange)
```

AST · строки 209–218

```
211 Вызывает Super::PreEditChange(InPropertyAboutToChange)
213 Если (InPropertyAboutToChange && InPropertyAboutToChange->GetFName() == GET_MEMBER_NAME_CHECKED(UPropertyAnimatorCoreBase, bAnimatorEnabled))
216   Вызывает RestoreProperties()
```

<a id="sym-889975"></a>

## UPropertyAnimatorCoreBase::PostEditChangeProperty

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 220 · function

```
void UPropertyAnimatorCoreBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 220–235

```
222 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
224 Объявляет — const FName MemberName = PropertyChangedEvent.GetMemberPropertyName();
226 Если (MemberName == GET_MEMBER_NAME_CHECKED(UPropertyAnimatorCoreBase, bAnimatorEnabled))
228   Вызывает OnAnimatorEnabledChanged(EPropertyAnimatorCoreUpdateEvent::User)
230 Иначе
230   Если (MemberName == GET_MEMBER_NAME_CHECKED(UPropertyAnimatorCoreBase, TimeSourceName) || MemberName == GET_MEMBER_NAME_CHECKED(UPropertyAnimatorCoreBase, bOverrideTimeSource))
233     Вызывает OnTimeSourceNameChanged()
```

<a id="sym-889976"></a>

## UPropertyAnimatorCoreBase::ImportPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 238 · function

```
bool UPropertyAnimatorCoreBase::ImportPreset(const UPropertyAnimatorCorePresetBase * InPreset,const TSharedRef<FPropertyAnimatorCorePresetArchive> & InValue)
```

AST · строки 238–308

```
240 Если (!InValue->IsObject())
242   Возвращает false
245 Объявляет — const TSharedPtr<FPropertyAnimatorCorePresetObjectArchive> AnimatorArchive = InValue->AsMutableObject();
247 Объявляет — bool bEnabledValue = bAnimatorEnabled;
248 Вызывает AnimatorArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreBase, bAnimatorEnabled), bEnabledValue)
249 Вызывает SetAnimatorEnabled(bEnabledValue)
251 Объявляет — FString DisplayNameValue = AnimatorDisplayName.ToString();
252 Вызывает AnimatorArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreBase, AnimatorDisplayName), DisplayNameValue)
253 Вызывает SetAnimatorDisplayName(FName(DisplayNameValue))
255 Объявляет — TSharedPtr<FPropertyAnimatorCorePresetArchive> LinkedPropertiesArchive;
256 Вызывает AnimatorArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreBase, LinkedProperties), LinkedPropertiesArchive)
257 Если (const TSharedPtr<FPropertyAnimatorCorePresetArrayArchive> LinkedPropertiesArray = LinkedPropertiesArchive->AsMutableArray())
259   Цикл — for (int32 Index = 0; Index < LinkedPropertiesArray->Num(); Index++)
261     Объявляет — TSharedPtr<FPropertyAnimatorCorePresetArchive> LinkedPropertyArchive;
262     Если (!LinkedPropertiesArray->Get(Index, LinkedPropertyArchive) || !LinkedPropertyArchive->IsObject())
264       Переходит к следующей итерации — continue;
267     Объявляет — const TSharedPtr<FPropertyAnimatorCorePresetObjectArchive> LinkedPropertyObject = LinkedPropertyArchive->AsMutableObject();
269     Объявляет — FString AnimatedPropertyLocatorPath;
270     Если (!LinkedPropertyObject->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreContext, AnimatedProperty), AnimatedPropertyLocatorPath))
272       Переходит к следующей итерации — continue;
275     Объявляет — FPropertyAnimatorCoreData PropertyData(GetAnimatorActor(), AnimatedPropertyLocatorPath);
277     Если (!PropertyData.IsResolved())
279       Переходит к следующей итерации — continue;
282     Если (IPropertyAnimatorCorePresetable* PropertyContext = Cast<IPropertyAnimatorCorePresetable>(LinkProperty(PropertyData)))
284       Вызывает PropertyContext->ImportPreset(InPreset, LinkedPropertyArchive.ToSharedRef())
289 Объявляет — bool bOverrideTimeSourceValue = bOverrideTimeSource;
290 Вызывает AnimatorArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreBase, bOverrideTimeSource), bOverrideTimeSourceValue)
291 Вызывает SetOverrideTimeSource(bOverrideTimeSourceValue)
293 Объявляет — FString TimeSourceNameValue = TimeSourceName.ToString();
294 Вызывает AnimatorArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreBase, TimeSourceName), TimeSourceNameValue)
295 Вызывает SetTimeSourceName(FName(TimeSourceNameValue))
297 Если (UPropertyAnimatorCoreTimeSourceBase* TimeSource = FindOrAddTimeSource(GetTimeSourceName()))
299   Если (AnimatorArchive->Has(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreBase, ActiveTimeSource), EPropertyAnimatorCorePresetArchiveType::Object))
301     Объявляет — TSharedPtr<FPropertyAnimatorCorePresetArchive> TimeSourceArchive;
302     Вызывает AnimatorArchive->Get(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreBase, ActiveTimeSource), TimeSourceArchive)
303     Вызывает TimeSource->ImportPreset(InPreset, TimeSourceArchive.ToSharedRef())
307 Возвращает true
```

<a id="sym-889977"></a>

## UPropertyAnimatorCoreBase::ExportPreset

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 310 · function

```
bool UPropertyAnimatorCoreBase::ExportPreset(const UPropertyAnimatorCorePresetBase * InPreset,TSharedPtr<FPropertyAnimatorCorePresetArchive> & OutValue) const
```

AST · строки 310–346

```
312 Объявляет — TSharedPtr<FPropertyAnimatorCorePresetObjectArchive> AnimatorArchive = InPreset->GetArchiveImplementation()->CreateObject();
313 Записывает в OutValue значение AnimatorArchive
315 Вызывает AnimatorArchive->Set(TEXT("AnimatorClass"), GetClass()->GetClassPathName().ToString())
316 Вызывает AnimatorArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreBase, bAnimatorEnabled), bAnimatorEnabled)
317 Вызывает AnimatorArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreBase, AnimatorDisplayName), AnimatorDisplayName.ToString())
319 Объявляет — TSharedPtr<FPropertyAnimatorCorePresetArrayArchive> LinkedPropertiesArchive = InPreset->GetArchiveImplementation()->CreateArray();
320 Перебор — for (const TObjectPtr<UPropertyAnimatorCoreContext>& LinkedProperty : LinkedProperties)
322   Если (IPropertyAnimatorCorePresetable* PropertyContext = Cast<IPropertyAnimatorCorePresetable>(LinkedProperty))
324     Объявляет — TSharedPtr<FPropertyAnimatorCorePresetArchive> LinkedPropertyArchive;
325     Если (PropertyContext->ExportPreset(InPreset, LinkedPropertyArchive) && LinkedPropertyArchive.IsValid())
327       Вызывает LinkedPropertiesArchive->Add(LinkedPropertyArchive.ToSharedRef())
331 Вызывает AnimatorArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreBase, LinkedProperties), LinkedPropertiesArchive.ToSharedRef())
333 Вызывает AnimatorArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreBase, bOverrideTimeSource), bOverrideTimeSource)
334 Вызывает AnimatorArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreBase, TimeSourceName), TimeSourceName.ToString())
336 Если (UPropertyAnimatorCoreTimeSourceBase* TimeSource = GetActiveTimeSource())
338   Объявляет — TSharedPtr<FPropertyAnimatorCorePresetArchive> TimeSourceArchive;
339   Если (TimeSource->ExportPreset(InPreset, TimeSourceArchive) && TimeSourceArchive.IsValid())
341     Вызывает AnimatorArchive->Set(GET_MEMBER_NAME_STRING_CHECKED(UPropertyAnimatorCoreBase, ActiveTimeSource), TimeSourceArchive.ToSharedRef())
345 Возвращает true
```

<a id="sym-889978"></a>

## UPropertyAnimatorCoreBase::GetAnimatorActor

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 348 · function

```
AActor * UPropertyAnimatorCoreBase::GetAnimatorActor() const
```

AST · строки 348–351

```
350 Возвращает GetTypedOuter<AActor>()
```

<a id="sym-889979"></a>

## UPropertyAnimatorCoreBase::SetAnimatorEnabled

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 353 · function

```
void UPropertyAnimatorCoreBase::SetAnimatorEnabled(bool bInIsEnabled)
```

AST · строки 353–362

```
355 Если (bAnimatorEnabled == bInIsEnabled)
357   Завершает вызов без значения
360 Записывает в bAnimatorEnabled значение bInIsEnabled
361 Вызывает OnAnimatorEnabledChanged(EPropertyAnimatorCoreUpdateEvent::User)
```

<a id="sym-889980"></a>

## UPropertyAnimatorCoreBase::SetOverrideTimeSource

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 364 · function

```
void UPropertyAnimatorCoreBase::SetOverrideTimeSource(bool bInOverride)
```

AST · строки 364–373

```
366 Если (bOverrideTimeSource == bInOverride)
368   Завершает вызов без значения
371 Записывает в bOverrideTimeSource значение bInOverride
372 Вызывает OnTimeSourceNameChanged()
```

<a id="sym-889981"></a>

## UPropertyAnimatorCoreBase::SetTimeSourceName

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 375 · function

```
void UPropertyAnimatorCoreBase::SetTimeSourceName(FName InTimeSourceName)
```

AST · строки 375–390

```
377 Если (TimeSourceName == InTimeSourceName)
379   Завершает вызов без значения
382 Объявляет — const TArray<FName> TimeSourceNames = GetTimeSourceNames();
383 Если (!TimeSourceNames.Contains(InTimeSourceName))
385   Завершает вызов без значения
388 Записывает в TimeSourceName значение InTimeSourceName
389 Вызывает OnTimeSourceNameChanged()
```

<a id="sym-889982"></a>

## UPropertyAnimatorCoreBase::GetAnimatorMetadata

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 392 · function

```
TSharedRef<const FPropertyAnimatorCoreMetadata> UPropertyAnimatorCoreBase::GetAnimatorMetadata() const
```

AST с фрагментами · строки 392–396

```
394 Вызывает checkf(Metadata.IsValid(), TEXT("Animator metadata is invalid"))
395 Возвращает Metadata.ToSharedRef()
```

<a id="sym-889983"></a>

## UPropertyAnimatorCoreBase::GetPropertiesSupported

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 398 · function

```
bool UPropertyAnimatorCoreBase::GetPropertiesSupported(const FPropertyAnimatorCoreData & InPropertyData,TSet<FPropertyAnimatorCoreData> & OutProperties,uint8 InSearchDepth,EPropertyAnimatorPropertySupport InSupportExpected) const
```

AST · строки 398–458

```
400 Объявляет — const FProperty* LeafProperty = InPropertyData.GetLeafProperty();
401 Объявляет — UObject* Owner = InPropertyData.GetOwner();
404 Если (!LeafProperty->HasAnyPropertyFlags(EPropertyFlags::CPF_Edit))
406   Возвращает false
410 Если (HasPropertySupport(InPropertyData, InSupportExpected))
412   Вызывает OutProperties.Add(InPropertyData)
415 Если (--InSearchDepth == 0)
417   Возвращает !OutProperties.IsEmpty()
421 Объявляет — TFunction<bool(TArray<FProperty*>&, UObject*, TSet<FPropertyAnimatorCoreData>&)> FindSupportedPropertiesRecursively = [this, &FindSupportedPropertiesRecursively, &InSearchDepth, &InPropertyData, InSupportExpected](TArray<FProperty*>& InChainProperties, UObject* InOwner, TSet<FPropertyAnimatorCoreData>& OutSupportedProperties) { if (InSearchDepth-- > 0) { FProperty* InLeafProperty = InChainProperties.Last(); if (const FStructProperty* StructProp = CastField<FStructProperty>(InLeafProperty)) { for (FProperty* Property : TFieldRange<FProperty>(StructProp->Struct)) { if (!Property->HasAnyPropertyFlags(EPropertyFlags::CPF_Edit)) { continue; } // Copy over resolver if any on that property FPropertyAnimatorCoreData PropertyControlData(InOwner, InChainProperties, Property, InPropertyData.GetPropertyResolverClass()); // We can directly control this property if (HasPropertySupport(PropertyControlData, InSupportExpected)) { OutSupportedProperties.Add(PropertyControlData); } // Check nested properties inside this property TArray<FProperty*> NestedChainProperties(InChainProperties); NestedChainProperties.Add(Property); FindSupportedPropertiesRecursively(NestedChainProperties, InOwner, OutSupportedProperties); } } } return !OutSupportedProperties.IsEmpty(); };
456 Объявляет — TArray<FProperty*> ChainProperties = InPropertyData.GetChainProperties();
457 Возвращает FindSupportedPropertiesRecursively(ChainProperties, Owner, OutProperties)
```

<a id="sym-889984"></a>

## UPropertyAnimatorCoreBase::GetPropertiesSupported::__anon0f7d8dbf0302

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 422 · function

```
UPropertyAnimatorCoreBase::GetPropertiesSupported::__anon0f7d8dbf0302(TArray<FProperty*>& InChainProperties, UObject* InOwner, TSet<FPropertyAnimatorCoreData>& OutSupportedProperties)
```

Лямбда AST · строки 422–454

```
421 Захват лямбды — [this, &FindSupportedPropertiesRecursively, &InSearchDepth, &InPropertyData, InSupportExpected]
423 Если (InSearchDepth-- > 0)
425   Объявляет — FProperty* InLeafProperty = InChainProperties.Last();
427   Если (const FStructProperty* StructProp = CastField<FStructProperty>(InLeafProperty))
429     Перебор — for (FProperty* Property : TFieldRange<FProperty>(StructProp->Struct))
431       Если (!Property->HasAnyPropertyFlags(EPropertyFlags::CPF_Edit))
433         Переходит к следующей итерации — continue;
437       Объявляет — FPropertyAnimatorCoreData PropertyControlData(InOwner, InChainProperties, Property, InPropertyData.GetPropertyResolverClass());
440       Если (HasPropertySupport(PropertyControlData, InSupportExpected))
442         Вызывает OutSupportedProperties.Add(PropertyControlData)
446       Объявляет — TArray<FProperty*> NestedChainProperties(InChainProperties);
447       Вызывает NestedChainProperties.Add(Property)
448       Вызывает FindSupportedPropertiesRecursively(NestedChainProperties, InOwner, OutSupportedProperties)
453 Возвращает !OutSupportedProperties.IsEmpty()
```

<a id="sym-889985"></a>

## UPropertyAnimatorCoreBase::GetPropertySupport

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 460 · function

```
EPropertyAnimatorPropertySupport UPropertyAnimatorCoreBase::GetPropertySupport(const FPropertyAnimatorCoreData & InPropertyData) const
```

AST · строки 460–469

```
463 Если (!InPropertyData.GetPropertyHandler())
465   Возвращает EPropertyAnimatorPropertySupport::None
468 Возвращает IsPropertySupported(InPropertyData)
```

<a id="sym-889986"></a>

## UPropertyAnimatorCoreBase::HasPropertySupport

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 471 · function

```
bool UPropertyAnimatorCoreBase::HasPropertySupport(const FPropertyAnimatorCoreData & InPropertyData,EPropertyAnimatorPropertySupport InSupportExpected) const
```

AST · строки 471–474

```
473 Возвращает EnumHasAnyFlags(InSupportExpected, GetPropertySupport(InPropertyData))
```

<a id="sym-889987"></a>

## UPropertyAnimatorCoreBase::OnAnimatorAdded

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 476 · function

```
void UPropertyAnimatorCoreBase::OnAnimatorAdded(EPropertyAnimatorCoreUpdateEvent InType)
```

AST · строки 476–489

```
478 Если (InType == EPropertyAnimatorCoreUpdateEvent::User)
480   Записывает в bOverrideTimeSource значение false
482   Если (const UPropertyAnimatorCoreSettings* AnimatorSettings = UPropertyAnimatorCoreSettings::Get())
484     Вызывает SetTimeSourceName(AnimatorSettings->GetDefaultTimeSourceName())
488 Вызывает UPropertyAnimatorCoreBase::OnAnimatorAddedDelegate.Broadcast(GetAnimatorComponent(), this, InType)
```

<a id="sym-889988"></a>

## UPropertyAnimatorCoreBase::OnAnimatorRemoved

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 491 · function

```
void UPropertyAnimatorCoreBase::OnAnimatorRemoved(EPropertyAnimatorCoreUpdateEvent InType)
```

AST · строки 491–494

```
493 Вызывает UPropertyAnimatorCoreBase::OnAnimatorRemovedDelegate.Broadcast(GetAnimatorComponent(), this, InType)
```

<a id="sym-889989"></a>

## UPropertyAnimatorCoreBase::OnAnimatorEnabled

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 496 · function

```
void UPropertyAnimatorCoreBase::OnAnimatorEnabled(EPropertyAnimatorCoreUpdateEvent InType)
```

AST · строки 496–505

```
498 Вызывает UE_LOGF(LogPropertyAnimatorCore , Verbose , "%ls : PropertyAnimator %ls (%ls) enabled %i" , GetAnimatorActor() ? *GetAnimatorActor()->GetActorNameOrLabel() : TEXT("Invalid Actor") , *GetAnimatorDisplayName().ToString() , *GetAnimatorMetadata()->Name.ToString() , EnumToUnderlyingType(InType))
```

<a id="sym-889990"></a>

## UPropertyAnimatorCoreBase::OnAnimatorDisabled

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 507 · function

```
void UPropertyAnimatorCoreBase::OnAnimatorDisabled(EPropertyAnimatorCoreUpdateEvent InType)
```

AST · строки 507–518

```
509 Вызывает UE_LOGF(LogPropertyAnimatorCore , Verbose , "%ls : PropertyAnimator %ls (%ls) disabled %i" , GetAnimatorActor() ? *GetAnimatorActor()->GetActorNameOrLabel() : TEXT("Invalid Actor") , *GetAnimatorDisplayName().ToString() , *GetAnimatorMetadata()->Name.ToString() , EnumToUnderlyingType(InType))
517 Вызывает RestoreProperties()
```

<a id="sym-889991"></a>

## UPropertyAnimatorCoreBase::GetPropertyContextClass

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 520 · function

```
TSubclassOf<UPropertyAnimatorCoreContext> UPropertyAnimatorCoreBase::GetPropertyContextClass(const FPropertyAnimatorCoreData & InProperty)
```

Возвращает результат UPropertyAnimatorCoreContext::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 520–523

```
522 Возвращает UPropertyAnimatorCoreContext::StaticClass()
```

<a id="sym-889992"></a>

## UPropertyAnimatorCoreBase::OnAnimatorEnabledChanged

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 525 · function

```
void UPropertyAnimatorCoreBase::OnAnimatorEnabledChanged(EPropertyAnimatorCoreUpdateEvent InType)
```

AST · строки 525–537

```
527 Объявляет — const UPropertyAnimatorCoreComponent* AnimatorComponent = GetAnimatorComponent();
529 Если (bAnimatorEnabled && AnimatorComponent->ShouldAnimate())
531   Вызывает OnAnimatorEnabled(InType)
533 Иначе
535   Вызывает OnAnimatorDisabled(InType)
```

<a id="sym-889993"></a>

## UPropertyAnimatorCoreBase::CleanLinkedProperties

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 539 · function

```
void UPropertyAnimatorCoreBase::CleanLinkedProperties()
```

AST · строки 539–549

```
541 Цикл — for (TArray<TObjectPtr<UPropertyAnimatorCoreContext>>::TIterator It(LinkedProperties); It; ++It)
543   Объявляет — const UPropertyAnimatorCoreContext* PropertyContext = It->Get();
544   Если (!PropertyContext || !PropertyContext->GetAnimatedProperty().IsResolved())
546     Вызывает It.RemoveCurrent()
```

<a id="sym-889994"></a>

## UPropertyAnimatorCoreBase::OnTimeSourceNameChanged

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 551 · function

```
void UPropertyAnimatorCoreBase::OnTimeSourceNameChanged()
```

AST · строки 551–566

```
553 Если (ActiveTimeSource)
555   Вызывает ActiveTimeSource->DeactivateTimeSource()
558 Записывает в ActiveTimeSource значение bOverrideTimeSource ? FindOrAddTimeSource(TimeSourceName) : nullptr
560 Если (ActiveTimeSource)
562   Вызывает ActiveTimeSource->ActivateTimeSource()
565 Вызывает OnTimeSourceChanged()
```

<a id="sym-889995"></a>

## UPropertyAnimatorCoreBase::OnTimeSourceEnterIdleState

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 568 · function

```
void UPropertyAnimatorCoreBase::OnTimeSourceEnterIdleState()
```

Передаёт управление RestoreProperties без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 568–571

```
570 Вызывает RestoreProperties()
```

<a id="sym-889996"></a>

## UPropertyAnimatorCoreBase::ResolvePropertiesOwner

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 573 · function

```
void UPropertyAnimatorCoreBase::ResolvePropertiesOwner(AActor * InNewOwner)
```

AST · строки 573–594

```
576 Объявляет — TSet<FPropertyAnimatorCoreData> UnresolvedProperties;
578 Вызывает ForEachLinkedProperty<UPropertyAnimatorCoreContext>( [this, &UnresolvedProperties, &InNewOwner](UPropertyAnimatorCoreContext* InContext, const FPropertyAnimatorCoreData& InProperty)->bool { if (!InContext->ResolvePropertyOwner(InNewOwner)) { UnresolvedProperties.Add(InProperty); } return true; }, false)
590 Перебор — for (const FPropertyAnimatorCoreData& UnresolvedProperty : UnresolvedProperties)
592   Вызывает UnlinkProperty(UnresolvedProperty)
```

<a id="sym-889997"></a>

## UPropertyAnimatorCoreBase::ResolvePropertiesOwner::__anon0f7d8dbf0402

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 580 · function

```
bool UPropertyAnimatorCoreBase::ResolvePropertiesOwner::__anon0f7d8dbf0402(UPropertyAnimatorCoreContext* InContext, const FPropertyAnimatorCoreData& InProperty)
```

Лямбда AST · строки 580–587

```
579 Захват лямбды — [this, &UnresolvedProperties, &InNewOwner]
581 Если (!InContext->ResolvePropertyOwner(InNewOwner))
583   Вызывает UnresolvedProperties.Add(InProperty)
586 Возвращает true
```

<a id="sym-889998"></a>

## UPropertyAnimatorCoreBase::EvaluateAnimator

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 596 · function

```
void UPropertyAnimatorCoreBase::EvaluateAnimator(FInstancedPropertyBag & InParameters)
```

AST · строки 596–605

```
598 Вызывает SaveProperties()
600 Вызывает EvaluatedPropertyValues.Reset()
602 Записывает в bEvaluatingProperties значение true
603 Вызывает EvaluateProperties(InParameters)
604 Записывает в bEvaluatingProperties значение false
```

<a id="sym-889999"></a>

## UPropertyAnimatorCoreBase::OnObjectReplaced

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 607 · function

```
void UPropertyAnimatorCoreBase::OnObjectReplaced(const TMap<UObject *,UObject * > & InReplacementMap)
```

AST · строки 607–624

```
609 Объявляет — constexpr bool bResolve = false;
610 Вызывает ForEachLinkedProperty<UPropertyAnimatorCoreContext>([&InReplacementMap](UPropertyAnimatorCoreContext* InContext, const FPropertyAnimatorCoreData& InProperty)->bool { const TWeakObjectPtr<UObject> OwnerWeak = InProperty.GetOwnerWeak(); constexpr bool bEvenIfPendingKill = true; const UObject* Owner = OwnerWeak.Get(bEvenIfPendingKill); if (UObject* const* NewOwner = InReplacementMap.Find(Owner)) { InContext->SetAnimatedPropertyOwner(*NewOwner); } return true; }, bResolve)
```

<a id="sym-890000"></a>

## UPropertyAnimatorCoreBase::OnObjectReplaced::__anon0f7d8dbf0502

Plugins/VirtualProduction/PropertyAnimatorCore/Source/PropertyAnimatorCore/Private/Animators/PropertyAnimatorCoreBase.cpp, строка 611 · function

```
bool UPropertyAnimatorCoreBase::OnObjectReplaced::__anon0f7d8dbf0502(UPropertyAnimatorCoreContext* InContext, const FPropertyAnimatorCoreData& InProperty)
```

Лямбда AST · строки 611–623

```
610 Захват лямбды — [&InReplacementMap]
612 Объявляет — const TWeakObjectPtr<UObject> OwnerWeak = InProperty.GetOwnerWeak();
614 Объявляет — constexpr bool bEvenIfPendingKill = true;
615 Объявляет — const UObject* Owner = OwnerWeak.Get(bEvenIfPendingKill);
617 Если (UObject* const* NewOwner = InReplacementMap.Find(Owner))
619   Вызывает InContext->SetAnimatedPropertyOwner(*NewOwner)
622 Возвращает true
```

